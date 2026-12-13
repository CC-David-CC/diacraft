//! The table a report places on the page: DiaCraft's own figure, an ordinary group of boxes that a person can select, move,
//! restyle and type in, and that every format saves as it saves any group.
//!
//! * **Its parts.** The group's first member is the table's frame, a white box with a line round it that covers the whole table (the `.odg` writer
//!   and reader take a group's box from its members, so the box comes back where it was). Then the heading row, one box for each column, with the
//!   column's heading in bold on a grey ground, and one row for each match, one box for each cell, each box holding its text. The boxes are laid out
//!   in place: each member's pin and size are numbers in the group's frame, so a save writes them as they are and a reader puts them back.
//! * **Its size comes from the text**, by a measure of our own that needs no face: a character is [`CHAR_IN`] wide at the table's [`FONT_PT`]
//!   point, a column as wide as its longest text and between [`MIN_COLUMN_IN`] and [`MAX_COLUMN_IN`], and a cell's text wraps into as many lines as
//!   that width takes, at most [`MAX_LINES`]. Lengths are paper inches, times the page's drawing units per inch, so a table on a plan drawn at 1:100
//!   is as big on paper as on a plain page.
//! * **It is locked as a whole against a resize** (`LockWidth`, `LockHeight`): a stretch would only pull its boxes out of shape. Its text stays editable.
//! * **It is marked** with `User.DiaCraftReport`, the id of its report, so a later run reads past it.

use std::sync::Arc;

use diacraft_doc::cells_of;
use diacraft_doc::{Cell, CellName, Document, Links, MAX_SHAPES_PER_PAGE, Row, Section, Shape, ShapeList, ShapeType, Sheet, Text, TextPart, Value};

use super::defs::Report;
use super::scan::{REPORT_ROW, Scanned};
use crate::draw::{Problem, page_mut, page_stats, require_page};
use crate::stencil::number_text;

/// The size of the table's letters, in points.
pub const FONT_PT: f64 = 8.0;
/// How wide one character is taken to be, in paper inches: 0.6 of the letters' size, wide enough for the common faces (at 0.55 a word of ten letters
/// that the measure fitted on a line wrapped in the picture).
pub const CHAR_IN: f64 = 0.6 * FONT_PT / 72.0;
/// The height of one line of a cell's text, in paper inches.
pub const LINE_IN: f64 = 1.25 * FONT_PT / 72.0;
/// The room between a cell's box and its text on every side, in paper inches.
pub const MARGIN_IN: f64 = 0.04;
/// The narrowest column, in paper inches.
pub const MIN_COLUMN_IN: f64 = 0.5;
/// The widest column, in paper inches.
pub const MAX_COLUMN_IN: f64 = 2.5;
/// The most lines a cell is made tall enough for.
pub const MAX_LINES: usize = 8;

/// What a placed table is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    /// The group's `ID`.
    pub id: u32,
    /// How many members it has: the frame and a box for each cell.
    pub members: usize,
    /// The highest `ID` it took.
    pub highest: u32,
    /// Its size in paper inches.
    pub width: f64,
    pub height: f64,
}

/// The layout of a table in paper inches: each column's width and each row's height, the heading row first.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub widths: Vec<f64>,
    pub heights: Vec<f64>,
}

impl Layout {
    pub fn width(&self) -> f64 {
        self.widths.iter().sum()
    }

    pub fn height(&self) -> f64 {
        self.heights.iter().sum()
    }
}

fn chars(text: &str) -> usize {
    text.chars().count()
}

/// The lines a text of `n` characters takes in a column `width` paper inches wide.
fn lines(n: usize, width: f64) -> usize {
    // A hair over the quotient, so that a column made exactly as wide as its text holds it on one line.
    let per_line = ((width - 2.0 * MARGIN_IN) / CHAR_IN + 1e-9).floor();
    let per_line = if per_line.is_finite() && per_line >= 1.0 { per_line as usize } else { 1 };
    n.div_ceil(per_line).clamp(1, MAX_LINES)
}

/// The layout of a table with these headings and rows.
pub fn layout(headings: &[&str], rows: &[Vec<String>]) -> Layout {
    let widths: Vec<f64> = headings
        .iter()
        .enumerate()
        .map(|(c, heading)| {
            let longest = rows.iter().filter_map(|r| r.get(c)).map(|t| chars(t)).fold(chars(heading), usize::max);
            (longest as f64 * CHAR_IN + 2.0 * MARGIN_IN).clamp(MIN_COLUMN_IN, MAX_COLUMN_IN)
        })
        .collect();
    let height_of = |texts: &mut dyn Iterator<Item = (usize, f64)>| {
        let most = texts.map(|(n, w)| lines(n, w)).max().unwrap_or(1);
        most as f64 * LINE_IN + 2.0 * MARGIN_IN
    };
    let mut heights = Vec::with_capacity(rows.len().saturating_add(1));
    heights.push(height_of(&mut headings.iter().zip(&widths).map(|(h, w)| (chars(h), *w))));
    for row in rows {
        heights.push(height_of(&mut row.iter().zip(&widths).map(|(t, w)| (chars(t), *w))));
    }
    Layout { widths, heights }
}

fn number(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

fn length(n: f64) -> Cell {
    number(n).with_unit("IN")
}

fn formula(text: &str, n: f64) -> Cell {
    Cell::with_formula(text, Some(Value::from_text(&number_text(n)))).with_unit("IN")
}

fn points(pt: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(pt / 72.0))).with_unit("PT")
}

fn colour(hex: &str) -> Cell {
    Cell::constant(Value::from_text(hex))
}

fn text_cell(text: &str) -> Cell {
    Cell::constant(Value::from_text(text)).with_unit("STR")
}

/// A row of a section keyed by `IX`.
fn ix_row(ix: u32, row_type: Option<&str>, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    Arc::new(Row {
        ix: Some(ix),
        row_type: row_type.map(Arc::from),
        cells: cells_of(cells.into_iter().map(|(name, cell)| (CellName::new(name), cell))),
        ..Row::default()
    })
}

/// A section made whole from its cells and rows.
fn section(name: &str, ix: Option<u32>, cells: Vec<(&str, Cell)>, rows: Vec<Arc<Row>>) -> Arc<Section> {
    let mut made = Section { cells: cells_of(cells.into_iter().map(|(name, cell)| (CellName::new(name), cell))), ..Section::new(name, ix) };
    for row in rows {
        made.append_row(row);
    }
    Arc::new(made)
}

/// The box that fills a shape of `w` by `h`: shares of its own width and height, as a master's rectangle is drawn.
fn rectangle(w: f64, h: f64, fill: bool) -> Arc<Section> {
    let x = |share: f64| if share == 0.0 { length(0.0) } else { formula("Width", w) };
    let y = |share: f64| if share == 0.0 { length(0.0) } else { formula("Height", h) };
    let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
    let rows = corners
        .iter()
        .enumerate()
        .map(|(k, (fx, fy))| {
            ix_row(u32::try_from(k + 1).unwrap_or(u32::MAX), Some(if k == 0 { "MoveTo" } else { "LineTo" }), vec![("X", x(*fx)), ("Y", y(*fy))])
        })
        .collect();
    let flags = vec![
        ("NoFill", number(if fill { 0.0 } else { 1.0 })),
        ("NoLine", number(0.0)),
        ("NoShow", number(0.0)),
        ("NoSnap", number(0.0)),
        ("NoQuickDrag", number(0.0)),
    ];
    section("Geometry", Some(0), flags, rows)
}

/// How a member looks.
#[derive(Clone, Copy)]
struct Look {
    /// The fill colour, `None` for no fill.
    fill: Option<&'static str>,
    line: &'static str,
    line_pt: f64,
    bold: bool,
}

const FRAME: Look = Look { fill: Some("#FFFFFF"), line: "#404040", line_pt: 1.0, bold: false };
const HEADING: Look = Look { fill: Some("#E6E6E6"), line: "#808080", line_pt: 0.5, bold: true };
const BODY: Look = Look { fill: None, line: "#808080", line_pt: 0.5, bold: false };

/// A member: a box of `w` by `h` drawing units centred at (`x`, `y`) of the group's frame, looking as `look` says, holding `text` (none when empty).
fn member(id: u32, (x, y): (f64, f64), (w, h): (f64, f64), look: Look, text: &str) -> Shape {
    let mut cells: Vec<(&str, Cell)> = vec![
        ("PinX", length(x)),
        ("PinY", length(y)),
        ("Width", length(w)),
        ("Height", length(h)),
        ("LocPinX", formula("Width*0.5", w * 0.5)),
        ("LocPinY", formula("Height*0.5", h * 0.5)),
        ("Angle", number(0.0)),
        ("FlipX", number(0.0)),
        ("FlipY", number(0.0)),
        ("ResizeMode", number(0.0)),
        ("ShdwPattern", number(0.0)),
        ("FillPattern", number(if look.fill.is_some() { 1.0 } else { 0.0 })),
        ("LinePattern", number(1.0)),
        ("LineColor", colour(look.line)),
        ("LineWeight", points(look.line_pt)),
        ("TxtPinX", formula("Width*0.5", w * 0.5)),
        ("TxtPinY", formula("Height*0.5", h * 0.5)),
        ("TxtLocPinX", formula("TxtWidth*0.5", w * 0.5)),
        ("TxtLocPinY", formula("TxtHeight*0.5", h * 0.5)),
        ("TxtWidth", formula("Width*1", w)),
        ("TxtHeight", formula("Height*1", h)),
        ("TxtAngle", number(0.0)),
        ("VerticalAlign", number(1.0)),
        ("LeftMargin", length(MARGIN_IN)),
        ("RightMargin", length(MARGIN_IN)),
        ("TopMargin", length(MARGIN_IN)),
        ("BottomMargin", length(MARGIN_IN)),
    ];
    if let Some(fill) = look.fill {
        cells.push(("FillForegnd", colour(fill)));
        cells.push(("FillGradientEnabled", number(0.0)));
    }
    let sections = vec![
        rectangle(w, h, look.fill.is_some()),
        section(
            "Character",
            None,
            Vec::new(),
            vec![ix_row(
                0,
                None,
                vec![("Size", points(FONT_PT)), ("Style", number(if look.bold { 1.0 } else { 0.0 })), ("Color", colour("#000000"))],
            )],
        ),
        section("Paragraph", None, Vec::new(), vec![ix_row(0, None, vec![("HorzAlign", number(0.0))])]),
    ];
    let sheet = Sheet {
        links: Links { line: Some(0), fill: Some(0), text: Some(0) },
        cells: cells_of(cells.into_iter().map(|(name, cell)| (CellName::new(name), cell))),
        sections,
        ..Sheet::default()
    };
    let text = (!text.is_empty()).then(|| Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(text))], ..Default::default() }));
    Shape { kind: ShapeType::Shape, sheet: Arc::new(sheet), text, ..Shape::new(id) }
}

/// Places the table of `report`'s scan `scanned` on page `page`, centred at (`x`, `y`) drawing units, `k` drawing units to a paper inch; its `ID`s
/// are above `above` and above every `ID` on the page. A page that cannot take its shapes refuses it, and the document is
/// as it was (the caller edits a copy).
pub fn place(doc: &mut Document, page: u32, report: &Report, scanned: &Scanned, (x, y): (f64, f64), k: f64, above: u32) -> Result<Placed, Problem> {
    let (x, y) = (crate::draw::checked("x", x)?, crate::draw::checked("y", y)?);
    require_page(doc, page)?;
    let k = if k.is_finite() && k > 0.0 { k } else { 1.0 };
    let headings: Vec<&str> = scanned.columns.iter().map(|c| c.label).collect();
    let plan = layout(&headings, &scanned.kept);
    let (width, height) = (plan.width(), plan.height());
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let cells = headings.len().saturating_mul(scanned.kept.len().saturating_add(1));
    let members = cells.saturating_add(1);
    if count.saturating_add(members).saturating_add(1) > MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes, and the table would take it past that")));
    }
    let group_id = highest.max(above).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
    let last =
        u32::try_from(members).ok().and_then(|n| group_id.checked_add(n)).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
    let (gw, gh) = (width * k, height * k);
    let mut made: Vec<Arc<Shape>> = Vec::with_capacity(members);
    made.push(Arc::new(member(group_id.saturating_add(1), (gw * 0.5, gh * 0.5), (gw, gh), FRAME, "")));
    let mut next = group_id.saturating_add(2);
    let mut top = height;
    let texts = std::iter::once(headings.iter().map(|h| (*h).to_owned()).collect::<Vec<_>>()).chain(scanned.kept.iter().cloned());
    for (r, (texts, row_h)) in texts.zip(&plan.heights).enumerate() {
        let look = if r == 0 { HEADING } else { BODY };
        let mut left = 0.0;
        for (c, col_w) in plan.widths.iter().enumerate() {
            let text = texts.get(c).map_or("", String::as_str);
            let centre = ((left + col_w * 0.5) * k, (top - row_h * 0.5) * k);
            made.push(Arc::new(member(next, centre, (col_w * k, row_h * k), look, text)));
            next = next.saturating_add(1);
            left += col_w;
        }
        top -= row_h;
    }
    let group_cells: Vec<(&str, Cell)> = vec![
        ("PinX", length(x)),
        ("PinY", length(y)),
        ("Width", length(gw)),
        ("Height", length(gh)),
        ("LocPinX", formula("Width*0.5", gw * 0.5)),
        ("LocPinY", formula("Height*0.5", gh * 0.5)),
        ("Angle", number(0.0)),
        ("FlipX", number(0.0)),
        ("FlipY", number(0.0)),
        ("ResizeMode", number(0.0)),
        ("LockWidth", number(1.0)),
        ("LockHeight", number(1.0)),
        ("LockAspect", number(1.0)),
        ("FillPattern", number(0.0)),
        ("LinePattern", number(0.0)),
        ("ShdwPattern", number(0.0)),
    ];
    let user = section(
        "User",
        None,
        Vec::new(),
        vec![Arc::new(Row {
            name: Some(Arc::from(REPORT_ROW)),
            cells: cells_of([(CellName::new("Value"), text_cell(report.id))]),
            ..Row::default()
        })],
    );
    let sheet = Sheet {
        links: Links { line: Some(0), fill: Some(0), text: Some(0) },
        cells: cells_of(group_cells.into_iter().map(|(name, cell)| (CellName::new(name), cell))),
        sections: vec![user],
        ..Sheet::default()
    };
    let name: Arc<str> = Arc::from(format!("{}.{group_id}", report.name).as_str());
    let group = Shape {
        kind: ShapeType::Group,
        name: Some(Arc::clone(&name)),
        name_u: Some(name),
        sheet: Arc::new(sheet),
        children: ShapeList::from_vec(made),
        ..Shape::new(group_id)
    };
    page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.push_shape(Arc::new(group));
    Ok(Placed { id: group_id, members, highest: last, width, height })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_column_is_as_wide_as_its_longest_text_within_its_bounds() {
        let rows = vec![vec!["V1".to_owned(), "x".repeat(400)]];
        let plan = layout(&["Text", "Description"], &rows);
        assert!((plan.widths[0] - MIN_COLUMN_IN).abs() < 1e-12, "a short column is the narrowest");
        assert!((plan.widths[1] - MAX_COLUMN_IN).abs() < 1e-12, "a long one the widest");
        assert_eq!(plan.heights.len(), 2, "the heading and the row");
        assert!((plan.heights[1] - (MAX_LINES as f64 * LINE_IN + 2.0 * MARGIN_IN)).abs() < 1e-12, "a long text wraps to the most lines");
        assert!((plan.heights[0] - (LINE_IN + 2.0 * MARGIN_IN)).abs() < 1e-12, "the heading takes one line");
    }

    #[test]
    fn a_line_holds_at_least_one_character() {
        assert_eq!(lines(0, 0.0), 1);
        assert_eq!(lines(5, f64::NAN), MAX_LINES.min(5));
        assert_eq!(lines(1, 10.0), 1);
    }
}
