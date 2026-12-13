//! The data graphic of the shapes made from rows dropped on the page.
//!
//! **What was read** (census, 2026-12-13): rows of a data set of the columns Part (text), Qty (number), Due (date) and Price (number), dropped on blank paper, made shapes
//! that each showed a Progress bar for Price and Flags for Part, one row alone and three together alike: a red flag for Bolt, an orange one for Nut and a yellow one for Washer, the first
//! three icons of the set for the first three values of Part in the order of the rows. The four shapes shared one data graphic, "Data - Parts", of two items in this order: the icon set at its
//! own position, Right and Top, with the rules equals Bolt, equals Nut, equals Washer and twice [Not Used], and the data bar at the default
//! position, from 0 to 2 for the prices 1.25, 0.75 and 0.10.
//!
//! **What DiaCraft makes of it** (the owner's ruling (a), 2026-12-13): the shapes of a data set share one data graphic of the drawing, called after it, "Data - Parts". Its items are
//!
//! 1. the icon set **Flags** on the first shown column of text, at Right and Top, a flag for each of the first five values the column has, in the order of the rows: red, orange, yellow, green
//!    and blue. A row with another value shows no flag; and
//! 2. a **Progress bar** of the last shown column of numbers or amounts of money, at the default position, from 0 to the column's greatest value rounded up to a whole number. A column with no
//!    value above 0 has a bar to 100.
//!
//! A data set with neither column gives its shapes no data graphic. **Ours**, not read: the rule behind the bar's end (0 to 2 also fits the next step of 1, 2 or 5), what a data set with more
//! than five values in the column shows, and which columns a data set of another make-up shows.

use diacraft_doc::MAX_NAME_CHARS;
use diacraft_doc::data_sets::{Column, ColumnType, DataSet};

use super::super::data_graphic::data_fields::usable;
use super::super::data_graphic::definition::{
    self, Definition, Horizontal, Item, ItemType, MAX_VALUE_CHARS, Operand, OperandKind, Operator, Position, RULES, Rule, Vertical,
};
use super::super::data_graphic::look::distinct;

/// The icon set of the first column of text.
const FLAGS: &str = "Flags";
/// The detail of a Progress bar that says where it ends.
const BAR_END: &str = "Maximum Value";
/// What the name of the data graphic puts before the data set's.
const NAME_START: &str = "Data - ";
/// The room the name leaves for a number after it (" 2").
const NUMBER_CHARS: usize = 12;

/// The data graphic of the shapes made from rows of `set`; `None` when no column of it has an item. The drawing may hold it already (`definition::find_or_put`).
pub(super) fn graphic_of(set: &DataSet) -> Option<Definition> {
    let shown: Vec<&Column> = set.columns_in_window().into_iter().filter(|c| c.visible && usable(&c.display_name)).collect();
    let number = shown.iter().rev().find(|c| matches!(c.kind, ColumnType::Number | ColumnType::Currency));
    let text = shown.iter().find(|c| c.kind == ColumnType::String);
    let mut made = Definition::new(&name_of(set.name()));
    made.items.extend(text.map(|column| flags(set, column)));
    made.items.extend(number.map(|column| bar(set, column)));
    (!made.items.is_empty()).then_some(made)
}

/// The field of `column` on a shape linked to a row, as an item names it: by its label, the column's name.
fn field(column: &Column) -> String {
    format!("{{{}}}", column.display_name)
}

fn name_of(set: &str) -> String {
    let set: String = set.chars().map(|c| if definition::is_unwritable(c) { ' ' } else { c }).collect();
    let name: String = format!("{NAME_START}{}", set.trim()).chars().take(MAX_NAME_CHARS.saturating_sub(NUMBER_CHARS)).collect();
    name.trim_end().to_owned()
}

/// The values of `column`, in the order of the rows, without the blank ones.
fn values<'a>(set: &'a DataSet, column: &Column) -> impl Iterator<Item = &'a str> + use<'a> {
    let at = set.columns().iter().position(|c| c.identity == column.identity);
    set.rows().iter().filter_map(move |row| at.and_then(|at| row.values.get(at)).and_then(|v| v.as_deref()))
}

/// A Progress bar of `column`, from 0 to its greatest value rounded up to a whole number.
fn bar(set: &DataSet, column: &Column) -> Item {
    let mut item = Item::new(ItemType::DataBar, &field(column));
    let numbers = values(set, column).filter_map(|value| diacraft_calc::parse_decimal(value.trim())).filter(|n| n.is_finite());
    let end = numbers.fold(0.0_f64, f64::max).ceil();
    if end > 0.0
        && let Some((_, held)) = item.details.iter_mut().find(|(name, _)| name == BAR_END)
    {
        *held = end.to_string();
    }
    item
}

/// Flags on `column`, at Right and Top: a rule for each of the first values it has, the others not used.
fn flags(set: &DataSet, column: &Column) -> Item {
    let mut item = Item::new(ItemType::IconSet, &field(column));
    FLAGS.clone_into(&mut item.style);
    item.use_default_position = false;
    item.position = Position { horizontal: Horizontal::Right, vertical: Vertical::Top };
    item.details = definition::default_details(ItemType::IconSet, FLAGS).into_iter().map(|(n, v)| (n.to_owned(), v.to_owned())).collect();
    let compared = |value: &&str| value.chars().count() <= MAX_VALUE_CHARS && !value.chars().any(definition::is_unwritable);
    item.rules = distinct(values(set, column).filter(compared).map(str::to_owned))
        .into_iter()
        .map(|text| Rule { operator: Operator::Equals, first: Some(Operand { kind: OperandKind::Value, text }), second: None })
        .chain(std::iter::repeat_with(|| Rule { operator: Operator::NotUsed, first: None, second: None }))
        .take(RULES)
        .collect();
    item
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_the_data_sets_with_room_for_a_number() {
        assert_eq!(name_of("Parts"), "Data - Parts");
        assert_eq!(name_of(" Parts\tof\u{FFFE}2026 "), "Data - Parts of 2026");
        assert_eq!(name_of(""), "Data -");
        assert_eq!(name_of(&"n".repeat(900)).chars().count(), MAX_NAME_CHARS - NUMBER_CHARS);
    }
}
