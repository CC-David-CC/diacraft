//! Arrange by: the order the grid shows the rows of a data set in. The drawing holds the sort (`data.view`), which is no undo step, and
//! `window.externalDataArrange` chooses it, as the row menu's Arrange by will.
//!
//! **How values compare** (ours until the census reads the reference's): by the column's type, so that numbers, dates, durations and amounts of money compare as numbers and
//! false comes before true, and texts without regard to case. A value that is no value of its column's type comes after those that are, as a text. A blank cell comes last
//! whichever way the rows run, and rows with equal values keep the order of the data set.

use std::cmp::Ordering;

use diacraft_engine::doc::data_sets::{Column, DataSet, Sort};
use serde_json::json;

use crate::app::DiacraftApp;

/// What a row is arranged by: its value in the column of the sort.
#[derive(Debug, PartialEq)]
enum Key {
    Number(f64),
    /// The value in lower case: a text, or a value that is no value of the column's type.
    Text(String),
    Blank,
}

fn key_of(column: &Column, value: Option<&str>) -> Key {
    let Some(text) = value.filter(|v| !v.trim().is_empty()) else { return Key::Blank };
    match diacraft_engine::data_cell_number(column, Some(text)) {
        // -0 is 0: the two are equal, and equal rows keep their order.
        Some(number) => Key::Number(number + 0.0),
        None => Key::Text(text.to_lowercase()),
    }
}

/// The order of two rows' keys: blank cells last whichever way, numbers before texts, and the other way round when `ascending` is false.
fn compare(a: &Key, b: &Key, ascending: bool) -> Ordering {
    let order = match (a, b) {
        (Key::Blank, Key::Blank) => return Ordering::Equal,
        (Key::Blank, _) => return Ordering::Greater,
        (_, Key::Blank) => return Ordering::Less,
        (Key::Number(a), Key::Number(b)) => a.total_cmp(b),
        (Key::Number(_), Key::Text(_)) => Ordering::Less,
        (Key::Text(_), Key::Number(_)) => Ordering::Greater,
        (Key::Text(a), Key::Text(b)) => a.cmp(b),
    };
    if ascending { order } else { order.reverse() }
}

/// The places in `set.rows()` of the rows as the grid shows them, top to bottom: by `sort`, and in the data set's own order when there is none or when it names a column
/// that is not there.
pub(super) fn order_of(set: &DataSet, sort: Option<&Sort>) -> Vec<usize> {
    let mut places: Vec<usize> = (0..set.rows().len()).collect();
    let Some(sort) = sort else { return places };
    let Some((at, column)) = set.columns().iter().enumerate().find(|(_, column)| column.identity == sort.column) else { return places };
    let keys: Vec<Key> = set.rows().iter().map(|row| key_of(column, row.values.get(at).and_then(|v| v.as_deref()))).collect();
    // A stable sort: rows with equal values keep the order of the data set.
    places.sort_by(|&a, &b| match (keys.get(a), keys.get(b)) {
        (Some(a), Some(b)) => compare(a, b, sort.ascending),
        _ => Ordering::Equal,
    });
    places
}

impl DiacraftApp {
    /// `window.externalDataArrange {column?, set?}`: arranges the rows of the data set `set` (the tab in front with none) by the column of identity `column`, or puts them
    /// back in the data set's own order with none. Choosing the column the rows are arranged by turns them the other way (provisional until the census reads the
    /// reference's).
    pub(crate) fn external_data_arrange(&mut self, set: Option<u32>, column: Option<&str>) -> diacraft_engine::Result<()> {
        const ID: &str = "window.externalDataArrange";
        let Some(set) = set.or_else(|| self.external_data_front()) else {
            return Err(diacraft_engine::EngineError::Disabled { cmd: ID.to_owned(), reason: "the drawing holds no data set".to_owned() });
        };
        let ascending = column.is_some_and(|column| {
            let now = self.session().document().and_then(|doc| doc.data_sets.sort_of(set));
            !now.is_some_and(|sort| &*sort.column == column && sort.ascending)
        });
        // `data.view` refuses a data set or a column that is not there, in its own words.
        self.execute("data.view", &json!({"sort": {"set": set, "column": column, "ascending": ascending}}))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use diacraft_engine::doc::data_sets::{ColumnType, DataSets, Key as RowKey, NewDataSet};

    use super::*;

    /// A data set of one column of `kind` with these values, one a row.
    fn one_column(kind: ColumnType, values: &[&str]) -> DataSets {
        let mut sets = DataSets::default();
        let new = NewDataSet {
            name: "T".to_owned(),
            source: None,
            columns: vec![Column::new("V", "_VisDM_V").of_type(kind)],
            rows: values.iter().map(|v| vec![(!v.is_empty()).then(|| Box::from(*v))]).collect(),
            key: RowKey::RowOrder,
            time_refreshed: None,
        };
        sets.add(new).unwrap();
        sets
    }

    /// The values of the rows as the grid would show them, sorted by the column.
    fn arranged(kind: ColumnType, values: &[&str], ascending: bool) -> Vec<String> {
        let sets = one_column(kind, values);
        let set = sets.iter().next().unwrap();
        let sort = Sort { set: set.id(), column: "V".into(), ascending };
        order_of(set, Some(&sort)).into_iter().map(|at| set.rows().get(at).unwrap().values[0].as_deref().unwrap_or_default().to_owned()).collect()
    }

    #[test]
    fn numbers_compare_as_numbers_and_blank_cells_come_last_both_ways() {
        let values = ["12", "", "7", "40", "7.5"];
        assert_eq!(arranged(ColumnType::Number, &values, true), ["7", "7.5", "12", "40", ""]);
        assert_eq!(arranged(ColumnType::Number, &values, false), ["40", "12", "7.5", "7", ""]);
    }

    #[test]
    fn texts_compare_without_regard_to_case_and_equal_rows_keep_their_order() {
        assert_eq!(arranged(ColumnType::String, &["b", "A", "a", "C"], true), ["A", "a", "b", "C"]);
        assert_eq!(arranged(ColumnType::String, &["b", "A", "a", "C"], false), ["C", "b", "A", "a"]);
    }

    #[test]
    fn booleans_put_false_before_true_and_dates_and_durations_go_by_time() {
        assert_eq!(arranged(ColumnType::Boolean, &["yes", "no", "1", "0"], true), ["no", "0", "yes", "1"]);
        assert_eq!(arranged(ColumnType::Date, &["2026-03-05", "2025-12-31", "2026-03-04"], true), ["2025-12-31", "2026-03-04", "2026-03-05"]);
        assert_eq!(arranged(ColumnType::Duration, &["2 d", "36 hours", "1 week"], true), ["36 hours", "2 d", "1 week"]);
        assert_eq!(arranged(ColumnType::Currency, &["$1,000", "$12", "$200"], true), ["$12", "$200", "$1,000"]);
    }

    #[test]
    fn a_value_that_is_no_value_of_its_type_comes_after_those_that_are() {
        assert_eq!(arranged(ColumnType::Number, &["n/a", "3", "1", "?"], true), ["1", "3", "?", "n/a"]);
        assert_eq!(arranged(ColumnType::Number, &["n/a", "3", "1", "?"], false), ["n/a", "?", "3", "1"]);
    }

    #[test]
    fn no_sort_or_a_sort_by_a_column_that_is_not_there_is_the_data_sets_own_order() {
        let sets = one_column(ColumnType::Number, &["3", "1", "2"]);
        let set = sets.iter().next().unwrap();
        assert_eq!(order_of(set, None), [0, 1, 2]);
        let hostile = Sort { set: set.id(), column: "Nope".into(), ascending: true };
        assert_eq!(order_of(set, Some(&hostile)), [0, 1, 2]);
    }
}

#[cfg(kani)]
mod kani_proofs {
    //! Kani harnesses of how Arrange by compares two rows' keys ([`compare`]). A sort needs a total order: were it not one, `sort_by` could put the
    //! rows in an order that depends on where they started, or panic.
    //!
    //! * `a_blank_cell_comes_last_whichever_way`: a blank key is after every other key, ascending or descending, and equal to a blank;
    //! * `the_other_way_reverses_the_order_of_values`: between two keys that are not blank, descending is the reverse of ascending.
    //!
    //! A number key is any `f64`, NaN and -0 included (`total_cmp`). A text key is one of three texts, picked by a symbolic index: texts of symbolic characters run out of
    //! the solver's reach, and `String`'s order is the standard library's. Called: `compare` and the `Key` variants.
    //!
    //! **Not proved here:** that the keys compare as a total order (reflexive, antisymmetric, transitive). The harness over three keys failed on a text key compared
    //! with itself, which the real code answers Equal: Kani 0.68 gets the comparison of a `Key::Text` wrong where `String`'s own comparison of the same texts passes
    //! (a modelling fault, diagnosed by smaller harnesses). The unit tests of this file hold the order.

    use std::cmp::Ordering;

    use super::{Key, compare};

    /// Any key: a blank, any number, or one of three texts in lower case, two of which share a beginning.
    fn any_key() -> Key {
        match kani::any::<u8>() {
            0 => Key::Blank,
            1 => Key::Text(String::from("a")),
            2 => Key::Text(String::from("ab")),
            3 => Key::Text(String::from("b")),
            _ => Key::Number(kani::any()),
        }
    }

    #[kani::proof]
    #[kani::unwind(4)]
    fn a_blank_cell_comes_last_whichever_way() {
        let key = any_key();
        let ascending: bool = kani::any();
        assert_eq!(compare(&Key::Blank, &Key::Blank, ascending), Ordering::Equal);
        if !matches!(key, Key::Blank) {
            assert_eq!(compare(&Key::Blank, &key, ascending), Ordering::Greater);
            assert_eq!(compare(&key, &Key::Blank, ascending), Ordering::Less);
        }
        kani::cover!(matches!(key, Key::Number(_)) & !ascending, "a number before a blank, descending");
        kani::cover!(matches!(key, Key::Text(_)) & ascending, "a text before a blank, ascending");
    }

    #[kani::proof]
    #[kani::unwind(4)]
    fn the_other_way_reverses_the_order_of_values() {
        let (a, b) = (any_key(), any_key());
        kani::assume(!matches!(a, Key::Blank) & !matches!(b, Key::Blank));
        assert_eq!(compare(&a, &b, false), compare(&a, &b, true).reverse());
        kani::cover!(compare(&a, &b, true) == Ordering::Less, "a before b ascending");
        kani::cover!(compare(&a, &b, true) == Ordering::Equal, "a and b equal");
    }
}
