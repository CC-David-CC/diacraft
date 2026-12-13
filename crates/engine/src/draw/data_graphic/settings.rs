//! The settings of an item that its style reads, by name in any letter case. A setting that is missing, or whose text is not what the
//! setting takes (a file may hold anything), has its default.
//!
//! The **Details of a style** are the hidden Shape Data rows the reference saves: [`Detail`] holds each one's row name, caption, type, editor kind, choices and default, and
//! [`TEXT_CALLOUT`] and [`DATA_BAR`] are its two tables. The other Text styles list their rows in [`super::text_styles`]. A style whose rows are not read takes the settings gives it,
//! or none: the other twelve Data Bar styles list the Details reads, in rows whose names are DiaCraft's own where no name was read (only Progress bar's ten
//! rows have theirs).

use super::bar_styles::NOT_USED;
use super::definition::{Item, ItemType};
use super::text_styles;
use crate::stencil::Units;

/// How far a Callout Offset of Left or Right moves its item on a drawing in US units, in inches of paper: 1/8 in.
const OFFSET_US: f64 = 0.125;
/// How far a Callout Offset of Left or Right moves its item on a metric drawing, in inches of paper: 3 mm.
const OFFSET_METRIC: f64 = 3.0 / 25.4;

/// How far one step of a Callout Offset, a Heading's Horizontal Offset or its Vertical Offset moves its item, in inches of paper: the same for every style that has one, and by the units
/// of the page the item is drawn on ([`Units::of_page`]): 1/8 in on a US drawing and 3 mm on a metric one.
pub(super) fn offset_amount(units: Units) -> f64 {
    match units {
        Units::Us => OFFSET_US,
        Units::Metric => OFFSET_METRIC,
    }
}

/// What a detail takes: the number its `Type` cell holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Takes {
    Text,
    List,
    Number,
    /// A number the reference shows as a size of letters: the cell holds it in inches.
    Points,
    YesOrNo,
}

impl Takes {
    /// The `Type` cell.
    pub(super) fn type_code(self) -> u8 {
        match self {
            Takes::Text => 0,
            Takes::List => 1,
            Takes::Number | Takes::Points => 2,
            Takes::YesOrNo => 3,
        }
    }
}

/// One setting of a style, as the reference saves it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Detail {
    /// The name of its Shape Data row.
    pub row: &'static str,
    /// Its caption in Details, which is the row's `Label` and the name the model keeps it by.
    pub caption: &'static str,
    pub takes: Takes,
    /// What the style master's `Prompt` says: the kind of editor.
    pub editor: &'static str,
    /// The choices of a list, in the order the `Format` cell lists them.
    pub choices: &'static [&'static str],
    /// The value a new item has, as the model writes it.
    pub default: &'static str,
}

/// A detail with no choices.
const fn plain(row: &'static str, caption: &'static str, takes: Takes, editor: &'static str, default: &'static str) -> Detail {
    Detail { row, caption, takes, editor, choices: &[], default }
}

/// A detail that is one of a list.
const fn list(row: &'static str, caption: &'static str, choices: &'static [&'static str], default: &'static str) -> Detail {
    Detail { row, caption, takes: Takes::List, editor: "List", choices, default }
}

const OFFSET: Detail = list("msvCalloutPropOffset", "Callout Offset", &["Left", "None", "Right"], "None");
const WIDTH: Detail = plain("msvCalloutPropWidth", "Callout Width", Takes::Number, "Number", "0");
const MIN: Detail = plain("msvCalloutPropMin", "Minimum Value", Takes::Number, "Number", "0");
const MAX: Detail = plain("msvCalloutPropMax", "Maximum Value", Takes::Number, "Number", "100");
const VALUE_FORMAT: Detail = plain("msvCalloutPropValueFormat", "Value Format", Takes::Text, "Format", "");
const VALUE_SIZE: Detail = value_size("8 pt");
const LABEL: Detail = plain("msvCalloutPropLabel", "Label", Takes::Text, "String", "Default");
const LABEL_SIZE: Detail = label_size("8 pt");

/// Value Font Size, which a new item has as `default`.
const fn value_size(default: &'static str) -> Detail {
    plain("msvCalloutPropValueSize", "Value Font Size", Takes::Points, "Font", default)
}

/// Label Font Size, which a new item has as `default`.
const fn label_size(default: &'static str) -> Detail {
    plain("msvCalloutPropLabelSize", "Label Font Size", Takes::Points, "Font", default)
}
/// The places the words of a data bar can stand.
const BAR_PLACES: &[&str] = &["Not Shown", "Left", "Right", "Top", "Bottom", "Interior"];

/// Value Position, which a new item has as `default`.
const fn value_at(default: &'static str) -> Detail {
    list("msvCalloutPropValuePosition", "Value Position", BAR_PLACES, default)
}

/// Label Position, which a new item has as `default`.
const fn label_at(default: &'static str) -> Detail {
    list("msvCalloutPropLabelPosition", "Label Position", BAR_PLACES, default)
}

/// The Details of Text callout, in the order the file holds them.
pub(super) const TEXT_CALLOUT: [Detail; 10] = [
    Detail { row: "msvCalloutPropShowValue", caption: "Show Value", takes: Takes::YesOrNo, editor: "Bool", choices: &["Yes", "No"], default: "Yes" },
    VALUE_FORMAT,
    VALUE_SIZE,
    list(
        "msvCalloutPropLabelPosition",
        "Label Position",
        &["Not Shown", "Left of Value", "Right of Value", "Above Value", "Below Value"],
        "Left of Value",
    ),
    LABEL,
    LABEL_SIZE,
    list("msvCalloutPropBorder", "Border Type", &["None", "Bottom", "Outline"], "Bottom"),
    list("msvCalloutPropFill", "Fill Type", &["None", "Filled"], "None"),
    OFFSET,
    WIDTH,
];

/// The Details of Progress bar (the ten rows of Data bar 1), in the order the file holds them.
pub(super) const DATA_BAR: [Detail; 10] =
    [MIN, MAX, value_at("Interior"), VALUE_FORMAT, VALUE_SIZE, label_at("Top"), LABEL, LABEL_SIZE, OFFSET, WIDTH];

/// The Details of DiaCraft's four number designs: the ends of the range.
const NUMBER_DESIGN: [Detail; 2] = [MIN, MAX];

// The Details of the twelve other Data Bar styles, in the order each style lists them. The names of the rows below that Progress bar does not have are DiaCraft's.
const HEIGHT: Detail = plain("msvCalloutPropHeight", "Callout Height", Takes::Number, "Number", "0");
const LABEL_1: Detail = plain("msvCalloutPropLabel1", "Label 1", Takes::Text, "String", "Default");
const LABEL_2: Detail = plain("msvCalloutPropLabel2", "Label 2", Takes::Text, "String", "Default");
const LABEL_3: Detail = plain("msvCalloutPropLabel3", "Label 3", Takes::Text, "String", "Default");
const LABEL_4: Detail = plain("msvCalloutPropLabel4", "Label 4", Takes::Text, "String", "Default");
const LABEL_5: Detail = plain("msvCalloutPropLabel5", "Label 5", Takes::Text, "String", "Default");
const FIELD_2: Detail = plain("msvCalloutPropField2", "Field 2", Takes::Text, "String", NOT_USED);
const FIELD_3: Detail = plain("msvCalloutPropField3", "Field 3", Takes::Text, "String", NOT_USED);
const FIELD_4: Detail = plain("msvCalloutPropField4", "Field 4", Takes::Text, "String", NOT_USED);
const FIELD_5: Detail = plain("msvCalloutPropField5", "Field 5", Takes::Text, "String", NOT_USED);

/// The rows the Data Bar styles have that Progress bar does not.
const BAR_MORE: [Detail; 10] = [HEIGHT, LABEL_1, LABEL_2, LABEL_3, LABEL_4, LABEL_5, FIELD_2, FIELD_3, FIELD_4, FIELD_5];

/// Data bar 1 and Speedometer.
const BAR_1: [Detail; 10] = [MIN, MAX, VALUE_FORMAT, VALUE_SIZE, LABEL, LABEL_SIZE, OFFSET, WIDTH, value_at("Interior"), label_at("Top")];
const BAR_2: [Detail; 10] =
    [MIN, MAX, VALUE_FORMAT, value_size("14 pt"), LABEL, label_size("6 pt"), value_at("Left"), label_at("Left"), OFFSET, WIDTH];
const BAR_3: [Detail; 10] =
    [MIN, MAX, VALUE_FORMAT, value_size("6 pt"), LABEL, label_size("6 pt"), OFFSET, WIDTH, value_at("Interior"), label_at("Left")];
const BAR_4: [Detail; 10] = [MIN, MAX, VALUE_FORMAT, VALUE_SIZE, LABEL, LABEL_SIZE, OFFSET, WIDTH, label_at("Top"), value_at("Not Shown")];
const CIRCLE: [Detail; 10] = [MIN, MAX, VALUE_FORMAT, VALUE_SIZE, LABEL, LABEL_SIZE, label_at("Bottom"), value_at("Right"), OFFSET, HEIGHT];
const STARS: [Detail; 10] = [MIN, MAX, VALUE_FORMAT, VALUE_SIZE, LABEL, LABEL_SIZE, OFFSET, WIDTH, value_at("Not Shown"), label_at("Top")];
const GRAPH: [Detail; 18] = [
    MIN,
    MAX,
    VALUE_FORMAT,
    VALUE_SIZE,
    LABEL_SIZE,
    HEIGHT,
    value_at("Interior"),
    label_at("Not Shown"),
    OFFSET,
    LABEL_1,
    FIELD_2,
    LABEL_2,
    FIELD_3,
    LABEL_3,
    FIELD_4,
    LABEL_4,
    FIELD_5,
    LABEL_5,
];
const PEOPLE: [Detail; 16] = [
    VALUE_FORMAT,
    VALUE_SIZE,
    LABEL_SIZE,
    OFFSET,
    LABEL_1,
    FIELD_2,
    LABEL_2,
    FIELD_3,
    LABEL_3,
    FIELD_4,
    LABEL_4,
    FIELD_5,
    LABEL_5,
    value_at("Interior"),
    label_at("Not Shown"),
    WIDTH,
];
const THERMOMETER: [Detail; 16] = [
    VALUE_FORMAT,
    VALUE_SIZE,
    LABEL_SIZE,
    LABEL_1,
    FIELD_2,
    LABEL_2,
    FIELD_3,
    LABEL_3,
    FIELD_4,
    LABEL_4,
    FIELD_5,
    LABEL_5,
    value_at("Interior"),
    label_at("Not Shown"),
    OFFSET,
    HEIGHT,
];

/// The Details of the Data Bar style `style` of the reference (the thirteen names); `None` for another.
pub(super) fn bar_table(style: &str) -> Option<&'static [Detail]> {
    Some(match style {
        "Progress bar" => &DATA_BAR,
        "Data bar 1" | "Speedometer" => &BAR_1,
        "Data bar 2" => &BAR_2,
        "Data bar 3" => &BAR_3,
        "Data bar 4" => &BAR_4,
        "Progress circle" => &CIRCLE,
        "Star rating" => &STARS,
        "Multi-bar graph" => &GRAPH,
        "People rating" | "Stacked bar 1" => &PEOPLE,
        "Thermometer" | "Stacked bar 2" => &THERMOMETER,
        _ => return None,
    })
}

/// The Details the style `style` of the type `kind` starts with; none for a style whose rows are not known.
pub(super) fn table(kind: ItemType, style: &str) -> &'static [Detail] {
    match (kind, style) {
        (ItemType::Text, "Text callout") => &TEXT_CALLOUT,
        (ItemType::Text, style) => text_styles::table(style),
        (ItemType::DataBar, "Estuary Gauge" | "Ink Reservoir" | "Tidal Orbit" | "Harbor Dial") => &NUMBER_DESIGN,
        (ItemType::DataBar, style) => bar_table(style).unwrap_or(&[]),
        _ => &[],
    }
}

/// The setting called `caption`, in any letter case, among those of the type `kind`: whatever style an item has, a setting of a known name is saved in its known row.
pub(super) fn of_caption(kind: ItemType, caption: &str) -> Option<&'static Detail> {
    let (rows, more): (&'static [Detail], &'static [Detail]) = match kind {
        ItemType::Text => (&TEXT_CALLOUT, &text_styles::OWN_ROWS),
        ItemType::DataBar => (&DATA_BAR, &BAR_MORE),
        ItemType::IconSet | ItemType::ColorByValue => (&[], &[]),
    };
    rows.iter().chain(more).find(|d| d.caption.eq_ignore_ascii_case(caption))
}

/// The text of the setting `name`, if the item holds it.
pub(super) fn text<'a>(item: &'a Item, name: &str) -> Option<&'a str> {
    item.details.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.trim())
}

/// Whether the setting `name` is `word`, in any letter case.
pub(super) fn is(item: &Item, name: &str, word: &str) -> bool {
    text(item, name).is_some_and(|v| v.eq_ignore_ascii_case(word))
}

/// The one of `choices` the setting `name` names, in any letter case, else the first.
pub(super) fn choice<'a>(item: &Item, name: &str, choices: &[&'a str]) -> &'a str {
    let held = text(item, name);
    held.and_then(|v| choices.iter().find(|c| c.eq_ignore_ascii_case(v))).or_else(|| choices.first()).copied().unwrap_or_default()
}

/// A number that may end in `unit` (`in`, `pt`), in any letter case.
fn number_in<'a>(text: &'a str, unit: &str) -> Option<&'a str> {
    let cut = text.len().checked_sub(unit.len())?;
    let (number, end) = (text.get(..cut)?, text.get(cut..)?);
    end.eq_ignore_ascii_case(unit).then(|| number.trim_end())
}

fn decimal(text: &str) -> Option<f64> {
    diacraft_calc::parse_decimal(text).filter(|n| n.is_finite())
}

/// A length in inches of paper: a number in inches, or in points where it ends in `pt`; held between `least` and `most`.
pub(super) fn inches(item: &Item, name: &str, otherwise: f64, (least, most): (f64, f64)) -> f64 {
    let read = text(item, name).and_then(|v| match number_in(v, "pt") {
        Some(points) => decimal(points).map(|n| n / 72.0),
        None => decimal(number_in(v, "in").unwrap_or(v)),
    });
    read.unwrap_or(otherwise).clamp(least, most)
}

/// Which way the item stands from its place, in steps of [`offset_amount`]: 1 to the right, -1 to the left, 0 where its Callout Offset is `None`, which it is unless it says `Left` or `Right`.
pub(super) fn callout_way(item: &Item) -> f64 {
    match choice(item, "Callout Offset", &["None", "Left", "Right"]) {
        "Left" => -1.0,
        "Right" => 1.0,
        _ => 0.0,
    }
}

/// A size of letters in points: a number, with or without `pt` after it; held between 1 and 200.
pub(super) fn points(item: &Item, name: &str, otherwise: f64) -> f64 {
    let read = text(item, name).and_then(|v| decimal(number_in(v, "pt").unwrap_or(v)));
    read.unwrap_or(otherwise).clamp(1.0, 200.0)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn with(value: &str) -> Item {
        let mut item = Item::new(ItemType::Text, "{A}");
        item.details = vec![("Callout Width".to_owned(), value.to_owned())];
        item
    }

    #[test]
    fn a_length_is_in_inches_unless_it_says_points_and_is_held_in_its_bounds() {
        for (text, want) in
            [("0.5", 0.5), ("0.5 in", 0.5), ("0.5IN", 0.5), ("36 pt", 0.5), ("-1", -1.0), ("900", 20.0), ("wide", 0.25), ("", 0.25), ("µ", 0.25)]
        {
            assert_eq!(inches(&with(text), "callout width", 0.25, (-20.0, 20.0)), want, "{text:?}");
        }
    }

    #[test]
    fn a_size_of_letters_is_in_points() {
        for (text, want) in [("8 pt", 8.0), ("12pt", 12.0), ("10", 10.0), ("0", 1.0), ("1000 pt", 200.0), ("big", 8.0), ("é", 8.0)] {
            assert_eq!(points(&with(text), "Callout Width", 8.0), want, "{text:?}");
        }
    }

    #[test]
    fn an_offset_is_one_of_three_words() {
        for (text, want) in [("Left", -1.0), ("right", 1.0), ("None", 0.0), ("", 0.0), ("0.5 in", 0.0), ("é", 0.0)] {
            let mut item = Item::new(ItemType::Text, "{A}");
            item.details = vec![("Callout Offset".to_owned(), text.to_owned())];
            assert_eq!(callout_way(&item), want, "{text:?}");
        }
    }

    #[test]
    fn the_amount_of_an_offset_is_an_eighth_of_an_inch_on_a_us_drawing_and_3_mm_on_a_metric_one() {
        assert_eq!(offset_amount(Units::Us), 0.125);
        assert!((offset_amount(Units::Metric) * 25.4 - 3.0).abs() < 1.0e-12);
        assert!((offset_amount(Units::Metric) - 0.118_110_236_220_472_45).abs() < 1.0e-15);
    }

    #[test]
    fn a_table_has_each_row_and_caption_once_and_every_list_its_default_among_its_choices() {
        let more =
            [&BAR_1[..], &BAR_2[..], &BAR_3[..], &BAR_4[..], &CIRCLE[..], &STARS[..], &GRAPH[..], &PEOPLE[..], &THERMOMETER[..], &BAR_MORE[..]];
        for table in [&TEXT_CALLOUT[..], &DATA_BAR[..], &NUMBER_DESIGN[..]].into_iter().chain(more) {
            for (n, detail) in table.iter().enumerate() {
                assert!(table.iter().skip(n + 1).all(|d| d.row != detail.row && d.caption != detail.caption), "{}", detail.caption);
                assert!(detail.choices.is_empty() || detail.choices.contains(&detail.default), "{}", detail.caption);
            }
        }
        assert_eq!(of_caption(ItemType::Text, "fill type").map(|d| d.row), Some("msvCalloutPropFill"));
        assert_eq!(of_caption(ItemType::DataBar, "Minimum Value").map(|d| d.row), Some("msvCalloutPropMin"));
        assert!(of_caption(ItemType::IconSet, "Label").is_none());
    }
}
