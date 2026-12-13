//! Pasted diagram XML: the cells another diagram editor copies as text,
//! read by the reader of its files (`diacraft_mxfile`) into a drawing of their own, finished as an opened file is (`drawiofile::finish`), and taken as a copy of that
//! drawing's first page in the shapes format of the clipboard, so that a paste brings them as it brings another drawing's.
//!
//! Our rule. *What is claimed.* Text whose first characters are a model's root, in one of three forms: the model percent-encoded as a URI component
//! (`%3CmxGraphModel` or `%3Cmxfile`, either case of the hexadecimal digits, after white space), the model's XML itself (its root `mxGraphModel`, `mxfile` or
//! `diagram` after an XML declaration, comments and white space, as the reader's sniff finds it), and HTML whose text, as it reads, is either of those. Nothing else
//! is claimed: text that only looks like XML (another root, a library of shapes, an SVG) is the text it is, and HTML that is not a diagram is HTML.
//!
//! Our rule. *Refusal.* A claimed text that the reader will not read (XML that does not parse, an encoding broken in its `%` escapes, a model past a
//! budget) is **refused, and the paste ends there**: it is never pasted as the text it was. A model that is no diagram after all (the reader's
//! `NotMine`) is the text it is. A diagram with no shapes is nothing to paste.
//!
//! Our rule. *Budgets.* At most [`MAX_DRAWIO_BYTES`] of text, before it is decoded; the decoding of the `%` escapes is one pass whose output is never
//! longer than its input; the reader's caps on XML depth (64 elements) and cells (the most a copy holds, [`MAX_COPY_SHAPES`](crate::draw::MAX_COPY_SHAPES)), and a
//! budget of work in proportion to the bytes ([`WORK_PER_BYTE`]); its model within the memory a brief read may take. Only the first page is pasted; the others are
//! read within the same budgets and named in a note.

use std::sync::Arc;

use diacraft_mxfile::{ErrorKind, Limits, Read as Drawing};

use super::{Content, External, Read};
use crate::drawiofile::{Imported, finish, swap_library_shapes, what_changed};

/// The most bytes of diagram XML a paste reads, as text or as HTML, encoded or not.
pub const MAX_DRAWIO_BYTES: usize = 16 * 1024 * 1024;

/// The reader's steps of work a paste may take for each byte of its text: a model costs about four a byte (`diacraft_mxfile::limits::MAX_READ_WORK`), and twice
/// that leaves room for a compressed page, whose bytes inflate to more.
pub const WORK_PER_BYTE: u64 = 8;

/// The fewest steps of work a paste of a short text may take.
const MIN_WORK: u64 = 1_000_000;

/// The most memory the model of a pasted diagram may hold: a quarter of what an opened file's may.
const MAX_MODEL_BYTES: u64 = diacraft_mxfile::limits::MAX_MODEL_BYTES / 4;

/// The roots of a model in their encoded form, in lower case: an encoded `<` and the name.
const ENCODED_ROOTS: [&str; 2] = ["%3cmxgraphmodel", "%3cmxfile"];

/// How a claimed text holds its model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Form {
    /// Percent-encoded as a URI component.
    Encoded,
    /// The XML as it is.
    Bare,
}

/// Whether `text` holds a diagram's model, and in which form. Looks at no more than the reader's sniff does.
pub(super) fn claim(text: &str) -> Option<Form> {
    let head = text.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
    if ENCODED_ROOTS.iter().any(|root| starts_encoded(head, root)) {
        return Some(Form::Encoded);
    }
    match diacraft_mxfile::sniff(head.as_bytes()) {
        Some(diacraft_mxfile::Kind::Document | diacraft_mxfile::Kind::Page) => Some(Form::Bare),
        _ => None,
    }
}

/// Whether `head` begins with `root` (lower case) in either case, followed by what may follow an element's name in its encoded form: an escape (`%3E`, `%20`,
/// `%2F`, a line end) and nothing else, so that `%3CmxfileX` is not a root.
fn starts_encoded(head: &str, root: &str) -> bool {
    let Some(start) = head.get(..root.len()) else { return false };
    if !start.eq_ignore_ascii_case(root) {
        return false;
    }
    head.get(root.len()..).is_some_and(|rest| rest.starts_with('%'))
}

/// The limits of the read of a pasted model of `bytes` bytes.
pub(crate) fn limits_for(bytes: usize, model_room: u64) -> Limits {
    let own = Limits::default();
    let size = u64::try_from(bytes).unwrap_or(u64::MAX);
    let cap = u64::try_from(MAX_DRAWIO_BYTES).unwrap_or(u64::MAX);
    Limits {
        max_file_bytes: cap,
        max_page_text: own.max_page_text.min(cap.saturating_mul(2)),
        max_file_text: own.max_file_text.min(cap.saturating_mul(4)),
        max_shapes_per_page: own.max_shapes_per_page.min(crate::draw::MAX_COPY_SHAPES),
        max_read_work: size.saturating_mul(WORK_PER_BYTE).max(MIN_WORK).min(own.max_read_work),
        max_model_bytes: model_room.min(MAX_MODEL_BYTES),
        ..own
    }
}

/// Reads `text`, which [`claim`] found in `form`: `Ok(None)` when it is no diagram after all (the caller takes it as what it is), else the shapes of its first page,
/// nothing for a diagram with none, or a refusal in words that hold none of its content.
pub(super) fn read(text: &str, form: Form) -> Result<Option<Read>, String> {
    if text.len() > MAX_DRAWIO_BYTES {
        return Err(format!("the diagram is larger than the {} MiB a paste takes", MAX_DRAWIO_BYTES / (1024 * 1024)));
    }
    let decoded;
    let xml = match form {
        Form::Bare => text.trim(),
        Form::Encoded => {
            // White space around it is no part of the encoding; inside it, it is a broken one.
            decoded = diacraft_mxfile::decode::uri_decode(text.trim().as_bytes())
                .map_err(|_| "the diagram on the clipboard cannot be pasted: its encoding is broken".to_owned())?;
            decoded.as_str()
        }
    };
    let reservation = crate::memory::reserve_read_brief();
    let limits = limits_for(xml.len(), reservation.bytes());
    let Drawing { mut doc, mut report } = match diacraft_mxfile::read(xml.as_bytes(), &limits) {
        Ok(read) => read,
        Err(e) if e.kind == ErrorKind::NotMine => return Ok(None),
        Err(e) => return Err(crate::text::shown(&format!("the diagram on the clipboard cannot be pasted ({}): {}", e.class, e.words), 400)),
    };
    // The library shapes the reader marked become instances of their masters, as an opened file's do (S-R50).
    swap_library_shapes(&mut doc, &mut report, reservation.bytes());
    let finished = finish(&mut doc, &report);
    let mut imported = Imported::from_report("", &report, &finished);
    // Every connector a paste routes is routed: that is no news, as it is for an opened file whose bends the person saw elsewhere.
    imported.routed = 0;
    let mut notes = what_changed(&imported);
    let Some(page) = doc.first_foreground_page().map(|page| page.id) else { return Ok(Some(Read::Nothing(None))) };
    let others = doc.pages.iter().filter(|p| !p.background && p.id != page).count();
    if others > 0 {
        let s = if others == 1 { "" } else { "s" };
        notes.push(format!(
            "Only the first page of the diagram was pasted; {others} other page{s} {} left out.",
            if others == 1 { "was" } else { "were" }
        ));
    }
    let ids = crate::draw::page_shapes(&doc, page).map_err(|problem| problem.message)?;
    if ids.is_empty() {
        return Ok(Some(Read::Nothing(Some("the diagram on the clipboard holds no shapes".to_owned()))));
    }
    let refused = |why: String| format!("the diagram on the clipboard cannot be pasted: {why}");
    let copy = crate::draw::copy_shapes(&doc, page, &ids).map_err(|problem| refused(problem.message))?;
    let fragment = copy.to_fragment().map_err(|problem| refused(problem.message))?;
    Ok(Some(Read::Content(Box::new(External { content: Content::Shapes(Arc::from(fragment)), notes }))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_root_is_claimed_in_its_forms_and_nothing_else_is() {
        for (text, form) in [
            ("%3CmxGraphModel%3E%3Croot%3E", Some(Form::Encoded)),
            ("  \r\n%3cmxgraphmodel%20dx%3D%220%22", Some(Form::Encoded)),
            ("%3Cmxfile%20host%3D%22x%22%3E", Some(Form::Encoded)),
            ("%3CmxfileX%3E", None),
            ("%3CmxGraphModel", None),
            ("%3Cdiv%3E", None),
            ("<mxGraphModel><root/></mxGraphModel>", Some(Form::Bare)),
            ("<?xml version=\"1.0\"?>\n<!-- a -->\n<mxfile><diagram/></mxfile>", Some(Form::Bare)),
            ("\u{FEFF}<diagram name=\"a\"/>", Some(Form::Bare)),
            ("<mxlibrary>[]</mxlibrary>", None),
            ("<svg xmlns=\"http://www.w3.org/2000/svg\"/>", None),
            ("<note>hi</note>", None),
            ("mxGraphModel", None),
            ("", None),
        ] {
            assert_eq!(claim(text), form, "{text:?}");
        }
    }

    #[test]
    fn the_budgets_grow_with_the_bytes_and_never_pass_the_readers() {
        let own = Limits::default();
        let small = limits_for(10, u64::MAX);
        assert_eq!(small.max_read_work, MIN_WORK);
        assert_eq!(small.max_model_bytes, MAX_MODEL_BYTES);
        assert_eq!(small.max_shapes_per_page, crate::draw::MAX_COPY_SHAPES);
        assert_eq!(limits_for(1_000_000, 0).max_read_work, 8_000_000);
        assert_eq!(limits_for(1_000_000, 0).max_model_bytes, 0);
        assert!(limits_for(usize::MAX, u64::MAX).max_read_work <= own.max_read_work);
        assert_eq!(small.max_xml_depth, own.max_xml_depth);
    }
}
