//! The data sets of a document as the elements `data-recordsets`, `data-set` and those inside them of `vocab.rs`, and back (FEAT.LINKDATA.VSDX).
//!
//! The `data-recordsets` element stands in the document part, after the validation. It holds the window state (the order of the tabs, the tab in front and the sorts), what the file the data sets
//! came from held of the list ([`SetsRecord`]), and one `data-set` for each data set, in the order the model holds them. A data set holds its source, its columns, its rows, its links, its
//! conflicts and its Link Data rules, and what the file held of it ([`FileRecord`]): the other attributes and elements of its record, its connection and, for a read-only data set, the bytes of its
//! rows as base64.
//!
//! **An attribute the reader asks for is written even when its text is empty** (a file may give a column an empty label, which is the label it then has).
//!
//! **A row is one element**, its values one text ([`pack_cells`]), so that a table of thousands of rows costs thousands of items and not one for each value. A decode is charged before anything is
//! built: the element and its attributes, the bytes of each text, the room of a row's values by their number, and the counts against the model's caps before a record is made.

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::Passthrough;
use diacraft_doc::data_sets::{
    Cell, Column, ColumnType, Conflict, ConflictKind, Connection, DataSet, DataSetError, DataSetParts, DataSets, FileRecord, Key, Link, LinkReplace,
    LinkRule, LinkTarget, MAX_DATA_COLUMNS, MAX_DATA_ROWS, MAX_DATA_SETS, MAX_LINK_RULES, ReadOnly, Row, SetsRecord, Sort, Source, SourceKind,
    WindowState,
};

use super::decode::{Dec, Ours, limit};
use super::encode::{Encoder, NoSink};
use super::escape::{base64_decode, base64_encode};
use super::ext::Keyed;
use super::kept::Rest;
use super::vocab::{at, el};
use super::{CodecError, PREFIX, URN};
use crate::ns::Scope;

/// The most conflicts and the most links of one data set a decode reads: past this a file is refused before they are kept. The links are held to the model's own cap for a row besides.
const MAX_LINKS_PER_SET: usize = 1 << 20;

/// What each value of a row costs the model beside its text: its place in the row's list and an allocation of its own.
const CELL_BYTES: u64 = 48;

/// The values of a row as one text: the values in order with a tab between them; a backslash and a tab inside a value are written `\\` and `\t`, and a blank cell `\0`. A row has at least one
/// value, so the empty text is one value that is the empty text.
pub fn pack_cells<'a>(cells: impl IntoIterator<Item = Option<&'a str>>) -> String {
    let mut out = String::new();
    for (at, cell) in cells.into_iter().enumerate() {
        if at > 0 {
            out.push('\t');
        }
        let Some(text) = cell else {
            out.push_str("\\0");
            continue;
        };
        for c in text.chars() {
            match c {
                '\\' => out.push_str("\\\\"),
                '\t' => out.push_str("\\t"),
                other => out.push(other),
            }
        }
    }
    out
}

/// The values of a text [`pack_cells`] wrote, at most `most` of them: `None` for a text it never writes (an escape it does not know, `\0` beside other text) or one of more values.
pub fn unpack_cells(text: &str, most: usize) -> Option<Vec<Option<String>>> {
    let mut out = Vec::new();
    for piece in text.split('\t') {
        if out.len() >= most {
            return None;
        }
        if piece == "\\0" {
            out.push(None);
            continue;
        }
        let mut value = String::with_capacity(piece.len());
        let mut chars = piece.chars();
        while let Some(c) = chars.next() {
            if c != '\\' {
                value.push(c);
                continue;
            }
            match chars.next()? {
                '\\' => value.push('\\'),
                't' => value.push('\t'),
                _ => return None,
            }
        }
        out.push(Some(value));
    }
    Some(out)
}

/// An unpacked list as the model's texts, a blank value empty. The list is borrowed so that the new one gets room for its values and no more: collecting the
/// unpacked list itself would reuse its wider room, which the budget is not charged for.
fn shared_texts(values: &[Option<String>]) -> Vec<Arc<str>> {
    values.iter().map(|v| Arc::from(v.as_deref().unwrap_or_default())).collect()
}

/// The ids of the window's tabs as the file writes them: each followed by a semicolon.
fn tab_list(order: &[u32]) -> String {
    order.iter().map(|id| format!("{id};")).collect()
}

fn read_tab_list(text: &str) -> Option<Vec<u32>> {
    let mut out = Vec::new();
    for piece in text.split(';').filter(|p| !p.is_empty()) {
        if out.len() >= MAX_DATA_SETS {
            return None;
        }
        out.push(piece.parse::<u32>().ok()?);
    }
    Some(out)
}

impl Encoder<'_> {
    /// The `data-recordsets` element.
    pub(super) fn data_sets_el(&mut self, sets: &DataSets, keyed: &mut Keyed<'_>) -> Result<El, CodecError> {
        let mut e = self.elem(el::DATA_RECORDSETS);
        Self::put_u32(&mut e, at::NEXT_ID, sets.next_id(), 1);
        let window = sets.window();
        if !window.order.is_empty() {
            self.put_str(&mut e, at::TABS, &tab_list(&window.order))?;
        }
        Self::put_opt_u32(&mut e, at::ACTIVE, window.active);
        Self::put_flag(&mut e, at::REFRESH_ON_OPEN, window.refresh_on_open);
        let record = sets.file_record();
        if let Some(record) = record {
            Self::put_flag(&mut e, at::FROM_FILE, true);
            self.put_opt(&mut e, at::PART, record.recordsets_part.as_ref())?;
            self.raw_attrs(&mut e, &record.attrs)?;
            self.kept(&mut e, &record.kept)?;
        }
        self.take_keyed(&mut e, keyed, "data-recordsets", "")?;
        if let Some(record) = record {
            let c = self.data_connections_el(record)?;
            self.add(&mut e, c)?;
        }
        for sort in &window.sorts {
            let mut s = self.elem(el::DATA_SORT);
            s.attrs.push((at::SET.to_owned(), sort.set.to_string()));
            self.put_str(&mut s, at::COLUMN, &sort.column)?;
            Self::put_flag(&mut s, at::DESCENDING, !sort.ascending);
            self.add(&mut e, s)?;
        }
        for set in sets.iter() {
            let c = self.data_set_el(set, keyed)?;
            self.add(&mut e, c)?;
        }
        Ok(e)
    }

    fn data_connections_el(&mut self, record: &SetsRecord) -> Result<El, CodecError> {
        let mut e = self.elem(el::DATA_CONNECTIONS);
        self.put_opt(&mut e, at::PART, record.connections_part.as_ref())?;
        Self::put_u32(&mut e, at::NEXT_ID, record.next_connection_id, 0);
        self.raw_attrs(&mut e, &record.connections_attrs)?;
        self.kept(&mut e, &record.connections_kept)?;
        for connection in &record.unused_connections {
            let c = self.data_connection_el(connection)?;
            self.add(&mut e, c)?;
        }
        Ok(e)
    }

    fn data_connection_el(&mut self, connection: &Connection) -> Result<El, CodecError> {
        let mut e = self.elem(el::DATA_CONNECTION);
        e.attrs.push((at::ID.to_owned(), connection.id.to_string()));
        self.raw_attrs(&mut e, &connection.attrs)?;
        Ok(e)
    }

    fn data_set_el(&mut self, set: &DataSet, keyed: &mut Keyed<'_>) -> Result<El, CodecError> {
        let settings = set.settings();
        let mut e = self.elem(el::DATA_SET);
        e.attrs.push((at::ID.to_owned(), set.id().to_string()));
        self.put_req(&mut e, at::NAME, set.name())?;
        Self::put_u32(&mut e, at::NEXT_ROW, set.next_row_id(), 1);
        if let Key::Columns(named) = set.key() {
            let text = pack_cells(named.iter().map(|n| Some(&**n)));
            self.put_str(&mut e, at::KEY, &text)?;
        }
        Self::put_u32(&mut e, at::INTERVAL, settings.interval, 0);
        Self::put_flag(&mut e, at::OVERWRITE, settings.overwrite);
        Self::put_flag(&mut e, at::NO_CONFLICT_WINDOW, settings.no_conflict_window);
        if settings.replace_links != LinkReplace::Prompt {
            self.put_str(&mut e, at::REPLACE_LINKS, settings.replace_links.word())?;
        }
        Self::put_u32(&mut e, at::OPTIONS, settings.options, 0);
        self.put_opt(&mut e, at::REFRESHED, settings.time_refreshed.as_ref())?;
        if let Some(why) = set.read_only() {
            self.put_str(&mut e, at::READ_ONLY, why.word())?;
        }
        let record = set.file_record();
        if let Some(record) = record {
            Self::put_flag(&mut e, at::FROM_FILE, true);
            self.put_opt(&mut e, at::COMMAND, record.command.as_ref())?;
            self.put_opt(&mut e, at::PART, record.part.as_ref())?;
            self.put_opt(&mut e, at::REL_ID, record.rel_id.as_ref())?;
            if let Some(bytes) = &record.rowset {
                self.guard_bytes(bytes.len())?;
                let text = base64_encode(bytes);
                self.put_str(&mut e, at::ROWSET, &text)?;
            }
            self.raw_attrs(&mut e, &record.attrs)?;
            self.kept(&mut e, &record.kept)?;
        }
        self.take_keyed(&mut e, keyed, "data-set", &set.id().to_string())?;
        if let Some(source) = set.source() {
            let c = self.data_source_el(source)?;
            self.add(&mut e, c)?;
        }
        if let Some(connection) = record.and_then(|r| r.connection.as_deref()) {
            let c = self.data_connection_el(connection)?;
            self.add(&mut e, c)?;
        }
        let mut columns = self.elem(el::DATA_COLUMNS);
        if let Some(record) = record {
            self.raw_attrs(&mut columns, &record.columns_attrs)?;
        }
        for column in set.columns() {
            let c = self.data_column_el(column)?;
            self.add(&mut columns, c)?;
        }
        self.add(&mut e, columns)?;
        for row in set.rows() {
            let mut r = self.elem(el::DATA_ROW);
            r.attrs.push((at::ID.to_owned(), row.id.to_string()));
            let text = pack_cells(row.values.iter().map(Option::as_deref));
            self.put_str(&mut r, at::CELLS, &text)?;
            self.add(&mut e, r)?;
        }
        for link in set.links() {
            let mut l = self.elem(el::DATA_LINK);
            Self::put_u32(&mut l, at::ROW_REF, link.row, 0);
            Self::put_u32(&mut l, at::PAGE_ID, link.page, 0);
            Self::put_u32(&mut l, at::SHAPE_ID, link.shape, 0);
            self.add(&mut e, l)?;
        }
        for conflict in set.conflicts() {
            let mut c = self.elem(el::DATA_CONFLICT);
            Self::put_u32(&mut c, at::ROW_REF, conflict.row, 0);
            Self::put_u32(&mut c, at::PAGE_ID, conflict.page, 0);
            Self::put_u32(&mut c, at::SHAPE_ID, conflict.shape, 0);
            Self::put_flag(&mut c, at::REPEATED, conflict.kind == ConflictKind::RowRepeated);
            self.add(&mut e, c)?;
        }
        for rule in set.link_rules() {
            let mut r = self.elem(el::DATA_RULE);
            self.put_str(&mut r, at::COLUMN, &rule.column)?;
            match &rule.target {
                LinkTarget::Text => self.put_str(&mut r, at::TARGET, "text")?,
                LinkTarget::Name => self.put_str(&mut r, at::TARGET, "name")?,
                LinkTarget::Field(label) => {
                    self.put_str(&mut r, at::TARGET, "field")?;
                    self.put_str(&mut r, at::LABEL, label)?;
                }
            }
            self.add(&mut e, r)?;
        }
        Ok(e)
    }

    /// The `data-source` element: where a data set's rows came from.
    pub(super) fn data_source_el(&mut self, source: &Source) -> Result<El, CodecError> {
        let mut e = self.elem(el::DATA_SOURCE);
        self.put_str(&mut e, at::KIND, source.kind.word())?;
        self.put_str(&mut e, at::PATH, &source.path)?;
        self.put_opt(&mut e, at::SELECTION, source.selection.as_ref())?;
        Self::put_flag(&mut e, at::NAMED, source.named_range);
        Self::put_flag(&mut e, at::NO_HEADERS, !source.headers);
        if let Some(delimiter) = source.delimiter {
            let mut buffer = [0_u8; 4];
            self.put_str(&mut e, at::DELIMITER, delimiter.encode_utf8(&mut buffer))?;
        }
        self.put_opt(&mut e, at::ENCODING, source.encoding.as_ref())?;
        Self::put_flag(&mut e, at::SOME_COLUMNS, source.columns_kept.is_some());
        for name in source.columns_kept.iter().flatten() {
            let mut kept = self.elem(el::DATA_KEPT);
            self.put_str(&mut kept, at::NAME, name)?;
            self.add(&mut e, kept)?;
        }
        for row in &source.rows_left_out {
            let mut left = self.elem(el::DATA_LEFT_OUT);
            let text = pack_cells(row.iter().map(|v| Some(&**v)));
            self.put_str(&mut left, at::CELLS, &text)?;
            self.add(&mut e, left)?;
        }
        Ok(e)
    }

    fn data_column_el(&mut self, column: &Column) -> Result<El, CodecError> {
        let Column { identity, field_name, display_name, order, width, visible, kind, unit, currency, calendar, hyperlink, raw } = column;
        let mut e = self.elem(el::DATA_COLUMN);
        self.put_str(&mut e, at::NAME, identity)?;
        self.put_str(&mut e, at::FIELD, field_name)?;
        self.put_str(&mut e, at::LABEL, display_name)?;
        Self::put_u32(&mut e, at::ORDER, *order, 0);
        Self::put_u32(&mut e, at::WIDTH, *width, diacraft_doc::data_sets::DEFAULT_COLUMN_WIDTH);
        Self::put_flag(&mut e, at::HIDDEN, !*visible);
        Self::put_u32(&mut e, at::COLUMN_TYPE, u32::from(kind.code()), 0);
        self.put_opt(&mut e, at::UNIT, unit.as_ref())?;
        self.put_opt(&mut e, at::CURRENCY, currency.as_ref())?;
        Self::put_opt_u32(&mut e, at::CALENDAR, *calendar);
        Self::put_flag(&mut e, at::HYPERLINK, *hyperlink);
        self.raw_attrs(&mut e, raw)?;
        Ok(e)
    }
}

/// What a refusal of a data set says: the cap that was passed, or what is wrong.
fn refusal(dec: &Dec<'_>, error: &DataSetError) -> CodecError {
    match error {
        DataSetError::TooManySets => limit("data sets", MAX_DATA_SETS),
        DataSetError::TooManyColumns => limit("columns of a data set", MAX_DATA_COLUMNS),
        DataSetError::TooManyRows => limit("rows of a data set", MAX_DATA_ROWS),
        DataSetError::TooManyLinks => limit("shapes linked to a row", diacraft_doc::data_sets::MAX_ROW_LINKS),
        DataSetError::NoColumns => dec.bad("a data set with no column"),
        DataSetError::DuplicateColumn(_) => dec.bad("two columns of a data set with one name"),
        DataSetError::DuplicateSet(_) => dec.bad("two data sets with one number"),
        DataSetError::DuplicateRow { .. } => dec.bad("two rows of a data set with one number"),
        DataSetError::NoSuchRow { .. } => dec.bad("a link to a row the data set does not have"),
        DataSetError::NoSuchColumn { .. } => dec.bad("a key column the data set does not have"),
        DataSetError::WrongValueCount => dec.bad("a row without one value for each column"),
        DataSetError::DuplicateLink => dec.bad("a shape linked twice"),
        DataSetError::TooManyRules => limit("Link Data rules of a data set", MAX_LINK_RULES),
        _ => dec.bad("a data set that is not valid"),
    }
}

/// What a `data-set` element holds, as it is read.
#[derive(Default)]
struct SetRead {
    parts: DataSetParts,
    record: FileRecord,
    from_file: bool,
    columns: Vec<Column>,
    rules: Vec<LinkRule>,
}

impl Dec<'_> {
    /// The `data-recordsets` element. Each data set, column and row is counted against its cap before it is made.
    pub(super) fn data_sets(&mut self, e: &El, sc: &Scope<Ours>) -> Result<DataSets, CodecError> {
        let (mut next_id, mut tabs, mut active, mut from_file, mut part) = (1_u32, String::new(), None, false, None);
        let mut refresh_on_open = false;
        self.fields(e, sc, |d, n, v| {
            match n {
                at::NEXT_ID => next_id = d.u32(&v)?,
                at::TABS => tabs = v.into_owned(),
                at::ACTIVE => active = Some(d.u32(&v)?),
                at::REFRESH_ON_OPEN => refresh_on_open = d.flag(&v)?,
                at::FROM_FILE => from_file = d.flag(&v)?,
                at::PART => part = Some(Arc::<str>::from(&*v)),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let attrs = self.native_attrs(sc)?;
        let mut rest = Rest::default();
        let mut nodes = Passthrough::new();
        let mut sets: Vec<DataSet> = Vec::new();
        let mut sorts: Vec<Sort> = Vec::new();
        let mut record = SetsRecord::default();
        self.children(e, sc, Some(&mut nodes), |d, child, local, csc| {
            match local {
                el::DATA_SET => {
                    if sets.len() >= MAX_DATA_SETS {
                        return Err(limit("data sets", MAX_DATA_SETS));
                    }
                    sets.push(d.data_set(child, csc)?);
                }
                el::DATA_CONNECTIONS => d.data_connections(child, csc, &mut record)?,
                el::DATA_SORT => {
                    if sorts.len() >= MAX_DATA_SETS {
                        return Err(limit("sorts of data sets", MAX_DATA_SETS));
                    }
                    sorts.push(d.data_sort(child, csc)?);
                }
                el::ATTR | el::KEPT => return d.rest_child(&mut rest, child, csc),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        self.finish_record(attrs, nodes, "data-recordsets", "");
        let order = read_tab_list(&tabs).ok_or_else(|| self.bad("an order of tabs that is not a list of numbers"))?;
        let window = WindowState { order, active, sorts, refresh_on_open };
        let mut out = DataSets::from_parts(sets, next_id, window).map_err(|why| refusal(self, &why))?;
        if from_file {
            record.recordsets_part = part;
            record.attrs = rest.raw;
            record.kept = rest.kept;
            out.set_file_record(Some(record));
        }
        Ok(out)
    }

    fn data_connections(&mut self, e: &El, sc: &Scope<Ours>, record: &mut SetsRecord) -> Result<(), CodecError> {
        let (mut part, mut next) = (None, 0_u32);
        self.fields(e, sc, |d, n, v| {
            match n {
                at::PART => part = Some(Arc::<str>::from(&*v)),
                at::NEXT_ID => next = d.u32(&v)?,
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let _ = self.native_attrs(sc)?;
        let mut rest = Rest::default();
        let mut unused = Vec::new();
        self.children(e, sc, None, |d, child, local, csc| {
            match local {
                el::DATA_CONNECTION => {
                    if unused.len() >= MAX_DATA_SETS {
                        return Err(limit("connections no data set names", MAX_DATA_SETS));
                    }
                    unused.push(Arc::new(d.data_connection(child, csc)?));
                }
                el::ATTR | el::KEPT => return d.rest_child(&mut rest, child, csc),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        record.connections_part = part;
        record.next_connection_id = next;
        record.connections_attrs = rest.raw;
        record.connections_kept = rest.kept;
        record.unused_connections = unused;
        Ok(())
    }

    fn data_connection(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Connection, CodecError> {
        let mut id = None;
        self.fields(e, sc, |d, n, v| {
            if n == at::ID {
                id = Some(d.u32(&v)?);
                return Ok(true);
            }
            Ok(false)
        })?;
        let _ = self.native_attrs(sc)?;
        let Some(id) = id else { return Err(self.bad("a connection with no number")) };
        let mut rest = Rest::default();
        self.children(e, sc, None, |d, child, local, csc| if local == el::ATTR { d.rest_child(&mut rest, child, csc) } else { Ok(false) })?;
        Ok(Connection { id, attrs: rest.raw })
    }

    fn data_sort(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Sort, CodecError> {
        let (mut set, mut column, mut descending) = (None, None, false);
        self.fields(e, sc, |d, n, v| {
            match n {
                at::SET => set = Some(d.u32(&v)?),
                at::COLUMN => column = Some(Arc::<str>::from(&*v)),
                at::DESCENDING => descending = d.flag(&v)?,
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let _ = self.native_attrs(sc)?;
        self.children(e, sc, None, |_, _, _, _| Ok(false))?;
        let (Some(set), Some(column)) = (set, column) else { return Err(self.bad("a sort with no data set or no column")) };
        Ok(Sort { set, column, ascending: !descending })
    }

    fn data_set(&mut self, e: &El, sc: &Scope<Ours>) -> Result<DataSet, CodecError> {
        let mut read = SetRead::default();
        read.parts.next_row_id = 1;
        let (mut id, mut key) = (None, None);
        self.fields(e, sc, |d, n, v| {
            match n {
                at::ID => id = Some(d.u32(&v)?),
                at::NAME => read.parts.name = Arc::from(&*v),
                at::NEXT_ROW => read.parts.next_row_id = d.u32(&v)?,
                at::KEY => key = Some(v.into_owned()),
                at::INTERVAL => read.parts.settings.interval = d.u32(&v)?,
                at::OVERWRITE => read.parts.settings.overwrite = d.flag(&v)?,
                at::NO_CONFLICT_WINDOW => read.parts.settings.no_conflict_window = d.flag(&v)?,
                at::REPLACE_LINKS => {
                    read.parts.settings.replace_links = LinkReplace::from_word(&v).ok_or_else(|| d.bad("a link replace rule that is none"))?;
                }
                at::OPTIONS => read.parts.settings.options = d.u32(&v)?,
                at::REFRESHED => read.parts.settings.time_refreshed = Some(Arc::from(&*v)),
                at::READ_ONLY => {
                    read.parts.read_only = Some(ReadOnly::from_word(&v).ok_or_else(|| d.bad("a reason for a read-only data set that is none"))?)
                }
                at::FROM_FILE => read.from_file = d.flag(&v)?,
                at::COMMAND => read.record.command = Some(Arc::from(&*v)),
                at::PART => read.record.part = Some(Arc::from(&*v)),
                at::REL_ID => read.record.rel_id = Some(Arc::from(&*v)),
                at::ROWSET => {
                    d.budget.charge_bytes(u64::try_from(v.len()).unwrap_or(u64::MAX))?;
                    let bytes = base64_decode(&v).ok_or_else(|| d.bad("rows that are not base64"))?;
                    read.record.rowset = Some(Arc::from(bytes));
                }
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let attrs = self.native_attrs(sc)?;
        let Some(id) = id else { return Err(self.bad("a data set with no number")) };
        let mut rest = Rest::default();
        let mut nodes = Passthrough::new();
        self.children(e, sc, Some(&mut nodes), |d, child, local, csc| {
            match local {
                el::DATA_SOURCE if read.parts.source.is_none() => read.parts.source = Some(d.data_source(child, csc)?),
                el::DATA_CONNECTION if read.record.connection.is_none() => read.record.connection = Some(Arc::new(d.data_connection(child, csc)?)),
                el::DATA_COLUMNS => d.data_columns(child, csc, &mut read)?,
                el::DATA_ROW => {
                    if read.parts.rows.len() >= MAX_DATA_ROWS {
                        return Err(limit("rows of a data set", MAX_DATA_ROWS));
                    }
                    read.parts.rows.push(d.data_row(child, csc)?);
                }
                el::DATA_LINK => {
                    if read.parts.links.len() >= MAX_LINKS_PER_SET {
                        return Err(limit("links of a data set", MAX_LINKS_PER_SET));
                    }
                    read.parts.links.push(d.data_link(child, csc)?);
                }
                el::DATA_CONFLICT => {
                    if read.parts.conflicts.len() >= MAX_LINKS_PER_SET {
                        return Err(limit("conflicts of a data set", MAX_LINKS_PER_SET));
                    }
                    read.parts.conflicts.push(d.data_conflict(child, csc)?);
                }
                el::DATA_RULE => {
                    if read.rules.len() >= MAX_LINK_RULES {
                        return Err(limit("Link Data rules of a data set", MAX_LINK_RULES));
                    }
                    read.rules.push(d.data_rule(child, csc)?);
                }
                el::ATTR | el::KEPT => return d.rest_child(&mut rest, child, csc),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        self.finish_record(attrs, nodes, "data-set", &id.to_string());
        let SetRead { mut parts, mut record, from_file, columns, rules } = read;
        parts.id = id;
        parts.columns = columns;
        parts.key = match key {
            Some(text) => {
                let named = unpack_cells(&text, MAX_DATA_COLUMNS).ok_or_else(|| self.bad("a key that is not a list of columns"))?;
                Key::Columns(shared_texts(&named))
            }
            None => Key::RowOrder,
        };
        if from_file {
            record.attrs = rest.raw;
            record.kept = rest.kept;
            parts.file = Some(record);
        }
        let mut set = DataSet::new(parts).map_err(|why| refusal(self, &why))?;
        set.set_link_rules(rules).map_err(|why| refusal(self, &why))?;
        Ok(set)
    }

    /// The `data-source` element.
    pub(super) fn data_source(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Source, CodecError> {
        let (mut kind, mut path, mut selection, mut encoding) = (None, None, None, None);
        let (mut named, mut no_headers, mut delimiter, mut some_columns) = (false, false, None, false);
        self.fields(e, sc, |d, n, v| {
            match n {
                at::KIND => {
                    kind = match &*v {
                        "csv" => Some(SourceKind::Csv),
                        "xlsx" => Some(SourceKind::Xlsx),
                        _ => return Err(d.bad("a source of a kind that is none")),
                    };
                }
                at::PATH => path = Some(Arc::<str>::from(&*v)),
                at::SELECTION => selection = Some(Arc::<str>::from(&*v)),
                at::NAMED => named = d.flag(&v)?,
                at::NO_HEADERS => no_headers = d.flag(&v)?,
                at::DELIMITER => {
                    let mut chars = v.chars();
                    match (chars.next(), chars.next()) {
                        (Some(c), None) => delimiter = Some(c),
                        _ => return Err(d.bad("a delimiter that is not one character")),
                    }
                }
                at::ENCODING => encoding = Some(Arc::<str>::from(&*v)),
                at::SOME_COLUMNS => some_columns = d.flag(&v)?,
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let _ = self.native_attrs(sc)?;
        let (Some(kind), Some(path)) = (kind, path) else { return Err(self.bad("a source with no kind or no path")) };
        let mut columns_kept: Vec<Arc<str>> = Vec::new();
        let mut rows_left_out: Vec<Vec<Arc<str>>> = Vec::new();
        self.children(e, sc, None, |d, child, local, csc| {
            match local {
                el::DATA_KEPT => {
                    if columns_kept.len() >= MAX_DATA_COLUMNS {
                        return Err(limit("columns of a data set", MAX_DATA_COLUMNS));
                    }
                    columns_kept.push(d.data_kept(child, csc)?);
                }
                el::DATA_LEFT_OUT => {
                    if rows_left_out.len() >= MAX_DATA_ROWS {
                        return Err(limit("rows left out of a data set", MAX_DATA_ROWS));
                    }
                    rows_left_out.push(d.data_left_out(child, csc)?);
                }
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        Ok(Source {
            kind,
            path,
            selection,
            named_range: named,
            headers: !no_headers,
            delimiter,
            encoding,
            columns_kept: (some_columns || !columns_kept.is_empty()).then_some(columns_kept),
            rows_left_out,
        })
    }

    fn data_kept(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Arc<str>, CodecError> {
        let mut name = None;
        self.fields(e, sc, |_, n, v| {
            if n == at::NAME {
                name = Some(Arc::<str>::from(&*v));
                return Ok(true);
            }
            Ok(false)
        })?;
        let _ = self.native_attrs(sc)?;
        self.children(e, sc, None, |_, _, _, _| Ok(false))?;
        name.ok_or_else(|| self.bad("a kept column with no name"))
    }

    fn data_left_out(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Vec<Arc<str>>, CodecError> {
        Ok(shared_texts(&self.packed(e, sc)?))
    }

    /// The `cells` of an element, unpacked, with the room of its values charged before they are made.
    fn packed(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Vec<Option<String>>, CodecError> {
        let mut text = None;
        self.fields(e, sc, |_, n, v| {
            if n == at::CELLS {
                text = Some(v.into_owned());
                return Ok(true);
            }
            Ok(false)
        })?;
        let _ = self.native_attrs(sc)?;
        self.children(e, sc, None, |_, _, _, _| Ok(false))?;
        let text = text.unwrap_or_default();
        self.unpack_charged(&text)
    }

    fn unpack_charged(&mut self, text: &str) -> Result<Vec<Option<String>>, CodecError> {
        let count = text.bytes().filter(|b| *b == b'\t').count().saturating_add(1);
        if count > MAX_DATA_COLUMNS {
            return Err(limit("values of a row", MAX_DATA_COLUMNS));
        }
        self.budget.charge_bytes(u64::try_from(count).unwrap_or(u64::MAX).saturating_mul(CELL_BYTES))?;
        unpack_cells(text, MAX_DATA_COLUMNS).ok_or_else(|| self.bad("the values of a row that are not written as values are"))
    }

    fn data_columns(&mut self, e: &El, sc: &Scope<Ours>, read: &mut SetRead) -> Result<(), CodecError> {
        self.fields(e, sc, |_, _, _| Ok(false))?;
        let _ = self.native_attrs(sc)?;
        let mut rest = Rest::default();
        self.children(e, sc, None, |d, child, local, csc| {
            match local {
                el::DATA_COLUMN => {
                    if read.columns.len() >= MAX_DATA_COLUMNS {
                        return Err(limit("columns of a data set", MAX_DATA_COLUMNS));
                    }
                    read.columns.push(d.data_column(child, csc)?);
                }
                el::ATTR => return d.rest_child(&mut rest, child, csc),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        read.record.columns_attrs = rest.raw;
        Ok(())
    }

    fn data_column(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Column, CodecError> {
        let mut column = Column::new("", "");
        let (mut identity, mut field, mut label) = (None, None, None);
        self.fields(e, sc, |d, n, v| {
            match n {
                at::NAME => identity = Some(Arc::<str>::from(&*v)),
                at::FIELD => field = Some(Arc::<str>::from(&*v)),
                at::LABEL => label = Some(Arc::<str>::from(&*v)),
                at::ORDER => column.order = d.u32(&v)?,
                at::WIDTH => column.width = d.u32(&v)?,
                at::HIDDEN => column.visible = !d.flag(&v)?,
                at::COLUMN_TYPE => {
                    column.kind = ColumnType::from_code(d.u32(&v)?).ok_or_else(|| d.bad("a column of a type that is none"))?;
                }
                at::UNIT => column.unit = Some(Arc::from(&*v)),
                at::CURRENCY => column.currency = Some(Arc::from(&*v)),
                at::CALENDAR => column.calendar = Some(d.u32(&v)?),
                at::HYPERLINK => column.hyperlink = d.flag(&v)?,
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let _ = self.native_attrs(sc)?;
        let (Some(identity), Some(field), Some(label)) = (identity, field, label) else {
            return Err(self.bad("a column with no name, field or label"));
        };
        let mut rest = Rest::default();
        self.children(e, sc, None, |d, child, local, csc| if local == el::ATTR { d.rest_child(&mut rest, child, csc) } else { Ok(false) })?;
        column.identity = identity;
        column.field_name = field;
        column.display_name = label;
        column.raw = rest.raw;
        Ok(column)
    }

    fn data_row(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Row, CodecError> {
        let (mut id, mut text) = (None, None);
        self.fields(e, sc, |d, n, v| {
            match n {
                at::ID => id = Some(d.u32(&v)?),
                at::CELLS => text = Some(v.into_owned()),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let _ = self.native_attrs(sc)?;
        self.children(e, sc, None, |_, _, _, _| Ok(false))?;
        let Some(id) = id else { return Err(self.bad("a row with no number")) };
        let text = text.unwrap_or_default();
        let cells: Vec<Cell> = self.unpack_charged(&text)?.into_iter().map(|c| c.map(String::into_boxed_str)).collect();
        Ok(Row { id, values: cells.into_boxed_slice() })
    }

    /// The `row`, `page` and `shape` of a link or a conflict, and whether the conflict says the row is repeated.
    fn data_place(&mut self, e: &El, sc: &Scope<Ours>) -> Result<(u32, u32, u32, bool), CodecError> {
        let (mut row, mut page, mut shape, mut repeated) = (0_u32, 0_u32, 0_u32, false);
        self.fields(e, sc, |d, n, v| {
            match n {
                at::ROW_REF => row = d.u32(&v)?,
                at::PAGE_ID => page = d.u32(&v)?,
                at::SHAPE_ID => shape = d.u32(&v)?,
                at::REPEATED => repeated = d.flag(&v)?,
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let _ = self.native_attrs(sc)?;
        self.children(e, sc, None, |_, _, _, _| Ok(false))?;
        Ok((row, page, shape, repeated))
    }

    fn data_link(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Link, CodecError> {
        let (row, page, shape, _) = self.data_place(e, sc)?;
        Ok(Link { row, page, shape })
    }

    fn data_conflict(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Conflict, CodecError> {
        let (row, page, shape, repeated) = self.data_place(e, sc)?;
        let kind = if repeated { ConflictKind::RowRepeated } else { ConflictKind::RowDeleted };
        Ok(Conflict { row, page, shape, kind })
    }

    fn data_rule(&mut self, e: &El, sc: &Scope<Ours>) -> Result<LinkRule, CodecError> {
        let (mut column, mut target, mut label) = (None, None, Arc::<str>::from(""));
        self.fields(e, sc, |_, n, v| {
            match n {
                at::COLUMN => column = Some(Arc::<str>::from(&*v)),
                at::TARGET => target = Some(v.into_owned()),
                at::LABEL => label = Arc::from(&*v),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let _ = self.native_attrs(sc)?;
        self.children(e, sc, None, |_, _, _, _| Ok(false))?;
        let (Some(column), Some(target)) = (column, target) else { return Err(self.bad("a Link Data rule with no column or no target")) };
        let target = match target.as_str() {
            "text" => LinkTarget::Text,
            "name" => LinkTarget::Name,
            "field" => LinkTarget::Field(label),
            _ => return Err(self.bad("a Link Data rule that compares with nothing known")),
        };
        Ok(LinkRule { column, target })
    }
}

/// One `data-source`, as an element that declares the namespace: what a carrier keeps of where a data set's rows came from.
pub fn encode_data_source(source: &Source) -> Result<El, CodecError> {
    let mut sink = NoSink;
    let mut enc = Encoder::new(&mut sink);
    enc.begin_part();
    let mut e = enc.data_source_el(source)?;
    e.attrs.insert(0, (format!("xmlns:{PREFIX}"), URN.to_owned()));
    Ok(e)
}
