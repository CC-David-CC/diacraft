//! What the Backgrounds and the Borders & Titles galleries take from the reference galleries (
//! `docs/editing-commands.md`, "The page galleries"). DiaCraft's designs keep their own names, order and drawings: what is taken is the count, the shape a design is, its cells, the
//! footer and the Hide Footer item.
//!
//! * S-R4, S-R7 of both specs. A design is **one page-sized group** on its design page: its pieces are the group's members, at their places on the page (the group stands at the
//!   page's lower-left corner, so a member's place in the group is its place on the page). Its place and size are `GUARD`ed formulas of the page's cells, so a move or a resize of it changes
//!   nothing and a page that changes size draws it again. It joins no container (`User.msvShapeCategories` `DoNotContain`) and has no connection point, handle or Shape Data row.
//! * Backgrounds S-R4, M6 to M12. A background is locked against sizing, moving, turning and typing (`LockWidth`, `LockHeight`, `LockMoveX`, `LockMoveY`, `LockRotate`,
//!   `LockTextEdit`), takes no dynamic glue (`GlueType` 8), says `User.Background` 0 and has no right-click item. Its ground (the paper or the gradient) is its first member.
//! * Borders S-R4, M6, M11, M12. A border has no lock; it says `User.Background` 2, `User.ShowFooter` TRUE, `User.AntiScale` 1 and `User.Scale` 1; typing on it goes to its
//!   title, its last member (`IsTextEditTarget` 0). Its **footer** is two members in the bottom margin, under the frame: "Page" and the number of the page the border was put
//!   on at the left (a `PAGENUMBER()` field), and the date at the right (a `NOW()` field, month, day and year). **Hide Footer** (our reading of the item's label, M11) is its one right-click item: it
//!   turns `User.ShowFooter` over in one undo step, the footer's members hide their words while it is false (`HideText`), and the item is ticked while the footer is hidden. A field on a background
//!   page that reads the page keeps the text it has, so the footer shows the number of the page the border was put on for every page that shares it.
//! * S-R2, S-R6 of both specs: the reference's names are import keys. A shape of a background page that is an instance of a master named as one of the reference's designs,
//!   whose `User.Background` says the family (0 a background, 2 a border), is that family's design of the page: the page shows it by its reference name, which no tile has, and None takes it
//!   off with its page as it takes off DiaCraft's own.

use std::sync::Arc;

use diacraft_doc::cells_of;
use diacraft_doc::{Cell, CellAddr, CellName, Document, Row, RowKey, Rows, Section, Shape, ShapeList, ShapeType, Sheet, TextPart, Value};

use super::borders::MARGIN;
use super::shape::{Frame, Ink, Len, TitleBox, TitleWords, paper_length, posed, title_shape};
use super::{Design, Family, kit};
use crate::draw::actions::{Behaviour, Local, RowBehaviour};
use crate::draw::require_shape;

/// The row of the Hide Footer item, and the formula it holds: the declaration of the effect is DiaCraft's own, and this is what a file is given for it.
const HIDE_FOOTER_ROW: &str = "HideFooter";
const HIDE_FOOTER_ACTION: &str = "SETF(GetRef(User.ShowFooter),NOT(User.ShowFooter))";
/// The `User` row that says whether a border's footer shows.
const SHOW_FOOTER_ROW: &str = "ShowFooter";

/// The reference's background designs, the import keys of (S-R6; None is a command, not a shape).
pub const BACKGROUND_KEYS: [&str; 10] =
    ["Solid", "Vertical Gradient", "Horizontal Gradient", "Corner Gradient", "Center Gradient", "World", "Verve", "Flow", "Technic", "Currency"];
/// The reference's border designs (S-R6).
pub const BORDER_KEYS: [&str; 14] = [
    "Tiles",
    "Urban",
    "Alphabet",
    "Austere",
    "Transcend",
    "Blocks",
    "Module",
    "Neon",
    "Oriel",
    "Civic",
    "Contemporary",
    "Conservative",
    "Registration",
    "Classic",
];

/// The size of a footer's letters, in logical units.
const FOOTER_SIZE: f64 = 6.0;
/// The height of the footer's band, in logical units, and how far under the frame it starts.
const FOOTER_BAND: f64 = 12.0;
const FOOTER_GAP: f64 = 2.0;
/// The share of the frame's width each footer member takes, at its corner, and how far in from the frame's side it stands, in logical units: clear of the rails, posts and plates the
/// designs put under their frames.
const FOOTER_SHARE: f64 = 0.2;
const FOOTER_INSET: f64 = 4.0;
/// The picture of the footer's date: month, day and year (`FIELDPICTURE(200)`, `M/d/yyyy`).
const DATE_PICTURE: &str = "{<200>}";

/// The two members of a border's footer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Footer {
    /// "Page" and the page's number, at the left.
    PageNumber,
    /// The date, at the right.
    Date,
}

fn cell_number(value: f64) -> Cell {
    Cell::constant(Value::from_text(&crate::stencil::number_text(value)))
}

fn cell_bool(on: bool) -> Cell {
    Cell::constant(Value::from_text(if on { "1" } else { "0" })).with_unit("BOOL")
}

fn cell_text(text: &str) -> Cell {
    Cell::constant(Value::from_text(text)).with_unit("STR")
}

/// Writes a cell of a shape this module makes: the names are its own, so the model refuses none.
fn set(sheet: &mut Sheet, addr: &CellAddr, cell: Cell) {
    let written = sheet.set_cell(addr, cell);
    debug_assert!(written.is_ok(), "{written:?}");
}

/// A row of a named section, made whole.
fn named_row(name: &str, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    Arc::new(Row { name: Some(Arc::from(name)), cells: cells_of(cells.into_iter().map(|(n, c)| (CellName::new(n), c))), ..Row::default() })
}

/// The `User` rows of a design's group.
fn user_section(family: Family, mark: &str) -> Section {
    let mark_cell = Cell::with_formula(&format!("\"{mark}\""), Some(Value::from_text(mark))).with_unit("STR");
    let mut rows = vec![
        named_row(super::MARK_ROW, vec![("Value", mark_cell)]),
        named_row("Background", vec![("Value", cell_number(if family == Family::Border { 2.0 } else { 0.0 }))]),
        named_row("msvShapeCategories", vec![("Value", cell_text("DoNotContain"))]),
    ];
    if family == Family::Border {
        rows.extend([
            named_row(SHOW_FOOTER_ROW, vec![("Value", cell_bool(true))]),
            named_row("AntiScale", vec![("Value", cell_number(1.0))]),
            named_row("Scale", vec![("Value", cell_number(1.0))]),
        ]);
    }
    Section { rows: Rows::from(rows), ..Section::new("User", None) }
}

/// The Hide Footer item of a border: ticked while the footer is hidden.
fn actions_section() -> Section {
    let row = named_row(
        HIDE_FOOTER_ROW,
        vec![
            ("Menu", cell_text("Hide Footer")),
            // An action cell runs when the item is chosen and is never worked out: its saved value is 0.
            ("Action", Cell::with_formula(HIDE_FOOTER_ACTION, Some(Value::from_text("0")))),
            ("Checked", Cell::with_formula(&format!("NOT(User.{SHOW_FOOTER_ROW})"), Some(Value::from_text("0"))).with_unit("BOOL")),
        ],
    );
    Section { rows: Rows::from(vec![row]), ..Section::new("Actions", None) }
}

/// The group of one design: the page's size at its lower-left corner, its cells as say, and `members` in order.
pub(super) fn design_group(id: u32, family: Family, mark: &str, members: Vec<Shape>, page: (f64, f64)) -> Shape {
    let mut shape = posed(id, &kit::page(), page);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for name in ["PinX", "PinY", "Width", "Height"] {
        let guarded = sheet
            .cell(name)
            .and_then(|cell| Some(Cell::with_formula(&format!("GUARD({})", cell.formula.text()?), cell.value.clone()).with_unit("IN")));
        if let Some(cell) = guarded {
            set(sheet, &CellAddr::direct(name), cell);
        }
    }
    match family {
        Family::Background => {
            for lock in ["LockWidth", "LockHeight", "LockMoveX", "LockMoveY", "LockRotate", "LockTextEdit"] {
                set(sheet, &CellAddr::direct(lock), cell_bool(true));
            }
            set(sheet, &CellAddr::direct("GlueType"), cell_number(8.0));
        }
        Family::Border => {
            set(sheet, &CellAddr::direct("IsTextEditTarget"), cell_bool(false));
            sheet.push_section(Arc::new(actions_section()));
        }
    }
    sheet.push_section(Arc::new(user_section(family, mark)));
    Shape { kind: ShapeType::Group, children: ShapeList::from_vec(members.into_iter().map(Arc::new).collect()), ..shape }
}

/// The ink of a border's footer: the darkest of the design's inks.
fn footer_ink(design: &Design) -> Ink {
    [Ink::Black, Ink::Teal, Ink::Rust].into_iter().find(|ink| design.inks.contains(ink)).unwrap_or(Ink::Black)
}

/// Where a footer member stands: in the bottom margin, under the frame, at its corner.
fn footer_frame(which: Footer) -> Frame {
    let width = Len::new(FOOTER_SHARE, 0.0, -2.0 * MARGIN * FOOTER_SHARE);
    let left = match which {
        Footer::PageNumber => kit::units(MARGIN + FOOTER_INSET),
        Footer::Date => Len::new(1.0, 0.0, -MARGIN - FOOTER_INSET).minus(width),
    };
    let top = kit::high(1.0).minus(kit::units(MARGIN - FOOTER_GAP));
    kit::boxed(left, top, width, kit::units(FOOTER_BAND))
}

/// The number of the page `page` among the pages that are not backgrounds, from 1.
pub(super) fn page_number(doc: &Document, page: u32) -> u32 {
    let place = doc.pages.iter().filter(|p| !p.background).position(|p| p.id == page).unwrap_or(0);
    u32::try_from(place).map_or(1, |n| n.saturating_add(1))
}

/// A member of a border's footer: its words a field of the page's number or of the date, hidden while the group's footer is (`group` is the group's id).
pub(super) fn footer_shape(id: u32, group: u32, which: Footer, design: &Design, number: u32, page: (f64, f64), k: f64) -> Shape {
    let (formula, value, picture, kind, before) = match which {
        Footer::PageNumber => ("PAGENUMBER()", Some(Value::from_text(&number.to_string())), "esc(0)", 2.0, Some("Page ")),
        // What the clock shows is worked out by the command that makes the border, with the session's clock.
        Footer::Date => ("NOW()", None, DATE_PICTURE, 5.0, None),
    };
    let shown = match which {
        Footer::PageNumber => number.to_string(),
        Footer::Date => String::new(),
    };
    let row = Arc::new(Row {
        ix: Some(0),
        cells: cells_of(
            [("Value", Cell::with_formula(formula, value)), ("Format", cell_text(picture)), ("Type", cell_number(kind))]
                .into_iter()
                .map(|(n, c)| (CellName::new(n), c)),
        ),
        ..Row::default()
    });
    let fields = Section { rows: Rows::from(vec![row]), ..Section::new("Field", None) };
    let parts: Vec<TextPart> =
        before.map(|words| TextPart::Chars(Arc::from(words))).into_iter().chain([TextPart::Fld { ix: 0, text: Arc::from(shown.as_str()) }]).collect();
    let align = match which {
        Footer::PageNumber => 0,
        Footer::Date => 2,
    };
    let place = TitleBox { frame: footer_frame(which), ink: footer_ink(design), align };
    let words = TitleWords { parts, fields: Some(Arc::new(fields)) };
    let mut shape = title_shape(id, &place, &words, &format!("footer:{}", design.id), page, k);
    let sheet = Arc::make_mut(&mut shape.sheet);
    set(sheet, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size"), paper_length(FOOTER_SIZE, page, k));
    set(
        sheet,
        &CellAddr::direct("HideText"),
        Cell::with_formula(&format!("NOT(Sheet.{group}!User.{SHOW_FOOTER_ROW})"), Some(Value::from_text("0"))).with_unit("BOOL"),
    );
    shape
}

/// The number a `User` row of a shape's own sheet holds.
fn user_number(shape: &Shape, row: &str) -> Option<f64> {
    let user = shape.sheet.sections.iter().find(|s| s.name.as_str() == "User")?;
    let found = user.rows.iter().find(|r| r.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(row)))?;
    found.cells.get("Value").and_then(|c| c.value.as_ref()).and_then(Value::number)
}

/// The family and the reference's name of a design a drawing holds by the reference's master; `None` for any other shape.
pub(super) fn imported(doc: &Document, shape: &Shape) -> Option<(Family, &'static str)> {
    let master = doc.master(shape.master?)?;
    let name = master.name_u.as_deref().or(master.name.as_deref())?.trim();
    // A drawing names a second copy of a master `World.12`.
    let base = name.rsplit_once('.').filter(|(_, n)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())).map_or(name, |(b, _)| b).trim();
    let kind = user_number(shape, "Background").or_else(|| master.shapes.iter().next().and_then(|top| user_number(top, "Background")))?;
    let (family, keys): (Family, &[&'static str]) = if kind == 0.0 {
        (Family::Background, &BACKGROUND_KEYS)
    } else if kind == 2.0 {
        (Family::Border, &BORDER_KEYS)
    } else {
        return None;
    };
    keys.iter().find(|key| key.eq_ignore_ascii_case(base)).map(|key| (family, *key))
}

/// The rows DiaCraft declares for the menu of a border it made: Hide Footer turns `User.ShowFooter` over. `None` for any other shape, whose menu its master declares.
pub(crate) fn declared_rows(doc: &Document, page: u32, id: u32) -> Option<Vec<RowBehaviour>> {
    let at = require_shape(doc, page, id).ok()?;
    let shape = doc.shape(&at)?;
    let is_border = shape.kind == ShapeType::Group
        && matches!(super::layer_of(shape), Some(super::Layer::Border(design)) if super::design(Family::Border, design).is_some());
    is_border.then(|| {
        vec![RowBehaviour {
            row: HIDE_FOOTER_ROW,
            behaviour: Behaviour::Toggle { cell: Local::User(SHOW_FOOTER_ROW) },
            formula: Some(HIDE_FOOTER_ACTION),
        }]
    })
}

#[cfg(test)]
mod tests;
