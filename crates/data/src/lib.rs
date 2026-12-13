//! Read a table for a drawing wizard or a data set from bytes supplied by the caller, and write delimited text (`csv_write.rs`) into bytes the caller keeps. The caller owns
//! file selection, authorization and the bounded read or write. Workbook relationships never access the filesystem or network, and no formula is evaluated.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod columns;
mod csv_write;
mod dates;
mod delimited;
mod encoding;
#[cfg(kani)]
mod kani_proofs;
mod range;
mod workbook;

pub use columns::{ColumnType, PREVIEW_ROWS, Preview, headings};
pub use csv_write::{BYTE_ORDER_MARK, ELLIPSIS, MAX_FIELD_CHARS, Separator, Writer, Written, write_table};
pub use encoding::Encoding;

use std::borrow::Cow;
use std::sync::Arc;

/// Encoded bytes. A caller reading from a file must also enforce this limit before allocation.
pub const MAX_INPUT_BYTES: usize = 16 << 20;
/// Counts include the header row and every blank in a rectangular selection.
pub const MAX_ROWS: usize = 16_384;
pub const MAX_COLUMNS: usize = 256;
pub const MAX_CELLS: usize = 262_144;
pub const MAX_CELL_BYTES: usize = 65_536;
pub const MAX_TABLE_TEXT_BYTES: usize = 16 << 20;
pub const MAX_SHEETS: usize = 64;
/// Maximum number of defined names (in addition to the sheet list).
pub const MAX_DEFINED_NAMES: usize = 256;
/// The most number formats, and the most cell styles, read from a workbook.
pub const MAX_CELL_STYLES: usize = 65_536;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("table limit exceeded: {0}")]
    Limit(&'static str),
    #[error("invalid table: {0}")]
    Invalid(&'static str),
    /// What is wrong in the record of a text file that starts on this line.
    #[error("line {line}: {problem}")]
    Line { line: usize, problem: &'static str },
    #[error("line {line} has {found} fields; the first line has {first}")]
    Fields { line: usize, found: usize, first: usize },
    #[error("the table has no data rows")]
    Empty,
    #[error("unknown table selection")]
    Selection,
    #[error("the field is missing")]
    MissingField,
    #[error("multiple columns have that heading; use the column index")]
    AmbiguousField,
    #[error("{0}")]
    Package(#[from] diacraft_opc::OpcError),
    #[error("{0}")]
    Xml(#[from] diacraft_opc::XmlError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// Text apart at commas.
    Csv,
    /// Text apart at tabs.
    Tsv,
    /// Text apart at any one character but the double quote, a line end and NUL.
    Delimited(char),
    Xlsx,
}

/// How to read a text file for a data set. What is `None` is told from the file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextOptions {
    pub delimiter: Option<char>,
    pub encoding: Option<Encoding>,
    /// The file's name ends in `.tsv`: its delimiter is the tab unless another is chosen.
    pub tab_separated: bool,
}

/// Delimited fields are literal text, including IDs with leading zeroes. Workbook values are
/// stored cell values. Numeric formatting does not change a number, except that a number a cell's
/// style shows as a date is that date; formulas use only saved results.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Blank,
    Text(Arc<str>),
    Number(f64),
    Boolean(bool),
    Date(Arc<str>),
    Error(Arc<str>),
}

impl Cell {
    /// Unformatted value for a field label or an identity mapping.
    pub fn display(&self) -> Cow<'_, str> {
        match self {
            Self::Blank => Cow::Borrowed(""),
            Self::Text(s) | Self::Date(s) | Self::Error(s) => Cow::Borrowed(s),
            Self::Number(n) => Cow::Owned(n.to_string()),
            Self::Boolean(b) => Cow::Borrowed(if *b { "TRUE" } else { "FALSE" }),
        }
    }

    fn text_bytes(&self) -> usize {
        match self {
            Self::Text(s) | Self::Date(s) | Self::Error(s) => s.len(),
            _ => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceKind {
    Text,
    Worksheet,
    NamedRange,
}

/// Use the position in `Source::choices` to select. A worksheet and a range may share a name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub kind: SourceKind,
    pub name: String,
    /// Worksheet containing the selected cells.
    pub sheet: Option<String>,
    /// For sheet-local names, the sheet in which the name was defined.
    pub scope: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    /// One for each column. Read with headings, none is empty and no two are equal ignoring case.
    pub headers: Vec<String>,
    /// Every row has the same width as `headers`.
    pub rows: Vec<Vec<Cell>>,
    /// How many cells of the selection hold a formula with no saved result. They are read as blank.
    pub blank_formulas: usize,
}

impl Table {
    /// Resolve one exact heading. An ambiguous name is an error; a UI can still map by position.
    pub fn field(&self, name: &str) -> Result<usize, Error> {
        let mut matches = self.headers.iter().enumerate().filter(|(_, h)| h.as_str() == name);
        let (index, _) = matches.next().ok_or(Error::MissingField)?;
        if matches.next().is_some() {
            return Err(Error::AmbiguousField);
        }
        Ok(index)
    }
}

pub struct Source {
    choices: Vec<Choice>,
    input: Input,
}

enum Input {
    Text { rows: Vec<Vec<Cell>>, delimiter: char, encoding: Encoding },
    Workbook(Box<workbook::Workbook>),
}

impl Source {
    /// The encoding of a text file is told from its bytes.
    pub fn open(format: Format, bytes: &[u8]) -> Result<Self, Error> {
        let delimiter = match format {
            Format::Csv => ',',
            Format::Tsv => '\t',
            Format::Delimited(c) => c,
            Format::Xlsx => {
                check_size(bytes)?;
                let (book, choices) = workbook::Workbook::open(bytes)?;
                return Ok(Self { choices, input: Input::Workbook(Box::new(book)) });
            }
        };
        Self::open_text(bytes, TextOptions { delimiter: Some(delimiter), ..TextOptions::default() })
    }

    /// A delimited text file, with the delimiter and the encoding chosen or told from the file.
    pub fn open_text(bytes: &[u8], options: TextOptions) -> Result<Self, Error> {
        check_size(bytes)?;
        let (text, encoding) = encoding::decode(bytes, options.encoding)?;
        let delimiter = match options.delimiter {
            Some(c) => c,
            None if options.tab_separated => '\t',
            None => delimited::default_delimiter(&text),
        };
        if matches!(delimiter, '"' | '\r' | '\n' | '\0') {
            return Err(Error::Invalid("the delimiter cannot be a double quote, a line end or NUL"));
        }
        let rows = delimited::read(&text, delimiter)?;
        Ok(Self {
            choices: vec![Choice { kind: SourceKind::Text, name: "Table".to_owned(), sheet: None, scope: None }],
            input: Input::Text { rows, delimiter, encoding },
        })
    }

    pub fn choices(&self) -> &[Choice] {
        &self.choices
    }

    /// The delimiter a text file was read with; `None` for a workbook.
    pub fn delimiter(&self) -> Option<char> {
        match self.input {
            Input::Text { delimiter, .. } => Some(delimiter),
            Input::Workbook(_) => None,
        }
    }

    /// The encoding a text file was read with; `None` for a workbook.
    pub fn encoding(&self) -> Option<Encoding> {
        match self.input {
            Input::Text { encoding, .. } => Some(encoding),
            Input::Workbook(_) => None,
        }
    }

    /// The cells of a range of a workbook as a person types it, `Sheet1!A1:D20` or `A1:D20` of the first worksheet, with positional headings and every row as data, and the range as a
    /// data set keeps it (`Sheet1!A1:D20`). [`Error::Selection`] for a text file, a text that is no range and a sheet the workbook has no worksheet of.
    pub fn range_table(&self, text: &str) -> Result<(String, Table), Error> {
        let Input::Workbook(book) = &self.input else { return Err(Error::Selection) };
        let (sheet, area) = range::typed(text).ok_or(Error::Selection)?;
        let (index, choice) = self
            .choices
            .iter()
            .enumerate()
            .filter(|(_, c)| c.kind == SourceKind::Worksheet)
            .find(|(_, c)| sheet.as_deref().is_none_or(|name| c.name.eq_ignore_ascii_case(name)))
            .ok_or(Error::Selection)?;
        let (rows, blank_formulas) = book.area_rows(index, area)?;
        let width = rows.first().ok_or(Error::Empty)?.len();
        let table = Table { headers: positional(width), rows, blank_formulas };
        Ok((range::written(&choice.name, area), table))
    }

    /// Interpret the first selected row as headings, or generate positional headings and keep all rows.
    pub fn table(&self, choice: usize, first_row_headers: bool) -> Result<Table, Error> {
        self.choices.get(choice).ok_or(Error::Selection)?;
        let (rows, blank_formulas) = match &self.input {
            Input::Text { rows, .. } => (rows.clone(), 0),
            Input::Workbook(book) => book.rows(choice)?,
        };
        let width = rows.first().ok_or(Error::Empty)?.len();
        let mut rows = rows.into_iter();
        let headers = if first_row_headers { columns::headings(&rows.next().ok_or(Error::Empty)?) } else { positional(width) };
        if rows.len() == 0 {
            return Err(Error::Empty);
        }
        Ok(Table { headers, rows: rows.collect(), blank_formulas })
    }
}

/// The headings of a table with no headings row.
fn positional(width: usize) -> Vec<String> {
    (1..=width).map(|i| format!("Column {i}")).collect()
}

/// A caller reading a file enforces the same cap before it allocates.
fn check_size(bytes: &[u8]) -> Result<(), Error> {
    if bytes.len() > MAX_INPUT_BYTES {
        return Err(Error::Limit("input bytes"));
    }
    Ok(())
}
