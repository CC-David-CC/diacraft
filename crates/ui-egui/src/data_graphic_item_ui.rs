//! **Edit Item**: the settings of one item of a data graphic
//! definition. The window command is `window.dataGraphicItem {name, index?, close?}`: Data, Data Graphics, Configure opens it on an item, and Edit Data Graphic's New Item and Edit Item.
//! The window is thin: it reads the definition and the Shape Data of the page on view, keeps a draft, and OK sends one `data_graphic.item`.
//!
//! **What it shows**, top to bottom. **Display**: **Data field**, **Displayed as** (Text, Data Bar, Icon Set, Color by Value) and the type's own controls. Text and Data Bar have **Style** and
//! a **Details** list whose values are changed in place. Icon Set has **Style** and the **Rules for showing each icon**, as many as the set uses (five, but three for Icon set 1 and two for
//! Icon set 2 and 4), each with the icon, an **Operator** list and one or two **Value** lists. Color by Value has **Coloring method** and **Color assignments** with **Insert** and
//! **Delete**. **Position**: **Use default position**, **Horizontal** and **Vertical**. Then **Help**, **OK** and **Cancel**. The title is Edit Item for an item and New Item for a new one.
//!
//! **Changing Displayed as** swaps the controls and keeps one draft for each type, so each keeps its own style, details, rules, colours and position.
//! **Data field** is quiet when the dialog edits an item, and live for a new one. Its last entry, **More Fields...**, opens the Field dialog (`insert_field.rs`)
//! over this one: OK there gives the item the field and leaves Displayed as as it was. **Use default position** greys both lists and shows the definition's default in them; Color by
//! Value has no position, so all three are quiet. A reversed range is kept as typed, with no message. Cancel and Escape send nothing; a command's refusal is said
//! in the dialog, which stays.
//!
//! **The styles that are built** are offered: the 24 Text styles of the reference and Sail Tag; the thirteen data bar styles and DiaCraft's four number designs; the
//! eighteen icon sets. A style an item has that is not one of them is offered too, so that opening the dialog changes nothing. The Details show what the engine says a data bar's values show
//! (`[Default]` for a label that takes the field's name), and Field 2 to Field 5 of a style that draws several values are lists of the page's fields and \[Not used\]. The Details of a Text
//! item show `[Default]` for a label that takes its field's name.
//!
//! **Rules of DiaCraft's own**, where the specification leaves the reference unread:
//!
//! * A new row of unique values takes the next of the colours the reference offers, each the THEME of an RGB colour as its file holds it: the hue steps 45 degrees round the wheel for eight rows, the next eight take the half steps between, the next sixteen the quarter steps, and so on; a new
//!   row of ranges takes the fill of the shape the dialog opened over, then that fill mixed with white by a third, two thirds and all of it; a row Insert adds to ranges is 0 to 0 and white.
//! * The data fields listed are the Shape Data fields of the page's shapes that are not hidden, by label, in the order the shapes of the page hold them, and More Fields...
//!   after them; a field is a number field when it holds a number or a currency. An item that reads a formula, which `data_graphic.item` takes, shows the formula there.
//! * The details with known choices (Show Value, Label Position, Value Position, Border Type, Fill Type, Callout Offset, Horizontal Offset and Vertical Offset), as the
//!   engine's tables of a style give them, and Field 2 to Field 5, are lists in place; every other value is an edit box. A style chosen starts with its own details, and a value
//!   changed from the default of the style before carries over to a detail of the same name.
//! * The Value list of a rule holds the operand's value as it is (when it has one), Enter a value, Enter a date..., Enter an expression and More Fields... (the fields of
//!   the page). A date is written `YYYY-MM-DD` from a small calendar.
//! * A new Color by Value item on a field has one row for each distinct value the page's shapes hold in it, in ascending order (numbers by value, other values alphabetically, letter case
//!   not told apart); a range of values fills four equal parts of the span from 0, or from the smallest value where that is below 0, to the largest value of the field, each end rounded away from 0 to its
//!   first significant digit and worked out in decimal digits (`data_graphic_ranges.rs`; 0 to 100 where the field holds no number but 0), the highest first, with no fill: the swatch of such a row is the
//!   drawing theme's fill colour mixed with white by the row's place. **On a number field the dialog makes both tables at once**, the unique-value rows and those four ranges, whichever method it
//!   starts with: the rows of the method left stay with the item as its other table, and changing the method swaps them. Insert puts a row after the row last used (after the first with none) and makes
//!   it the active row, and Delete takes out that row.
//! * Escape closes an edit box or the calendar that is open before it closes the dialog.
//! * A new item of a number field starts as a Data Bar and of any other field as Text.
//! * A census reading: OK on an Icon Set item none of whose rules is defined, that is, has an operator other than Not Used and a value, says `At least one rule must
//!   be defined.` in the dialog, which stays open, and sends nothing. One rule with a value is enough (equals 21). A rule past the set's rules is not looked at.

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use diacraft_engine::doc::{Document, Shape};
use diacraft_engine::draw::data_graphic::definition::{
    self, Assignment, ColoringMethod, Horizontal, Item, ItemType, MAX_ASSIGNMENTS, MAX_ITEMS, MAX_VALUE_CHARS, Matches, Operand, OperandKind,
    Operator, Position, RULES, Rule, Vertical, default_details, initial_rules, rule_rows,
};
use diacraft_engine::draw::data_graphic::{bar_styles, offered_fill, own_icon_page, shown_fill, text_styles};
use diacraft_engine::draw::shapedata::{self, Kind};
use diacraft_engine::formatting::Rgb;
use diacraft_engine::{EngineError, Result, Session, shown};
use diacraft_render::{Renderer, View, page_paper_size};
use egui::{
    Align2, ColorImage, Context, CornerRadius, Id, Key, Modifiers, Rect, RichText, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui,
    pos2, vec2,
};
use jiff::ToSpan;
use jiff::civil::Date;
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::ribbon::controls::Cx;
use crate::ribbon::palette::{PaletteView, WIDTH as PALETTE_WIDTH, WordChoice, colour_of_word, word_chooser};
use crate::theme::{self, Tokens, size};
use crate::widgets::{self, paint_button_bg};

const ID: &str = "window.dataGraphicItem";

/// Counts the openings, so that each has a card of its own.
static OPENINGS: AtomicU64 = AtomicU64::new(0);

/// The most shapes of the page whose Shape Data is read for the lists, and the most fields listed.
const MAX_SHAPES_READ: usize = 2_000;
const MAX_FIELDS_LISTED: usize = 256;

/// The drawing theme's fill colour when the calculation cannot say: the colour of THEMEVAL("FillColor") with no theme.
const THEME_FILL: Rgb = Rgb(0x96, 0xaf, 0xcf);

/// The width of a row's caption, and the height of a row.
pub(crate) const CAPTION_W: f32 = 112.0;
pub(crate) const ROW_H: f32 = 22.0;
/// The side of the picture of a rule's icon, in points.
const ICON: f32 = 22.0;

/// A control the frame drew: its element name, where it is and whether it can be used.
pub(crate) type Seen = Vec<(String, Rect, bool)>;

/// A data field the shapes of the page hold.
#[derive(Clone, Debug)]
pub(crate) struct PageField {
    pub(crate) label: String,
    /// Whether it holds a number: the first shape that has the field says so.
    pub(crate) numeric: bool,
    /// The distinct values the shapes hold in it, in the order they are met.
    pub(crate) values: Vec<String>,
}

/// The data fields of the shapes of `page`, in the order they are met: the shapes in document order, a group before its members, each with its fields in the order the Shape Data window
/// lists them. At most [`MAX_SHAPES_READ`] shapes are read.
pub(crate) fn page_fields(doc: &Document, page: u32) -> Vec<PageField> {
    let Some(top) = doc.page(page).map(|p| &p.shapes) else { return Vec::new() };
    let mut out = Vec::new();
    // The shapes still to read, the next last.
    let mut stack: Vec<&Shape> = top.iter().take(MAX_SHAPES_READ).map(|s| &**s).collect();
    stack.reverse();
    for _ in 0..MAX_SHAPES_READ {
        let Some(shape) = stack.pop() else { break };
        add_fields(&mut out, doc, page, shape.id);
        let from = stack.len();
        stack.extend(shape.children.iter().take(MAX_SHAPES_READ.saturating_sub(from)).map(|c| &**c));
        if let Some(members) = stack.get_mut(from..) {
            members.reverse();
        }
    }
    out
}

/// Adds the fields shape `id` has to `out`: a new label is added, and a value not held yet.
fn add_fields(out: &mut Vec<PageField>, doc: &Document, page: u32, id: u32) {
    let Ok(listed) = shapedata::read_fields(doc, page, id) else { return };
    for field in listed.fields.iter().filter(|f| !f.invisible) {
        let label = if field.label.trim().is_empty() { &field.row } else { &field.label };
        // A label with a brace cannot be written as a field in braces.
        if label.contains(['{', '}']) {
            continue;
        }
        let at = match out.iter().position(|f| f.label == *label) {
            Some(at) => at,
            None if out.len() < MAX_FIELDS_LISTED => {
                let numeric = field.known && matches!(field.kind, Kind::Number | Kind::Currency);
                out.push(PageField { label: label.clone(), numeric, values: Vec::new() });
                out.len() - 1
            }
            None => continue,
        };
        let Some(entry) = out.get_mut(at) else { continue };
        // A number is compared as it is held; any other value as it is shown (a truth shows TRUE or FALSE).
        let value = if entry.numeric { &field.value } else { &field.shown };
        if !value.is_empty() && entry.values.len() < MAX_ASSIGNMENTS && !entry.values.contains(value) {
            entry.values.push(value.chars().take(MAX_VALUE_CHARS).collect());
        }
    }
}

/// The draft of one type.
#[derive(Clone, Debug)]
struct Draft {
    /// The item; a Color by Value item holds the rows of the coloring method that is not shown as its other table, so that choosing that method again shows them.
    item: Item,
}

/// What is being changed in place.
#[derive(Clone, Debug)]
enum Editing {
    /// A value of Details.
    Detail { at: usize, before: String },
    /// The value or expression of an operand of a rule.
    Operand { rule: usize, which: usize, before: Option<Operand> },
    /// The field an operand compares with, being chosen.
    OperandField { rule: usize, which: usize },
    /// The calendar of an operand, on the month that starts at `month`.
    Date { rule: usize, which: usize, month: Date },
}

/// The pictures of the icons of the sets, made as they are first drawn, by style and number (1 to 5).
#[derive(Clone, Default)]
struct Icons(HashMap<(String, usize), Option<TextureHandle>>);

impl fmt::Debug for Icons {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Icons").field(&self.0.len()).finish()
    }
}

/// The Edit Item dialog while it is open.
#[derive(Clone, Debug)]
pub struct DataGraphicItemDialog {
    /// Which opening this is. egui keeps the size and the scroll of a card by its id: with one id for each opening, the card is sized for what it holds and starts at its top.
    opening: u64,
    /// The definition the item is in, as the drawing spells it.
    name: String,
    /// The page the dialog was opened on, and the shape selected there then, whose rows More Fields... lists.
    page: u32,
    shape: Option<u32>,
    /// The item's number, from 1; `None` while it is a new item.
    index: Option<usize>,
    /// The definition's default position, which Use default position shows.
    default: Position,
    /// A Shape Data label in braces, or a formula; empty while none is chosen.
    field: String,
    fields: Arc<Vec<PageField>>,
    /// The type shown.
    kind: ItemType,
    /// One draft for each type, in the order of [`ItemType::ALL`].
    drafts: Vec<Draft>,
    /// The row of Color assignments last used: what Delete takes out and Insert follows.
    row: Option<usize>,
    editing: Option<Editing>,
    /// The edit box that opens takes the keyboard in the next frame.
    focus: bool,
    /// The day it is, where the calendar starts.
    today: Date,
    /// What a range row with no fill shows, for the first, second, third and later rows: the drawing theme's fill colour mixed with white.
    open_fills: [Option<Rgb>; 4],
    icons: Icons,
    /// What the engine said when OK failed.
    error: Option<String>,
    /// Whether the dialog changes an item of the draft that Edit Data Graphic holds, and not one of the drawing's own definition: OK gives the item to that dialog and sends nothing.
    for_draft: bool,
}

/// A field written in braces, as an item holds a Shape Data label.
pub(crate) fn braced(label: &str) -> String {
    format!("{{{label}}}")
}

/// The label of a field written in braces.
pub(crate) fn label_in(field: &str) -> Option<&str> {
    field.strip_prefix('{')?.strip_suffix('}')
}

/// What the dialog shows for a field: the label of one in braces, a formula as it is.
pub(crate) fn field_caption(field: &str) -> &str {
    label_in(field).unwrap_or(field)
}

/// The name of an element made of words: `Traffic signal 1` is `traffic-signal-1`.
fn slug(words: &str) -> String {
    words.to_ascii_lowercase().replace(' ', "-")
}

/// The place of a type among [`ItemType::ALL`].
fn place_of(kind: ItemType) -> usize {
    ItemType::ALL.iter().position(|k| *k == kind).unwrap_or(0)
}

/// Whether the styles of a type are built: every style of Text, Data Bar and Icon Set draws, and Color by Value has none to choose.
fn is_built(kind: ItemType) -> bool {
    kind != ItemType::ColorByValue
}

/// The styles offered for a type: the ones that are built, and `held` where it is another.
fn offered_styles(kind: ItemType, held: &str) -> Vec<&str> {
    let mut out: Vec<&str> = if is_built(kind) { kind.styles().to_vec() } else { Vec::new() };
    if !held.is_empty() && !out.contains(&held) {
        out.push(held);
    }
    out
}

/// The details the style `style` starts with, in place of those of the style `before`: a value `old` holds that is not the default of `before` carries over to a detail of the same name.
fn details_for(kind: ItemType, before: &str, style: &str, old: &[(String, String)]) -> Vec<(String, String)> {
    let defaults = default_details(kind, before);
    default_details(kind, style)
        .iter()
        .map(|(name, value)| {
            let changed = |(n, v): &&(String, String)| n == name && !defaults.iter().any(|(d, was)| d == n && was == v);
            let kept = old.iter().find(changed).map(|(_, v)| v.clone());
            ((*name).to_owned(), kept.unwrap_or_else(|| (*value).to_owned()))
        })
        .collect()
}

/// What the Details list shows for the value of the setting `name` of an item of `kind`.
fn detail_shown(kind: ItemType, name: &str, value: &str) -> String {
    match kind {
        ItemType::DataBar if bar_styles::field_number(name).is_some() => field_caption(value).to_owned(),
        ItemType::DataBar => bar_styles::shown_detail(name, value).to_owned(),
        ItemType::Text => text_styles::shown_detail(name, value).to_owned(),
        ItemType::IconSet | ItemType::ColorByValue => value.to_owned(),
    }
}

/// What OK says of an icon set whose rules all compare with nothing.
const NO_RULE: &str = "At least one rule must be defined.";

/// Whether one of the rules an icon set uses is defined: an operator other than Not Used, with its first value.
fn has_a_defined_rule(item: &Item) -> bool {
    item.rules
        .iter()
        .take(rule_rows(&item.style))
        .any(|rule| rule.operator.operands() > 0 && rule.first.as_ref().is_some_and(|value| !value.text.trim().is_empty()))
}

/// The number a value is, where it is one (a finite decimal), for the order of the rows.
fn number_of(value: &str) -> Option<f64> {
    diacraft_calc::parse_decimal(value)
}

/// The values of a field in the order a new Color by Value item lists its rows: ascending, numbers by value before the other values, which stand alphabetically with letter case not told apart
/// (the reference lists Off before On and 21, 42, 63).
fn ascending(mut values: Vec<String>) -> Vec<String> {
    values.sort_by(|a, b| match (number_of(a), number_of(b)) {
        (Some(x), Some(y)) => x.total_cmp(&y).then_with(|| a.cmp(b)),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.to_lowercase().cmp(&b.to_lowercase()).then_with(|| a.cmp(b)),
    });
    values
}

/// The colour `base` mixed with white by a third for each place of a row (0, 1, 2 and then wholly), as a range row with no fill shows when the calculation cannot say.
fn mixed_with_white(base: Rgb, place: usize) -> Rgb {
    let white = f64::from(u8::try_from(place.min(3)).unwrap_or(3)) / 3.0;
    let mix = |c: u8| {
        let c = f64::from(c);
        (c + (255.0 - c) * white).round().clamp(0.0, 255.0) as u8
    };
    Rgb(mix(base.0), mix(base.1), mix(base.2))
}

/// The four ranges a new item of ranges starts with, the highest first: four equal parts of the span from 0, or from the smallest value where that is below 0, to the largest value of the field,
/// each end rounded away from 0 to its first significant digit (21, 42 and 63 give 0 to 70; 5, 12 and 250 give 0 to 300), and 0 to 100 where the field holds no number but 0.
fn new_ranges(values: &[String]) -> Vec<(String, String)> {
    crate::data_graphic_ranges::offered(values)
}

/// A new row of Color assignments, the `n`th of the table: a unique value takes the next colour of the generator, a range has no colour (its swatch is the drawing theme's fill mixed with white).
fn new_row(matches: Matches, n: usize) -> Assignment {
    let fill = match matches {
        Matches::Range { .. } => String::new(),
        Matches::Value(_) => offered_fill(n.saturating_add(1)),
    };
    Assignment { matches, fill, text_color: None }
}

/// The rows of a new unique-value table: one for each of `values`, in ascending order, each the next colour of the generator.
fn unique_rows(values: Vec<String>) -> Vec<Assignment> {
    ascending(values).into_iter().enumerate().map(|(n, v)| new_row(Matches::Value(v), n)).collect()
}

/// The rows of a new table of ranges: the four ranges of `values`, the highest first, with no colour.
fn range_rows(values: &[String]) -> Vec<Assignment> {
    new_ranges(values).into_iter().enumerate().map(|(n, (from, to))| new_row(Matches::Range { from, to }, n)).collect()
}

/// The two tables a new Color by Value item starts with, the unique-value rows and the ranges: on a number field both are made at once, and on any other field the ranges are left out.
fn starting_tables(values: Vec<String>, numeric: bool) -> (Vec<Assignment>, Vec<Assignment>) {
    let ranges = if numeric { range_rows(&values) } else { Vec::new() };
    (unique_rows(values), ranges)
}

/// A new Icon Set item as the dialog offers it: at its own position, Right and Top, with Use default position clear, and the rules its set starts with, each equals with no operand.
fn offered_icon_set(field: &str, tag: &str) -> Item {
    let mut item = Item::new(ItemType::IconSet, field);
    item.use_default_position = false;
    item.position = Position { horizontal: Horizontal::Right, vertical: Vertical::Top };
    tag.clone_into(&mut item.tag);
    item
}

/// The caption of a coloring method.
fn method_caption(method: ColoringMethod) -> &'static str {
    match method {
        ColoringMethod::Unique => "Each color represents a unique value",
        ColoringMethod::Range => "Each color represents a range of values",
    }
}

/// The text of an operand as the Value list shows it.
fn operand_caption(operand: &Operand) -> String {
    match operand.kind {
        OperandKind::Field => field_caption(&operand.text).to_owned(),
        OperandKind::Value | OperandKind::Date | OperandKind::Expression => operand.text.clone(),
    }
}

impl DataGraphicItemDialog {
    /// A dialog on item `held` of the definition `name`, or on a new item, opened on `page` with `shape` selected.
    fn new(
        name: &str,
        held: Option<(usize, Item)>,
        default: Position,
        own: Option<String>,
        fields: Arc<Vec<PageField>>,
        (page, shape): (u32, Option<u32>),
        today: Date,
    ) -> Self {
        let field = match &held {
            Some((_, item)) => item.field.clone(),
            // A new item starts on a field of the shape it was opened over, else on the page's first.
            None => own.or_else(|| fields.first().map(|f| f.label.clone())).map(|label| braced(&label)).unwrap_or_default(),
        };
        let numeric = label_in(&field).is_some_and(|label| fields.iter().any(|f| f.label == label && f.numeric));
        let kind = held.as_ref().map_or(if numeric { ItemType::DataBar } else { ItemType::Text }, |(_, item)| item.kind);
        let tag = held.as_ref().map(|(_, item)| item.tag.clone()).unwrap_or_default();
        let drafts = ItemType::ALL
            .iter()
            .map(|of| {
                let item = match &held {
                    Some((_, item)) if item.kind == *of => item.clone(),
                    _ if *of == ItemType::IconSet => offered_icon_set(&field, &tag),
                    _ => Item { position: default, tag: tag.clone(), ..Item::new(*of, &field) },
                };
                Draft { item }
            })
            .collect();
        let mut dialog = DataGraphicItemDialog {
            opening: OPENINGS.fetch_add(1, Ordering::Relaxed),
            name: name.to_owned(),
            page,
            shape,
            index: held.as_ref().map(|(at, _)| *at),
            default,
            field,
            fields,
            kind,
            drafts,
            row: None,
            editing: None,
            focus: false,
            today,
            open_fills: [None; 4],
            icons: Icons::default(),
            error: None,
            for_draft: false,
        };
        // The rows a Color by Value item holds already are shown as they are.
        if held.is_none_or(|(_, item)| item.kind != ItemType::ColorByValue) {
            dialog.fill_colours();
        }
        dialog
    }

    fn title(&self) -> &'static str {
        if self.index.is_some() { "Edit Item" } else { "New Item" }
    }

    /// Whether the dialog changes an item of the draft Edit Data Graphic holds (and not one of the drawing's definition).
    pub(crate) fn is_for_draft(&self) -> bool {
        self.for_draft
    }

    fn draft(&self) -> Option<&Draft> {
        self.drafts.get(place_of(self.kind))
    }

    fn item_mut(&mut self) -> Option<&mut Item> {
        self.drafts.get_mut(place_of(self.kind)).map(|d| &mut d.item)
    }

    /// The item as OK sends it: the draft of the type shown, on the field chosen.
    fn item(&self) -> Option<Item> {
        let mut item = self.draft()?.item.clone();
        item.field = self.field.clone();
        Some(item)
    }

    /// The field of the page the item reads, where it reads one by its label.
    fn page_field(&self) -> Option<&PageField> {
        let label = label_in(&self.field)?;
        self.fields.iter().find(|f| f.label == label).or_else(|| self.fields.iter().find(|f| f.label.eq_ignore_ascii_case(label)))
    }

    /// The coloring methods offered: a unique value for any field, and a range for a number field, or where the item has it.
    fn methods(&self) -> Vec<ColoringMethod> {
        let held = self.drafts.get(place_of(ItemType::ColorByValue)).map_or(ColoringMethod::Unique, |d| d.item.coloring);
        let numeric = self.page_field().is_some_and(|f| f.numeric);
        if numeric || held == ColoringMethod::Range { vec![ColoringMethod::Unique, ColoringMethod::Range] } else { vec![ColoringMethod::Unique] }
    }

    /// Why OK is quiet.
    fn why(&self) -> Option<&'static str> {
        self.field.trim().is_empty().then_some("Choose a data field.")
    }

    /// Gives the Color by Value draft a row for each value of the field, where it has none, and on a number field the four ranges as its other table.
    fn fill_colours(&mut self) {
        let (values, numeric) = self.page_field().map(|f| (f.values.clone(), f.numeric)).unwrap_or_default();
        let Some(draft) = self.drafts.get_mut(place_of(ItemType::ColorByValue)) else { return };
        if draft.item.assignments.is_empty() && draft.item.coloring == ColoringMethod::Unique {
            let (unique, ranges) = starting_tables(values, numeric);
            draft.item.assignments = unique;
            if draft.item.other_assignments.is_empty() {
                draft.item.other_assignments = ranges;
            }
        }
    }

    /// The item reads `field`, a label in braces or an expression.
    fn set_field(&mut self, field: String) {
        if field != self.field {
            self.field = field;
            self.field_changed();
        }
    }

    /// The field changed: the rows of Color by Value are the values of the field, so they are made again.
    fn field_changed(&mut self) {
        if let Some(draft) = self.drafts.get_mut(place_of(ItemType::ColorByValue)) {
            draft.item.coloring = ColoringMethod::Unique;
            draft.item.assignments.clear();
            draft.item.other_assignments.clear();
        }
        self.row = None;
        self.error = None;
        self.fill_colours();
    }

    fn set_kind(&mut self, kind: ItemType) {
        self.commit_editing();
        self.kind = kind;
        self.row = None;
        self.error = None;
    }

    fn set_style(&mut self, style: &str) {
        self.commit_editing();
        let kind = self.kind;
        if let Some(item) = self.item_mut() {
            item.details = details_for(kind, &item.style, style, &item.details);
            // Rules left as the set before started them give way to those of the new one.
            if kind == ItemType::IconSet && item.rules == initial_rules(&item.style) {
                item.rules = initial_rules(style);
            }
            item.style = style.to_owned();
        }
        self.error = None;
    }

    fn set_method(&mut self, method: ColoringMethod) {
        let values = self.page_field().map(|f| f.values.clone()).unwrap_or_default();
        let Some(draft) = self.drafts.get_mut(place_of(ItemType::ColorByValue)) else { return };
        if draft.item.coloring == method {
            return;
        }
        // The rows of the method left are kept as the item's other table, and the rows of the one chosen come back from it.
        std::mem::swap(&mut draft.item.assignments, &mut draft.item.other_assignments);
        draft.item.coloring = method;
        if draft.item.assignments.is_empty() {
            draft.item.assignments = match method {
                ColoringMethod::Range => range_rows(&values),
                ColoringMethod::Unique => unique_rows(values),
            };
        }
        self.row = None;
        self.error = None;
    }

    /// Insert: a blank row after the row last used, or at the end.
    fn insert_row(&mut self) {
        let after = self.row;
        let Some(item) = self.item_mut() else { return };
        let len = item.assignments.len();
        if len >= MAX_ASSIGNMENTS {
            return;
        }
        // With no row used the new row goes after the first (the census: three Inserts after the editor opened put three rows between the first two); the new row becomes the active one.
        let at = after.map_or(1.min(len), |r| r.saturating_add(1).min(len));
        // A new value takes the next colour of the generator; a new range is 0 to 0 with no colour, which shows white as the fifth row (census part 56: Insert added 0, 0 and 255, 255, 255 at the bottom).
        let row = match item.coloring {
            ColoringMethod::Unique => new_row(Matches::Value(String::new()), len),
            ColoringMethod::Range => new_row(Matches::Range { from: "0".to_owned(), to: "0".to_owned() }, len),
        };
        item.assignments.insert(at, row);
        self.row = Some(at);
        self.error = None;
    }

    /// Delete: the row last used goes.
    fn delete_row(&mut self) {
        let Some(at) = self.row else { return };
        if let Some(item) = self.item_mut()
            && at < item.assignments.len()
        {
            item.assignments.remove(at);
            self.row = None;
            self.error = None;
        }
    }

    fn rule_mut(&mut self, rule: usize) -> Option<&mut Rule> {
        self.item_mut()?.rules.get_mut(rule)
    }

    /// The operand `which` (0 or 1) of rule `rule`.
    fn operand_mut(&mut self, rule: usize, which: usize) -> Option<&mut Option<Operand>> {
        let rule = self.rule_mut(rule)?;
        Some(if which == 0 { &mut rule.first } else { &mut rule.second })
    }

    fn operand(&self, rule: usize, which: usize) -> Option<&Operand> {
        let rule = self.draft()?.item.rules.get(rule)?;
        if which == 0 { rule.first.as_ref() } else { rule.second.as_ref() }
    }

    /// Keeps what was typed: an operand left blank is none.
    fn commit_editing(&mut self) {
        if let Some(Editing::Operand { rule, which, .. }) = self.editing.take()
            && let Some(operand) = self.operand_mut(rule, which)
            && operand.as_ref().is_some_and(|o| o.text.trim().is_empty())
        {
            *operand = None;
        }
    }

    /// Escape: what was there before comes back.
    fn cancel_editing(&mut self) {
        match self.editing.take() {
            Some(Editing::Detail { at, before }) => {
                if let Some(detail) = self.item_mut().and_then(|i| i.details.get_mut(at)) {
                    detail.1 = before;
                }
            }
            Some(Editing::Operand { rule, which, before }) => {
                if let Some(operand) = self.operand_mut(rule, which) {
                    *operand = before;
                }
            }
            Some(Editing::OperandField { .. } | Editing::Date { .. }) | None => {}
        }
    }

    /// The route a person chose in a Value list.
    fn take_route(&mut self, rule: usize, which: usize, route: Route) {
        self.commit_editing();
        let before = self.operand(rule, which).cloned();
        match route {
            Route::Keep => {}
            Route::Value | Route::Expression => {
                let kind = if route == Route::Value { OperandKind::Value } else { OperandKind::Expression };
                let text = before.as_ref().filter(|o| o.kind == kind).map(|o| o.text.clone()).unwrap_or_default();
                if let Some(operand) = self.operand_mut(rule, which) {
                    *operand = Some(Operand { kind, text });
                }
                self.editing = Some(Editing::Operand { rule, which, before });
                self.focus = true;
            }
            Route::Date => {
                let held = before.filter(|o| o.kind == OperandKind::Date).and_then(|o| Date::strptime("%Y-%m-%d", &o.text).ok());
                self.editing = Some(Editing::Date { rule, which, month: held.unwrap_or(self.today).first_of_month() });
            }
            Route::Field => self.editing = Some(Editing::OperandField { rule, which }),
        }
        self.error = None;
    }
}

/// An entry of a Value list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route {
    /// The value the operand has.
    Keep,
    Value,
    Date,
    Expression,
    /// More Fields...: another field.
    Field,
}

/// The item as `data_graphic.item` takes it.
pub(crate) fn item_params(item: &Item) -> Value {
    let mut out = Map::new();
    out.insert("type".to_owned(), json!(item.kind.word()));
    out.insert("field".to_owned(), json!(item.field));
    out.insert("tag".to_owned(), json!(item.tag));
    if item.kind == ItemType::ColorByValue {
        out.insert("coloring_method".to_owned(), json!(item.coloring.word()));
        out.insert("assignments".to_owned(), Value::Array(item.assignments.iter().map(assignment_params).collect()));
        out.insert("other_assignments".to_owned(), Value::Array(item.other_assignments.iter().map(assignment_params).collect()));
        return Value::Object(out);
    }
    out.insert("style".to_owned(), json!(item.style));
    out.insert("details".to_owned(), Value::Object(item.details.iter().map(|(n, v)| (n.clone(), json!(v))).collect()));
    out.insert("use_default_position".to_owned(), json!(item.use_default_position));
    out.insert("horizontal".to_owned(), json!(item.position.horizontal.word()));
    out.insert("vertical".to_owned(), json!(item.position.vertical.word()));
    if item.kind == ItemType::IconSet {
        out.insert("rules".to_owned(), Value::Array(item.rules.iter().map(rule_params).collect()));
    }
    Value::Object(out)
}

/// Gives `item` another field, as the Data field list of Edit Data Graphic's table does: a Color by Value item starts again with a row for each value the field holds, and
/// the other types keep what they have.
pub(crate) fn retarget(item: &mut Item, field: &str, fields: &[PageField]) {
    item.field = field.to_owned();
    if item.kind != ItemType::ColorByValue {
        return;
    }
    item.coloring = ColoringMethod::Unique;
    let (values, numeric) =
        label_in(field).and_then(|label| fields.iter().find(|f| f.label == label)).map(|f| (f.values.clone(), f.numeric)).unwrap_or_default();
    (item.assignments, item.other_assignments) = starting_tables(values, numeric);
}

/// A rule: its operator and as many operands as the operator compares with.
fn rule_params(rule: &Rule) -> Value {
    let operand = |o: &Option<Operand>| o.as_ref().map_or(Value::Null, |o| json!({"kind": o.kind.word(), "value": o.text}));
    let mut operands = vec![operand(&rule.first), operand(&rule.second)];
    operands.truncate(rule.operator.operands());
    if operands.is_empty() { json!({"operator": rule.operator.word()}) } else { json!({"operator": rule.operator.word(), "operands": operands}) }
}

fn assignment_params(row: &Assignment) -> Value {
    let text = row.text_color.as_deref().unwrap_or("default");
    let mut out = match &row.matches {
        Matches::Value(value) => json!({"value": value, "text_color": text}),
        Matches::Range { from, to } => json!({"from": from, "to": to, "text_color": text}),
    };
    // A row with no colour sends no fill, and a unique-value row says null.
    if !row.fill.is_empty() {
        out["fill"] = json!(row.fill);
    } else if matches!(row.matches, Matches::Value(_)) {
        out["fill"] = Value::Null;
    }
    out
}

/// What a press in the dialog asks for, taken after the card is drawn.
#[derive(Default)]
struct Press {
    ok: bool,
    cancel: bool,
    /// More Colors... of the row last used: whether it is the text colour.
    more: Option<bool>,
    /// More Fields... of the Data field list.
    more_fields: bool,
    /// The draft changed in a way the frame's earlier widgets do not show yet.
    changed: bool,
}

fn bad(msg: impl Into<String>) -> EngineError {
    EngineError::BadParams { cmd: ID.to_owned(), msg: msg.into() }
}

pub(crate) fn label_text(text: &str, t: &Tokens) -> RichText {
    RichText::new(text).font(theme::font(size::LABEL)).color(t.text)
}

pub(crate) fn heading(ui: &mut Ui, t: &Tokens, text: &str) {
    ui.add_space(2.0);
    ui.label(RichText::new(text).font(theme::font(size::LABEL)).color(t.text_dim));
}

/// A caption and, beside it, what `add` draws.
pub(crate) fn captioned(ui: &mut Ui, t: &Tokens, caption: &str, add: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(CAPTION_W, ROW_H), Sense::hover());
        ui.painter().with_clip_rect(rect).text(pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER, caption, theme::font(size::LABEL), t.text);
        add(ui);
    });
}

/// A drop-down list named `name` (its element, and its name for a screen reader is `spoken`): it shows `shown`, its entries are `(element, caption, chosen)`. → the entry pressed.
pub(crate) fn list(
    ui: &mut Ui,
    name: &str,
    spoken: &str,
    shown_text: &str,
    entries: &[(String, String, bool)],
    width: f32,
    seen: &mut Seen,
) -> Option<usize> {
    let mut picked = None;
    let font = theme::font(size::LABEL);
    // Tall enough for every style of a data bar and of Text at once.
    let combo = egui::ComboBox::from_id_salt(name).selected_text(RichText::new(shown_text).font(font.clone())).width(width).height(600.0);
    let out = combo.show_ui(ui, |ui| {
        for (n, (element, caption, chosen)) in entries.iter().enumerate() {
            let resp = ui.selectable_label(*chosen, RichText::new(caption).font(font.clone()));
            seen.push((element.clone(), resp.rect, true));
            if resp.clicked() {
                picked = Some(n);
            }
        }
    });
    let enabled = ui.is_enabled();
    out.response.widget_info(|| egui::WidgetInfo {
        current_text_value: Some(shown_text.to_owned()),
        ..egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, spoken)
    });
    seen.push((name.to_owned(), out.response.rect, enabled));
    picked
}

/// An edit box of one line, named `name`. It takes the keyboard when `focus` says, and → whether it let go of it, which keeps the edit (Enter, Tab or a press elsewhere).
#[allow(clippy::too_many_arguments)]
fn edit_box(ui: &mut Ui, name: &str, spoken: &str, text: &mut String, limit: usize, width: f32, focus: &mut bool, seen: &mut Seen) -> bool {
    let resp = ui.add(egui::TextEdit::singleline(text).char_limit(limit).desired_width(width).font(theme::font(size::LABEL)));
    let held = text.clone();
    resp.widget_info(|| egui::WidgetInfo {
        current_text_value: Some(held.clone()),
        ..egui::WidgetInfo::labeled(egui::Role::TextInput, true, spoken)
    });
    if std::mem::take(focus) {
        resp.request_focus();
    }
    seen.push((name.to_owned(), resp.rect, true));
    resp.lost_focus()
}

/// A button of the dialog.
pub(crate) fn button(ui: &mut Ui, name: &str, caption: &str, enabled: bool, seen: &mut Seen) -> bool {
    let resp = ui.add_enabled(enabled, egui::Button::new(RichText::new(caption).font(theme::font(size::LABEL))).min_size(vec2(72.0, 24.0)));
    seen.push((name.to_owned(), resp.rect, enabled));
    resp.clicked()
}

/// The Data field row: the fields of the page, and More Fields... after them.
fn field_row(ui: &mut Ui, t: &Tokens, d: &mut DataGraphicItemDialog, seen: &mut Seen, press: &mut Press) {
    captioned(ui, t, "Data field", |ui| {
        let mut entries: Vec<(String, String, bool)> =
            d.fields.iter().enumerate().map(|(n, f)| (format!("dgitem.field.{n}"), f.label.clone(), braced(&f.label) == d.field)).collect();
        entries.push(("dgitem.field.more".to_owned(), "More Fields...".to_owned(), false));
        let shown_text = if d.field.is_empty() { "(choose a field)".to_owned() } else { shown(field_caption(&d.field), 48) };
        let live = d.index.is_none();
        let Some(picked) = ui.add_enabled_ui(live, |ui| list(ui, "dgitem.field", "Data field", &shown_text, &entries, 220.0, seen)).inner else {
            return;
        };
        match d.fields.get(picked).map(|f| braced(&f.label)) {
            Some(field) => d.set_field(field),
            None => press.more_fields = true,
        }
        press.changed = true;
    });
}

/// The Displayed as row: the four types.
fn type_row(ui: &mut Ui, t: &Tokens, d: &mut DataGraphicItemDialog, seen: &mut Seen, press: &mut Press) {
    captioned(ui, t, "Displayed as", |ui| {
        let entries: Vec<(String, String, bool)> =
            ItemType::ALL.iter().map(|k| (format!("dgitem.type.{}", k.word()), k.caption().to_owned(), *k == d.kind)).collect();
        if let Some(kind) = list(ui, "dgitem.type", "Displayed as", d.kind.caption(), &entries, 220.0, seen).and_then(|n| ItemType::ALL.get(n)) {
            d.set_kind(*kind);
            press.changed = true;
        }
    });
}

/// The Style row of the three types that draw something.
fn style_row(ui: &mut Ui, t: &Tokens, d: &mut DataGraphicItemDialog, seen: &mut Seen, press: &mut Press) {
    let Some(held) = d.draft().map(|draft| draft.item.style.clone()) else { return };
    let kind = d.kind;
    let styles: Vec<String> = offered_styles(kind, &held).into_iter().map(str::to_owned).collect();
    captioned(ui, t, "Style", |ui| {
        let entries: Vec<(String, String, bool)> = styles.iter().map(|s| (format!("dgitem.style.{}", slug(s)), s.clone(), *s == held)).collect();
        if let Some(style) = list(ui, "dgitem.style", "Style", &held, &entries, 220.0, seen).and_then(|n| styles.get(n)) {
            d.set_style(style);
            press.changed = true;
        }
    });
}

/// The Details list: the settings of the style, each value changed in place.
fn details_part(ui: &mut Ui, t: &Tokens, d: &mut DataGraphicItemDialog, seen: &mut Seen, press: &mut Press) {
    heading(ui, t, "Details");
    let details = d.draft().map(|draft| draft.item.details.clone()).unwrap_or_default();
    if details.is_empty() {
        ui.label(label_text("This style has no settings.", t));
        return;
    }
    for (at, (name, value)) in details.iter().enumerate() {
        captioned(ui, t, name, |ui| detail_value(ui, t, d, at, name, value, seen, press));
    }
}

/// The value of one detail: a list where the choices are known, else a box that a click turns into an edit box.
#[allow(clippy::too_many_arguments)]
fn detail_value(ui: &mut Ui, t: &Tokens, d: &mut DataGraphicItemDialog, at: usize, name: &str, value: &str, seen: &mut Seen, press: &mut Press) {
    let element = format!("dgitem.detail.{at}");
    if d.kind == ItemType::DataBar && bar_styles::field_number(name).is_some() {
        field_value(ui, d, at, name, value, &element, seen, press);
        return;
    }
    let listed = definition::detail_choices(d.kind, name);
    if !listed.is_empty() {
        let entries: Vec<(String, String, bool)> =
            listed.iter().enumerate().map(|(n, c)| (format!("{element}.choice.{n}"), (*c).to_owned(), *c == value)).collect();
        if let Some(choice) = list(ui, &element, name, value, &entries, 160.0, seen).and_then(|n| listed.get(n))
            && let Some(detail) = d.item_mut().and_then(|i| i.details.get_mut(at))
        {
            detail.1 = (*choice).to_owned();
            d.error = None;
            press.changed = true;
        }
        return;
    }
    if matches!(d.editing, Some(Editing::Detail { at: held, .. }) if held == at) {
        let mut focus = d.focus;
        let mut done = false;
        if let Some(detail) = d.drafts.get_mut(place_of(d.kind)).and_then(|draft| draft.item.details.get_mut(at)) {
            done = edit_box(ui, &format!("{element}.edit"), name, &mut detail.1, MAX_VALUE_CHARS, 160.0, &mut focus, seen);
        }
        d.focus = focus;
        if done {
            d.commit_editing();
            press.changed = true;
        }
        return;
    }
    let said = detail_shown(d.kind, name, value);
    let (rect, resp) = ui.allocate_exact_size(vec2(168.0, ROW_H - 2.0), Sense::click());
    widgets::name_button(&resp, true, &format!("{name}: {said}"));
    ui.painter().rect(rect, CornerRadius::same(2), t.input_fill, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
    let clipped = ui.painter().with_clip_rect(rect.shrink(2.0));
    clipped.text(pos2(rect.left() + 6.0, rect.center().y), Align2::LEFT_CENTER, shown(&said, 64), theme::font(size::LABEL), t.text);
    seen.push((element, rect, true));
    if resp.clicked() {
        d.commit_editing();
        d.editing = Some(Editing::Detail { at, before: value.to_owned() });
        d.focus = true;
        d.error = None;
        press.changed = true;
    }
}

/// The list of a Field 2 to Field 5 of a data bar that draws several values: \[Not used\] and the fields of the page.
#[allow(clippy::too_many_arguments)]
fn field_value(ui: &mut Ui, d: &mut DataGraphicItemDialog, at: usize, name: &str, value: &str, element: &str, seen: &mut Seen, press: &mut Press) {
    let values: Vec<String> = std::iter::once(bar_styles::NOT_USED.to_owned()).chain(d.fields.iter().map(|f| braced(&f.label))).collect();
    let entries: Vec<(String, String, bool)> =
        values.iter().enumerate().map(|(n, v)| (format!("{element}.choice.{n}"), field_caption(v).to_owned(), v == value)).collect();
    if let Some(chosen) = list(ui, element, name, &shown(field_caption(value), 48), &entries, 160.0, seen).and_then(|n| values.get(n))
        && let Some(detail) = d.item_mut().and_then(|i| i.details.get_mut(at))
    {
        detail.1.clone_from(chosen);
        d.error = None;
        press.changed = true;
    }
}

/// The operand `which` of rule `rule`: its Value list, or the box, the field list or nothing more while the calendar is open.
fn operand_box(ui: &mut Ui, d: &mut DataGraphicItemDialog, rule: usize, which: usize, placeholder: &str, seen: &mut Seen, press: &mut Press) {
    let element = format!("dgitem.rule.{rule}.value{}", which + 1);
    let spoken = format!("Rule {} {placeholder}", rule + 1);
    match d.editing {
        Some(Editing::Operand { rule: r, which: w, .. }) if r == rule && w == which => {
            let mut focus = d.focus;
            let mut done = false;
            if let Some(Some(operand)) = d.operand_mut(rule, which) {
                done = edit_box(ui, &format!("{element}.edit"), &spoken, &mut operand.text, MAX_VALUE_CHARS, 120.0, &mut focus, seen);
            }
            d.focus = focus;
            if done {
                d.commit_editing();
                press.changed = true;
            }
        }
        Some(Editing::OperandField { rule: r, which: w }) if r == rule && w == which => {
            let entries: Vec<(String, String, bool)> =
                d.fields.iter().enumerate().map(|(n, f)| (format!("{element}.field.{n}"), f.label.clone(), false)).collect();
            if let Some(field) =
                list(ui, &element, &spoken, "Choose a field", &entries, 120.0, seen).and_then(|n| d.fields.get(n)).map(|f| braced(&f.label))
            {
                if let Some(operand) = d.operand_mut(rule, which) {
                    *operand = Some(Operand { kind: OperandKind::Field, text: field });
                }
                d.editing = None;
                press.changed = true;
            }
        }
        _ => {
            let held = d.operand(rule, which).filter(|o| !o.text.is_empty()).map(operand_caption);
            let mut routes: Vec<(String, String, Route)> = Vec::with_capacity(5);
            if let Some(current) = &held {
                routes.push((format!("{element}.current"), shown(current, 48), Route::Keep));
            }
            for (word, caption, route) in [
                ("enter_value", "Enter a value", Route::Value),
                ("enter_date", "Enter a date...", Route::Date),
                ("enter_expression", "Enter an expression", Route::Expression),
                ("more_fields", "More Fields...", Route::Field),
            ] {
                routes.push((format!("{element}.{word}"), caption.to_owned(), route));
            }
            let entries: Vec<(String, String, bool)> = routes.iter().map(|(e, c, route)| (e.clone(), c.clone(), *route == Route::Keep)).collect();
            let shown_text = held.as_deref().map_or_else(|| placeholder.to_owned(), |h| shown(h, 24));
            if let Some(route) = list(ui, &element, &spoken, &shown_text, &entries, 120.0, seen).and_then(|n| routes.get(n)).map(|r| r.2) {
                d.take_route(rule, which, route);
                press.changed = true;
            }
        }
    }
}

/// The calendar of an operand: a month, with the buttons before and after it, and its days.
fn calendar(ui: &mut Ui, t: &Tokens, d: &mut DataGraphicItemDialog, seen: &mut Seen, press: &mut Press) {
    let Some(Editing::Date { rule, which, month }) = d.editing.clone() else { return };
    let mut turn: i64 = 0;
    let mut day: Option<i8> = None;
    egui::Frame::new().stroke(Stroke::new(1.0, t.input_border)).inner_margin(egui::Margin::same(6)).show(ui, |ui| {
        ui.horizontal(|ui| {
            if button(ui, "dgitem.calendar.prev", "<", true, seen) {
                turn = -1;
            }
            ui.add_sized(vec2(130.0, 22.0), egui::Label::new(label_text(&month.strftime("%B %Y").to_string(), t)));
            if button(ui, "dgitem.calendar.next", ">", true, seen) {
                turn = 1;
            }
        });
        let cell = vec2(30.0, 20.0);
        egui::Grid::new("data_graphic_item_calendar").spacing(vec2(2.0, 2.0)).show(ui, |ui| {
            for name in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] {
                ui.add_sized(cell, egui::Label::new(RichText::new(name).font(theme::font(size::GROUP)).color(t.text_dim)));
            }
            ui.end_row();
            let lead = usize::try_from(month.weekday().to_monday_zero_offset()).unwrap_or(0);
            for _ in 0..lead {
                ui.allocate_exact_size(cell, Sense::hover());
            }
            for n in 1..=month.days_in_month() {
                let resp = ui.add_sized(cell, egui::Button::new(label_text(&n.to_string(), t)));
                seen.push((format!("dgitem.calendar.day.{n}"), resp.rect, true));
                if resp.clicked() {
                    day = Some(n);
                }
                if (lead + usize::try_from(n).unwrap_or(0)) % 7 == 0 {
                    ui.end_row();
                }
            }
        });
    });
    if turn != 0
        && let Ok(next) = month.checked_add(turn.months())
    {
        d.editing = Some(Editing::Date { rule, which, month: next });
        press.changed = true;
    }
    if let Some(date) = day.and_then(|n| Date::new(month.year(), month.month(), n).ok()) {
        if let Some(operand) = d.operand_mut(rule, which) {
            *operand = Some(Operand { kind: OperandKind::Date, text: date.strftime("%Y-%m-%d").to_string() });
        }
        d.editing = None;
        press.changed = true;
    }
}

/// The Position part: Use default position and the two lists, which it greys and fills with the default.
fn position_part(ui: &mut Ui, t: &Tokens, d: &mut DataGraphicItemDialog, seen: &mut Seen, press: &mut Press) {
    heading(ui, t, "Position");
    let drawn = d.kind != ItemType::ColorByValue;
    let Some((own, uses)) = d.draft().map(|draft| (draft.item.position, draft.item.use_default_position)) else { return };
    let mut use_default = !drawn || uses;
    let check = ui.add_enabled(drawn, egui::Checkbox::new(&mut use_default, label_text("Use default position", t)));
    seen.push(("dgitem.use_default".to_owned(), check.rect, drawn));
    if check.changed()
        && let Some(item) = d.item_mut()
    {
        item.use_default_position = use_default;
        d.error = None;
        press.changed = true;
    }
    let live = drawn && !use_default;
    let at = if use_default { d.default } else { own };
    captioned(ui, t, "Horizontal", |ui| {
        let entries: Vec<(String, String, bool)> =
            Horizontal::ALL.iter().map(|h| (format!("dgitem.horizontal.{}", h.word()), h.caption().to_owned(), *h == at.horizontal)).collect();
        let picked = ui.add_enabled_ui(live, |ui| list(ui, "dgitem.horizontal", "Horizontal", at.horizontal.caption(), &entries, 150.0, seen)).inner;
        if let Some(h) = picked.and_then(|n| Horizontal::ALL.get(n))
            && let Some(item) = d.item_mut()
        {
            item.position.horizontal = *h;
            press.changed = true;
        }
    });
    captioned(ui, t, "Vertical", |ui| {
        // Top to bottom, Above Shape first.
        let places: Vec<Vertical> = Vertical::ALL.iter().rev().copied().collect();
        let entries: Vec<(String, String, bool)> =
            places.iter().map(|v| (format!("dgitem.vertical.{}", v.word()), v.caption().to_owned(), *v == at.vertical)).collect();
        let picked = ui.add_enabled_ui(live, |ui| list(ui, "dgitem.vertical", "Vertical", at.vertical.caption(), &entries, 150.0, seen)).inner;
        if let Some(v) = picked.and_then(|n| places.get(n))
            && let Some(item) = d.item_mut()
        {
            item.position.vertical = *v;
            press.changed = true;
        }
    });
}

/// A drawing of the stencil's set `style` showing icon `number`, its page fitted to it. `None` where the master cannot be dropped (a stencil not loaded yet).
fn stencil_icon_page(style: &str, number: usize) -> Option<Document> {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).ok()?;
    let page = session.document()?.first_foreground_page()?.id;
    let master = format!("icon-sets.{}", slug(style));
    let dropped = session.execute("shape.drop", &json!({"master": master, "page": page, "x": 4.0, "y": 4.0})).ok()?;
    let id = dropped.get("id")?.as_u64()?;
    let row = if style == "Filled circles" { "DataIcon" } else { "DisplayIcon" };
    session.execute("shapedata.set", &json!({"id": id, "page": page, "values": [{"row": row, "value": number.to_string()}]})).ok()?;
    session.execute("page.fit_to_drawing", &json!({"page": page})).ok()?;
    session.document().cloned()
}

/// The picture of icon `number` (1 to 5) of the set `style`: the engine's own drawing of the set, or the stencil's master with its row that says which icon shows, drawn with its page
/// `pixels` across and cut to what is drawn. `None` where it cannot be drawn.
fn icon_image(style: &str, number: usize, pixels: u32) -> Option<ColorImage> {
    let doc = own_icon_page(style, number).or_else(|| stencil_icon_page(style, number))?;
    let doc = &doc;
    let page = doc.first_foreground_page()?.id;
    let (width, height) = page_paper_size(doc, page)?;
    let view = View::fit_page(doc, page, f64::from(pixels) / width.max(height))?;
    let rendered = Renderer::new().render(doc, page, &view);
    let size = [usize::try_from(rendered.width).ok()?, usize::try_from(rendered.height).ok()?];
    if rendered.rgba_premul.len() != size[0].checked_mul(size[1])?.checked_mul(4)? {
        return None;
    }
    let image = ColorImage::from_rgba_premultiplied(size, &rendered.rgba_premul);
    Some(trimmed(image))
}

/// The picture cut to the smallest rectangle that holds every pixel that is not the paper's, which its first pixel gives: the page keeps a margin round the drawing that is wider than an
/// icon. A picture of paper alone is kept whole.
fn trimmed(image: ColorImage) -> ColorImage {
    let [width, height] = image.size;
    let Some(paper) = image.pixels.first().copied() else { return image };
    let (mut left, mut top, mut right, mut bottom) = (width, height, 0, 0);
    for (y, row) in image.pixels.chunks_exact(width.max(1)).enumerate() {
        for (x, _) in row.iter().enumerate().filter(|(_, pixel)| **pixel != paper) {
            left = left.min(x);
            top = top.min(y);
            right = right.max(x + 1);
            bottom = bottom.max(y + 1);
        }
    }
    if left >= right || top >= bottom {
        return image;
    }
    image.region_by_pixels([left, top], [right - left, bottom - top])
}

/// The picture of an icon of the set, or its number where there is no picture.
fn paint_icon(ui: &mut Ui, t: &Tokens, rect: Rect, icons: &mut Icons, style: &str, number: usize) {
    let scale = ui.ctx().pixels_per_point();
    // The icon is about a third of its page: five times the box leaves it about twice the box's size once it is cut out.
    let pixels = (ICON * scale * 5.0).round().clamp(64.0, 512.0) as u32;
    let ctx = ui.ctx().clone();
    let picture = icons.0.entry((style.to_owned(), number)).or_insert_with(|| {
        icon_image(style, number, pixels)
            .map(|image| ctx.load_texture(format!("data-graphic-icon-{}-{number}", slug(style)), image, TextureOptions::LINEAR))
    });
    match picture {
        Some(texture) => {
            let drawn = texture.size_vec2();
            let room = rect.shrink(2.0);
            let fit = (room.width() / drawn.x.max(1.0)).min(room.height() / drawn.y.max(1.0));
            let at = Rect::from_center_size(rect.center(), drawn * fit);
            ui.painter().rect_filled(rect, CornerRadius::same(2), t.input_fill);
            ui.painter().image(texture.id(), at, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), t.picture_tint);
        }
        None => {
            ui.painter().rect(rect, CornerRadius::same(2), t.input_fill, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, number.to_string(), theme::font(size::LABEL), t.text);
        }
    }
}

impl DiacraftApp {
    /// The colour the fill, or the text colour, of row `n` of the item shows in its swatch: a colour of the reference's form as it shows, a range row with no fill the drawing theme's fill
    /// mixed with white by its place, any other as the palette knows it. `None`: Use Default, no colour of a unique-value row, or a word that is no colour.
    fn swatch_colour(d: &DataGraphicItemDialog, view: Option<&PaletteView>, n: usize, of_text: bool) -> Option<Rgb> {
        let row = d.draft()?.item.assignments.get(n)?;
        if !of_text && row.fill.is_empty() {
            let ranged = matches!(row.matches, Matches::Range { .. });
            return ranged.then(|| d.open_fills.get(n.min(3)).copied().flatten().unwrap_or_else(|| mixed_with_white(THEME_FILL, n)));
        }
        let word = if of_text { row.text_color.as_deref()? } else { row.fill.as_str() };
        shown_fill(word).or_else(|| colour_of_word(view, word))
    }

    /// The dialog for the window state and the tests: `null` when it is closed.
    pub(crate) fn data_graphic_item_state(&self) -> Value {
        let Some(d) = &self.ui.data_graphic_item else { return Value::Null };
        let item = d.item();
        let at = item.as_ref().map_or(d.default, |i| i.place(d.default));
        let drawn = d.kind != ItemType::ColorByValue;
        let calendar = match &d.editing {
            Some(Editing::Date { month, .. }) => Some(month.strftime("%Y-%m").to_string()),
            _ => None,
        };
        json!({
            "title": d.title(),
            "name": d.name,
            "draft": d.for_draft,
            "index": d.index,
            "fields": d.fields.iter().map(|f| f.label.clone()).collect::<Vec<_>>(),
            "fieldEnabled": d.index.is_none(),
            "styles": offered_styles(d.kind, item.as_ref().map_or("", |i| i.style.as_str())),
            "methods": d.methods().iter().map(|m| method_caption(*m)).collect::<Vec<_>>(),
            "item": item.as_ref().map(item_params),
            "detailRows": item.as_ref().map(|i| i.details.iter().map(|(n, v)| json!([n, detail_shown(i.kind, n, v)])).collect::<Vec<_>>()),
            "positionEnabled": drawn,
            "listsEnabled": drawn && item.as_ref().is_some_and(|i| !i.use_default_position),
            "shownPosition": {"horizontal": at.horizontal.caption(), "vertical": at.vertical.caption()},
            "selectedRow": d.row,
            "swatches": Self::swatches(d),
            "calendarMonth": calendar,
            "why": d.why(),
            "error": d.error,
        })
    }

    /// What each row of Color assignments shows in its two swatches, as `#rrggbb` or null.
    fn swatches(d: &DataGraphicItemDialog) -> Value {
        let rows = d.draft().map_or(0, |draft| draft.item.assignments.len());
        let shown = |n: usize, of_text: bool| Self::swatch_colour(d, None, n, of_text).map_or(Value::Null, |rgb| json!(rgb.hex()));
        Value::Array((0..rows).map(|n| json!({"fill": shown(n, false), "text": shown(n, true)})).collect())
    }

    /// The day it is, for the calendar.
    fn today(&self) -> Date {
        const EPOCH: Date = Date::constant(1970, 1, 1);
        let days = self.session.now().map_or(0, |seconds| seconds.div_euclid(86_400));
        EPOCH.checked_add(days.days()).unwrap_or(EPOCH)
    }

    /// `window.dataGraphicItem`: opens the dialog on an item of a definition or on a new one, or closes it.
    pub(crate) fn data_graphic_item_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        match p.get("close") {
            Some(Value::Bool(true)) => {
                self.close_data_graphic_item();
                return Ok(());
            }
            None | Some(Value::Null | Value::Bool(false)) => {}
            Some(_) => return Err(bad("`close` must be true or false")),
        }
        let name = match p.get("name") {
            Some(Value::String(name)) => name.clone(),
            Some(_) => return Err(bad("`name` must be text")),
            None => return Err(bad("missing `name`, the data graphic the item is in (data_graphic.list lists them)")),
        };
        let index = match p.get("index") {
            None | Some(Value::Null) => None,
            Some(v) => Some(v.as_u64().ok_or_else(|| bad("`index` must be a whole number"))?),
        };
        self.open_data_graphic_item(&name, index)
    }

    /// Opens the dialog on item `index` (from 1) of the definition `name`, or on a new item. One that is open stays as it is.
    fn open_data_graphic_item(&mut self, name: &str, index: Option<u64>) -> Result<()> {
        if self.ui.data_graphic_item.is_some() {
            return Ok(());
        }
        let page = self.current_page().ok_or_else(|| bad("no document open"))?;
        let selected = self.ui.edit.selection().first().copied().filter(|_| self.ui.edit.selection_page() == Some(page));
        let today = self.today();
        let doc = self.session.document().ok_or_else(|| bad("no document open"))?;
        let found = definition::find(doc, name)
            .ok_or_else(|| bad(format!("there is no data graphic called `{}` (data_graphic.list lists them)", shown(name, 64))))?;
        let count = found.items.len();
        let held = match index {
            Some(n) => {
                let at = usize::try_from(n).ok().and_then(|n| n.checked_sub(1));
                let item = at.and_then(|at| found.items.get(at).map(|item| (at + 1, item.clone())));
                Some(item.ok_or_else(|| bad(format!("`index` is a number from 1 to {count}: the data graphic has {count} items")))?)
            }
            None if count >= MAX_ITEMS => return Err(bad(format!("a data graphic holds at most {MAX_ITEMS} items"))),
            None => None,
        };
        let own = selected
            .and_then(|id| shapedata::read_fields(doc, page, id).ok())
            .and_then(|l| l.fields.iter().find(|f| !f.invisible).map(|f| if f.label.trim().is_empty() { f.row.clone() } else { f.label.clone() }));
        let fields = Arc::new(page_fields(doc, page));
        let open_fills = diacraft_engine::draw::data_graphic::open_fills(doc, page);
        let mut dialog = DataGraphicItemDialog::new(&found.name, held, found.default_position, own, fields, (page, selected), today);
        dialog.open_fills = open_fills;
        self.ui.data_graphic_item = Some(dialog);
        Ok(())
    }

    /// Opens the dialog on item `index` (from 1) of the draft Edit Data Graphic holds, or on a new item of it (New Item, Edit Item of that dialog). Its OK gives the item to the draft.
    pub(crate) fn open_data_graphic_item_for_draft(&mut self, index: Option<usize>) -> Result<()> {
        if self.ui.data_graphic_item.is_some() {
            return Ok(());
        }
        let today = self.today();
        let Some((draft, fields, page, selected)) = self.edit_dialog_draft() else { return Err(bad("Edit Data Graphic is not open")) };
        let count = draft.items.len();
        let held = match index {
            Some(n) => {
                let item = n.checked_sub(1).and_then(|at| draft.items.get(at).map(|item| (n, item.clone())));
                Some(item.ok_or_else(|| bad(format!("`index` is a number from 1 to {count}: the data graphic has {count} items")))?)
            }
            None if count >= MAX_ITEMS => return Err(bad(format!("a data graphic holds at most {MAX_ITEMS} items"))),
            None => None,
        };
        let own =
            self.session.document().zip(selected).and_then(|(doc, id)| shapedata::read_fields(doc, page, id).ok()).and_then(|l| {
                l.fields.iter().find(|f| !f.invisible).map(|f| if f.label.trim().is_empty() { f.row.clone() } else { f.label.clone() })
            });
        let open_fills = self.session.document().map_or([None; 4], |doc| diacraft_engine::draw::data_graphic::open_fills(doc, page));
        let mut dialog = DataGraphicItemDialog::new(&draft.name, held, draft.default_position, own, fields, (page, selected), today);
        dialog.open_fills = open_fills;
        dialog.for_draft = true;
        self.ui.data_graphic_item = Some(dialog);
        Ok(())
    }

    /// Closes the dialog, and the Colors dialog and the Field dialog over it.
    pub(crate) fn close_data_graphic_item(&mut self) {
        self.ui.data_graphic_item = None;
        if self.colors_dialog_is_for_data_graphic() {
            self.close_colors_dialog();
        }
        self.close_item_field();
    }

    /// What More Fields... chose, for the item's Data field: Displayed as stays as it is.
    pub(crate) fn set_data_graphic_item_field(&mut self, field: String) {
        if let Some(d) = self.ui.data_graphic_item.as_mut() {
            d.commit_editing();
            d.error = None;
            d.set_field(field);
        }
    }

    /// More Fields...: the Field dialog over this one.
    fn open_data_graphic_item_fields(&mut self) {
        let Some(d) = self.ui.data_graphic_item.as_ref() else { return };
        let (page, shape) = (d.page, d.shape);
        if let Err(e) = self.open_item_field(page, shape)
            && let Some(d) = self.ui.data_graphic_item.as_mut()
        {
            d.error = Some(e.to_string());
        }
    }

    /// The colour the row last used holds, its fill or its text's, as the Colors dialog starts from it; the text colour Use Default has none of its own. `None`: no dialog or no row.
    pub(crate) fn data_graphic_item_colour(&mut self, of_text: bool) -> Option<Option<Rgb>> {
        let word = {
            let d = self.ui.data_graphic_item.as_ref()?;
            let row = d.draft()?.item.assignments.get(d.row?)?;
            if of_text { row.text_color.clone() } else { Some(row.fill.clone()) }
        };
        let view = self.palette_view();
        Some(word.and_then(|w| colour_of_word(view.as_deref(), &w)))
    }

    /// Gives the row last used a colour picked in the palette or the Colors dialog: `None` is Use Default for the text.
    pub(crate) fn set_data_graphic_item_colour(&mut self, of_text: bool, word: Option<String>) {
        if let Some(d) = self.ui.data_graphic_item.as_mut() {
            let row = d.row;
            set_colour(d, row, of_text, word);
        }
    }

    /// OK: one `data_graphic.item`. A refusal stays in the dialog, in words.
    fn apply_data_graphic_item(&mut self) {
        let Some(d) = self.ui.data_graphic_item.as_mut() else { return };
        d.commit_editing();
        if d.why().is_some() {
            return;
        }
        let Some(item) = d.item() else { return };
        if item.kind == ItemType::IconSet && !has_a_defined_rule(&item) {
            d.error = Some(NO_RULE.to_owned());
            return;
        }
        // Edit Data Graphic's own item dialog: the item goes back to that dialog's list, and the drawing is changed by its OK.
        if d.for_draft {
            let index = d.index;
            self.close_data_graphic_item();
            self.give_item_to_edit_dialog(index, item);
            return;
        }
        let mut params = json!({"name": d.name, "item": item_params(&item)});
        if let (Some(index), Some(map)) = (d.index, params.as_object_mut()) {
            map.insert("index".to_owned(), json!(index));
        }
        match self.execute("data_graphic.item", &params) {
            Ok(_) => self.close_data_graphic_item(),
            Err(e) => {
                if let Some(d) = self.ui.data_graphic_item.as_mut() {
                    d.error = Some(e.to_string());
                }
            }
        }
    }

    pub(crate) fn data_graphic_item_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut d) = self.ui.data_graphic_item.take() else { return };
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(280.0, 520.0);
        let content_h = (screen.height() - 160.0).clamp(80.0, 620.0);
        // A list that is open, and the Colors dialog or the Field dialog over this one, take Escape and Enter first.
        let on_top = self.ui.colors_dialog.is_none() && self.ui.insert.field.is_none() && !egui::Popup::is_any_open(ctx);
        let editing = d.editing.is_some();
        // Escape closes an edit box or the calendar before it closes the dialog.
        if on_top && editing && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            d.cancel_editing();
        }
        let mut press = Press::default();
        // Enter is OK while no control has the keyboard.
        if on_top && !editing && ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            press.ok = true;
        }
        let mut seen = Seen::new();
        let modal = egui::Modal::new(Id::unique(("data_graphic_item_dialog", d.opening))).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(
            ctx,
            |ui| {
                ui.set_width(width);
                ui.label(RichText::new(d.title()).font(theme::font(size::TAB + 1.0)).color(t.text));
                ui.add_space(4.0);
                // The list takes its height at once: left to the room the card had the frame before, a card with many details grows over several frames.
                let content = egui::ScrollArea::vertical().id_salt("data_graphic_item_content").min_scrolled_height(content_h).max_height(content_h);
                content.auto_shrink([false, true]).show(ui, |ui| {
                    self.display_part(ui, t, &mut d, &mut seen, &mut press);
                    ui.add_space(6.0);
                    position_part(ui, &t, &mut d, &mut seen, &mut press);
                });
                let why = d.why();
                if let Some(words) = d.error.as_deref().or(why) {
                    ui.add_space(4.0);
                    let said = ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                    seen.push((if d.error.is_some() { "dgitem.error" } else { "dgitem.why" }.to_owned(), said.rect, true));
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    crate::widgets::dialog_help(ui, "data_graphic_item", None);
                    if button(ui, "dgitem.ok", "OK", why.is_none(), &mut seen) {
                        press.ok = true;
                    }
                    if button(ui, "dgitem.cancel", "Cancel", true, &mut seen) {
                        press.cancel = true;
                    }
                });
            },
        );
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if on_top && !editing && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            press.cancel = true;
        }
        self.ui.data_graphic_item = Some(d);
        if press.cancel {
            self.close_data_graphic_item();
        } else if press.ok {
            self.apply_data_graphic_item();
        } else if press.more_fields {
            self.open_data_graphic_item_fields();
        } else if let Some(of_text) = press.more {
            let target = if of_text { "data_graphic_text" } else { "data_graphic_fill" };
            if let Err(e) = self.execute("window.colorsDialog", &json!({ "target": target })) {
                self.set_notice(&e.to_string());
            }
        }
        if press.changed || press.ok || press.cancel || press.more.is_some() {
            ctx.request_repaint();
        }
    }

    /// The Display part: the field, the type and the type's own controls.
    fn display_part(&mut self, ui: &mut Ui, t: Tokens, d: &mut DataGraphicItemDialog, seen: &mut Seen, press: &mut Press) {
        heading(ui, &t, "Display");
        field_row(ui, &t, d, seen, press);
        type_row(ui, &t, d, seen, press);
        match d.kind {
            ItemType::Text | ItemType::DataBar => {
                style_row(ui, &t, d, seen, press);
                details_part(ui, &t, d, seen, press);
            }
            ItemType::IconSet => {
                style_row(ui, &t, d, seen, press);
                self.rules_part(ui, t, d, seen, press);
            }
            ItemType::ColorByValue => self.colour_part(ui, t, d, seen, press),
        }
    }

    /// The rules of an icon set, as many as the set uses: the icon, the operator and the values it compares with.
    fn rules_part(&mut self, ui: &mut Ui, t: Tokens, d: &mut DataGraphicItemDialog, seen: &mut Seen, press: &mut Press) {
        heading(ui, &t, "Rules for showing each icon");
        let rows = d.draft().map_or(RULES, |draft| rule_rows(&draft.item.style));
        for n in 0..rows {
            let Some(operator) = d.draft().and_then(|draft| draft.item.rules.get(n)).map(|r| r.operator) else { continue };
            let style = d.draft().map(|draft| draft.item.style.clone()).unwrap_or_default();
            ui.horizontal_wrapped(|ui| {
                let (rect, resp) = ui.allocate_exact_size(vec2(ICON, ICON), Sense::hover());
                paint_icon(ui, &t, rect, &mut d.icons, &style, n + 1);
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, format!("Icon {}", n + 1)));
                seen.push((format!("dgitem.rule.{n}.icon"), rect, true));
                resp.screen_tip(format!("Icon {} of {style}", n + 1));
                let entries: Vec<(String, String, bool)> = Operator::ALL
                    .iter()
                    .map(|o| (format!("dgitem.rule.{n}.operator.{}", o.word()), o.caption().to_owned(), *o == operator))
                    .collect();
                let spoken = format!("Rule {} operator", n + 1);
                let picked = list(ui, &format!("dgitem.rule.{n}.operator"), &spoken, operator.caption(), &entries, 160.0, seen);
                if let Some(chosen) = picked.and_then(|k| Operator::ALL.get(k)) {
                    d.commit_editing();
                    if let Some(rule) = d.rule_mut(n) {
                        rule.operator = *chosen;
                    }
                    d.error = None;
                    press.changed = true;
                }
                match operator.operands() {
                    0 => {}
                    1 => operand_box(ui, d, n, 0, "Value", seen, press),
                    _ => {
                        operand_box(ui, d, n, 0, "First Value", seen, press);
                        ui.label(label_text("and", &t));
                        operand_box(ui, d, n, 1, "Second Value", seen, press);
                    }
                }
            });
            if matches!(d.editing, Some(Editing::Date { rule, .. }) if rule == n) {
                calendar(ui, &t, d, seen, press);
            }
        }
    }

    /// Coloring method and the table of Color assignments with Insert and Delete.
    fn colour_part(&mut self, ui: &mut Ui, t: Tokens, d: &mut DataGraphicItemDialog, seen: &mut Seen, press: &mut Press) {
        let methods = d.methods();
        let Some(method) = d.draft().map(|draft| draft.item.coloring) else { return };
        captioned(ui, &t, "Coloring method", |ui| {
            let entries: Vec<(String, String, bool)> =
                methods.iter().map(|m| (format!("dgitem.method.{}", m.word()), method_caption(*m).to_owned(), *m == method)).collect();
            if let Some(chosen) =
                list(ui, "dgitem.method", "Coloring method", method_caption(method), &entries, 260.0, seen).and_then(|n| methods.get(n))
            {
                d.set_method(*chosen);
                press.changed = true;
            }
        });
        heading(ui, &t, "Color assignments");
        let ranged = method == ColoringMethod::Range;
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            let captions: &[(&str, f32)] = if ranged {
                &[("Value 1", 76.0), ("Value 2", 76.0), ("Fill Color", 64.0), ("Text Color", 64.0)]
            } else {
                &[("Value", 160.0), ("Fill Color", 64.0), ("Text Color", 64.0)]
            };
            for (caption, wide) in captions {
                let (rect, _) = ui.allocate_exact_size(vec2(*wide, 16.0), Sense::hover());
                ui.painter().text(pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER, *caption, theme::font(size::GROUP), t.text_dim);
            }
        });
        let rows = d.draft().map(|draft| draft.item.assignments.clone()).unwrap_or_default();
        egui::ScrollArea::vertical().id_salt("data_graphic_item_rows").max_height(160.0).auto_shrink([false, true]).show(ui, |ui| {
            for (n, row) in rows.iter().enumerate() {
                self.assignment_row(ui, t, d, n, row, seen, press);
            }
        });
        ui.horizontal(|ui| {
            if button(ui, "dgitem.insert", "Insert", rows.len() < MAX_ASSIGNMENTS, seen) {
                d.insert_row();
                press.changed = true;
            }
            if button(ui, "dgitem.delete", "Delete", d.row.is_some_and(|r| r < rows.len()), seen) {
                d.delete_row();
                press.changed = true;
            }
        });
    }

    /// One row of Color assignments: its value or its two bounds, its fill and its text colour.
    #[allow(clippy::too_many_arguments)]
    fn assignment_row(
        &mut self,
        ui: &mut Ui,
        t: Tokens,
        d: &mut DataGraphicItemDialog,
        n: usize,
        row: &Assignment,
        seen: &mut Seen,
        press: &mut Press,
    ) {
        ui.horizontal(|ui| {
            let (mark, _) = ui.allocate_exact_size(vec2(4.0, ROW_H), Sense::hover());
            if d.row == Some(n) {
                ui.painter().rect_filled(mark, CornerRadius::same(1), t.accent);
            }
            let mut matches = row.matches.clone();
            let mut used = false;
            let cell = |ui: &mut Ui, part: &str, spoken: &str, text: &mut String, wide: f32, seen: &mut Seen| {
                let resp = ui.add(egui::TextEdit::singleline(text).char_limit(MAX_VALUE_CHARS).desired_width(wide).font(theme::font(size::LABEL)));
                let held = text.clone();
                resp.widget_info(|| egui::WidgetInfo {
                    current_text_value: Some(held.clone()),
                    ..egui::WidgetInfo::labeled(egui::Role::TextInput, true, spoken)
                });
                seen.push((format!("dgitem.assign.{n}.{part}"), resp.rect, true));
                (resp.has_focus() || resp.clicked() || resp.gained_focus(), resp.changed())
            };
            let mut changed = false;
            match &mut matches {
                Matches::Value(value) => {
                    let (focus, edited) = cell(ui, "value", &format!("Row {} value", n + 1), value, 152.0, seen);
                    used |= focus;
                    changed |= edited;
                }
                Matches::Range { from, to } => {
                    for (part, spoken, text) in [("from", "Value 1", from), ("to", "Value 2", to)] {
                        let (focus, edited) = cell(ui, part, &format!("Row {} {spoken}", n + 1), text, 68.0, seen);
                        used |= focus;
                        changed |= edited;
                    }
                }
            }
            if used && d.row != Some(n) {
                d.row = Some(n);
                press.changed = true;
            }
            if changed {
                if let Some(held) = d.item_mut().and_then(|i| i.assignments.get_mut(n)) {
                    held.matches = matches;
                }
                d.error = None;
                press.changed = true;
            }
            self.colour_button(ui, t, d, n, false, seen, press);
            self.colour_button(ui, t, d, n, true, seen, press);
        });
    }

    /// The Fill Color or Text Color button of a row, and the window's palette it opens.
    #[allow(clippy::too_many_arguments)]
    fn colour_button(&mut self, ui: &mut Ui, t: Tokens, d: &mut DataGraphicItemDialog, n: usize, of_text: bool, seen: &mut Seen, press: &mut Press) {
        let Some(row) = d.draft().and_then(|draft| draft.item.assignments.get(n)) else { return };
        let word = if of_text { row.text_color.clone() } else { Some(row.fill.clone()) };
        let view = self.palette_view();
        let colour = Self::swatch_colour(d, view.as_deref(), n, of_text);
        let part = if of_text { "text" } else { "fill" };
        let caption = if of_text { "Text Color" } else { "Fill Color" };
        let (rect, resp) = ui.allocate_exact_size(vec2(64.0, ROW_H), Sense::click());
        widgets::name_button(&resp, true, &format!("Row {} {caption}", n + 1));
        paint_button_bg(ui, rect, &resp, true, false, &t, 3);
        let swatch = Rect::from_min_max(rect.min + vec2(4.0, 4.0), pos2(rect.right() - 16.0, rect.bottom() - 4.0));
        match colour {
            Some(Rgb(r, g, b)) => {
                ui.painter().rect_filled(swatch, CornerRadius::same(2), theme::document_colour(r, g, b));
                ui.painter().rect_stroke(swatch, CornerRadius::same(2), Stroke::new(1.0, t.input_border), StrokeKind::Inside);
            }
            None => {
                let said = match word.as_deref() {
                    None => "Default",
                    Some("") => "None",
                    Some(_) => "?",
                };
                ui.painter().with_clip_rect(swatch.expand(2.0)).text(swatch.center(), Align2::CENTER_CENTER, said, theme::font(size::GROUP), t.text);
            }
        }
        crate::icons::chevron(ui.painter(), pos2(rect.right() - 8.0, rect.center().y), 2.5, t.text);
        seen.push((format!("dgitem.assign.{n}.{part}"), rect, true));
        if resp.clicked() {
            d.row = Some(n);
            press.changed = true;
        }
        let key = format!("dgitem.{n}.{part}");
        let cx = Cx { t, tab: "dialog" };
        egui::Popup::menu(&resp).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            ui.set_width(PALETTE_WIDTH);
            let room = (ui.ctx().content_rect().height() - 24.0).max(112.0);
            egui::ScrollArea::vertical().max_height(room).auto_shrink([true, true]).show(ui, |ui| {
                let choice = word_chooser(self, ui, cx, &key, colour, of_text);
                match choice {
                    Some(WordChoice::Colour(picked)) => {
                        // A colour picked in the palette is held as its RGB value.
                        let value = colour_of_word(view.as_deref(), &picked).map_or(picked, |rgb| rgb.hex());
                        set_colour(d, Some(n), of_text, Some(value));
                    }
                    Some(WordChoice::Default) => set_colour(d, Some(n), of_text, None),
                    Some(WordChoice::More) => press.more = Some(of_text),
                    None => return,
                }
                d.row = Some(n);
                press.changed = true;
                ui.close();
            });
        });
    }
}

/// Writes a colour into a row: the fill, or the text's, where `None` is Use Default.
fn set_colour(d: &mut DataGraphicItemDialog, row: Option<usize>, of_text: bool, word: Option<String>) {
    let Some(n) = row else { return };
    let Some(item) = d.item_mut() else { return };
    let Some(held) = item.assignments.get_mut(n) else { return };
    match (of_text, word) {
        (true, word) => held.text_color = word,
        (false, Some(word)) => held.fill = word,
        // A fill always has a colour.
        (false, None) => return,
    }
    d.error = None;
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn the_styles_offered_are_the_ones_built_and_the_one_an_item_has() {
        assert_eq!(offered_styles(ItemType::Text, "Text callout"), ItemType::Text.styles());
        assert_eq!(offered_styles(ItemType::DataBar, "Progress bar"), ItemType::DataBar.styles());
        assert_eq!(offered_styles(ItemType::IconSet, "Boxes").len(), 18);
        assert!(offered_styles(ItemType::ColorByValue, "").is_empty());
    }

    #[test]
    fn a_style_chosen_keeps_the_values_changed_of_the_details_it_shares_with_the_one_before() {
        let held = vec![("Maximum Value".to_owned(), "200".to_owned()), ("Label".to_owned(), "Done".to_owned())];
        assert_eq!(
            details_for(ItemType::DataBar, "Progress bar", "Harbor Dial", &held),
            [("Minimum Value".to_owned(), "0".to_owned()), ("Maximum Value".to_owned(), "200".to_owned())]
        );
        assert!(details_for(ItemType::Text, "Text callout", "Sail Tag", &held).is_empty());
        // A value left at the default of the style before gives way to the new style's own; one that was changed stays.
        let mut callout: Vec<(String, String)> =
            default_details(ItemType::Text, "Text callout").iter().map(|(n, v)| ((*n).to_owned(), (*v).to_owned())).collect();
        callout.iter_mut().filter(|(n, _)| n == "Value Font Size").for_each(|(_, v)| "14 pt".clone_into(v));
        let bubble = details_for(ItemType::Text, "Text callout", "Bubble callout", &callout);
        let value = |name: &str| bubble.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str());
        assert_eq!((value("Value Font Size"), value("Border Type"), value("Fill Type")), (Some("14 pt"), Some("None"), Some("Filled")));
        // A value left at the default of the style before gives way to the new style's own: Data bar 2 starts with big letters.
        let progress: Vec<(String, String)> =
            default_details(ItemType::DataBar, "Progress bar").iter().map(|(n, v)| ((*n).to_owned(), (*v).to_owned())).collect();
        let bar_2 = details_for(ItemType::DataBar, "Progress bar", "Data bar 2", &progress);
        let value = |name: &str| bar_2.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str());
        assert_eq!(value("Value Font Size"), Some("14 pt"));
        assert_eq!(value("Value Position"), Some("Left"));
    }

    #[test]
    fn a_data_bar_shows_a_default_label_in_brackets_and_a_further_field_by_its_label() {
        assert_eq!(detail_shown(ItemType::DataBar, "Label", "Default"), "[Default]");
        assert_eq!(detail_shown(ItemType::DataBar, "Callout Width", "0"), "0");
        assert_eq!(detail_shown(ItemType::DataBar, "Field 2", "{Cost}"), "Cost");
        assert_eq!(detail_shown(ItemType::DataBar, "Field 3", "[Not used]"), "[Not used]");
        assert_eq!(detail_shown(ItemType::Text, "Label", "Default"), "[Default]");
    }

    #[test]
    fn the_picture_of_a_rules_icon_is_the_icon_without_the_paper_round_it() {
        for number in 1..=5 {
            let image = icon_image("Faces", number, 110).unwrap();
            let [width, height] = image.size;
            // The paper of a page is white in every channel.
            let inked = |x: usize, y: usize| image.pixels.get(y * width + x).is_none_or(|p| p.to_array() != [255; 4]);
            assert!((0..height).any(|y| inked(0, y)) && (0..height).any(|y| inked(width - 1, y)), "icon {number}: ink reaches both sides");
            assert!((0..width).any(|x| inked(x, 0)) && (0..width).any(|x| inked(x, height - 1)), "icon {number}: ink reaches the top and the foot");
            assert!(width >= 20 && height >= 20, "icon {number} is {width} by {height}");
        }
    }

    #[test]
    fn the_picture_of_an_icon_of_a_set_drawn_by_the_engine_holds_its_ink() {
        for number in 1..=5 {
            let image = icon_image("Icon set 3", number, 110).unwrap();
            assert!(image.pixels.iter().any(|p| p.to_array() != [255; 4]), "icon {number}");
        }
    }

    #[test]
    fn the_rows_of_a_new_item_stand_in_ascending_order_numbers_by_value_before_the_other_values() {
        let sorted = ascending(["b", "10", "A", "9", "2.5", "-1", "a"].map(String::from).to_vec());
        assert_eq!(sorted, ["-1", "2.5", "9", "10", "A", "a", "b"]);
    }

    #[test]
    fn a_number_field_starts_with_both_tables_and_any_other_field_with_the_unique_rows_alone() {
        let values = ["250", "5", "12"].map(String::from).to_vec();
        let (unique, ranges) = starting_tables(values.clone(), true);
        assert_eq!(unique.iter().map(|a| a.matches.clone()).collect::<Vec<_>>(), ["5", "12", "250"].map(|v| Matches::Value(v.to_owned())));
        let bounds: Vec<(String, String)> = ranges
            .iter()
            .filter_map(|a| match &a.matches {
                Matches::Range { from, to } => Some((from.clone(), to.clone())),
                Matches::Value(_) => None,
            })
            .collect();
        assert_eq!(bounds, new_ranges(&values));
        assert_eq!(bounds.first().map(|(from, to)| (from.as_str(), to.as_str())), Some(("225", "300")));
        assert!(ranges.iter().all(|a| a.fill.is_empty()), "a range has no colour of its own");
        assert!(starting_tables(values, false).1.is_empty());
    }

    #[test]
    fn an_element_name_is_the_words_in_lower_case_joined_by_dashes() {
        assert_eq!(slug("Traffic signal 1"), "traffic-signal-1");
        assert_eq!(slug("Filled circles"), "filled-circles");
    }
}
