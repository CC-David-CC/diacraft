//! The forms of a package's data parts (FEAT.LINKDATA.VSDX): what a connection says of the file a data set
//! came from, and the ADO rowset that holds its rows. `read/data_sets.rs` reads the parts into [`diacraft_doc::data_sets`], and `write/data_sets.rs` writes them from it.
//!
//! **Opening a file never connects to, queries or reads what a connection names, and a connection string is never logged**: everything here reads text of the file and no
//! other file. Every name and value is hostile: the counts are capped before they are kept, and nothing indexes by a number the file gave.
//!
//! * **A workbook's connection** is an OLE DB connection whose extended properties say `Excel`; its command selects one worksheet (a name that ends in `$`), range (the sheet, `$` and the
//!   cells) or named range, in backquotes or brackets. A command of any other form makes the data set read only.
//! * **A text file's connection** is one whose extended properties say `text`: the data source is the folder and the command's table the file's name. The exact string the reference
//!   application writes is not read yet (census ask 1), so what DiaCraft writes is a provisional form.
//! * **The rows** are an ADO persisted rowset: a schema with an `AttributeType` for each column, the first being the row's number (`c0`), and a `z:row` for each row with an attribute for each
//!   value it has. A blank value is no attribute.

use std::collections::{HashMap, HashSet};

use diacraft_container::xml::{first_bad_char, is_name};
use diacraft_doc::data_sets::{ColumnType, Connection, DataSet, MAX_DATA_COLUMNS, MAX_DATA_ROWS, ReadOnly, Source, SourceKind};
use diacraft_opc::xml::{El, Node};

use crate::ns::Scope;

const VIS: &str = "http://schemas.microsoft.com/visio/2010/relationships/"; // brand-ok: a URI the format defines

pub(crate) const CT_CONNECTIONS: &str = "application/vnd.ms-visio.connections+xml"; // brand-ok: a content type the format defines
pub(crate) const CT_RECORDSETS: &str = "application/vnd.ms-visio.recordsets+xml"; // brand-ok: a content type the format defines
pub(crate) const CT_RECORDSET: &str = "application/vnd.ms-visio.recordset+xml"; // brand-ok: a content type the format defines

/// The namespaces of a rowset.
pub(crate) const NS_SCHEMA: &str = "uuid:BDC6E3F0-6DA3-11d1-A2A3-00AA00C14882";
pub(crate) const NS_DATATYPE: &str = "uuid:C2F41010-65B3-11d1-A29F-00AA00C14882";
pub(crate) const NS_ROWSET: &str = "urn:schemas-microsoft-com:rowset"; // brand-ok: a namespace the format defines
pub(crate) const NS_ROWS: &str = "#RowsetSchema";

/// The heading of the column that holds each row's number (the first column of every rowset).
pub(crate) const ROW_ID_HEADING: &str = "_Visio_RowID_"; // brand-ok: a column name the format defines

/// The provider DiaCraft names in the connections it writes.
const PROVIDER: &str = "Microsoft.ACE.OLEDB.12.0"; // brand-ok: a provider name the format's connection strings use

/// The most pairs of a connection string that are read.
const MAX_PAIRS: usize = 64;

pub(crate) fn connections_type() -> String {
    format!("{VIS}connections")
}

pub(crate) fn recordsets_type() -> String {
    format!("{VIS}recordsets")
}

pub(crate) fn recordset_type() -> String {
    format!("{VIS}recordset")
}

// ------------------------------------------------------------------------------------------------------------ connections

/// The `key=value` pairs of an OLE DB connection string, the keys in lower case and trimmed. A value may be in quotes, `"` or `'`, where a quote of the same kind is doubled; a value with none runs
/// to the next semicolon. At most [`MAX_PAIRS`] are read.
pub(crate) fn connection_pairs(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut chars = text.chars().peekable();
    while out.len() < MAX_PAIRS {
        let mut key = String::new();
        let mut equals = false;
        for c in chars.by_ref() {
            if c == '=' {
                equals = true;
                break;
            }
            if c == ';' {
                break;
            }
            key.push(c);
        }
        if !equals {
            if chars.peek().is_none() {
                break;
            }
            continue;
        }
        while chars.peek() == Some(&' ') {
            chars.next();
        }
        let mut value = String::new();
        match chars.peek().copied() {
            Some(quote @ ('"' | '\'')) => {
                chars.next();
                while let Some(c) = chars.next() {
                    if c != quote {
                        value.push(c);
                    } else if chars.peek() == Some(&quote) {
                        chars.next();
                        value.push(quote);
                    } else {
                        break;
                    }
                }
                // What follows the closing quote, up to the semicolon, is nothing.
                for c in chars.by_ref() {
                    if c == ';' {
                        break;
                    }
                }
            }
            _ => {
                for c in chars.by_ref() {
                    if c == ';' {
                        break;
                    }
                    value.push(c);
                }
                value.truncate(value.trim_end().len());
            }
        }
        out.push((key.trim().to_ascii_lowercase(), value));
    }
    out
}

fn pair<'a>(pairs: &'a [(String, String)], key: &str) -> Option<&'a str> {
    pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

/// A value as a connection string writes it: in quotes when it holds a character that would end or open a value.
fn quoted(value: &str) -> String {
    let plain = !value.contains([';', '"', '\'']) && value.trim() == value;
    if plain {
        value.to_owned()
    } else if value.contains('"') && !value.contains('\'') {
        format!("'{value}'")
    } else {
        format!("\"{}\"", value.replace('"', "\"\""))
    }
}

/// The table a command selects when it is `select * from` one table, in backquotes or brackets, and nothing more: a command of any other form (a `WHERE` clause, a join, a list of columns) is
/// one DiaCraft does not run.
pub(crate) fn command_table(command: &str) -> Option<String> {
    let rest = command.trim().strip_suffix(';').unwrap_or_else(|| command.trim()).trim_end();
    let rest = word(rest, "select")?;
    let rest = rest.strip_prefix('*')?.trim_start();
    let rest = word(rest, "from")?;
    let (open, close) = match rest.chars().next()? {
        '`' => ('`', '`'),
        '[' => ('[', ']'),
        _ => return None,
    };
    let mut inner = rest.strip_prefix(open)?.chars().peekable();
    let mut table = String::new();
    while let Some(c) = inner.next() {
        if c != close {
            table.push(c);
        } else if inner.peek() == Some(&close) {
            inner.next();
            table.push(close);
        } else {
            return (inner.next().is_none() && !table.is_empty()).then_some(table);
        }
    }
    None
}

/// `text` after the word `word` (any case) and the blanks after it.
fn word<'a>(text: &'a str, word: &str) -> Option<&'a str> {
    let head = text.get(..word.len())?;
    let rest = text.get(word.len()..)?;
    let ends = rest.starts_with(char::is_whitespace) || rest.starts_with('*');
    (head.eq_ignore_ascii_case(word) && ends).then(|| rest.trim_start())
}

/// Whether `text` is a range of cells as a workbook writes one: `A1` or `A1:D20`, with `$` before a letter or number allowed.
fn is_range(text: &str) -> bool {
    let cell = |c: &str| {
        let c = c.strip_prefix('$').unwrap_or(c);
        let letters = c.bytes().take_while(u8::is_ascii_alphabetic).count();
        let rest = c.get(letters..).unwrap_or_default();
        let rest = rest.strip_prefix('$').unwrap_or(rest);
        (1..=3).contains(&letters) && (1..=7).contains(&rest.len()) && rest.bytes().all(|b| b.is_ascii_digit())
    };
    match text.split_once(':') {
        Some((a, b)) => cell(a) && cell(b),
        None => cell(text),
    }
}

/// A worksheet's name as a data set's selection writes it before the `!` of a range: in single quotes when it has anything but letters, digits and underscores.
fn quote_sheet(name: &str) -> String {
    if !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_') {
        name.to_owned()
    } else {
        format!("'{}'", name.replace('\'', "''"))
    }
}

fn unquote_sheet(text: &str) -> String {
    match text.strip_prefix('\'').and_then(|t| t.strip_suffix('\'')) {
        Some(inner) => inner.replace("''", "'"),
        None => text.to_owned(),
    }
}

/// The selection of a workbook's table: `Sheet$` is the worksheet, `Sheet$A1:D20` the range, a name with no `$` a named range. `(selection, is a named range)`.
fn selection_of(table: &str) -> Option<(String, bool)> {
    if let Some(sheet) = table.strip_suffix('$') {
        return (!sheet.is_empty()).then(|| (sheet.to_owned(), false));
    }
    match table.rsplit_once('$') {
        // A range of cells may be written with `$` before its letters and numbers: the sheet ends at the first `$` after which a range follows.
        Some(_) => table.match_indices('$').find_map(|(at, _)| {
            let (sheet, cells) = (table.get(..at)?, table.get(at.checked_add(1)?..)?);
            (!sheet.is_empty() && is_range(cells)).then(|| (format!("{}!{cells}", quote_sheet(sheet)), false))
        }),
        None => Some((table.to_owned(), true)),
    }
}

/// The table a workbook source's command selects: the inverse of [`selection_of`].
fn table_of_selection(source: &Source) -> String {
    let selection = source.selection.as_deref().unwrap_or("Sheet1");
    if source.named_range {
        return selection.to_owned();
    }
    match selection.rsplit_once('!') {
        Some((sheet, cells)) => format!("{}${cells}", unquote_sheet(sheet)),
        None => format!("{}$", unquote_sheet(selection)),
    }
}

/// The folder and the file name of a path of either system.
fn split_path(path: &str) -> (String, &str) {
    match path.rfind(['/', '\\']) {
        Some(at) => {
            let (folder, file) = (path.get(..at).unwrap_or_default(), path.get(at.saturating_add(1)..).unwrap_or_default());
            let folder = if folder.is_empty() || folder.ends_with(':') { path.get(..at.saturating_add(1)).unwrap_or(folder) } else { folder };
            (folder.to_owned(), file)
        }
        None => (".".to_owned(), path),
    }
}

/// What a connection and a command say of a data set's source, and why DiaCraft cannot refresh from them when it cannot.
pub(crate) struct Reading {
    pub source: Option<Source>,
    pub why: Option<ReadOnly>,
}

/// The source the connection and the command name. The command is the data set's, or the connection's when the data set has none.
pub(crate) fn source_of(connection: &Connection, command: Option<&str>) -> Reading {
    let attr = |name: &str| connection.attrs.get(name).unwrap_or_default();
    let pairs = connection_pairs(attr("ConnectionString"));
    let command = command.filter(|c| !c.is_empty()).or_else(|| connection.attrs.get("Command"));
    let provider = pair(&pairs, "provider").unwrap_or_default().to_ascii_lowercase();
    let oledb = provider.starts_with("microsoft.ace.oledb") || provider.starts_with("microsoft.jet.oledb"); // brand-ok: provider names the format's connection strings use
    let properties: Vec<String> = pair(&pairs, "extended properties").unwrap_or_default().split(';').map(|p| p.trim().to_ascii_lowercase()).collect();
    let property =
        |name: &str| properties.iter().find_map(|p| p.strip_prefix(name).and_then(|rest| rest.trim_start().strip_prefix('=')).map(str::trim));
    let headers = property("hdr") != Some("no");
    let data_source = pair(&pairs, "data source").unwrap_or_default();
    let file_name = attr("FileName");
    let none = Reading { source: None, why: Some(ReadOnly::Connection) };
    if !oledb {
        return none;
    }
    let source = |kind: SourceKind, path: &str, selection: Option<String>, named_range: bool, delimiter: Option<char>| Source {
        kind,
        path: path.into(),
        selection: selection.map(Into::into),
        named_range,
        headers,
        delimiter,
        encoding: None,
        columns_kept: None,
        rows_left_out: Vec::new(),
    };
    if properties.iter().any(|p| p.starts_with("excel")) {
        let path = if data_source.is_empty() { file_name } else { data_source };
        if path.is_empty() {
            return none;
        }
        return match command.and_then(command_table).and_then(|t| selection_of(&t)) {
            Some((selection, named)) => Reading { source: Some(source(SourceKind::Xlsx, path, Some(selection), named, None)), why: None },
            None => Reading { source: Some(source(SourceKind::Xlsx, path, None, false, None)), why: Some(ReadOnly::Query) },
        };
    }
    if properties.first().is_some_and(|p| p == "text") {
        let delimiter = match property("fmt") {
            Some("tabdelimited") => Some('\t'),
            Some(format) => format.strip_prefix("delimited(").and_then(|f| f.strip_suffix(')')).and_then(|f| f.chars().next()).or(Some(',')),
            None => Some(','),
        };
        let table = command.and_then(command_table);
        let path = match (file_name.is_empty(), &table) {
            (false, _) => file_name.to_owned(),
            (true, Some(table)) if !data_source.is_empty() => {
                let separator = if data_source.contains('\\') { '\\' } else { '/' };
                format!("{}{separator}{table}", data_source.trim_end_matches(['/', '\\']))
            }
            _ => return none,
        };
        let why = table.is_none().then_some(ReadOnly::Query);
        return Reading { source: Some(source(SourceKind::Csv, &path, None, false, delimiter)), why };
    }
    none
}

/// What DiaCraft writes for a source: the connection string, the file name and the command.
pub(crate) struct Written {
    pub connection_string: String,
    pub file_name: String,
    pub command: String,
}

fn select(table: &str) -> String {
    format!("select * from `{}`", table.replace('`', "``"))
}

pub(crate) fn written_connection(source: &Source) -> Written {
    let headers = if source.headers { "YES" } else { "NO" };
    match source.kind {
        SourceKind::Xlsx => Written {
            connection_string: format!(
                "Provider={PROVIDER};User ID=Admin;Data Source={};Mode=Read;Extended Properties=\"HDR={headers};IMEX=1;MaxScanRows=0;Excel 12.0;\";Jet OLEDB:Engine Type=34;",
                quoted(&source.path)
            ),
            file_name: source.path.to_string(),
            command: select(&table_of_selection(source)),
        },
        SourceKind::Csv => {
            let (folder, file) = split_path(&source.path);
            Written {
                connection_string: format!(
                    "Provider={PROVIDER};Data Source={};Extended Properties=\"text;HDR={headers};FMT=Delimited\";",
                    quoted(&folder)
                ),
                file_name: source.path.to_string(),
                command: select(file),
            }
        }
    }
}

/// The connection string, the file name and the command a save writes for the data set: the file's own while they say its source, else those made from the source; `None` for a data set
/// that has neither.
pub(crate) fn connection_texts(set: &DataSet) -> Option<[String; 3]> {
    let record = set.file_record();
    let command = record.and_then(|r| r.command.as_deref());
    match (record.and_then(|r| r.connection.as_deref()), set.source()) {
        (Some(c), source) if set.read_only().is_some() || source.is_none_or(|s| connection_still_says(c, command, s)) => {
            let attr = |name: &str| c.attrs.get(name).unwrap_or_default().to_owned();
            let command = command.or_else(|| c.attrs.get("Command"));
            Some([attr("ConnectionString"), attr("FileName"), command.unwrap_or_default().to_owned()])
        }
        (_, Some(source)) => {
            let written = written_connection(source);
            Some([written.connection_string, written.file_name, written.command])
        }
        _ => None,
    }
}

/// Whether the connection a file held still says the source the data set has now: while it does, a save writes it as it was, keys of the provider and all. The delimiter, the encoding and the
/// columns and rows kept are not part of what a connection says.
pub(crate) fn connection_still_says(connection: &Connection, command: Option<&str>, source: &Source) -> bool {
    source_of(connection, command).source.is_some_and(|read| {
        read.kind == source.kind
            && read.path == source.path
            && read.selection == source.selection
            && read.named_range == source.named_range
            && read.headers == source.headers
    })
}

// ------------------------------------------------------------------------------------------------------------ the rows

/// A rowset as read: the heading of each column but the row number's, and the rows.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Rowset {
    pub headings: Vec<String>,
    pub rows: Vec<RowsetRow>,
}

/// A row of a rowset: the number it gives, and each value it has with the place of its heading. A blank value is not listed, so a row costs what its attributes cost and not a place for each
/// column: a part of many empty rows under many columns makes no large table before the reader has paid for one.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct RowsetRow {
    pub number: Option<u32>,
    pub values: Vec<(usize, String)>,
}

/// The rowset of a part's tree: `None` for a tree that is no rowset this reader takes (no schema, no row number column, a column or a row too many, or data that is not rows). The values are the
/// attributes' texts; a value the row has no attribute for is blank.
pub(crate) fn read_rowset(root: &El) -> Option<Rowset> {
    if root.local() != "xml" {
        return None;
    }
    let top = Scope::empty().enter(root);
    let (mut schema, mut data) = (None, None);
    for child in root.elements() {
        let sc = top.enter(child);
        match (child.local(), sc.uri_of_element(child).as_deref()) {
            ("Schema", Some(NS_SCHEMA)) if schema.is_none() => schema = Some((child, sc)),
            ("data", Some(NS_ROWSET)) if data.is_none() => data = Some((child, sc)),
            _ => {}
        }
    }
    let ((schema, schema_sc), (data, data_sc)) = (schema?, data?);
    let (element, element_sc) = schema.elements().find_map(|e| {
        let sc = schema_sc.enter(e);
        (e.local() == "ElementType" && sc.uri_of_element(e).as_deref() == Some(NS_SCHEMA)).then_some((e, sc))
    })?;
    // The attribute each column is, by its place: `None` for the column of row numbers.
    let mut places: HashMap<String, Option<usize>> = HashMap::new();
    let mut headings: Vec<String> = Vec::new();
    let mut has_numbers = false;
    for column in element.elements() {
        let sc = element_sc.enter(column);
        if column.local() != "AttributeType" || sc.uri_of_element(column).as_deref() != Some(NS_SCHEMA) {
            continue;
        }
        let name = column.attr("name")?;
        let heading = column.attrs.iter().find(|(k, _)| sc.is_attr_in(k, "name", NS_ROWSET)).map_or(name, |(_, v)| v.as_str());
        let place = if heading == ROW_ID_HEADING && !has_numbers {
            has_numbers = true;
            None
        } else {
            if headings.len() >= MAX_DATA_COLUMNS {
                return None;
            }
            headings.push(heading.to_owned());
            Some(headings.len() - 1)
        };
        if places.insert(name.to_owned(), place).is_some() {
            return None;
        }
    }
    if !has_numbers {
        return None;
    }
    let mut rows = Vec::new();
    for row in data.elements() {
        let sc = data_sc.enter(row);
        if row.local() != "row" || sc.uri_of_element(row).as_deref() != Some(NS_ROWS) || rows.len() >= MAX_DATA_ROWS {
            return None;
        }
        let mut read = RowsetRow::default();
        for (name, value) in &row.attrs {
            match places.get(name.as_str()) {
                Some(None) => read.number = value.trim().parse::<u32>().ok(),
                Some(Some(at)) => read.values.push((*at, value.clone())),
                None => {}
            }
        }
        rows.push(read);
    }
    Some(Rowset { headings, rows })
}

/// The rowset of the bytes of a part, for the fuzzer: what [`read_rowset`] makes of them within the default XML limits.
#[cfg(feature = "test-support")]
pub fn rowset_of_bytes(bytes: &[u8]) -> Option<Rowset> {
    let root = diacraft_opc::xml::parse_with(bytes, &diacraft_opc::xml::XmlLimits::default()).ok()?;
    read_rowset(&root)
}

/// `text` with every character XML cannot hold made a space, and whether any was.
pub(crate) fn xml_text(text: &str) -> (String, bool) {
    if first_bad_char(text).is_none() {
        return (text.to_owned(), false);
    }
    let mut buffer = [0_u8; 4];
    let cleaned = text.chars().map(|c| if first_bad_char(c.encode_utf8(&mut buffer)).is_none() { c } else { ' ' }).collect();
    (cleaned, true)
}

/// Whether `heading` can name an attribute of a row: an XML name with no colon that does not start `xml`.
fn is_attribute_name(heading: &str) -> bool {
    is_name(heading) && !heading.contains(':') && !heading.to_ascii_lowercase().starts_with("xml")
}

/// The name of the attribute of each column: its heading when that is an XML name, else `c<n>` with the heading in `rs:name`. `c0` is the row number's.
fn attribute_names(headings: &[&str]) -> Vec<String> {
    let mut used: HashSet<&str> = HashSet::from(["c0"]);
    let own: Vec<bool> = headings.iter().map(|h| is_attribute_name(h) && used.insert(h)).collect();
    let mut generated: HashSet<String> = HashSet::new();
    let mut next = 0_usize;
    headings
        .iter()
        .zip(own)
        .enumerate()
        .map(|(at, (heading, own))| {
            if own {
                return (*heading).to_owned();
            }
            next = next.max(at.saturating_add(1));
            loop {
                let name = format!("c{next}");
                next = next.saturating_add(1);
                if !used.contains(name.as_str()) && generated.insert(name.clone()) {
                    return name;
                }
            }
        })
        .collect()
}

fn is_number(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'+' | b'-' | b'e' | b'E')) && text.parse::<f64>().is_ok_and(f64::is_finite)
}

fn is_date_time(text: &str) -> bool {
    text.len() == 19
        && text.bytes().enumerate().all(|(at, b)| match at {
            4 | 7 => b == b'-',
            10 => b == b'T',
            13 | 16 => b == b':',
            _ => b.is_ascii_digit(),
        })
}

/// The ADO type of a column's values: a number or a date column whose every value reads as one, else text (a value that does not read as the type stays as its text).
fn ado_type(set: &DataSet, at: usize, kind: ColumnType) -> &'static str {
    let mut values = set.rows().iter().filter_map(|row| row.values.get(at).and_then(Option::as_deref)).peekable();
    if values.peek().is_none() {
        return match kind {
            ColumnType::Date => "dateTime",
            k if k.is_numeric() => "float",
            _ => "string",
        };
    }
    match kind {
        ColumnType::Date if values.all(is_date_time) => "dateTime",
        k if k.is_numeric() && values.all(is_number) => "float",
        _ => "string",
    }
}

fn element(name: &str, attrs: Vec<(String, String)>, children: Vec<El>) -> El {
    El { name: name.to_owned(), attrs, children: children.into_iter().map(Node::El).collect() }
}

fn attr(name: &str, value: impl Into<String>) -> (String, String) {
    (name.to_owned(), value.into())
}

fn attribute_type(name: &str, heading: Option<&str>, number: usize, ado: &str, longest: usize) -> El {
    let mut attrs = vec![attr("name", name)];
    if let Some(heading) = heading {
        attrs.push(attr("rs:name", heading));
    }
    attrs.extend([attr("rs:number", number.to_string()), attr("rs:nullable", "true"), attr("rs:maydefer", "true"), attr("rs:write", "true")]);
    let datatype = match ado {
        "int" => vec![attr("dt:type", "int"), attr("dt:maxLength", "4"), attr("rs:precision", "10"), attr("rs:fixedlength", "true")],
        "float" => vec![attr("dt:type", "float"), attr("dt:maxLength", "8"), attr("rs:precision", "15"), attr("rs:fixedlength", "true")],
        "dateTime" => vec![attr("dt:type", "dateTime"), attr("dt:maxLength", "16"), attr("rs:precision", "19"), attr("rs:fixedlength", "true")],
        _ => vec![attr("dt:type", "string"), attr("dt:maxLength", longest.max(255).to_string()), attr("rs:precision", "0")],
    };
    element("s:AttributeType", attrs, vec![element("s:datatype", datatype, Vec::new())])
}

/// The rowset of a data set, and whether a value held a character XML cannot hold, written as a space.
pub(crate) fn rowset_root(set: &DataSet) -> (El, bool) {
    let columns = set.columns();
    let mut cleaned_any = false;
    let headings: Vec<String> = columns
        .iter()
        .map(|c| {
            let (text, cleaned) = xml_text(&c.identity);
            cleaned_any |= cleaned;
            text
        })
        .collect();
    let names = attribute_names(&headings.iter().map(String::as_str).collect::<Vec<_>>());
    let mut longest = vec![0_usize; columns.len()];
    let mut rows = Vec::with_capacity(set.rows().len());
    for row in set.rows() {
        let mut attrs = vec![attr("c0", row.id.to_string())];
        for ((name, value), longest) in names.iter().zip(row.values.iter()).zip(longest.iter_mut()) {
            if let Some(value) = value {
                let (value, cleaned) = xml_text(value);
                cleaned_any |= cleaned;
                *longest = (*longest).max(value.chars().count());
                attrs.push((name.clone(), value));
            }
        }
        rows.push(element("z:row", attrs, Vec::new()));
    }
    let mut types = vec![attribute_type("c0", Some(ROW_ID_HEADING), 1, "int", 0)];
    for (at, (column, name)) in columns.iter().zip(&names).enumerate() {
        let heading = headings.get(at).map(String::as_str).filter(|h| *h != name.as_str());
        let ado = ado_type(set, at, column.kind);
        types.push(attribute_type(name, heading, at.saturating_add(2), ado, longest.get(at).copied().unwrap_or(0)));
    }
    types.push(element("s:extends", vec![attr("type", "rs:rowbase")], Vec::new()));
    let row_type = element("s:ElementType", vec![attr("name", "row"), attr("content", "eltOnly"), attr("rs:updatable", "true")], types);
    let schema = element("s:Schema", vec![attr("id", "RowsetSchema")], vec![row_type]);
    let data = element("rs:data", Vec::new(), rows);
    let root = element(
        "xml",
        vec![attr("xmlns:s", NS_SCHEMA), attr("xmlns:dt", NS_DATATYPE), attr("xmlns:rs", NS_ROWSET), attr("xmlns:z", NS_ROWS)],
        vec![schema, data],
    );
    (root, cleaned_any)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_connection_string_gives_its_pairs_with_quoted_values() {
        let pairs = connection_pairs("Provider=P;Data Source=\"C:\\a;b\\c.xlsx\";Extended Properties=\"HDR=YES;Excel 12.0;\";Mode=Read");
        assert_eq!(pair(&pairs, "provider"), Some("P"));
        assert_eq!(pair(&pairs, "data source"), Some("C:\\a;b\\c.xlsx"));
        assert_eq!(pair(&pairs, "extended properties"), Some("HDR=YES;Excel 12.0;"));
        assert_eq!(pair(&pairs, "mode"), Some("Read"));
    }

    #[test]
    fn a_value_is_quoted_so_that_it_reads_back() {
        for value in ["plain", "a;b", "say \"x\"", "it's", " padded ", "both \" and '"] {
            let pairs = connection_pairs(&format!("Data Source={};Mode=Read", quoted(value)));
            assert_eq!(pair(&pairs, "data source"), Some(value), "{value:?}");
            assert_eq!(pair(&pairs, "mode"), Some("Read"), "{value:?}");
        }
    }

    #[test]
    fn only_a_command_that_selects_all_of_one_table_is_read() {
        assert_eq!(command_table("select * from `Costs$`").as_deref(), Some("Costs$"));
        assert_eq!(command_table("SELECT * FROM [Sheet1$];").as_deref(), Some("Sheet1$"));
        assert_eq!(command_table("select * from `a``b$`").as_deref(), Some("a`b$"));
        for not in
            ["select * from `Sheet2$` WHERE `ID` IS NOT NULL", "select ID from `a`", "select * from a", "select * from `a` , `b`", "delete from `a`"]
        {
            assert_eq!(command_table(not), None, "{not}");
        }
    }

    #[test]
    fn a_table_is_a_sheet_a_range_or_a_name() {
        assert_eq!(selection_of("Costs$"), Some(("Costs".to_owned(), false)));
        assert_eq!(selection_of("Sheet1$A1:D20"), Some(("Sheet1!A1:D20".to_owned(), false)));
        assert_eq!(selection_of("My Sheet$A1:D20"), Some(("'My Sheet'!A1:D20".to_owned(), false)));
        assert_eq!(selection_of("Sheet1$$A$1:$D$20"), Some(("Sheet1!$A$1:$D$20".to_owned(), false)));
        assert_eq!(selection_of("Prices"), Some(("Prices".to_owned(), true)));
        assert_eq!(selection_of("a$b"), None);
    }

    #[test]
    fn a_column_name_that_is_no_xml_name_gets_one_of_its_own() {
        assert_eq!(attribute_names(&["ID", "Unit Cost", "c0", "c2", "ID"]), ["ID", "c3", "c4", "c2", "c5"]);
    }
}
