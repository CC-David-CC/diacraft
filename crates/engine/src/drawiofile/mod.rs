//! Opening draw.io files (the design of the draw.io import, section 5): `file.open` reads a file by its bytes, after the `.diacraft` and
//! `.odg` readers have declined it and before the VSDX reader (`cmd/file.rs`), with the reader of the `diacraft-mxfile` crate, finishes the drawing it made ([`finish`]) and makes it the
//! session's.
//!
//! **An import is a new drawing** (the design's 1.9), as a template is: the session keeps no file and no bytes (NP10), the drawing opens clean with nothing to undo, it is named after the
//! file's stem (`flow.drawio` is "flow": `.drawio.png`, `.drawio.svg`, `.drawio`, `.dio` and `.xml` are taken off), `file.save` is refused as it is for any drawing that has no file, and
//! `file.save_as` writes a `.diacraft` file, a VSDX type or an `.odg` from the model. The draw.io file is never written. Each page measures in the units the file says it has,
//! else those its paper implies, else the system's ([`show_in`]).
//!
//! **The file's own bytes decide**, whatever it is called (a draw.io file called `a.xml`, `a.dio` or nothing opens): a file the reader says is not a drawing of its kind (`NotMine`: another
//! root, an image that holds no drawing) goes on to the VSDX reader, whose refusal then says what it is not; any other refusal ends the open in words, with the class word, and the drawing
//! that was open stays as it was. **The memory** the read may use is what is left of the open's reservation after the file itself (`Limits::max_model_bytes`, at most the reader's
//! own). The finish uses the same reservation for the model and evaluator scratch. Desktop Open has released the file by then; the unattended caller
//! still holds its input. A finish that cannot fit is refused before the session takes the drawing, and **before the finish starts** when the memory the evaluator will hold for the drawing's biggest page, found from its formulas
//! (`diacraft_calc::commit_scratch_estimate`, kept under what the evaluator holds), does not fit beside the model ([`room::Room::finish_fits`]); the room's own count of the evaluator's
//! charges stays, and refuses what the estimate let by.
//!
//! * [`finish`] (`finish.rs`): every page worked out, the connectors the reader lists routed, their own labels put at their anchors, and what reads a route worked out again.
//! * [`words`] (`words.rs`): the card's sentences ([`Imported`], `import::words`), and the result's `imported` field.
//! * `paper` (`paper.rs`): which family of paper a page's size is, which decides the units of a page that says none.

pub mod finish;
pub(crate) mod library;
pub(crate) mod paper;
pub(crate) mod room;
pub mod words;
pub mod written;

use std::path::Path;
use std::sync::Arc;

use diacraft_mxfile::error::class;
use diacraft_mxfile::{DrawioError, ErrorKind, Limits, PageUnits, Read};
use diacraft_units::Unit;

use crate::error::{OpenProblem, Result, cannot_open};
use crate::memory::Reservation;
use crate::stencil::Units;
use crate::{HeldMemory, Session, shown};

pub use finish::{Finished, finish, finish_within};
pub use library::swap_library_shapes;
pub use words::{CASES_KEPT, Imported, MAX_NOTES, Note, what_changed, words};
pub use written::Written;

/// The extensions a draw.io file's name has that are taken off to make the drawing's own name, longest first, in any case.
const NAME_ENDS: [&str; 5] = [".drawio.png", ".drawio.svg", ".drawio", ".dio", ".xml"];

/// The longest the drawing's name is, in characters.
const NAME_CHARS: usize = 128;

/// What the open of a file by this reader, or by the scene reader (`scenejsonfile`), was.
pub(crate) enum Outcome {
    /// The file was a drawing, and the session has it now.
    Done(Done),
    /// The file is not one of this reader's kind: the bytes, given back for the next reader.
    NotMine(Vec<u8>),
}

/// What the open of a draw.io file or a scene did, for the result `file.open` gives.
pub(crate) struct Done {
    /// What the reader and the finish said.
    pub imported: Imported,
    /// How the file stored its drawing: `plain`, `compressed`, `svg`, `png` or `page` for draw.io, `scene` or `clipboard` for a scene.
    pub form: &'static str,
    /// The pages the drawing has.
    pub pages: usize,
    /// The size of the file.
    pub bytes: usize,
}

/// Reads `bytes`, the file at `path`, as a draw.io file within `reservation`, finishes the drawing and makes it the session's. A file that is not a drawing of this reader's kind is given
/// back (`NotMine`); any other refusal is an error in words, and the session is as it was.
pub(crate) fn open(s: &mut Session, cmd: &str, path: &str, bytes: Vec<u8>, reservation: &Reservation) -> Result<Outcome> {
    let size = bytes.len();
    let held = crate::nativefile::open::held_by(s, reservation);
    let read = match diacraft_mxfile::read(&bytes, &limits_of(reservation, size)) {
        Ok(read) => read,
        Err(e) if e.kind == ErrorKind::NotMine => return Ok(Outcome::NotMine(bytes)),
        Err(e) => return Err(cannot_open(cmd, problem(&e, &held), refused(&e, &held, reservation.beside_reads()))),
    };
    // **In the browser, a library shape whose master's stencil has not come waits for it**: the stencil is asked for, nothing is changed, and the answer is `not_loaded`, so
    // that the window opens the file again when the file of the stencil is here. The file is kept for that: one the read took out of the engine's memory is put back. A stencil that
    // failed does not wait: its shapes stay stand-ins.
    if let Some(stencil) = library::stencils_not_loaded(&read.doc).first().copied()
        && keep_to_open_again(path, &bytes)
    {
        return Err(crate::error::not_loaded(cmd, stencil, format!("{} is not loaded yet.", crate::stencil::store::title_of(stencil))));
    }
    // A new drawing keeps no file's bytes (NP10): the file is let go before the drawing is finished and made.
    drop(bytes);
    let Read { mut doc, mut report } = read;
    show_in(&mut doc, &report.page_units, crate::template::system_units());
    let finished = finish_reserved(&mut doc, &mut report, reservation.bytes())
        .map_err(|e| cannot_open(cmd, problem(&e, &held), refused(&e, &held, reservation.beside_reads())))?;
    let file_name = Path::new(path).file_name().and_then(|n| n.to_str()).unwrap_or_default();
    let stem = stem_for(file_name, report.form);
    if !stem.is_empty() {
        doc.title = Arc::from(shown(stem, NAME_CHARS));
    }
    let mut imported = Imported::from_report(file_name, &report, &finished);
    crate::import::note_no_visible_pixels(&mut imported, &doc);
    let pages = doc.pages.len();
    s.replace_document(cmd, doc)?;
    Ok(Outcome::Done(Done { imported, form: report.form.as_str(), pages, bytes: size }))
}

/// Whether the file at `path` can be read again when the window opens it once more: a file on a disk can, and so can one the engine's memory holds; one the read took out of that memory
/// (the browser's file, read once) is put back as it was. `false` when it cannot be put back (no room): the open then goes on, and the shapes that waited stay stand-ins.
fn keep_to_open_again(path: &str, bytes: &[u8]) -> bool {
    let path = Path::new(path);
    if !crate::memfs::active() || crate::memfs::contains(path) {
        return true;
    }
    crate::memfs::put_copy(path, bytes, crate::memfs::Keep::Once).is_ok()
}

/// A draw.io file read and finished with no session, for the command line's `export` and `convert` to a picture, which draw the drawing and keep nothing: `Ok(None)` when the bytes are not
/// a drawing of this reader's kind (the caller goes on to the next reader), else the drawing and what the open of it would say (`name` is the file's name, as the person knows it). A refusal
/// is in the words `file.open` gives, which hold the class and no content. The model has the same allowance as for an open beside the borrowed file.
///
/// # Errors
/// The words of the refusal, for a file that is a draw.io file the reader will not open.
pub fn read_unattended(bytes: &[u8], name: &str) -> std::result::Result<Option<(diacraft_doc::Document, Imported)>, String> {
    let reservation = crate::memory::reserve_read();
    let live_room = reservation.bytes().saturating_sub(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
    read_unattended_with(bytes, name, &limits_of(&reservation, bytes.len()), live_room)
        .map_err(|e| refused(&e, &HeldMemory { process: reservation.beside(), ..HeldMemory::default() }, reservation.beside_reads()))
}

fn read_unattended_with(
    bytes: &[u8],
    name: &str,
    limits: &Limits,
    live_room: u64,
) -> std::result::Result<Option<(diacraft_doc::Document, Imported)>, DrawioError> {
    // As in file.open, only a file this reader claims is subject to its size limit.
    if diacraft_mxfile::sniff(bytes).is_none() {
        return Ok(None);
    }
    match diacraft_mxfile::read(bytes, limits) {
        Ok(Read { mut doc, mut report }) => {
            show_in(&mut doc, &report.page_units, crate::template::system_units());
            let finished = finish_reserved(&mut doc, &mut report, live_room)?;
            let mut imported = Imported::from_report(name, &report, &finished);
            crate::import::note_no_visible_pixels(&mut imported, &doc);
            Ok(Some((doc, imported)))
        }
        Err(e) if e.kind == ErrorKind::NotMine => Ok(None),
        Err(e) => Err(e),
    }
}

/// The reader's own model cap applies during decoding. During the finish, the session's measure of the live model and the simultaneous
/// evaluator charges share the reservation that remains. The caller retains the old session until the finished drawing is admitted. **The library shapes the reader marked are made
/// instances of their masters first** ([`swap_library_shapes`], S-R50), within the same reservation, and `report` says what was made.
fn finish_reserved(
    doc: &mut diacraft_doc::Document,
    report: &mut diacraft_mxfile::Report,
    live_room: u64,
) -> std::result::Result<Finished, DrawioError> {
    swap_library_shapes(doc, report, live_room);
    let short = || DrawioError {
        kind: ErrorKind::TooBig,
        class: class::OUT_OF_MEMORY,
        words: "the drawing needs more memory to calculate its values and route its connectors".to_owned(),
    };
    let room = room::Room::new(doc, live_room).ok_or_else(short)?;
    // A drawing whose biggest page would not be worked out beside the model is refused before any page is: the refusal the finish gives half way, without the work.
    if !room.finish_fits(doc) {
        return Err(short());
    }
    let finished = room.enter(|| finish(doc, &*report));
    if room.accepted(doc) { Ok(finished) } else { Err(short()) }
}

/// The lengths of a page sheet that the measurement units of a drawing are shown by: its size, its scale and its margins.
const PAGE_LENGTHS: [&str; 8] =
    ["PageWidth", "PageHeight", "PageScale", "DrawingScale", "PageLeftMargin", "PageRightMargin", "PageTopMargin", "PageBottomMargin"];

/// The owner's rulings of 2026-12-05. The reader's pages are in inches, and each page takes its measurement
/// units on its own, from what `pages` says of it (the reader's entries, one a page, in the drawing's order): DiaCraft's units attribute when the file has it, else the family
/// of its paper ([`paper::paper_family`]; Millimeters or Inches, the units a new drawing has in a metric or a US region), else `region`'s, the system's measurement region, as
/// `file.new` does. The units are given as `page.units` gives them: `DrawingScale` holds the code as its unit, and the size, the scale and
/// the margins of the page sheet are shown in millimetres for a metric unit and in the reader's inches for any other. **Only what the cells are shown in changes, never a
/// value**, so the pages are as large as they were. The rulers follow `DrawingScale`'s unit.
pub(crate) fn show_in(doc: &mut diacraft_doc::Document, pages: &[PageUnits], region: Units) {
    let changed: Vec<(u32, &str, diacraft_doc::Cell)> = doc
        .pages
        .iter()
        .enumerate()
        .flat_map(|(at, page)| {
            let units = units_of_page(pages.get(at).copied().unwrap_or_default(), region);
            PAGE_LENGTHS.iter().filter_map(move |name| {
                let cell = page.sheet.cell(name)?;
                let unit = shown_unit(name, units, cell.unit.as_deref())?;
                Some((page.id, *name, cell.clone().with_unit(unit)))
            })
        })
        .collect();
    for (page, name, cell) in changed {
        if let Some(mut sheet) = doc.counted_mut(&diacraft_doc::SheetRef::Page(page)) {
            // A page that takes no cell keeps its inches, which is what it had.
            sheet.set_cell(&diacraft_doc::CellAddr::direct(name), cell).ok();
        }
    }
}

/// The units a page measures in that says `said`, in `region`.
fn units_of_page(said: PageUnits, region: Units) -> Unit {
    // The reader gives only the codes of units a page can measure in, which the engine reads as it reads a `U`.
    if let Some(code) = said.units {
        return crate::lengths::page_unit(code);
    }
    match said.paper.and_then(|(width, height)| paper::paper_family(width, height)).unwrap_or(region) {
        Units::Metric => Unit::Millimetre,
        Units::Us => Unit::InchFine,
    }
}

/// The unit the page-sheet cell `name`, shown in `held`, is to be shown in on a page that measures in `units`; `None` when it stays as it is.
fn shown_unit(name: &str, units: Unit, held: Option<&str>) -> Option<&'static str> {
    let metric = matches!(units, Unit::Millimetre | Unit::Centimetre | Unit::Metre | Unit::Kilometre);
    let wanted = match name {
        "DrawingScale" => Some(units.code()),
        _ if metric => matches!(held, Some("IN" | "IN_F")).then_some("MM"),
        // The paper side follows the units between the two forms of the inch or of the mile.
        "PageScale" => crate::lengths::tied_paper_unit(units, crate::lengths::page_unit(held.unwrap_or_default())).map(Unit::code),
        _ => None,
    };
    wanted.filter(|unit| held != Some(*unit))
}

/// The drawing's name for a file called `name`: its name less the extension that says what it is (in any case), or the name as it is.
pub(crate) fn stem_of(name: &str) -> &str {
    let lower = name.to_ascii_lowercase();
    NAME_ENDS.iter().find(|end| lower.ends_with(*end)).and_then(|end| name.get(..name.len().saturating_sub(end.len()))).unwrap_or(name)
}

/// [`stem_of`] for a file whose drawing was stored in `form`: a drawing inside an image is named without an image's type too, `.svg` or `.png`, whichever the file is called by
/// (the bytes decide what the file is, so a name may say the other).
fn stem_for(name: &str, form: diacraft_mxfile::Form) -> &str {
    let stem = stem_of(name);
    if stem != name || !matches!(form, diacraft_mxfile::Form::Svg | diacraft_mxfile::Form::Png) {
        return stem;
    }
    [".svg", ".png"]
        .iter()
        .find_map(|end| {
            let cut = name.len().checked_sub(end.len())?;
            name.get(cut..).filter(|tail| tail.eq_ignore_ascii_case(end)).and_then(|_| name.get(..cut))
        })
        .unwrap_or(name)
}

/// The limits of the read of a file of `file` bytes made under `reservation`: the memory the model may hold is what the reservation has left after the file, and never more than the
/// reader's own.
fn limits_of(reservation: &Reservation, file: usize) -> Limits {
    let own = Limits::default();
    Limits { max_model_bytes: model_room(reservation.bytes(), u64::try_from(file).unwrap_or(u64::MAX), own.max_model_bytes), ..own }
}

/// The bytes the model of a read may hold: what `reserved` leaves after the `file` it holds, and never more than the reader's own cap `own`. Integer code, small enough to prove: the
/// answer is at most `own` and at most `reserved`, it is nothing when the file is the whole reservation or more, and it never wraps.
pub(crate) fn model_room(reserved: u64, file: u64, own: u64) -> u64 {
    reserved.saturating_sub(file).min(own)
}

/// The kind of trouble a refusal of the reader is, for a read made beside `held` bytes that the process holds: a refusal for memory when something is held is that there is not enough
/// memory beside it (the file may open when nothing else is open), and not that the file is too big.
fn problem(e: &DrawioError, held: &HeldMemory) -> OpenProblem {
    if e.class == class::OUT_OF_MEMORY && held.total() > 0 {
        return OpenProblem::OutOfMemory;
    }
    match e.kind {
        // XML the reader refuses (a document type or an entity) is a file with XML the reader refuses, as `OpenProblem::Damaged` says.
        _ if e.class == class::ENTITY_REFUSED => OpenProblem::Damaged,
        ErrorKind::NotMine | ErrorKind::Refused => OpenProblem::NotAPackage,
        ErrorKind::TooBig => OpenProblem::TooBig,
        ErrorKind::Damaged => OpenProblem::Damaged,
    }
}

/// What a person is told when the file is not a drawing the reader opens: the reader's own words, which hold the class, numbers and escaped names and no content, and for a read that was
/// refused for memory beside what is held, what is held and what to do.
fn refused(e: &DrawioError, held: &HeldMemory, reads: u64) -> String {
    if e.class == class::OUT_OF_MEMORY && held.total() > 0 {
        return crate::nativefile::open::memory_beside(e.class, &e.words, held, reads);
    }
    match e.kind {
        // The reader's words are a sentence of their own: a library of shapes, a text encoding it does not read.
        ErrorKind::NotMine | ErrorKind::Refused => shown(&format!("{} ({})", e.words, e.class), 400),
        ErrorKind::TooBig => shown(&format!("this file is too big to open safely ({}): {}", e.class, e.words), 400),
        ErrorKind::Damaged => shown(&format!("this file is damaged ({}): {}", e.class, e.words), 400),
    }
}

#[cfg(test)]
mod units_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// The units the page-sheet cell `name` of page 1 of `doc` is shown in.
    fn shown_in(doc: &diacraft_doc::Document, name: &str) -> String {
        let res = diacraft_doc::Resolver::new(doc);
        let found = res.resolve(&diacraft_doc::SheetRef::Page(doc.pages.iter().next().unwrap().id), &diacraft_doc::CellAddr::direct(name));
        found.and_then(|f| f.value.cell.and_then(|c| c.unit.clone())).map(|u| u.to_string()).unwrap_or_default()
    }

    #[test]
    fn an_opened_drawing_measures_in_the_units_of_a_new_one() {
        // A page that says nothing of its units and has no paper size of a family (the region decides).
        let opened = || diacraft_mxfile::read(b"<mxfile><diagram name=\"p\"/></mxfile>", &Limits::default()).unwrap().doc;
        let names = ["PageWidth", "PageHeight", "PageScale", "DrawingScale", "PageLeftMargin", "PageBottomMargin"];
        let mut us = opened();
        let before: Vec<String> = names.iter().map(|name| shown_in(&us, name)).collect();
        show_in(&mut us, &[], crate::stencil::Units::Us);
        assert_eq!(names.map(|name| shown_in(&us, name)).to_vec(), before, "US units are the reader's inches");
        let mut metric = opened();
        let widths = |doc: &diacraft_doc::Document| {
            let res = diacraft_doc::Resolver::new(doc);
            let sheet = diacraft_doc::SheetRef::Page(doc.pages.iter().next().unwrap().id);
            res.resolve(&sheet, &diacraft_doc::CellAddr::direct("PageWidth")).and_then(|f| f.value.cell.and_then(|c| c.value.clone()))
        };
        let was = widths(&metric);
        show_in(&mut metric, &[], crate::stencil::Units::Metric);
        assert_eq!(names.map(|name| shown_in(&metric, name)).to_vec(), vec!["MM"; names.len()]);
        assert_eq!(widths(&metric), was, "the page is as large as it was");
    }

    #[test]
    fn the_import_finish_must_fit_beside_the_live_model_before_replacing_the_drawing() {
        use diacraft_testkit::mxfile::{mxfile, plain_page};
        use serde_json::json;

        const CHILD: &str = "DIACRAFT_TEST_IMPORT_FINISH_ROOM";
        if std::env::var_os(CHILD).is_none() {
            let run = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "drawiofile::tests::the_import_finish_must_fit_beside_the_live_model_before_replacing_the_drawing", "--nocapture"])
                .env(CHILD, "1")
                .output()
                .unwrap();
            assert!(run.status.success() && String::from_utf8_lossy(&run.stdout).contains("1 passed"), "{run:?}");
            eprintln!("{}", String::from_utf8_lossy(&run.stdout));
            return;
        }
        let cells = concat!(
            r#"<mxCell id="a" vertex="1" parent="1"><mxGeometry x="100" y="300" width="100" height="50" as="geometry"/></mxCell>"#,
            r#"<mxCell id="b" vertex="1" parent="1"><mxGeometry x="500" y="300" width="100" height="50" as="geometry"/></mxCell>"#,
            r#"<mxCell id="e" edge="1" parent="1" source="a" target="b" style="edgeStyle=orthogonalEdgeStyle;exitX=0;exitY=0.5;entryX=0;entryY=0.5;"><mxGeometry relative="1" as="geometry"/></mxCell>"#,
        );
        let bytes = mxfile(&[plain_page("p", cells)]).into_bytes();
        let mut read = diacraft_mxfile::read(&bytes, &Limits::default()).unwrap();
        // The open shows the pages in the system's units before the finish is measured, so the measure of this test holds them too.
        show_in(&mut read.doc, &read.report.page_units, crate::template::system_units());
        let room = read.report.model_bytes + bytes.len() as u64;
        let raw = diacraft_sheetxml::model::held_bytes_of([&read.doc], u64::MAX);
        let mut page = read.doc.clone();
        let id = page.first_foreground_page().unwrap().id;
        let top = diacraft_calc::commit_in(&mut page, &Default::default(), crate::measure::eval_options(), diacraft_calc::Scope::Page(id));
        let (finished, peaks) = room::Room::measure(&mut read.doc, &read.report);
        assert_eq!(finished.routed, 1);
        let finish_peak = peaks.values.max(peaks.routing);
        let desktop_exact = room.max(finish_peak);
        let unattended_exact = room.max(finish_peak + bytes.len() as u64);
        assert_eq!(peaks.values, raw + top.stats.bytes_peak);
        assert!(peaks.values > room && peaks.routing > room);
        assert!(peaks.routing_scratch > 0);
        // The first pass dominates this file's overall peak. Isolate the subsequent production route pass to test its own admission boundary.
        for (limit, fits) in [(peaks.routing - 1, false), (peaks.routing, true)] {
            let mut routed = page.clone();
            let meter = room::Room::new(&routed, limit).unwrap();
            let mut steps = diacraft_calc::Budget::DEFAULT_STEPS - top.stats.steps;
            let count = meter.enter(|| finish::route(&mut routed, None, &read.report, &[id], &mut steps));
            assert_eq!(meter.accepted(&routed), fits, "route allowance {limit}");
            if fits {
                assert_eq!(count, 1);
                assert_eq!(routed, read.doc);
            }
        }
        drop(page);
        println!(
            "{} input bytes, {} reader model bytes, values peak {}, routing peak {} ({} scratch), desktop reservation {}, unattended reservation {}",
            bytes.len(),
            read.report.model_bytes,
            peaks.values,
            peaks.routing,
            peaks.routing_scratch,
            desktop_exact,
            unattended_exact
        );
        drop(read);
        let mut s = Session::new();
        s.execute("file.new", &json!({})).unwrap();
        s.execute("page.add", &json!({"name":"Keep"})).unwrap();
        let old = s.document().unwrap().clone();
        let revision = s.revision();
        let old_undo = s.history().unwrap().undo_len();
        let path = std::env::temp_dir().join(format!("diacraft-finish-{}.drawio", std::process::id()));
        std::fs::write(&path, &bytes).unwrap();
        let free = crate::memory::read_limits().max_memory;
        let old_held = crate::memory::held();
        let held = crate::memory::Hold::new(free - room);
        let desktop = s.execute("file.open", &json!({"path":path}));
        let unattended = read_unattended(&bytes, "two boxes");
        assert!(desktop.is_err() && unattended.is_err(), "both finish paths must refuse a budget that fits only the reader");
        assert!(desktop.unwrap_err().to_string().contains("out_of_memory"));
        assert!(unattended.unwrap_err().contains("out_of_memory"));
        assert_eq!(s.document(), Some(&old));
        assert_eq!(s.revision(), revision);
        assert_eq!(s.history().unwrap().undo_len(), old_undo);
        assert_eq!(crate::memory::held() - held.bytes(), old_held, "the failed import released its reservation and preserved the old session hold");
        assert_eq!(crate::memory::reserved(), 0);

        held.set(free - (desktop_exact - 1));
        assert!(s.execute("file.open", &json!({"path":path})).unwrap_err().to_string().contains("out_of_memory"));
        assert_eq!(s.document(), Some(&old));
        assert_eq!(s.revision(), revision);
        held.set(free - (unattended_exact - 1));
        assert!(read_unattended(&bytes, "two boxes").unwrap_err().contains("out_of_memory"));
        held.set(free - unattended_exact);
        let (unattended, info) = read_unattended(&bytes, "two boxes").unwrap().unwrap();
        assert_eq!((info.routed, info.left_unrouted), (1, 0));
        held.set(free - desktop_exact);
        let opened = s.execute("file.open", &json!({"path":path})).unwrap();
        assert_eq!(opened["imported"]["routed"], 1);
        assert_eq!(s.document().unwrap().pages, unattended.pages);
        std::fs::remove_file(&path).unwrap();
        drop(held);
        s.execute("shape.move", &json!({"ids":[1], "dx":1.0, "dy":0.5})).unwrap();
        s.execute("edit.undo", &json!({})).unwrap();
        assert_eq!(s.document().unwrap().pages, unattended.pages);
    }

    /// What the finish needs beside the model is found from the formulas of a drawing before it is worked out (`diacraft_calc::commit_scratch_estimate`), for each kind
    /// of drawing the counted tests read and at three sizes, and **is never over what the finish needs** (the model and the most the evaluator holds for a page, [`room::Room::measure`]):
    /// a drawing the estimate refuses is a drawing the finish would have refused. For a kind of shapes with no text it is within a quarter of it at 33 shapes; for a kind with text
    /// it counts the formats of one run, so it is closer to a half to nine tenths (the figures are printed).
    #[test]
    fn the_estimate_of_a_finish_is_never_over_what_the_finish_needs_for_each_kind_of_drawing() {
        const SHAPES_WITH_NO_TEXT: [&str; 10] = ["rect", "ellipse", "curves", "rounded", "standin", "layers", "picture", "lines", "group", "glued"];
        for kind in diacraft_testkit::mxfile::COUNTED_KINDS {
            for n in [1usize, 8, 33] {
                let source = diacraft_testkit::mxfile::counted_file(kind, n);
                let mut read = diacraft_mxfile::read(source.as_bytes(), &Limits::default()).unwrap();
                show_in(&mut read.doc, &read.report.page_units, crate::template::system_units());
                let held = diacraft_sheetxml::model::held_bytes_of([&read.doc], u64::MAX);
                let estimate = read
                    .doc
                    .pages
                    .iter()
                    .map(|p| diacraft_calc::commit_scratch_estimate(&read.doc, diacraft_calc::Scope::Page(p.id)))
                    .max()
                    .unwrap_or(0);
                let (_, peak) = room::Room::measure(&mut read.doc, &read.report);
                let need = peak.values.max(peak.routing);
                let scratch = need.saturating_sub(held);
                println!(
                    "ESTIMATE {kind:9} n={n:3}: model {held:9}, scratch {scratch:9}, estimated {estimate:9} ({:.3} of it)",
                    estimate as f64 / scratch.max(1) as f64
                );
                assert!(held + estimate <= need, "{kind} x {n}: the estimate {estimate} and the model {held} are over what the finish needs, {need}");
                if n == 33 && SHAPES_WITH_NO_TEXT.contains(&kind) {
                    assert!(
                        estimate * 4 >= scratch * 3,
                        "{kind} x {n}: the estimate {estimate} is under three quarters of the {scratch} the finish holds beside the model"
                    );
                }
                // A text of several runs (five `Character` rows) is read by its rows: the estimate was 0.39 of the scratch.
                if n == 33 && kind == "html" {
                    assert!(
                        estimate * 4 >= scratch * 3,
                        "{kind} x {n}: the estimate {estimate} is under three quarters of the {scratch} the finish holds beside the model"
                    );
                }
            }
        }
    }

    #[test]
    fn the_finish_reuses_its_model_count_across_pages_and_preserves_partial_step_results() {
        use diacraft_sheetxml::model::whole_walks;
        use diacraft_testkit::mxfile::{mxfile, plain_page};

        let cell = r#"<mxCell id="a" vertex="1" parent="1"><mxGeometry x="2" y="3" width="20" height="10" as="geometry"/></mxCell>"#;
        let pages: Vec<_> = (0..6).map(|i| plain_page(&format!("p{i}"), cell)).collect();
        let mut read = diacraft_mxfile::read(mxfile(&pages).as_bytes(), &Limits::default()).unwrap();
        let mut doc = read.doc.clone();
        let walks = whole_walks();
        let normal = finish_reserved(&mut doc, &mut read.report, u64::MAX).unwrap();
        assert_eq!(whole_walks() - walks, 1, "one initial model count for all six pages");
        let mut reference = read.doc.clone();
        assert_eq!(normal, finish(&mut reference, &read.report));
        assert_eq!(doc, reference);
        let mut partial = read.doc.clone();
        let room = room::Room::new(&partial, u64::MAX).unwrap();
        let limited = room.enter(|| finish_within(&mut partial, &read.report, 0));
        assert_eq!(limited.values_left, 6);
        assert!(room.accepted(&partial));
        assert_eq!(partial, read.doc);
    }

    #[test]
    fn the_drawio_file_cap_only_refuses_a_file_claimed_by_its_bytes() {
        use diacraft_testkit::package::{PageSpec, VsdxBuilder};

        let drawing = b"<mxfile/>";
        let limits = Limits { max_file_bytes: drawing.len() as u64, ..Limits::default() };
        assert!(read_unattended_with(drawing, "drawing.bin", &limits, u64::MAX).unwrap().is_some());
        let refusal = read_unattended_with(b"<mxfile/> ", "drawing.bin", &limits, u64::MAX).unwrap_err();
        assert_eq!(refusal.class, class::TOO_LARGE);

        let vsdx = VsdxBuilder::new().page(PageSpec::new(1, "p")).build();
        for other in [vsdx.as_slice(), b"<unknown/>"] {
            assert!(other.len() > drawing.len());
            assert!(read_unattended_with(other, "drawing.drawio", &limits, u64::MAX).unwrap().is_none());
        }
    }

    /// The reader's charge for a drawing of pages of small shapes is at least what the finish needs beside the model (the engine's count of it and the evaluator's scratch
    /// for one page), at every number of pages: the reader's budget is the first to refuse (`unattended_read_counts_the_input_beside_the_model`'s control, held at more than eight).
    #[test]
    fn pages_of_small_shapes_are_charged_at_least_what_the_finish_needs_at_every_count() {
        for n in [1usize, 2, 8, 33] {
            let source = diacraft_testkit::mxfile::counted_file("pages", n);
            let mut read = diacraft_mxfile::read(source.as_bytes(), &Limits::default()).unwrap();
            let model = read.report.model_bytes;
            let (_, peak) = room::Room::measure(&mut read.doc, &read.report);
            assert!(model >= peak.values.max(peak.routing), "{n} pages: reader {model}, finish {peak:?}");
        }
    }

    /// For a drawing of a few shapes of each kind the counted-memory test reads, the charge is at least the engine's own count of the model (`held_bytes_of`): the reader
    /// never takes a drawing the engine's count refuses for the memory it holds. At 129 shapes as well, where `curves` was charged 4 percent under the count (the
    /// engine prices each cell of a row, and the reader priced it by the node alone); the count grows to the figure it keeps at a large size and the base the reader charges once
    /// matters less. (The memory the finish needs beside the model is [`a_drawing_whose_finish_needs_more_than_the_room_is_refused_before_any_page_is_worked_out`]'s.)
    #[test]
    fn the_charge_for_each_kind_of_drawing_is_at_least_the_engines_count_of_its_model() {
        for kind in diacraft_testkit::mxfile::COUNTED_KINDS {
            for n in [4usize, 129] {
                let source = diacraft_testkit::mxfile::counted_file(kind, n);
                let read = diacraft_mxfile::read(source.as_bytes(), &Limits::default()).unwrap();
                let held = diacraft_sheetxml::model::held_bytes_of([&read.doc], u64::MAX);
                assert!(read.report.model_bytes >= held, "{kind} x {n}: charged {}, the engine counts {held}", read.report.model_bytes);
            }
        }
    }

    /// A drawing of many shapes of one kind whose finish needs more than the room is refused **before the finish starts** (and so is a drawing of labels of several runs, `html`). The reader charges the model, and the finish
    /// needs the model and the memo of the evaluator beside it (1.2 to 2.5 times the model for a page of one kind, measured by [`room::Room::measure`]): a room the reader's charge fits and
    /// the finish does not was found out when the evaluator ran out of it, after it had worked its first cells. Each case gives the room as a share of the finish's need (the share the
    /// estimate of the finish reaches for the kind: a text's formats are counted by what one run holds, so a page of text is held less closely than a page of shapes with none), and
    /// asks for the words of the refusal, for no cell worked out, and for the drawing to open in the room the finish needs.
    #[test]
    fn a_drawing_whose_finish_needs_more_than_the_room_is_refused_before_any_page_is_worked_out() {
        for (kind, share) in [("rect", 92u64), ("curves", 95), ("label", 85), ("html", 85)] {
            let source = diacraft_testkit::mxfile::counted_file(kind, 33);
            let mut read = diacraft_mxfile::read(source.as_bytes(), &Limits::default()).unwrap();
            show_in(&mut read.doc, &read.report.page_units, crate::template::system_units());
            let charge = read.report.model_bytes;
            let (finished, peak) = room::Room::measure(&mut read.doc, &read.report);
            let need = peak.values.max(peak.routing);
            assert_eq!(finished.values_left, 0, "{kind}: the finish works every page out");
            let room = need / 100 * share;
            assert!(charge <= room && room < need, "{kind}: the reader charges {charge}, which the room {room} holds, and the finish needs {need}");

            diacraft_calc::work::reset();
            let limits = Limits { max_model_bytes: room, ..Limits::default() };
            let Err(refusal) = read_unattended_with(source.as_bytes(), "page", &limits, room) else {
                panic!("{kind}: a finish that needs more than the room is refused");
            };
            assert_eq!(refusal.class, class::OUT_OF_MEMORY, "{kind}: {refusal}");
            assert!(refusal.words.contains("more memory to calculate its values and route its connectors"), "{kind}: {refusal}");
            assert_eq!(diacraft_calc::work::commits(), 0, "{kind}: the refusal came with no page worked out");

            // The room the finish needs is enough: the refusal is not made for a drawing that fits.
            let limits = Limits { max_model_bytes: need, ..Limits::default() };
            let opened = read_unattended_with(source.as_bytes(), "page", &limits, need).map_err(|e| e.words).unwrap();
            assert!(opened.is_some(), "{kind}: the drawing opens in the room its finish needs ({need})");
            assert!(diacraft_calc::work::commits() >= 1, "{kind}: and its page is worked out");
        }
    }

    #[test]
    fn unattended_read_counts_the_input_beside_the_model() {
        // Run with a ledger of our own, including when libtest runs other tests in parallel.
        const CHILD: &str = "DIACRAFT_TEST_UNATTENDED_READ_ROOM";
        if std::env::var_os(CHILD).is_none() {
            let run = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "drawiofile::tests::unattended_read_counts_the_input_beside_the_model", "--nocapture"])
                .env(CHILD, "1")
                .output()
                .unwrap();
            assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
            return;
        }
        // Each page needs scratch for only one box. Enough pages make the reader's model charge the binding phase for this control.
        use diacraft_testkit::mxfile::{mxfile, plain_page};
        let cell = r#"<mxCell id="a" vertex="1" parent="1"><mxGeometry x="2" y="3" width="20" height="10" as="geometry"/></mxCell>"#;
        let pages: Vec<_> = (0..8).map(|i| plain_page(&format!("p{i}"), cell)).collect();
        let source = mxfile(&pages);
        let input = source.as_bytes();
        let mut read = diacraft_mxfile::read(input, &Limits::default()).unwrap();
        let model = read.report.model_bytes;
        let (_, peak) = room::Room::measure(&mut read.doc, &read.report);
        assert!(model >= peak.values.max(peak.routing), "reader {model}, finish {peak:?}");
        drop(read);
        let room = model + input.len() as u64;
        let held = crate::memory::Hold::new(diacraft_vsdx::MAX_MEMORY - room);
        assert!(read_unattended(input, "private.drawio").unwrap().is_some());
        held.set(held.bytes() + 1);
        let refusal = read_unattended(input, "private.drawio").expect_err("one byte too little for the file and model together");
        assert!(refusal.contains("not enough memory beside what is open (out_of_memory)") && !refusal.contains("private"), "{refusal}");
        assert!(refusal.contains("for its shapes"), "the reader refused the model before the finish: {refusal}");
    }

    #[test]
    fn the_model_may_hold_what_the_reservation_leaves_after_the_file_and_never_more_than_the_readers_cap() {
        const OWN: u64 = 1 << 30;
        assert_eq!(model_room(2_600_000_000, 1_000, OWN), OWN, "room to spare: the reader's cap");
        assert_eq!(model_room(1_500_000_000, 700_000_000, OWN), 800_000_000, "less room than the cap: what is left after the file");
        assert_eq!(model_room(1_000, 1_000, OWN), 0, "a file that is the whole reservation leaves nothing");
        assert_eq!(model_room(1_000, 5_000, OWN), 0, "and one past it does not wrap");
        assert_eq!(model_room(u64::MAX, 0, OWN), OWN);
        assert_eq!(model_room(0, u64::MAX, OWN), 0);
    }

    #[test]
    fn the_name_of_a_drawing_is_its_file_less_the_extension_that_says_what_it_is_in_any_case() {
        for (file, stem) in [
            ("flow.drawio", "flow"),
            ("flow.DRAWIO", "flow"),
            ("flow.dio", "flow"),
            ("flow.xml", "flow"),
            ("flow.drawio.png", "flow"),
            ("flow.drawio.SVG", "flow"),
            ("a.b.drawio", "a.b"),
            ("flow.drawio.drawio", "flow.drawio"),
            ("flow", "flow"),
            ("flow.vsdx", "flow.vsdx"),
            (".drawio", ""),
            ("é.drawio", "é"),
            ("", ""),
        ] {
            assert_eq!(stem_of(file), stem, "{file}");
        }
    }
}
