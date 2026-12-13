//! Data graphics: the sixteen data graphic styles of DiaCraft's own, drawn as editable shapes beside the shapes whose data they show (`data_graphic.designs`,
//! `data_graphic.apply`, `data_graphic.remove`, `data_graphic.list`; `docs/editing-commands.md`, "Data graphics"; the recipes are `docs/design/decorative-sets/0.2.6/MANIFEST.md`'s),
//! and the data graphic definitions of the drawing drawn on shapes (`host`; `definition`), their Text styles (`callout`, `text_styles`), Progress bars (`progress`), the other data bars
//! (`bar_styles`) and icon sets (`icon_set`, `own_sets`), held on the page in the reference application's saved form (`page`, `instance`). A shape has one data graphic, of either kind.
//!
//! * Our rule. Sixteen designs in the board order. **Five follow a field**: Estuary Gauge, Ink Reservoir, Tidal Orbit and Harbor Dial draw the number of a field between a
//!   minimum and a maximum, and Sail Tag shows the text of a field. **The other eleven show the values of their boards**, as ordinary shapes a person may change, and read no field: no
//!   threshold, order, count rule or rule for several fields is invented for them.
//! * Our rule. A graphic is one group of the page's top level. The group's `User.DiaCraftDataGraphic` names the design; each member's `User.DiaCraftPart` names its part. Every
//!   length of a member is a share of the group's, so a graphic resizes as a whole and every part stays editable.
//! * Our rule. A graphic stands below the shape it shows, by formulas of that shape (`User.DiaCraftDataHost` names it), so it follows a move, a size, a turn and a group of it.
//!   A graphic moved on its own stays where it is put; a move of it together with its shape is the shape's move.
//! * `documented`, the data bar. A design that draws a number is empty at the minimum and full at the maximum, held between them:
//!   `User.DataFraction` reads the field, `User.DataMin` and `User.DataMax`. The minimum is 0 and the maximum 100 of the field's unit unless given, which is 0% and 100% for a percentage.
//!   A number with no value reads as 0, as a text field of it does.
//! * Our rule. A shape has one graphic: a design applied again takes the place of the one it has. A graphic goes when its shape is deleted or cut and is copied with it.
//! * The shape a design graphic shows is never written: no cell, no row, no text. A graphic of a definition writes its shape.
//! * The owner's ruling of 2026-12-11. A design graphic, with every shape inside it, is on the page's `Data Graphic` layer, as the members of a definition are.

pub mod bar_styles;
mod board;
mod build;
mod callout;
pub mod catalog;
mod colour;
mod colour_text;
pub mod data_fields;
pub mod definition;
mod host;
mod icon_rule;
mod icon_set;
mod instance;
pub mod legend;
pub mod look;
mod own_sets;
mod page;
mod place;
mod progress;
mod recipes;
mod saved;
mod settings;
pub mod style_master;
pub mod text_styles;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellEdit, Document, FormulaSlot, MAX_SHAPES_PER_PAGE, Owner, Row, RowKey, SectionKey, Shape, ShapeRef, ShapeType, SheetRef, Value,
};
use diacraft_sort::SharedSort as _;

pub use build::UNITS_PER_INCH;
pub(crate) use colour::theme_of_rgb;
pub use colour::{offered_fill, open_fills, shown_fill};
pub(crate) use host::{apply_definition, bring_definitions, carry_gap, definition_masters, holders, redraw};
pub use own_sets::own_icon_page;
pub(crate) use page::{has_graphic, is_member, keep_icon_numbers, only_members};

use self::build::{GAP, Graphic, Part, Share, Stand, group, member, stand_formulas, user_formula, user_number, user_text};
use super::decor::Ink;
use super::read::Reader;
use super::remap::sheet_refs;
use super::shapedata::Kind;
use super::shapes::{delete_shapes, page_stats, subtree_ids};
use super::{Problem, fields, page_mut, require_page, units_per_inch, write_cells};

/// The `User` row of a graphic that names its design.
pub const MARK_ROW: &str = "DiaCraftDataGraphic";
/// The `User` row of a graphic that names the shape it shows, by a formula of that shape.
pub const HOST_ROW: &str = "DiaCraftDataHost";
/// The `User` row of a graphic that names the Shape Data row it follows.
pub const FIELD_ROW: &str = "DiaCraftDataField";
/// The `User` rows of the range of a graphic that follows a number, and the share of the range it draws.
pub const MIN_ROW: &str = "DataMin";
pub const MAX_ROW: &str = "DataMax";
pub const SHARE_ROW: &str = "DataFraction";
/// The `User` row of a member that says which part of the design it is.
pub const PART_ROW: &str = "DiaCraftPart";
/// The part that is the field of a design, with nothing drawn.
pub const FIELD_PART: &str = "field";
/// The part of Sail Tag that holds the text.
const TAG_PART: &str = "tag";
/// The start of the name of the `User` row of a shape with a data graphic of a definition that works out the value of one of its items.
const VALUE_ROW: &str = "DiaCraftDgValue";

/// The most shapes one call applies a design to, or takes it off.
pub const MAX_HOSTS: usize = 256;

/// The room the page of a [`sample`] leaves around the graphic, in units.
const SAMPLE_MARGIN: f64 = 6.0;

/// What a design that follows a field draws of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Follows {
    /// The number of the field between a minimum and a maximum.
    Number,
    /// The text of the field.
    Text,
}

impl Follows {
    /// The word the commands say it by.
    pub fn word(self) -> &'static str {
        match self {
            Follows::Number => "min_max",
            Follows::Text => "text",
        }
    }
}

/// One design.
#[derive(Debug)]
pub struct Design {
    /// Its stable id: its name in lower case with dashes.
    pub id: &'static str,
    pub name: &'static str,
    /// The board it was drawn from (`data-01`, `data-02`) and its place on it, counted from 1.
    board: u8,
    row: u8,
    column: u8,
    /// The logical field it is drawn in: width and height in units of 1/96 inch.
    pub size: (f64, f64),
    pub follows: Option<Follows>,
    /// The share a design that draws a number shows in its sample: the value of its board.
    sample: f64,
    /// The inks of its recipe: every fill and line of its shapes is one of them.
    pub inks: &'static [Ink],
    draw: fn(&Share) -> Vec<Part>,
}

impl Design {
    /// The board the design was drawn from.
    pub fn board(&self) -> String {
        format!("data-graphics/data-0{}", self.board)
    }

    /// The design's row and column on the board.
    pub fn place(&self) -> (u8, u8) {
        (self.row, self.column)
    }
}

/// The designs in board order.
pub fn designs() -> &'static [Design] {
    &recipes::DESIGNS
}

/// The design with this id.
pub fn design(id: &str) -> Option<&'static Design> {
    designs().iter().find(|d| d.id == id)
}

/// The number a cell keeps: rounded to nine places as [`crate::stencil::number_text`] writes it, so that a bound is checked as it will be stored. A zero is `0`; a number that is not finite is
/// left so that the range check refuses it.
fn stored(n: f64) -> f64 {
    let rounded = (n * 1.0e9).round() / 1.0e9;
    if rounded.is_finite() && rounded == 0.0 { 0.0 } else { rounded }
}

/// The share of its range a value is: 0 at the minimum and 1 at the maximum, held between them. `None` where there is no range: a number that is not finite, a maximum that is not above the
/// minimum, or a difference that is not finite.
pub fn share_of(value: f64, min: f64, max: f64) -> Option<f64> {
    if !(value.is_finite() && min.is_finite() && max.is_finite()) || max <= min {
        return None;
    }
    let span = max - min;
    if !span.is_finite() {
        return None;
    }
    Some(((value - min) / span).clamp(0.0, 1.0))
}

// ---- what a graphic says ------------------------------------------------------------------------------------------------------

/// The name of the row that works out the value of item `n` (counted from 1).
fn value_row(n: usize) -> String {
    format!("{VALUE_ROW}{n}")
}

fn user_cell<'a>(shape: &'a Shape, row: &str) -> Option<&'a Cell> {
    shape.sheet.section(&SectionKey::new("User", None))?.row(&RowKey::name(row))?.cells.get("Value")
}

fn user_value(shape: &Shape, row: &str) -> Option<String> {
    user_cell(shape, row)?.value.as_ref().map(|v| v.text().to_owned())
}

fn user_amount(shape: &Shape, row: &str) -> Option<f64> {
    user_cell(shape, row)?.value.as_ref().and_then(|v| v.number()).filter(|n| n.is_finite())
}

/// Whether a shape says it is a data graphic. The layouts use it to leave a graphic with its shape.
pub(crate) fn is_graphic(shape: &Shape) -> bool {
    shape.kind == ShapeType::Group && user_value(shape, MARK_ROW).is_some_and(|t| !t.is_empty())
}

/// The shape a graphic shows: the one its `User.DiaCraftDataHost` formula names. `None` for a graphic with no formula (one pasted without its shape). Auto Space reads it to measure a
/// shape together with its graphic.
pub(crate) fn host_of(shape: &Shape) -> Option<u32> {
    let FormulaSlot::Local(formula) = &user_cell(shape, HOST_ROW)?.formula else { return None };
    sheet_refs(&formula.source).first().map(|r| r.2)
}

/// A graphic found on a page.
struct Found<'a> {
    id: u32,
    path: Vec<u32>,
    host: Option<u32>,
    shape: &'a Shape,
}

/// The data graphics of a page, in document order: one walk of it, no further than [`MAX_SHAPES_PER_PAGE`] shapes. A graphic's members are not looked into.
fn graphics_on(doc: &Document, page: u32) -> Result<Vec<Found<'_>>, Problem> {
    let top = &doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?.shapes;
    let mut found = Vec::new();
    // The shapes still to look at, the next on top: each with its depth and its place in its list.
    let mut stack: Vec<(usize, u32, &Shape)> = top.iter().enumerate().map(|(i, s)| (0, u32::try_from(i).unwrap_or(u32::MAX), &**s)).collect();
    stack.reverse();
    let mut path: Vec<u32> = Vec::new();
    let mut visits = 0_usize;
    while let Some((depth, index, shape)) = stack.pop() {
        visits += 1;
        if visits > MAX_SHAPES_PER_PAGE {
            return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
        }
        path.truncate(depth);
        path.push(index);
        if is_graphic(shape) {
            found.push(Found { id: shape.id, path: path.clone(), host: host_of(shape), shape });
            continue;
        }
        let from = stack.len();
        stack.extend(shape.children.iter().enumerate().map(|(i, c)| (depth + 1, u32::try_from(i).unwrap_or(u32::MAX), &**c)));
        if let Some(tail) = stack.get_mut(from..) {
            tail.reverse();
        }
    }
    Ok(found)
}

/// What an `ID` a command names stands for.
enum Stands {
    /// A graphic, or a member of one: the graphic and the shape it shows.
    Graphic { graphic: u32, host: Option<u32> },
    /// Any other shape.
    Shape(u32),
}

/// What each of `ids` stands for. An `ID` that is not on the page is refused. A member of a data graphic of a definition, or what is inside one, stands for its shape.
fn stand_for(doc: &Document, page: u32, ids: &[u32], graphics: &[Found<'_>]) -> Result<Vec<Stands>, Problem> {
    require_page(doc, page)?;
    let named = super::scan::Named::of(doc, page, ids.iter().copied())?;
    ids.iter()
        .map(|id| {
            let at = named.require(*id)?;
            Ok(match graphics.iter().find(|g| at.path.starts_with(&g.path)) {
                Some(g) => Stands::Graphic { graphic: g.id, host: g.host },
                None => Stands::Shape(page::owner_of(doc, &at).unwrap_or(*id)),
            })
        })
        .collect()
}

/// The shapes a design is applied to: each of `ids`, or the shape a graphic among them shows, each once, in the order named.
fn hosts(doc: &Document, page: u32, ids: &[u32], graphics: &[Found<'_>]) -> Result<Vec<u32>, Problem> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for stands in stand_for(doc, page, ids, graphics)? {
        let host = match stands {
            Stands::Shape(id) => id,
            Stands::Graphic { graphic, host } => {
                host.ok_or_else(|| Problem::bad(format!("shape {graphic} is a data graphic that shows no shape: name the shape")))?
            }
        };
        if seen.insert(host) {
            out.push(host);
        }
    }
    Ok(out)
}

// ---- applying ------------------------------------------------------------------------------------------------------------------

/// What `data_graphic.apply` asks for.
#[derive(Debug)]
pub struct Request<'a> {
    pub design: &'static Design,
    pub ids: &'a [u32],
    /// The Shape Data row a design that follows a field follows.
    pub field: Option<&'a str>,
    /// The ends of the range of a design that draws a number, in the field's unit.
    pub min: Option<f64>,
    pub max: Option<f64>,
    /// The session's high-water mark of shape ids on the page: new ids are above it.
    pub above: u32,
}

/// A graphic that was made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Made {
    /// The shape it shows.
    pub shape: u32,
    /// The graphic.
    pub graphic: u32,
}

/// What an application made.
#[derive(Debug, Default)]
pub struct Applied {
    pub made: Vec<Made>,
    /// The highest `ID` given.
    pub highest: u32,
}

/// The data of one shape a design follows: the Shape Data row it is, when it is a field's, and the formula it is read by.
enum Linked {
    /// The shape's own sample.
    No,
    Number {
        row: Option<String>,
        source: String,
        min: f64,
        max: f64,
        share: f64,
    },
    Text {
        row: Option<String>,
        source: String,
        format: Option<String>,
        kind: Kind,
    },
}

/// The parameters a design takes: a sample design takes none; one that follows text takes `field`; one that follows a number takes `field`, `min` and `max`.
fn check_request(request: &Request<'_>) -> Result<(), Problem> {
    let design = request.design;
    match design.follows {
        None if request.field.is_some() || request.min.is_some() || request.max.is_some() => {
            Err(Problem::bad(format!("{} shows its sample values and reads no field: it takes no `field`, `min` or `max`", design.id)))
        }
        Some(_) if request.field.is_none() => {
            Err(Problem::bad(format!("{} follows a Shape Data field: give `field`, the row's name (shapedata.list gives them)", design.id)))
        }
        Some(Follows::Text) if request.min.is_some() || request.max.is_some() => {
            Err(Problem::bad(format!("{} follows the text of a field and takes no `min` or `max`", design.id)))
        }
        _ => Ok(()),
    }
}

/// What the design follows of shape `id` at `at`, checked: the field is there, has a number where one is drawn, and the range is a range.
fn linked(doc: &Document, at: &ShapeRef, id: u32, request: &Request<'_>) -> Result<Linked, Problem> {
    let (Some(follows), Some(named)) = (request.design.follows, request.field) else { return Ok(Linked::No) };
    let wanted = named.strip_prefix("Prop.").unwrap_or(named);
    let listed = super::shapedata::read_at(doc, at)?;
    let quoted = |text: &str| crate::error::shown(text);
    let Some(field) = listed.fields.iter().find(|f| f.row.eq_ignore_ascii_case(wanted)) else {
        return Err(Problem::bad(format!("shape {id} has no shape data field {}", quoted(wanted))));
    };
    if !fields::writable(&field.row) {
        return Err(Problem::bad(format!("shape {id}: the row {} has a name no formula can write", quoted(&field.row))));
    }
    let row = field.row.clone();
    if follows == Follows::Text {
        // The field's picture, where it has one, else its kind's (a list's `Format` holds its items, and an empty one is no picture).
        let picture = (!field.kind.is_list() && !field.format.trim().is_empty()).then(|| field.format.clone());
        let format = Some(picture.unwrap_or_else(|| fields::default_format(fields::prop_kind(field.type_code.map(|c| c as f64))).to_owned()));
        let source = format!("Sheet.{id}!Prop.{row}");
        return Ok(Linked::Text { row: Some(row), source, format, kind: field.kind });
    }
    if !field.known || !matches!(field.kind, Kind::Number | Kind::Currency) {
        return Err(Problem::bad(format!(
            "field {} of shape {id} is a {} field, and {} draws a number: give a number or currency field",
            quoted(&row),
            field.type_word(),
            request.design.id
        )));
    }
    let value = if field.value.trim().is_empty() {
        0.0
    } else {
        let Some(value) = diacraft_calc::parse_decimal(field.value.trim()).filter(|v| v.is_finite()) else {
            return Err(Problem::failed(format!("field {} of shape {id} holds no number", quoted(&row))));
        };
        value
    };
    // A number with a unit of measure has a value in inches or days: only a plain number, a percentage and money are drawn, so that `min` and `max` mean what the field shows.
    let unit = field.unit.as_deref().map(str::trim).filter(|u| !u.is_empty());
    let percent = unit.and_then(diacraft_units::parse_unit) == Some(diacraft_units::Unit::Percent);
    let plain = unit.is_none_or(|u| u.eq_ignore_ascii_case("NUM") || diacraft_units::parse_unit(u) == Some(diacraft_units::Unit::Unitless));
    if field.kind == Kind::Number && !(plain || percent) {
        return Err(Problem::bad(format!(
            "field {} of shape {id} holds a measurement, and {} draws a plain number, a percentage or money",
            quoted(&row),
            request.design.id
        )));
    }
    let scale = if percent { 100.0 } else { 1.0 };
    let (min, max) = (stored(request.min.unwrap_or(0.0) / scale), stored(request.max.unwrap_or(100.0) / scale));
    let share = share_of(value, min, max)
        .ok_or_else(|| Problem::bad(format!("shape {id}: the maximum must be above the minimum, and their difference a finite number")))?;
    let source = format!("Sheet.{id}!Prop.{row}");
    Ok(Linked::Number { row: Some(row), source, min, max, share })
}

/// The formula of the field of a tag: the value it reads. **A date that was never set is a plain 0**, which a date picture would show as the end of 1899, so it shows nothing, as
/// the Shape Data window does.
fn text_formula(source: &str, kind: Kind) -> String {
    if kind == Kind::Date { format!("IF({source}=0,\"\",{source})") } else { source.to_owned() }
}

/// The size of a design in the drawing units of a page, `k` of them to a paper inch.
fn size_of(design: &Design, k: f64) -> (f64, f64) {
    (design.size.0 / UNITS_PER_INCH * k, design.size.1 / UNITS_PER_INCH * k)
}

/// The parts of a design: **the field**, a rectangle of the whole of it with no fill and no line, under the parts of the recipe. It holds the box of the group to the field in a format that takes a
/// group's box from its members (an `.odg`), whatever the recipe leaves empty.
fn parts_of(design: &Design, share: &Share) -> Vec<Part> {
    let mut parts = vec![Part::new(FIELD_PART, (0.0, 0.0, design.size.0, design.size.1)).rectangle()];
    parts.extend((design.draw)(share));
    parts
}

/// The members of the group `id` that draws `design`, numbered after it, as `linked` has the data they show.
fn design_members(id: u32, design: &Design, k: f64, linked: &Linked) -> Vec<Shape> {
    let (share, words) = match linked {
        Linked::Number { share, .. } => (*share, false),
        Linked::Text { .. } => (design.sample, true),
        Linked::No => (design.sample, false),
    };
    let share = Share { reference: format!("Sheet.{id}!User.{SHARE_ROW}"), value: share, words };
    let graphic = Graphic { id, field: design.size, size: size_of(design, k) };
    parts_of(design, &share).iter().zip(1_u32..).map(|(part, n)| member(id.saturating_add(n), part, graphic)).collect()
}

/// How many parts a design draws.
fn item_parts(design: &Design) -> usize {
    parts_of(design, &Share { reference: String::new(), value: design.sample, words: design.follows == Some(Follows::Text) }).len()
}

/// The formula of the share of its range the value `source` reads is, the ends in the `User` rows `low` and `high`.
fn range_formula(source: &str, low: &str, high: &str) -> String {
    format!("IFERROR(IF(User.{high}>User.{low},MIN(1,MAX(0,({source}-User.{low})/(User.{high}-User.{low}))),0),0)")
}

/// The `User` rows of a group that reads a value: the row it follows, and for a number its range and the share of it the value is.
fn linked_rows(linked: &Linked) -> Vec<Arc<Row>> {
    match linked {
        Linked::No => Vec::new(),
        Linked::Text { row, .. } => row.iter().map(|row| user_text(FIELD_ROW, row)).collect(),
        Linked::Number { row, source, min, max, share } => {
            let formula = range_formula(source, MIN_ROW, MAX_ROW);
            let mut user: Vec<Arc<Row>> = row.iter().map(|row| user_text(FIELD_ROW, row)).collect();
            user.push(user_number(MIN_ROW, *min));
            user.push(user_number(MAX_ROW, *max));
            user.push(user_formula(SHARE_ROW, formula, *share));
            user
        }
    }
}

/// The group `id` an item of a definition draws with `design`: the design in a box of its own size. Its place is the caller's.
fn item_group(id: u32, design: &Design, k: f64, linked: &Linked) -> Shape {
    group(id, design_members(id, design, k, linked), size_of(design, k), &Stand::At(0.0, 0.0), linked_rows(linked))
}

/// The graphic `id` of `design` with its members numbered after it, for the shape `shown` or as a sample.
fn graphic_shape(id: u32, design: &Design, k: f64, shown: Option<(&Linked, u32, f64)>, stand: &Stand) -> Shape {
    let members = design_members(id, design, k, shown.map_or(&Linked::No, |(linked, ..)| linked));
    let mut user = vec![user_text(MARK_ROW, design.id)];
    if let Some((linked, host, host_width)) = shown {
        user.push(user_formula(HOST_ROW, format!("Sheet.{host}!Width"), host_width));
        user.extend(linked_rows(linked));
    } else if design.follows == Some(Follows::Number) {
        user.push(user_number(SHARE_ROW, design.sample));
    }
    group(id, members, size_of(design, k), stand, user)
}

/// Puts the graphics about to be added to the page on its `Data Graphic` layer.
fn on_the_layer(doc: &mut Document, page: u32, made: &mut [(u32, u32, Shape)]) -> Result<(), Problem> {
    let layer = page::data_layer(doc, page)?;
    made.iter_mut().try_for_each(|(_, _, shape)| page::put_on_layer(shape, layer))
}

/// Applies a design to the shapes `request.ids` stand for, each its own graphic, in place of any graphic a shape had. Everything is checked before anything is written.
pub fn apply(doc: &mut Document, page: u32, request: &Request<'_>) -> Result<Applied, Problem> {
    require_page(doc, page)?;
    check_request(request)?;
    let (plans, old, old_count, defined) = {
        let graphics = graphics_on(doc, page)?;
        let hosts = hosts(doc, page, request.ids, &graphics)?;
        let named = super::scan::Named::of(doc, page, hosts.iter().copied())?;
        let mut plans = Vec::with_capacity(hosts.len());
        for id in &hosts {
            let at = named.require(*id)?;
            if doc.shape(&at).is_some_and(|s| s.kind == ShapeType::Guide) {
                return Err(Problem::bad(format!("shape {id} is a guide and holds no data to show")));
            }
            plans.push((*id, linked(doc, &at, *id, request)?));
        }
        let wanted: HashSet<u32> = hosts.iter().copied().collect();
        let replaced: Vec<&Found<'_>> = graphics.iter().filter(|g| g.host.is_some_and(|h| wanted.contains(&h))).collect();
        let old_count: usize = replaced.iter().map(|g| subtree_ids(g.shape).len()).sum();
        let defined: Vec<u32> =
            hosts.iter().copied().filter(|id| named.get(*id).and_then(|at| doc.shape(at)).is_some_and(|s| page::has_graphic(doc, s))).collect();
        (plans, replaced.iter().map(|g| g.id).collect::<Vec<u32>>(), old_count, defined)
    };
    // A graphic of a definition a shape had goes first: a shape has one data graphic.
    if !defined.is_empty() {
        host::strip(doc, page, &defined)?;
    }
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let design = request.design;
    let per = item_parts(design) + 1;
    if count.saturating_sub(old_count).saturating_add(per.saturating_mul(plans.len())) > MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    if !old.is_empty() {
        delete_shapes(doc, page, &old)?;
    }
    let before = doc.clone();
    let k = units_per_inch(doc, page);
    let gap = GAP / UNITS_PER_INCH * k;
    let mut next = highest.max(request.above);
    let mut made: Vec<(u32, u32, Shape)> = Vec::with_capacity(plans.len());
    {
        let named = super::scan::Named::of(doc, page, plans.iter().map(|p| p.0))?;
        let reader = Reader::new(doc);
        for (host, linked) in &plans {
            let at = named.require(*host)?;
            let sheet = SheetRef::Shape(at.clone());
            let width = reader.number(&sheet, "Width");
            let foot = reader.to_page(&at, (width * 0.5, 0.0));
            let (w, h) = size_of(design, k);
            let now = (foot.0, foot.1 - h * 0.5 - gap);
            if !(now.0.is_finite() && now.1.is_finite() && width.is_finite() && w.is_finite()) {
                return Err(Problem::failed(format!("shape {host} has no box on the page")));
            }
            let id = next.checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
            next = u32::try_from(per - 1).ok().and_then(|n| id.checked_add(n)).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
            let stand = Stand::Below { host: *host, gap, now };
            made.push((*host, id, graphic_shape(id, design, k, Some((linked, *host, width)), &stand)));
        }
    }
    on_the_layer(doc, page, &mut made)?;
    let base = doc.page(page).map_or(0, |p| p.shapes.len());
    let mut applied = Applied { made: Vec::with_capacity(made.len()), highest: next };
    let mut ids = Vec::with_capacity(made.len());
    for (host, id, shape) in made {
        page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.push_shape(Arc::new(shape));
        applied.made.push(Made { shape: host, graphic: id });
        ids.push(id);
    }
    super::settle::settle(doc, &before, page, &ids, &[])?;
    // The text of a field is a field of the tag's text, which reads the shape's row and follows it.
    for (n, (_, plan)) in plans.iter().enumerate() {
        let Linked::Text { source, format, kind, .. } = plan else { continue };
        let place = u32::try_from(base.saturating_add(n)).map_err(|_| Problem::failed("a page holds too many shapes"))?;
        let (at_member, tag_id) = doc
            .page(page)
            .and_then(|p| p.shapes.iter().nth(base.saturating_add(n)))
            .and_then(|g| {
                let at = g.children.iter().position(|c| user_value(c, PART_ROW).as_deref() == Some(TAG_PART))?;
                Some((u32::try_from(at).ok()?, g.children.get(at)?.id))
            })
            .ok_or_else(|| Problem::failed("the tag went away"))?;
        let tag = ShapeRef { owner: Owner::Page(page), path: vec![place, at_member] };
        let formula = text_formula(source, *kind);
        let planned = fields::plan(doc, &tag, "custom", None, Some(&formula), format.as_deref())?;
        fields::insert_field(doc, page, tag_id, None, &planned, &fields::Env::none())?;
    }
    Ok(applied)
}

/// What `data_graphic.remove` took off.
#[derive(Debug, Default)]
pub struct Removed {
    /// The design graphics, in document order, then the members of the graphics of definitions.
    pub graphics: Vec<u32>,
    /// The shapes whose graphics of a definition were taken off, in the order named.
    pub shapes: Vec<u32>,
}

impl Removed {
    pub fn changed(&self) -> bool {
        !(self.graphics.is_empty() && self.shapes.is_empty())
    }
}

/// Takes the data graphics off: the design graphics that `ids` name (or hold the `ID`s of) and those that show the shapes `ids` name, and the graphic of a definition of each of those
/// shapes, which gets back the colours and the text it had.
pub fn remove(doc: &mut Document, page: u32, ids: &[u32]) -> Result<Removed, Problem> {
    let (going, defined) = {
        let graphics = graphics_on(doc, page)?;
        let (mut named_graphics, mut named_shapes, mut seen) = (HashSet::new(), Vec::new(), HashSet::new());
        for stands in stand_for(doc, page, ids, &graphics)? {
            match stands {
                Stands::Graphic { graphic, .. } => {
                    named_graphics.insert(graphic);
                }
                Stands::Shape(id) => {
                    if seen.insert(id) {
                        named_shapes.push(id);
                    }
                }
            }
        }
        let going: Vec<u32> =
            graphics.iter().filter(|g| named_graphics.contains(&g.id) || g.host.is_some_and(|h| seen.contains(&h))).map(|g| g.id).collect();
        let at = super::scan::Named::of(doc, page, named_shapes.iter().copied())?;
        let defined: Vec<u32> =
            named_shapes.into_iter().filter(|id| at.get(*id).and_then(|at| doc.shape(at)).is_some_and(|s| page::has_graphic(doc, s))).collect();
        (going, defined)
    };
    if !going.is_empty() {
        delete_shapes(doc, page, &going)?;
    }
    let mut graphics = going;
    if !defined.is_empty() {
        graphics.extend(host::strip(doc, page, &defined)?);
    }
    Ok(Removed { graphics, shapes: defined })
}

/// What a graphic of a page shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Info {
    pub graphic: u32,
    /// The shape it shows.
    pub shape: Option<u32>,
    /// The design its mark names, and the design's name when DiaCraft has it.
    pub design: String,
    pub name: Option<&'static str>,
    /// Whether it follows a field of that shape.
    pub linked: bool,
    pub field: Option<String>,
    /// The ends of the range, in the field's unit, and the share of it drawn, for a design that follows a number.
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub share: Option<f64>,
}

/// The graphics of a page, in drawing order: every one, or those of shape `id` (or the graphic `id` is or is in).
pub fn list(doc: &Document, page: u32, id: Option<u32>) -> Result<Vec<Info>, Problem> {
    let graphics = graphics_on(doc, page)?;
    let only: Option<Stands> = match id {
        Some(id) => stand_for(doc, page, &[id], &graphics)?.into_iter().next(),
        None => None,
    };
    let chosen: Vec<&Found<'_>> = graphics
        .iter()
        .filter(|g| match only {
            None => true,
            Some(Stands::Graphic { graphic, .. }) => g.id == graphic,
            Some(Stands::Shape(host)) => g.host == Some(host),
        })
        .collect();
    let hosts = super::scan::Named::of(doc, page, chosen.iter().filter_map(|g| g.host))?;
    chosen
        .iter()
        .map(|g| {
            let design_id = user_value(g.shape, MARK_ROW).unwrap_or_default();
            let field = user_value(g.shape, FIELD_ROW);
            let linked = field.is_some() && g.host.is_some();
            // The range reads in the field's unit: a percentage's ends are held as shares of one.
            let percent = g.host.and_then(|h| hosts.get(h)).zip(field.as_deref()).is_some_and(|(at, row)| {
                super::shapedata::read_at(doc, at).is_ok_and(|l| {
                    l.fields.iter().any(|f| {
                        f.row.eq_ignore_ascii_case(row)
                            && f.unit.as_deref().and_then(diacraft_units::parse_unit) == Some(diacraft_units::Unit::Percent)
                    })
                })
            });
            let scale = if percent { 100.0 } else { 1.0 };
            Ok(Info {
                graphic: g.id,
                shape: g.host,
                name: design(&design_id).map(|d| d.name),
                design: design_id,
                linked,
                field,
                min: user_amount(g.shape, MIN_ROW).map(|v| v * scale),
                max: user_amount(g.shape, MAX_ROW).map(|v| v * scale),
                share: user_amount(g.shape, SHARE_ROW),
            })
        })
        .collect()
}

/// A page the size of the design with its sample on it: what a gallery tile is a picture of.
pub fn sample(id: &str) -> Result<Document, Problem> {
    let Some(design) = design(id) else { return Err(Problem::bad(format!("there is no data graphic design {}", crate::error::shown(id)))) };
    let mut doc = Document::new_blank();
    let page = doc.first_foreground_page().map(|p| p.id).ok_or_else(|| Problem::failed("a new drawing has no page"))?;
    let (width, height) = ((design.size.0 + 2.0 * SAMPLE_MARGIN) / UNITS_PER_INCH, (design.size.1 + 2.0 * SAMPLE_MARGIN) / UNITS_PER_INCH);
    let inches = |n: f64| CellEdit::Cell(Cell::constant(Value::from_text(&crate::stencil::number_text(n))).with_unit("IN"));
    write_cells(
        &mut doc,
        vec![
            (SheetRef::Page(page), CellAddr::direct("PageWidth"), inches(width)),
            (SheetRef::Page(page), CellAddr::direct("PageHeight"), inches(height)),
        ],
    )?;
    let k = units_per_inch(&doc, page);
    let shape = graphic_shape(1, design, k, None, &Stand::At(width * 0.5, height * 0.5));
    let before = doc.clone();
    page_mut(&mut doc, page).ok_or_else(|| Problem::failed("the page went away"))?.push_shape(Arc::new(shape));
    super::settle::settle(&mut doc, &before, page, &[1], &[])?;
    Ok(doc)
}

// ---- a tag follows the data it shows ------------------------------------------------------------------------------------------

/// Whether a cell works out the value of an item of a data graphic of a definition.
fn is_value_cell(addr: &CellAddr) -> bool {
    addr.section.as_ref().is_some_and(|s| s.name.as_str() == "User") && matches!(&addr.row, Some(RowKey::Name(name)) if name.starts_with(VALUE_ROW))
}

/// Whether a cell is a cell of Shape Data.
fn is_data_cell(addr: &CellAddr) -> bool {
    addr.section.as_ref().is_some_and(|s| s.name.as_str() == "Property")
}

/// The drawing before a commit, when the commit changes Shape Data (a cell of a `Property` section): the one change that can alter the text a tag shows.
pub(super) fn watch(doc: &Document, changes: &diacraft_calc::Changes) -> Option<Document> {
    let data = |addr: &CellAddr| addr.section.as_ref().is_some_and(|s| s.name.as_str() == "Property");
    changes.cells.iter().any(|(_, addr)| data(addr)).then(|| doc.clone())
}

/// After a commit that changed Shape Data: the text of each tag whose field the commit worked out is shown again. A field that reads another shape's cell is a cell of its own shape that no edit
/// wrote, so the refresh of the edited shapes does not reach it. Only the members of data graphics and the data callouts that show rows are looked at.
///
/// `written` is what the commit was asked to work out: a cell of Shape Data it names is a change of data even where no formula of the shape worked out to another value (a colour row of the
/// reference's, whose formula calls THEME with a colour, keeps its saved value).
pub(super) fn refresh_tags(doc: &mut Document, page: u32, before: &Document, written: &diacraft_calc::Changes) -> Result<(), Problem> {
    let worked = diacraft_calc::changes_between(before, doc, page);
    // The shapes whose values a Color by Value or icon set item compares are coloured and given their icons again: the rows that work them out were worked out.
    let mut seen: HashSet<&[u32]> = HashSet::new();
    let coloured: Vec<ShapeRef> = worked
        .cells
        .iter()
        .chain(written.cells.iter())
        .filter_map(|(sheet, addr)| match sheet {
            SheetRef::Shape(at)
                if at.owner == Owner::Page(page) && (is_value_cell(addr) || is_data_cell(addr)) && seen.insert(at.path.as_slice()) =>
            {
                Some(at.clone())
            }
            _ => None,
        })
        .collect();
    host::follow_values(doc, page, &coloured)?;
    let tags: Vec<(SheetRef, CellAddr)> = worked
        .cells
        .into_iter()
        .filter(|(sheet, addr)| {
            let SheetRef::Shape(at) = sheet else { return false };
            addr.section.as_ref().is_some_and(|s| s.name.as_str() == "Field")
                && doc.shape(at).is_some_and(|s| user_cell(s, PART_ROW).is_some() || user_cell(s, super::callout_fields::ROWS_ROW).is_some())
        })
        .collect();
    if tags.is_empty() {
        return Ok(());
    }
    let mut steps = fields::MAX_STEPS;
    fields::refresh_reached(doc, page, &tags, |wanted| wanted, &mut steps)
}

// ---- what happens to a graphic when its shape is moved, copied or deleted --------------------------------------------------------

/// The graphics a delete takes along.
#[derive(Debug, Default)]
pub(super) struct Going {
    pub paths: Vec<Vec<u32>>,
    pub gone: BTreeSet<u32>,
}

/// The graphics that show one of the shapes in `gone` and are not among them.
pub(super) fn delete_extra(doc: &Document, page: u32, gone: &BTreeSet<u32>) -> Result<Going, Problem> {
    let mut going = Going::default();
    if gone.is_empty() {
        return Ok(going);
    }
    for g in graphics_on(doc, page)? {
        if g.host.is_some_and(|h| gone.contains(&h)) && !gone.contains(&g.id) {
            going.gone.extend(subtree_ids(g.shape));
            going.paths.push(g.path);
        }
    }
    Ok(going)
}

/// The shapes to copy with the graphics that show any of them or what is inside them, in document order. A graphic inside a group is copied with its group.
pub(super) fn with_graphics(doc: &Document, page: u32, shapes: Vec<(u32, ShapeRef)>) -> Result<Vec<(u32, ShapeRef)>, Problem> {
    let graphics = graphics_on(doc, page)?;
    if graphics.is_empty() {
        return Ok(shapes);
    }
    let copied: HashSet<u32> = shapes.iter().filter_map(|(_, at)| doc.shape(at)).flat_map(|s| subtree_ids(s)).collect();
    let more: Vec<(u32, ShapeRef)> = graphics
        .iter()
        .filter(|g| g.path.len() == 1 && !copied.contains(&g.id) && g.host.is_some_and(|h| copied.contains(&h)))
        .map(|g| (g.id, ShapeRef { owner: Owner::Page(page), path: g.path.clone() }))
        .collect();
    if more.is_empty() {
        return Ok(shapes);
    }
    let mut out = shapes;
    out.extend(more);
    out.shared_sort_by(|a, b| a.1.path.cmp(&b.1.path));
    Ok(out)
}

/// After a paste of the shapes in `copies`: a graphic copied with the shape it shows stands by formula below the copy again, where the paste left it in that place.
pub(super) fn reanchor(doc: &mut Document, page: u32, copies: &HashSet<u32>) -> Result<(), Problem> {
    let k = units_per_inch(doc, page);
    let gap = GAP / UNITS_PER_INCH * k;
    let writes: Vec<(SheetRef, CellAddr, CellEdit)> = {
        let graphics = graphics_on(doc, page)?;
        let chosen: Vec<&Found<'_>> = graphics.iter().filter(|g| copies.contains(&g.id) && g.host.is_some_and(|h| copies.contains(&h))).collect();
        if chosen.is_empty() {
            return Ok(());
        }
        let hosts = super::scan::Named::of(doc, page, chosen.iter().filter_map(|g| g.host))?;
        let reader = Reader::new(doc);
        let mut writes = Vec::new();
        for g in chosen {
            let Some(host) = g.host else { continue };
            let Some(host_at) = hosts.get(host) else { continue };
            let at = ShapeRef { owner: Owner::Page(page), path: g.path.clone() };
            let sheet = SheetRef::Shape(at);
            let foot = reader.to_page(host_at, (reader.number(&SheetRef::Shape(host_at.clone()), "Width") * 0.5, 0.0));
            let height = reader.number(&sheet, "Height");
            let want = (foot.0, foot.1 - height * 0.5 - gap);
            let now = (reader.number(&sheet, "PinX"), reader.number(&sheet, "PinY"));
            let near = |a: f64, b: f64| (a - b).abs() <= 1.0e-6 * k.max(1.0);
            // A graphic a person put somewhere else keeps its place.
            if g.path.len() != 1 || !(near(now.0, want.0) && near(now.1, want.1)) {
                continue;
            }
            let (x, y) = stand_formulas(host, gap);
            for (name, formula, value) in [("PinX", x, want.0), ("PinY", y, want.1)] {
                let cell = Cell::with_formula(&formula, Some(Value::from_text(&crate::stencil::number_text(value)))).with_unit("IN");
                writes.push((sheet.clone(), CellAddr::direct(name), CellEdit::Cell(cell)));
            }
        }
        writes
    };
    if writes.is_empty() {
        return Ok(());
    }
    let changed: Vec<(SheetRef, CellAddr)> = writes.iter().map(|(sheet, addr, _)| (sheet.clone(), addr.clone())).collect();
    write_cells(doc, writes)?;
    super::settle::settle_cells(doc, page, changed)
}

/// Takes out of a move the graphics that stand below a shape that is moved: their formulas take them along.
pub(super) fn drop_followers<T>(doc: &Document, moved: &mut Vec<(u32, ShapeRef, T)>) {
    let graphic_hosts: HashMap<u32, u32> = moved
        .iter()
        .filter_map(|(id, at, _)| {
            let shape = doc.shape(at).filter(|s| is_graphic(s))?;
            let host = host_of(shape)?;
            // Only a graphic whose two pins still read its shape follows by itself.
            let reads_host = |name: &str| -> bool {
                let Some(cell) = shape.sheet.cell(name) else { return false };
                let FormulaSlot::Local(pin) = &cell.formula else { return false };
                sheet_refs(&pin.source).iter().any(|r| r.2 == host)
            };
            (reads_host("PinX") && reads_host("PinY")).then_some((*id, host))
        })
        .collect();
    if graphic_hosts.is_empty() {
        return;
    }
    let hosts_moved: HashSet<u32> =
        moved.iter().filter(|(id, ..)| !graphic_hosts.contains_key(id)).filter_map(|(_, at, _)| doc.shape(at)).flat_map(|s| subtree_ids(s)).collect();
    moved.retain(|(id, ..)| graphic_hosts.get(id).is_none_or(|host| !hosts_moved.contains(host)));
}

#[cfg(kani)]
mod kani_proofs {
    //! The share a Data Bar or a Progress Bar fills, `share_of`.
    use super::share_of;

    /// Whether three numbers make no range: one of them is not finite, the maximum is not above the minimum, or the span between them is too large for a number.
    fn no_range(value: f64, min: f64, max: f64) -> bool {
        !value.is_finite() || !min.is_finite() || !max.is_finite() || max <= min || !(max - min).is_finite()
    }

    /// `share_of` for **every** three numbers, NaN and both infinities included: no share exactly when they make no range.
    #[kani::proof]
    fn a_share_is_none_exactly_where_there_is_no_range() {
        let (value, min, max): (f64, f64, f64) = (kani::any(), kani::any(), kani::any());
        assert_eq!(share_of(value, min, max).is_none(), no_range(value, min, max));
        // The span is worked out only between two finite ends (`inf - inf` would be a NaN, which Kani refuses).
        let too_wide = max.is_finite() && min.is_finite() && max > min && (max - min).is_infinite();
        kani::cover!(value.is_nan(), "a value that is no number");
        kani::cover!(max == min, "a range of one number");
        kani::cover!(too_wide, "a span too large for a number");
        kani::cover!(!no_range(value, min, max), "a range");
    }

    /// `share_of` for **every** three numbers: a share is a number from 0 to 1, never NaN, however far outside the range the value is.
    #[kani::proof]
    fn a_share_is_a_number_from_0_to_1() {
        let (value, min, max): (f64, f64, f64) = (kani::any(), kani::any(), kani::any());
        if let Some(share) = share_of(value, min, max) {
            assert!((0.0..=1.0).contains(&share));
        }
        kani::cover!(share_of(value, min, max).is_some_and(|s| (s > 0.0) & (s < 1.0)), "a share inside");
    }

    /// Nothing at or below the minimum and the whole at or above the maximum, on one range at a time, the value any number. (The law for every three numbers ran past
    /// 600 s: three symbolic numbers through a division.) The ranges are the unit test's 15 to 150 and one of large ends.
    macro_rules! ends_of {
        ($name:ident, $min:expr, $max:expr) => {
            /// `share_of` for **every** value against one range: nothing at or below its minimum, the whole at or above its maximum, and a share from 0 to 1 between.
            #[kani::proof]
            fn $name() {
                let value: f64 = kani::any();
                let (min, max): (f64, f64) = ($min, $max);
                let share = share_of(value, min, max);
                assert_eq!(share.is_none(), !value.is_finite());
                if let Some(s) = share {
                    assert!((0.0..=1.0).contains(&s));
                    if value <= min {
                        assert!(s == 0.0);
                    }
                    if value >= max {
                        assert!(s == 1.0);
                    }
                }
                kani::cover!(share.is_some_and(|s| (s > 0.0) & (s < 1.0)), "a share inside");
                kani::cover!(value == f64::MAX, "the largest value");
            }
        };
    }

    ends_of!(a_share_of_the_range_15_to_150_is_0_below_and_1_above, 15.0, 150.0);
    ends_of!(a_share_of_a_range_of_large_ends_is_0_below_and_1_above, -1.0e300, 1.0e300);
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn a_share_is_nothing_at_the_minimum_one_at_the_maximum_and_held_between_them() {
        assert_eq!(share_of(15.0, 15.0, 150.0), Some(0.0));
        assert_eq!(share_of(150.0, 15.0, 150.0), Some(1.0));
        assert_eq!(share_of(82.5, 15.0, 150.0), Some(0.5));
        assert_eq!(share_of(-4.0, 0.0, 100.0), Some(0.0));
        assert_eq!(share_of(400.0, 0.0, 100.0), Some(1.0));
        assert_eq!(share_of(-5.0, -10.0, 0.0), Some(0.5));
        // A value far outside a range with large ends is held, with no overflow shown.
        assert_eq!(share_of(f64::MAX, -1.0, 1.0), Some(1.0));
        assert_eq!(share_of(-f64::MAX, -1.0, 1.0), Some(0.0));
    }

    #[test]
    fn a_range_that_is_no_range_gives_no_share() {
        for (value, min, max) in [
            (1.0, 5.0, 5.0),
            (1.0, 10.0, 5.0),
            (f64::NAN, 0.0, 1.0),
            (0.0, f64::NAN, 1.0),
            (0.0, 0.0, f64::INFINITY),
            (0.0, f64::NEG_INFINITY, 1.0),
            (0.0, -f64::MAX, f64::MAX),
        ] {
            assert_eq!(share_of(value, min, max), None, "{value} {min} {max}");
        }
    }
}
