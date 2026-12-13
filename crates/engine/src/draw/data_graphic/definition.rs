//! Data graphic definitions: a drawing holds data graphics by name, each an ordered list of items
//! (`data_graphic.define`, `data_graphic.edit`, `data_graphic.item`, `data_graphic.item_delete`, `data_graphic.item_move`; `docs/editing-commands.md`, "Data graphic definitions"). What a
//! definition draws on a shape is not made here.
//!
//! * Owner ruling of 2026-12-11. A definition is held as the reference application saves it: a hidden **master of the drawing** whose page sheet says
//!   `visDGNextItemID`, with one top group holding **one member for each item that draws**, a copy of the item's style master ([`super::style_master`]). The rows are
//!   [`super::saved`]'s. So the ShapeSheet is the one source, and every format that keeps masters keeps the definitions.
//! * Our rule. A definition's name is 1 to 255 characters, the same in any letter case as another's, and no other master of the drawing has it. A definition replaced keeps
//!   its master, its `UniqueID`, its `BaseID`, the spelling of its name, the rows DiaCraft does not read, and the members of the items that stay as they were.
//! * A shape that has a data graphic definition names its master by `USE` in the `User` row `visDGDisplayFormat` ([`super::page`]).
//! * The reference's census of 2026-12-11. An item has a number from the day it is made: a new item takes the next, no number is given twice in one definition, an
//!   item edited keeps its number, and a move changes the order of the list and no number. The order of the list is the saved order of the members, reversed ([`super::saved`]); **the Color
//!   by Value items, which have no member, come first**, in the order of their numbers (the census of 2026-12-12: the table lists them before the items that have a member).
//!
//! A page's members follow a definition's by their order: [`saved_members`] gives that order.
//!
//! **Bounded**: at most 32 items, 256 colour assignments, five icon rules, 64 details and 1,000 definitions. Reading a file takes at most these and cuts a text past its limit; a call
//! over a limit is refused in words.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, MAX_NAME_CHARS, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Master, RawAttrs, Shape};

use super::{page, saved, settings, style_master};
use crate::draw::Problem;
use crate::stencil::{prefix_key, renewed};

/// The most items of one definition.
pub const MAX_ITEMS: usize = 32;
/// The most colour assignments of one Color by Value item.
pub const MAX_ASSIGNMENTS: usize = 256;
/// The rules an Icon Set item holds: exactly five.
pub const RULES: usize = 5;
/// The most definitions of one drawing.
pub const MAX_DEFINITIONS: usize = 1_000;
/// The most details of one item.
pub const MAX_DETAILS: usize = 64;
/// The most characters of an item's data field.
pub const MAX_FIELD_CHARS: usize = 1_024;
/// The most characters of a detail's value, an operand, a value of a colour assignment or a tag.
pub const MAX_VALUE_CHARS: usize = 1_024;
/// The most characters of a detail's name.
pub const MAX_DETAIL_NAME_CHARS: usize = MAX_NAME_CHARS;

/// What `MasterType` says of a data graphic as the reference saves it.
const MASTER_TYPE: &str = "2";

/// What an item of a data graphic is. A Heading is a Text item with one of the Heading styles, and its type number in a file is 6.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemType {
    Text,
    DataBar,
    IconSet,
    ColorByValue,
}

impl ItemType {
    /// The four types, in the order the dialog offers them.
    pub const ALL: [ItemType; 4] = [ItemType::Text, ItemType::DataBar, ItemType::IconSet, ItemType::ColorByValue];

    /// The word the commands say it by.
    pub fn word(self) -> &'static str {
        match self {
            ItemType::Text => "text",
            ItemType::DataBar => "data_bar",
            ItemType::IconSet => "icon_set",
            ItemType::ColorByValue => "color_by_value",
        }
    }

    /// The caption of Displayed as.
    pub fn caption(self) -> &'static str {
        match self {
            ItemType::Text => "Text",
            ItemType::DataBar => "Data Bar",
            ItemType::IconSet => "Icon Set",
            ItemType::ColorByValue => "Color by Value",
        }
    }

    pub fn parse(word: &str) -> Option<ItemType> {
        ItemType::ALL.into_iter().find(|t| t.word() == word)
    }

    /// The styles of the type, in the order they are offered: the reference's names and after them DiaCraft's own. Color by Value has none.
    pub fn styles(self) -> &'static [&'static str] {
        match self {
            ItemType::Text => &TEXT_STYLES,
            ItemType::DataBar => &BAR_STYLES,
            ItemType::IconSet => &ICON_STYLES,
            ItemType::ColorByValue => &[],
        }
    }

    /// The style an item takes when none is named: Text callout and Progress bar, and the first icon set (ours: no default is documented). Empty for Color by Value.
    pub fn default_style(self) -> &'static str {
        match self {
            ItemType::Text => "Text callout",
            ItemType::DataBar => "Progress bar",
            ItemType::IconSet => "Boxes",
            ItemType::ColorByValue => "",
        }
    }
}

/// The 24 Text styles of the reference, and DiaCraft's Sail Tag.
const TEXT_STYLES: [&str; 25] = [
    "Bubble callout",
    "Circle callout",
    "Currency callout",
    "Date callout",
    "Dollar callout",
    "Email callout",
    "Euro callout",
    "Heading 1",
    "Heading 2",
    "Heading 3",
    "Icon callout 1",
    "Icon callout 2",
    "Icon callout 3",
    "Icon callout 4",
    "Location callout",
    "Mobile callout",
    "Oval callout",
    "Phone callout",
    "Text callout",
    "Text callout 2",
    "Text callout 3",
    "Time callout",
    "Triangle callout",
    "Value label",
    "Sail Tag",
];

/// The 13 Data Bar styles of the reference, and DiaCraft's four that draw a number.
const BAR_STYLES: [&str; 17] = [
    "Data bar 1",
    "Data bar 2",
    "Data bar 3",
    "Data bar 4",
    "Multi-bar graph",
    "People rating",
    "Progress bar",
    "Progress circle",
    "Speedometer",
    "Stacked bar 1",
    "Stacked bar 2",
    "Star rating",
    "Thermometer",
    "Estuary Gauge",
    "Ink Reservoir",
    "Tidal Orbit",
    "Harbor Dial",
];

/// The 18 icon sets of the reference.
const ICON_STYLES: [&str; 18] = [
    "Boxes",
    "Colored shapes",
    "Directions",
    "Faces",
    "Filled circles",
    "Flags",
    "Icon set 1",
    "Icon set 2",
    "Icon set 3",
    "Icon set 4",
    "Lights",
    "Ratings",
    "Status icons",
    "Traffic signal 1",
    "Traffic signal 2",
    "Traffic signal 3",
    "Trend arrows 1",
    "Trend arrows 2",
];

/// The details a style starts with, in the order they are saved. A style whose details are not known yet starts with none.
pub fn default_details(kind: ItemType, style: &str) -> Vec<(&'static str, &'static str)> {
    settings::table(kind, style).iter().map(|d| (d.caption, d.default)).collect()
}

/// The choices of the setting called `name` of an item of `kind`; none for one that takes what is typed.
pub fn detail_choices(kind: ItemType, name: &str) -> &'static [&'static str] {
    settings::of_caption(kind, name).map_or(&[], |d| d.choices)
}

/// Where an item stands across a shape: the value of each is its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Horizontal {
    FarLeft,
    LeftEdge,
    Left,
    Center,
    Right,
    RightEdge,
    FarRight,
}

impl Horizontal {
    /// In the order of their values, 0 to 6.
    pub const ALL: [Horizontal; 7] = [
        Horizontal::FarLeft,
        Horizontal::LeftEdge,
        Horizontal::Left,
        Horizontal::Center,
        Horizontal::Right,
        Horizontal::RightEdge,
        Horizontal::FarRight,
    ];

    pub fn value(self) -> u8 {
        match self {
            Horizontal::FarLeft => 0,
            Horizontal::LeftEdge => 1,
            Horizontal::Left => 2,
            Horizontal::Center => 3,
            Horizontal::Right => 4,
            Horizontal::RightEdge => 5,
            Horizontal::FarRight => 6,
        }
    }

    pub fn from_value(n: u64) -> Option<Horizontal> {
        Horizontal::ALL.into_iter().find(|h| u64::from(h.value()) == n)
    }

    pub fn word(self) -> &'static str {
        match self {
            Horizontal::FarLeft => "far_left",
            Horizontal::LeftEdge => "left_edge",
            Horizontal::Left => "left",
            Horizontal::Center => "center",
            Horizontal::Right => "right",
            Horizontal::RightEdge => "right_edge",
            Horizontal::FarRight => "far_right",
        }
    }

    pub fn caption(self) -> &'static str {
        match self {
            Horizontal::FarLeft => "Far Left",
            Horizontal::LeftEdge => "Left Edge",
            Horizontal::Left => "Left",
            Horizontal::Center => "Center",
            Horizontal::Right => "Right",
            Horizontal::RightEdge => "Right Edge",
            Horizontal::FarRight => "Far Right",
        }
    }

    pub fn parse(word: &str) -> Option<Horizontal> {
        Horizontal::ALL.into_iter().find(|h| h.word() == word)
    }
}

/// Where an item stands up and down a shape: the value of each is its number, from below the shape to above it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vertical {
    Below,
    BottomEdge,
    Bottom,
    Middle,
    Top,
    TopEdge,
    Above,
}

impl Vertical {
    /// In the order of their values, 0 to 6.
    pub const ALL: [Vertical; 7] =
        [Vertical::Below, Vertical::BottomEdge, Vertical::Bottom, Vertical::Middle, Vertical::Top, Vertical::TopEdge, Vertical::Above];

    pub fn value(self) -> u8 {
        match self {
            Vertical::Below => 0,
            Vertical::BottomEdge => 1,
            Vertical::Bottom => 2,
            Vertical::Middle => 3,
            Vertical::Top => 4,
            Vertical::TopEdge => 5,
            Vertical::Above => 6,
        }
    }

    pub fn from_value(n: u64) -> Option<Vertical> {
        Vertical::ALL.into_iter().find(|v| u64::from(v.value()) == n)
    }

    pub fn word(self) -> &'static str {
        match self {
            Vertical::Below => "below",
            Vertical::BottomEdge => "bottom_edge",
            Vertical::Bottom => "bottom",
            Vertical::Middle => "middle",
            Vertical::Top => "top",
            Vertical::TopEdge => "top_edge",
            Vertical::Above => "above",
        }
    }

    pub fn caption(self) -> &'static str {
        match self {
            Vertical::Below => "Below Shape",
            Vertical::BottomEdge => "Bottom Edge",
            Vertical::Bottom => "Bottom",
            Vertical::Middle => "Middle",
            Vertical::Top => "Top",
            Vertical::TopEdge => "Top Edge",
            Vertical::Above => "Above Shape",
        }
    }

    pub fn parse(word: &str) -> Option<Vertical> {
        Vertical::ALL.into_iter().find(|v| v.word() == word)
    }
}

/// A place: a horizontal and a vertical value. The default of a definition is Far Right and Middle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub horizontal: Horizontal,
    pub vertical: Vertical,
}

impl Default for Position {
    fn default() -> Position {
        Position { horizontal: Horizontal::FarRight, vertical: Vertical::Middle }
    }
}

/// How a rule of an icon set compares.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Operator {
    #[default]
    NotUsed,
    Equals,
    DoesNotEqual,
    GreaterThan,
    GreaterThanOrEqualTo,
    LessThan,
    LessThanOrEqualTo,
    Between,
    NotBetween,
    Contains,
    DoesNotContain,
}

impl Operator {
    /// The eleven, in the order the list shows them (ours).
    pub const ALL: [Operator; 11] = [
        Operator::NotUsed,
        Operator::Equals,
        Operator::DoesNotEqual,
        Operator::GreaterThan,
        Operator::GreaterThanOrEqualTo,
        Operator::LessThan,
        Operator::LessThanOrEqualTo,
        Operator::Between,
        Operator::NotBetween,
        Operator::Contains,
        Operator::DoesNotContain,
    ];

    pub fn word(self) -> &'static str {
        match self {
            Operator::NotUsed => "not_used",
            Operator::Equals => "equals",
            Operator::DoesNotEqual => "does_not_equal",
            Operator::GreaterThan => "greater_than",
            Operator::GreaterThanOrEqualTo => "greater_than_or_equal_to",
            Operator::LessThan => "less_than",
            Operator::LessThanOrEqualTo => "less_than_or_equal_to",
            Operator::Between => "between",
            Operator::NotBetween => "not_between",
            Operator::Contains => "contains",
            Operator::DoesNotContain => "does_not_contain",
        }
    }

    pub fn caption(self) -> &'static str {
        match self {
            Operator::NotUsed => "[Not Used]",
            Operator::Equals => "equals",
            Operator::DoesNotEqual => "does not equal",
            Operator::GreaterThan => "greater than",
            Operator::GreaterThanOrEqualTo => "greater than or equal to",
            Operator::LessThan => "less than",
            Operator::LessThanOrEqualTo => "less than or equal to",
            Operator::Between => "between",
            Operator::NotBetween => "not between",
            Operator::Contains => "contains",
            Operator::DoesNotContain => "does not contain",
        }
    }

    pub fn parse(word: &str) -> Option<Operator> {
        Operator::ALL.into_iter().find(|o| o.word() == word)
    }

    /// How many operands it compares with: none for \[Not Used\], two for between and not between, else one.
    pub fn operands(self) -> usize {
        match self {
            Operator::NotUsed => 0,
            Operator::Between | Operator::NotBetween => 2,
            _ => 1,
        }
    }
}

/// Where the value of an operand comes from: a value as typed, a date, a ShapeSheet expression or another field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperandKind {
    Value,
    Date,
    Expression,
    Field,
}

impl OperandKind {
    pub const ALL: [OperandKind; 4] = [OperandKind::Value, OperandKind::Date, OperandKind::Expression, OperandKind::Field];

    pub fn word(self) -> &'static str {
        match self {
            OperandKind::Value => "value",
            OperandKind::Date => "date",
            OperandKind::Expression => "expression",
            OperandKind::Field => "field",
        }
    }

    pub fn parse(word: &str) -> Option<OperandKind> {
        OperandKind::ALL.into_iter().find(|k| k.word() == word)
    }
}

/// One operand of a rule: what to compare with and where it comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Operand {
    pub kind: OperandKind,
    pub text: String,
}

/// One of the five rules of an icon set. An operand left blank is `None`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rule {
    pub operator: Operator,
    pub first: Option<Operand>,
    pub second: Option<Operand>,
}

/// How many of its five rules the icon set `style` uses and shows, as many as the reference shows for it, as a measurement of 2026-12-11 read all eighteen sets: Icon set 1 three,
/// Icon set 2 and 4 two, Lights four, and every other set five.
pub fn rule_rows(style: &str) -> usize {
    match style {
        "Icon set 1" => 3,
        "Icon set 2" | "Icon set 4" => 2,
        "Lights" => 4,
        _ => RULES,
    }
}

/// The five rules a new item of the icon set `style` has: each rule the set uses is `equals` with no value, as the same measurement read them, and a rule past those is not used.
pub fn initial_rules(style: &str) -> Vec<Rule> {
    let rows = rule_rows(style);
    (0..RULES).map(|n| Rule { operator: if n < rows { Operator::Equals } else { Operator::NotUsed }, first: None, second: None }).collect()
}

impl Rule {
    /// Whether the rule is used: it has an operator that compares and at least one operand. A rule with no operand meets nothing and is saved as [Not Used] (DiaCraft's rule until
    /// the reference's is read), as a new Icon Set item offers five rules each equals with no operand.
    pub fn is_used(&self) -> bool {
        self.operator != Operator::NotUsed && (self.first.is_some() || self.second.is_some())
    }
}

/// How Color by Value picks a colour: one colour for each value, or one for each range of values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColoringMethod {
    #[default]
    Unique,
    Range,
}

impl ColoringMethod {
    pub fn word(self) -> &'static str {
        match self {
            ColoringMethod::Unique => "unique",
            ColoringMethod::Range => "range",
        }
    }

    pub fn parse(word: &str) -> Option<ColoringMethod> {
        [ColoringMethod::Unique, ColoringMethod::Range].into_iter().find(|m| m.word() == word)
    }
}

/// What a colour assignment is for: a value, or the values from a bottom to a top. A range whose bottom is above its top is kept as typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Matches {
    Value(String),
    Range { from: String, to: String },
}

/// One row of Color assignments. A colour is `#rrggbb`, a colour of the theme (`theme:accent2`, `theme:accent2:40`) or, as a file of the reference app holds one of Color by Value's,
/// the THEME of an RGB colour (`Theme(RGB(191, 64, 64))`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assignment {
    pub matches: Matches,
    /// The fill; **empty is no colour**: a range row as offered, which the shape works out from the drawing's theme by the row's place, or a unique-value row read from a file
    /// with the fill `u`, which colours nothing.
    pub fill: String,
    /// `None` is Use Default: the shape's own text colour.
    pub text_color: Option<String>,
}

/// One item of a data graphic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub kind: ItemType,
    /// A Shape Data field by its label in braces (`{Cost}`), or a ShapeSheet expression.
    pub field: String,
    /// The style's name. Empty for Color by Value.
    pub style: String,
    /// The settings of the style, by name, in the order they are listed.
    pub details: Vec<(String, String)>,
    /// The five rules of an icon set; empty for the other types.
    pub rules: Vec<Rule>,
    /// How Color by Value picks a colour.
    pub coloring: ColoringMethod,
    /// The rows of Color assignments; empty for the other types.
    pub assignments: Vec<Assignment>,
    /// The rows of the coloring method the item does not use, kept with it: a range item's unique-value rows or a unique-value item's ranges, as the second table of the
    /// reference's text. Empty for the other types.
    pub other_assignments: Vec<Assignment>,
    /// Whether the item takes the definition's default position and not its own.
    pub use_default_position: bool,
    /// The item's own position, used when [`Item::use_default_position`] is off. Color by Value has none.
    pub position: Position,
    /// Text the application does not use.
    pub tag: String,
    /// The item's number in its definition (`visDGItemID`), 1 and up; 0 for an item that is in no definition yet. [`put`] gives it.
    pub number: u32,
}

impl Item {
    /// A new item of `kind` on `field`: the type's default style and details, for an icon set the rules that style starts with, and the default position.
    pub fn new(kind: ItemType, field: &str) -> Item {
        let style = kind.default_style().to_owned();
        let details = default_details(kind, &style).into_iter().map(|(n, v)| (n.to_owned(), v.to_owned())).collect();
        let rules = if kind == ItemType::IconSet { initial_rules(&style) } else { Vec::new() };
        Item {
            kind,
            field: field.to_owned(),
            style,
            details,
            rules,
            coloring: ColoringMethod::Unique,
            assignments: Vec::new(),
            other_assignments: Vec::new(),
            use_default_position: true,
            position: Position::default(),
            tag: String::new(),
            number: 0,
        }
    }

    /// Whether the two items say the same, whatever their numbers. The own position of an item that uses the default says nothing.
    pub fn same_content(&self, other: &Item) -> bool {
        let said =
            |item: &Item| Item { number: 0, position: if item.use_default_position { Position::default() } else { item.position }, ..item.clone() };
        said(self) == said(other)
    }

    /// The type number of the item: a Text item with a Heading style is a Heading, 6.
    pub fn type_number(&self) -> u8 {
        match self.kind {
            ItemType::IconSet => 2,
            ItemType::Text if self.style.starts_with("Heading ") => 6,
            ItemType::Text => 3,
            ItemType::DataBar => 4,
            ItemType::ColorByValue => 5,
        }
    }

    /// Where the item goes in a definition whose default position is `default`.
    pub fn place(&self, default: Position) -> Position {
        if self.use_default_position { default } else { self.position }
    }

    /// An item whose own position equals the default takes the default, and the position of an item that uses it is the default.
    fn follow_default(&mut self, default: Position) {
        if self.kind == ItemType::ColorByValue || self.position == default {
            self.use_default_position = true;
        }
        if self.use_default_position {
            self.position = default;
        }
    }
}

/// Where an item stands in a list against the others: the Color by Value items first, in the order of their numbers, one that has none yet last of them, then the items that
/// draw in the order they are given.
fn list_rank(item: &Item) -> (bool, u32) {
    match item.kind {
        ItemType::ColorByValue => (false, if item.number == 0 { u32::MAX } else { item.number }),
        _ => (true, 0),
    }
}

/// A data graphic definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Definition {
    pub name: String,
    /// Hidden from the gallery.
    pub hidden: bool,
    /// Show border around items at default position.
    pub show_border: bool,
    /// Hide shape text when data graphic is applied.
    pub hides_text: bool,
    pub default_position: Position,
    /// In the order they are drawn.
    pub items: Vec<Item>,
}

impl Definition {
    /// A definition called `name` with no item and every setting off.
    pub fn new(name: &str) -> Definition {
        Definition {
            name: name.to_owned(),
            hidden: false,
            show_border: false,
            hides_text: false,
            default_position: Position::default(),
            items: Vec::new(),
        }
    }

    /// For every item, and nothing else: the list stays in the order it is in. Edit Data Graphic's draft holds a new item where it was added until the definition is written.
    pub fn follow_defaults(&mut self) {
        let default = self.default_position;
        for item in &mut self.items {
            item.follow_default(default);
        }
    }

    /// For every item, and the order of a list.
    pub fn settle(&mut self) {
        self.follow_defaults();
        // A stable sort: the items that draw stay as they stand.
        self.items.sort_by_key(list_rank);
    }

    /// Whether the definition holds a border member: Show border is on and at least one item that draws stands at the default position. With the setting on and no such
    /// item the setting is saved and no member is.
    pub fn has_border(&self) -> bool {
        self.show_border && self.items.iter().any(|item| item.kind != ItemType::ColorByValue && item.use_default_position)
    }

    /// Moves the item at place `from` of the list to place `to`, both counted from 0 (`data_graphic.item_move`, and the arrows of Edit Data Graphic). The Color by Value items stand first and
    /// draw no member, so a move of one, or past one, changes nothing (DiaCraft's rule until census). → whether the list changed.
    pub fn move_item(&mut self, from: usize, to: usize) -> bool {
        let draws = |at: usize| self.items.get(at).is_some_and(|i| i.kind != ItemType::ColorByValue);
        if !draws(from) || !draws(to) || from == to {
            return false;
        }
        let moved = self.items.remove(from);
        self.items.insert(to.min(self.items.len()), moved);
        true
    }

    /// Whether the two definitions say the same, whatever numbers their items have.
    pub fn same_content(&self, other: &Definition) -> bool {
        self.name == other.name
            && (self.hidden, self.show_border, self.hides_text, self.default_position)
                == (other.hidden, other.show_border, other.hides_text, other.default_position)
            && self.items.len() == other.items.len()
            && self.items.iter().zip(&other.items).all(|(a, b)| a.same_content(b))
    }
}

// ---- names --------------------------------------------------------------------------------------------------------------------

/// Why `name` cannot name a definition.
pub fn check_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() || name.chars().count() > MAX_NAME_CHARS {
        return Err(format!("the name of a data graphic is 1 to {MAX_NAME_CHARS} characters"));
    }
    if name.chars().any(is_unwritable) {
        return Err("the name of a data graphic holds no control characters".to_owned());
    }
    Ok(())
}

/// A character no file can hold as it is.
pub(crate) fn is_unwritable(c: char) -> bool {
    c.is_control() || matches!(c, '\u{FFFE}' | '\u{FFFF}')
}

fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// The name of a new data graphic: `Data Graphic` when no master of the drawing has it, then `Data Graphic.<n>` ([`numbered`]).
pub fn next_name(doc: &Document) -> String {
    let first = "Data Graphic";
    if taken_names(doc).contains(&first.to_lowercase()) { numbered(doc, first) } else { first.to_owned() }
}

/// The names the masters of the drawing hold, in lower case.
fn taken_names(doc: &Document) -> HashSet<String> {
    doc.masters.iter().flat_map(|m| [&m.name, &m.name_u]).flatten().map(|n| n.to_lowercase()).collect()
}

/// `base.<n>`, the reference's `<name>.<ID>` form (the census; shapes follow it): `n` is the number the next master of the drawing is given, or the lowest number above it
/// that makes a name no master has, in any letter case. A data graphic is a master; the number is the new master's own `ID` when the master of its styles are in the drawing already, and is
/// inferred, not read, otherwise.
pub(crate) fn numbered(doc: &Document, base: &str) -> String {
    let taken = taken_names(doc);
    let first = doc.masters.iter().map(|m| m.id).max().map_or(1, |highest| highest.saturating_add(1));
    // At most one try for each name held, and one more.
    let tries = u32::try_from(taken.len()).unwrap_or(u32::MAX).saturating_add(1);
    (0..=tries)
        .map(|step| format!("{base}.{}", first.saturating_add(step)))
        .find(|name| !taken.contains(&name.to_lowercase()))
        .unwrap_or_else(|| format!("{base}.{first}"))
}

// ---- reading ------------------------------------------------------------------------------------------------------------------

/// Whether a master is a data graphic definition.
pub fn is_definition(master: &Master) -> bool {
    saved::is_definition(master)
}

/// The definition a master is, if it is one.
pub fn read(master: &Master) -> Option<Definition> {
    saved::parse(master).map(|s| s.definition)
}

/// The definitions of a drawing, in the order of its masters: at most [`MAX_DEFINITIONS`].
pub fn definitions(doc: &Document) -> Vec<Definition> {
    doc.masters.iter().filter_map(|m| read(m)).take(MAX_DEFINITIONS).collect()
}

/// Where in the masters the definition called `name` is, in any letter case.
fn index_of(doc: &Document, name: &str) -> Option<usize> {
    doc.masters.iter().position(|m| is_definition(m) && saved::name_of(m).is_some_and(|n| same_name(n, name)))
}

/// The definition called `name`, in any letter case.
pub fn find(doc: &Document, name: &str) -> Option<Definition> {
    index_of(doc, name).and_then(|at| doc.masters.get(at)).and_then(|m| read(m))
}

/// A member of a definition master.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Member {
    /// The item it draws, by its place in [`Definition::items`]; `None` for the border member.
    pub item: Option<usize>,
    /// The `ID` of the master of the item's style: the one the member's `visDGUseMaster` names, else the style's. `None` for the border, and where the drawing has no master of the style.
    pub style_master: Option<u32>,
}

/// The members of the definition called `name`, in any letter case, **in the order its master saves them**: the border member first when Show border is on, then the items that draw, in the
/// reverse of the list. A shape's members follow these by their order. `None` where the drawing has no such definition.
pub fn saved_members(doc: &Document, name: &str) -> Option<Vec<Member>> {
    let master = index_of(doc, name).and_then(|at| doc.masters.get(at))?;
    let held = saved::parse(master)?;
    let border = held.definition.has_border().then_some(Member { item: None, style_master: None });
    let items = held.definition.items.iter().zip(&held.held).enumerate().rev().filter_map(|(at, (item, place))| {
        let saved::Held::Member(child) = place else { return None };
        let named = held.top.children.get(*child).and_then(|member| saved::used_master(member));
        let style_master = named.and_then(|n| style_master::named(doc, &n)).or_else(|| style_master::find(doc, &item.style));
        Some(Member { item: Some(at), style_master })
    });
    Some(border.into_iter().chain(items).collect())
}

/// A shape of a page that says it has a data graphic definition, and the definition's name: empty where the drawing has none that the shape names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Host {
    pub shape: u32,
    pub definition: String,
}

/// The shapes of a page that say they have a definition, in document order; `only` asks for one shape. One walk of the page, no further than [`MAX_SHAPES_PER_PAGE`] shapes.
pub fn hosts_on(doc: &Document, page: u32, only: Option<u32>) -> Result<Vec<Host>, Problem> {
    let top = &doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?.shapes;
    let known = page::Definitions::of(doc.masters.iter());
    let mut found = Vec::new();
    // The shapes still to look at, the next on top, each with its depth.
    let mut stack: Vec<(usize, &Shape)> = top.iter().map(|s| (0, &**s)).collect();
    stack.reverse();
    let mut visits = 0_usize;
    while let Some((depth, shape)) = stack.pop() {
        visits += 1;
        if visits > MAX_SHAPES_PER_PAGE {
            return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
        }
        if only.is_none_or(|id| id == shape.id) && page::is_host(shape) {
            let name = known.named_by(shape).and_then(saved::name_of).unwrap_or_default();
            found.push(Host { shape: shape.id, definition: saved::cut(name, MAX_NAME_CHARS) });
        }
        if depth < MAX_SHAPE_DEPTH {
            let from = stack.len();
            stack.extend(shape.children.iter().map(|c| (depth + 1, &**c)));
            if let Some(tail) = stack.get_mut(from..) {
                tail.reverse();
            }
        }
    }
    Ok(found)
}

// ---- writing ------------------------------------------------------------------------------------------------------------------

/// A `UniqueID` made from `seed` that no master of the drawing has in its first three groups.
pub(super) fn free_guid(doc: &Document, seed: &str) -> String {
    let held: HashSet<String> = doc.masters.iter().filter_map(|m| m.unique_id.as_deref()).map(prefix_key).collect();
    // At most one try for each master held, and one more.
    let tries = u64::try_from(held.len()).unwrap_or(u64::MAX).saturating_add(1);
    (1..=tries).map(|n| renewed(seed, n)).find(|g| !held.contains(&prefix_key(g))).unwrap_or_else(|| renewed(seed, 0))
}

/// The number a new master takes: one above the highest.
pub(super) fn next_master_id(doc: &Document) -> Result<u32, Problem> {
    doc.masters
        .iter()
        .map(|m| m.id)
        .max()
        .map_or(Some(1), |highest| highest.checked_add(1))
        .ok_or_else(|| Problem::failed("the drawing has no master number left"))
}

/// The master of the style of each item that draws, made where the drawing has none. A master it makes is kept off the name of the data graphic.
fn styles_of(doc: &mut Document, definition: &Definition) -> Result<Vec<Option<u32>>, Problem> {
    definition
        .items
        .iter()
        .map(|item| match item.kind {
            ItemType::ColorByValue => Ok(None),
            kind => style_master::ensure_beside(doc, kind, &item.style, &definition.name).map(Some),
        })
        .collect()
}

/// Whether two items have the same type and field.
fn same_subject(a: &Item, b: &Item) -> bool {
    a.kind == b.kind && a.field == b.field
}

/// Gives each item of `items` its number. An item that was in `old` keeps the number it had, told by its number, then by what it says, then by its type and field; a new
/// one takes the next. → for each item the one of `old` it was, and the number the next item takes.
fn number_items(items: &mut [Item], old: Option<&saved::Saved<'_>>) -> Result<(Vec<Option<usize>>, u32), Problem> {
    let before: &[Item] = old.map_or(&[][..], |o| o.definition.items.as_slice());
    let mut origins: Vec<Option<usize>> = vec![None; items.len()];
    let mut claimed = vec![false; before.len()];
    for (item, origin) in items.iter().zip(&mut origins) {
        if item.number != 0
            && let Some(at) = before.iter().position(|b| b.number == item.number)
            && let Some(taken) = claimed.get_mut(at)
            && !*taken
        {
            *taken = true;
            *origin = Some(at);
        }
    }
    let ways: [fn(&Item, &Item) -> bool; 2] = [Item::same_content, same_subject];
    for same in ways {
        for (item, origin) in items.iter().zip(&mut origins) {
            if origin.is_some() {
                continue;
            }
            let found = before.iter().zip(&claimed).position(|(b, taken)| !*taken && same(item, b));
            if let Some(at) = found
                && let Some(taken) = claimed.get_mut(at)
            {
                *taken = true;
                *origin = Some(at);
            }
        }
    }
    // Where a definition is replaced, an item's number is the one of the item it was; a new definition keeps the numbers it comes with.
    if old.is_some() {
        for (item, origin) in items.iter_mut().zip(&origins) {
            item.number = origin.and_then(|at| before.get(at)).map_or(0, |b| b.number);
        }
    }
    let highest = items.iter().map(|i| i.number).filter(|n| *n <= saved::MAX_NUMBER).max().unwrap_or(0);
    let mut next = old.map_or(1, |o| o.next).max(highest.saturating_add(1));
    let mut seen = HashSet::new();
    for item in items.iter_mut() {
        if item.number == 0 || item.number > saved::MAX_NUMBER || !seen.insert(item.number) {
            if next > saved::MAX_NUMBER {
                return Err(Problem::failed("the data graphic has no item number left"));
            }
            item.number = next;
            next = next.saturating_add(1);
            seen.insert(item.number);
        }
    }
    Ok((origins, next))
}

/// Puts numbered items in the order of a list, each keeping its origin.
fn in_list_order(items: &mut Vec<Item>, origins: Vec<Option<usize>>) -> Vec<Option<usize>> {
    let mut paired: Vec<(Item, Option<usize>)> = std::mem::take(items).into_iter().zip(origins).collect();
    paired.sort_by_key(|(item, _)| list_rank(item));
    let (ordered, origins) = paired.into_iter().unzip();
    *items = ordered;
    origins
}

/// Puts `definition` into the drawing: in place of the one of its name (in any letter case), keeping that one's master and the spelling of its name, or as a new master. The items follow
/// ([`Definition::settle`]) and are numbered, and the masters of their styles are made where the drawing has none. The caller has checked the limits of each item. → whether it
/// replaced one.
pub fn put(doc: &mut Document, mut definition: Definition) -> Result<bool, Problem> {
    check_name(&definition.name).map_err(Problem::bad)?;
    if definition.items.len() > MAX_ITEMS {
        return Err(Problem::bad(format!("a data graphic holds at most {MAX_ITEMS} items")));
    }
    definition.settle();
    if let Some(at) = index_of(doc, &definition.name) {
        let Some(old) = doc.masters.get(at).map(Arc::clone) else { return Err(Problem::failed("the data graphic is not where it was")) };
        if let Some(name) = saved::name_of(&old) {
            definition.name = name.to_owned();
        }
        let held = saved::parse(&old).ok_or_else(|| Problem::failed("the data graphic is not where it was"))?;
        let (origins, next) = number_items(&mut definition.items, Some(&held))?;
        let origins = in_list_order(&mut definition.items, origins);
        let styles = styles_of(doc, &definition)?;
        let mut master = Master::clone(&old);
        saved::write(doc, &mut master, &saved::Plan { definition: &definition, next, old: Some(&held), origins: &origins, styles: &styles })?;
        doc.masters.set(at, Arc::new(master)).map_err(|_| Problem::failed("the data graphic is not where it was"))?;
        return Ok(true);
    }
    if doc.masters.iter().any(|m| [&m.name, &m.name_u].into_iter().flatten().any(|n| same_name(n, &definition.name))) {
        return Err(Problem::failed(format!("the drawing already has a master called `{}`", crate::error::shown(&definition.name))));
    }
    if doc.masters.iter().filter(|m| is_definition(m)).count() >= MAX_DEFINITIONS {
        return Err(Problem::failed(format!("a drawing holds at most {MAX_DEFINITIONS} data graphics")));
    }
    let (origins, next) = number_items(&mut definition.items, None)?;
    let origins = in_list_order(&mut definition.items, origins);
    let styles = styles_of(doc, &definition)?;
    let id = next_master_id(doc)?;
    let unique = free_guid(doc, &format!("data graphic\u{1}{}", definition.name));
    let base = renewed(&format!("data graphic base\u{1}{}", definition.name), 0);
    let mut raw = RawAttrs::new();
    for (key, value) in [
        ("BaseID", base.as_str()),
        ("Hidden", "1"),
        ("MasterType", MASTER_TYPE),
        ("Prompt", ""),
        ("IsCustomName", "1"),
        ("IsCustomNameU", "1"),
        ("IconSize", "0"),
        ("AlignName", "0"),
        ("MatchByName", "0"),
        ("IconUpdate", "0"),
    ] {
        raw.push(key, value);
    }
    let mut master = Master { id, unique_id: Some(Arc::from(unique.as_str())), pattern_flags: Some(0), raw, ..Master::default() };
    saved::write(doc, &mut master, &saved::Plan { definition: &definition, next, old: None, origins: &origins, styles: &styles })?;
    doc.add_master(master)?;
    Ok(false)
}

/// Puts `wanted` into the drawing under its name, or under its name and the lowest number from 2 that is free ("Data - Tasks 2", the form the reference was seen to use), unless the
/// drawing has it under one of those names already. → the name it has.
pub(crate) fn find_or_put(doc: &mut Document, wanted: &Definition) -> Result<String, Problem> {
    let (held, taken) = (definitions(doc), taken_names(doc));
    // At most one try for each name held, and one more.
    for n in 1..=taken.len().saturating_add(1) {
        let name = if n == 1 { wanted.name.clone() } else { format!("{} {n}", wanted.name) };
        if let Some(there) = held.iter().find(|d| same_name(&d.name, &name)) {
            let same = Definition { name: there.name.clone(), ..wanted.clone() };
            if there.same_content(&same) {
                return Ok(same.name);
            }
        } else if !taken.contains(&name.to_lowercase()) {
            put(doc, Definition { name: name.clone(), ..wanted.clone() })?;
            return Ok(name);
        }
    }
    Err(Problem::failed(format!("no name is free for the data graphic `{}`", crate::error::shown(&wanted.name))))
}

#[cfg(test)]
mod tests {
    use diacraft_doc::Document;

    use super::{Definition, Item, ItemType, Member, put, saved_members};
    use crate::draw::data_graphic::style_master;

    #[test]
    fn an_item_moves_among_the_items_that_draw_and_a_color_by_value_item_neither_moves_nor_is_passed() {
        let mut list = Definition::new("Moves");
        list.items = vec![
            Item::new(ItemType::ColorByValue, "{D}"),
            Item::new(ItemType::Text, "{A}"),
            Item::new(ItemType::DataBar, "{B}"),
            Item::new(ItemType::IconSet, "{C}"),
        ];
        let order = |d: &Definition| d.items.iter().map(|i| i.field.clone()).collect::<Vec<_>>();
        assert!(list.move_item(3, 1));
        assert_eq!(order(&list), ["{D}", "{C}", "{A}", "{B}"]);
        assert!(list.move_item(1, 2));
        assert_eq!(order(&list), ["{D}", "{A}", "{C}", "{B}"]);
        // Past the colour item, from it, to the same place and out of the list change nothing.
        for (from, to) in [(1, 0), (0, 2), (0, 0), (2, 2), (9, 1), (1, 9)] {
            assert!(!list.move_item(from, to), "{from} to {to}");
            assert_eq!(order(&list), ["{D}", "{A}", "{C}", "{B}"]);
        }
    }

    /// A draft of Edit Data Graphic, where a new item stands where it was added: a Color by Value item between two that draw.
    #[test]
    fn an_item_that_draws_does_not_take_the_place_of_a_color_by_value_item_added_before_it() {
        let mut draft = Definition::new("Draft");
        draft.items = vec![Item::new(ItemType::IconSet, "{A}"), Item::new(ItemType::ColorByValue, "{B}"), Item::new(ItemType::IconSet, "{C}")];
        let order = |d: &Definition| d.items.iter().map(|i| i.field.clone()).collect::<Vec<_>>();
        for (from, to) in [(0, 1), (1, 0), (1, 2), (2, 1)] {
            assert!(!draft.move_item(from, to), "{from} to {to}");
            assert_eq!(order(&draft), ["{A}", "{B}", "{C}"]);
        }
        // A move from one to the other is made: both draw.
        assert!(draft.move_item(0, 2));
        assert_eq!(order(&draft), ["{B}", "{C}", "{A}"]);
    }

    #[test]
    fn saved_members_are_the_border_and_then_the_items_that_draw_in_the_reverse_of_the_list() {
        let mut d = Document::new_blank();
        let mut definition = Definition::new("Data Graphic");
        definition.show_border = true;
        definition.items =
            vec![Item::new(ItemType::Text, "{Name}"), Item::new(ItemType::ColorByValue, "{Cost}"), Item::new(ItemType::DataBar, "{Progress}")];
        assert!(put(&mut d, definition).is_ok());
        let (text, bar) = (style_master::find(&d, "Text callout"), style_master::find(&d, "Progress bar"));
        assert!(text.is_some() && bar.is_some() && text != bar);
        // The list is Cost, Name, Progress: the Color by Value item stands first and has no member.
        assert_eq!(
            saved_members(&d, "data graphic"),
            Some(vec![
                Member { item: None, style_master: None },
                Member { item: Some(2), style_master: bar },
                Member { item: Some(1), style_master: text },
            ])
        );
        assert_eq!(saved_members(&d, "No such"), None);
    }

    #[test]
    fn saved_members_without_a_border_are_the_items_alone_and_a_definition_of_colours_has_none() {
        let mut d = Document::new_blank();
        let mut definition = Definition::new("Colours");
        definition.items = vec![Item::new(ItemType::ColorByValue, "{Cost}")];
        assert!(put(&mut d, definition).is_ok());
        assert_eq!(saved_members(&d, "Colours"), Some(Vec::new()));
    }
}

#[cfg(kani)]
mod kani_proofs {
    //! Kani and the order and numbers of a definition's items. **Not proved here:**
    //!
    //! * `in_list_order` (the same items, each with its origin, the Color by Value items first and among them by number, ties in the order they came in). Its
    //!   harness over three items failed on an order the real code cannot give. Kani 0.68 gets `<` on symbolic `bool`s wrong (a harness of std alone fails: for `false` and
    //!   `true` it finds `x < y` false), and `list_rank` gives `sort_by_key` keys of `(bool, u32)`, so the sort comes out unsorted under Kani;
    //! * `number_items` (numbers different and not 0, the next number above them all). It keeps the numbers it has seen in a `HashSet`, which draws its keys at random by
    //!   a system call Kani does not model; and the definition it numbers against is read from a master's shapes.
    //!
    //! A unit test of each law, with items of every type and numbers at the limits, would hold what Kani cannot here.
    //!
    //! Adds:
    //!
    //! * `a_move_among_2_items_..` and `a_move_among_3_items_..` ([`Definition::move_item`]): for a list of two or three items of any types in any order,
    //!   and any two places (every place of the list, the place after it and the last `usize`), the move is made exactly when the places differ and an item that draws
    //!   stands at each, and it is then the move of that one item from the first place to the second, the others keeping their order; else nothing changes. A list whose
    //!   Color by Value items are first keeps them first. The items are told apart by their numbers and carry no text. The places are walked one by one as constants: the
    //!   first form, with the places outside the list any `usize`, ran CBMC out of memory (20 GB) for two and three items, as `remove` and `insert` at a symbolic place of a
    //!   `Vec` of large items is K10's out-of-reach shape. By reading, `move_item` uses a place only to look up the item there and in `from == to`, so every place past the
    //!   list acts as the place after it.
    //!   Two items take 17 s and three 43 s alone; four ran past 600 s, under the law of the old order, and was taken out.
    //!   The command `data_graphic.item_move` hands it a definition read from its master, whose Color by Value items are first (`saved::parse`). Edit Data Graphic hands it
    //!   a draft, where a new item stands where it was added until the definition is written, so a Color by Value item may stand after one that draws; its arrows move an
    //!   item by one place.
    //! * `an_icon_set_uses_two_to_five_rules_and_starts_them_as_equals` ([`rule_rows`], [`initial_rules`]): for each of the eighteen sets and a name that is
    //!   none of them, two to five rows; a new item's five rules are `equals` for those rows and not used after them, none with an operand, so none [`Rule::is_used`].
    //! * `a_rule_is_used_when_it_compares_and_has_an_operand` ([`Rule::is_used`]): for every operator and every operand kind, given or blank.
    //!
    //! Called: `Definition::move_item(&mut self, usize, usize) -> bool`, `rule_rows(&str) -> usize`, `initial_rules(&str) -> Vec<Rule>`, `Rule::is_used(&self) -> bool`,
    //! the fields of `Item`, `Rule` and `Operand`, `ItemType::ALL`, `Operator::ALL`, `OperandKind::ALL` and `ICON_STYLES`.

    use super::{
        ColoringMethod, Definition, ICON_STYLES, Item, ItemType, Operand, OperandKind, Operator, Position, RULES, Rule, initial_rules, rule_rows,
    };

    /// Any of the four item types.
    fn any_kind() -> ItemType {
        let pick: u8 = kani::any();
        kani::assume(pick < 4);
        ItemType::ALL[usize::from(pick)]
    }

    /// An item of `kind` numbered `number` that holds no text and no list.
    fn bare(kind: ItemType, number: u32) -> Item {
        Item {
            kind,
            field: String::new(),
            style: String::new(),
            details: Vec::new(),
            rules: Vec::new(),
            coloring: ColoringMethod::Unique,
            assignments: Vec::new(),
            other_assignments: Vec::new(),
            use_default_position: true,
            position: Position::default(),
            tag: String::new(),
            number,
        }
    }

    /// A definition of the items of `kinds`, numbered 1 up in their order.
    fn listing<const N: usize>(kinds: &[ItemType; N]) -> Definition {
        let mut list = Definition::new("");
        list.items = Vec::with_capacity(N);
        let mut at = 0;
        while at < N {
            list.items.push(bare(kinds[at], at as u32 + 1));
            at += 1;
        }
        list
    }

    /// Whether no Color by Value item stands after an item that draws, in a list of items of the types `kinds`.
    fn colours_first(kinds: impl Iterator<Item = ItemType>) -> bool {
        let mut seen_drawn = false;
        for kind in kinds {
            if kind != ItemType::ColorByValue {
                seen_drawn = true;
            } else if seen_drawn {
                return false;
            }
        }
        true
    }

    /// The numbers of a list of `N` items numbered 1 up after the item at `from` is moved to `to`.
    fn moved<const N: usize>(from: usize, to: usize) -> [u32; N] {
        let mut order = [0_u32; N];
        let mut at = 0;
        while at < N {
            order[at] = at as u32 + 1;
            at += 1;
        }
        let item = order[from];
        let mut at = from;
        while at < to {
            order[at] = order[at + 1];
            at += 1;
        }
        while at > to {
            order[at] = order[at - 1];
            at -= 1;
        }
        order[to] = item;
        order
    }

    /// The items of `list` are those of `kinds`, numbered 1 up, in the order `order`.
    fn holds<const N: usize>(list: &Definition, kinds: &[ItemType; N], order: &[u32; N]) {
        assert_eq!(list.items.len(), N);
        let mut at = 0;
        while at < N {
            let number = order[at];
            assert_eq!(list.items[at].number, number);
            assert!(list.items[at].kind == kinds[number as usize - 1]);
            at += 1;
        }
    }

    macro_rules! a_move_among {
        ($name:ident, $n:literal, $unwind:literal) => {
            #[kani::proof]
            #[kani::unwind($unwind)]
            fn $name() {
                let mut kinds = [ItemType::Text; $n];
                let mut at = 0;
                while at < $n {
                    kinds[at] = any_kind();
                    at += 1;
                }
                let draws = |at: usize| at < $n && kinds[at] != ItemType::ColorByValue;
                let settled = colours_first(kinds.iter().copied());
                let unmoved = moved::<$n>(0, 0);
                // Every place of the list, the place after it and the last `usize`.
                let mut places = [usize::MAX; $n + 2];
                let mut at = 0;
                while at <= $n {
                    places[at] = at;
                    at += 1;
                }
                let mut moved_unsettled = false;
                for from in places {
                    for to in places {
                        let mut list = listing(&kinds);
                        let made = list.move_item(from, to);
                        assert_eq!(made, (from != to) & draws(from) & draws(to));
                        holds(&list, &kinds, &if made { moved::<$n>(from, to) } else { unmoved });
                        if settled {
                            assert!(colours_first(list.items.iter().map(|item| item.kind)));
                        }
                        kani::cover!(made & (from > to), "a move up");
                        kani::cover!(made & (from < to), "a move down");
                        kani::cover!(!made & settled & (from < $n) & (to < $n) & (from != to), "a move of a colour item, or to the place of one");
                        kani::cover!(!made & (from == usize::MAX), "a place far past the list");
                        moved_unsettled |= made & !settled;
                        std::mem::forget(list);
                    }
                }
                // Two items cannot hold a colour item after one that draws and still move.
                if $n >= 3 {
                    kani::cover!(moved_unsettled, "a move in a list with a colour item after one that draws");
                }
            }
        };
    }

    a_move_among!(a_move_among_2_items_is_the_move_of_one_that_draws_among_those_that_draw, 2, 6);
    a_move_among!(a_move_among_3_items_is_the_move_of_one_that_draws_among_those_that_draw, 3, 7);

    /// The unwind covers the compare of a name with "Icon set 1", ten bytes.
    #[kani::proof]
    #[kani::unwind(12)]
    fn an_icon_set_uses_two_to_five_rules_and_starts_them_as_equals() {
        const OTHERS: [&str; 3] = ["", "icon set 1", "Icon set 5"];
        let pick: usize = kani::any();
        kani::assume(pick < ICON_STYLES.len() + OTHERS.len());
        let style = if pick < ICON_STYLES.len() { ICON_STYLES[pick] } else { OTHERS[pick - ICON_STYLES.len()] };
        let rows = rule_rows(style);
        assert!((2..=RULES).contains(&rows));
        let rules = initial_rules(style);
        assert_eq!(rules.len(), RULES);
        let mut at = 0;
        while at < RULES {
            let rule = &rules[at];
            assert!(rule.operator == if at < rows { Operator::Equals } else { Operator::NotUsed });
            assert!(rule.first.is_none() & rule.second.is_none());
            assert!(!rule.is_used());
            at += 1;
        }
        std::mem::forget(rules);
        kani::cover!(rows == 2, "two rules");
        kani::cover!(rows == 3, "three rules");
        kani::cover!(rows == 4, "four rules");
        kani::cover!((rows == RULES) & (pick < ICON_STYLES.len()), "a set of five");
        kani::cover!((rows == RULES) & (pick >= ICON_STYLES.len()), "a name that is no set");
    }

    /// No operand, or one of any kind with no text.
    fn any_operand() -> Option<Operand> {
        let pick: u8 = kani::any();
        kani::assume(pick <= 4);
        OperandKind::ALL.get(usize::from(pick)).map(|kind| Operand { kind: *kind, text: String::new() })
    }

    #[kani::proof]
    fn a_rule_is_used_when_it_compares_and_has_an_operand() {
        let pick: usize = kani::any();
        kani::assume(pick < Operator::ALL.len());
        let operator = Operator::ALL[pick];
        let rule = Rule { operator, first: any_operand(), second: any_operand() };
        let given = rule.first.is_some() | rule.second.is_some();
        assert_eq!(rule.is_used(), (operator != Operator::NotUsed) & given);
        kani::cover!(rule.is_used() & rule.first.is_none(), "used by its second operand alone");
        kani::cover!(!rule.is_used() & given, "an operand but not used");
        std::mem::forget(rule);
    }
}
