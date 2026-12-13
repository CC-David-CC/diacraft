//! A data graphic definition in the reference application's saved form (owner ruling of 2026-12-11): the rows of the master,
//! its top group and its members, read and written. The model is [`super::definition`]; the masters of the styles are [`super::style_master`].
//!
//! * A definition is a master whose page sheet holds `User.visDGNextItemID` and whose one top shape is a group. `MasterType` is written (2) and not
//!   tested. Its page sheet holds the settings; the top group the default position, `PNT(horizontal, vertical)`; and **each item that draws is a member of the group**, which holds a copy
//!   of its style master's top group and sub-shapes with the item's rows and Details. All are on the master's layer `Data Graphic`. **The members are saved in the reverse of the list
//!   order** (the reference's census of 2026-12-11): a new graphic's members stand the highest item number first, and a move reorders the members and changes nothing else. A member is
//!   named as its style; where two have one style, the one of the highest number has the plain name and each other the name, a dot and its own `ID`.
//! * Our rule, until the reference's form has been read. A Color by Value item has no member: its settings are `visDGColorItem` rows of the top group in the reference's form
//!   (`colour_text.rs`: the unique-value and the range method, on a text field or a number field), and for an item that form cannot hold (the range method on a field of another type, a value
//!   or a colour with a single quote, a `theme:` colour word) `User` rows of the top group, each named `DiaCraft`, the item's number and the setting. It comes **first** in the list, before the
//!   items that have members, in the order of the numbers (the census of 2026-12-12). An item's own position is its member's place against the top group, as the reference holds it:
//!   each pin refers only to the cells its place needs (`place::own_across`, `place::own_up`), and no row of DiaCraft's says the place. The tag (`DiaCraftTag`, when not empty) is a row
//!   of the member. **The rules of an icon set** are the reference's: `visDGField` rows for the operands and the field, and the formula `visDGCalloutIconNumber` (`icon_rule`); the
//!   member holds `visDGCalloutItem` 19, `msvCalloutIconCount` 5 and `msvCalloutIconNumber` 0, and no `visDGCalloutField`, `visDGIconField` or row of DiaCraft's.
//! * An own position is read from the cells each pin refers to (the list, `place::read_across` and `place::read_up`); a pin of another form (DiaCraft's own
//!   with both sizes, or one a person wrote) is read from the member's edges against the top group, within 0.001 inch: Center or Middle where it fits, else the first value that does; where
//!   none does, the value of the member its `PinY` refers to, else Center or Middle. A file's `DiaCraftHorizontal` and `DiaCraftVertical`, where a member still has them, win over both. A
//!   member whose pins are in none of DiaCraft's forms keeps them as read until its item is edited.
//! * A file's item that is not read whole (an icon set without DiaCraft's rules; the reference's `visDGColorItem` row) is listed with what is read, and
//!   its rows stay as they are until that item is edited. A member with no number, a number another member has, or no type or field it can read is no item and stays. At most 32 items are read.
//!
//! **Hostile input** (AGENTS.md): what a file holds is cut to the limits of the model, numbers are checked, and no more than [`MAX_MEMBERS_READ`] members are looked at.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellName, Document, FormulaSlot, MAX_NAME_CHARS, Master, Row, RowKey, Section, SectionKey, Shape, ShapeList, ShapeType, Sheet,
    Value,
};
use diacraft_formula::Expr;

use super::colour_text;
use super::definition::{
    Assignment, ColoringMethod, Definition, Horizontal, Item, ItemType, MAX_ASSIGNMENTS, MAX_DETAIL_NAME_CHARS, MAX_DETAILS, MAX_FIELD_CHARS,
    MAX_ITEMS, MAX_VALUE_CHARS, Matches, Operand, OperandKind, Position, RULES, Rule, Vertical,
};
use super::host::FieldKind;
use super::icon_rule::{self, Refer, Used};
use super::settings::{self, Detail, Takes};
use super::{callout, page, place, style_master};
use crate::draw::Problem;
use crate::draw::remap::sheet_refs;
use crate::stencil::{MASTER_SHAPE_ID, number_text};

// ---- the rows ------------------------------------------------------------------------------------------------------------------

/// The row of the page sheet that says a master is a data graphic: the number the next item takes.
const NEXT_ROW: &str = "visDGNextItemID";
const USE_TYPE_ROW: &str = "visUSEType";
const VISIBLE_ROW: &str = "visDGVisible";
const SHOW_BORDER_ROW: &str = "visDGShowBorder";
const HIDE_TEXT_ROW: &str = "visDGHideText";
pub(super) const GAP_ROW: &str = "msvDGCalloutGap";
/// The default position, on the top group; whether a member uses it, on a member; and on a style master 0.
pub(super) const DEFAULT_POS_ROW: &str = "visDGDefaultPos";
const ITEM_ID_ROW: &str = "visDGItemID";
const FIELD_PREFIX: &str = "visDGField";
const CALLOUT_FIELD_ROW: &str = "visDGCalloutField";
const USE_MASTER_ROW: &str = "visDGUseMaster";
const COLOR_ITEM_PREFIX: &str = "visDGColorItem";
pub(super) const BORDER_SIZE_ROW: &str = "visDGMinBorderSize";
/// The rows of an icon set member that say how many icons its set has and which one shows (0 is the first).
pub(super) const ICON_NUMBER_ROW: &str = "msvCalloutIconNumber";
pub(super) const ICON_COUNT_ROW: &str = "msvCalloutIconCount";
/// What `visDGCalloutItem` holds on the member of an icon set; the members of the other types hold 5.
const ICON_CALLOUT_ITEM: &str = "19";
/// The type of an item, on a member and on a style master.
pub(super) const TYPE_ROW: &str = "msvCalloutType";
pub(super) const CALLOUT_ITEM_ROW: &str = "visDGCalloutItem";
pub(super) const STACK_ROW: &str = "visDGStackHeight";
pub(super) const VERSION_ROW: &str = "visVersion";
/// The start of the names of the Shape Data rows of an item's Details, and the row of the value it shows.
const DETAIL_PREFIX: &str = "msvCalloutProp";
pub(super) const SAMPLE_ROW: &str = "msvCalloutField";
/// DiaCraft's own rows.
const OWN_PREFIX: &str = "DiaCraft";
/// The rows files of 0.2.7 builds before a change hold for an own position: read where a member has them, and no longer written.
const HORIZONTAL_ROW: &str = "DiaCraftHorizontal";
const VERTICAL_ROW: &str = "DiaCraftVertical";
const TAG_ROW: &str = "DiaCraftTag";
/// The name of the layer the members are on.
const LAYER: &str = "Data Graphic";
/// The cell of a shape that lists its layers.
const LAYER_MEMBER: &str = "LayerMember";

/// The room between the shape and its items, in inches (`msvDGCalloutGap`).
pub(super) const GAP: f64 = 0.0625;
/// The size of the top group, which stands for the shape the items are placed against: the reference's.
const TOP_SIZE: (f64, f64) = (4.0 / 3.0, 1.0);
/// The highest item number read or given.
pub(super) const MAX_NUMBER: u32 = 1_000_000_000;
/// The most members of a top group that are looked at for items.
const MAX_MEMBERS_READ: usize = 1_024;
/// How near an edge of a member must be to a place to be at it, in inches.
const NEAR: f64 = 0.001;

// ---- reading -------------------------------------------------------------------------------------------------------------------

/// The `User` rows of a sheet by name, each with its `Value` and its `Prompt`. One pass over the section.
pub(super) struct Rows<'a>(HashMap<&'a str, (&'a str, &'a str)>);

impl<'a> Rows<'a> {
    pub(super) fn of(sheet: &'a Sheet) -> Rows<'a> {
        let mut found = HashMap::new();
        if let Some(section) = sheet.section(&SectionKey::new("User", None)) {
            for row in section.rows.iter().filter(|r| !r.del) {
                let Some(name) = row.name.as_deref() else { continue };
                let text = |cell: &str| row.cells.get(cell).and_then(|c| c.value.as_ref()).map_or("", |v| v.text());
                found.entry(name).or_insert((text("Value"), text("Prompt")));
            }
        }
        Rows(found)
    }

    pub(super) fn value(&self, name: &str) -> Option<&'a str> {
        self.0.get(name).map(|(v, _)| *v)
    }

    /// Whether the row holds a truth: 1 or TRUE.
    fn flag(&self, name: &str) -> bool {
        self.value(name).is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("TRUE"))
    }

    /// The names of the rows that start with `prefix`, in no order.
    fn starting<'p>(&'p self, prefix: &'p str) -> impl Iterator<Item = &'a str> + 'p {
        self.0.keys().copied().filter(move |name| name.starts_with(prefix))
    }
}

/// `text` cut to `most` characters: what a file holds past a limit is not read.
pub(super) fn cut(text: &str, most: usize) -> String {
    text.chars().take(most).collect()
}

/// The name of a master: its `Name`, else its `NameU`.
pub(super) fn name_of(master: &Master) -> Option<&str> {
    master.name.as_deref().or(master.name_u.as_deref())
}

/// The one top shape of a master.
fn top_of(master: &Master) -> Option<&Shape> {
    let mut shapes = master.shapes.iter().filter(|s| !s.del);
    let top = shapes.next()?;
    shapes.next().is_none().then_some(&**top)
}

/// Whether a master is a data graphic definition.
pub(super) fn is_definition(master: &Master) -> bool {
    name_of(master).is_some()
        && master.sheet.section(&SectionKey::new("User", None)).is_some_and(|s| s.rows.iter().any(|r| !r.del && r.name.as_deref() == Some(NEXT_ROW)))
        && top_of(master).is_some_and(|top| top.kind == ShapeType::Group)
}

/// A whole number from 1 to [`MAX_NUMBER`] that `text` writes.
pub(super) fn item_number(text: &str) -> Option<u32> {
    let n = diacraft_calc::parse_decimal(text.trim())?;
    (n.fract() == 0.0 && n >= 1.0 && n <= f64::from(MAX_NUMBER)).then_some(n as u32)
}

/// A point `PNT(horizontal, vertical)` in the values.
fn point(text: &str) -> Option<Position> {
    let inner = text.trim().strip_prefix("PNT(")?.strip_suffix(')')?;
    let (h, v) = inner.split_once(',')?;
    let value = |t: &str| {
        let n = diacraft_calc::parse_decimal(t.trim())?;
        (n.fract() == 0.0 && (0.0..=6.0).contains(&n)).then_some(n as u64)
    };
    Some(Position { horizontal: Horizontal::from_value(value(h)?)?, vertical: Vertical::from_value(value(v)?)? })
}

fn number_of(shape: &Shape, cell: &str) -> Option<f64> {
    shape.sheet.cell(cell).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).filter(|n| n.is_finite())
}

/// What the places of the members are measured against: the size of the top group and the gap.
#[derive(Clone, Copy)]
struct Frame {
    size: (f64, f64),
    gap: f64,
}

/// How far an item stands past the edge it is put outside of.
fn gap_across(h: Horizontal, gap: f64) -> f64 {
    match h {
        Horizontal::FarLeft => -gap,
        Horizontal::FarRight => gap,
        _ => 0.0,
    }
}

fn gap_up(v: Vertical, gap: f64) -> f64 {
    match v {
        Vertical::Below => -gap,
        Vertical::Above => gap,
        _ => 0.0,
    }
}

/// The two edges of a member along one direction, the lower first: from its pin, its local pin (the middle where it has none) and its size.
fn edges(member: &Shape, pin: &str, local: &str, size: &str) -> Option<(f64, f64)> {
    let length = number_of(member, size)?;
    let low = number_of(member, pin)? - number_of(member, local).unwrap_or(length * 0.5);
    Some((low, low + length))
}

/// The value of `all` whose place has a member's edges: `middle` where it does, else the first that does. `low_at` gives the lower edge a member of a length has at a value.
fn fitting<T: Copy>(all: [T; 7], middle: T, (low, high): (f64, f64), low_at: impl Fn(T, f64) -> f64) -> Option<T> {
    let fits = |value: T| (low_at(value, high - low) - low).abs() <= NEAR;
    if fits(middle) { Some(middle) } else { all.into_iter().find(|value| fits(*value)) }
}

/// Where across the top group a member stands, if it stands at one of the places.
fn across_of(member: &Shape, frame: Frame) -> Option<Horizontal> {
    fitting(Horizontal::ALL, Horizontal::Center, edges(member, "PinX", "LocPinX", "Width")?, |h, width| {
        let (a, b) = place::across(h);
        frame.size.0 * a + width * b + gap_across(h, frame.gap) - width * 0.5
    })
}

/// Where up the top group a member stands, if it stands at one of the places.
fn up_of(member: &Shape, frame: Frame) -> Option<Vertical> {
    fitting(Vertical::ALL, Vertical::Middle, edges(member, "PinY", "LocPinY", "Height")?, |v, height| {
        let (a, c) = place::up(v);
        frame.size.1 * a + height * c + gap_up(v, frame.gap) - height
    })
}

/// The other member of the top group that the `PinY` formula of a member reads: the one it stands under.
fn leaned_on<'a>(member: &Shape, top: &'a Shape) -> Option<&'a Shape> {
    let FormulaSlot::Local(formula) = &member.sheet.cell("PinY")?.formula else { return None };
    sheet_refs(&formula.source)
        .into_iter()
        .filter(|(_, _, id)| *id != member.id)
        .find_map(|(_, _, id)| top.children.iter().take(MAX_MEMBERS_READ).find(|c| c.id == id))
        .map(|found| &**found)
}

/// The formula a pin holds as text, and what it gives: `None` for a formula where a number is held.
fn pin_of<'m>(member: &'m Shape, name: &str) -> Option<(Option<&'m str>, f64)> {
    let cell = member.sheet.cell(name)?;
    let value = cell.value.as_ref().and_then(|v| v.number()).filter(|n| n.is_finite())?;
    let formula = match &cell.formula {
        FormulaSlot::Local(f) => Some(&*f.source),
        _ => None,
    };
    Some((formula, value))
}

/// The place across a member's `PinX` says by the cells it refers to; a formula of DiaCraft's own form, which refers to both sizes at every place, says none.
fn across_by_cells(member: &Shape, top: &Shape, frame: Frame) -> Option<Horizontal> {
    let (formula, value) = pin_of(member, "PinX")?;
    if formula.is_some_and(|f| place::in_diacraft_form_across(&place::squeezed(f), top.id)) {
        return None;
    }
    place::read_across(formula, value, top.id, frame.size.0, NEAR)
}

/// The place up a member's `PinY` says by the cells it refers to.
fn up_by_cells(member: &Shape, top: &Shape, frame: Frame) -> Option<Vertical> {
    let (formula, value) = pin_of(member, "PinY")?;
    if formula.is_some_and(|f| place::in_diacraft_form_up(&place::squeezed(f), top.id)) {
        return None;
    }
    place::read_up(formula, value, top.id, frame.size.1, NEAR)
}

/// The position of a member that does not use the default and has no row of DiaCraft's, read from the cells its pins refer to and else from its place.
fn own_place(member: &Shape, top: &Shape, frame: Frame) -> Position {
    let other = || leaned_on(member, top);
    Position {
        horizontal: across_by_cells(member, top, frame)
            .or_else(|| across_of(member, frame))
            .or_else(|| other().and_then(|o| across_of(o, frame)))
            .unwrap_or(Horizontal::Center),
        vertical: up_by_cells(member, top, frame)
            .or_else(|| up_of(member, frame))
            .or_else(|| other().and_then(|o| up_of(o, frame)))
            .unwrap_or(Vertical::Middle),
    }
}

/// The type an item's `msvCalloutType` says.
fn kind_of(word: &str) -> Option<ItemType> {
    [("Text Callout", ItemType::Text), ("Heading", ItemType::Text), ("Data Bar", ItemType::DataBar), ("Icon Set", ItemType::IconSet)]
        .into_iter()
        .find(|(w, _)| w.eq_ignore_ascii_case(word.trim()))
        .map(|(_, kind)| kind)
}

/// What `msvCalloutType` says of an item of `kind` and `style`: a Text item of a Heading style is a Heading.
pub(super) fn type_word(kind: ItemType, style: &str) -> &'static str {
    match kind {
        ItemType::Text if style.starts_with("Heading ") => "Heading",
        ItemType::Text => "Text Callout",
        ItemType::DataBar => "Data Bar",
        ItemType::IconSet => "Icon Set",
        ItemType::ColorByValue => "Color by Value",
    }
}

/// The suffix of a `visDGField…` row, the lowest first.
fn field_suffixes(rows: &Rows<'_>) -> Vec<u32> {
    let mut found: Vec<u32> = rows.starting(FIELD_PREFIX).filter_map(|n| n.strip_prefix(FIELD_PREFIX).and_then(suffix_number)).collect();
    found.sort_unstable();
    found
}

/// The number a suffix of upper-case hexadecimal digits writes.
fn suffix_number(suffix: &str) -> Option<u32> {
    (!suffix.is_empty() && suffix.chars().all(|c| c.is_ascii_hexdigit())).then(|| u32::from_str_radix(suffix, 16).ok()).flatten()
}

/// The style a member's name says: a second member of one style has a dot and a number after it, as an instance has.
fn style_in(name: &str) -> &str {
    match name.rsplit_once('.') {
        Some((style, number)) if !style.is_empty() && !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()) => style,
        _ => name,
    }
}

/// The style of a member, by its name.
fn style_of(member: &Shape) -> Option<&str> {
    member.name_u.as_deref().or(member.name.as_deref()).map(style_in)
}

/// The data field of a member that is no icon set: `visDGCalloutField`, else the first `visDGField…` row. An icon set's is told by [`icon_part`].
fn field_of(rows: &Rows<'_>) -> Option<String> {
    let named = rows.value(CALLOUT_FIELD_ROW).filter(|t| !t.is_empty());
    let first = || {
        let suffix = field_suffixes(rows).into_iter().next()?;
        rows.starting(FIELD_PREFIX)
            .find(|n| n.strip_prefix(FIELD_PREFIX).and_then(suffix_number) == Some(suffix))
            .and_then(|n| rows.value(n))
            .filter(|t| !t.is_empty())
    };
    named.or_else(first).map(|t| cut(t, MAX_FIELD_CHARS))
}

/// The text of the last `visDGField…` row of a member, in the order the rows stand in: where an icon set's field is, whatever its formula says.
fn last_field_row(sheet: &Sheet) -> Option<String> {
    let section = sheet.section(&SectionKey::new("User", None))?;
    section
        .rows
        .iter()
        .filter(|r| !r.del && r.name.as_deref().is_some_and(|n| n.strip_prefix(FIELD_PREFIX).and_then(suffix_number).is_some()))
        .filter_map(|r| r.cells.get("Value").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()))
        .rfind(|text| !text.is_empty())
}

/// The rules the formula `visDGCalloutIconNumber` of a member holds, where it is one DiaCraft reads whole.
fn icon_chain(sheet: &Sheet) -> Option<icon_rule::Chain> {
    let row = sheet.section(&SectionKey::new("User", None))?.row(&RowKey::name(icon_rule::NUMBER_ROW))?;
    let FormulaSlot::Local(formula) = &row.cells.get("Value")?.formula else { return None };
    let Ok(expr) = &formula.ast else { return None };
    icon_rule::read(expr, |name| icon_rule::operand_in(sheet, name))
}

/// The field and the five rules of an icon set member: the rules of its formula and the row they compare, else five [Not Used] and the last `visDGField…` row.
fn icon_part(member: &Shape, rows: &Rows<'_>) -> Option<(String, Vec<Rule>)> {
    let chain = icon_chain(&member.sheet);
    let named = chain.as_ref().and_then(|c| c.field_row.as_deref()).and_then(|row| rows.value(row)).filter(|t| !t.is_empty()).map(str::to_owned);
    let field = named.or_else(|| last_field_row(&member.sheet))?;
    let rules = chain.map_or_else(|| vec![Rule::default(); RULES], |c| c.rules);
    Some((cut(&field, MAX_FIELD_CHARS), rules))
}

/// The value of a Details row as the model writes it.
fn detail_value(name: &str, value: &Cell) -> String {
    let text = value.value.as_ref().map_or("", |v| v.text());
    let detail = settings::TEXT_CALLOUT.iter().chain(&settings::DATA_BAR).find(|d| d.row == name);
    let typed = value.unit.as_deref() == Some("STR");
    match detail.map(|d| d.takes) {
        Some(Takes::YesOrNo) if !typed => match text {
            "1" => "Yes".to_owned(),
            "0" => "No".to_owned(),
            other if other.eq_ignore_ascii_case("TRUE") => "Yes".to_owned(),
            other if other.eq_ignore_ascii_case("FALSE") => "No".to_owned(),
            other => cut(other, MAX_VALUE_CHARS),
        },
        // The cell holds inches.
        Some(Takes::Points) if !typed => match diacraft_calc::parse_decimal(text).filter(|n| n.is_finite()) {
            Some(inches) => points_text((inches * 72.0 * 10_000.0).round() / 10_000.0),
            None => cut(text, MAX_VALUE_CHARS),
        },
        _ if name == "msvCalloutPropLabel" && text == "[Default]" => "Default".to_owned(),
        _ => cut(text, MAX_VALUE_CHARS),
    }
}

fn points_text(points: f64) -> String {
    format!("{} pt", number_text(points))
}

/// The Details a member holds: each `msvCalloutProp…` row by its caption, in the order of the rows.
fn details_of(sheet: &Sheet) -> Vec<(String, String)> {
    let Some(section) = sheet.section(&SectionKey::new("Property", None)) else { return Vec::new() };
    section
        .rows
        .iter()
        .filter(|r| !r.del)
        .filter_map(|row| {
            let name = row.name.as_deref()?;
            let suffix = name.strip_prefix(DETAIL_PREFIX)?;
            let label = row.cells.get("Label").and_then(|c| c.value.as_ref()).map_or("", |v| v.text());
            let caption = if label.is_empty() { suffix } else { label };
            let value = row.cells.get("Value").map_or_else(String::new, |c| detail_value(name, c));
            Some((cut(caption, MAX_DETAIL_NAME_CHARS), value))
        })
        .take(MAX_DETAILS)
        .collect()
}

/// The master a member's `visDGUseMaster` names.
pub(super) fn used_master(member: &Shape) -> Option<String> {
    let cell = member.sheet.section(&SectionKey::new("User", None))?.row(&RowKey::name(USE_MASTER_ROW))?.cells.get("Value")?;
    let FormulaSlot::Local(formula) = &cell.formula else { return None };
    match &formula.ast {
        Ok(Expr::Call(call)) if call.is("USE") => match call.args.first() {
            Some(Some(Expr::Str(name))) => Some(cut(name, MAX_NAME_CHARS)),
            _ => None,
        },
        _ => None,
    }
}

/// The item a member of the top group `top` is, with the number `number`; `None` for a member whose type or field cannot be read.
fn item_of(member: &Shape, top: &Shape, number: u32, default: Position, frame: Frame) -> Option<Item> {
    let rows = Rows::of(&member.sheet);
    let kind = kind_of(rows.value(TYPE_ROW)?)?;
    let (field, rules) = if kind == ItemType::IconSet { icon_part(member, &rows)? } else { (field_of(&rows)?, Vec::new()) };
    let mut item = Item::new(kind, &field);
    if let Some(style) = style_of(member) {
        item.style = cut(style, MAX_NAME_CHARS);
    }
    item.details = details_of(&member.sheet);
    if kind == ItemType::IconSet {
        item.rules = rules;
    }
    item.use_default_position = !rows.value(DEFAULT_POS_ROW).is_some_and(|v| v == "0" || v.eq_ignore_ascii_case("FALSE"));
    item.position = if item.use_default_position {
        default
    } else {
        let own = |row: &str| rows.value(row).and_then(|t| t.parse::<u64>().ok());
        match (own(HORIZONTAL_ROW).and_then(Horizontal::from_value), own(VERTICAL_ROW).and_then(Vertical::from_value)) {
            (Some(horizontal), Some(vertical)) => Position { horizontal, vertical },
            _ => own_place(member, top, frame),
        }
    };
    item.tag = cut(rows.value(TAG_ROW).unwrap_or_default(), MAX_VALUE_CHARS);
    item.number = number;
    Some(item)
}

/// The name of DiaCraft's row of the Color by Value item `number`.
fn colour_row(number: u32, setting: &str) -> String {
    format!("{OWN_PREFIX}{number}{setting}")
}

/// The item number a row of DiaCraft's for a Color by Value item names, and the setting: `DiaCraft3Color1Fill` is item 3, `Color1Fill`.
fn colour_row_parts(name: &str) -> Option<(u32, &str)> {
    let rest = name.strip_prefix(OWN_PREFIX)?;
    let end = rest.find(|c: char| !c.is_ascii_digit())?;
    let (digits, setting) = rest.split_at(end);
    let number = digits.parse().ok().filter(|n| (1..=MAX_NUMBER).contains(n))?;
    (matches!(setting, "Field" | "Coloring" | "Tag" | "Row") || setting.starts_with("Color")).then_some((number, setting))
}

/// The method an item's other table has.
fn other_method(method: ColoringMethod) -> ColoringMethod {
    match method {
        ColoringMethod::Unique => ColoringMethod::Range,
        ColoringMethod::Range => ColoringMethod::Unique,
    }
}

/// The rows of one table of DiaCraft's own rows of item `number`: `{table}{k}From`, `To`, `Fill` and `Text`, for `k` from 1 while a fill is there; the rows are of the method `method`.
fn own_rows(rows: &Rows<'_>, number: u32, table: &str, method: ColoringMethod) -> Vec<Assignment> {
    (1..=MAX_ASSIGNMENTS)
        .map_while(|n| {
            let fill = rows.value(&colour_row(number, &format!("{table}{n}Fill")))?;
            let text = |end: &str| cut(rows.value(&colour_row(number, &format!("{table}{n}{end}"))).unwrap_or_default(), MAX_VALUE_CHARS);
            let matches = match method {
                ColoringMethod::Unique => Matches::Value(text("From")),
                ColoringMethod::Range => Matches::Range { from: text("From"), to: text("To") },
            };
            let text_color = rows.value(&colour_row(number, &format!("{table}{n}Text"))).map(|c| cut(c, MAX_NAME_CHARS));
            Some(Assignment { matches, fill: cut(fill, MAX_NAME_CHARS), text_color })
        })
        .collect()
}

/// The Color by Value item DiaCraft's rows of the top group hold for `number`.
fn own_colour(rows: &Rows<'_>, number: u32, default: Position) -> Option<Item> {
    let field = rows.value(&colour_row(number, "Field")).filter(|f| !f.is_empty())?;
    let mut item = Item::new(ItemType::ColorByValue, &cut(field, MAX_FIELD_CHARS));
    item.coloring = rows.value(&colour_row(number, "Coloring")).and_then(ColoringMethod::parse).unwrap_or_default();
    let coloring = item.coloring;
    item.assignments = own_rows(rows, number, "Color", coloring);
    // The rows of the method the item does not use.
    item.other_assignments = own_rows(rows, number, "ColorOther", other_method(coloring));
    item.tag = cut(rows.value(&colour_row(number, "Tag")).unwrap_or_default(), MAX_VALUE_CHARS);
    item.position = default;
    item.number = number;
    Some(item)
}

/// The text of `rest` before the first `stop`, and what comes after it.
pub(super) fn up_to<'t>(rest: &'t str, stop: &str) -> Option<(&'t str, &'t str)> {
    let at = rest.find(stop)?;
    Some((rest.get(..at)?, rest.get(at + stop.len()..)?))
}

/// Whether a text is a data field as an item holds it: a label in braces.
pub(super) fn is_braced(field: &str) -> bool {
    field.len() > 2 && field.starts_with('{') && field.ends_with('}')
}

/// The Color by Value item a `visDGColorItem` text read whole holds: its method is that of the table that stands first, and its other table is the item's other rows.
fn whole_colour(read: colour_text::Read, default: Position) -> Item {
    let mut item = Item::new(ItemType::ColorByValue, &read.field);
    item.coloring = read.method;
    item.assignments = read.rows;
    item.other_assignments = read.other;
    item.position = default;
    item.number = read.number;
    item
}

/// The Color by Value item a `visDGColorItem` row of the reference's holds that is not read whole, which is read only as far as its field: the first text in braces.
fn their_colour(text: &str, number: u32, default: Position) -> Option<Item> {
    let start = text.find('{')?;
    let rest = text.get(start..)?;
    let field = rest.get(..=rest.find('}')?)?;
    (field.len() > 2).then(|| {
        let mut item = Item::new(ItemType::ColorByValue, &cut(field, MAX_FIELD_CHARS));
        item.position = default;
        item.number = number;
        item
    })
}

/// The Color by Value item a `visDGColorItem` row holds, with its number: read whole, the number its text says unless another item has it; else listed by its field, with the number the row
/// of DiaCraft's that points at it says, or the highest below `free` that no other item has.
fn their_item(text: &str, pointer: Option<u32>, taken: &HashSet<u32>, free: &mut u32, default: Position) -> Option<(Item, u32)> {
    if let Some(read) = colour_text::parse(text).filter(|read| !taken.contains(&read.number)) {
        let number = read.number;
        return Some((whole_colour(read, default), number));
    }
    let number = match pointer.filter(|n| !taken.contains(n)) {
        Some(number) => number,
        None => {
            let below = (1..(*free).min(MAX_NUMBER)).rev().take(MAX_MEMBERS_READ).find(|n| !taken.contains(n));
            below.unwrap_or_else(|| {
                *free = free.saturating_add(1);
                *free - 1
            })
        }
    };
    their_colour(text, number, default).map(|item| (item, number))
}

/// Where a master holds an item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Held {
    /// The member of the top group at this place in it.
    Member(usize),
    /// DiaCraft's rows of the top group for a Color by Value item.
    OwnColour,
    /// The reference's `visDGColorItem` row of this name.
    TheirColour(String),
}

/// What a definition master holds.
pub(super) struct Saved<'a> {
    pub top: &'a Shape,
    pub definition: Definition,
    /// For each item of the definition, where the master holds it.
    pub held: Vec<Held>,
    /// The number the next item takes: one more than every number the master holds, and no less than `visDGNextItemID` says.
    pub next: u32,
}

/// The definition a master is, if it is one, with where each item is held.
pub(super) fn parse(master: &Master) -> Option<Saved<'_>> {
    if !is_definition(master) {
        return None;
    }
    let top = top_of(master)?;
    let page = Rows::of(&master.sheet);
    let group = Rows::of(&top.sheet);
    let default_position = group.value(DEFAULT_POS_ROW).and_then(point).unwrap_or_default();
    let frame = Frame {
        size: (number_of(top, "Width").unwrap_or(TOP_SIZE.0), number_of(top, "Height").unwrap_or(TOP_SIZE.1)),
        gap: page.value(GAP_ROW).and_then(diacraft_calc::parse_decimal).filter(|g| g.is_finite()).unwrap_or(GAP),
    };
    let mut found: Vec<(Item, Held)> = Vec::new();
    let mut taken: HashSet<u32> = HashSet::new();
    let mut highest = 0_u32;
    // The list is the members in the reverse of the order they are saved in.
    let saved_order: Vec<&Arc<Shape>> = top.children.iter().take(MAX_MEMBERS_READ).collect();
    for (at, member) in saved_order.into_iter().enumerate().rev() {
        if member.del {
            continue;
        }
        let rows = Rows::of(&member.sheet);
        let Some(number) = rows.value(ITEM_ID_ROW).and_then(item_number) else { continue };
        highest = highest.max(number);
        if taken.contains(&number) {
            continue;
        }
        if let Some(item) = item_of(member, top, number, default_position, frame) {
            taken.insert(number);
            found.push((item, Held::Member(at)));
        }
    }
    // The Color by Value items DiaCraft wrote, and the rows that point at one of the reference's.
    let mut colours: Vec<(Item, Held)> = Vec::new();
    let mut numbers: Vec<u32> = group.starting(OWN_PREFIX).filter_map(|n| colour_row_parts(n).map(|(number, _)| number)).collect();
    numbers.sort_unstable();
    numbers.dedup();
    let mut theirs: Vec<(Option<u32>, &str)> = group.starting(COLOR_ITEM_PREFIX).map(|n| (None, n)).collect();
    theirs.sort_unstable_by_key(|(_, name)| (name.strip_prefix(COLOR_ITEM_PREFIX).and_then(suffix_number), *name));
    for number in numbers.into_iter().take(MAX_MEMBERS_READ) {
        highest = highest.max(number);
        if let Some(target) = group.value(&colour_row(number, "Row")) {
            if let Some(slot) = theirs.iter_mut().find(|(n, name)| n.is_none() && *name == target) {
                slot.0 = Some(number);
            }
            continue;
        }
        if taken.contains(&number) {
            continue;
        }
        if let Some(item) = own_colour(&group, number, default_position) {
            taken.insert(number);
            colours.push((item, Held::OwnColour));
        }
    }
    let said = page.value(NEXT_ROW).and_then(item_number).unwrap_or(1);
    // A reference's row says its number in its text; one that is not read whole, or whose number another item has, takes the highest below `visDGNextItemID` that no other item has.
    let mut free = said.max(highest.saturating_add(1));
    for (pointer, name) in theirs.into_iter().take(MAX_ITEMS) {
        let Some(text) = group.value(name) else { continue };
        if let Some((item, number)) = their_item(text, pointer, &taken, &mut free, default_position) {
            taken.insert(number);
            highest = highest.max(number);
            colours.push((item, Held::TheirColour(name.to_owned())));
        }
    }
    // They have no member, and stand first, before the items that have one, in the order of their numbers (the census of 2026-12-12).
    colours.sort_by_key(|(item, _)| item.number);
    colours.append(&mut found);
    let mut found = colours;
    found.truncate(MAX_ITEMS);
    let (items, held): (Vec<Item>, Vec<Held>) = found.into_iter().unzip();
    let definition = Definition {
        name: cut(name_of(master)?, MAX_NAME_CHARS),
        hidden: page.value(VISIBLE_ROW).is_some_and(|v| v == "0" || v.eq_ignore_ascii_case("FALSE")),
        show_border: page.flag(SHOW_BORDER_ROW),
        hides_text: page.flag(HIDE_TEXT_ROW),
        default_position,
        items,
    };
    Some(Saved { top, definition, held, next: said.max(highest.saturating_add(1)) })
}

// ---- writing -------------------------------------------------------------------------------------------------------------------

pub(super) fn constant(value: &str) -> Cell {
    Cell::constant(Value::from_text(value))
}

pub(super) fn string(value: &str) -> Cell {
    constant(value).with_unit("STR")
}

fn inches(value: f64) -> Cell {
    constant(&number_text(value)).with_unit("IN")
}

fn with_formula(formula: &str, value: &str) -> Cell {
    Cell::with_formula(formula, Some(Value::from_text(value)))
}

fn user_addr(row: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(row), "Value")
}

pub(super) fn set_user(shape: &mut Shape, row: &str, cell: Cell) -> Result<(), Problem> {
    shape.counted_sheet().set_cell(&user_addr(row), cell)?;
    Ok(())
}

pub(super) fn set_cell(shape: &mut Shape, name: &str, cell: Cell) -> Result<(), Problem> {
    shape.counted_sheet().set_cell(&CellAddr::direct(name), cell)?;
    Ok(())
}

/// Takes the rows of the section `section` of `shape` whose names `gone` says go.
fn remove_rows(shape: &mut Shape, section: &str, gone: impl Fn(&str) -> bool) -> Result<(), Problem> {
    let key = SectionKey::new(section, None);
    let mut sheet = shape.counted_sheet();
    if sheet.sheet.section(&key).is_some_and(|s| s.rows.iter().any(|r| r.name.as_deref().is_some_and(&gone))) {
        sheet.section_mut(&key)?.retain_rows(|r| !r.name.as_deref().is_some_and(&gone));
    }
    Ok(())
}

/// Puts a Shape Data row at the end of the section.
pub(super) fn add_property(shape: &mut Shape, name: &str, row_cells: Vec<(&str, Cell)>) -> Result<(), Problem> {
    let key = SectionKey::new("Property", None);
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    for (cell, value) in row_cells {
        row.put_cell(&CellName::new(cell), value)?;
    }
    let mut sheet = shape.counted_sheet();
    if sheet.sheet.section(&key).is_none() {
        sheet.push_section(Arc::new(Section::new("Property", None)));
    }
    sheet.section_mut(&key)?.append_row(Arc::new(row));
    Ok(())
}

/// The value cell of a setting: a number, a truth or a size of letters as the reference saves it, and any text the setting does not take as typed text.
fn value_cell(detail: Option<&Detail>, value: &str) -> Cell {
    match detail.map(|d| d.takes) {
        Some(Takes::YesOrNo) if value == "Yes" => constant("1").with_unit("BOOL"),
        Some(Takes::YesOrNo) if value == "No" => constant("0").with_unit("BOOL"),
        Some(Takes::Points) => {
            let points = value.strip_suffix(" pt").and_then(diacraft_calc::parse_decimal).filter(|n| n.is_finite() && *n > 0.0);
            match points {
                // Written as points only where reading it back gives the same text.
                Some(points) if points_text(points) == value && (points * 10_000.0).fract() == 0.0 => {
                    constant(&(points / 72.0).to_string()).with_unit("PT")
                }
                _ => string(value),
            }
        }
        Some(Takes::Number) if diacraft_calc::parse_decimal(value).is_some_and(|n| n.is_finite() && number_text(n) == value) => constant(value),
        _ if detail.is_some_and(|d| d.row == "msvCalloutPropLabel") && value == "Default" => string("[Default]"),
        _ => string(value),
    }
}

/// The cells of a hidden Shape Data row of Details.
pub(super) fn detail_cells(detail: Option<&Detail>, caption: &str, value: &str, prompt: Option<&str>) -> Vec<(&'static str, Cell)> {
    let takes = detail.map_or(Takes::Text, |d| d.takes);
    let format = match detail {
        Some(d) if d.takes == Takes::List => d.choices.join(";"),
        Some(d) if d.row == "msvCalloutPropLabel" => "[Default]".to_owned(),
        _ => String::new(),
    };
    let editor = prompt.map_or_else(|| detail.map_or("String", |d| d.editor).to_owned(), str::to_owned);
    let mut row_cells = vec![("Value", value_cell(detail, value)), ("Label", string(caption)), ("Prompt", string(&editor))];
    row_cells.push(("Type", constant(&takes.type_code().to_string())));
    if !format.is_empty() {
        row_cells.push(("Format", string(&format)));
    }
    row_cells.extend(hidden_row_cells());
    row_cells
}

/// The cells every hidden Shape Data row of a data graphic has.
pub(super) fn hidden_row_cells() -> [(&'static str, Cell); 5] {
    [
        ("Invisible", constant("1").with_unit("BOOL")),
        ("Verify", constant("0").with_unit("BOOL")),
        ("DataLinked", constant("0").with_unit("BOOL")),
        ("LangID", string("en-US")),
        ("Calendar", constant("0")),
    ]
}

/// A name as a formula holds it: in quotes, a quote doubled.
fn quoted(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// The page sheet of a new definition master.
fn new_page_cells(sheet: &mut Sheet) -> Result<(), Problem> {
    for (name, value, unit) in [
        ("PageWidth", "8.5", Some("IN")),
        ("PageHeight", "11", Some("IN")),
        ("PageScale", "1", Some("IN")),
        ("DrawingScale", "1", Some("IN")),
        ("DrawingSizeType", "0", None),
        ("DrawingScaleType", "0", None),
        ("DrawingResizeType", "1", None),
        ("InhibitSnap", "0", Some("BOOL")),
        ("PageLockReplace", "0", Some("BOOL")),
        ("PageLockDuplicate", "0", Some("BOOL")),
        ("UIVisibility", "0", None),
        ("ShdwType", "0", None),
        ("ShdwObliqueAngle", "0", None),
        ("ShdwScaleFactor", "1", None),
        ("ShdwOffsetX", "0.125", Some("IN")),
        ("ShdwOffsetY", "-0.125", Some("IN")),
    ] {
        let cell = unit.map_or_else(|| constant(value), |u| constant(value).with_unit(u));
        sheet.set_cell(&CellAddr::direct(name), cell)?;
    }
    Ok(())
}

/// Writes the settings into the page sheet of a definition master, adding what a master lacks and leaving what it holds beside them as read.
fn write_page_sheet(master: &mut Master, definition: &Definition, next: u32, new: bool) -> Result<(), Problem> {
    let sheet = Arc::make_mut(&mut master.sheet);
    if new {
        new_page_cells(sheet)?;
    }
    let held: HashMap<String, String> = {
        let rows = Rows::of(sheet);
        [USE_TYPE_ROW, VISIBLE_ROW, SHOW_BORDER_ROW, HIDE_TEXT_ROW, NEXT_ROW, GAP_ROW]
            .into_iter()
            .filter_map(|name| rows.value(name).map(|v| (name.to_owned(), v.to_owned())))
            .collect()
    };
    let flag = |on: bool| if on { "1" } else { "0" }.to_owned();
    let wanted = [
        // Written as read, their meaning not documented.
        (USE_TYPE_ROW, "1".to_owned(), false),
        (VISIBLE_ROW, flag(!definition.hidden), true),
        (SHOW_BORDER_ROW, flag(definition.show_border), true),
        (HIDE_TEXT_ROW, flag(definition.hides_text), true),
        (NEXT_ROW, next.to_string(), true),
        (GAP_ROW, number_text(GAP), false),
    ];
    for (name, value, replace) in wanted {
        let old = held.get(name);
        if old.is_some() && (!replace || old == Some(&value)) {
            continue;
        }
        sheet.set_cell(&user_addr(name), constant(&value))?;
        if old.is_none() {
            let prompt = if name == VISIBLE_ROW { "FALSE" } else { "" };
            sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name(name), "Prompt"), string(prompt))?;
        }
    }
    add_layer(sheet)
}

/// Gives the master's page sheet the layer `Data Graphic` where it has none of that name.
fn add_layer(sheet: &mut Sheet) -> Result<(), Problem> {
    let key = SectionKey::new("Layer", None);
    let rows = sheet.section(&key).map(|s| s.rows.iter().filter(|r| !r.del));
    let named = |row: &Row| row.cells.get("Name").and_then(|c| c.value.as_ref()).is_some_and(|v| v.text().eq_ignore_ascii_case(LAYER));
    if rows.is_some_and(|mut rows| rows.any(|r| named(r))) {
        return Ok(());
    }
    let ix = sheet.section(&key).map_or(0, |s| s.rows.iter().filter_map(|r| r.ix).max().map_or(0, |ix| ix.saturating_add(1)));
    for (name, value) in [
        ("Name", string(LAYER)),
        ("Color", constant("255")),
        ("Status", constant("0")),
        ("Visible", constant("1").with_unit("BOOL")),
        ("Print", constant("1").with_unit("BOOL")),
        ("Active", constant("0").with_unit("BOOL")),
        ("Lock", constant("0").with_unit("BOOL")),
        ("Snap", constant("1").with_unit("BOOL")),
        ("Glue", constant("1").with_unit("BOOL")),
        ("NameUniv", string(LAYER)),
        ("ColorTrans", constant("0")),
    ] {
        sheet.set_cell(&CellAddr::in_row("Layer", None, RowKey::Ix(ix), name), value)?;
    }
    Ok(())
}

/// A group `id` of `size` that holds nothing, its pin at its middle.
pub(super) fn empty_group(id: u32, (width, height): (f64, f64)) -> Result<Shape, Problem> {
    let mut shape = Shape { kind: ShapeType::Group, ..Shape::new(id) };
    for (name, cell) in [
        ("PinX", inches(0.0)),
        ("PinY", inches(0.0)),
        ("Width", inches(width)),
        ("Height", inches(height)),
        ("LocPinX", with_formula("Width*0.5", &number_text(width * 0.5))),
        ("LocPinY", with_formula("Height*0.5", &number_text(height * 0.5))),
    ] {
        set_cell(&mut shape, name, cell)?;
    }
    Ok(shape)
}

/// The highest `ID` of a shape and what is inside it.
fn highest_id(shape: &Shape, depth: usize) -> u32 {
    if depth >= diacraft_doc::MAX_SHAPE_DEPTH {
        return shape.id;
    }
    shape.children.iter().map(|c| highest_id(c, depth + 1)).fold(shape.id, u32::max)
}

/// The numbers of the `visDGField…` rows of a member.
fn suffixes_of(shape: &Shape) -> Vec<u32> {
    field_suffixes(&Rows::of(&shape.sheet))
}

/// The number of the first `visDGField…` row of a shape: where the member of a page keeps its own.
pub(super) fn field_suffix(shape: &Shape) -> Option<u32> {
    suffixes_of(shape).into_iter().next()
}

/// The suffixes of the `visDGField…` rows of the members of data graphics on the pages of the drawing.
fn page_suffixes(doc: &Document) -> HashSet<u32> {
    let mut used = HashSet::new();
    for on_page in doc.pages.iter() {
        let mut visits = 0_usize;
        let mut stack: Vec<(usize, &Shape)> = on_page.shapes.iter().map(|s| (0, &**s)).collect();
        while let Some((depth, shape)) = stack.pop() {
            visits += 1;
            if visits > diacraft_doc::MAX_SHAPES_PER_PAGE {
                break;
            }
            if page::is_member(doc, shape) {
                used.extend(suffixes_of(shape));
            }
            if depth < diacraft_doc::MAX_SHAPE_DEPTH {
                stack.extend(shape.children.iter().map(|c| (depth + 1, &**c)));
            }
        }
    }
    used
}

/// The numbers of the rows named `visDGColorItem…`.
fn colour_suffix(name: &str) -> Option<u32> {
    name.strip_prefix(COLOR_ITEM_PREFIX).and_then(suffix_number)
}

/// The suffixes the data graphics of the drawing use, on its data graphic masters but the master `but` and on the members of its pages.
pub(super) fn used_suffixes(doc: &Document, but: u32) -> HashSet<u32> {
    let mut used = page_suffixes(doc);
    for master in doc.masters.iter().filter(|m| m.id != but && is_definition(m)) {
        let Some(top) = top_of(master) else { continue };
        used.extend(Rows::of(&top.sheet).starting(COLOR_ITEM_PREFIX).filter_map(colour_suffix));
        used.extend(top.children.iter().take(MAX_MEMBERS_READ).flat_map(|c| suffixes_of(c)));
    }
    used
}

/// The lowest number that `used` lacks; it is added to it.
pub(super) fn lowest_free(used: &mut HashSet<u32>) -> u32 {
    // At most one try for each number held, and one more.
    let tries = u32::try_from(used.len()).unwrap_or(u32::MAX).saturating_add(1);
    let found = (0..tries).find(|n| !used.contains(n)).unwrap_or(tries);
    used.insert(found);
    found
}

/// The `msvCalloutField` row of the style, or one of an empty sample.
fn sample_row(style_top: &Shape) -> Option<Arc<Row>> {
    style_top.sheet.section(&SectionKey::new("Property", None))?.row(&RowKey::name(SAMPLE_ROW)).cloned()
}

/// What a style's Details rows say in their `Prompt`, by row name.
fn prompts(style_top: &Shape) -> HashMap<String, String> {
    let Some(section) = style_top.sheet.section(&SectionKey::new("Property", None)) else { return HashMap::new() };
    section
        .rows
        .iter()
        .filter_map(|r| {
            let name = r.name.as_deref()?;
            let prompt = r.cells.get("Prompt").and_then(|c| c.value.as_ref())?;
            Some((name.to_owned(), prompt.text().to_owned()))
        })
        .collect()
}

/// Puts the shape and every shape inside it on the master's layer.
fn on_the_layer(shape: &mut Shape, depth: usize) -> Result<(), Problem> {
    set_cell(shape, LAYER_MEMBER, string("0"))?;
    if depth >= diacraft_doc::MAX_SHAPE_DEPTH || shape.children.is_empty() {
        return Ok(());
    }
    let mut members: Vec<Arc<Shape>> = shape.children.iter().cloned().collect();
    for member in &mut members {
        on_the_layer(Arc::make_mut(member), depth + 1)?;
    }
    shape.edit_members(|list| *list = ShapeList::from_vec(members));
    Ok(())
}

/// Names the members, one for each of `drawn`, in the same order: a member is named as its style; where several have one style, the one of the highest item number has the plain
/// name and each other the name, a dot and its own `ID`. A move changes no number, and so no name.
fn name_members(members: &mut [(Position, Shape)], drawn: &[&Item]) {
    let mut highest: HashMap<String, u32> = HashMap::new();
    for item in drawn {
        let held = highest.entry(item.style.to_lowercase()).or_insert(item.number);
        *held = (*held).max(item.number);
    }
    for ((_, member), item) in members.iter_mut().zip(drawn) {
        let plain = highest.get(&item.style.to_lowercase()) == Some(&item.number);
        let name = if plain { item.style.clone() } else { format!("{}.{}", item.style, member.id) };
        if member.name_u.as_deref() != Some(name.as_str()) {
            let name: Arc<str> = Arc::from(name.as_str());
            member.name = Some(Arc::clone(&name));
            member.name_u = Some(name);
        }
    }
}

/// How two operand rows stand: the numbers first, by value, then the texts alphabetically with the letter case not told apart, and an operand left empty last (numbers before
/// texts in one item is DiaCraft's rule).
fn operand_order(a: Option<&Operand>, b: Option<&Operand>) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let number = |o: &Operand| if o.kind == OperandKind::Value { icon_rule::literal(&o.text) } else { None };
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(x), Some(y)) => match (number(x), number(y)) {
            (Some(m), Some(n)) => m.total_cmp(&n),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => x.text.to_lowercase().cmp(&y.text.to_lowercase()).then_with(|| x.text.cmp(&y.text)),
        },
    }
}

/// The distinct operands of the rules in use, in the order the rows are written: ascending (see [`operand_order`]).
fn operands_in_use<'a>(rules: &[(usize, &'a Rule)]) -> Vec<Option<&'a Operand>> {
    let mut found: Vec<Option<&'a Operand>> = Vec::new();
    for (_, rule) in rules {
        for operand in [rule.first.as_ref(), rule.second.as_ref()].into_iter().take(rule.operator.operands()) {
            if !found.contains(&operand) {
                found.push(operand);
            }
        }
    }
    found.sort_by(|a, b| operand_order(*a, *b));
    found
}

/// The rows of an icon set member that hold its rules: a `visDGField…` row for each operand value, the field's row, and `visDGCalloutIconNumber`.
fn write_icon_rows(member: &mut Shape, item: &Item, used: &mut HashSet<u32>) -> Result<(), Problem> {
    let in_use: Vec<(usize, &Rule)> = item.rules.iter().enumerate().filter(|(_, rule)| rule.is_used()).collect();
    let mut rows: Vec<(Option<&Operand>, String)> = Vec::new();
    for operand in operands_in_use(&in_use) {
        let name = format!("{FIELD_PREFIX}{:X}", lowest_free(used));
        set_user(member, &name, icon_rule::operand_cell(operand))?;
        let prompt = icon_rule::operand_prompt(operand);
        if !prompt.is_empty() {
            member.counted_sheet().set_cell(&CellAddr::in_row("User", None, RowKey::name(&name), "Prompt"), string(prompt))?;
        }
        rows.push((operand, name));
    }
    let field_row = format!("{FIELD_PREFIX}{:X}", lowest_free(used));
    set_user(member, &field_row, string(&item.field))?;
    let refer = |operand: Option<&Operand>| Refer {
        refer: rows.iter().find(|(held, _)| *held == operand).map_or_else(String::new, |(_, name)| format!("User.{name}")),
        numeric: icon_rule::is_numeric(operand),
        inline: operand.filter(|o| icon_rule::is_numeric(Some(*o))).map(|o| o.text.clone()),
    };
    let rules: Vec<Used> = in_use
        .iter()
        .map(|(at, rule)| Used { value: *at, operator: rule.operator, first: refer(rule.first.as_ref()), second: refer(rule.second.as_ref()) })
        .collect();
    let formula = icon_rule::master_formula(&format!("User.{field_row}"), &rules);
    set_user(member, icon_rule::NUMBER_ROW, with_formula(&formula, "-1"))
}

/// The member that draws `item`: the style master's top group and sub-shapes copied, with the item's rows and Details, numbered from `next`. `former` is the number the item's field row had
/// before an edit, kept where it is free; the numbers of the other rows come from `used`.
fn new_member(
    doc: &Document,
    style: (&Shape, &str),
    item: &Item,
    wide: Option<&place::Written>,
    former: Option<u32>,
    used: &mut HashSet<u32>,
    next: &mut u32,
) -> Result<Shape, Problem> {
    let (style_top, style_master_name) = style;
    // A Text callout as wide as the shape is drawn at that width, and its `Width` is a formula over the shape's: its parts, which are shares of it, hold the values that width gives.
    let drawn_wide = match wide {
        Some((_, width)) => Some(style_master::drawing_wide(doc, item.kind, &item.style, *width)?),
        None => None,
    };
    let mut member = style_master::copy_of(drawn_wide.as_ref().unwrap_or(style_top), next)?;
    if let Some((formula, width)) = wide {
        set_cell(&mut member, "Width", with_formula(formula, &number_text(*width)).with_unit("IN"))?;
    }
    member.kind = ShapeType::Group;
    member.master = None;
    member.master_shape = None;
    let sample = sample_row(style_top);
    let said = prompts(style_top);
    remove_rows(&mut member, "Property", |n| n.starts_with(DETAIL_PREFIX) || n == SAMPLE_ROW)?;
    set_user(&mut member, TYPE_ROW, string(type_word(item.kind, &item.style)))?;
    set_user(&mut member, DEFAULT_POS_ROW, constant(if item.use_default_position { "1" } else { "0" }))?;
    for (row, value) in [(CALLOUT_ITEM_ROW, "5"), (STACK_ROW, "0"), (VERSION_ROW, "15")] {
        if Rows::of(&member.sheet).value(row).is_none() {
            set_user(&mut member, row, constant(value))?;
        }
    }
    set_user(&mut member, ITEM_ID_ROW, constant(&item.number.to_string()))?;
    if item.kind == ItemType::IconSet {
        // 19 marks an Icon Set member at its own position and 5 one at the default position; the icon number is its style master's.
        let callout = if item.use_default_position { "5" } else { ICON_CALLOUT_ITEM };
        let number = Rows::of(&style_top.sheet).value(ICON_NUMBER_ROW).unwrap_or("0");
        for (row, value) in [(CALLOUT_ITEM_ROW, callout), (ICON_COUNT_ROW, "5"), (ICON_NUMBER_ROW, number)] {
            set_user(&mut member, row, constant(value))?;
        }
        write_icon_rows(&mut member, item, used)?;
    } else {
        let suffix = former.filter(|n| used.insert(*n)).unwrap_or_else(|| lowest_free(used));
        let field_name = format!("{FIELD_PREFIX}{suffix:X}");
        set_user(&mut member, &field_name, string(&item.field))?;
        set_user(&mut member, CALLOUT_FIELD_ROW, with_formula(&format!("User.{field_name}"), &item.field).with_unit("STR"))?;
    }
    set_user(&mut member, USE_MASTER_ROW, with_formula(&format!("USE({})", quoted(style_master_name)), "254"))?;
    if !item.tag.is_empty() {
        set_user(&mut member, TAG_ROW, string(&item.tag))?;
    }
    let mut taken: HashSet<&str> = HashSet::new();
    for ((name, value), n) in item.details.iter().zip(1_usize..) {
        let known = settings::of_caption(item.kind, name).filter(|d| taken.insert(d.row));
        let row = known.map_or_else(|| format!("{DETAIL_PREFIX}{OWN_PREFIX}{n}"), |d| d.row.to_owned());
        let prompt = said.get(&row).map(String::as_str);
        add_property(&mut member, &row, detail_cells(known, name, value, prompt))?;
    }
    if let Some(sample) = sample {
        let key = SectionKey::new("Property", None);
        let mut sheet = member.counted_sheet();
        if sheet.sheet.section(&key).is_none() {
            sheet.push_section(Arc::new(Section::new("Property", None)));
        }
        sheet.section_mut(&key)?.append_row(sample);
    }
    on_the_layer(&mut member, 0)?;
    Ok(member)
}

/// A member at the default position as the border frames it: its `ID` and its edges.
struct Stacked {
    id: u32,
    left: f64,
    bottom: f64,
    width: f64,
    height: f64,
}

/// The member as the border frames it, from the cells it was placed with.
fn stacked(shape: &Shape) -> Stacked {
    let (width, height) = (number_of(shape, "Width").unwrap_or(0.0), number_of(shape, "Height").unwrap_or(0.0));
    let left = number_of(shape, "PinX").unwrap_or(0.0) - number_of(shape, "LocPinX").unwrap_or(width * 0.5);
    let bottom = number_of(shape, "PinY").unwrap_or(0.0) - number_of(shape, "LocPinY").unwrap_or(height * 0.5);
    Stacked { id: shape.id, left, bottom, width, height }
}

/// The member that is the border round the items at the default position, as the 2024 build has it: the shape "Border rectangle", with no master, no sub-shape, no number and
/// no Shape Data. Its `visDGMinBorderSize` is the width of the widest member of `stack` and the height of the stack, its `Width` and `Height` are PNTX and PNTY of it, and its pins are DiaCraft's
/// formulas that frame the stack from its lowest member up. Its look is DiaCraft's. `None` for no member at the default position.
fn border_member(id: u32, stack: &[Stacked]) -> Result<Option<Shape>, Problem> {
    let Some(widest) = stack.iter().reduce(|a, b| if b.width > a.width { b } else { a }) else { return Ok(None) };
    let Some(lowest) = stack.iter().reduce(|a, b| if b.bottom < a.bottom { b } else { a }) else { return Ok(None) };
    let top_edge = stack.iter().map(|m| m.bottom + m.height).fold(lowest.bottom, f64::max);
    let (width, height) = (widest.width, top_edge - lowest.bottom);
    let mut border = Shape::new(id);
    border.name = Some(Arc::from(page::BORDER_NAME));
    border.name_u = Some(Arc::from(page::BORDER_NAME));
    set_user(&mut border, CALLOUT_ITEM_ROW, string("Border"))?;
    set_user(&mut border, DEFAULT_POS_ROW, constant("0"))?;
    let size = format!("PNT({},{})", number_text(width), number_text(height));
    set_user(&mut border, BORDER_SIZE_ROW, with_formula(&size, &size).with_unit("PNT"))?;
    set_user(&mut border, VERSION_ROW, constant("15"))?;
    let (across, up) = (widest.id, lowest.id);
    for (name, cell) in [
        (
            "PinX",
            with_formula(&format!("Sheet.{across}!PinX-Sheet.{across}!LocPinX+Width*0.5"), &number_text(widest.left + width * 0.5)).with_unit("IN"),
        ),
        ("PinY", with_formula(&format!("Sheet.{up}!PinY-Sheet.{up}!LocPinY+Height*0.5"), &number_text(lowest.bottom + height * 0.5)).with_unit("IN")),
        ("Width", with_formula(&format!("PNTX(User.{BORDER_SIZE_ROW})"), &number_text(width)).with_unit("IN")),
        ("Height", with_formula(&format!("PNTY(User.{BORDER_SIZE_ROW})"), &number_text(height)).with_unit("IN")),
        ("LocPinX", with_formula("Width*0.5", &number_text(width * 0.5))),
        ("LocPinY", with_formula("Height*0.5", &number_text(height * 0.5))),
    ] {
        set_cell(&mut border, name, cell)?;
    }
    on_the_layer(&mut border, 0)?;
    Ok(Some(border))
}

/// The border member of a definition whose members are `members`, where it holds one: the members at the default position frame it; it keeps the `ID` it had, else it is the last member made and
/// takes `next_id`, and nothing counts on from it.
fn border_of(definition: &Definition, members: &[(Position, Shape)], old: Option<&Arc<Shape>>, next_id: u32) -> Result<Option<Arc<Shape>>, Problem> {
    if !definition.has_border() {
        return Ok(None);
    }
    let drawn: Vec<&Item> = definition.items.iter().filter(|i| i.kind != ItemType::ColorByValue).collect();
    let at_default: Vec<Stacked> =
        drawn.iter().zip(members).filter(|(item, _)| item.use_default_position).map(|(_, (_, shape))| stacked(shape)).collect();
    Ok(border_member(old.map_or(next_id, |border| border.id), &at_default)?.map(Arc::new))
}

/// Whether a member is a border member: it says its least size and no item number.
fn is_border(member: &Shape) -> bool {
    let rows = Rows::of(&member.sheet);
    rows.value(BORDER_SIZE_ROW).is_some() && rows.value(ITEM_ID_ROW).is_none()
}

/// The pins of a member that stands where a number says: a number where the place needs no cell (Left Edge, Bottom Edge), else its formula.
fn pin_cell((formula, value): place::Written) -> Cell {
    if formula.is_empty() { inches(value) } else { with_formula(&formula, &number_text(value)).with_unit("IN") }
}

/// Whether both pins of the member are in a form DiaCraft writes for an item at `position` against the top group `top`: a member that is not keeps its pins as read.
fn in_our_form(member: &Shape, top: u32, position: Position) -> bool {
    let (Some((across, x)), Some((up, y))) = (pin_of(member, "PinX"), pin_of(member, "PinY")) else { return false };
    place::ours_across(across, x, top, position.horizontal, 0.0) && place::ours_up(up, y, top, position.vertical, 0.0)
}

/// The pins of the members, in the list order of their items, against the top group: as places an item against a shape, with the gap between the outside places and the shape, the items
/// of one place standing one under another in list order, the first on top. A member of an item with its own position (`owns`) has the pins of the reference's form,
/// each referring only to the cells its place needs, and an item alone at its place has the form up as well; the members `as_read` keep theirs.
fn place_members(top: u32, frame: Frame, members: &mut [(Position, Shape)], owns: &[bool], as_read: &HashSet<u32>) -> Result<(), Problem> {
    let boxes: Vec<(Position, place::Boxed)> = members
        .iter()
        .map(|(position, shape)| {
            let size = (number_of(shape, "Width").unwrap_or(0.0), number_of(shape, "Height").unwrap_or(0.0));
            (*position, place::Boxed { id: shape.id, width: size.0, height: size.1, offset: 0.0 })
        })
        .collect();
    let gap = place::Gap { length: frame.gap, per_inch: 1.0 };
    let (wide, high) = (format!("Sheet.{top}!Width"), format!("Sheet.{top}!Height"));
    for ((position, shape), own) in members.iter_mut().zip(owns) {
        if as_read.contains(&shape.id) {
            continue;
        }
        let stack: Vec<place::Boxed> = boxes.iter().filter(|(p, _)| p == position).map(|(_, b)| *b).collect();
        let index = stack.iter().position(|b| b.id == shape.id).unwrap_or(0);
        let Some((mut x, mut y)) = place::pins(top, frame.size, *position, &stack, index, &gap) else { continue };
        if *own {
            let size = (number_of(shape, "Width").unwrap_or(0.0), number_of(shape, "Height").unwrap_or(0.0));
            x = place::own_across(&wide, (frame.size.0, size.0), position.horizontal, 0.0, &gap);
            if stack.len() == 1 {
                y = place::own_up(&high, (frame.size.1, size.1), position.vertical, 0.0, &gap);
            }
        }
        set_cell(shape, "PinX", pin_cell(x))?;
        set_cell(shape, "PinY", pin_cell(y))?;
    }
    Ok(())
}

/// What [`write`] puts into a master.
pub(super) struct Plan<'a> {
    /// The definition with the numbers its items have now, in list order.
    pub definition: &'a Definition,
    /// The number the next item takes.
    pub next: u32,
    /// What the master held, when it is replaced.
    pub old: Option<&'a Saved<'a>>,
    /// For each item, which item of `old` it was.
    pub origins: &'a [Option<usize>],
    /// For each item that draws, the master of its style.
    pub styles: &'a [Option<u32>],
}

impl<'a> Plan<'a> {
    /// Which item of the old definition item `i` was, and where the master held it.
    fn was(&self, i: usize) -> Option<(&'a Item, &'a Held)> {
        let old = self.old?;
        let at = (*self.origins.get(i)?)?;
        Some((old.definition.items.get(at)?, old.held.get(at)?))
    }

    /// Whether item `i` says what it said before.
    fn stays(&self, i: usize) -> bool {
        let now = self.definition.items.get(i);
        now.zip(self.was(i)).is_some_and(|(now, (before, _))| now.same_content(before))
    }
}

/// Writes a definition into `master`: a new master, or one it replaces, which keeps its identity, the rows DiaCraft does not read and the members of the items that stay as they were.
pub(super) fn write(doc: &Document, master: &mut Master, plan: &Plan<'_>) -> Result<(), Problem> {
    let definition = plan.definition;
    write_page_sheet(master, definition, plan.next, plan.old.is_none())?;
    let gap = Rows::of(&master.sheet).value(GAP_ROW).and_then(diacraft_calc::parse_decimal).filter(|g| g.is_finite()).unwrap_or(GAP);
    let mut top = match plan.old {
        Some(old) => old.top.clone(),
        None => empty_group(MASTER_SHAPE_ID, TOP_SIZE)?,
    };
    let frame = Frame { size: (number_of(&top, "Width").unwrap_or(TOP_SIZE.0), number_of(&top, "Height").unwrap_or(TOP_SIZE.1)), gap };
    let old_members: Vec<Arc<Shape>> = plan.old.map_or_else(Vec::new, |o| o.top.children.iter().cloned().collect());
    // The old members that are no item's: kept, but the borders, which are made again.
    let item_places: HashSet<usize> =
        plan.old.map_or_else(HashSet::new, |o| o.held.iter().filter_map(|h| if let Held::Member(at) = h { Some(*at) } else { None }).collect());
    let strays: Vec<Arc<Shape>> =
        old_members.iter().enumerate().filter(|(at, m)| !item_places.contains(at) && !is_border(m)).map(|(_, m)| Arc::clone(m)).collect();
    let old_border = old_members.iter().find(|m| is_border(m)).cloned();

    // The suffixes taken: by the other data graphics, by the members kept, and by what is no item.
    let mut used = used_suffixes(doc, master.id);
    used.extend(strays.iter().flat_map(|m| suffixes_of(m)));
    for i in 0..definition.items.len() {
        if let Some((_, Held::Member(at))) = plan.was(i)
            && plan.stays(i)
            && let Some(member) = old_members.get(*at)
        {
            used.extend(suffixes_of(member));
        }
    }
    let dropped_colour_rows: HashSet<String> = plan.old.map_or_else(HashSet::new, |o| {
        o.held
            .iter()
            .enumerate()
            .filter_map(|(at, h)| {
                let Held::TheirColour(name) = h else { return None };
                let kept = (0..definition.items.len()).any(|i| plan.origins.get(i) == Some(&Some(at)) && plan.stays(i));
                (!kept).then(|| name.clone())
            })
            .collect()
    });
    used.extend(Rows::of(&top.sheet).starting(COLOR_ITEM_PREFIX).filter(|n| !dropped_colour_rows.contains(*n)).filter_map(colour_suffix));

    let mut next_id = highest_id(&top, 0).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left in the data graphic"))?;
    let mut members: Vec<(Position, Shape)> = Vec::new();
    // For each member, whether its item has an own position, which the reference's pins say by the cells they refer to.
    let mut owns: Vec<bool> = Vec::new();
    // An own position a file gave by the member's place alone stays as read until the item is edited.
    let mut as_read: HashSet<u32> = HashSet::new();
    for (i, item) in definition.items.iter().enumerate() {
        if item.kind == ItemType::ColorByValue {
            continue;
        }
        let position = item.place(definition.default_position);
        let kept = match plan.was(i) {
            Some((_, Held::Member(at))) if plan.stays(i) => old_members.get(*at),
            _ => None,
        };
        let shape = match kept {
            Some(member) => {
                let mut shape = (**member).clone();
                if Rows::of(&shape.sheet).value(ITEM_ID_ROW) != Some(item.number.to_string().as_str()) {
                    set_user(&mut shape, ITEM_ID_ROW, constant(&item.number.to_string()))?;
                }
                if !item.use_default_position && Rows::of(&shape.sheet).value(HORIZONTAL_ROW).is_none() && !in_our_form(&shape, top.id, position) {
                    as_read.insert(shape.id);
                }
                shape
            }
            None => {
                let style = plan.styles.get(i).copied().flatten().and_then(|id| doc.master(id));
                let Some((style_master, style_top)) = style.and_then(|m| top_of(m).map(|t| (m, t))) else {
                    return Err(Problem::failed("the master of a style of the data graphic is not there"));
                };
                // An item edited keeps the number of its field row where it is free.
                let former = match plan.was(i) {
                    Some((_, Held::Member(at))) => old_members.get(*at).and_then(|m| suffixes_of(m).into_iter().next()),
                    _ => None,
                };
                let style_name = style_master.name_u.as_deref().or(style_master.name.as_deref()).unwrap_or(&item.style);
                // The width of a Text callout that follows the shape, against the top group.
                let wide = callout::follows_shape(item)
                    .then(|| place::callout_width(&format!("Sheet.{}!Width", top.id), frame.size.0, position, callout::WIDTH));
                new_member(doc, (style_top, style_name), item, wide.as_ref(), former, &mut used, &mut next_id)?
            }
        };
        members.push((position, shape));
        owns.push(!item.use_default_position);
    }

    // The members are placed again where anything that places one changed; else those that stayed keep their pins.
    let placed = |definition: &Definition| -> Vec<(u32, Position)> {
        definition.items.iter().filter(|i| i.kind != ItemType::ColorByValue).map(|i| (i.number, i.place(definition.default_position))).collect()
    };
    let all_kept = definition.items.iter().enumerate().all(|(i, item)| item.kind == ItemType::ColorByValue || plan.stays(i));
    if !all_kept || plan.old.is_none_or(|old| placed(&old.definition) != placed(definition)) {
        place_members(top.id, frame, &mut members, &owns, &as_read)?;
    }
    // A move or a setting alone changes no name; a member that comes or goes may.
    if !all_kept || members.len() != item_places.len() {
        let drawn: Vec<&Item> = definition.items.iter().filter(|i| i.kind != ItemType::ColorByValue).collect();
        name_members(&mut members, &drawn);
    }

    let mut children: Vec<Arc<Shape>> = Vec::new();
    children.extend(border_of(definition, &members, old_border.as_ref(), next_id)?);
    // What is no item stands first, so that it is read as the last of the list and never takes the number of an item; the items stand in the reverse of the list.
    children.extend(strays);
    children.extend(members.into_iter().rev().map(|(_, shape)| Arc::new(shape)));
    top.edit_members(|list| *list = ShapeList::from_vec(children));

    write_colour_rows(doc, &mut top, plan, &dropped_colour_rows, &mut used)?;
    let said = Rows::of(&top.sheet).value(DEFAULT_POS_ROW).and_then(point);
    if said != Some(definition.default_position) {
        let position = definition.default_position;
        let text = format!("PNT({},{})", position.horizontal.value(), position.vertical.value());
        set_user(&mut top, DEFAULT_POS_ROW, with_formula(&text, &text).with_unit("PNT"))?;
    }
    master.edit_shapes(|list| *list = ShapeList::from_vec(vec![Arc::new(top)]));
    master.name = Some(Arc::from(definition.name.as_str()));
    master.name_u = Some(Arc::from(definition.name.as_str()));
    Ok(())
}

/// The character that follows the field in the text of item `i` where the old master's text held one for the same field and method (kept while the item's field and method stay).
fn kept_character(plan: &Plan<'_>, i: usize, item: &Item) -> Option<char> {
    let (before, Held::TheirColour(name)) = plan.was(i)? else { return None };
    if before.field != item.field || before.coloring != item.coloring {
        return None;
    }
    plan.old.and_then(|o| Rows::of(&o.top.sheet).value(name)).and_then(colour_text::parse).map(|read| read.character)
}

/// The text of the `visDGColorItem` row of a Color by Value item: the reference's form for either method on a text field or a number field, the character it kept where the
/// item stays on its field and method. **The character is the field's kind** (`A` for a text field, `0` for a number field), in both methods; where no shape holds the field the method
/// says (`A` for unique values, `0` for ranges). `None` for any other item (the range method on a field of another type, and one the text cannot hold), which DiaCraft's own rows hold.
fn reference_text(doc: &Document, item: &Item, kept: Option<char>) -> Option<String> {
    let character = match (kept, item.coloring, super::host::field_kind(doc, &item.field)) {
        (Some(character), ..) => character,
        (None, ColoringMethod::Range, FieldKind::Other) => return None,
        (None, _, FieldKind::Number) => colour_text::NUMBER_FIELD,
        (None, ColoringMethod::Unique, _) => colour_text::TEXT_FIELD,
        (None, ColoringMethod::Range, _) => colour_text::NUMBER_FIELD,
    };
    colour_text::write(item, character)
}

/// Writes one table of an item's rows of DiaCraft's own: `{table}{k}From`, `To`, `Fill` and `Text`.
fn write_own_rows(top: &mut Shape, number: u32, table: &str, rows: &[Assignment]) -> Result<(), Problem> {
    for (assignment, k) in rows.iter().zip(1_usize..) {
        match &assignment.matches {
            Matches::Value(value) => set_user(top, &colour_row(number, &format!("{table}{k}From")), string(value))?,
            Matches::Range { from, to } => {
                set_user(top, &colour_row(number, &format!("{table}{k}From")), string(from))?;
                set_user(top, &colour_row(number, &format!("{table}{k}To")), string(to))?;
            }
        }
        set_user(top, &colour_row(number, &format!("{table}{k}Fill")), string(&assignment.fill))?;
        if let Some(colour) = &assignment.text_color {
            set_user(top, &colour_row(number, &format!("{table}{k}Text")), string(colour))?;
        }
    }
    Ok(())
}

/// Writes the rows of the Color by Value items on the top group: a `visDGColorItem` row for an item that has the reference's form, written whole again whenever it changes, and
/// DiaCraft's own rows for any other. An item that stays as a `visDGColorItem` row of the reference's keeps it, with a row that says which item it is where its text does not.
fn write_colour_rows(doc: &Document, top: &mut Shape, plan: &Plan<'_>, dropped: &HashSet<String>, used: &mut HashSet<u32>) -> Result<(), Problem> {
    remove_rows(top, "User", |n| colour_row_parts(n).is_some() || dropped.contains(n))?;
    for (i, item) in plan.definition.items.iter().enumerate() {
        if item.kind != ItemType::ColorByValue {
            continue;
        }
        let number = item.number;
        if let Some((_, Held::TheirColour(name))) = plan.was(i)
            && plan.stays(i)
        {
            let own =
                plan.old.and_then(|o| Rows::of(&o.top.sheet).value(name).and_then(colour_text::parse)).is_some_and(|read| read.number == number);
            if !own {
                set_user(top, &colour_row(number, "Row"), string(name))?;
            }
            continue;
        }
        if let Some(text) = reference_text(doc, item, kept_character(plan, i, item)) {
            let row = format!("{COLOR_ITEM_PREFIX}{:X}", lowest_free(used));
            set_user(top, &row, string(&text))?;
            continue;
        }
        set_user(top, &colour_row(number, "Field"), string(&item.field))?;
        set_user(top, &colour_row(number, "Coloring"), string(item.coloring.word()))?;
        write_own_rows(top, number, "Color", &item.assignments)?;
        write_own_rows(top, number, "ColorOther", &item.other_assignments)?;
        if !item.tag.is_empty() {
            set_user(top, &colour_row(number, "Tag"), string(&item.tag))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn a_colour_text_read_whole_gives_the_item_its_method_its_rows_and_its_other_rows() {
        let read = colour_text::parse("1'{Progress}'0R0('0','70',u,u)D0('21','Theme(RGB(191, 64, 64))',u)").expect("read whole");
        let item = whole_colour(read, Position::default());
        assert_eq!((item.number, item.coloring, item.assignments.len(), item.other_assignments.len()), (1, ColoringMethod::Range, 1, 1));
    }
}

#[cfg(kani)]
mod kani_proofs {
    //! Kani harnesses of the numbers and names a saved data graphic is read by: an item's number ([`item_number`]), the default position ([`point`]), the rows
    //! of a Color by Value item ([`colour_row_parts`]), the suffix of a field row ([`suffix_number`]), a member's style ([`style_in`]) and the place a member's edges fit
    //! ([`fitting`]).
    //!
    //! * `an_item_number_is_a_whole_number_from_1_to_the_most` and `a_point_is_two_whole_numbers_from_0_to_6`: `diacraft_calc::parse_decimal` is put out of the way by
    //!   [`any_decimal`], which gives any finite `f64` (as `parse_decimal` does) or none and keeps what it gave. Whatever it gives, a number read is a whole number from 1 to
    //!   [`MAX_NUMBER`] (a point's, from 0 to 6), the cast to an integer is exact, and every such number is read. What `parse_decimal` reads is its own harnesses' and tests'
    //!   affair;
    //! * `a_colour_row_number_is_at_most_the_most`: for row names at the limits (1,000,000,000, one more, past 32 bits, 0, leading zeros), the number read is the
    //!   decimal digits after `DiaCraft` exactly when from 1 to [`MAX_NUMBER`];
    //! * `a_field_suffix_fits_32_bits`: for a list of suffixes at the limit of 32 bits (eight and nine digits, small letters, leading zeros, a sign), a suffix is read
    //!   exactly as its value when that fits;
    //! * `a_style_is_a_name_less_a_dot_and_digits_at_its_end`: a member's style is its name, or the part of it before a last dot that has only digits after it (any part of
    //!   a concrete name of six characters; one of nine took 475 s);
    //! * `the_middle_place_wins_and_else_the_first_that_fits`: for any seven lower edges, the middle value where it fits, else the first that does, and none only where
    //!   none fits;
    //! * `a_text_is_rejoined_round_its_first_quote`, `..._comma_in_quotes` and `..._end_of_a_part` ([`up_to`], a `visDGColorItem` text): for any part of a concrete text
    //!   and each stop the reading uses, the part before, the stop and the part after are the text, and the stop is the first in it; with none, the text has none (the
    //!   stops of three and four characters over texts of eight characters: eleven ran past 600 s);
    //! * `operands_are_in_a_transitive_order` ([`operand_order`], the order of an icon set's operand rows): for any three operands, none or a value or a field of one of four
    //!   texts, the order is transitive. `icon_rule::literal` is put out of the way by [`literal_by_digit`] (any two numbers, so the law holds for any `literal` that is a
    //!   function of the text), and `str::to_lowercase` by [`ascii_lowercase`], the same on the ASCII texts here. That the order is reflexive and antisymmetric and puts an
    //!   empty operand last, over any two operands of six texts, was proved in 246 s and taken out as too near the 300 s of `cargo xtask kani`; the three laws over three
    //!   operands of six texts ran out of memory.
    //!
    //! Called: `item_number`, `point`, `colour_row_parts`, `suffix_number`, `style_in`, `fitting`, `up_to(&str, &str) -> Option<(&str, &str)>`,
    //! `operand_order(Option<&Operand>, Option<&Operand>) -> Ordering`, `Operand`'s fields, `Horizontal::value`, `Vertical::value` and [`MAX_NUMBER`].
    //!
    //! **Not proved here:**
    //! * that a point is read only from a text of the form `PNT(`, a comma and `)` (`point` over texts picked from a list, `parse_decimal` stood in for): out of memory over
    //!   nine texts of up to 14 characters, and 274 s over five of up to eight, too near the 300 s of `cargo xtask kani`, so taken out;
    //! * that any row name gives a number from 1 to [`MAX_NUMBER`] that is its digits, and a setting that ends the name (`colour_row_parts` over symbolic
    //!   characters): past 600 s at three characters and out of memory at two;
    //! * that a suffix of any characters is read exactly when it is hexadecimal digits, as their value: proved over three symbolic bytes in 340 s and over four in
    //!   450 s, past the 300 s `cargo xtask kani` gives a harness, so taken out;
    //! * `lowest_free` (the lowest number a `HashSet` lacks): a `HashSet` draws its keys at random from the system, which Kani does not model. It has no unit test of
    //!   its own.

    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

    use super::{
        MAX_NUMBER, NEAR, Operand, OperandKind, colour_row_parts, fitting, item_number, operand_order, point, style_in, suffix_number, up_to,
    };

    /// What [`any_decimal`] gave at its first and second call: whether a number, and its bits.
    static GIVEN: [AtomicBool; 2] = [AtomicBool::new(false), AtomicBool::new(false)];
    static BITS: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
    static CALLS: AtomicU64 = AtomicU64::new(0);

    /// In place of `diacraft_calc::parse_decimal`: any finite number, as `parse_decimal` gives (it gives none for `inf` and `nan`), or none, whatever the text. It keeps
    /// what it gave.
    fn any_decimal(_text: &str) -> Option<f64> {
        let given: Option<f64> = kani::any();
        if let Some(n) = given {
            kani::assume(n.is_finite());
        }
        let at = CALLS.fetch_add(1, Ordering::Relaxed);
        if let Some(n) = given {
            match at {
                0 | 1 => {
                    let at = usize::from(at == 1);
                    GIVEN[at].store(true, Ordering::Relaxed);
                    BITS[at].store(n.to_bits(), Ordering::Relaxed);
                }
                _ => {}
            }
        }
        given
    }

    /// The number [`any_decimal`] gave at call `at` (0 or 1), if it gave one.
    fn given(at: usize) -> Option<f64> {
        GIVEN[at].load(Ordering::Relaxed).then(|| f64::from_bits(BITS[at].load(Ordering::Relaxed)))
    }

    #[kani::proof]
    #[kani::stub(diacraft_calc::parse_decimal, any_decimal)]
    fn an_item_number_is_a_whole_number_from_1_to_the_most() {
        let read = item_number(" 7 ");
        let parsed = given(0);
        if let Some(n) = read {
            assert!((1..=MAX_NUMBER).contains(&n));
            assert_eq!(parsed, Some(f64::from(n)));
        }
        let k: u32 = kani::any();
        if (1..=MAX_NUMBER).contains(&k) && parsed == Some(f64::from(k)) {
            assert_eq!(read, Some(k));
        }
        kani::cover!(read == Some(MAX_NUMBER), "the most");
        kani::cover!(read == Some(1), "the least");
        kani::cover!(parsed.is_some_and(|n| n.fract() == 0.0) & read.is_none(), "a whole number out of range");
        kani::cover!(parsed.is_some_and(|n| (n > 1.0) & (n < 2.0)), "a fraction");
    }

    #[kani::proof]
    #[kani::stub(diacraft_calc::parse_decimal, any_decimal)]
    fn a_point_is_two_whole_numbers_from_0_to_6() {
        let read = point("PNT(1,2)");
        let (h, v) = (given(0), given(1));
        if let Some(p) = read {
            assert_eq!(h, Some(f64::from(p.horizontal.value())));
            assert_eq!(v, Some(f64::from(p.vertical.value())));
            assert!(p.horizontal.value() <= 6 && p.vertical.value() <= 6);
        }
        let (a, b): (u8, u8) = (kani::any(), kani::any());
        if a <= 6 && b <= 6 && h == Some(f64::from(a)) && v == Some(f64::from(b)) {
            assert!(read.is_some_and(|p| p.horizontal.value() == a && p.vertical.value() == b));
        }
        kani::cover!(read.is_some_and(|p| (p.horizontal.value() == 6) & (p.vertical.value() == 0)), "far right, below");
        kani::cover!(h.is_some_and(|n| n == -0.0) & read.is_some(), "a negative zero is 0");
        kani::cover!((h == Some(7.0)) & read.is_none(), "past 6");
    }

    /// Names at the limits of the item numbers, and the number each names.
    const LIMIT_NAMES: [(&str, Option<u32>); 5] = [
        ("DiaCraft1000000000Field", Some(1_000_000_000)),
        ("DiaCraft1000000001Field", None),
        ("DiaCraft4294967296Row", None),
        ("DiaCraft0Coloring", None),
        ("DiaCraft0000000000002Tag", Some(2)),
    ];

    #[kani::proof]
    #[kani::unwind(26)]
    fn a_colour_row_number_is_at_most_the_most() {
        let at: usize = kani::any();
        kani::assume(at < LIMIT_NAMES.len());
        let (name, number) = LIMIT_NAMES[at];
        assert_eq!(colour_row_parts(name).map(|(n, _)| n), number);
    }

    /// Suffixes at the limit of 32 bits, and the number each is.
    const LIMIT_SUFFIXES: [(&str, Option<u32>); 5] =
        [("FFFFFFFF", Some(u32::MAX)), ("ffffffff", Some(u32::MAX)), ("100000000", None), ("0000000001", Some(1)), ("+1", None)];

    #[kani::proof]
    #[kani::unwind(12)]
    fn a_field_suffix_fits_32_bits() {
        let at: usize = kani::any();
        kani::assume(at < LIMIT_SUFFIXES.len());
        let (suffix, number) = LIMIT_SUFFIXES[at];
        assert_eq!(suffix_number(suffix), number);
    }

    /// A member's name, whose parts are names, dots and digits.
    const NAME: &[u8; 6] = b"a.1.2b";

    #[kani::proof]
    #[kani::unwind(8)]
    fn a_style_is_a_name_less_a_dot_and_digits_at_its_end() {
        let (from, to): (usize, usize) = (kani::any(), kani::any());
        kani::assume(from <= to && to <= NAME.len());
        let Some(name) = NAME.get(from..to).and_then(|b| core::str::from_utf8(b).ok()) else { return };
        let style = style_in(name);
        assert_eq!(style.as_ptr(), name.as_ptr());
        let bytes = name.as_bytes();
        let wanted = match bytes.iter().rposition(|&b| b == b'.') {
            Some(dot) if dot > 0 && dot + 1 < bytes.len() && bytes.iter().skip(dot + 1).all(u8::is_ascii_digit) => dot,
            _ => bytes.len(),
        };
        assert_eq!(style.len(), wanted);
        kani::cover!((from == 2) & (to == 5) & (style.len() == 1), "1 of 1.2");
        kani::cover!((from == 1) & (to == 3) & (style.len() == 2), "a dot at the start is kept");
        kani::cover!((from == 0) & (to == 5) & (style.len() == 3), "a.1 of a.1.2");
        kani::cover!((from == 0) & (to == 6) & (style.len() == 6), "a name ending in a letter");
    }

    #[kani::proof]
    #[kani::unwind(9)]
    fn the_middle_place_wins_and_else_the_first_that_fits() {
        let lows: [f64; 7] = kani::any();
        let fits = |v: u8| lows.get(usize::from(v)).is_some_and(|l| (l - 0.0).abs() <= NEAR);
        let found = fitting([0, 1, 2, 3, 4, 5, 6], 3, (0.0, 0.0), |v: u8, _| lows.get(usize::from(v)).copied().unwrap_or(f64::NAN));
        match found {
            Some(v) => {
                assert!(fits(v));
                if v != 3 {
                    assert!(!fits(3));
                    for u in 0..v {
                        assert!(!fits(u));
                    }
                }
            }
            None => {
                for u in 0..7 {
                    assert!(!fits(u));
                }
            }
        }
        if fits(3) {
            assert_eq!(found, Some(3));
        }
        kani::cover!(fits(1) & fits(3) & (found == Some(3)), "the middle before an earlier one");
        kani::cover!(fits(4) & fits(5) & (found == Some(4)), "the first of two");
        kani::cover!(lows[0].is_nan() & found.is_none(), "no number fits nothing");
    }

    /// A text of the kind `up_to` reads in a `visDGColorItem` text: quotes, commas and the end of a bracketed part, some of them overlapping.
    const COLOUR_TEXT: &str = "x','y',u)'z";

    macro_rules! up_to_rejoins {
        ($name:ident, $stop:literal, $text:expr, $unwind:literal) => {
            #[kani::proof]
            #[kani::unwind($unwind)]
            fn $name() {
                let text: &str = $text;
                let (from, to): (usize, usize) = (kani::any(), kani::any());
                kani::assume(from <= to && to <= text.len());
                let Some(rest) = text.get(from..to) else { return };
                let stop: &str = $stop;
                let at = |i: usize| rest.as_bytes().get(i..).is_some_and(|tail| tail.starts_with(stop.as_bytes()));
                match up_to(rest, stop) {
                    Some((before, after)) => {
                        // The text is the part before, the stop and the part after, and the stop is the first in it.
                        assert_eq!(before.as_ptr(), rest.as_ptr());
                        assert_eq!(after.as_ptr() as usize + after.len(), rest.as_ptr() as usize + rest.len());
                        assert_eq!(before.len() + stop.len() + after.len(), rest.len());
                        assert!(at(before.len()));
                        for i in 0..before.len() {
                            assert!(!at(i));
                        }
                        kani::cover!(before.is_empty() & !after.is_empty(), "the stop at the start");
                        kani::cover!(after.is_empty() & !before.is_empty(), "the stop at the end");
                    }
                    None => {
                        for i in 0..rest.len() {
                            assert!(!at(i));
                        }
                        kani::cover!(rest.len() > 2, "a text without the stop");
                    }
                }
            }
        };
    }

    up_to_rejoins!(a_text_is_rejoined_round_its_first_quote, "'", COLOUR_TEXT, 14);
    // The stops of three and four characters, over the whole of `COLOUR_TEXT`, ran past 600 s: shorter texts, each with a part of the stop before the stop.
    up_to_rejoins!(a_text_is_rejoined_round_its_first_comma_in_quotes, "','", "'','x','", 10);
    up_to_rejoins!(a_text_is_rejoined_round_the_first_end_of_a_part, "',u)", "',u',u)x", 10);

    /// The bits of the numbers the texts that begin with `1` and with `2` write, for [`literal_by_digit`].
    static LITERALS: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];

    /// In place of `icon_rule::literal`: a text that begins with `1` writes the first number of [`LITERALS`], one that begins with `2` the second, and the others none.
    /// Any numbers, NaN included: what is proved holds for any `literal` that is a function of the text.
    fn literal_by_digit(text: &str) -> Option<f64> {
        match text.as_bytes().first() {
            Some(b'1') => Some(f64::from_bits(LITERALS[0].load(Ordering::Relaxed))),
            Some(b'2') => Some(f64::from_bits(LITERALS[1].load(Ordering::Relaxed))),
            _ => None,
        }
    }

    /// In place of `str::to_lowercase`, which is the same on texts of ASCII letters, as every text here is.
    fn ascii_lowercase(text: &str) -> String {
        text.to_ascii_lowercase()
    }

    /// No operand, or one of a value or a field: two texts that write numbers and, with `all`, four words (two of which differ only in letter case, and an empty one),
    /// else two.
    fn any_operand(all: bool) -> Option<Operand> {
        let text = match kani::any::<u8>() {
            0 => return None,
            1 => "1",
            2 => "2",
            3 => "abc",
            4 => "ABC",
            5 if all => "abd",
            6 if all => "",
            _ => return None,
        };
        let kind = if kani::any() { OperandKind::Value } else { OperandKind::Field };
        Some(Operand { kind, text: String::from(text) })
    }

    fn set_literals() {
        for literal in &LITERALS {
            literal.store(kani::any(), Ordering::Relaxed);
        }
    }

    fn cmp(x: &Option<Operand>, y: &Option<Operand>) -> std::cmp::Ordering {
        operand_order(x.as_ref(), y.as_ref())
    }

    fn word(o: &Option<Operand>, w: &str) -> bool {
        o.as_ref().is_some_and(|o| o.text == w)
    }

    #[kani::proof]
    #[kani::stub(crate::draw::data_graphic::icon_rule::literal, literal_by_digit)]
    #[kani::stub(str::to_lowercase, ascii_lowercase)]
    #[kani::unwind(5)]
    fn operands_are_in_a_transitive_order() {
        set_literals();
        let (a, b, c) = (any_operand(false), any_operand(false), any_operand(false));
        let (ab, bc, ac) = (cmp(&a, &b), cmp(&b, &c), cmp(&a, &c));
        if ab.is_le() && bc.is_le() {
            assert!(ac.is_le());
        }
        if (ab.is_lt() && bc.is_le()) || (ab.is_le() && bc.is_lt()) {
            assert!(ac.is_lt());
        }
        if ab.is_eq() && bc.is_eq() {
            assert!(ac.is_eq());
        }
        kani::cover!(word(&a, "2") & word(&b, "1") & ab.is_lt() & bc.is_lt(), "numbers in a row");
        kani::cover!(word(&a, "ABC") & word(&b, "abc") & c.is_none() & ac.is_lt(), "two cases of a word, then none");
    }
}
