//! A data set read from a local file: what `data.import` and `data.preview` read of it (part B).
//! The commands and their answers are `cmd/data_link.rs`; the file's bytes are read by `diacraft_data`.
//!
//! **The file is hostile.** A file over [`diacraft_data::MAX_INPUT_BYTES`] is refused by its size before a byte of it is read ([`crate::file::read_file`], and the length of the base64 text when
//! the caller gives the bytes), and the reader holds the table to its own caps. Nothing in the file is run.
//!
//! **What an import keeps**: the kind of file, its path (its name only in the web app, and when the bytes are the caller's), the worksheet or range, whether the first row holds the
//! headings, the delimiter and encoding read, and the columns and rows the person left out.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use diacraft_data as table;
use diacraft_doc::data_sets::{Cell, Column, ColumnType, Key, KeyValue, NewDataSet, Source, SourceKind};

use crate::draw::shapedata;
use crate::error::shown;

/// Most bytes of a path.
const MAX_PATH_BYTES: usize = 4_096;

/// The most characters of `bytes`: the base64 of the most bytes the reader takes.
const MAX_BASE64: usize = table::MAX_INPUT_BYTES.div_ceil(3) * 4;

/// What starts the name of the Shape Data row that holds a column's value on a linked shape.
const FIELD_PREFIX: &str = "_VisDM_";

/// The most characters of a heading a field name keeps: with the prefix and a number, a Shape Data row's name holds at most [`shapedata::MAX_NAME_CHARS`].
const MAX_FIELD_BODY: usize = shapedata::MAX_NAME_CHARS - FIELD_PREFIX.len() - 8;

/// The most characters of a default name, which leaves room for the number a name that is taken gets.
const MAX_DEFAULT_NAME: usize = diacraft_doc::MAX_NAME_CHARS - 8;

/// Where the file's bytes come from.
pub(crate) enum Input<'a> {
    /// A file at a path.
    Path(&'a str),
    /// The bytes in base64, with the file's name when the caller says it: the web app reads the bytes itself.
    Bytes { base64: &'a str, name: Option<&'a str> },
}

/// How the rows are to be told apart across refreshes.
pub(crate) enum KeyChoice<'a> {
    /// By the first column whose values are all there and all different, else by their order.
    Suggested,
    RowOrder,
    /// By these columns together, named by their headings.
    Columns(Vec<&'a str>),
}

/// What `data.import` and `data.preview` are asked for.
pub(crate) struct Request<'a> {
    pub kind: SourceKind,
    pub input: Input<'a>,
    /// A workbook's worksheet, named range or range.
    pub selection: Option<&'a str>,
    pub headers: bool,
    pub delimiter: Option<char>,
    pub encoding: Option<table::Encoding>,
    /// The headings of the columns to keep; `None` for all.
    pub columns: Option<Vec<&'a str>>,
    /// The data rows to keep, counted from 1; `None` for all.
    pub rows: Option<Vec<u32>>,
    pub key: KeyChoice<'a>,
}

/// Why a request got no table.
pub(crate) enum Problem {
    /// The caller asked for what the command or this table does not take.
    Asked(String),
    /// The file could not be read from where it is.
    Unreadable(String),
    /// The reader's words for what is wrong with the file or the selection (TBL-E*), which a preview answers beside the choices.
    Reader(String),
}

/// A file as it was read from where it is.
pub(crate) struct File {
    /// The path a data set records.
    pub path: String,
    /// The file's name for a message, escaped; `file` when there is none.
    pub shown: String,
    /// The file's name without its extension.
    stem: String,
    /// The name ends in `.tsv`: its delimiter is the tab unless another is chosen.
    tab_separated: bool,
    bytes: Vec<u8>,
}

/// The file's name: what follows the last `/` or `\`.
fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

impl File {
    fn new(path: String, name: &str, bytes: Vec<u8>) -> File {
        let named = Path::new(name);
        let extension = named.extension().and_then(|e| e.to_str()).unwrap_or_default();
        File {
            path,
            shown: if name.is_empty() { "file".to_owned() } else { shown(name) },
            stem: named.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_owned(),
            tab_separated: extension.eq_ignore_ascii_case("tsv"),
            bytes,
        }
    }
}

/// The workbook forms of before 2007 and the binary one, which the reader does not read.
fn refuse_old_forms(name: &str) -> Result<(), Problem> {
    let extension = Path::new(name).extension().and_then(|e| e.to_str()).unwrap_or_default();
    if ["xls", "xlsb", "xlw"].iter().any(|old| extension.eq_ignore_ascii_case(old)) {
        return Err(Problem::Asked(format!(
            "{}: DiaCraft reads .csv, .tsv and .txt text files and .xlsx and .xlsm workbooks, not .xls, .xlsb or .xlw. Save the workbook as .xlsx first",
            shown(name)
        )));
    }
    Ok(())
}

fn too_large(name: &str) -> Problem {
    Problem::Unreadable(format!("{name}: the file is larger than {} MiB", table::MAX_INPUT_BYTES >> 20))
}

/// The bytes of the file the request names.
pub(crate) fn load(request: &Request<'_>) -> Result<File, Problem> {
    match request.input {
        Input::Path(path) => {
            if path.is_empty() || path.len() > MAX_PATH_BYTES {
                return Err(Problem::Asked(format!("`path` must name a file, with at most {MAX_PATH_BYTES} bytes")));
            }
            let name = file_name(path);
            refuse_old_forms(name)?;
            let bytes = crate::file::read_file(Path::new(path), table::MAX_INPUT_BYTES as u64).map_err(|e| match e {
                crate::file::FileError::TooLarge { .. } => too_large(&shown(name)),
                other => Problem::Unreadable(format!("{}: {other}", shown(name))),
            })?;
            Ok(File::new(recorded_path(path), name, bytes))
        }
        Input::Bytes { base64, name } => {
            let name = file_name(name.unwrap_or_default());
            if name.len() > MAX_PATH_BYTES {
                return Err(Problem::Asked(format!("`path` must be at most {MAX_PATH_BYTES} bytes")));
            }
            refuse_old_forms(name)?;
            let words = if name.is_empty() { "file".to_owned() } else { shown(name) };
            if base64.len() > MAX_BASE64 {
                return Err(too_large(&words));
            }
            let bytes = STANDARD.decode(base64).map_err(|_| Problem::Asked("`bytes` must be base64 text".to_owned()))?;
            if bytes.len() > table::MAX_INPUT_BYTES {
                return Err(too_large(&words));
            }
            Ok(File::new(name.to_owned(), name, bytes))
        }
    }
}

/// The path a data set records: as the person picked it, absolute. The web app has no path, only the file's name.
fn recorded_path(path: &str) -> String {
    if crate::memfs::active() {
        return file_name(path).to_owned();
    }
    std::path::absolute(path).ok().and_then(|p| p.to_str().map(str::to_owned)).unwrap_or_else(|| path.to_owned())
}

/// The file's tables, as the reader opens them.
pub(crate) fn open(request: &Request<'_>, file: &File) -> Result<table::Source, Problem> {
    if file.bytes.is_empty() {
        return Err(Problem::Reader(table::Error::Empty.to_string()));
    }
    let opened = match request.kind {
        SourceKind::Csv => {
            let options = table::TextOptions { delimiter: request.delimiter, encoding: request.encoding, tab_separated: file.tab_separated };
            table::Source::open_text(&file.bytes, options)
        }
        SourceKind::Xlsx => table::Source::open(table::Format::Xlsx, &file.bytes),
    };
    opened.map_err(|e| Problem::Reader(e.to_string()))
}

/// The cells of the table the request selects, and what a data set records of the selection.
struct Picked {
    cells: table::Table,
    selection: Option<String>,
    named_range: bool,
    /// The worksheet's name, which names a worksheet's import.
    worksheet: Option<String>,
    /// What a named range or a typed range adds after the file's.
    other: Option<String>,
}

/// The table `selection` names: a worksheet, a named range (a sheet's own as `Sheet!Name`) or a range a person types; the first worksheet when there is none.
fn pick(source: &table::Source, selection: Option<&str>) -> Result<Picked, Problem> {
    let reader = |e: table::Error| Problem::Reader(e.to_string());
    if source.delimiter().is_some() {
        if selection.is_some() {
            return Err(Problem::Asked("`selection` is for a workbook: a text file holds one table".to_owned()));
        }
        let cells = source.table(0, false).map_err(reader)?;
        return Ok(Picked { cells, selection: None, named_range: false, worksheet: None, other: None });
    }
    let choices = source.choices();
    let first = choices.iter().position(|c| c.kind == table::SourceKind::Worksheet).unwrap_or(0);
    let wanted = match selection {
        None => Some(first),
        Some(text) => find_choice(choices, text),
    };
    if let Some(index) = wanted {
        let choice = choices.get(index).ok_or_else(|| reader(table::Error::Selection))?;
        let cells = source.table(index, false).map_err(reader)?;
        let named_range = choice.kind == table::SourceKind::NamedRange;
        // Two sheets may each have a name of their own: the sheet then says which.
        let shared = named_range
            && choices.iter().filter(|c| c.kind == table::SourceKind::NamedRange && c.name.eq_ignore_ascii_case(&choice.name)).count() > 1;
        let kept = match &choice.scope {
            Some(scope) if shared => format!("{scope}!{}", choice.name),
            _ => choice.name.clone(),
        };
        let is_worksheet = choice.kind == table::SourceKind::Worksheet;
        let worksheet = is_worksheet.then(|| choice.name.clone());
        let other = (!is_worksheet && index != first).then(|| choice.name.clone());
        return Ok(Picked { cells, selection: Some(kept), named_range, worksheet, other });
    }
    let text = selection.unwrap_or_default();
    match source.range_table(text) {
        Ok((written, cells)) => Ok(Picked { cells, selection: Some(written.clone()), named_range: false, worksheet: None, other: Some(written) }),
        Err(table::Error::Selection) => {
            Err(Problem::Reader(format!("the workbook has no worksheet, named range or range called \"{}\"", shown(text))))
        }
        Err(e) => Err(reader(e)),
    }
}

/// The worksheets or the named ranges of `choices`, each with its place.
fn of_kind(choices: &[table::Choice], kind: table::SourceKind) -> impl Iterator<Item = (usize, &table::Choice)> {
    choices.iter().enumerate().filter(move |(_, c)| c.kind == kind)
}

/// The place in `choices` of the worksheet or named range `text` names: exactly first, then ignoring case, a sheet before a name; a sheet's own name as `Sheet!Name`.
fn find_choice(choices: &[table::Choice], text: &str) -> Option<usize> {
    let sheets_then_names = || of_kind(choices, table::SourceKind::Worksheet).chain(of_kind(choices, table::SourceKind::NamedRange));
    let found = sheets_then_names()
        .find(|(_, c)| c.name == text)
        .or_else(|| sheets_then_names().find(|(_, c)| c.name.eq_ignore_ascii_case(text)))
        .or_else(|| {
            let (sheet, name) = text.rsplit_once('!')?;
            of_kind(choices, table::SourceKind::NamedRange)
                .find(|(_, c)| c.name.eq_ignore_ascii_case(name) && c.scope.as_deref().is_some_and(|s| s.eq_ignore_ascii_case(sheet)))
        });
    found.map(|(index, _)| index)
}

/// A table read, with what the request keeps of it.
pub(crate) struct Read {
    pub selection: Option<String>,
    pub named_range: bool,
    /// The worksheet's name, which names a worksheet's import.
    worksheet: Option<String>,
    /// What a named range or a typed range adds after the file's.
    other: Option<String>,
    /// Every column's heading, as a data set can use it.
    pub headings: Vec<String>,
    /// Every column's type.
    pub types: Vec<table::ColumnType>,
    /// Every data row.
    pub rows: Vec<Vec<table::Cell>>,
    pub blank_formulas: usize,
    /// The places of the columns kept, in the order of the file.
    pub kept_columns: Vec<usize>,
    /// The Shape Data row name of each kept column, in the order of `kept_columns`.
    pub field_names: Vec<String>,
    /// The places of the rows kept, in the order of the file.
    kept_rows: Vec<usize>,
    /// The values of the kept columns of every row, in each column's type: what a data set holds.
    values: Vec<Vec<Cell>>,
    /// The places in `kept_columns` of the key's columns; empty for row order.
    key: Vec<usize>,
}

/// The table a request selects, its headings taken off the rows.
struct Headed {
    selection: Option<String>,
    named_range: bool,
    /// The worksheet's name, which names a worksheet's import.
    worksheet: Option<String>,
    other: Option<String>,
    headings: Vec<String>,
    types: Vec<table::ColumnType>,
    rows: Vec<Vec<table::Cell>>,
    blank_formulas: usize,
}

/// The table the request selects of `source`, with its headings read.
fn headed(request: &Request<'_>, source: &table::Source) -> Result<Headed, Problem> {
    let Picked { cells, selection, named_range, worksheet, other } = pick(source, request.selection)?;
    let table::Table { rows: mut all, blank_formulas, .. } = cells;
    let width = all.first().map_or(0, Vec::len);
    let empty = || Problem::Reader(table::Error::Empty.to_string());
    // The first row's cells, when it holds the headings.
    let headings: Vec<String> = if request.headers {
        if all.is_empty() {
            return Err(empty());
        }
        let first = all.remove(0);
        table::headings(&first)
    } else {
        (1..=width).map(|n| format!("Column {n}")).collect()
    };
    if all.is_empty() {
        return Err(empty());
    }
    let whole = table::Table { headers: headings, rows: all, blank_formulas };
    let types = source.column_types(&whole);
    let table::Table { headers: headings, rows, .. } = whole;
    Ok(Headed { selection, named_range, worksheet, other, headings, types, rows, blank_formulas })
}

/// Reads the table the request selects of `source` and applies what it keeps and the key it asks for.
pub(crate) fn read(request: &Request<'_>, source: &table::Source) -> Result<Read, Problem> {
    let Headed { selection, named_range, worksheet, other, headings, types, rows, blank_formulas } = headed(request, source)?;
    let found = Headings::new(&headings);
    let kept_columns = kept_columns(&found, headings.len(), request.columns.as_deref())?;
    let kept_rows = kept_rows(rows.len(), request.rows.as_deref())?;
    let field_names = field_names(&kept_columns, &headings, request.headers);
    let values: Vec<Vec<Cell>> = rows
        .iter()
        .map(|row| {
            kept_columns
                .iter()
                .map(|&at| match (row.get(at), types.get(at)) {
                    (Some(cell), Some(&ty)) => value(cell, ty),
                    _ => None,
                })
                .collect()
        })
        .collect();
    let key = match &request.key {
        KeyChoice::RowOrder => Vec::new(),
        KeyChoice::Suggested => suggested_key(&types, &kept_columns, &kept_rows, &values).into_iter().collect(),
        KeyChoice::Columns(names) => key_columns(names, &found, &kept_columns)?,
    };
    Ok(Read { selection, named_range, worksheet, other, headings, types, rows, blank_formulas, kept_columns, field_names, kept_rows, values, key })
}

/// What a refresh reads of a data set's file: the rows, with one value for each of the set's columns.
pub(crate) struct Reread {
    /// Every data row of the file, each with a value for each column of the data set in the order of the columns. A column the file has no more reads blank.
    pub rows: Vec<Vec<Cell>>,
    /// The identities of the columns of the data set that the file has no more.
    pub gone: Vec<Arc<str>>,
    /// The headings the file has now, as a data set can use them.
    pub headings: Vec<String>,
    /// What the file was read with: the sheet or range, and a text file's delimiter and encoding.
    pub selection: Option<String>,
    pub named_range: bool,
    pub delimiter: Option<char>,
    pub encoding: Option<&'static str>,
    pub blank_formulas: usize,
}

/// The type the reader gives a value of a column of this type: a data set's own type, which a person may have set, and not the one the file's cells would give.
fn read_as(kind: ColumnType) -> table::ColumnType {
    match kind {
        ColumnType::Number | ColumnType::Duration | ColumnType::Currency => table::ColumnType::Number,
        ColumnType::Boolean => table::ColumnType::Boolean,
        ColumnType::Date => table::ColumnType::Date,
        ColumnType::String | ColumnType::FixedList | ColumnType::VariableList => table::ColumnType::String,
    }
}

/// Reads the file again for a data set whose columns are `columns`, matched to the file's headings by identity: exactly, else ignoring case. A column added to the
/// file since the import is not taken.
///
/// A heading that is blank or repeated in the file is named as the import named it (`table::headings`, read in census ask 3), so a column is found again by its identity.
pub(crate) fn reread(request: &Request<'_>, file: &File, columns: &[Column]) -> Result<Reread, Problem> {
    let source = open(request, file)?;
    let Headed { selection, named_range, headings, rows, blank_formulas, .. } = headed(request, &source)?;
    let found = Headings::new(&headings);
    let places: Vec<Option<usize>> = columns.iter().map(|c| found.place(&c.identity).ok()).collect();
    let gone = columns.iter().zip(&places).filter(|(_, at)| at.is_none()).map(|(c, _)| Arc::clone(&c.identity)).collect();
    let rows = rows
        .iter()
        .map(|row| {
            columns.iter().zip(&places).map(|(column, at)| at.and_then(|at| row.get(at)).and_then(|cell| value(cell, read_as(column.kind)))).collect()
        })
        .collect();
    let encoding = source.encoding().map(table::Encoding::name);
    Ok(Reread { rows, gone, headings, selection, named_range, delimiter: source.delimiter(), encoding, blank_formulas })
}

/// A table's headings, found by name: exactly, else ignoring case, which no two headings share. Made once: a file may hold long headings, and a call may name many.
struct Headings {
    exact: HashMap<String, usize>,
    lower: HashMap<String, usize>,
}

impl Headings {
    fn new(headings: &[String]) -> Headings {
        Headings {
            exact: headings.iter().enumerate().map(|(at, h)| (h.clone(), at)).collect(),
            lower: headings.iter().enumerate().map(|(at, h)| (h.to_lowercase(), at)).collect(),
        }
    }

    /// The place of the heading `name`.
    fn place(&self, name: &str) -> Result<usize, Problem> {
        let found = self.exact.get(name).or_else(|| self.lower.get(&name.to_lowercase()));
        found.copied().ok_or_else(|| Problem::Asked(format!("the table has no column called \"{}\"", shown(name))))
    }
}

/// The places of the columns to keep, of the `count` of the table, in the order of the file.
fn kept_columns(headings: &Headings, count: usize, wanted: Option<&[&str]>) -> Result<Vec<usize>, Problem> {
    let Some(wanted) = wanted else { return Ok((0..count).collect()) };
    let mut kept = Vec::new();
    let mut seen = HashSet::new();
    for name in wanted {
        let at = headings.place(name)?;
        if !seen.insert(at) {
            return Err(Problem::Asked(format!("`columns` names the column \"{}\" twice", shown(name))));
        }
        kept.push(at);
    }
    if kept.is_empty() {
        return Err(Problem::Asked("`columns` must name at least one column".to_owned()));
    }
    kept.sort_unstable();
    Ok(kept)
}

/// The places of the rows to keep, in the order of the file.
fn kept_rows(count: usize, wanted: Option<&[u32]>) -> Result<Vec<usize>, Problem> {
    let Some(wanted) = wanted else { return Ok((0..count).collect()) };
    let mut kept = Vec::new();
    let mut seen = HashSet::new();
    for &number in wanted {
        let at = usize::try_from(number).ok().and_then(|n| n.checked_sub(1)).filter(|&at| at < count);
        let at = at.ok_or_else(|| Problem::Asked(format!("`filter` names row {number}, and the table's rows are 1 to {count}")))?;
        if !seen.insert(at) {
            return Err(Problem::Asked(format!("`filter` names row {number} twice")));
        }
        kept.push(at);
    }
    if kept.is_empty() {
        return Err(Problem::Asked("`filter` must name at least one row".to_owned()));
    }
    kept.sort_unstable();
    Ok(kept)
}

/// The field names of the kept columns (project rule): `_VisDM_` and the column's identity, the heading or the name gives a blank or a repeated
/// one, with every character that is no ASCII letter, digit or `_` made `_`; with headings off the identity is `Column<n>`, so a column is `_VisDM_Column<n>`; a name
/// another column has, ignoring case (a Shape Data row's name is compared so), gets `_2`, `_3` and so on.
fn field_names(kept: &[usize], headings: &[String], headers: bool) -> Vec<String> {
    let mut taken = HashSet::new();
    // The next number to try for a name, so that many equal ones are named without trying each number again.
    let mut next = HashMap::<String, usize>::new();
    kept.iter()
        .map(|&at| {
            let identity = if headers { headings.get(at).map_or("", String::as_str).to_owned() } else { format!("Column{}", at.saturating_add(1)) };
            let body: String = identity.chars().take(MAX_FIELD_BODY).map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' }).collect();
            let base = format!("{FIELD_PREFIX}{body}");
            let key = base.to_ascii_lowercase();
            let mut n = next.get(&key).copied().unwrap_or(1);
            loop {
                let name = if n == 1 { base.clone() } else { format!("{base}_{n}") };
                n = n.saturating_add(1);
                if taken.insert(name.to_ascii_lowercase()) {
                    next.insert(key, n);
                    return name;
                }
            }
        })
        .collect()
}

/// A cell's value in its column's type as a data set holds it: its text, and nothing for a blank.
fn value(cell: &table::Cell, ty: table::ColumnType) -> Cell {
    match cell.typed(ty) {
        table::Cell::Blank => None,
        typed => Some(typed.display().into()),
    }
}

/// The type of a column of the model for the type the reader worked out.
pub(crate) fn model_type(ty: table::ColumnType) -> ColumnType {
    match ty {
        table::ColumnType::String => ColumnType::String,
        table::ColumnType::Number => ColumnType::Number,
        table::ColumnType::Boolean => ColumnType::Boolean,
        table::ColumnType::Date => ColumnType::Date,
    }
}

/// The places in `kept_columns` of the key's columns a caller names. A key whose values repeat is taken.
fn key_columns(names: &[&str], headings: &Headings, kept_columns: &[usize]) -> Result<Vec<usize>, Problem> {
    let mut key = Vec::new();
    for name in names {
        let at = headings.place(name)?;
        let place = kept_columns.iter().position(|&k| k == at);
        let place = place.ok_or_else(|| Problem::Asked(format!("the key column \"{}\" is not one of the columns kept", shown(name))))?;
        if key.contains(&place) {
            return Err(Problem::Asked(format!("`key` names the column \"{}\" twice", shown(name))));
        }
        key.push(place);
    }
    if key.is_empty() {
        return Err(Problem::Asked("`key` must name at least one column, or be row_order".to_owned()));
    }
    Ok(key)
}

/// The first kept column, from the left, whose values in the kept rows are all there and all different, compared as keys compare them (project rule until the census reads the
/// reference's own suggestion); `None` when no column is.
fn suggested_key(types: &[table::ColumnType], kept_columns: &[usize], kept_rows: &[usize], values: &[Vec<Cell>]) -> Option<usize> {
    kept_columns.iter().enumerate().position(|(place, &at)| {
        let Some(&ty) = types.get(at) else { return false };
        let kind = model_type(ty);
        let mut seen = HashSet::with_capacity(kept_rows.len());
        kept_rows.iter().all(|&row| match values.get(row).and_then(|r| r.get(place)) {
            Some(cell @ Some(text)) if !text.is_empty() => seen.insert(KeyValue::of(kind, cell)),
            _ => false,
        })
    })
}

impl Read {
    /// The headings of the key's columns; empty for row order.
    pub fn key_headings(&self) -> Vec<&str> {
        self.key.iter().filter_map(|&place| self.kept_columns.get(place)).filter_map(|&at| self.headings.get(at)).map(String::as_str).collect()
    }

    /// The name an import gives the data set: the worksheet's name for a worksheet; otherwise the file's without its extension, followed by the name of a named range or a
    /// typed range.
    pub fn default_name(&self, file: &File) -> String {
        let name = match &self.worksheet {
            Some(sheet) => sheet.clone(),
            None => {
                let stem = if file.stem.trim().is_empty() { "Data" } else { file.stem.trim() };
                match &self.other {
                    Some(other) => format!("{stem} {other}"),
                    None => stem.to_owned(),
                }
            }
        };
        let name: String = name.chars().map(|c| if c.is_control() { ' ' } else { c }).take(MAX_DEFAULT_NAME).collect();
        let name = name.trim();
        if name.is_empty() { "Data".to_owned() } else { name.to_owned() }
    }

    /// The data set an import makes of the table: its columns, its rows, the key and where they came from.
    pub fn into_data_set(
        self,
        request: &Request<'_>,
        file: &File,
        source: &table::Source,
        name: String,
        time_refreshed: Option<Arc<str>>,
    ) -> NewDataSet {
        let identities: Vec<Arc<str>> = self.kept_columns.iter().filter_map(|&at| self.headings.get(at)).map(|h| Arc::from(h.as_str())).collect();
        let columns: Vec<Column> = identities
            .iter()
            .zip(&self.field_names)
            .zip(&self.kept_columns)
            .map(|((identity, field), &at)| {
                let ty = self.types.get(at).copied().map_or(ColumnType::String, model_type);
                Column::new(Arc::clone(identity), field.as_str()).of_type(ty)
            })
            .collect();
        let key_names: Vec<Arc<str>> = self.key.iter().filter_map(|&place| identities.get(place)).map(Arc::clone).collect();
        let key = if key_names.is_empty() { Key::RowOrder } else { Key::Columns(key_names) };
        let kept: HashSet<usize> = self.kept_rows.iter().copied().collect();
        // A row left out is told apart as a refresh will: by its key values, or by its place.
        let rows_left_out: Vec<Vec<Arc<str>>> = self
            .values
            .iter()
            .enumerate()
            .filter(|(at, _)| !kept.contains(at))
            .map(|(at, row)| {
                if self.key.is_empty() {
                    vec![Arc::from(at.saturating_add(1).to_string())]
                } else {
                    self.key.iter().map(|&place| Arc::from(row.get(place).and_then(|v| v.as_deref()).unwrap_or_default())).collect()
                }
            })
            .collect();
        let columns_kept = (identities.len() < self.headings.len()).then(|| identities.clone());
        let source = Source {
            kind: request.kind,
            path: Arc::from(file.path.as_str()),
            selection: self.selection.as_deref().map(Arc::from),
            named_range: self.named_range,
            headers: request.headers,
            delimiter: source.delimiter(),
            encoding: source.encoding().map(|e| Arc::from(e.name())),
            columns_kept,
            rows_left_out,
        };
        let mut values = self.values;
        let rows = self.kept_rows.iter().filter_map(|&at| values.get_mut(at).map(std::mem::take)).collect();
        NewDataSet { name, source: Some(source), columns, rows, key, time_refreshed }
    }
}
