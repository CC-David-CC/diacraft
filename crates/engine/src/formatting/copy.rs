//! The rich text of selected label text (and "What DiaCraft
//! would write"): what a copy of a range of a shape's characters offers. The plain text, Rich Text Format made from the
//! `Character` and `Paragraph` rows of the runs the range covers ([`rtf`]), and an HTML fragment of the same runs ([`html`]) for a browser, which has no rich
//! text type. Nothing here touches a clipboard and nothing changes the drawing: the window writes the offers.
//!
//! Our rule. *What is copied.* The characters `start..end` of the text the shape shows (its own, or its master's), counted as
//! `shape.set_text` counts them, and **the value a field shows when the selection covers its place**: a field between two characters selected, and a field at the
//! very start or end of the text when the selection reaches that end, so that Select All copies what the label shows. A range with no characters offers nothing.
//! A control character other than a line feed and a tab, and U+2029, which draw nothing, are left out of all three offers.
//!
//! Our rule. *What the rich offers keep.* The font, size, colour, bold, italic and underline of each run, and each paragraph's alignment and
//! reading direction, read as the renderer and the ribbon's controls read the cells (`look.rs`). A paragraph has the format in force where its line feed stands
//! Bullets, indents, spacing, tab stops, strikethrough, the letter case, superscript and subscript are not kept. The characters are the stored ones.
//!
//! Our rule. *Budgets.* The rich offers are left out, with a note, and the plain text stands alone, for a selection of more than
//! [`MAX_TEXT_CHARS`] characters, one that uses more than [`MAX_COPY_ROWS`] rows of either section, or an offer past [`MAX_RICH_BYTES`].

mod html;
mod rtf;

use std::collections::HashMap;

use diacraft_doc::{Document, ShapeRef, SheetRef, TextPart};
use diacraft_fonts::FontDb;
use diacraft_render::with_face_reader;

use super::face::{Faces, query_fonts};
use super::look::{Reader, eval_ctx, paragraph_props, run_props};
use super::text::{check_range, single, total_chars};
use super::{Align, Direction, Rgb};
use crate::draw::{MAX_TEXT_CHARS, Problem, replaced, shown_parts};

/// The most bytes of the rich text, and of the HTML.
pub const MAX_RICH_BYTES: usize = 8 * 1024 * 1024;
/// The most different `Character` rows, and `Paragraph` rows, a copy reads.
pub const MAX_COPY_ROWS: usize = 4_096;

/// What a copy of a range of a shape's characters offers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextOffers {
    /// The characters copied, with line feeds between lines; empty when there is nothing to copy.
    pub text: String,
    /// Rich Text Format, all ASCII; `None` when there is nothing to copy or it was left out ([`TextOffers::notes`]).
    pub rtf: Option<String>,
    /// An HTML fragment in UTF-8 of `p` and `pre` elements with inline styles; `None` as for `rtf`. A Windows window wraps it in `HTML Format`'s header.
    pub html: Option<String>,
    /// What was left out, in words.
    pub notes: Vec<String>,
}

/// The format of a run, as the two writers take it.
#[derive(Clone, Debug, PartialEq)]
struct CharLook {
    /// The face's name as the document or the theme gives it; empty where there is none.
    font: String,
    /// Points.
    size: f64,
    color: Rgb,
    bold: bool,
    italic: bool,
    underline: bool,
}

/// Characters of one format.
#[derive(Clone, Debug, PartialEq)]
struct Piece {
    /// Its place in [`Rich::looks`].
    look: usize,
    text: String,
}

/// A paragraph, or the part of one the range covers.
#[derive(Clone, Debug, PartialEq)]
struct Para {
    align: Align,
    rtl: bool,
    pieces: Vec<Piece>,
}

impl Para {
    /// The side the lines stand on. `HorzAlign` 0 is the start of a line, which is the right of a right-to-left one, and 2 its end.
    fn side(&self) -> Align {
        match (self.align, self.rtl) {
            (Align::Left, true) => Align::Right,
            (Align::Right, true) => Align::Left,
            (align, _) => align,
        }
    }
}

/// The runs and paragraphs copied.
#[derive(Clone, Debug, Default, PartialEq)]
struct Rich {
    looks: Vec<CharLook>,
    paragraphs: Vec<Para>,
}

/// Characters of one `Character` row in one paragraph.
struct Stretch {
    /// The paragraph, counted from the start of the text.
    paragraph: usize,
    row: u32,
    text: String,
}

/// What a walk of a text gathers for a range.
#[derive(Default)]
struct Gathered {
    plain: String,
    stretches: Vec<Stretch>,
    /// The first and the last paragraph the range touches; `None` until a character of it is met.
    paragraphs: Option<(usize, usize)>,
    /// The `Paragraph` row of each of them, in order.
    pp_rows: Vec<u32>,
    /// How many characters were kept.
    kept: usize,
}

impl Gathered {
    /// A character of the range, or of a field it covers, in `paragraph` and set in the `Character` row `row`.
    fn take(&mut self, c: char, paragraph: usize, row: u32, field: bool) {
        // What draws nothing is not copied.
        if !matches!(c, '\n' | '\t') && (c.is_control() || c == '\u{2029}') {
            return;
        }
        self.plain.push(c);
        self.kept = self.kept.saturating_add(1);
        let (first, last) = self.paragraphs.unwrap_or((paragraph, paragraph));
        // A line feed of the text ends its paragraph, and the one after it is touched. A field's is a break inside the paragraph.
        let ends = c == '\n' && !field;
        self.paragraphs = Some((first, last.max(if ends { paragraph.saturating_add(1) } else { paragraph })));
        if ends || self.kept > MAX_TEXT_CHARS {
            return;
        }
        let c = if c == '\n' { '\u{2028}' } else { c };
        match self.stretches.last_mut() {
            Some(stretch) if stretch.paragraph == paragraph && stretch.row == row => stretch.text.push(c),
            _ => self.stretches.push(Stretch { paragraph, row, text: c.to_string() }),
        }
    }

    /// The paragraph `paragraph` ends, with the `Paragraph` row `row` in force.
    fn end_of(&mut self, paragraph: usize, row: u32) {
        if self.paragraphs.is_some_and(|(first, last)| (first..=last).contains(&paragraph)) && self.pp_rows.len() <= MAX_TEXT_CHARS {
            self.pp_rows.push(row);
        }
    }
}

/// Whether the range `start..end` (not empty) of a text of `total` characters covers a field that stands before character `at`: between two characters of
/// the range, or at an end of the text the range reaches.
fn covers_field(at: usize, start: usize, end: usize, total: usize) -> bool {
    (at > start || (at == 0 && start == 0)) && (at < end || (at == total && end == total))
}

/// One pass over the parts of a text for the characters `start..end`, `start` below `end`.
fn gather(parts: &[TextPart], start: usize, end: usize, total: usize) -> Gathered {
    let mut found = Gathered::default();
    let (mut run, mut para, mut at, mut paragraph) = (0_u32, 0_u32, 0_usize, 0_usize);
    for part in parts {
        match part {
            TextPart::Cp(ix) => run = *ix,
            TextPart::Pp(ix) => para = *ix,
            TextPart::Fld { text, .. } if covers_field(at, start, end, total) => {
                for c in text.chars() {
                    found.take(c, paragraph, run, true);
                }
            }
            TextPart::Chars(chars) => {
                for c in chars.chars() {
                    if (start..end).contains(&at) {
                        found.take(c, paragraph, run, false);
                    }
                    if c == '\n' {
                        found.end_of(paragraph, para);
                        paragraph = paragraph.saturating_add(1);
                    }
                    at = at.saturating_add(1);
                }
            }
            _ => {}
        }
    }
    // The last paragraph has no line feed: the row in force at the end of the text is its own.
    found.end_of(paragraph, para);
    found
}

/// The place of `row`'s value in `list`, read by `read` the first time the row is met.
fn once<T>(places: &mut HashMap<u32, usize>, list: &mut Vec<T>, row: u32, read: impl FnOnce() -> T) -> usize {
    *places.entry(row).or_insert_with(|| {
        list.push(read());
        list.len().saturating_sub(1)
    })
}

/// How many different rows `rows` names, counted no further than one past [`MAX_COPY_ROWS`].
fn distinct(rows: impl Iterator<Item = u32>) -> usize {
    let mut seen = std::collections::HashSet::new();
    for row in rows {
        seen.insert(row);
        if seen.len() > MAX_COPY_ROWS {
            break;
        }
    }
    seen.len()
}

/// The runs and paragraphs of what was gathered, with the cells of their rows read.
fn rich_of(doc: &Document, at: &ShapeRef, found: &Gathered, fonts: &FontDb) -> Rich {
    let mut ctx = eval_ctx();
    let reader = Reader::new(doc, &mut ctx);
    let sheet = SheetRef::Shape(at.clone());
    let first = found.paragraphs.map_or(0, |(first, _)| first);
    with_face_reader(doc, |names| {
        let named = |shape: &ShapeRef, run: u32| names.named_font(shape, run);
        let faces = Faces::new(&named, fonts);
        let (mut paragraph_places, mut paragraphs_read) = (HashMap::new(), Vec::new());
        let mut rich = Rich::default();
        for row in &found.pp_rows {
            let place = once(&mut paragraph_places, &mut paragraphs_read, *row, || paragraph_props(&reader, &sheet, *row));
            if let Some(props) = paragraphs_read.get(place) {
                rich.paragraphs.push(Para { align: props.align, rtl: props.direction == Direction::RightToLeft, pieces: Vec::new() });
            }
        }
        let mut look_places = HashMap::new();
        for stretch in &found.stretches {
            let look = once(&mut look_places, &mut rich.looks, stretch.row, || {
                let run = run_props(&reader, &faces, at, stretch.row);
                CharLook {
                    font: run.font.unwrap_or_default(),
                    size: run.size,
                    color: run.color,
                    bold: run.style & 1 != 0,
                    italic: run.style & 2 != 0,
                    underline: run.style & 4 != 0,
                }
            });
            if let Some(paragraph) = rich.paragraphs.get_mut(stretch.paragraph.saturating_sub(first)) {
                paragraph.pieces.push(Piece { look, text: stretch.text.clone() });
            }
        }
        rich
    })
}

/// What a copy of the characters `start..end` of shape `id` on a page offers (to 3). `edit` is what the window's text box holds and has not
/// sent yet, as [`editor_paragraphs`](super::editor_paragraphs) takes it: the characters `edit.0..edit.1` of the shape's text replaced by `edit.2`; `start`
/// and `end` count the characters of the text **as edited**. A range the text does not have, a shape that is not there and a group that shows no words of
/// its own are refused in words. Faces are named from the application's shared database when it is in hand, else from the bundled faces.
pub fn copy_offers(doc: &Document, page: u32, id: u32, edit: Option<(usize, usize, &str)>, start: usize, end: usize) -> Result<TextOffers, Problem> {
    copy_offers_in(doc, page, id, edit, start, end, &query_fonts())
}

/// [`copy_offers`] with the font database the renderer draws in, which names the face of a run no cell gives one (`face.rs`).
pub fn copy_offers_in(
    doc: &Document,
    page: u32,
    id: u32,
    edit: Option<(usize, usize, &str)>,
    start: usize,
    end: usize,
    fonts: &FontDb,
) -> Result<TextOffers, Problem> {
    let at = single(doc, page, &[id])?;
    let shown = shown_parts(doc, &at);
    let changed;
    let mut parts: &[TextPart] = &shown;
    if let Some((from, to, text)) = edit
        && let Some(made) = replaced(parts, from, to, text)?
    {
        changed = made;
        parts = &changed;
    }
    let total = total_chars(parts);
    check_range(start, end, total)?;
    if start == end {
        return Ok(TextOffers::default());
    }
    let found = gather(parts, start, end, total);
    let mut offers = TextOffers { text: found.plain.clone(), ..TextOffers::default() };
    if found.plain.is_empty() {
        return Ok(offers);
    }
    let left_out = |why: String| format!("Only plain text is copied: {why}");
    if found.kept > MAX_TEXT_CHARS {
        offers.notes.push(left_out(format!("the selection is more than {MAX_TEXT_CHARS} characters")));
        return Ok(offers);
    }
    if distinct(found.stretches.iter().map(|s| s.row)) > MAX_COPY_ROWS || distinct(found.pp_rows.iter().copied()) > MAX_COPY_ROWS {
        offers.notes.push(left_out(format!("the selection has more than {MAX_COPY_ROWS} formats of runs or paragraphs")));
        return Ok(offers);
    }
    let rich = rich_of(doc, &at, &found, fonts);
    let too_large = || left_out(format!("the rich text would be more than {} MiB", MAX_RICH_BYTES / (1024 * 1024)));
    offers.rtf = rtf::write(&rich, MAX_RICH_BYTES);
    offers.html = html::write(&rich, MAX_RICH_BYTES);
    if offers.rtf.is_none() || offers.html.is_none() {
        offers.notes.push(too_large());
    }
    Ok(offers)
}
