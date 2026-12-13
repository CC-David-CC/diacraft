//! What a gallery tile gives a field: an item of one type and style, and the colour rows a Color by Value item starts
//! with. [`data_fields::give`](super::data_fields::give) puts it on shapes; `data_graphic.field` with `type` or `style` is its command.
//!
//! * F1739; ours where the reference is unread. A tile gives the field an item of its type and style on the shapes meant. A shape whose data graphic has an item of
//!   that type on the field gets the style in its place: the item keeps its number and its position, and its details and rules start as the style's. A shape that has none gets a new item,
//!   and an item of another type on the field stays. A shape that has the item already, with that style, is left as it is, so an item the person changed is not reset by the same tile.
//! * Our rule. A Color by Value item a tile gives starts with colours: for the method of ranges four ranges, 75 to 100, 50 to 75, 25 to 50 and 0 to 25, each with
//!   no fill, and for the method of unique values one row for each value the shapes meant hold in the field, the first [`MAX_VALUE_ROWS`] of them in ascending order and the letter case not told
//!   apart, each with the next of the colours the generator offers ([`offered_fill`]) as the THEME of an RGB colour. The tile names the method (the census's two tiles); without one, a field of
//!   numbers has ranges and any other field unique values. A shape that has a Color by Value item of the field with that method is left as it is; with the other method the item starts again
//!   with the colours of the method.

use super::colour::offered_fill;
use super::definition::{Assignment, ColoringMethod, Item, ItemType, Matches, default_details};
use crate::draw::Problem;
use crate::error::shown;

/// The four ranges a Color by Value item of numbers starts with: bottom and top.
const NEW_RANGES: [(&str, &str); 4] = [("75", "100"), ("50", "75"), ("25", "50"), ("0", "25")];
/// The most rows of values a new Color by Value item of a text field has.
pub const MAX_VALUE_ROWS: usize = 12;

/// The type and style of the item a tile gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Look {
    pub kind: ItemType,
    /// The style, as the style table names it; empty for Color by Value.
    pub style: String,
    /// The method of a Color by Value item; `None` lets the field say (numbers have ranges).
    pub coloring: Option<ColoringMethod>,
}

impl Look {
    /// The look the words of a call name: a `style` alone names its type, a `kind` alone takes the type's default style, and both must agree. `coloring` goes with Color by Value alone.
    pub fn parse(kind: Option<ItemType>, style: Option<&str>, coloring: Option<ColoringMethod>) -> Result<Look, Problem> {
        let look = Look::named(kind, style)?;
        if coloring.is_some() && look.kind != ItemType::ColorByValue {
            return Err(Problem::bad("`coloring_method` goes with the type color_by_value"));
        }
        Ok(Look { coloring, ..look })
    }

    fn named(kind: Option<ItemType>, style: Option<&str>) -> Result<Look, Problem> {
        let style = style.map(str::trim).filter(|s| !s.is_empty());
        let Some(style) = style else {
            let kind = kind.ok_or_else(|| Problem::bad("give `type`, `style` or both"))?;
            return Ok(Look { kind, style: kind.default_style().to_owned(), coloring: None });
        };
        let found = ItemType::ALL
            .into_iter()
            .find_map(|k| k.styles().iter().find(|s| s.eq_ignore_ascii_case(style)).map(|s| (k, (*s).to_owned())))
            .ok_or_else(|| Problem::bad(format!("there is no data graphic style `{}`", shown(style))))?;
        match kind {
            Some(kind) if kind != found.0 => Err(Problem::bad(format!("`{}` is not a style of the type {}", found.1, kind.word()))),
            _ => Ok(Look { kind: found.0, style: found.1, coloring: None }),
        }
    }

    /// The item the look gives the field labelled `label`: the style's details, and for Color by Value its starting colours (`number`: the shapes hold the field as numbers; `values`: the
    /// values they hold in it).
    pub fn item(&self, label: &str, number: bool, values: &[String]) -> Item {
        let mut item = Item::new(self.kind, &format!("{{{label}}}"));
        if self.kind == ItemType::ColorByValue {
            (item.coloring, item.assignments) =
                colours(self.coloring.unwrap_or(if number { ColoringMethod::Range } else { ColoringMethod::Unique }), values);
            return item;
        }
        if item.style != self.style {
            item.details = default_details(self.kind, &self.style).iter().map(|&(name, value)| (name.to_owned(), value.to_owned())).collect();
            item.style.clone_from(&self.style);
        }
        item
    }
}

/// The values of a field in the order a new Color by Value item lists its rows: ascending, the letter case not told apart.
fn ascending(values: &[String]) -> Vec<String> {
    let mut out = values.to_vec();
    out.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()).then_with(|| a.cmp(b)));
    out
}

/// The method and rows a new Color by Value item starts with: four ranges with no fill, or a row for each value in ascending order with the generator's next colour
/// ([`offered_fill`]).
fn colours(method: ColoringMethod, values: &[String]) -> (ColoringMethod, Vec<Assignment>) {
    if method == ColoringMethod::Range {
        let rows = NEW_RANGES
            .iter()
            .map(|(from, to)| Assignment {
                matches: Matches::Range { from: (*from).to_owned(), to: (*to).to_owned() },
                fill: String::new(),
                text_color: None,
            })
            .collect();
        return (ColoringMethod::Range, rows);
    }
    let rows = ascending(values)
        .into_iter()
        .take(MAX_VALUE_ROWS)
        .enumerate()
        .map(|(n, value)| Assignment { matches: Matches::Value(value), fill: offered_fill(n.saturating_add(1)), text_color: None })
        .collect();
    (ColoringMethod::Unique, rows)
}

/// The distinct values of `values` that are not blank, in the order they come.
pub fn distinct(values: impl Iterator<Item = String>) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    values.filter(|v| !v.trim().is_empty() && seen.insert(v.clone())).collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn a_style_alone_names_its_type_and_a_type_alone_takes_its_default_style() {
        let look = Look::parse(None, Some("progress BAR"), None).unwrap();
        assert_eq!((look.kind, look.style.as_str()), (ItemType::DataBar, "Progress bar"));
        let look = Look::parse(Some(ItemType::IconSet), None, None).unwrap();
        assert_eq!((look.kind, look.style.as_str()), (ItemType::IconSet, "Boxes"));
        let look = Look::parse(Some(ItemType::ColorByValue), Some(""), Some(ColoringMethod::Range)).unwrap();
        assert_eq!((look.kind, look.style.as_str(), look.coloring), (ItemType::ColorByValue, "", Some(ColoringMethod::Range)));
        assert!(Look::parse(None, None, None).is_err());
        assert!(Look::parse(Some(ItemType::Text), Some("Progress bar"), None).is_err());
        assert!(Look::parse(None, Some("no such style"), None).is_err());
        assert!(Look::parse(Some(ItemType::Text), None, Some(ColoringMethod::Unique)).is_err(), "a method goes with Color by Value alone");
    }

    #[test]
    fn a_colour_item_of_ranges_has_four_with_no_fill_and_of_unique_values_a_row_for_each_value_ascending_with_the_generators_colours() {
        let (method, rows) = colours(ColoringMethod::Range, &[]);
        assert_eq!((method, rows.len()), (ColoringMethod::Range, 4));
        assert!(rows.iter().all(|r| r.fill.is_empty()), "a range row has no fill");
        let values: Vec<String> = ["On", "Off", "On", " ", "Idle"].iter().map(|s| (*s).to_owned()).collect();
        let (method, rows) = colours(ColoringMethod::Unique, &distinct(values.into_iter()));
        assert_eq!(method, ColoringMethod::Unique);
        let matches: Vec<&Matches> = rows.iter().map(|r| &r.matches).collect();
        assert_eq!(matches, [&Matches::Value("Idle".to_owned()), &Matches::Value("Off".to_owned()), &Matches::Value("On".to_owned())]);
        let fills: Vec<&str> = rows.iter().map(|r| r.fill.as_str()).collect();
        let want: Vec<String> = (1..=3).map(offered_fill).collect();
        assert_eq!(fills, want, "the generator's first three in the reference's form");
        assert_eq!(fills[0], "Theme(RGB(191, 64, 64))");
        let many: Vec<String> = (0..40).map(|n| n.to_string()).collect();
        assert_eq!(colours(ColoringMethod::Unique, &many).1.len(), MAX_VALUE_ROWS);
    }
}
