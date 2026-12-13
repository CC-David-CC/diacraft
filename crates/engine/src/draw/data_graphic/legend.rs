//! Insert Legend: a legend of the data graphics the page shows,
//! built from the parts of the hidden stencil `data-legend` (`stencil/family_galleries.rs`).
//!
//! * One **outer list** holds one **field container** for each field an item of a definition in use on the page shows, in the order the fields first
//!   appear in those definitions (a definition is in use when a shape of the page names it, the shapes in the order of the page). A field container holds the field's name as its heading and an
//!   **inner list** of its entries. The parts are shapes of the page's own list: the lists and the containers hold their members by their `Relationships` cells, as any list and container does
//!   (`draw/container`), so a part may be selected, edited, moved and deleted as the specification says. A field that only a Data Bar shows still has its container and its inner list, with no entry.
//! * Our rule, **provisional** until the reference's entries are read: census ask 4. A **Color by Value** item gives a swatch of each assignment's colour, labelled by the
//!   assignment's value, or for a range by `<bottom> to <top>`. An **Icon Set** item gives an icon entry for each rule that is not [Not Used], labelled by the rule's operator and its operands,
//!   such as `greater than 50` and `between 10 and 20`. A **Text** item gives a text entry labelled by its style. A **Data Bar** gives none. The DiaCraft designs, which a definition does not hold,
//!   are not in a legend.
//! * Our rule: the lists of the legend stencil are laid out by no rule of the program that the specification gives, and the layout of a list of anything but lanes is built here. The
//!   field containers lie side by side (Horizontal) or one under the next (Vertical) with no space between, as `User.msvSDListDirection` of the outer list says (0 or 2); the containers
//!   are as tall (Horizontal) or as wide (Vertical) as the biggest. A container keeps the margin and the heading band the stencil gives, its inner list fills what is left, and the entries lie in the
//!   inner list one under the next with the spacing the stencil gives, each as wide as the list. The layout is made once, when the legend is inserted: **a legend is static** and later edits
//!   of its parts are no layout again.
//! * Our rule: the specification does not say where a legend goes. It stands to the right of everything the page holds, its top at the top of that, and the page grows to take it in
//!   when it has Auto Size on. A second legend stands to the right of the first.
//! * At most [`MAX_FIELDS`] field containers and [`MAX_ENTRIES`] entries; a page that shows more is refused in words.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, RowKey, Shape, ShapeRef, Text, TextPart, Value};

use super::colour::{paint_cell, swatch_word};
use super::definition::{self, Item, ItemType, Matches, Operand, Rule};
use super::host::braced;
use crate::draw::read::Reader;
use crate::draw::{
    Follow, Problem, container, drop_shape_from, fields, fit_page, layers, page_index, page_stats, settle, shape_frame, shape_mut, units_per_inch,
};
use crate::stencil::number_text;

/// The most field containers a legend has.
pub const MAX_FIELDS: usize = 64;
/// The most entries a legend has, in all its inner lists.
pub const MAX_ENTRIES: usize = 512;
/// The most characters of a heading or a label.
const MAX_LABEL_CHARS: usize = 255;
/// The most shapes and members of a shape the page's extent is read from.
const LOOK_AT: usize = 100_000;
const LOOK_INTO: usize = 64;

const OUTER_LIST: &str = "data-legend.outer-list";
const FIELD_CONTAINER: &str = "data-legend.field-container";
const INNER_LIST: &str = "data-legend.inner-list";
const SWATCH_ITEM: &str = "data-legend.color-by-value-item";
const ICON_ITEM: &str = "data-legend.icon-item";
const TEXT_ITEM: &str = "data-legend.text-item";

/// The `User` row that holds the words a heading or an entry shows.
const LABEL_ROW: &str = "msvDGLegendText";
/// The `User` row that says which way the members of a list lie.
const DIRECTION_ROW: &str = "msvSDListDirection";
/// The `User` row that says which part of the legend a shape is.
const ROLE_ROW: &str = "msvDGLegendShapeType";
/// The title of the outer list (census ask 4).
const TITLE: &str = "Legend";
/// The role of the entry a Data Bar gives and the value its sample shows (DiaCraft's own: the reference's role of it is not read).
const BAR_ROLE: &str = "DataBarItem";
const BAR_SAMPLE: &str = "75";

/// The margin of a field container, in paper inches (the stencil's `msvSDContainerMargin`).
const MARGIN: f64 = 0.1875;
/// The share of a field container's height its heading takes in the stencil, and the band it gets here, in paper inches.
const BAND: f64 = 0.295;
/// The space between two entries of an inner list, in paper inches (the stencil's `msvSDListSpacing`, 1.5 mm).
const SPACING: f64 = 0.059_055_118;
/// The height of the inner list of a field no entry shows, in paper inches.
const EMPTY_LIST: f64 = 0.25;
/// The narrowest inner list, in paper inches.
const MIN_LIST: f64 = 0.6;
/// The room between the page's drawing and the legend, in paper inches.
const SIDE_GAP: f64 = 0.5;
/// The share of an entry's width its mark takes (the stencil's text block starts at 0.294).
const MARK_SHARE: f64 = 0.294;
/// What a letter of an 8-point label and of an 11-point heading is wide, and the room round the words, in paper inches: the least width a label or a heading is given.
const LABEL_LETTER: f64 = 0.065;
const LABEL_PAD: f64 = 0.08;
const HEADING_LETTER: f64 = 0.088;
const HEADING_PAD: f64 = 0.12;

/// Which way the field containers of a legend lie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Side by side.
    Horizontal,
    /// One under the next.
    Vertical,
}

impl Direction {
    pub fn word(self) -> &'static str {
        match self {
            Direction::Horizontal => "horizontal",
            Direction::Vertical => "vertical",
        }
    }

    pub fn parse(word: &str) -> Option<Direction> {
        [Direction::Horizontal, Direction::Vertical].into_iter().find(|d| d.word() == word)
    }

    /// What `User.msvSDListDirection` of the outer list holds: 0 lays its members left to right, 2 top to bottom.
    fn list_direction(self) -> &'static str {
        match self {
            Direction::Horizontal => "0",
            Direction::Vertical => "2",
        }
    }
}

/// What the mark of an entry is.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Mark {
    /// A square of this colour (`#rrggbb` or a colour of the theme).
    Swatch(String),
    Icon,
    /// No mark: the words alone.
    Text,
    /// A sample of a data bar: a swatch under a role of its own.
    Bar,
}

impl Mark {
    fn master(&self) -> &'static str {
        match self {
            Mark::Swatch(_) | Mark::Bar => SWATCH_ITEM,
            Mark::Icon => ICON_ITEM,
            Mark::Text => TEXT_ITEM,
        }
    }
}

/// One entry of a legend, as the page's data graphics ask for it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct EntryPlan {
    mark: Mark,
    label: String,
}

/// One field of a legend: its name and its entries.
#[derive(Clone, Debug, PartialEq, Eq)]
struct FieldPlan {
    heading: String,
    entries: Vec<EntryPlan>,
}

// ---- what the page shows ------------------------------------------------------------------------------------------------------

/// A text with its control characters made spaces and cut to [`MAX_LABEL_CHARS`] characters.
fn clean(text: &str) -> String {
    text.trim().chars().map(|c| if c.is_control() { ' ' } else { c }).take(MAX_LABEL_CHARS).collect()
}

/// What an item's field is called in a heading: the label in braces, or the expression as it is.
fn heading_of(field: &str) -> String {
    clean(braced(field).unwrap_or(field))
}

/// What a colour assignment is for, in words: its value, or its range.
fn matches_label(matches: &Matches) -> String {
    match matches {
        Matches::Value(value) => clean(value),
        Matches::Range { from, to } => clean(&format!("{} to {}", from.trim(), to.trim())),
    }
}

/// The words of an operand, empty when it has none.
fn operand_words(operand: Option<&Operand>) -> String {
    operand.map(|o| o.text.trim().to_owned()).unwrap_or_default()
}

/// What a rule of an icon set says, in words: its operator and its operands (`greater than 50`, `between 10 and 20`).
fn rule_label(rule: &Rule) -> String {
    let word = rule.operator.caption();
    let (first, second) = (operand_words(rule.first.as_ref()), operand_words(rule.second.as_ref()));
    let said = match (rule.operator.operands(), first.is_empty(), second.is_empty()) {
        (2, false, false) => format!("{word} {first} and {second}"),
        (1 | 2, false, _) => format!("{word} {first}"),
        _ => word.to_owned(),
    };
    clean(&said)
}

/// The entries one item gives.
fn entries_of(item: &Item) -> Vec<EntryPlan> {
    match item.kind {
        ItemType::ColorByValue => item
            .assignments
            .iter()
            .enumerate()
            .map(|(k, a)| EntryPlan { mark: Mark::Swatch(swatch_word(a, k)), label: matches_label(&a.matches) })
            .collect(),
        ItemType::IconSet => {
            item.rules.iter().filter(|rule| rule.is_used()).map(|rule| EntryPlan { mark: Mark::Icon, label: rule_label(rule) }).collect()
        }
        ItemType::Text => {
            let said = if item.style.trim().is_empty() { "Text" } else { item.style.as_str() };
            vec![EntryPlan { mark: Mark::Text, label: clean(said) }]
        }
        ItemType::DataBar => vec![EntryPlan { mark: Mark::Bar, label: BAR_SAMPLE.to_owned() }],
    }
}

fn too_many(what: &str, found: usize, most: usize) -> Problem {
    Problem::failed(format!(
        "the legend would hold {found} {what}, more than the {most} that one legend holds: show fewer fields on the page or choose fewer colours and rules"
    ))
}

/// The fields the data graphics of the page show, in the order they first appear in the definitions in use, each with its entries.
fn plan_of(doc: &Document, page: u32) -> Result<Vec<FieldPlan>, Problem> {
    let hosts = definition::hosts_on(doc, page, None)?;
    let mut used: HashSet<String> = HashSet::new();
    let mut wanted: Vec<FieldPlan> = Vec::new();
    let mut entries = 0_usize;
    for host in &hosts {
        if host.definition.is_empty() || !used.insert(host.definition.to_lowercase()) {
            continue;
        }
        let Some(held) = definition::find(doc, &host.definition) else { continue };
        // The Color by Value items come first, then the others in the order of the list: the census read a field of a Color by Value item (Status) before the field of the icon set and the bar made after it.
        let mut items: Vec<&Item> = held.items.iter().collect();
        items.sort_by_key(|item| item.kind != ItemType::ColorByValue);
        for item in items {
            let heading = heading_of(&item.field);
            if heading.is_empty() {
                continue;
            }
            let at = match wanted.iter().position(|f| f.heading.to_lowercase() == heading.to_lowercase()) {
                Some(at) => at,
                None => {
                    if wanted.len() >= MAX_FIELDS {
                        return Err(too_many("field containers", wanted.len() + 1, MAX_FIELDS));
                    }
                    wanted.push(FieldPlan { heading, entries: Vec::new() });
                    wanted.len() - 1
                }
            };
            let more = entries_of(item);
            entries = entries.saturating_add(more.len());
            if entries > MAX_ENTRIES {
                return Err(too_many("entries", entries, MAX_ENTRIES));
            }
            if let Some(field) = wanted.get_mut(at) {
                field.entries.extend(more);
            }
        }
    }
    Ok(wanted)
}

// ---- the layout ---------------------------------------------------------------------------------------------------------------

/// A box in drawing units: the corner at the left and the foot, and the size.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Box4 {
    left: f64,
    bottom: f64,
    width: f64,
    height: f64,
}

impl Box4 {
    fn top(self) -> f64 {
        self.bottom + self.height
    }
}

/// What one field of a legend needs: the width its heading needs, and the width and height of each entry, in drawing units.
#[derive(Clone, Debug, PartialEq)]
struct Need {
    heading: f64,
    entries: Vec<(f64, f64)>,
}

/// Where the parts of one field go.
#[derive(Clone, Debug, PartialEq)]
struct Placed {
    container: Box4,
    inner: Box4,
    entries: Vec<Box4>,
}

/// Where every part of a legend goes.
#[derive(Clone, Debug, PartialEq)]
struct Laid {
    outer: Box4,
    fields: Vec<Placed>,
}

/// The size in drawing units of the room a field's container needs: its width and its height.
fn natural_of(need: &Need, k: f64) -> (f64, f64) {
    let (margin, band, spacing) = (MARGIN * k, BAND * k, SPACING * k);
    let widest = need.entries.iter().map(|e| e.0).fold(0.0_f64, f64::max);
    let gaps = f64::from(u32::try_from(need.entries.len().saturating_sub(1)).unwrap_or(u32::MAX));
    let stacked = need.entries.iter().map(|e| e.1).sum::<f64>() + spacing * gaps;
    let list_width = widest.max(need.heading - 2.0 * margin).max(MIN_LIST * k);
    let list_height = if need.entries.is_empty() { EMPTY_LIST * k } else { stacked };
    (list_width + 2.0 * margin, band + 2.0 * margin + list_height)
}

/// The boxes of a legend whose top left corner is (`left`, `top`) on a page of `k` drawing units to the paper inch.
fn lay_out(direction: Direction, needs: &[Need], (left, top): (f64, f64), k: f64) -> Laid {
    let (margin, band, spacing) = (MARGIN * k, BAND * k, SPACING * k);
    let natural: Vec<(f64, f64)> = needs.iter().map(|need| natural_of(need, k)).collect();
    let widest = natural.iter().map(|n| n.0).fold(0.0_f64, f64::max);
    let tallest = natural.iter().map(|n| n.1).fold(0.0_f64, f64::max);
    // The outer list's own heading, its title, is a band at its top; the containers lie under it.
    let (mut x, mut y) = (left, top - band);
    let mut placed = Vec::with_capacity(needs.len());
    for (need, (w, h)) in needs.iter().zip(&natural) {
        let (width, height) = match direction {
            Direction::Horizontal => (*w, tallest),
            Direction::Vertical => (widest, *h),
        };
        let container = Box4 { left: x, bottom: y - height, width, height };
        match direction {
            Direction::Horizontal => x += width,
            Direction::Vertical => y -= height,
        }
        let inner = Box4 {
            left: container.left + margin,
            bottom: container.bottom + margin,
            width: (width - 2.0 * margin).max(0.0),
            height: (height - band - 2.0 * margin).max(0.0),
        };
        let mut at = inner.top();
        let entries = need
            .entries
            .iter()
            .map(|(_, high)| {
                let entry = Box4 { left: inner.left, bottom: at - high, width: inner.width, height: *high };
                at -= high + spacing;
                entry
            })
            .collect();
        placed.push(Placed { container, inner, entries });
    }
    let outer = match direction {
        Direction::Horizontal => Box4 { left, bottom: top - band - tallest, width: x - left, height: tallest + band },
        Direction::Vertical => Box4 { left, bottom: y, width: widest, height: top - y },
    };
    Laid { outer, fields: placed }
}

/// The number of characters of a text, as a number.
fn letters(text: &str) -> f64 {
    f64::from(u32::try_from(text.chars().count()).unwrap_or(u32::MAX))
}

/// The width an entry needs for its words: the stencil's own when that is more.
fn entry_width(entry: &EntryPlan, natural: f64, k: f64) -> f64 {
    let words = letters(&entry.label) * LABEL_LETTER * k + LABEL_PAD * k;
    let whole = if entry.mark == Mark::Text { words } else { words / (1.0 - MARK_SHARE) };
    natural.max(whole)
}

/// The width a heading needs.
fn heading_width(heading: &str, k: f64) -> f64 {
    letters(heading) * HEADING_LETTER * k + HEADING_PAD * k
}

/// Where the legend goes: its top left corner, to the right of everything the page holds and as high as that, in drawing units.
fn anchor_of(doc: &Document, page: u32, k: f64) -> (f64, f64) {
    let Some(held) = doc.page(page) else { return (0.0, 0.0) };
    let reader = Reader::new(doc);
    let (mut right, mut top) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    let mut reach = |at: &ShapeRef| {
        for (x, y) in reader.corners(at) {
            if x.is_finite() {
                right = right.max(x);
            }
            if y.is_finite() {
                top = top.max(y);
            }
        }
    };
    for (n, shape) in held.shapes.iter().enumerate().take(LOOK_AT) {
        let Ok(n) = u32::try_from(n) else { break };
        let at = ShapeRef::top(Owner::Page(page), n);
        reach(&at);
        // The members of a shape that shows a data graphic stand outside its box.
        for m in (0..shape.children.len()).take(LOOK_INTO) {
            if let Ok(m) = u32::try_from(m) {
                reach(&at.child(m));
            }
        }
    }
    if right.is_finite() && top.is_finite() { (right + SIDE_GAP * k, top) } else { (0.0, 0.0) }
}

// ---- making the parts ---------------------------------------------------------------------------------------------------------

/// A part dropped: its `ID` and its size in drawing units.
#[derive(Clone, Copy, Debug)]
struct Part {
    id: u32,
    size: (f64, f64),
}

/// The parts of one field.
struct FieldParts {
    container: Part,
    inner: Part,
    entries: Vec<Part>,
}

/// The parts of a legend, in the order they were dropped (the order they are drawn in).
struct Parts {
    outer: Part,
    fields: Vec<FieldParts>,
}

impl Parts {
    /// Every shape the legend is made of.
    fn ids(&self) -> Vec<u32> {
        let mut ids = vec![self.outer.id];
        for field in &self.fields {
            ids.push(field.container.id);
            ids.push(field.inner.id);
            ids.extend(field.entries.iter().map(|e| e.id));
        }
        ids
    }
}

fn gone() -> Problem {
    Problem::failed("a part of the legend went away")
}

/// Drops the part `master` of the legend stencil on the page; it stands where the layout puts it afterwards.
fn drop_part(doc: &mut Document, page: u32, master: &str, above: u32) -> Result<Part, Problem> {
    let spec = crate::stencil::find_master(master)
        .filter(|m| m.id == master)
        .ok_or_else(|| Problem::failed(format!("the legend part `{master}` is not built")))?;
    let info = drop_shape_from(doc, page, spec, (0.0, 0.0), above, Follow::Page, None)?;
    let frame = shape_frame(doc, page, info.id).ok_or_else(gone)?;
    Ok(Part { id: info.id, size: (frame.width, frame.height) })
}

/// Drops every part of the legend: the outer list, then for each field its container, its inner list and its entries, so that the later ones are drawn over the earlier.
fn drop_parts(doc: &mut Document, page: u32, wanted: &[FieldPlan], above: u32) -> Result<Parts, Problem> {
    let outer = drop_part(doc, page, OUTER_LIST, above)?;
    let mut fields = Vec::with_capacity(wanted.len());
    for field in wanted {
        let container = drop_part(doc, page, FIELD_CONTAINER, above)?;
        let inner = drop_part(doc, page, INNER_LIST, above)?;
        let mut entries = Vec::with_capacity(field.entries.len());
        for entry in &field.entries {
            entries.push(drop_part(doc, page, entry.mark.master(), above)?);
        }
        fields.push(FieldParts { container, inner, entries });
    }
    Ok(Parts { outer, fields })
}

/// What each field needs, from the sizes the parts were dropped at.
fn needs_of(wanted: &[FieldPlan], parts: &Parts, k: f64) -> Vec<Need> {
    wanted
        .iter()
        .zip(&parts.fields)
        .map(|(field, held)| Need {
            heading: heading_width(&field.heading, k),
            entries: field.entries.iter().zip(&held.entries).map(|(entry, part)| (entry_width(entry, part.size.0, k), part.size.1)).collect(),
        })
        .collect()
}

/// Gives the shape `id` its box.
fn place(doc: &mut Document, page: u32, id: u32, to: Box4) -> Result<(), Problem> {
    crate::draw::shapes::resize_cells(doc, page, id, to.left, to.bottom, to.width, to.height)?;
    Ok(())
}

/// Puts every part in its box, and works the page's formulas out once.
fn write_boxes(doc: &mut Document, page: u32, parts: &Parts, laid: &Laid) -> Result<(), Problem> {
    let before = doc.clone();
    place(doc, page, parts.outer.id, laid.outer)?;
    for (held, at) in parts.fields.iter().zip(&laid.fields) {
        place(doc, page, held.container.id, at.container)?;
        place(doc, page, held.inner.id, at.inner)?;
        for (part, to) in held.entries.iter().zip(&at.entries) {
            place(doc, page, part.id, *to)?;
        }
    }
    settle(doc, &before, page, &parts.ids(), &[])
}

// ---- the words and the colours ------------------------------------------------------------------------------------------------

/// A text cell the way a file holds one: the string as the formula, and the text as the value.
fn text_cell(text: &str) -> Cell {
    Cell::with_formula(&format!("\"{}\"", text.replace('"', "\"\"")), Some(Value::from_text(text))).with_unit("STR")
}

/// A length cell in drawing units.
fn length_cell(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n))).with_unit("IN")
}

fn set_cell(doc: &mut Document, page: u32, path: &[u32], addr: &CellAddr, cell: Cell) -> Result<(), Problem> {
    let shape = shape_mut(doc, page, path).ok_or_else(gone)?;
    shape.counted_sheet().set_cell(addr, cell).map_err(|e| Problem::failed(e.to_string()))?;
    Ok(())
}

fn user_row(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

fn find(doc: &Document, page: u32, id: u32) -> Result<ShapeRef, Problem> {
    page_index::find_shape(doc, page, id).ok_or_else(gone)
}

/// The member of the part at `at` that holds its words: the last.
fn words_of(doc: &Document, at: &ShapeRef) -> Result<ShapeRef, Problem> {
    let held = doc.shape(at).map_or(0, |s| s.children.len());
    let last = u32::try_from(held.saturating_sub(1)).map_err(|_| gone())?;
    Ok(at.child(last))
}

/// Writes `User.msvDGLegendText` of a part and says which member shows it and what it is to show.
fn write_label(doc: &mut Document, page: u32, part: Part, text: &str) -> Result<(ShapeRef, String), Problem> {
    let at = find(doc, page, part.id)?;
    set_cell(doc, page, &at.path, &user_row(LABEL_ROW), text_cell(text))?;
    Ok((words_of(doc, &at)?, text.to_owned()))
}

/// The heading of a container is a band of its own height at its top, whatever the container's: its height is a number and its place a formula of the container's height.
fn fix_heading(doc: &mut Document, page: u32, container: Part, height: f64, k: f64) -> Result<(), Problem> {
    let band = BAND * k;
    let at = find(doc, page, container.id)?;
    let words = words_of(doc, &at)?;
    set_cell(doc, page, &words.path, &CellAddr::direct("Height"), length_cell(band))?;
    let place = Cell::with_formula(
        &format!("Sheet.{}!Height-{}", container.id, number_text(band / 2.0)),
        Some(Value::from_text(&number_text(height - band / 2.0))),
    )
    .with_unit("IN");
    set_cell(doc, page, &words.path, &CellAddr::direct("PinY"), place)
}

/// Gives the swatch of a colour entry the colour of its assignment: the swatch is the first member.
fn paint_swatch(doc: &mut Document, page: u32, part: Part, fill: &str) -> Result<(), Problem> {
    let Some(cell) = paint_cell(doc, page, fill) else { return Ok(()) };
    let at = find(doc, page, part.id)?;
    set_cell(doc, page, &at.child(0).path, &CellAddr::direct("FillForegnd"), cell)
}

/// Writes the words of one field's container and entries, and the colours of its swatches. → each member that shows words, with them.
fn write_field(
    doc: &mut Document,
    page: u32,
    wanted: &FieldPlan,
    held: &FieldParts,
    placed: &Placed,
    k: f64,
) -> Result<Vec<(ShapeRef, String)>, Problem> {
    let mut shown = vec![write_label(doc, page, held.container, &wanted.heading)?];
    fix_heading(doc, page, held.container, placed.container.height, k)?;
    for (entry, part) in wanted.entries.iter().zip(&held.entries) {
        shown.push(write_label(doc, page, *part, &entry.label)?);
        match &entry.mark {
            Mark::Swatch(fill) => paint_swatch(doc, page, *part, fill)?,
            Mark::Bar => {
                let at = find(doc, page, part.id)?;
                set_cell(doc, page, &at.path, &user_row(ROLE_ROW), text_cell(BAR_ROLE))?;
            }
            Mark::Icon | Mark::Text => {}
        }
    }
    Ok(shown)
}

/// What a shape's text shows: what its fields show and its characters.
fn shown_of(shape: &Shape) -> String {
    let Some(text) = shape.text.as_ref() else { return String::new() };
    text.parts
        .iter()
        .filter_map(|part| match part {
            TextPart::Chars(c) => Some(c.to_string()),
            TextPart::Fld { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

/// Makes the members that hold words show them: the fields are worked out again, and a text still not what it is to be is written as it is.
fn show_labels(doc: &mut Document, page: u32, shown: &[(ShapeRef, String)]) -> Result<(), Problem> {
    let refs: Vec<ShapeRef> = shown.iter().map(|(at, _)| at.clone()).collect();
    fields::refresh_shapes(doc, page, &refs);
    for (at, label) in shown {
        let Some(member) = doc.shape(at) else { continue };
        if shown_of(member) == *label {
            continue;
        }
        let Some(text) = member.text.clone() else { continue };
        let parts: Vec<TextPart> = text
            .parts
            .iter()
            .map(|part| match part {
                TextPart::Fld { ix, .. } => TextPart::Fld { ix: *ix, text: Arc::from(label.as_str()) },
                other => other.clone(),
            })
            .collect();
        let written = shape_mut(doc, page, &at.path).ok_or_else(gone)?;
        written.text = Some(Arc::new(Text { parts, ..(*text).clone() }));
    }
    Ok(())
}

// ---- the structure ------------------------------------------------------------------------------------------------------------

/// Makes the outer list hold the containers, each container its inner list, each inner list its entries.
fn tie_parts(doc: &mut Document, page: u32, parts: &Parts) -> Result<(), Problem> {
    let containers: Vec<u32> = parts.fields.iter().map(|f| f.container.id).collect();
    container::fill_plain_list(doc, page, parts.outer.id, &containers)?;
    for held in &parts.fields {
        container::tie_member(doc, page, held.container.id, held.inner.id)?;
        let entries: Vec<u32> = held.entries.iter().map(|e| e.id).collect();
        if !entries.is_empty() {
            container::fill_list(doc, page, held.inner.id, &entries)?;
        }
    }
    Ok(())
}

/// What one field of a legend made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MadeField {
    pub heading: String,
    pub container: u32,
    pub list: u32,
    pub entries: Vec<u32>,
}

/// What Insert Legend made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Made {
    /// The outer list.
    pub legend: u32,
    pub fields: Vec<MadeField>,
    /// The highest `ID` on the page after.
    pub highest: u32,
}

/// Insert Legend: the legend of the data graphics the page shows, laid out as `direction` says. `above` is the highest `ID` the session has given on the page, and `follow` whether the new
/// shapes follow the page's theme.
pub(crate) fn insert(doc: &mut Document, page: u32, direction: Direction, above: u32, follow: bool) -> Result<Made, Problem> {
    let wanted = plan_of(doc, page)?;
    if wanted.is_empty() {
        return Err(Problem::failed(
            "the page shows no data graphic, so there is nothing for a legend to show: give shapes a data graphic first (Data, Data Graphics, or data_graphic.apply)",
        ));
    }
    let k = units_per_inch(doc, page);
    let anchor = anchor_of(doc, page, k);
    let parts = drop_parts(doc, page, &wanted, above)?;
    let laid = lay_out(direction, &needs_of(&wanted, &parts, k), anchor, k);
    write_boxes(doc, page, &parts, &laid)?;
    let ids = parts.ids();
    let refs: Vec<ShapeRef> = ids.iter().filter_map(|id| page_index::find_shape(doc, page, *id)).collect();
    layers::join_active_at(doc, page, &refs)?;
    crate::theme::new_shapes(doc, page, &ids, follow)?;
    let outer = find(doc, page, parts.outer.id)?;
    set_cell(doc, page, &outer.path, &user_row(DIRECTION_ROW), Cell::constant(Value::from_text(direction.list_direction())))?;
    let before = doc.clone();
    let mut shown = vec![write_label(doc, page, parts.outer, TITLE)?];
    fix_heading(doc, page, parts.outer, laid.outer.height, k)?;
    for ((field, held), placed) in wanted.iter().zip(&parts.fields).zip(&laid.fields) {
        shown.extend(write_field(doc, page, field, held, placed, k)?);
    }
    // What reads a cell the words and the headings wrote (the local pin of a heading, the fields) is worked out once.
    settle(doc, &before, page, &ids, &[])?;
    show_labels(doc, page, &shown)?;
    tie_parts(doc, page, &parts)?;
    fit_page(doc, page, &[parts.outer.id])?;
    let highest = page_stats(doc, page).map_or(0, |(highest, _)| highest);
    let fields = wanted
        .iter()
        .zip(&parts.fields)
        .map(|(field, held)| MadeField {
            heading: field.heading.clone(),
            container: held.container.id,
            list: held.inner.id,
            entries: held.entries.iter().map(|e| e.id).collect(),
        })
        .collect();
    Ok(Made { legend: parts.outer.id, fields, highest })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use crate::draw::data_graphic::definition::{Assignment, OperandKind, Operator};

    fn operand(text: &str) -> Option<Operand> {
        Some(Operand { kind: OperandKind::Value, text: text.to_owned() })
    }

    fn rule(operator: Operator, first: Option<Operand>, second: Option<Operand>) -> Rule {
        Rule { operator, first, second }
    }

    #[test]
    fn a_rule_is_said_by_its_operator_and_its_operands() {
        assert_eq!(rule_label(&rule(Operator::GreaterThan, operand("50"), None)), "greater than 50");
        assert_eq!(rule_label(&rule(Operator::Between, operand("10"), operand("20"))), "between 10 and 20");
        assert_eq!(rule_label(&rule(Operator::NotBetween, operand(" 1 "), operand("2"))), "not between 1 and 2");
        // A rule with an operand missing says its operator and what it has.
        assert_eq!(rule_label(&rule(Operator::Between, operand("10"), None)), "between 10");
        assert_eq!(rule_label(&rule(Operator::Equals, None, None)), "equals");
    }

    #[test]
    fn an_assignment_is_said_by_its_value_or_its_range_as_typed() {
        assert_eq!(matches_label(&Matches::Value(" On ".to_owned())), "On");
        assert_eq!(matches_label(&Matches::Range { from: "75".to_owned(), to: "100".to_owned() }), "75 to 100");
        // A reversed range is said as it was typed.
        assert_eq!(matches_label(&Matches::Range { from: "100".to_owned(), to: "75".to_owned() }), "100 to 75");
    }

    #[test]
    fn a_data_bar_gives_a_sample_and_the_other_types_give_theirs() {
        let bar = Item::new(ItemType::DataBar, "{Progress}");
        assert_eq!(entries_of(&bar), [EntryPlan { mark: Mark::Bar, label: "75".to_owned() }], "a data bar gives a sample that reads 75");
        let text = Item::new(ItemType::Text, "{Status}");
        assert_eq!(entries_of(&text), [EntryPlan { mark: Mark::Text, label: "Text callout".to_owned() }]);
        let mut colours = Item::new(ItemType::ColorByValue, "{Status}");
        colours.assignments = vec![Assignment { matches: Matches::Value("On".to_owned()), fill: "#00aa00".to_owned(), text_color: None }];
        assert_eq!(entries_of(&colours), [EntryPlan { mark: Mark::Swatch("#00aa00".to_owned()), label: "On".to_owned() }]);
        let mut icons = Item::new(ItemType::IconSet, "{Progress}");
        icons.rules = vec![Rule::default(); 5];
        assert!(entries_of(&icons).is_empty(), "five unused rules give no entry");
        icons.rules[1] = rule(Operator::LessThan, operand("5"), None);
        assert_eq!(entries_of(&icons), [EntryPlan { mark: Mark::Icon, label: "less than 5".to_owned() }]);
    }

    fn need(heading: f64, entries: &[(f64, f64)]) -> Need {
        Need { heading, entries: entries.to_vec() }
    }

    #[test]
    fn horizontal_puts_the_containers_side_by_side_as_tall_as_the_tallest() {
        let needs = [need(0.5, &[(0.9, 0.2), (0.9, 0.2)]), need(0.5, &[(1.2, 0.2)]), need(0.5, &[])];
        let laid = lay_out(Direction::Horizontal, &needs, (10.0, 8.0), 1.0);
        let boxes: Vec<Box4> = laid.fields.iter().map(|f| f.container).collect();
        // Side by side, touching, with one top and one height.
        assert!((boxes[0].left - 10.0).abs() < 1.0e-9);
        for pair in boxes.windows(2) {
            assert!((pair[1].left - (pair[0].left + pair[0].width)).abs() < 1.0e-9, "{pair:?}");
        }
        assert!(boxes.iter().all(|b| (b.top() - (8.0 - BAND)).abs() < 1.0e-9 && (b.height - boxes[0].height).abs() < 1.0e-9), "under the title band");
        // The outer list is the box of the containers and its title band.
        assert!((laid.outer.left - 10.0).abs() < 1.0e-9 && (laid.outer.top() - 8.0).abs() < 1.0e-9);
        let last = boxes[2];
        assert!((laid.outer.left + laid.outer.width - (last.left + last.width)).abs() < 1.0e-9);
        assert!((laid.outer.height - boxes[0].height - BAND).abs() < 1.0e-9);
    }

    #[test]
    fn vertical_puts_the_containers_one_under_the_next_as_wide_as_the_widest() {
        let needs = [need(0.5, &[(0.9, 0.2), (0.9, 0.2)]), need(0.5, &[(1.2, 0.2)])];
        let laid = lay_out(Direction::Vertical, &needs, (10.0, 8.0), 1.0);
        let boxes: Vec<Box4> = laid.fields.iter().map(|f| f.container).collect();
        assert!((boxes[0].top() - (8.0 - BAND)).abs() < 1.0e-9, "under the title band");
        assert!((boxes[1].top() - boxes[0].bottom).abs() < 1.0e-9, "touching, one under the next");
        assert!(boxes.iter().all(|b| (b.left - 10.0).abs() < 1.0e-9 && (b.width - boxes[0].width).abs() < 1.0e-9));
        assert!((laid.outer.bottom - boxes[1].bottom).abs() < 1.0e-9 && (laid.outer.width - boxes[0].width).abs() < 1.0e-9);
    }

    #[test]
    fn the_entries_lie_one_under_the_next_in_the_inner_list_and_the_list_inside_the_container() {
        let needs = [need(0.5, &[(0.9, 0.2), (0.9, 0.3), (0.9, 0.2)])];
        let laid = lay_out(Direction::Vertical, &needs, (0.0, 5.0), 2.0);
        let field = &laid.fields[0];
        let (c, i) = (field.container, field.inner);
        // The list is inside the container, under the heading band and the margin.
        assert!(i.left > c.left && i.left + i.width < c.left + c.width && i.bottom > c.bottom && i.top() < c.top());
        assert!((c.top() - i.top() - (MARGIN + BAND) * 2.0).abs() < 1.0e-9, "the band and one margin over the list");
        // The first entry is at the top of the list, each next one under it by the spacing, and each as wide as the list.
        assert!((field.entries[0].top() - i.top()).abs() < 1.0e-9);
        for pair in field.entries.windows(2) {
            assert!((pair[0].bottom - pair[1].top() - SPACING * 2.0).abs() < 1.0e-9, "{pair:?}");
        }
        assert!(field.entries.iter().all(|e| (e.left - i.left).abs() < 1.0e-9 && (e.width - i.width).abs() < 1.0e-9));
        assert!(field.entries.last().is_some_and(|e| e.bottom >= i.bottom - 1.0e-9));
    }

    #[test]
    fn a_field_with_no_entry_keeps_a_small_empty_list() {
        let laid = lay_out(Direction::Horizontal, &[need(0.2, &[])], (0.0, 1.0), 1.0);
        let field = &laid.fields[0];
        assert!(field.entries.is_empty());
        assert!(field.inner.height >= EMPTY_LIST - 1.0e-9 && field.inner.width >= MIN_LIST - 1.0e-9);
    }

    #[test]
    fn a_label_longer_than_the_stencil_entry_makes_the_entry_wider_and_a_short_one_does_not() {
        let long = EntryPlan { mark: Mark::Icon, label: "greater than or equal to 1,000,000".to_owned() };
        let short = EntryPlan { mark: Mark::Icon, label: "On".to_owned() };
        assert!(entry_width(&long, 0.7, 1.0) > 0.7);
        assert!((entry_width(&short, 0.7, 1.0) - 0.7).abs() < 1.0e-9);
        assert!(entry_width(&long, 0.7, 2.0) > entry_width(&long, 0.7, 1.0), "a page at a scale takes more drawing units");
    }

    #[test]
    fn the_parts_are_in_the_legend_stencil() {
        for id in [OUTER_LIST, FIELD_CONTAINER, INNER_LIST, SWATCH_ITEM, ICON_ITEM, TEXT_ITEM] {
            assert!(crate::stencil::find_master(id).is_some_and(|m| m.id == id), "{id}");
        }
    }
}

#[cfg(kani)]
mod kani_proofs {
    //! The room a field of a legend needs.
    //!
    //! * `natural_of`: the room of a field's container is finite, holds the narrowest list and its margins, the heading band and the margins, and each entry with the margins
    //!   round it; a field of no entry gets the empty list. The sizes are whole sixty-fourths of an inch picked from short lists by a symbolic index, at 1, 96 and 25.4
    //!   drawing units to the inch, and a field has 0 to 3 entries.
    //!
    //! Out of reach: `lay_out`. Its harnesses, one for each direction, each number of drawing units to the inch (1 and 96) and each axis, over two fields
    //! of 0 to 2 entries of picked sizes, ran CBMC out of memory (20 GB) in its propositional reduction, and so did their one smaller retry (1 or 2 entries of two sizes,
    //! one place for the corner); they are in commit 93c45bcc2. An exact model of the sums in binary64 finds that two edges that meet, worked out by different sums, can
    //! differ by a few units in the last place, as the band (0.295 in) and the spacing (1.5 mm) are not sums of powers of two (a finding).
    //!
    //! By reading: `entry_width` is never below `natural` (`natural.max(whole)`, and `max` gives `natural` when `whole` is NaN); `clean` turns every control character into
    //! a space and keeps at most [`MAX_LABEL_CHARS`] characters (`take`).
    use super::*;

    /// Widths and heights of an entry and widths of a heading, in inches.
    const WIDTHS: [f64; 3] = [0.0, 0.703_125, 3.015_625];
    const HEIGHTS: [f64; 3] = [0.0, 0.203_125, 1.015_625];
    const HEADINGS: [f64; 2] = [0.0, 2.375];

    /// One length of `list`, in inches, made drawing units at `k` to the inch, picked by a symbolic index.
    fn pick<const N: usize>(list: [f64; N], k: f64) -> f64 {
        let mut units = list;
        for length in &mut units {
            *length *= k;
        }
        let at: usize = kani::any();
        kani::assume(at < N);
        units[at]
    }

    /// `least` to `most` (at most 3) entries, each of the size `size` gives.
    fn entries(least: u8, most: u8, size: impl Fn() -> (f64, f64)) -> Vec<(f64, f64)> {
        let count: u8 = kani::any();
        kani::assume((least <= count) & (count <= most));
        let (a, b, c) = (size(), size(), size());
        match count {
            0 => Vec::new(),
            1 => vec![a],
            2 => vec![a, b],
            _ => vec![a, b, c],
        }
    }

    macro_rules! natural_room {
        ($name:ident, $k:expr, $most:literal) => {
            /// `natural_of` for a field of a picked heading and up to the given number of entries of picked sizes, at the given drawing units to the inch: the room is
            /// finite, at least as wide as the narrowest list and its margins, at least as high as the band and the margins, as wide as each entry and its margins, as
            /// high as each entry with the band and the margins, and for no entry as high as the empty list with the band and the margins.
            #[kani::proof]
            #[kani::unwind(5)]
            fn $name() {
                let k: f64 = $k;
                let need = Need { heading: pick(HEADINGS, k), entries: entries(0, $most, || (pick(WIDTHS, k), pick(HEIGHTS, k))) };
                let (width, height) = natural_of(&need, k);
                let (margin, band) = (MARGIN * k, BAND * k);
                assert!(width.is_finite() & height.is_finite(), "a finite room");
                assert!(width >= MIN_LIST * k + 2.0 * margin, "the narrowest list and its margins");
                assert!(height >= band + 2.0 * margin, "the band and the margins");
                for (wide, high) in &need.entries {
                    assert!(width >= wide + 2.0 * margin, "an entry and its margins across");
                    assert!(height >= band + 2.0 * margin + high, "an entry, the band and the margins up and down");
                }
                if need.entries.is_empty() {
                    assert!(height == band + 2.0 * margin + EMPTY_LIST * k, "the empty list, the band and the margins");
                }
                kani::cover!(need.entries.len() == $most, "the most entries");
                kani::cover!(need.entries.is_empty(), "no entry");
                kani::cover!(need.heading - 2.0 * margin > MIN_LIST * k, "a heading wider than the narrowest list");
                kani::cover!(need.entries.iter().any(|e| e.0 > MIN_LIST * k), "an entry wider than the narrowest list");
            }
        };
    }

    natural_room!(a_fields_room_holds_its_narrowest_list_band_and_entries_at_1, 1.0, 3);
    natural_room!(a_fields_room_holds_its_narrowest_list_band_and_entries_at_96, 96.0, 3);
    natural_room!(a_fields_room_holds_its_narrowest_list_band_and_entries_at_25_4, 25.4, 3);
}
