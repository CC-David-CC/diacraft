//! Scene imports become new native drawings, with no retained source bytes or save baseline.
mod finish;
mod room;
pub(crate) mod words;
// What the open of a scene was: the same as the open of a draw.io file, whose types these are.
pub(crate) use crate::drawiofile::{Done, Outcome};
use crate::import::Imported;
use crate::{
    HeldMemory, Session,
    error::{OpenProblem, Result, cannot_open},
    memory::Reservation,
};
use diacraft_doc::Document;
use diacraft_scenejson::{ErrorKind, ImportError, Limits, Read};
use std::{path::Path, sync::Arc};
fn limits(reserved: u64, input: usize) -> Limits {
    Limits {
        max_live_bytes: reserved.saturating_sub(u64::try_from(input).unwrap_or(u64::MAX)).min(Limits::default().max_live_bytes),
        ..Default::default()
    }
}
/// The kind of trouble a refusal of the reader is, for a read made beside `held` bytes that the process holds: a refusal for memory when something is held is that there is not enough
/// memory beside it (the file may open when nothing else is open), and not that the file is too big.
fn problem(e: &ImportError, held: &HeldMemory) -> OpenProblem {
    if e.kind == ErrorKind::OutOfMemory && held.total() > 0 {
        return OpenProblem::OutOfMemory;
    }
    match e.kind {
        ErrorKind::OutOfMemory | ErrorKind::TooLarge | ErrorKind::TooComplex => OpenProblem::TooBig,
        ErrorKind::NotMine => OpenProblem::NotAPackage,
        _ => OpenProblem::Damaged,
    }
}
/// What a person is told when the file is not a scene the reader opens: the reader's own words first, which hold the class, numbers and escaped names and no content, and for a read
/// refused for memory beside what is held, what is held and what to do ([`crate::nativefile::open::memory_beside`]).
fn refused(e: &ImportError, held: &HeldMemory, reads: u64) -> String {
    if e.kind == ErrorKind::OutOfMemory && held.total() > 0 {
        return crate::nativefile::open::memory_beside(e.class, &e.words, held, reads);
    }
    match e.kind {
        // The reader's words are a sentence of their own: a JSON document that is no scene envelope.
        ErrorKind::NotMine => crate::shown(&format!("{} ({})", e.words, e.class), 400),
        ErrorKind::OutOfMemory | ErrorKind::TooLarge | ErrorKind::TooComplex => {
            crate::shown(&format!("this file is too big to open safely ({}): {}", e.class, e.words), 400)
        }
        _ => crate::shown(&format!("this file is damaged ({}): {}", e.class, e.words), 400),
    }
}
fn read(bytes: &[u8], name: &str, reserved: u64) -> std::result::Result<Option<(Document, Imported, &'static str)>, ImportError> {
    if diacraft_scenejson::sniff(bytes).is_none() {
        return Ok(None);
    }
    let Read { mut doc, mut report } = diacraft_scenejson::read(bytes, &limits(reserved, bytes.len()))?;
    crate::drawiofile::show_in(&mut doc, &[], crate::template::system_units());
    let available = reserved.saturating_sub(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
    finish::finish(&mut doc, &mut report, available)?;
    let file_name = Path::new(name).file_name().and_then(|s| s.to_str()).unwrap_or_default();
    let stem = Path::new(file_name).file_stem().and_then(|s| s.to_str()).unwrap_or(file_name);
    if !stem.is_empty() {
        doc.title = Arc::from(crate::shown(stem, 128));
    }
    let mut imported = words::from_report(file_name, &report);
    crate::import::note_no_visible_pixels(&mut imported, &doc);
    let form = match report.form {
        diacraft_scenejson::Form::Scene => "scene",
        diacraft_scenejson::Form::Clipboard => "clipboard",
    };
    Ok(Some((doc, imported, form)))
}
pub(crate) fn open(s: &mut Session, cmd: &str, path: &str, bytes: Vec<u8>, reservation: &Reservation) -> Result<Outcome> {
    let size = bytes.len();
    let held = crate::nativefile::open::held_by(s, reservation);
    // Input remains live through finish; its bytes stay subtracted from the same allowance.
    let read =
        read(&bytes, path, reservation.bytes()).map_err(|e| cannot_open(cmd, problem(&e, &held), refused(&e, &held, reservation.beside_reads())));
    let Some((doc, imported, form)) = read? else {
        return Ok(Outcome::NotMine(bytes));
    };
    drop(bytes);
    let pages = doc.pages.len();
    s.replace_document(cmd, doc)?;
    Ok(Outcome::Done(Done { imported, form, pages, bytes: size }))
}
/// Read a scene for unattended conversion, within the existing process reservation.
/// Returns `None` for another format, and sanitized refusal words for a recognized scene.
pub fn read_unattended(bytes: &[u8], name: &str) -> std::result::Result<Option<(Document, Imported)>, String> {
    let reservation = crate::memory::reserve_read();
    read(bytes, name, reservation.bytes()).map(|v| v.map(|(d, i, _)| (d, i))).map_err(|e| refused(&e, &HeldMemory::default(), 0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nativefile::open::READ_BUDGET;

    fn error(kind: ErrorKind, class: &'static str, words: &str) -> ImportError {
        ImportError { kind, class, words: words.to_owned() }
    }

    #[test]
    fn a_not_a_scene_refusal_ends_with_its_class() {
        let e = error(ErrorKind::NotMine, "scenejson_not_a_scene", "the JSON is not a supported scene envelope");
        let words = refused(&e, &HeldMemory::default(), 0);
        assert_eq!(words, "the JSON is not a supported scene envelope (scenejson_not_a_scene)");
        assert!(words.ends_with("(scenejson_not_a_scene)"), "{words}");
    }

    #[test]
    fn a_damaged_scene_refusal_gives_the_reader_words_first_and_the_class_in_brackets() {
        let e = error(ErrorKind::Malformed, "scenejson_malformed", "the scene JSON is damaged or has conflicting fields");
        assert_eq!(
            refused(&e, &HeldMemory::default(), 0),
            "this file is damaged (scenejson_malformed): the scene JSON is damaged or has conflicting fields"
        );
    }

    #[test]
    fn a_scene_refused_for_memory_beside_what_is_held_says_what_is_held_or_to_wait() {
        let e = error(ErrorKind::OutOfMemory, "scenejson_out_of_memory", "the scene exceeds the live memory limit");
        let held = HeldMemory { drawing: 700, stencils: 30, process: 900 };
        assert_eq!(
            refused(&e, &held, 0),
            format!(
                "not enough memory beside what is open (scenejson_out_of_memory): the scene exceeds the live memory limit: {}",
                held.words_of(READ_BUDGET)
            )
        );
        assert_eq!(
            refused(&e, &held, 1234),
            format!(
                "not enough memory beside what is open (scenejson_out_of_memory): the scene exceeds the live memory limit: another file is being read, and holds 1234 of the {READ_BUDGET} bytes that reading a file may use at once until it has been read: wait for it to finish, and open this file again"
            )
        );
        assert_eq!(
            refused(&e, &HeldMemory::default(), 0),
            "this file is too big to open safely (scenejson_out_of_memory): the scene exceeds the live memory limit"
        );
    }
}
