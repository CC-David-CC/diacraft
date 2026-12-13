//! The data parts read into the model (FEAT.LINKDATA.VSDX; the forms are `crate::data_parts`'s). The document's relationship
//! of the type `recordsets` names the list of data sets, the one of the type `connections` the list of connections, and each `DataRecordSet`'s `Rel` names the part of its rows.
//!
//! **Opening a file never connects to, queries or reads what a connection names**: the source is only what the connection's text says.
//!
//! **A data set DiaCraft cannot read in full is read only**: one with no rows part, rows that do not read, a column of a type that is none, a connection of another form or none,
//! or a command DiaCraft does not run. Its rows' bytes are kept, and a save writes them as they were.
//!
//! **What cannot be a data set of the model is held as bytes**, as before, with a note: a list that does not read, more data sets, columns or links than the model holds, two sets or
//! columns of one name, or more memory than the read has. A link or a conflict that names a shape the drawing does not have, a link that names a row the rows do not hold, and a row that repeats
//! another's number are left out with a note.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::data_sets::{
    Cell, Column, ColumnType, Conflict, ConflictKind, Connection, DEFAULT_COLUMN_WIDTH, DataSet, DataSetParts, DataSets, FileRecord, Key, Link,
    LinkRule, LinkTarget, MAX_DATA_COLUMNS, MAX_DATA_SETS, MAX_LINK_RULES, MAX_ROW_LINKS, ReadOnly, Row, SetsRecord, Sort, WindowState,
};
use diacraft_doc::{Document, Passthrough, RawAttrs, RawNode, ShapeList};
use diacraft_formula::currency_by_id;
use diacraft_opc::xml::El;
use diacraft_sheetxml::passthrough::{element_bytes, element_cost, keep, raw_element};

use crate::data_parts::{Rowset, connections_type, read_rowset, recordsets_type, source_of};
use crate::error::VsdxError;
use crate::ns::{NS_2012, NS_REL, Scope, ScopeExt};
use crate::reader::Reader;

/// The most bytes of one data part that is read: a rowset of 16,384 rows of a hundred short values is under this.
const MAX_DATA_PART_BYTES: u64 = 64 * 1024 * 1024;

/// The most attributes the model keeps beside the fields of one record, and the most elements beside them in a part.
const MAX_RAW_ATTRS: usize = 64;
const MAX_KEPT_ELEMENTS: usize = 1_000;

/// The most connections a part holds.
const MAX_CONNECTIONS: usize = 1_024;

/// The most links and conflicts of a data set.
const MAX_LINKS_PER_SET: usize = 1 << 20;

/// What the model keeps of each, beside its text.
const SET_BYTES: u64 = 1_024;
const COLUMN_BYTES: u64 = 384;
const ROW_BYTES: u64 = 192;
const CELL_BYTES: u64 = 48;
const LINK_BYTES: u64 = 128;
const KEPT_ITEM_BYTES: u64 = 128;

/// Why the parts stay parts held as bytes: `None` for parts that are another writer's.
struct Held(Option<&'static str>);

impl Held {
    fn because(why: &'static str) -> Held {
        Held(Some(why))
    }
}

/// A number as the format writes it.
fn number(text: &str) -> Option<u32> {
    crate::comments::number(text)
}

fn flag(text: &str) -> bool {
    matches!(text, "1" | "true")
}

/// Whether the attribute is a declaration of one of the namespaces the writer declares, or `xml:space`: no content.
fn declaration(name: &str, value: &str) -> bool {
    name == "xml:space" || (name == "xmlns" && value == NS_2012) || (name.starts_with("xmlns:") && value == NS_REL)
}

fn keep_attr(raw: &mut RawAttrs, name: &str, value: &str) -> Result<(), Held> {
    if raw.len() >= MAX_RAW_ATTRS {
        return Err(Held::because("a record with more attributes than the model keeps"));
    }
    raw.push(name, value);
    Ok(())
}

/// The connections of the connections part.
#[derive(Default)]
struct ConnectionList {
    list: Vec<Arc<Connection>>,
    attrs: RawAttrs,
    kept: Passthrough,
    next: u32,
}

/// The shapes of the drawing, as `(page, shape)`, made when a link or a conflict first asks.
#[derive(Default)]
struct Present(Option<HashSet<(u32, u32)>>);

impl Present {
    fn holds(&mut self, doc: &Document, at: (u32, u32)) -> bool {
        self.0
            .get_or_insert_with(|| {
                let mut out = HashSet::new();
                for page in doc.pages.iter() {
                    let mut lists: Vec<&ShapeList> = vec![&page.shapes];
                    while let Some(list) = lists.pop() {
                        for shape in list.iter() {
                            out.insert((page.id, shape.id));
                            if !shape.children.is_empty() {
                                lists.push(&shape.children);
                            }
                        }
                    }
                }
                out
            })
            .contains(&at)
    }
}

/// What a `DataRecordSet` element says, before its rows are read.
#[derive(Default)]
struct Element<'a> {
    id: Option<u32>,
    connection: Option<u32>,
    row_order: Option<Arc<str>>,
    rel_id: Option<String>,
    columns: Vec<Column>,
    bad_type: bool,
    sort: Option<(Arc<str>, bool)>,
    keys: Vec<Arc<str>>,
    key_elements: Vec<(usize, &'a El)>,
    maps: Vec<(u32, u32, u32)>,
    conflicts: Vec<(u32, u32, u32)>,
    rules: Vec<LinkRule>,
    parts: DataSetParts,
    record: FileRecord,
}

/// A data set read, with what the list needs of it.
struct One {
    set: DataSet,
    sort: Option<(Arc<str>, bool)>,
    /// The part of its rows, to be one the model rebuilds, and the relationship to it when its target is as the writer spells it.
    part: Option<String>,
    derived: Option<String>,
    connection: Option<u32>,
}

/// One `AutoLinkComparison`: the column and what of a shape it was compared with, `ContextType` 1 the shape's text and 2 the shape data field `ContextTypeLabel` names. `None` for a
/// rule of another kind or of a column the data set does not have.
fn link_rule(e: &El, columns: &[Column]) -> Option<LinkRule> {
    let named = e.attr("ColumnName")?;
    let column = columns.iter().find(|c| &*c.identity == named)?;
    let target = match e.attr("ContextType").and_then(number)? {
        1 => LinkTarget::Text,
        2 => LinkTarget::Field(Arc::from(e.attr("ContextTypeLabel").unwrap_or_default())),
        _ => return None,
    };
    Some(LinkRule { column: Arc::clone(&column.identity), target })
}

/// One `DataColumn`, and whether its `DataType` is none of the eight.
fn column(e: &El, at: usize) -> Result<(Column, bool), Held> {
    let required = |name: &str| e.attr(name).filter(|v| !v.is_empty()).ok_or(Held::because("a column with no ColumnNameID or Name"));
    let identity: Arc<str> = Arc::from(required("ColumnNameID")?);
    let mut column = Column::new(Arc::clone(&identity), required("Name")?);
    column.order = u32::try_from(at).unwrap_or(u32::MAX);
    column.width = DEFAULT_COLUMN_WIDTH;
    let mut bad_type = false;
    if let Some(read) = e.attr("DataType") {
        match number(read).and_then(ColumnType::from_code) {
            Some(kind) => column.kind = kind,
            None => bad_type = true,
        }
    }
    for (k, v) in &e.attrs {
        let v = v.as_str();
        match k.as_str() {
            "ColumnNameID" | "Name" => {}
            "Label" => column.display_name = Arc::from(v),
            "DisplayOrder" => column.order = number(v).unwrap_or(column.order),
            "DisplayWidth" => column.width = number(v).unwrap_or(column.width),
            "DataType" => {
                // A number of the eight is the type; `0` and anything else is also kept as it was.
                if bad_type || column.kind == ColumnType::String {
                    keep_attr(&mut column.raw, k, v)?;
                }
            }
            // The date's own unit is the writer's to add.
            "UnitType" if column.kind == ColumnType::Date && v == "DATE" => {}
            "UnitType" => column.unit = Some(Arc::from(v)),
            "Mapped" if v == "0" || v == "false" => column.visible = false,
            "Hyperlink" if flag(v) => column.hyperlink = true,
            "Currency" => {
                let code = number(v).and_then(|n| i32::try_from(n).ok()).and_then(currency_by_id);
                match code.filter(|_| column.kind == ColumnType::Currency) {
                    Some(c) => column.currency = Some(Arc::from(c.code)),
                    None => keep_attr(&mut column.raw, k, v)?,
                }
            }
            "Calendar" => match number(v).filter(|n| *n != 0) {
                Some(n) => column.calendar = Some(n),
                None => keep_attr(&mut column.raw, k, v)?,
            },
            _ => keep_attr(&mut column.raw, k, v)?,
        }
    }
    Ok((column, bad_type))
}

impl Reader<'_> {
    /// The data parts, found by the document's relationships, into [`Document::data_sets`]: see the module documentation.
    pub(crate) fn read_data_sets(&mut self, doc_rels: &diacraft_opc::Rels, doc: &mut Document) -> Result<(), VsdxError> {
        let Some(recordsets) = self.target_of(doc_rels, &recordsets_type()) else { return Ok(()) };
        if self.bytes_of(&recordsets).is_none() {
            return Ok(());
        }
        let connections = self.target_of(doc_rels, &connections_type()).filter(|p| self.bytes_of(p).is_some());
        let rels = match self.rels_of(&recordsets) {
            Ok(rels) => rels,
            // Damaged relationships are no reason to refuse the drawing: they are held as the bytes they are with the parts (`held.rs`).
            Err(VsdxError::Package(_)) => {
                self.data_held_as_parts("the relationships of the list of data sets do not read");
                return Ok(());
            }
            Err(other) => return Err(other),
        };
        match self.record_sets(&recordsets, &rels, connections.as_deref(), doc) {
            Ok((sets, taken, derived)) => {
                for part in taken {
                    self.rebuild(&part)?;
                }
                self.rebuild(&recordsets)?;
                if let Some(part) = &connections {
                    self.rebuild(part)?;
                }
                self.hold_rows(&recordsets, &rels.items, &derived)?;
                doc.data_sets = Arc::new(sets);
            }
            // A list in another namespace is some other writer's part: it stays as the bytes it is, with no word.
            Err(Held(None)) => {}
            Err(Held(Some(why))) => self.data_held_as_parts(why),
        }
        Ok(())
    }

    /// Says that the data parts stay parts held as bytes, and why.
    fn data_held_as_parts(&mut self, why: &str) {
        self.notes.warn("data_sets_unreadable", || format!("the data of the drawing is held as the parts it is: {why}"));
    }

    /// A data part's tree, held in the pool until the caller gives its bytes back; `None` for one that does not read, is too large or does not fit. **Each parse comes out of the read's total of
    /// XML bytes**: a part of rows is parsed for every data set that names it.
    fn data_tree(&mut self, name: &str) -> Result<Option<(El, u64)>, Held> {
        let Some(bytes) = self.bytes_of(name).filter(|bytes| bytes.len() as u64 <= MAX_DATA_PART_BYTES) else { return Ok(None) };
        self.take_xml_bytes(bytes.len()).map_err(|_| Held::because("more XML than the read takes"))?;
        self.current_part = Some(crate::unheld::part_label("a data part", name));
        let Ok(limits) = self.xml_limits(bytes) else { return Ok(None) };
        let Ok(root) = crate::work::parse(bytes, &limits) else { return Ok(None) };
        let held = self.xml.note(&root);
        Ok(self.take_exact(held).is_ok().then_some((root, held)))
    }

    fn pay(&mut self, bytes: u64) -> Result<(), Held> {
        self.take_bytes(bytes).map_err(|_| Held::because("the memory of the read is spent"))
    }

    fn keep_child(&mut self, kept: &mut Passthrough, typed: usize, child: &El) -> Result<(), Held> {
        if kept.len() >= MAX_KEPT_ELEMENTS {
            return Err(Held::because("more elements the model has no field for than it keeps"));
        }
        self.pay((element_cost(child) as u64).saturating_mul(KEPT_ITEM_BYTES).saturating_add(element_bytes(child) as u64))?;
        keep(kept, typed, RawNode::Element(raw_element(child)));
        Ok(())
    }

    fn connection_list(&mut self, part: &str) -> Result<ConnectionList, Held> {
        let (root, held) = self.data_tree(part)?.ok_or(Held::because("the connections part does not read"))?;
        let list = self.connections_of(&root);
        self.give_bytes(held);
        list
    }

    fn connections_of(&mut self, root: &El) -> Result<ConnectionList, Held> {
        let sc = Scope::empty().enter(root);
        if !sc.ns_of(root).is_ours() {
            return Err(Held(None));
        }
        if root.local() != "DataConnections" {
            return Err(Held::because("the connections part is not a list of connections"));
        }
        let mut out = ConnectionList::default();
        for (k, v) in &root.attrs {
            match k.as_str() {
                "NextID" => out.next = number(v).unwrap_or(0),
                _ if declaration(k, v) => {}
                _ => keep_attr(&mut out.attrs, k, v)?,
            }
        }
        let mut typed = 0_usize;
        for child in root.elements() {
            if child.local() != "DataConnection" {
                self.keep_child(&mut out.kept, typed, child)?;
                continue;
            }
            if out.list.len() >= MAX_CONNECTIONS {
                return Err(Held::because("more connections than the model holds"));
            }
            let id = child.attr("ID").and_then(number).ok_or(Held::because("a connection with no ID"))?;
            let mut attrs = RawAttrs::new();
            for (k, v) in child.attrs.iter().filter(|(k, _)| k != "ID") {
                self.pay((k.len() as u64).saturating_add(v.len() as u64).saturating_add(64))?;
                keep_attr(&mut attrs, k, v)?;
            }
            out.list.push(Arc::new(Connection { id, attrs }));
            typed += 1;
        }
        Ok(out)
    }

    /// The data sets the list holds, with the parts of rows the model takes and the relationships it says whole.
    fn record_sets(
        &mut self,
        recordsets: &str,
        rels: &diacraft_opc::Rels,
        connections: Option<&str>,
        doc: &Document,
    ) -> Result<(DataSets, Vec<String>, HashSet<String>), Held> {
        let list = match connections {
            Some(part) => self.connection_list(part)?,
            None => ConnectionList::default(),
        };
        let (root, held) = self.data_tree(recordsets)?.ok_or(Held::because("the list of data sets does not read"))?;
        let read = self.record_sets_of(&root, recordsets, rels, &list, doc);
        self.give_bytes(held);
        let (mut sets, taken, derived) = read?;
        // A save writes the parts of rows and takes out those of a data set that is gone: none may be a part of something else.
        if !taken.is_empty() && self.is_of_something_else(recordsets, &taken) {
            return Err(Held::because("the rows of a data set are a part of something else of the drawing"));
        }
        if let Some(record) = sets.file_record() {
            let mut record = record.clone();
            record.connections_part = connections.map(Arc::from);
            record.next_connection_id = list.next;
            record.connections_attrs = list.attrs;
            record.connections_kept = list.kept;
            sets.set_file_record(Some(record));
        }
        Ok((sets, taken, derived))
    }

    fn record_sets_of(
        &mut self,
        root: &El,
        recordsets: &str,
        rels: &diacraft_opc::Rels,
        connections: &ConnectionList,
        doc: &Document,
    ) -> Result<(DataSets, Vec<String>, HashSet<String>), Held> {
        let sc = Scope::empty().enter(root);
        if !sc.ns_of(root).is_ours() {
            return Err(Held(None));
        }
        if root.local() != "DataRecordSets" {
            return Err(Held::because("the list of data sets is not one"));
        }
        let mut record = SetsRecord { recordsets_part: Some(Arc::from(recordsets)), ..SetsRecord::default() };
        let (mut next_id, mut active, mut order) = (1_u32, None, Vec::new());
        for (k, v) in &root.attrs {
            match k.as_str() {
                "NextID" => next_id = number(v).unwrap_or(1),
                "ActiveRecordsetID" => active = number(v),
                "DataWindowOrder" => order = v.split(';').filter_map(number).take(MAX_DATA_SETS).collect(),
                _ if declaration(k, v) => {}
                _ => keep_attr(&mut record.attrs, k, v)?,
            }
        }
        let mut sets = Vec::new();
        let mut sorts = Vec::new();
        let mut taken = Vec::new();
        let mut derived = HashSet::new();
        let mut used = HashSet::new();
        let mut present = Present::default();
        for child in root.elements() {
            let csc = sc.enter(child);
            if child.local() != "DataRecordSet" || !csc.ns_of(child).is_ours() {
                self.keep_child(&mut record.kept, sets.len(), child)?;
                continue;
            }
            if sets.len() >= MAX_DATA_SETS {
                return Err(Held::because("more data sets than the model holds"));
            }
            let element = self.record_set_element(child, &csc)?;
            let one = self.record_set(element, recordsets, rels, connections, doc, &mut present)?;
            if let Some((column, ascending)) = one.sort {
                sorts.push(Sort { set: one.set.id(), column, ascending });
            }
            taken.extend(one.part);
            derived.extend(one.derived);
            used.extend(one.connection);
            sets.push(one.set);
        }
        record.unused_connections = connections.list.iter().filter(|c| !used.contains(&c.id)).cloned().collect();
        let active = active.filter(|id| sets.iter().any(|s: &DataSet| s.id() == *id));
        // What a VSDX file says of Refresh Data's box is in DiaCraft's own part (`carry`), which is read after this.
        let window = WindowState { order, active, sorts, refresh_on_open: false };
        let mut out = DataSets::from_parts(sets, next_id, window).map_err(|_| Held::because("two data sets with one ID"))?;
        out.set_file_record(Some(record));
        Ok((out, taken, derived))
    }

    /// The attributes and children of a `DataRecordSet`.
    fn record_set_element<'a>(&mut self, e: &'a El, sc: &Scope) -> Result<Element<'a>, Held> {
        let text: usize = e.attrs.iter().map(|(k, v)| k.len().saturating_add(v.len())).sum();
        self.pay(SET_BYTES.saturating_add(text as u64))?;
        let mut out = Element::default();
        for (k, v) in &e.attrs {
            let v = v.as_str();
            match k.as_str() {
                "ID" => out.id = number(v),
                "ConnectionID" => out.connection = number(v),
                "Command" => out.record.command = Some(Arc::from(v)),
                "Name" => out.parts.name = Arc::from(v),
                "TimeRefreshed" => out.parts.settings.time_refreshed = Some(Arc::from(v)),
                "NextRowID" => out.parts.next_row_id = number(v).unwrap_or(0),
                "RowOrder" => out.row_order = Some(Arc::from(v)),
                "RefreshOverwriteAll" => out.parts.settings.overwrite = flag(v),
                "RefreshNoReconciliationUI" => out.parts.settings.no_conflict_window = flag(v),
                "RefreshInterval" => out.parts.settings.interval = number(v).unwrap_or(0),
                "Options" => out.parts.settings.options = number(v).unwrap_or(0),
                _ if declaration(k, v) => {}
                _ => keep_attr(&mut out.record.attrs, k, v)?,
            }
        }
        let mut typed = 0_usize;
        for child in e.elements() {
            let csc = sc.enter(child);
            let ours = csc.ns_of(child).is_ours();
            let ids =
                |a: &str, b: &str, c: &str| Some((child.attr(a).and_then(number)?, child.attr(b).and_then(number)?, child.attr(c).and_then(number)?));
            match child.local() {
                "Rel" if ours && out.rel_id.is_none() => out.rel_id = csc.rel_id(child).map(str::to_owned),
                "DataColumns" if ours && out.columns.is_empty() => self.data_columns(child, &mut out)?,
                "PrimaryKey" if ours => {
                    // Every one counts, whether it names a column or not.
                    if out.key_elements.len() >= MAX_DATA_COLUMNS {
                        return Err(Held::because("a key of more columns than the model holds"));
                    }
                    out.keys.extend(child.attr("ColumnNameID").map(Arc::from));
                    out.key_elements.push((typed, child));
                }
                "RowMap" if ours => {
                    if out.maps.len() >= MAX_LINKS_PER_SET {
                        return Err(Held::because("more links than the model holds"));
                    }
                    self.pay(LINK_BYTES)?;
                    out.maps.extend(ids("RowID", "PageID", "ShapeID"));
                }
                "RefreshConflict" if ours => {
                    if out.conflicts.len() >= MAX_LINKS_PER_SET {
                        return Err(Held::because("more conflicts than the model holds"));
                    }
                    self.pay(LINK_BYTES)?;
                    out.conflicts.extend(ids("RowID", "PageID", "ShapeID"));
                }
                "AutoLinkComparison" if ours => {
                    self.pay(LINK_BYTES)?;
                    match link_rule(child, &out.columns).filter(|_| out.rules.len() < MAX_LINK_RULES) {
                        Some(rule) => out.rules.push(rule),
                        // A rule the model cannot hold stays as it was.
                        None => {
                            self.keep_child(&mut out.record.kept, typed, child)?;
                            continue;
                        }
                    }
                }
                _ => {
                    self.keep_child(&mut out.record.kept, typed, child)?;
                    continue;
                }
            }
            typed += 1;
        }
        Ok(out)
    }

    fn data_columns(&mut self, e: &El, out: &mut Element<'_>) -> Result<(), Held> {
        let (mut sort_column, mut ascending) = (None, true);
        for (k, v) in &e.attrs {
            match k.as_str() {
                "SortColumn" => sort_column = Some(v.as_str()),
                "SortAsc" => ascending = !(v == "0" || v == "false"),
                _ if declaration(k, v) => {}
                _ => keep_attr(&mut out.record.columns_attrs, k, v)?,
            }
        }
        for child in e.elements().filter(|c| c.local() == "DataColumn") {
            if out.columns.len() >= MAX_DATA_COLUMNS {
                return Err(Held::because("more columns than a data set holds"));
            }
            let size: usize = child.attrs.iter().map(|(k, v)| k.len().saturating_add(v.len())).sum();
            self.pay(COLUMN_BYTES.saturating_add(size as u64))?;
            let (column, bad) = column(child, out.columns.len())?;
            out.bad_type |= bad;
            out.columns.push(column);
        }
        // The column a sort names is found by its name, else by the name of its field.
        out.sort = sort_column.and_then(|named| {
            let found = out.columns.iter().find(|c| &*c.identity == named).or_else(|| out.columns.iter().find(|c| &*c.field_name == named))?;
            Some((Arc::clone(&found.identity), ascending))
        });
        Ok(())
    }

    /// A data set of an element: its rows, its connection, its links and conflicts.
    fn record_set(
        &mut self,
        mut e: Element<'_>,
        recordsets: &str,
        rels: &diacraft_opc::Rels,
        connections: &ConnectionList,
        doc: &Document,
        present: &mut Present,
    ) -> Result<One, Held> {
        let id = e.id.ok_or(Held::because("a data set with no ID"))?;
        let rel = e.rel_id.as_deref().and_then(|id| rels.items.iter().find(|r| r.id == id));
        let part = rel.and_then(|r| r.target.clone()).filter(|p| self.bytes_of(p).is_some());
        let mut why = match &part {
            Some(_) => None,
            None => Some(ReadOnly::NoRows),
        };
        let rows = match &part {
            Some(part) => match self.rows_of_part(part, &e.columns)? {
                Some(rows) => rows,
                None => {
                    why = Some(ReadOnly::Rows);
                    Vec::new()
                }
            },
            None => Vec::new(),
        };
        if e.bad_type {
            why = why.or(Some(ReadOnly::ColumnType));
        }
        let connection = e.connection.and_then(|id| connections.list.iter().find(|c| c.id == id));
        match connection {
            Some(connection) => {
                let reading = source_of(connection, e.record.command.as_deref());
                e.parts.source = reading.source;
                why = why.or(reading.why);
                e.record.connection = Some(Arc::clone(connection));
            }
            None => why = why.or(Some(ReadOnly::Connection)),
        }
        let rows_read = why.is_none_or(ReadOnly::rows_read);
        self.links_of(&mut e, id, &rows, rows_read, doc, present)?;
        // The key: its columns, each once; row order with none. A data set whose rows did not read keeps its key's elements as they were.
        let mut named: Vec<Arc<str>> = Vec::new();
        for key in &e.keys {
            if e.columns.iter().any(|c| c.identity == *key) && !named.contains(key) {
                named.push(Arc::clone(key));
            }
        }
        e.parts.key = if named.is_empty() { Key::RowOrder } else { Key::Columns(named) };
        if !rows_read {
            for (after, element) in std::mem::take(&mut e.key_elements) {
                self.keep_child(&mut e.record.kept, after, element)?;
            }
            if let Some(order) = &e.row_order {
                keep_attr(&mut e.record.attrs, "RowOrder", order)?;
            }
        }
        let derived =
            rel.filter(|r| part.as_deref().is_some_and(|p| r.target_raw == crate::write::relative_target(recordsets, p))).map(|r| r.id.clone());
        e.record.part = part.as_deref().map(Arc::from);
        e.record.rel_id = e.rel_id.as_deref().map(Arc::from);
        if why.is_some()
            && let Some(bytes) = part.as_deref().and_then(|p| self.bytes_of(p))
        {
            self.pay(bytes.len() as u64)?;
            e.record.rowset = Some(Arc::from(bytes));
        }
        if let Some(why) = why {
            self.notes.warn("data_set_read_only", || format!("data set {id} is read only: {}", why.tip()));
        }
        let mut parts = e.parts;
        parts.id = id;
        parts.columns = e.columns;
        parts.rows = rows;
        parts.read_only = why;
        parts.file = Some(e.record);
        let mut set = DataSet::new(parts).map_err(|_| Held::because("a data set the model cannot hold"))?;
        set.set_link_rules(e.rules).map_err(|_| Held::because("a data set the model cannot hold"))?;
        Ok(One { set, sort: e.sort, part, derived, connection: e.connection })
    }

    /// The links and conflicts of the element, into its parts: those that name a shape of the drawing and a row of the set, a shape once.
    fn links_of(&mut self, e: &mut Element<'_>, set: u32, rows: &[Row], rows_read: bool, doc: &Document, present: &mut Present) -> Result<(), Held> {
        let ids: HashSet<u32> = rows.iter().map(|r| r.id).collect();
        let mut linked: HashSet<(u32, u32)> = HashSet::new();
        let mut per_row: HashMap<u32, usize> = HashMap::new();
        let (mut no_shape, mut no_row, mut twice) = (0_usize, 0_usize, 0_usize);
        for &(row, page, shape) in &e.maps {
            if !present.holds(doc, (page, shape)) {
                no_shape += 1;
            } else if rows_read && !ids.contains(&row) {
                no_row += 1;
            } else if !linked.insert((page, shape)) {
                twice += 1;
            } else {
                let count = per_row.entry(row).or_insert(0);
                *count += 1;
                if *count > MAX_ROW_LINKS {
                    return Err(Held::because("more shapes linked to a row than the model holds"));
                }
                e.parts.links.push(Link { row, page, shape });
            }
        }
        // A conflict names a row that is gone, or one that can no longer be told apart from another.
        e.parts.conflicts = e
            .conflicts
            .iter()
            .filter(|&&(_, page, shape)| present.holds(doc, (page, shape)))
            .map(|&(row, page, shape)| {
                let kind = if ids.contains(&row) { ConflictKind::RowRepeated } else { ConflictKind::RowDeleted };
                Conflict { row, page, shape, kind }
            })
            .collect();
        for (count, what) in
            [(no_shape, "a shape the drawing does not have"), (no_row, "a row the data set does not have"), (twice, "a shape linked already")]
        {
            if count > 0 {
                self.notes.warn("data_link_dropped", || format!("{count} links of data set {set} name {what} and were left out"));
            }
        }
        Ok(())
    }

    /// The rows of a rows part, by the columns of the data set: `None` for a part that does not read as rows of them (a column the set does not have).
    fn rows_of_part(&mut self, part: &str, columns: &[Column]) -> Result<Option<Vec<Row>>, Held> {
        let Some((root, held)) = self.data_tree(part)? else { return Ok(None) };
        let rowset = read_rowset(&root);
        let rows = match rowset {
            Some(rowset) => self.rows_by_column(rowset, columns),
            None => Ok(None),
        };
        self.give_bytes(held);
        rows
    }

    fn rows_by_column(&mut self, rowset: Rowset, columns: &[Column]) -> Result<Option<Vec<Row>>, Held> {
        let places: HashMap<&str, usize> = rowset.headings.iter().enumerate().map(|(at, h)| (h.as_str(), at)).collect();
        if places.len() != rowset.headings.len() || rowset.headings.iter().any(|h| !columns.iter().any(|c| &*c.identity == h)) {
            return Ok(None);
        }
        // The column of the data set that each heading's place is.
        let mut column_of: Vec<Option<usize>> = vec![None; rowset.headings.len()];
        for (column, c) in columns.iter().enumerate() {
            if let Some(slot) = places.get(&*c.identity).and_then(|&place| column_of.get_mut(place)) {
                slot.get_or_insert(column);
            }
        }
        let mut rows = Vec::with_capacity(rowset.rows.len());
        let mut seen = HashSet::new();
        let (mut unnumbered, mut repeated) = (0_usize, 0_usize);
        for row in rowset.rows {
            let Some(id) = row.number else {
                unnumbered += 1;
                continue;
            };
            if !seen.insert(id) {
                repeated += 1;
                continue;
            }
            // Paid before it is made: a row of the model has a cell for each column, however few values the file gives it.
            let text: usize = row.values.iter().map(|(_, value)| value.len()).sum();
            self.pay(ROW_BYTES.saturating_add((columns.len() as u64).saturating_mul(CELL_BYTES)).saturating_add(text as u64))?;
            let mut cells: Vec<Cell> = vec![None; columns.len()];
            for (place, value) in row.values {
                if let Some(cell) = column_of.get(place).copied().flatten().and_then(|column| cells.get_mut(column)) {
                    *cell = Some(value.into_boxed_str());
                }
            }
            rows.push(Row { id, values: cells.into_boxed_slice() });
        }
        for (count, what) in [(unnumbered, "with no number"), (repeated, "with the number of an earlier row")] {
            if count > 0 {
                self.notes.warn("data_row_dropped", || format!("{count} rows {what} were left out"));
            }
        }
        Ok(Some(rows))
    }
}
