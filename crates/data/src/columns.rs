//! The columns of a table as a data set uses them: headings it can name its columns by, the type of each column, a cell's value in that type and
//! what a preview shows.

use std::collections::{HashMap, HashSet};

use crate::dates::{iso, iso_date, stored_date};
use crate::{Cell, Error, Source, Table};

/// The data rows a preview shows.
pub const PREVIEW_ROWS: usize = 20;

/// The type of a column, one of the Shape Data types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnType {
    String,
    Number,
    Boolean,
    Date,
}

impl ColumnType {
    /// The `Type` of a Shape Data field of this type.
    pub const fn shape_data_type(self) -> u8 {
        match self {
            Self::String => 0,
            Self::Number => 2,
            Self::Boolean => 3,
            Self::Date => 5,
        }
    }
}

/// What a table holds, before it is imported.
#[derive(Clone, Debug, PartialEq)]
pub struct Preview {
    pub headers: Vec<String>,
    /// The type each column would get, in the order of `headers`.
    pub types: Vec<ColumnType>,
    /// The first [`PREVIEW_ROWS`] data rows, each value in its column's type.
    pub rows: Vec<Vec<Cell>>,
    /// The data rows of the whole table.
    pub row_count: usize,
    /// As [`Table::blank_formulas`].
    pub blank_formulas: usize,
}

impl Cell {
    /// The value of this cell in a column of type `ty`. A cell that does not read as the type keeps its words as text; an error is its words in a column of text and blank in
    /// another. A date is `YYYY-MM-DDThh:mm:ss`.
    pub fn typed(&self, ty: ColumnType) -> Cell {
        let value = match (ty, self) {
            (_, Cell::Blank) => Some(Cell::Blank),
            (ColumnType::String, _) => None,
            (_, Cell::Error(_)) => Some(Cell::Blank),
            (ColumnType::Number, Cell::Number(_)) | (ColumnType::Boolean, Cell::Boolean(_)) => Some(self.clone()),
            (ColumnType::Number, Cell::Text(text)) => number(text).map(Cell::Number),
            (ColumnType::Boolean, Cell::Text(text)) => boolean(text).map(Cell::Boolean),
            (ColumnType::Date, Cell::Date(text)) => stored_date(text).map(|d| Cell::Date(iso(d).into())),
            (ColumnType::Date, Cell::Text(text)) => iso_date(text).map(|d| Cell::Date(iso(d).into())),
            _ => None,
        };
        value.unwrap_or_else(|| match self {
            Cell::Text(_) => self.clone(),
            _ => Cell::Text(self.display().into()),
        })
    }
}

impl Source {
    /// The type each column of a table this source gave would get, worked out from all its rows: number, date or Boolean when every cell that is not blank is one, else text. A
    /// text file's fields are told by their form; a workbook's cells by their kind.
    pub fn column_types(&self, table: &Table) -> Vec<ColumnType> {
        let text_file = self.delimiter().is_some();
        (0..table.headers.len()).map(|i| column_type(table.rows.iter().filter_map(|row| row.get(i)), text_file)).collect()
    }

    /// The headings, the types and the first rows of a table, and how many rows it has. It reads the whole table.
    pub fn preview(&self, choice: usize, first_row_headers: bool) -> Result<Preview, Error> {
        let table = self.table(choice, first_row_headers)?;
        let types = self.column_types(&table);
        let rows = table.rows.iter().take(PREVIEW_ROWS).map(|row| row.iter().zip(&types).map(|(cell, &ty)| cell.typed(ty)).collect()).collect();
        Ok(Preview { row_count: table.rows.len(), blank_formulas: table.blank_formulas, headers: table.headers, types, rows })
    }
}

fn column_type<'a>(cells: impl Iterator<Item = &'a Cell>, text_file: bool) -> ColumnType {
    let (mut any, mut numbers, mut dates, mut booleans) = (false, true, true, true);
    for cell in cells {
        let (is_number, is_date, is_boolean) = match cell {
            Cell::Blank => continue,
            Cell::Text(text) if text_file => (!is_identifier(text) && number(text).is_some(), iso_date(text).is_some(), boolean(text).is_some()),
            Cell::Number(_) => (true, false, false),
            Cell::Date(_) => (false, true, false),
            Cell::Boolean(_) => (false, false, true),
            Cell::Text(_) | Cell::Error(_) => (false, false, false),
        };
        any = true;
        numbers &= is_number;
        dates &= is_date;
        booleans &= is_boolean;
        if !(numbers || dates || booleans) {
            break;
        }
    }
    match (any, numbers, dates, booleans) {
        (true, true, _, _) => ColumnType::Number,
        (true, _, true, _) => ColumnType::Date,
        (true, _, _, true) => ColumnType::Boolean,
        _ => ColumnType::String,
    }
}

/// A number in the invariant form: an optional sign, digits with at most one `.`, and an optional exponent. `inf`, `NaN`, `12,5` and `0x10` are not.
fn number(text: &str) -> Option<f64> {
    let body = unsigned(text);
    let (mantissa, exponent) = match body.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => (mantissa, Some(unsigned(exponent))),
        None => (body, None),
    };
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let mantissa_reads = digits(whole) && digits(fraction) && !(whole.is_empty() && fraction.is_empty());
    let exponent_reads = exponent.is_none_or(|e| !e.is_empty() && digits(e));
    if !(mantissa_reads && exponent_reads) {
        return None;
    }
    text.parse::<f64>().ok().filter(|n| n.is_finite())
}

fn unsigned(text: &str) -> &str {
    text.strip_prefix(['+', '-']).unwrap_or(text)
}

/// A field that starts with a `0` and another digit is a code (`007`), which a number would change.
fn is_identifier(text: &str) -> bool {
    unsigned(text).strip_prefix('0').and_then(|rest| rest.bytes().next()).is_some_and(|b| b.is_ascii_digit())
}

/// `TRUE` or `FALSE`, in any case.
fn boolean(text: &str) -> Option<bool> {
    if text.eq_ignore_ascii_case("true") {
        Some(true)
    } else if text.eq_ignore_ascii_case("false") {
        Some(false)
    } else {
        None
    }
}

/// The headings of the cells of a first row, which a data set names its columns by: none is empty and no two are equal ignoring case. Spaces at a heading's ends are dropped, an
/// empty one is `F<n>` (its place, from 1), and one that is taken gets `1`, `2` and so on after it; a made name that is taken too goes on counting (`F21`, `F22`).
pub fn headings(row: &[Cell]) -> Vec<String> {
    let mut taken = HashSet::new();
    // The next number to try for a heading, so that many equal ones are named without trying each number again.
    let mut next: HashMap<String, usize> = HashMap::new();
    row.iter()
        .enumerate()
        .map(|(i, cell)| {
            let shown = cell.display();
            let trimmed = shown.trim();
            let base = if trimmed.is_empty() { format!("F{}", i + 1) } else { trimmed.to_owned() };
            let key = base.to_lowercase();
            let mut n = next.get(&key).copied().unwrap_or(1);
            loop {
                let name = if n == 1 { base.clone() } else { format!("{base}{}", n - 1) };
                n = n.saturating_add(1);
                if taken.insert(name.to_lowercase()) {
                    next.insert(key, n);
                    return name;
                }
            }
        })
        .collect()
}
