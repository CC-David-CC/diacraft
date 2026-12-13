//! One bounded scan of a page for a report. The walk ([`walk_page`]) is shared by the run and by the export to a file
//! (`export.rs`); they differ in what they keep of a match. The nine reports keep a row for each shape of their class; Inventory
//! counts the shapes by the name of their master and keeps a row for each name (`inventory.rs`).
//!
//! The walk is the one the page's other readers make (`draw/scan.rs`): depth first in document order, a group before its members, no deeper than
//! the model allows. It reads **at most [`MAX_REPORT_SHAPES`] shapes** (top-level shapes and members together) and keeps **at most
//! [`MAX_REPORT_ROWS`] rows**; past either it stops, reports what it has and says so in its notes, and never walks on. A shape that is a report's own
//! table (`User.DiaCraftReport`) is passed over with its members, so a second run does not report the first one's table.
//!
//! **What a cell holds is plain text** ([`plain`]): the value is data and never markup or a field. A control character, a line or paragraph
//! separator, the object replacement character and the two non-characters become a blank, and the text is cut at [`MAX_CELL_CHARS`]
//! characters with an ellipsis.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, MAX_SHAPE_DEPTH, Owner, RowKey, Shape, ShapeList, ShapeRef, SheetRef, TextPart};

use super::defs::{Column, Match, Report, Rows, Section, Source};
use super::inventory::{self, Tally};
use crate::draw::Problem;
use crate::draw::shapedata::{Field, read_at};
use crate::draw::worked::Worked;

/// The most shapes a scan reads, top-level shapes and members together.
pub const MAX_REPORT_SHAPES: usize = 20_000;
/// The most rows a report keeps.
pub const MAX_REPORT_ROWS: usize = 500;
/// The most columns a definition holds.
pub const MAX_REPORT_COLUMNS: usize = 16;
/// The most characters a cell keeps.
pub const MAX_CELL_CHARS: usize = 160;
/// The `User` row that marks a report's table, holding the id of its report.
pub const REPORT_ROW: &str = "DiaCraftReport";
/// The `User` row that holds a process component's tag (`V-0`, `E-2`), read where a shape has no text of its own.
const TAG_ROW: &str = "PEComponentTag";

/// What a scan found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scanned {
    /// How many shapes matched, the ones past the row cap counted too.
    pub matched: usize,
    /// The columns the run shows, in order: the report's ([`columns_of`]).
    pub columns: Vec<Column>,
    /// One row for each match kept, a cell for each column of `columns`, in order (named so that no list of the model is taken for it).
    pub kept: Vec<Vec<String>>,
    /// How many shapes the scan read.
    pub read: usize,
    /// Whether the scan stopped at a cap: the rows are the first ones.
    pub cut: bool,
    /// What the caller is told besides: a cap met, a shape whose data could not be read.
    pub notes: Vec<String>,
}

/// `text` as plain text for a cell: control characters and separators as blanks, the blanks at either end left out, at most [`MAX_CELL_CHARS`]
/// characters (a longer text ends in an ellipsis).
pub fn plain(text: &str) -> String {
    let cleaned: String = text
        .chars()
        .map(|c| if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{fffc}' | '\u{fffe}' | '\u{ffff}') { ' ' } else { c })
        .collect();
    let trimmed = cleaned.trim();
    match trimmed.char_indices().nth(MAX_CELL_CHARS) {
        None => trimmed.to_owned(),
        Some((at, _)) => {
            let kept = trimmed.get(..at).unwrap_or_default();
            let mut out: String = kept.chars().take(MAX_CELL_CHARS.saturating_sub(1)).collect();
            out.push('\u{2026}');
            out
        }
    }
}

/// `text` as plain text for a cell of a file: as [`plain`], and **not cut** (the file's writer cuts a field at the length a spreadsheet's cell holds, and counts it).
pub fn plain_whole(text: &str) -> String {
    let cleaned: String = text
        .chars()
        .map(|c| if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{fffc}' | '\u{fffe}' | '\u{ffff}') { ' ' } else { c })
        .collect();
    cleaned.trim().to_owned()
}

/// The text of the `Value` cell of the row `row` of `section` (`Property` or `User`) of the shape at `at`, saved or worked out; `None` for a row the
/// shape does not have, its master's included.
fn row_value(worked: &Worked<'_>, at: &ShapeRef, section: &str, row: &str) -> Option<String> {
    let sheet = SheetRef::Shape(at.clone());
    let addr = CellAddr::in_row(section, None, RowKey::Name(Arc::from(row)), "Value");
    let found = worked.resolver().resolve(&sheet, &addr)?;
    worked.text_of(&sheet, &addr, &found)
}

/// Whether the shape at `at` passes one of the report's tests.
fn passes(worked: &Worked<'_>, at: &ShapeRef, filter: &[Match]) -> bool {
    filter.iter().any(|test| {
        let section = match test.section {
            Section::Prop => "Property",
            Section::User => "User",
        };
        row_value(worked, at, section, test.row).is_some_and(|v| test.values.iter().any(|want| v.trim().eq_ignore_ascii_case(want)))
    })
}

/// Whether the shape at `at` is a report's own table.
fn is_table(worked: &Worked<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    let addr = CellAddr::in_row("User", None, RowKey::Name(Arc::from(REPORT_ROW)), "Value");
    // A resolver answers for a row a shape lacks too, with no cell: the mark is a row whose cell is there, the shape's own or its master's.
    worked.resolver().resolve(&sheet, &addr).is_some_and(|found| found.value.cell.is_some())
}

/// The text the shape at `at` shows, its fields' results in place, read until it holds more than `most` bytes (a text of a megabyte is not copied whole to be cut).
fn shown_text(worked: &Worked<'_>, at: &ShapeRef, most: usize) -> String {
    let mut out = String::new();
    for part in crate::draw::shown_parts_with(worked.resolver(), at).iter() {
        match part {
            TextPart::Chars(s) => out.push_str(s),
            TextPart::Fld { text, .. } => out.push_str(text),
            _ => {}
        }
        if out.len() > most {
            break;
        }
    }
    out
}

/// How much of a shape's text a cell reads: a table's cell keeps [`MAX_CELL_CHARS`] characters of it, and a file's cell the most a field of the file may hold
/// (four bytes a character, and a few more so that a longer text is known to be one).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Cells {
    /// A table's cell: plain text cut at [`MAX_CELL_CHARS`] characters.
    Cut,
    /// A file's cell: plain text, whole.
    Whole,
}

impl Cells {
    fn text_bytes(self) -> usize {
        match self {
            Cells::Cut => MAX_CELL_CHARS.saturating_mul(8),
            Cells::Whole => diacraft_data::MAX_FIELD_CHARS.saturating_mul(4).saturating_add(16),
        }
    }

    fn plain(self, raw: &str) -> String {
        match self {
            Cells::Cut => plain(raw),
            Cells::Whole => plain_whole(raw),
        }
    }
}

/// The shown value of the Shape Data row `row` of `fields`; empty for a row the shape lacks or holds hidden (`even_hidden` reads it all the same).
fn shown_field(fields: &[Field], row: &str, even_hidden: bool) -> String {
    fields.iter().find(|f| f.row.eq_ignore_ascii_case(row)).filter(|f| even_hidden || !f.invisible).map(|f| f.shown.clone()).unwrap_or_default()
}

/// The cell of `column` for the shape at `at`, whose Shape Data rows are `fields`.
pub(super) fn cell(worked: &Worked<'_>, at: &ShapeRef, fields: &[Field], column: &Column, cells: Cells) -> String {
    let raw = match column.source {
        Source::Text => shown_text(worked, at, cells.text_bytes()),
        Source::TextOrTag => {
            let own = shown_text(worked, at, cells.text_bytes());
            if cells.plain(&own).is_empty() { row_value(worked, at, "User", TAG_ROW).unwrap_or_default() } else { own }
        }
        Source::Prop(row) => shown_field(fields, row, column.even_hidden),
        Source::One => "1".to_owned(),
        // A row of one shape has no count, nor a kind of its own: the columns of a report that counts by master (`inventory.rs`).
        Source::MasterName | Source::Quantity => String::new(),
    };
    cells.plain(&raw)
}

/// The columns a run of `report` shows: the definition's, at most [`MAX_REPORT_COLUMNS`]. The one place they are read, for a run and for a file.
pub(super) fn columns_of(report: &Report) -> Vec<Column> {
    report.columns.iter().take(MAX_REPORT_COLUMNS).copied().collect()
}

/// Whether the walk gives the shape at `at` to the report: for the nine a shape that passes one of the report's tests, for Inventory a shape it counts
/// ([`inventory::counts`]).
fn picks(worked: &Worked<'_>, at: &ShapeRef, shape: &Shape, report: &Report) -> bool {
    match report.rows {
        Rows::EachShape => passes(worked, at, report.filter),
        Rows::ByMaster => inventory::counts(shape),
    }
}

/// How a walk of one page ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum End {
    /// Every shape of the page was read.
    Done,
    /// The cap of shapes on one page stopped it.
    PageCap,
    /// The cap of shapes in all stopped it.
    TotalCap,
    /// What took the matches asked to stop.
    Stopped,
}

/// The shapes read so far and the most that may be read, on one page and in all.
#[derive(Clone, Copy, Debug)]
pub(super) struct Reads {
    pub page_cap: usize,
    pub total_cap: usize,
    pub total: usize,
}

/// Walks page `page`, whose top-level shapes are `top`, depth first in document order, a group before its members, and gives each shape the
/// report picks ([`picks`]) to `found`, with where it is, which answers whether to go on. A report's own table is passed over with its members.
pub(super) fn walk_page(
    worked: &Worked<'_>,
    page: u32,
    top: &ShapeList,
    report: &Report,
    reads: &mut Reads,
    mut found: impl FnMut(&ShapeRef, &Shape) -> bool,
) -> End {
    let mut read_here = 0_usize;
    let mut stack: Vec<(&ShapeList, usize)> = vec![(top, 0)];
    let mut path: Vec<u32> = Vec::new();
    while let Some(frame) = stack.last_mut() {
        let (list, at) = *frame;
        let Some(shape) = list.get(at) else {
            stack.pop();
            continue;
        };
        frame.1 = at.saturating_add(1);
        // A deleted-member marker is no shape of the page, and a report lists none.
        if shape.del {
            continue;
        }
        if read_here >= reads.page_cap {
            return End::PageCap;
        }
        if reads.total >= reads.total_cap {
            return End::TotalCap;
        }
        read_here = read_here.saturating_add(1);
        reads.total = reads.total.saturating_add(1);
        let depth = stack.len();
        path.truncate(depth.saturating_sub(1));
        path.push(u32::try_from(at).unwrap_or(u32::MAX));
        let here = ShapeRef { owner: Owner::Page(page), path: path.clone() };
        // A report's own table is not read, nor its members.
        if is_table(worked, &here) {
            continue;
        }
        if picks(worked, &here, shape, report) && !found(&here, shape) {
            return End::Stopped;
        }
        if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
            stack.push((&shape.children, 0));
        }
    }
    End::Done
}

/// The Shape Data rows of the shape at `at`, or none when they cannot be read (`unread` counts those).
pub(super) fn fields_at(doc: &Document, at: &ShapeRef, unread: &mut usize) -> Vec<Field> {
    match read_at(doc, at) {
        Ok(listed) => listed.fields,
        Err(_) => {
            *unread = unread.saturating_add(1);
            Vec::new()
        }
    }
}

/// The note for shapes whose Shape Data could not be read whole.
pub(super) fn unread_note(unread: usize) -> String {
    format!("The Shape Data of {unread} shapes could not be read whole, and their cells are empty.")
}

/// Reads page `page` of `doc` for `report`.
pub fn scan(doc: &Document, page: u32, report: &Report) -> Result<Scanned, Problem> {
    let top = &doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?.shapes;
    let worked = Worked::new(doc);
    let mut out = Scanned::default();
    let mut reads = Reads { page_cap: MAX_REPORT_SHAPES, total_cap: MAX_REPORT_SHAPES, total: 0 };
    let (end, unread) = match report.rows {
        Rows::EachShape => each_shape(doc, &worked, page, top, report, &mut reads, &mut out),
        Rows::ByMaster => (by_master(doc, &worked, page, top, report, &mut reads, &mut out), 0),
    };
    out.read = reads.total;
    if matches!(end, End::PageCap | End::TotalCap) {
        out.cut = true;
        out.notes.push(format!("The page holds more than {MAX_REPORT_SHAPES} shapes: the report read the first {MAX_REPORT_SHAPES}."));
    }
    if unread > 0 {
        out.notes.push(unread_note(unread));
    }
    Ok(out)
}

/// The scan of one of the nine: a row for each shape of the report's class, the first [`MAX_REPORT_ROWS`] kept. → how the walk ended, and how many shapes'
/// Shape Data could not be read.
fn each_shape(
    doc: &Document,
    worked: &Worked<'_>,
    page: u32,
    top: &ShapeList,
    report: &Report,
    reads: &mut Reads,
    out: &mut Scanned,
) -> (End, usize) {
    let mut unread = 0_usize;
    let all = columns_of(report);
    let end = walk_page(worked, page, top, report, reads, |here, _| {
        out.matched = out.matched.saturating_add(1);
        if out.kept.len() < MAX_REPORT_ROWS {
            let fields = fields_at(doc, here, &mut unread);
            out.kept.push(all.iter().map(|c| cell(worked, here, &fields, c, Cells::Cut)).collect());
        } else if !out.cut {
            out.cut = true;
            out.notes.push(format!("More than {MAX_REPORT_ROWS} shapes match: the report keeps the first {MAX_REPORT_ROWS}."));
        }
        true
    });
    out.columns = all;
    (end, unread)
}

/// The scan of Inventory: the shapes counted by kind, a row `[Master Name, Quantity]` for each kind in name order and the row of
/// the shapes with no master's name last, the first [`MAX_REPORT_ROWS`] kept; `matched` is the shapes counted, the sum of the quantities. A name is cut
/// at [`MAX_CELL_CHARS`] as any cell of a table.
fn by_master(doc: &Document, worked: &Worked<'_>, page: u32, top: &ShapeList, report: &Report, reads: &mut Reads, out: &mut Scanned) -> End {
    let mut tally = Tally::default();
    let end = walk_page(worked, page, top, report, reads, |_, shape| {
        tally.add(shape);
        true
    });
    out.matched = tally.counted();
    out.columns = columns_of(report);
    let kinds = tally.rows(doc);
    if kinds.len() > MAX_REPORT_ROWS {
        out.cut = true;
        out.notes.push(inventory::kinds_note(MAX_REPORT_ROWS));
    }
    out.kept = kinds.iter().take(MAX_REPORT_ROWS).map(|(name, n)| vec![plain(name), n.to_string()]).collect();
    end
}

/// The words a run that matches nothing answers.
pub fn nothing_matched(report: &Report) -> String {
    format!("No shape on the page matches the report \"{}\", so nothing was placed.", report.name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cell_is_plain_text_cut_at_the_cap() {
        assert_eq!(plain("  <b>bold</b> & \"quotes\"  "), "<b>bold</b> & \"quotes\"", "markup is kept as the characters it is");
        assert_eq!(plain("a\u{0}b\u{7}c\td\ne\u{2028}f\u{fffc}g\u{ffff}"), "a b c d e f g");
        let long = "x".repeat(MAX_CELL_CHARS * 3);
        let cut = plain(&long);
        assert_eq!(cut.chars().count(), MAX_CELL_CHARS);
        assert!(cut.ends_with('\u{2026}'));
        let exact = "y".repeat(MAX_CELL_CHARS);
        assert_eq!(plain(&exact), exact, "a text of the cap's length is kept whole");
        assert_eq!(plain(""), "");
        assert_eq!(plain("\u{0}\u{1}"), "");
    }
}
