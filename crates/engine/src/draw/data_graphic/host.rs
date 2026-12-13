//! A data graphic definition drawn on shapes:
//! `data_graphic.apply` with a `graphic`, the redraw an edit of a definition makes, and `data_graphic.remove`. The owner's ruling of 2026-12-10 gives the shape the
//! reference's own structure, and its ruling of 2026-12-11 the reference's saved form: the page holds what [`super::page`] and [`super::instance`] say.
//!
//! * A shape that has a data graphic names it and holds a member for each item the graphic draws on it, after any members of its own, in the order
//!   the definition master saves them: the border first where Show border is on, then the items, the last of the list first. A shape that drew at least one becomes a group, keeping its
//!   `ID`, frame, geometry, text and connections; its `LockCalcWH` is 1, so that the group is never fitted to the items that stand outside it, and its `DisplayMode` 1 where it has no
//!   members of its own, so the items are drawn over it. A graphic that draws nothing on a shape (Color by Value alone) leaves it as it was but for its rows. Taking the
//!   graphic off leaves the shape a group.
//! * An item reads a Shape Data field by its label (`{Cost}`) or a ShapeSheet expression, which is worked out in the shape's own sheet (the `User` row
//!   `DiaCraftDgValue` and the item's number, and for the second to fifth values of a data bar `F` and the value's number). An item whose field the shape lacks draws nothing on it.
//! * Drawn: the Text callout (`callout`), the other 23 Text styles of the reference (`text_styles`) and DiaCraft's Sail Tag (Text); the thirteen data bar styles (`progress`,
//!   `bar_styles`) and DiaCraft's Estuary Gauge, Ink Reservoir, Tidal Orbit and Harbor Dial (Data Bar); the eighteen icon sets (`icon_set`, `own_sets`). Color by Value colours the shape. An item
//!   of another style draws nothing yet. `Show border` draws a rectangle round the items at the default position.
//! * A redraw keeps the member of each item that stays, with its `ID`, and puts it at the item's place in the order, so that a move in the list moves no
//!   shape on the page but in that order. A member whose item's style changed, and a member whose master is not the one its place in the order asks for, give a new member with a new
//!   `ID`; members the definition does not ask for are taken out. Which item a member draws is told by its place before the change, as far as the masters agree.
//! * A member keeps its pins when a redraw finds that a person moved it: a pin holds no formula, or one that reads no cell of the shape or of its
//!   members. A member whose pins read them in a form DiaCraft does not write (a reference file's) keeps them too, until an edit changes its item's position or style. **A pin that is one
//!   of the forms DiaCraft writes for its item's place is DiaCraft's** (an own place's pins refer only to the cells it needs, and Left Edge and Bottom Edge are the number 0), though
//!   it reads no cell of the shape.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, Document, FormulaSlot, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Master, Owner, RowKey, SectionKey, Shape, ShapeList, ShapeRef,
    ShapeType, SheetRef, Value,
};

use super::board::Board;
use super::build::{UNITS_PER_INCH, frame};
use super::callout;
use super::colour::{self, Kept};
use super::definition::{self, Definition, Item, ItemType, Position};
use super::instance::{self, Shows};
use super::own_sets;
use super::page::{self, Definitions};
use super::place::{self, Boxed, Gap};
use super::saved;
use super::{
    Design, Linked, MAX_HOSTS, TAG_PART, bar_styles, design, graphics_on, icon_set, item_group, item_parts, progress, settings, share_of, size_of,
    stored, style_master, text_formula, text_styles, user_value, value_row,
};
use crate::draw::names::instance_name;
use crate::draw::read::Reader;
use crate::draw::remap::sheet_refs;
use crate::draw::settle::settle_cells;
use crate::draw::shapedata::{Field, Kind};
use crate::draw::shapes::{delete_shapes, page_stats, subtree_ids};
use crate::draw::{Problem, fields, require_page, scan, shape_mut, units_per_inch};
use crate::stencil::{MasterSpec, Units};

/// The room between the border and the items, in units of a design.
const BORDER_GAP: f64 = 2.0;

fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// The field label in braces an item's field names, if it is one.
pub(super) fn braced(field: &str) -> Option<&str> {
    field.trim().strip_prefix('{')?.strip_suffix('}').map(str::trim)
}

/// The Shape Data field called `label`, in any letter case: by its label, or by its row's name where it has no label.
pub(super) fn field_named<'a>(fields: &'a [Field], label: &str) -> Option<&'a Field> {
    let wanted = label.to_lowercase();
    fields.iter().find(|f| if f.label.is_empty() { f.row.to_lowercase() == wanted } else { f.label.to_lowercase() == wanted })
}

/// What kind of field an item's field is, for the text of a Color by Value row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FieldKind {
    /// A number or a currency field.
    Number,
    /// Any other field.
    Other,
    /// No shape of the drawing holds the field, or the field is no label in braces.
    Unknown,
}

/// What kind of field `field` (a label in braces) is on the shapes of the drawing: the first shape that holds a field of that label says. The character after the field in the text of a
/// colour item is the field's kind, `A` for a text field and `0` for a number field, in either method.
pub(super) fn field_kind(doc: &Document, field: &str) -> FieldKind {
    let Some(label) = braced(field) else { return FieldKind::Unknown };
    for on_page in doc.pages.iter() {
        let mut stack: Vec<ShapeRef> = (0..on_page.shapes.len())
            .rev()
            .filter_map(|i| u32::try_from(i).ok())
            .map(|i| ShapeRef { owner: Owner::Page(on_page.id), path: vec![i] })
            .collect();
        let mut visits = 0_usize;
        while let Some(at) = stack.pop() {
            visits += 1;
            if visits > MAX_SHAPES_PER_PAGE {
                break;
            }
            let Some(shape) = doc.shape(&at).filter(|s| !s.del) else { continue };
            let may_hold =
                shape.master.is_some() || shape.master_shape.is_some() || shape.sheet.section(&SectionKey::new("Property", None)).is_some();
            if may_hold
                && !page::is_member(doc, shape)
                && let Ok(listed) = crate::draw::shapedata::read_at(doc, &at)
                && let Some(found) = field_named(&listed.fields, label)
            {
                return if found.known && matches!(found.kind, Kind::Number | Kind::Currency) { FieldKind::Number } else { FieldKind::Other };
            }
            if at.path.len() < MAX_SHAPE_DEPTH {
                stack.extend((0..shape.children.len()).rev().filter_map(|i| u32::try_from(i).ok()).map(|i| at.child(i)));
            }
        }
    }
    FieldKind::Unknown
}

/// The design that draws the style of an item; `None` for a style that is not one of DiaCraft's designs.
pub(super) fn drawer(item: &Item) -> Option<&'static Design> {
    let id = match (item.kind, item.style.as_str()) {
        (ItemType::DataBar, "Estuary Gauge") => "estuary-gauge",
        (ItemType::DataBar, "Ink Reservoir") => "ink-reservoir",
        (ItemType::DataBar, "Tidal Orbit") => "tidal-orbit",
        (ItemType::DataBar, "Harbor Dial") => "harbor-dial",
        (ItemType::Text, "Sail Tag") => "sail-tag",
        _ => return None,
    };
    design(id)
}

/// Where a value is read from on shape `host`: the formula its member reads it by, what that formula gives now, and the field when it is one. `text` is a field's label in braces, or an
/// expression that the `User` row `row` of the shape works out. `None` where the shape lacks the field.
fn source_of<'a>(host: u32, row: &str, text: &str, fields: &'a [Field]) -> Option<(String, Option<&'a Field>)> {
    match braced(text) {
        Some(label) => {
            let field = field_named(fields, label).filter(|f| fields::writable(&f.row))?;
            Some((format!("Sheet.{host}!Prop.{}", field.row), Some(field)))
        }
        None => Some((format!("Sheet.{host}!User.{row}"), None)),
    }
}

/// A value of a data bar after its first.
struct Further<'a> {
    /// Which value it is, 2 to 5.
    number: usize,
    /// The field it reads, as Field 2 to Field 5 say it.
    text: String,
    source: String,
    field: Option<&'a Field>,
}

/// The values after the first that item `n` (counted from 1) draws on shape `host`, where its style draws several: those of Field 2 to Field 5 that name a field the shape has, or an expression,
/// which gets a row of the shape's to be worked out in (added to `values`).
fn further_values<'a>(host: u32, n: usize, item: &Item, fields: &'a [Field], values: &mut Vec<(String, String)>) -> Vec<Further<'a>> {
    if item.kind != ItemType::DataBar || !bar_styles::takes_fields(&item.style) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for number in 2..=5 {
        let Some(text) = settings::text(item, &format!("Field {number}")).filter(|t| !t.is_empty() && !t.eq_ignore_ascii_case(bar_styles::NOT_USED))
        else {
            continue;
        };
        let row = format!("{}F{number}", value_row(n));
        let Some((source, field)) = source_of(host, &row, text, fields) else { continue };
        if field.is_none() {
            values.push((row, text.to_owned()));
        }
        out.push(Further { number, text: text.to_owned(), source, field });
    }
    out
}

/// A setting of an item that is a number, or `otherwise`.
fn setting(item: &Item, name: &str, otherwise: f64) -> f64 {
    settings::text(item, name).and_then(diacraft_calc::parse_decimal).filter(|v| v.is_finite()).unwrap_or(otherwise)
}

/// The picture the value of a field is shown by: the one `asked` names, else the field's own, else its kind's.
fn picture_of(asked: Option<&str>, field: Option<&Field>) -> String {
    if let Some(asked) = asked.filter(|a| !a.is_empty()) {
        return asked.to_owned();
    }
    let own = field.filter(|f| !f.kind.is_list() && !f.format.trim().is_empty()).map(|f| f.format.clone());
    let code = field.and_then(|f| f.type_code).map(|c| c as f64);
    own.unwrap_or_else(|| fields::default_format(fields::prop_kind(code)).to_owned())
}

/// What an item that shows a field's text reads, its value through the picture `asked` names.
fn text_link(asked: Option<&str>, source: String, field: Option<&Field>) -> Linked {
    let row = field.map(|f| f.row.clone());
    let kind = field.map_or(Kind::String, |f| f.kind);
    Linked::Text { row, source, format: Some(picture_of(asked, field)), kind }
}

/// What an item that draws a number reads: the value between the ends its details give.
fn number_link(item: &Item, source: String, field: Option<&Field>) -> Linked {
    let row = field.map(|f| f.row.clone());
    // A percentage is held as a share of one, so its ends are too.
    let percent = field.and_then(|f| f.unit.as_deref()).and_then(diacraft_units::parse_unit) == Some(diacraft_units::Unit::Percent);
    let scale = if percent { 100.0 } else { 1.0 };
    let (min, max) = (stored(setting(item, "Minimum Value", 0.0) / scale), stored(setting(item, "Maximum Value", 100.0) / scale));
    let value = field.and_then(|f| diacraft_calc::parse_decimal(f.value.trim())).unwrap_or(0.0);
    Linked::Number { row, source, min, max, share: share_of(value, min, max).unwrap_or(0.0) }
}

/// What the design of an item reads.
fn linked_of(item: &Item, drawing: &Design, source: String, field: Option<&Field>) -> Linked {
    if drawing.follows == Some(super::Follows::Text) { text_link(None, source, field) } else { number_link(item, source, field) }
}

/// What a value is called, which a label that says `Default` shows: the field's name; an expression's is its own text.
fn name_of<'a>(text: &'a str, field: Option<&'a Field>) -> &'a str {
    match field {
        Some(f) if f.label.is_empty() => f.row.as_str(),
        Some(f) => f.label.as_str(),
        None => text.trim(),
    }
}

/// What the label of an item is called: the field's name, or an expression's own text.
fn label_of(item: &Item, field: Option<&Field>) -> String {
    name_of(&item.field, field).to_owned()
}

/// How an item is drawn.
enum Look {
    /// One of DiaCraft's designs, with what it reads.
    Design(&'static Design, Linked),
    /// A Text style or a Progress bar.
    Board(Box<Board>),
    /// An icon set, as its style master draws it.
    Icons(&'static MasterSpec),
    /// An icon set that is not in the stencil, drawn here, as its style master draws it.
    OwnIcons,
}

impl Look {
    /// How many ids its shapes take as a member of the style master `master`.
    fn ids(&self, doc: &Document, master: u32) -> usize {
        match self {
            Look::Design(design, _) => item_parts(design) + 1,
            Look::Board(board) => board.ids(),
            Look::Icons(_) | Look::OwnIcons => instance::icon_ids(doc, master),
        }
    }

    /// Its width and height in the drawing units of a page of `units`, `k` of them to a paper inch.
    fn size(&self, units: Units, k: f64) -> (f64, f64) {
        match self {
            Look::Design(design, _) => size_of(design, k),
            Look::Board(board) => board.size_on(k),
            Look::Icons(master) => {
                let (width, height) = master.size_in(units);
                (width * k, height * k)
            }
            Look::OwnIcons => own_sets::size(k),
        }
    }

    /// Which way it moves sideways from its place, in steps of [`settings::offset_amount`]: 1 to the right, -1 to the left, 0 for none.
    fn way(&self) -> f64 {
        match self {
            Look::Board(board) => board.way,
            Look::Design(..) | Look::Icons(_) | Look::OwnIcons => 0.0,
        }
    }

    /// The member that draws it, numbered from `id`, as an instance of the style master `master`, `size` big. Its place is the caller's.
    fn shape(&self, doc: &Document, id: u32, k: f64, master: u32, size: (f64, f64)) -> Result<Shape, Problem> {
        let mut shape = match self {
            Look::Design(design, linked) => item_group(id, design, k, linked),
            Look::Board(board) => board.shape(id, k),
            Look::Icons(_) | Look::OwnIcons => return instance::icons(doc, id, master, size),
        };
        instance::link(doc, &mut shape, master);
        Ok(shape)
    }

    /// The fields its parts show: the part's name, and the formula and picture of the field.
    fn tags(&self) -> Vec<Tag> {
        match self {
            Look::Design(_, Linked::Text { source, format, kind, .. }) => vec![(TAG_PART, text_formula(source, *kind), format.clone())],
            Look::Design(..) | Look::Icons(_) | Look::OwnIcons => Vec::new(),
            Look::Board(board) => board.tags.clone(),
        }
    }
}

/// What a data bar draws of a value: its name, the words that show it and what it reads between the ends.
fn reading_of(item: &Item, number: usize, text: &str, source: String, field: Option<&Field>) -> bar_styles::Reading {
    let asked = settings::text(item, "Value Format");
    let kind = field.map_or(Kind::String, |f| f.kind);
    let shows = (text_formula(&source, kind), Some(picture_of(asked, field)));
    bar_styles::Reading { number, name: name_of(text, field).to_owned(), shows, linked: number_link(item, source, field) }
}

/// How an item of a field is drawn; `None` for a style that is not drawn yet and for Color by Value. `source` is the formula its value is read by, and `further` the values after
/// the first of a data bar that draws several.
fn look_of(item: &Item, source: String, field: Option<&Field>, further: Vec<Further<'_>>) -> Option<Look> {
    // The label an item says `Default` for is the field's name; an expression's is its own text.
    let name = label_of(item, field);
    let asked = settings::text(item, "Value Format");
    match (item.kind, item.style.as_str()) {
        (ItemType::Text, style) if text_styles::draws(style) => {
            let linked = text_link(asked, source.clone(), field);
            let kind = field.map_or(Kind::String, |f| f.kind);
            let tag = (text_formula(&source, kind), Some(picture_of(asked, field)));
            Some(Look::Board(Box::new(text_styles::draw(item, &name, tag, linked))))
        }
        (ItemType::DataBar, "Progress bar") => {
            let kind = field.map_or(Kind::String, |f| f.kind);
            let tag = (text_formula(&source, kind), Some(picture_of(asked, field)));
            let linked = number_link(item, source, field);
            Some(Look::Board(Box::new(progress::draw(item, &name, tag, linked))))
        }
        (ItemType::DataBar, style) if bar_styles::draws(style) => {
            let mut readings = vec![reading_of(item, 1, &item.field, source, field)];
            readings.extend(further.into_iter().map(|f| reading_of(item, f.number, &f.text, f.source, f.field)));
            bar_styles::draw(item, readings).map(|board| Look::Board(Box::new(board)))
        }
        (ItemType::IconSet, style) => icon_set::master_of(style).map(Look::Icons).or_else(|| own_sets::find(style).map(|_| Look::OwnIcons)),
        _ => drawer(item).map(|design| Look::Design(design, linked_of(item, design, source, field))),
    }
}

// ---- the members a definition asks for, and the ones a shape holds -------------------------------------------------------------

/// What a member stands for from one drawing of a graphic to the next: the border, or the item of a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Key {
    Border,
    Item(u32),
}

/// A member a definition asks of a shape, in the order the definition master saves them.
#[derive(Clone, Copy, Debug)]
struct Slot {
    key: Key,
    /// The item it draws, by its place in the list; `None` for the border.
    item: Option<usize>,
    /// The master it is an instance of.
    master: Option<u32>,
}

fn border_in(doc: &Document) -> Option<u32> {
    doc.masters.iter().find(|m| page::is_border_master(m)).map(|m| m.id)
}

/// The slots of the definition as the drawing holds it now ([`definition::saved_members`]).
fn slots_now(doc: &Document, definition: &Definition) -> Vec<Slot> {
    let border = border_in(doc);
    definition::saved_members(doc, &definition.name)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|member| match member.item {
            None => Some(Slot { key: Key::Border, item: None, master: border }),
            Some(at) => {
                let item = definition.items.get(at)?;
                let master = member.style_master.or_else(|| style_master::find(doc, &item.style));
                Some(Slot { key: Key::Item(item.number), item: Some(at), master })
            }
        })
        .collect()
}

/// The slots of a definition as it was before an edit, which the drawing no longer holds so: the border, then the items that draw, in the reverse of the list.
fn slots_then(doc: &Document, was: &Definition) -> Vec<Slot> {
    let border = was.has_border().then(|| Slot { key: Key::Border, item: None, master: border_in(doc) });
    let items = was.items.iter().enumerate().rev().filter(|(_, item)| item.kind != ItemType::ColorByValue).map(|(at, item)| Slot {
        key: Key::Item(item.number),
        item: Some(at),
        master: style_master::find(doc, &item.style),
    });
    border.into_iter().chain(items).collect()
}

/// Whether item `at` of the definition draws on the shape `host`, whose data is `listed`.
fn draws(host: u32, definition: &Definition, at: usize, listed: &[Field]) -> bool {
    definition.items.get(at).filter(|item| item.kind != ItemType::ColorByValue).is_some_and(|item| {
        source_of(host, &value_row(at + 1), &item.field, listed).is_some_and(|(source, field)| look_of(item, source, field, Vec::new()).is_some())
    })
}

/// The slots that draw on the shape: the items that draw there, and the border where one of them stands at the default position.
fn drawn_on(host: u32, definition: &Definition, slots: &[Slot], listed: &[Field]) -> Vec<Slot> {
    let bordered = definition.items.iter().enumerate().any(|(at, item)| item.use_default_position && draws(host, definition, at, listed));
    slots
        .iter()
        .copied()
        .filter(|slot| match slot.item {
            None => bordered,
            Some(at) => draws(host, definition, at, listed),
        })
        .collect()
}

/// Whether the member is the one a slot asks for: an instance of the border's master, or of its item's style's.
fn agrees(doc: &Document, definition: &Definition, member: &Shape, slot: &Slot) -> bool {
    let Some(master) = member.master else { return false };
    match slot.item {
        None => doc.master(master).is_some_and(|m| page::is_border_master(m)),
        Some(at) => slot.master == Some(master) || definition.items.get(at).is_some_and(|item| style_master::find(doc, &item.style) == Some(master)),
    }
}

/// The members of the shape `host`, by their places among its shapes, each with the slot it draws: by order, as far as its master is the one the slot asks for. A
/// shape that holds as many members as the definition has draws every one; else it draws those that draw on it.
fn tie(doc: &Document, host: &Shape, definition: &Definition, slots: &[Slot], listed: &[Field]) -> Vec<(u32, Option<Slot>)> {
    let members: Vec<(u32, &Shape)> = host
        .children
        .iter()
        .enumerate()
        .filter(|(_, member)| page::is_member(doc, member))
        .filter_map(|(at, member)| Some((u32::try_from(at).ok()?, &**member)))
        .collect();
    let order = if members.len() == slots.len() { slots.to_vec() } else { drawn_on(host.id, definition, slots, listed) };
    members.iter().enumerate().map(|(k, (at, member))| (*at, order.get(k).copied().filter(|slot| agrees(doc, definition, member, slot)))).collect()
}

// ---- the members a shape held --------------------------------------------------------------------------------------------------

/// Where a member's pins say it stands.
enum Pins {
    /// As DiaCraft writes them, or not at all.
    Ours,
    /// Moved by hand: kept.
    Hand(Box<(Cell, Cell)>),
    /// Formulas over the shape or its members that DiaCraft did not write: kept until an edit changes the item's position or style.
    Theirs(Box<(Cell, Cell)>),
}

/// A member a shape held before it is drawn again.
struct Old {
    id: u32,
    key: Option<Key>,
    master: Option<u32>,
    pins: Pins,
    name: Option<Arc<str>>,
    name_u: Option<Arc<str>>,
    /// The number of the member's own `visDGField` row, kept when the member stays.
    suffix: Option<u32>,
}

/// The formula of a cell with no space, in capitals.
fn formula_of(cell: &Cell) -> Option<String> {
    match &cell.formula {
        FormulaSlot::Local(f) => Some(f.source.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_ascii_uppercase()),
        _ => None,
    }
}

/// A pin formula in capitals and without spaces, less the term at its end that adds or takes away the page's gap.
fn without_gap(formula: &str) -> &str {
    let row = format!("THEPAGE!USER.{}", saved::GAP_ROW.to_ascii_uppercase());
    let Some(at) = formula.rfind(&row) else { return formula };
    let scaled =
        |tail: &str| tail.is_empty() || tail.strip_prefix('*').is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit() || c == '.'));
    match (formula.get(..at).and_then(|head| head.strip_suffix(['+', '-'])), formula.get(at + row.len()..)) {
        (Some(head), Some(tail)) if scaled(tail) => head,
        _ => formula,
    }
}

/// Whether the two pins are written as DiaCraft writes them for a member of shape `host`.
fn written_by_us(host: u32, x: &str, y: &str, border: bool) -> bool {
    if !(x.starts_with(&format!("SHEET.{host}!WIDTH*")) && y.starts_with(&format!("SHEET.{host}!HEIGHT*"))) {
        return false;
    }
    if border { x.contains("+MAX(") && without_gap(y).ends_with(")*0.5") } else { x.contains("+WIDTH*") && y.ends_with("-HEIGHT*0.5") }
}

/// Where the item of a member stands, and how far a Callout Offset or a Heading's Vertical Offset moves it, in drawing units: what its pins are told by.
#[derive(Clone, Copy)]
struct Stands {
    position: Position,
    step: f64,
}

/// Where the pins of the member `member` of the shape `host`, whose members are `members`, say it stands. `stands` is where its item stands, which tells the forms DiaCraft writes for it.
fn pins_of(host: u32, members: &HashSet<u32>, member: &Shape, border: bool, stands: Option<Stands>) -> Pins {
    let (Some(x), Some(y)) = (member.sheet.cell("PinX"), member.sheet.cell("PinY")) else { return Pins::Ours };
    let reads = |cell: &Cell| match &cell.formula {
        FormulaSlot::Local(f) => sheet_refs(&f.source).iter().any(|r| r.2 == host || (r.2 != member.id && members.contains(&r.2))),
        _ => false,
    };
    let held = || Box::new((x.clone(), y.clone()));
    let pin = |cell: &Cell| {
        let formula = match &cell.formula {
            FormulaSlot::Local(f) => Some(f.source.to_string()),
            _ => None,
        };
        (formula, cell.value.as_ref().and_then(|v| v.number()).unwrap_or(f64::NAN))
    };
    // The forms of an item's own place and the number a Left Edge or Bottom Edge pin holds are DiaCraft's, whether or not they refer to the shape.
    if let Some(stands) = stands.filter(|_| !border) {
        let ((across, at_x), (up, at_y)) = (pin(x), pin(y));
        let (p, step) = (stands.position, stands.step);
        if place::ours_across(across.as_deref(), at_x, host, p.horizontal, step) && place::ours_up(up.as_deref(), at_y, host, p.vertical, step) {
            return Pins::Ours;
        }
    }
    if !(reads(x) && reads(y)) {
        return Pins::Hand(held());
    }
    match (formula_of(x), formula_of(y)) {
        (Some(across), Some(up)) if written_by_us(host, &across, &up, border) => Pins::Ours,
        _ => Pins::Theirs(held()),
    }
}

/// The members of the shape at `at`, drawn for the definition `was`.
fn old_members(doc: &Document, at: &ShapeRef, was: &Definition) -> Result<Vec<Old>, Problem> {
    let host = doc.shape(at).ok_or_else(|| Problem::failed("the shape went away"))?;
    let listed = crate::draw::shapedata::read_at(doc, at)?.fields;
    let tied = tie(doc, host, was, &slots_then(doc, was), &listed);
    let step = match at.owner {
        Owner::Page(page) => offset_step(Units::of_page(doc, page), units_per_inch(doc, page)),
        _ => offset_step(Units::of_drawing(Some(doc)), 1.0),
    };
    let member_at = |place: u32| usize::try_from(place).ok().and_then(|p| host.children.get(p));
    let ids: HashSet<u32> = tied.iter().filter_map(|(place, _)| member_at(*place)).map(|m| m.id).collect();
    Ok(tied
        .iter()
        .filter_map(|(place, slot)| {
            let member = member_at(*place)?;
            let key = slot.map(|s| s.key);
            let stands =
                slot.and_then(|s| s.item).and_then(|at| was.items.get(at)).map(|item| Stands { position: item.place(was.default_position), step });
            let pins = pins_of(host.id, &ids, member, key == Some(Key::Border), stands);
            let suffix = saved::field_suffix(member);
            Some(Old { id: member.id, key, master: member.master, pins, name: member.name.clone(), name_u: member.name_u.clone(), suffix })
        })
        .collect())
}

/// The member of `old` that draws the slot and stays: the same item, and an instance of the same master.
fn reused<'o>(old: &'o [Old], slot: &Slot) -> Option<&'o Old> {
    old.iter().find(|o| o.key == Some(slot.key) && o.master.is_some() && o.master == slot.master)
}

/// Whether the edit from `was` to `now` changes where the member of `key` goes, or its style.
fn moved_by_edit(was: &Definition, now: &Definition, key: Key) -> bool {
    match key {
        Key::Border => was.default_position != now.default_position,
        Key::Item(number) => {
            let said = |d: &Definition| d.items.iter().find(|i| i.number == number).map(|i| (i.place(d.default_position), i.style.clone()));
            said(was) != said(now)
        }
    }
}

/// The pins the member of `key` keeps: those a person moved it to, or those that follow the shape in a form DiaCraft does not write, unless this edit changes where it goes.
fn kept_pins<'o>(old: &'o [Old], key: Key, was: &Definition, now: &Definition) -> Option<&'o (Cell, Cell)> {
    match &old.iter().find(|o| o.key == Some(key))?.pins {
        Pins::Hand(pins) => Some(&**pins),
        Pins::Theirs(pins) if !moved_by_edit(was, now, key) => Some(&**pins),
        Pins::Ours | Pins::Theirs(_) => None,
    }
}

/// A kept pin that reads a member that is going keeps its number and loses its formula.
fn without_gone(cell: &Cell, gone: &HashSet<u32>) -> Cell {
    match &cell.formula {
        FormulaSlot::Local(f) if sheet_refs(&f.source).iter().any(|r| gone.contains(&r.2)) => Cell { formula: FormulaSlot::Absent, ..cell.clone() },
        _ => cell.clone(),
    }
}

// ---- planning ------------------------------------------------------------------------------------------------------------------

/// An item a shape draws.
struct Drawn {
    slot: Slot,
    master: u32,
    look: Look,
    position: Position,
    default: bool,
    /// Which way it stands from its place up and down, in steps of [`settings::offset_amount`]: 1 above it, -1 under it, 0 for none (a Heading's Vertical Offset).
    lift: f64,
    /// Whether its width is the shape's, a formula over it (a Text callout whose Callout Width is 0).
    wide: bool,
    /// The formula that reads its value, what it is now, and the field's label.
    source: String,
    value: Option<String>,
    label: String,
    /// The first id its shapes take.
    first: u32,
    /// What decides how an icon set's rules compare the field; `None` for any other item.
    basis: Option<icon_set::Basis>,
    /// The rows an icon set's member holds of its own.
    own_rows: Vec<(String, Cell)>,
}

/// What one shape is given.
struct Plan {
    at: ShapeRef,
    /// The `User` rows that work the expressions and the values Color by Value compares out, each with its formula.
    values: Vec<(String, String)>,
    /// The members, in the order the shape holds them.
    members: Vec<Shape>,
    /// For each part of a member that shows a field's text: the member's place among the members, the part's name, the formula of the text and its picture.
    tags: Vec<(usize, &'static str, String, Option<String>)>,
}

/// What every shape of one drawing of a graphic is drawn with.
struct Drawing<'a> {
    page: u32,
    definition: &'a Definition,
    /// The definition as it was before the change that draws it again.
    was: &'a Definition,
    slots: Vec<Slot>,
    units: Units,
    /// Drawing units to a paper inch.
    k: f64,
    /// The page's `Data Graphic` layer.
    layer: u32,
    /// The room between a shape and an item outside it: the page's `msvDGCalloutGap`.
    gap: Gap,
}

/// How far one step of an offset (a Callout Offset of Left or Right, a Heading's Horizontal or Vertical Offset) moves an item on a page of `units`, `k` drawing units to a paper inch, in
/// drawing units: 1/8 in on a drawing in US units and 3 mm on a metric one.
fn offset_step(units: Units, k: f64) -> f64 {
    settings::offset_amount(units) * k
}

/// The ids a page gives next: one above the highest it holds and above `above`.
struct Ids {
    next: u32,
    /// The suffixes of the `visDGField` rows the drawing holds, and those this drawing gives.
    suffixes: HashSet<u32>,
}

impl Ids {
    /// The lowest suffix of a `visDGField` row that no data graphic of the drawing has; it is taken.
    fn suffix(&mut self) -> u32 {
        saved::lowest_free(&mut self.suffixes)
    }

    /// Takes `count` ids in a row and gives the first.
    fn take(&mut self, count: usize) -> Result<u32, Problem> {
        let first = self.next.checked_add(1);
        let last = u32::try_from(count).ok().and_then(|n| self.next.checked_add(n));
        match (first, last) {
            (Some(first), Some(last)) => {
                self.next = last;
                Ok(first)
            }
            _ => Err(Problem::failed("no shape ids are left on the page")),
        }
    }
}

fn number_cell(formula: String, value: f64) -> Cell {
    Cell::with_formula(&formula, Some(Value::from_text(&crate::stencil::number_text(value)))).with_unit("IN")
}

/// The cell of a pin: a number where its place needs no cell (Left Edge, Bottom Edge), else a formula.
fn pin_cell((formula, value): place::Written) -> Cell {
    if formula.is_empty() {
        Cell::constant(Value::from_text(&crate::stencil::number_text(value))).with_unit("IN")
    } else {
        number_cell(formula, value)
    }
}

fn set(shape: &mut Shape, name: &str, cell: Cell) -> Result<(), Problem> {
    shape.counted_sheet().set_cell(&CellAddr::direct(name), cell)?;
    Ok(())
}

/// Names a member: as the member it takes the place of was named, else by its style while no shape of the page has that name, and else with its `ID` after a dot, and no `NameU`, as the
/// reference leaves it out.
fn name_member(doc: &Document, page: u32, member: &mut Shape, style: &str, old: Option<&Old>, given: &mut HashSet<String>) {
    if let Some(old) = old {
        member.name.clone_from(&old.name);
        member.name_u.clone_from(&old.name_u);
        return;
    }
    let free = !given.contains(style) && *instance_name(doc, page, style, member.id, None) == *style;
    if free {
        given.insert(style.to_owned());
        member.name = Some(Arc::from(style));
        member.name_u = Some(Arc::from(style));
    } else {
        member.name = Some(Arc::from(format!("{style}.{}", member.id).as_str()));
        member.name_u = None;
    }
}

/// What a change of a shape's graphic needs: the shape's members it held, and what is going.
struct Before<'a> {
    old: &'a [Old],
    gone: &'a HashSet<u32>,
}

/// The `User` rows that work out what item `n` (counted from 1) compares: its value, for an expression, a Color by Value and an icon set, and an icon set's operands.
fn value_rows(item: &Item, n: usize, field: Option<&Field>, icons: bool, listed: &[Field]) -> Vec<(String, String)> {
    let mut rows = Vec::new();
    // A Color by Value item reads a field of Shape Data directly; it holds a row of its own only for an expression, and where an assignment sets a text colour, which is written again when
    // the data changes.
    let text_colours = item.kind == ItemType::ColorByValue && item.assignments.iter().any(|a| a.text_color.is_some());
    if field.is_none() || text_colours {
        let formula = field.map_or_else(|| item.field.trim().to_owned(), |f| format!("Prop.{}", f.row));
        rows.push((value_row(n), formula));
    }
    if icons {
        rows.extend(icon_set::operand_rows(item, n, listed));
    }
    rows
}

/// The item at `n` of the list as it is drawn with `look`, reading `source`; `None` where the definition master holds no member for it.
fn drawn_item(drawing: &Drawing<'_>, n: usize, look: Look, source: String, field: Option<&Field>) -> Option<Drawn> {
    let item = drawing.definition.items.get(n)?;
    let slot = drawing.slots.iter().copied().find(|s| s.item == Some(n))?;
    let basis = matches!(look, Look::Icons(_) | Look::OwnIcons).then(|| icon_set::basis(field));
    Some(Drawn {
        slot,
        master: slot.master?,
        look,
        position: item.place(drawing.definition.default_position),
        default: item.use_default_position,
        lift: text_styles::lift(item),
        wide: callout::follows_shape(item),
        source,
        value: field.map(|f| f.value.clone()),
        label: label_of(item, field),
        first: 0,
        basis,
        own_rows: Vec::new(),
    })
}

/// What the items of the definition give the shape `host`, whose data is `listed`: the `User` rows that work out what they compare, and the items that draw, in list order.
fn items_on(host: u32, drawing: &Drawing<'_>, listed: &[Field]) -> (Vec<(String, String)>, Vec<Drawn>) {
    let mut values = Vec::new();
    let mut drawn = Vec::new();
    for (n, item) in drawing.definition.items.iter().enumerate() {
        let Some((source, field)) = source_of(host, &value_row(n + 1), &item.field, listed) else { continue };
        // Color by Value draws nothing: it has no look.
        let look = look_of(item, source.clone(), field, further_values(host, n + 1, item, listed, &mut values));
        values.extend(value_rows(item, n + 1, field, matches!(look, Some(Look::Icons(_) | Look::OwnIcons)), listed));
        drawn.extend(look.and_then(|look| drawn_item(drawing, n, look, source, field)));
    }
    (values, drawn)
}

/// The shape being drawn on, and what its members are placed by.
struct Around<'a> {
    doc: &'a Document,
    drawing: &'a Drawing<'a>,
    held: &'a Before<'a>,
    host: u32,
    /// The shape's width and height.
    size: (f64, f64),
    /// The items that draw, in list order, and the box of each.
    drawn: &'a [Drawn],
    boxes: &'a [Boxed],
}

/// Writes on `member` the pins the member of `key` keeps, if it keeps them. → whether it did.
fn put_kept_pins(on: &Around<'_>, member: &mut Shape, key: Key) -> Result<bool, Problem> {
    let Some((x, y)) = kept_pins(on.held.old, key, on.drawing.was, on.drawing.definition) else { return Ok(false) };
    set(member, "PinX", without_gone(x, on.held.gone))?;
    set(member, "PinY", without_gone(y, on.held.gone))?;
    Ok(true)
}

/// The border round the items at the default position, where there are any.
fn border_member(on: &Around<'_>, slot: &Slot, ids: &mut Ids, given: &mut HashSet<String>) -> Result<Option<Shape>, Problem> {
    let Some(master) = slot.master else { return Ok(None) };
    let (drawing, default) = (on.drawing, on.drawing.definition.default_position);
    let stacked: Vec<Boxed> = on.drawn.iter().zip(on.boxes).filter(|(d, _)| d.default).map(|(_, b)| *b).collect();
    let gap = BORDER_GAP / UNITS_PER_INCH * drawing.k;
    let Some(around) = place::border(on.host, on.size, default, &stacked, gap, &drawing.gap) else { return Ok(None) };
    let stays = reused(on.held.old, slot);
    let id = match stays {
        Some(old) => old.id,
        None => ids.take(1)?,
    };
    let mut member = frame(id, around);
    member.master = Some(master);
    put_kept_pins(on, &mut member, Key::Border)?;
    instance::write_member_rows(&mut member, Some(default))?;
    // The width of the widest member at the default position and the height of their stack, in inches, as the member's own `visDGMinBorderSize` (DiaCraft's own formula).
    let per_inch = if drawing.k > 0.0 { drawing.k } else { 1.0 };
    let (width, height) = (stacked.iter().map(|b| b.width).fold(0.0, f64::max) / per_inch, stacked.iter().map(|b| b.height).sum::<f64>() / per_inch);
    let size = format!("PNT({},{})", crate::stencil::number_text(width), crate::stencil::number_text(height));
    saved::set_user(&mut member, saved::BORDER_SIZE_ROW, Cell::with_formula(&size, Some(Value::from_text(&size))).with_unit("PNT"))?;
    name_member(on.doc, drawing.page, &mut member, page::BORDER_NAME, stays, given);
    page::put_on_layer(&mut member, drawing.layer)?;
    Ok(Some(member))
}

/// The name of a part of a member that shows a field's text, and the formula and picture of the field.
type Tag = (&'static str, String, Option<String>);

/// The member that draws item `n` of the list, with what its parts show; `None` for an item that draws nothing on the shape.
fn item_member(on: &Around<'_>, n: usize, given: &mut HashSet<String>) -> Result<Option<(Shape, Vec<Tag>)>, Problem> {
    let drawing = on.drawing;
    let Some(index) = on.drawn.iter().position(|d| d.slot.item == Some(n)) else { return Ok(None) };
    let (Some(d), Some(b), Some(item)) = (on.drawn.get(index), on.boxes.get(index).copied(), drawing.definition.items.get(n)) else {
        return Ok(None);
    };
    // The items of one place, in their order.
    let stack: Vec<Boxed> = on.drawn.iter().zip(on.boxes).filter(|(o, _)| o.position == d.position).map(|(_, b)| *b).collect();
    let place_in_stack = stack.iter().position(|s| s.id == b.id).unwrap_or(0);
    let Some((x, y)) = place::pins(on.host, on.size, d.position, &stack, place_in_stack, &drawing.gap) else { return Ok(None) };
    // An item at its own position stands as the reference's does: each pin refers only to the cells its place needs. An item under another at its place keeps the stack's
    // pin up, which refers to the others.
    let lift = d.lift * offset_step(drawing.units, drawing.k);
    let (x, y) = if d.default {
        (x, place::raised(y, lift))
    } else {
        let across = place::own_across(&format!("Sheet.{}!Width", on.host), (on.size.0, b.width), d.position.horizontal, b.offset, &drawing.gap);
        let up = if stack.len() == 1 {
            place::own_up(&format!("Sheet.{}!Height", on.host), (on.size.1, b.height), d.position.vertical, lift, &drawing.gap)
        } else {
            place::raised(y, lift)
        };
        (across, up)
    };
    let mut member = d.look.shape(on.doc, d.first, drawing.k, d.master, (b.width, b.height))?;
    instance::renumber(&mut member, d.first, b.id);
    // An item keeps its paper size when its shape is sized: a resize of a group stretches the numbers its members hold, and leaves a formula as it is. A Text callout whose
    // Callout Width is 0 is as wide as its shape and follows it: its width is a formula over the shape's.
    let across = if d.wide {
        place::callout_width(&format!("Sheet.{}!Width", on.host), on.size.0, d.position, callout::WIDTH * drawing.k)
    } else {
        (format!("{} in", crate::stencil::number_text(b.width)), b.width)
    };
    set(&mut member, "Width", number_cell(across.0, across.1))?;
    set(&mut member, "Height", number_cell(format!("{} in", crate::stencil::number_text(b.height)), b.height))?;
    if !put_kept_pins(on, &mut member, d.slot.key)? {
        set(&mut member, "PinX", pin_cell(x))?;
        set(&mut member, "PinY", pin_cell(y))?;
    }
    let shows = Shows { source: &d.source, value: d.value.as_deref(), label: &d.label };
    let default = d.default.then_some(drawing.definition.default_position);
    instance::write_item_rows(on.doc, &mut member, d.master, item, default, &shows)?;
    for (row, cell) in &d.own_rows {
        saved::set_user(&mut member, row, cell.clone())?;
    }
    name_member(on.doc, drawing.page, &mut member, &item.style, reused(on.held.old, &d.slot), given);
    page::put_on_layer(&mut member, drawing.layer)?;
    Ok(Some((member, d.look.tags())))
}

/// The rows a page member of an icon set item holds of its own: its field row, on a suffix it keeps while it stays and else a new one, and the icon number.
fn icon_rows(host: u32, drawing: &Drawing<'_>, held: &Before<'_>, ids: &mut Ids, d: &Drawn, listed: &[Field]) -> Vec<(String, Cell)> {
    let (Some(basis), Some(n)) = (d.basis.as_ref(), d.slot.item) else { return Vec::new() };
    let Some(item) = drawing.definition.items.get(n) else { return Vec::new() };
    let suffix = reused(held.old, &d.slot).and_then(|o| o.suffix).unwrap_or_else(|| ids.suffix());
    icon_set::member_rows(host, n + 1, item, &d.source, basis, listed, suffix)
}

/// What `drawing` draws on the shape at `at`: its values, its members with their places, and the texts they show.
fn plan(
    doc: &Document,
    at: &ShapeRef,
    drawing: &Drawing<'_>,
    held: &Before<'_>,
    ids: &mut Ids,
    given: &mut HashSet<String>,
) -> Result<Plan, Problem> {
    let sheet = SheetRef::Shape(at.clone());
    let host = doc.shape(at).ok_or_else(|| Problem::failed("the shape went away"))?;
    let reader = Reader::new(doc);
    let size = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
    if !(size.0.is_finite() && size.1.is_finite()) {
        return Err(Problem::failed(format!("shape {} has no box on the page", host.id)));
    }
    let listed = crate::draw::shapedata::read_at(doc, at)?.fields;
    let (values, mut drawn) = items_on(host.id, drawing, &listed);
    // The ids first: the places of a stack read one another's heights.
    let mut boxes: Vec<Boxed> = Vec::with_capacity(drawn.len());
    for d in &mut drawn {
        let (mut width, height) = d.look.size(drawing.units, drawing.k);
        if d.wide {
            width = place::callout_width("", size.0, d.position, callout::WIDTH * drawing.k).1;
        }
        let offset = d.look.way() * offset_step(drawing.units, drawing.k);
        d.first = ids.take(d.look.ids(doc, d.master))?;
        d.own_rows = icon_rows(host.id, drawing, held, ids, d, &listed);
        let id = reused(held.old, &d.slot).map_or(d.first, |o| o.id);
        boxes.push(Boxed { id, width, height, offset });
    }
    let on = Around { doc, drawing, held, host: host.id, size, drawn: &drawn, boxes: &boxes };
    let mut members = Vec::new();
    let mut tags = Vec::new();
    // The members in the order of the definition master: the border, then the items, the last of the list first.
    for slot in &drawing.slots {
        let Some(n) = slot.item else {
            members.extend(border_member(&on, slot, ids, given)?);
            continue;
        };
        if let Some((member, shown)) = item_member(&on, n, given)? {
            tags.extend(shown.into_iter().map(|(part, formula, format)| (members.len(), part, formula, format)));
            members.push(member);
        }
    }
    Ok(Plan { at: at.clone(), values, members, tags })
}

// ---- drawing -------------------------------------------------------------------------------------------------------------------

/// A shape to draw a graphic on, with the members it holds of the same graphic.
struct Job {
    host: u32,
    old: Vec<Old>,
}

/// Where the shapes `ids` of a page are, in the order named.
fn places_of(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<ShapeRef>, Problem> {
    let named = scan::Named::of(doc, page, ids.iter().copied())?;
    ids.iter().map(|id| named.require(*id)).collect()
}

/// Gives back the cells the graphic wrote on its shape, and takes its rows off.
fn unwrite(doc: &mut Document, page_id: u32, at: &ShapeRef) -> Result<(), Problem> {
    colour::restore(doc, page_id, at, Kept::All)?;
    let shape = shape_mut(doc, page_id, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    let hosted = page::is_host(shape);
    let mut sheet = shape.counted_sheet();
    colour::remove_user_rows(&mut sheet, |name| {
        name.starts_with(super::VALUE_ROW)
            || (hosted
                && (name == page::FORMAT_ROW
                    || name == super::saved::DEFAULT_POS_ROW
                    || name == page::LAYOUT_ROW
                    || name == colour::FILL_ROW
                    || name == colour::OLD_COLOURS_ROW))
    })?;
    Ok(())
}

/// Draws `definition`, which the drawing holds, on the shapes of `jobs` of the page, in place of the members they hold, keeping those that stay. `was` is the definition as it
/// was before the change that draws it. New ids are above `above`. → the highest id given.
fn draw(doc: &mut Document, page_id: u32, jobs: &[Job], definition: &Definition, was: &Definition, above: u32) -> Result<u32, Problem> {
    for item in definition.items.iter().filter(|i| i.kind != ItemType::ColorByValue) {
        style_master::ensure(doc, item.kind, &item.style)?;
    }
    if definition.has_border() {
        page::border_master(doc)?;
    }
    let slots = slots_now(doc, definition);
    // Before anything is taken out, so that no `ID` is given twice.
    let (highest, _) = page_stats(doc, page_id).ok_or_else(|| Problem::bad(format!("there is no page {page_id}")))?;
    let hosts: Vec<u32> = jobs.iter().map(|j| j.host).collect();
    let Leaving { gone, stay, anything } = leaving(doc, page_id, jobs, definition, &slots)?;
    if !gone.is_empty() {
        let mut going: Vec<u32> = gone.iter().copied().collect();
        going.sort_unstable();
        delete_shapes(doc, page_id, &going)?;
    }
    for at in places_of(doc, page_id, &hosts)? {
        unwrite(doc, page_id, &at)?;
    }
    let layer = if anything { page::data_layer(doc, page_id)? } else { 0 };
    let room = if anything { page::callout_gap(doc, page_id)? } else { super::saved::GAP };
    let k = units_per_inch(doc, page_id);
    let drawing =
        Drawing { page: page_id, definition, was, slots, units: Units::of_page(doc, page_id), k, layer, gap: Gap { length: room * k, per_inch: k } };
    let mut ids = Ids { next: highest.max(above), suffixes: saved::used_suffixes(doc, 0) };
    let mut given = HashSet::new();
    let mut plans = Vec::with_capacity(jobs.len());
    for (job, at) in jobs.iter().zip(places_of(doc, page_id, &hosts)?) {
        plans.push(plan(doc, &at, &drawing, &Before { old: &job.old, gone: &gone }, &mut ids, &mut given)?);
    }
    check_room(doc, page_id, &plans, &stay)?;
    let defining = page::definition_master(doc, &definition.name)
        .map(|m| m.id)
        .and_then(|id| doc.masters.iter().find(|m| m.id == id).map(Arc::clone))
        .ok_or_else(|| Problem::failed("the data graphic is not where it was"))?;
    let before = doc.clone();
    let mut made = Vec::new();
    for plan in &plans {
        made.extend(write_plan(doc, page_id, plan, definition, &defining, &stay)?);
    }
    crate::draw::settle::settle(doc, &before, page_id, &made, &[])?;
    finish(doc, page_id, &plans, definition)?;
    Ok(ids.next)
}

/// What the members the shapes of `jobs` hold become when the definition is drawn on them again.
struct Leaving {
    /// The members that go, and those that stay.
    gone: HashSet<u32>,
    stay: HashSet<u32>,
    /// Whether any of the shapes draws a member.
    anything: bool,
}

fn leaving(doc: &Document, page_id: u32, jobs: &[Job], definition: &Definition, slots: &[Slot]) -> Result<Leaving, Problem> {
    let hosts: Vec<u32> = jobs.iter().map(|j| j.host).collect();
    let mut found = Leaving { gone: HashSet::new(), stay: HashSet::new(), anything: false };
    for (job, at) in jobs.iter().zip(places_of(doc, page_id, &hosts)?) {
        let listed = crate::draw::shapedata::read_at(doc, &at)?.fields;
        let wanted = drawn_on(job.host, definition, slots, &listed);
        found.anything |= !wanted.is_empty();
        let kept: HashSet<u32> = wanted.iter().filter_map(|slot| reused(&job.old, slot)).map(|o| o.id).collect();
        found.gone.extend(job.old.iter().map(|o| o.id).filter(|id| !kept.contains(id)));
        found.stay.extend(kept);
    }
    Ok(found)
}

/// Once the members are on the page: the texts their tags show, the shapes' colours and the icons.
fn finish(doc: &mut Document, page_id: u32, plans: &[Plan], definition: &Definition) -> Result<(), Problem> {
    for plan in plans {
        for (member, part, formula, format) in &plan.tags {
            show_text(doc, page_id, plan, (*member, *part), formula, format.as_deref())?;
        }
    }
    let mut written = Vec::new();
    for plan in plans {
        written.extend(colour::colour(doc, page_id, &plan.at, &definition.items)?);
    }
    if !written.is_empty() {
        settle_cells(doc, page_id, written)?;
    }
    Ok(())
}

/// Refuses a drawing that would put more shapes on the page than it holds: what the plans add, less the members that stay and are put again.
fn check_room(doc: &Document, page_id: u32, plans: &[Plan], stay: &HashSet<u32>) -> Result<(), Problem> {
    let (_, count) = page_stats(doc, page_id).ok_or_else(|| Problem::bad(format!("there is no page {page_id}")))?;
    let added: usize = plans.iter().flat_map(|p| p.members.iter()).map(|m| subtree_ids(m).len()).sum();
    let mut replaced = 0_usize;
    for plan in plans {
        if let Some(host) = doc.shape(&plan.at) {
            replaced += host.children.iter().filter(|c| !c.del && stay.contains(&c.id)).map(|c| subtree_ids(c).len()).sum::<usize>();
        }
    }
    if count.saturating_sub(replaced).saturating_add(added) > MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    Ok(())
}

/// Writes a shape's rows, its cells and its members, in place of the members `stay` that it holds. → the `ID`s of the members.
fn write_plan(
    doc: &mut Document,
    page_id: u32,
    plan: &Plan,
    definition: &Definition,
    master: &Master,
    stay: &HashSet<u32>,
) -> Result<Vec<u32>, Problem> {
    if plan.at.path.len() + 2 >= MAX_SHAPE_DEPTH && !plan.members.is_empty() {
        return Err(Problem::failed("the shape is inside too many groups to draw a data graphic on it"));
    }
    let shape = shape_mut(doc, page_id, &plan.at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    page::write_host_rows(shape, master, definition.default_position)?;
    for (row, formula) in &plan.values {
        let cell = Cell::with_formula(formula, None);
        shape.counted_sheet().set_cell(&CellAddr::in_row("User", None, RowKey::name(row), "Value"), cell)?;
    }
    if !plan.members.is_empty() {
        let own = shape.children.iter().any(|c| !c.del && !stay.contains(&c.id));
        let mut writes = vec![(CellAddr::direct("LockCalcWH"), Cell::constant(Value::from_text("1")))];
        shape.kind = ShapeType::Group;
        // The items stand over the shape's own geometry; a group a person made is drawn as it was.
        if !own {
            writes.push((CellAddr::direct("DisplayMode"), Cell::constant(Value::from_text("1"))));
        }
        colour::keep_and_write(doc, page_id, &plan.at, writes)?;
    }
    let shape = shape_mut(doc, page_id, &plan.at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    let mut members: Vec<Arc<Shape>> = shape.children.iter().filter(|c| c.del || !stay.contains(&c.id)).cloned().collect();
    members.extend(plan.members.iter().cloned().map(Arc::new));
    shape.edit_members(|list| *list = ShapeList::from_vec(members));
    if definition.hides_text {
        let hidden = Cell::constant(Value::from_text("1")).with_unit("BOOL");
        colour::keep_and_write(doc, page_id, &plan.at, vec![(CellAddr::direct("HideText"), hidden)])?;
    }
    Ok(plan.members.iter().map(|m| m.id).collect())
}

/// Puts a field into the text of the part `part` of member `member` of the shape of `plan`, which shows `formula` and follows it.
fn show_text(
    doc: &mut Document,
    page_id: u32,
    plan: &Plan,
    (member, part): (usize, &str),
    formula: &str,
    format: Option<&str>,
) -> Result<(), Problem> {
    let wanted = plan.members.get(member).map(|m| m.id).ok_or_else(|| Problem::failed("the item went away"))?;
    let host = doc.shape(&plan.at).ok_or_else(|| Problem::failed("the shape went away"))?;
    let found = host.children.iter().enumerate().find(|(_, c)| !c.del && c.id == wanted).and_then(|(at, item)| {
        let (tag_at, tag) = item.children.iter().enumerate().find(|(_, c)| user_value(c, super::PART_ROW).as_deref() == Some(part))?;
        Some((u32::try_from(at).ok()?, u32::try_from(tag_at).ok()?, tag.id))
    });
    let Some((at, tag_at, tag_id)) = found else { return Err(Problem::failed("the tag went away")) };
    let mut path = plan.at.path.clone();
    path.extend([at, tag_at]);
    let tag = ShapeRef { owner: Owner::Page(page_id), path };
    let planned = fields::plan(doc, &tag, "custom", None, Some(formula), format)?;
    fields::insert_field(doc, page_id, tag_id, None, &planned, &fields::Env::none())?;
    Ok(())
}

// ---- the commands ----------------------------------------------------------------------------------------------------------------

/// Takes the data graphic of each of the shapes `hosts` off: its members, the cells it wrote and its rows. → the `ID`s of the members taken out.
pub(super) fn strip(doc: &mut Document, page_id: u32, hosts: &[u32]) -> Result<Vec<u32>, Problem> {
    let places = places_of(doc, page_id, hosts)?;
    let members: Vec<u32> =
        places.iter().filter_map(|at| doc.shape(at)).flat_map(|h| h.children.iter().filter(|c| page::is_member(doc, c)).map(|c| c.id)).collect();
    if !members.is_empty() {
        delete_shapes(doc, page_id, &members)?;
    }
    // Found again: taking members out moves the shapes that stood after them in their lists.
    for at in places_of(doc, page_id, hosts)? {
        unwrite(doc, page_id, &at)?;
    }
    Ok(members)
}

/// What [`apply_definition`] did.
#[derive(Debug, Default)]
pub(crate) struct Given {
    /// The shapes given the graphic, in the order named.
    pub shapes: Vec<u32>,
    /// The highest `ID` given.
    pub highest: u32,
}

/// The shapes the `ids` of a page stand for, each once, in the order named: a member of a data graphic, or what is inside one, stands for its shape, and a design graphic for the shape it
/// shows. A guide and a picture are refused.
fn named_hosts(doc: &Document, page_id: u32, ids: &[u32]) -> Result<Vec<u32>, Problem> {
    let graphics = graphics_on(doc, page_id)?;
    let hosts = super::hosts(doc, page_id, ids, &graphics)?;
    for (id, at) in hosts.iter().zip(places_of(doc, page_id, &hosts)?) {
        match doc.shape(&at).map(|s| &s.kind) {
            Some(ShapeType::Guide) => return Err(Problem::bad(format!("shape {id} is a guide and holds no data to show"))),
            Some(ShapeType::Foreign) => return Err(Problem::bad(format!("shape {id} is a picture, and a data graphic cannot be drawn on it"))),
            _ => {}
        }
    }
    Ok(hosts)
}

/// The shapes among `hosts` that name the definition called `name`.
fn those_that_name(doc: &Document, page_id: u32, hosts: &[u32], name: &str) -> Result<HashSet<u32>, Problem> {
    let known = Definitions::of(doc.masters.iter());
    let target = page::definition_master(doc, name).map(|m| m.id);
    let places = places_of(doc, page_id, hosts)?;
    let named = hosts.iter().zip(&places).filter(|(_, at)| target.is_some() && doc.shape(at).and_then(|s| known.named_by(s)).map(|m| m.id) == target);
    Ok(named.map(|(id, _)| *id).collect())
}

/// The definition the shape at `at` names, if the drawing has it.
fn definition_of(doc: &Document, at: &ShapeRef) -> Option<Definition> {
    let known = Definitions::of(doc.masters.iter());
    let master = known.named_by(doc.shape(at)?)?;
    definition::read(master)
}

/// Gives the shapes `ids` of a page the definition called `name` and draws it, in place of any data graphic each had (a shape has one). A shape that had it keeps the members that
/// stay, as a redraw does. New ids are above `above`.
pub(crate) fn apply_definition(doc: &mut Document, page_id: u32, ids: &[u32], name: &str, above: u32) -> Result<Given, Problem> {
    require_page(doc, page_id)?;
    let definition =
        definition::find(doc, name).ok_or_else(|| Problem::bad(format!("there is no data graphic called `{}`", crate::error::shown(name))))?;
    let hosts = named_hosts(doc, page_id, ids)?;
    // A design graphic a shape had goes first.
    let wanted: HashSet<u32> = hosts.iter().copied().collect();
    let old: Vec<u32> = graphics_on(doc, page_id)?.iter().filter(|g| g.host.is_some_and(|h| wanted.contains(&h))).map(|g| g.id).collect();
    if !old.is_empty() {
        delete_shapes(doc, page_id, &old)?;
    }
    let had_it = those_that_name(doc, page_id, &hosts, &definition.name)?;
    let others: Vec<u32> = hosts.iter().copied().filter(|id| !had_it.contains(id)).collect();
    strip(doc, page_id, &others)?;
    let mut jobs = Vec::with_capacity(hosts.len());
    for (id, at) in hosts.iter().zip(places_of(doc, page_id, &hosts)?) {
        let old = if had_it.contains(id) { old_members(doc, &at, &definition)? } else { Vec::new() };
        jobs.push(Job { host: *id, old });
    }
    let highest = draw(doc, page_id, &jobs, &definition, &definition, above)?;
    Ok(Given { shapes: hosts, highest })
}

/// Draws again every shape of every page that names the definition called `name`, as the definition is now. `was` is the definition as it was before the change, where it was there:
/// which item each member draws is told by it. `floors` gives, for a page, an id the new ids are to be above. → the highest id given on each page that was drawn.
pub(crate) fn redraw(doc: &mut Document, name: &str, was: Option<&Definition>, floors: &HashMap<u32, u32>) -> Result<HashMap<u32, u32>, Problem> {
    let mut given = HashMap::new();
    let Some(definition) = definition::find(doc, name) else { return Ok(given) };
    let was = was.unwrap_or(&definition);
    let pages: Vec<u32> = doc.pages.iter().map(|p| p.id).collect();
    for page_id in pages {
        let ids: Vec<u32> =
            definition::hosts_on(doc, page_id, None)?.into_iter().filter(|h| same_name(&h.definition, &definition.name)).map(|h| h.shape).collect();
        if ids.is_empty() {
            continue;
        }
        let mut jobs = Vec::with_capacity(ids.len());
        for (id, at) in ids.iter().zip(places_of(doc, page_id, &ids)?) {
            jobs.push(Job { host: *id, old: old_members(doc, &at, was)? });
        }
        let above = floors.get(&page_id).copied().unwrap_or(0);
        given.insert(page_id, draw(doc, page_id, &jobs, &definition, was, above)?);
    }
    Ok(given)
}

/// The shapes of a page that hold one of the fields the definition called `name` shows (with nothing selected the graphic goes to these), in drawing order. A shape that
/// is part of a data graphic, a guide and a picture are not looked at, and a shape on a locked layer is passed over, as it is not edited (a call that names shapes
/// is refused for one by the registry). More than [`MAX_HOSTS`] are refused.
pub(crate) fn holders(doc: &Document, page_id: u32, name: &str) -> Result<Vec<u32>, Problem> {
    let definition =
        definition::find(doc, name).ok_or_else(|| Problem::bad(format!("there is no data graphic called `{}`", crate::error::shown(name))))?;
    let labels: Vec<&str> = definition.items.iter().filter_map(|i| braced(&i.field)).collect();
    if labels.is_empty() {
        return Err(Problem::bad("the data graphic shows no Shape Data field, so it names no shapes: give `ids`"));
    }
    let top = &doc.page(page_id).ok_or_else(|| Problem::bad(format!("there is no page {page_id}")))?.shapes;
    let mut stack: Vec<ShapeRef> =
        (0..top.len()).rev().filter_map(|i| u32::try_from(i).ok()).map(|i| ShapeRef { owner: Owner::Page(page_id), path: vec![i] }).collect();
    let mut found = Vec::new();
    let mut visits = 0_usize;
    let mut locks = crate::draw::layers::Locks::default();
    let worked = crate::draw::worked::Worked::new(doc);
    while let Some(at) = stack.pop() {
        visits += 1;
        if visits > MAX_SHAPES_PER_PAGE {
            return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
        }
        let Some(shape) = doc.shape(&at).filter(|s| !s.del) else { continue };
        if super::is_graphic(shape) || page::is_member(doc, shape) || matches!(shape.kind, ShapeType::Guide | ShapeType::Foreign) {
            continue;
        }
        // Only a shape with data of its own or a master to take it from is read.
        let may_hold = shape.master.is_some() || shape.master_shape.is_some() || shape.sheet.section(&SectionKey::new("Property", None)).is_some();
        if may_hold {
            let listed = crate::draw::shapedata::read_at(doc, &at)?.fields;
            if labels.iter().any(|l| field_named(&listed, l).is_some())
                && locks.of(&worked, page_id, shape, || SheetRef::Shape(at.clone()))?.is_none()
            {
                if found.len() >= MAX_HOSTS {
                    return Err(Problem::failed(format!(
                        "more than {MAX_HOSTS} shapes of the page hold the data graphic's fields: select some of them"
                    )));
                }
                found.push(shape.id);
            }
        }
        if at.path.len() < MAX_SHAPE_DEPTH {
            stack.extend((0..shape.children.len()).rev().filter_map(|i| u32::try_from(i).ok()).map(|i| at.child(i)));
        }
    }
    Ok(found)
}

/// Whether a change of the data of the shape at `at` is followed by writing its colours again: it has a row of DiaCraft's that works a value out (an expression, a text colour), or it holds
/// the colour rows of the reference, whose formulas call THEME with a colour, which the calculation cannot work out, so that they are drawn by their saved values until then.
fn follows(doc: &Document, at: &ShapeRef) -> bool {
    let Some(shape) = doc.shape(at) else { return false };
    let Some(section) = shape.sheet.section(&SectionKey::new("User", None)) else { return false };
    let works_out = section.rows.iter().any(|r| !r.del && r.name.as_deref().is_some_and(|n| n.starts_with(super::VALUE_ROW)));
    let theirs = section.row(&RowKey::name(colour::FILL_ROW)).and_then(|row| row.cells.get("Value")).is_some_and(|cell| match &cell.formula {
        FormulaSlot::Local(f) => f.source.to_ascii_uppercase().contains("THEME("),
        _ => false,
    });
    works_out || theirs
}

/// Colours the shapes at `hosts` of a page again where their data asks for it. The colour of a shape that DiaCraft drew follows by its own formulas, and the icons.
pub(super) fn follow_values(doc: &mut Document, page_id: u32, hosts: &[ShapeRef]) -> Result<(), Problem> {
    let mut written = Vec::new();
    let chosen: Vec<&ShapeRef> = hosts.iter().filter(|at| follows(doc, at)).collect();
    for at in chosen {
        let Some(definition) = definition_of(doc, at) else { continue };
        colour::restore(doc, page_id, at, Kept::Colours)?;
        written.extend(colour::colour(doc, page_id, at, &definition.items)?);
    }
    if !written.is_empty() {
        settle_cells(doc, page_id, written)?;
    }
    Ok(())
}

// ---- a definition travels with the shapes that name it --------------------------------------------------------------------------

/// The shapes of `shapes` and every shape inside them.
fn every_shape(shapes: &[Arc<Shape>]) -> Vec<&Shape> {
    let mut found = Vec::new();
    let mut stack: Vec<(usize, &Shape)> = shapes.iter().map(|s| (0, &**s)).collect();
    while let Some((depth, shape)) = stack.pop() {
        found.push(shape);
        if depth < MAX_SHAPE_DEPTH {
            stack.extend(shape.children.iter().map(|c| (depth + 1, &**c)));
        }
    }
    found
}

/// The `ID`s of the definition masters of `from` that the shapes `shapes`, or those inside them, name: what a copy takes with them.
pub(crate) fn definition_masters(from: &Document, shapes: &[Arc<Shape>]) -> HashSet<u32> {
    let known = Definitions::of(from.masters.iter());
    let named = every_shape(shapes).into_iter().filter_map(|s| known.named_by(s));
    named.map(|m| m.id).collect()
}

/// Gives page `page` the row `User.msvDGCalloutGap` where any of `shapes`, or a shape inside them, holds members of a data graphic: their pins refer to the row of the page they stand on.
pub(crate) fn carry_gap(doc: &mut Document, page: u32, shapes: &[Arc<Shape>]) -> Result<(), Problem> {
    if every_shape(shapes).into_iter().any(|s| page::holds_members(doc, s)) {
        page::callout_gap(doc, page)?;
    }
    Ok(())
}

/// `shape` and what is inside it, each shape that names a definition of the copy naming the one it is in the drawing instead.
fn renamed(shape: &Arc<Shape>, theirs: &Definitions<'_>, ours: &HashMap<u32, Cell>, depth: usize) -> Result<Arc<Shape>, Problem> {
    if depth >= MAX_SHAPE_DEPTH {
        return Ok(Arc::clone(shape));
    }
    let mut changed: Option<Shape> = None;
    if let Some(cell) = theirs.named_by(shape).and_then(|m| ours.get(&m.id)) {
        super::saved::set_user(changed.get_or_insert_with(|| (**shape).clone()), page::FORMAT_ROW, cell.clone())?;
    }
    let members = shape.children.iter().map(|m| renamed(m, theirs, ours, depth + 1)).collect::<Result<Vec<_>, _>>()?;
    if shape.children.iter().zip(&members).any(|(was, now)| !Arc::ptr_eq(was, now)) {
        changed.get_or_insert_with(|| (**shape).clone()).edit_members(|list| *list = ShapeList::from_vec(members));
    }
    Ok(changed.map_or_else(|| Arc::clone(shape), Arc::new))
}

/// Brings the definitions among `carried` (the masters a copy from another drawing holds) into `doc`, and has the shapes naming them name the ones they are there: the drawing's definition
/// of the same name when it is the same, or one it has that is the same under another name; else the one copied, under its name when the drawing has no master of it and under the next free
/// `Data Graphic.<n>` when it has (ours).
pub(crate) fn bring_definitions(doc: &mut Document, carried: &[Arc<Master>], shapes: Vec<Arc<Shape>>) -> Result<Vec<Arc<Shape>>, Problem> {
    // By the `ID` a definition has in the copy, the row a shape that names it is given in the drawing.
    let mut rows: HashMap<u32, Cell> = HashMap::new();
    for master in carried {
        let Some(definition) = definition::read(master) else { continue };
        let same = |other: &Definition| {
            let mut as_named = definition.clone();
            as_named.name = other.name.clone();
            as_named.same_content(other)
        };
        let held = definition::definitions(doc);
        let found = held.iter().find(|d| same_name(&d.name, &definition.name) && same(d)).or_else(|| held.iter().find(|d| same(d)));
        let name = match found {
            Some(d) => d.name.clone(),
            None => {
                let mut copy = definition.clone();
                let taken = doc.masters.iter().any(|m| [&m.name, &m.name_u].into_iter().flatten().any(|n| same_name(n, &copy.name)));
                if taken {
                    copy.name = definition::next_name(doc);
                }
                let name = copy.name.clone();
                definition::put(doc, copy)?;
                name
            }
        };
        if let Some(here) = page::definition_master(doc, &name) {
            rows.insert(master.id, page::format_cell(here));
        }
    }
    if rows.is_empty() {
        return Ok(shapes);
    }
    let theirs = Definitions::of(carried.iter());
    shapes.iter().map(|s| renamed(s, &theirs, &rows, 0)).collect()
}

#[cfg(kani)]
mod kani_proofs {
    //! Kani and a redraw's ids and pins. **Not proved here:**
    //!
    //! * that pins DiaCraft writes for a member of a shape are told from others (`written_by_us`), and that no pair of texts panics. With `std::fmt::format` put out of
    //!   the way by a stand-in giving the two prefixes `format!` makes for one shape, pins picked from lists of four ran past 600 s, and an item's pins and a border's
    //!   apart, over lists of three, also did: the needle searches of `contains` and `ends_with` over texts picked symbolically are the cost. Every operation it does
    //!   (`starts_with`, `contains`, `ends_with`, `format!` of a `u32`) is total, so it cannot panic;
    //! * `Ids::take` (ids given once, none past `u32::MAX`). An `Ids` holds the field suffixes in a `HashSet`, and making one draws its random keys by
    //!   a system call, which Kani does not model: the harness failed at once. `take` is two `checked_add`s on a `u32` and keeps `next` when it refuses, as reading it
    //!   shows.
}
