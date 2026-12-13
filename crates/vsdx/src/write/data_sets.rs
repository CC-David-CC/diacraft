//! The data parts in a save (FEAT.LINKDATA.VSDX; the forms are `crate::data_parts`'s). Beside the document part, in its folder
//! `data`: `connections.xml` (when a data set has a connection), `recordsets.xml` and one `recordset<n>.xml` for each data set, with their relationships and content types.
//!
//! **A save into a file** writes them only when the model's data sets differ from the baseline's, and only the parts whose bytes differ from the file's: a rowset whose rows and columns the edit
//! left alone is the file's, byte for byte, and so are all of them when nothing changed. A read-only data set's rows are always the bytes the read took. A drawing that never had a data
//! set gets no part; one whose data sets were all removed keeps its list with `NextID`, so that no number is given again.
//!
//! **A connection the file held is written as it was while it still says the data set's source** (the keys the provider put in it stay); one the source no longer matches, and one a new data set needs,
//! is made as say. A connection no data set names is kept while the file had it so.
//!
//! **A link or a conflict of a shape the drawing no longer has is not written**. A character XML cannot hold is written as a space, and the save says so.

use std::collections::{HashMap, HashSet};

use diacraft_doc::data_sets::{Column, ColumnType, Connection, DataSet, DataSets, Key, LinkTarget, ReadOnly, Source};
use diacraft_doc::{Document, Passthrough, RawAttrs, RawNode, ShapeList};
use diacraft_formula::currency_by_code;
use diacraft_opc::name::{fold, resolve};
use diacraft_opc::xml::{El, Node};
use diacraft_sheetxml::passthrough::to_tree;

use super::held::{Body as ModelBody, Book, Entry};
use super::parts::{RelRow, folder_of, relative_target};
use super::{Plan, R, Tree, WriteError};
use crate::data_parts::{
    CT_CONNECTIONS, CT_RECORDSET, CT_RECORDSETS, connection_still_says, connections_type, recordset_type, recordsets_type, rowset_root,
    written_connection, xml_text,
};
use crate::ns::{NS_2012, NS_REL};

/// What the save says when a character was written as a space.
const CLEANED: &str = "a data set holds a character a file cannot hold, which was written as a space";

/// What the save says when a Link Data rule has no place in the file.
const BY_NAME: &str = "a Link Data rule that compares with the shape's name is not saved: the file has no place for it";

fn has_a_rule_by_name(sets: &DataSets) -> bool {
    sets.iter().any(|s| s.link_rules().iter().any(|r| r.target == LinkTarget::Name))
}

fn attr(name: &str, value: impl AsRef<str>) -> (String, String) {
    (name.to_owned(), xml_text(value.as_ref()).0)
}

fn element(name: &str, attrs: Vec<(String, String)>, children: Vec<Node>) -> El {
    El { name: name.to_owned(), attrs, children }
}

/// The attributes of `raw` after `attrs`, but those of a name `attrs` has already.
fn with_raw(mut attrs: Vec<(String, String)>, raw: &RawAttrs) -> Vec<(String, String)> {
    let have: HashSet<String> = attrs.iter().map(|(k, _)| k.clone()).collect();
    attrs.extend(raw.iter().filter(|(k, _)| !have.contains(*k)).map(|(k, v)| (k.to_owned(), v.to_owned())));
    attrs
}

/// The typed children in order, with each kept element put after as many of them as it stood after.
fn weave(typed: Vec<El>, kept: &Passthrough) -> Vec<Node> {
    let count = typed.len();
    let mut placed: Vec<(usize, Node)> = kept
        .iter()
        .filter_map(|p| match &p.node {
            RawNode::Element(raw) => Some((usize::try_from(p.after).unwrap_or(usize::MAX).min(count), Node::El(to_tree(raw)))),
            _ => None,
        })
        .collect();
    placed.sort_by_key(|(after, _)| *after);
    let mut kept = placed.into_iter().peekable();
    let mut out = Vec::new();
    for (at, child) in typed.into_iter().enumerate() {
        while let Some((_, node)) = kept.next_if(|(after, _)| *after <= at) {
            out.push(node);
        }
        out.push(Node::El(child));
    }
    out.extend(kept.map(|(_, node)| node));
    out
}

// ------------------------------------------------------------------------------------------------------------ connections

/// The connections the data sets are written with.
struct Connections {
    /// Each connection once, as `(id, attributes)`, in the order the data sets use them, then those no data set names.
    list: Vec<(u32, RawAttrs)>,
    /// The connection and the command of each data set that has them, by the data set's id.
    of_set: HashMap<u32, (Option<u32>, Option<String>)>,
    next_id: u32,
}

/// The connections as they are gathered: each id once, and the next one free.
struct Pool {
    list: Vec<(u32, RawAttrs)>,
    by_id: HashMap<u32, usize>,
    next: u32,
}

impl Pool {
    fn fresh(&mut self) -> u32 {
        let id = self.next;
        self.next = self.next.saturating_add(1);
        id
    }

    /// Puts a connection under `id`: the one there when it is the same, under a fresh id when it is another.
    fn put(&mut self, id: u32, attrs: RawAttrs) -> u32 {
        let id = match self.by_id.get(&id).and_then(|&at| self.list.get(at)) {
            Some((_, there)) if *there == attrs => return id,
            Some(_) => self.fresh(),
            None => id,
        };
        self.by_id.insert(id, self.list.len());
        self.list.push((id, attrs));
        id
    }
}

/// The attributes of a connection made for a source, then what a file said beside them (a timeout, a name).
fn made_connection(source: &Source, held: Option<&Connection>) -> RawAttrs {
    let written = written_connection(source);
    let mut attrs = RawAttrs::new();
    attrs.push("FileName", &written.file_name);
    attrs.push("ConnectionString", &written.connection_string);
    attrs.push("Command", &written.command);
    for (name, value) in held.iter().flat_map(|c| c.attrs.iter()) {
        if !matches!(name, "FileName" | "ConnectionString" | "Command") {
            attrs.push(name, value);
        }
    }
    attrs
}

fn connections(sets: &DataSets) -> Connections {
    let record = sets.file_record();
    let held_ids = sets.iter().filter_map(|s| s.file_record()?.connection.as_ref().map(|c| c.id));
    let unused_ids = record.iter().flat_map(|r| r.unused_connections.iter().map(|c| c.id));
    let above = held_ids.chain(unused_ids).map(|id| id.saturating_add(1)).max().unwrap_or(1);
    let next = above.max(record.map_or(1, |r| r.next_connection_id.max(1)));
    let mut pool = Pool { list: Vec::new(), by_id: HashMap::new(), next };
    let mut of_set = HashMap::new();
    for set in sets.iter() {
        let record = set.file_record();
        let held = record.and_then(|r| r.connection.as_deref());
        let command = record.and_then(|r| r.command.as_deref());
        let kept = held.filter(|c| set.read_only().is_some() || set.source().is_none_or(|s| connection_still_says(c, command, s)));
        let entry = match (kept, set.source()) {
            (Some(c), _) => (Some(pool.put(c.id, c.attrs.clone())), command.map(str::to_owned)),
            (None, Some(source)) => {
                let attrs = made_connection(source, held);
                let id = match held {
                    Some(c) => c.id,
                    None => pool.fresh(),
                };
                (Some(pool.put(id, attrs)), None)
            }
            // A read-only data set that names no connection keeps its command.
            (None, None) => (None, command.map(str::to_owned)),
        };
        of_set.insert(set.id(), entry);
    }
    for c in record.iter().flat_map(|r| r.unused_connections.iter()) {
        if !pool.by_id.contains_key(&c.id) {
            pool.put(c.id, c.attrs.clone());
        }
    }
    Connections { list: pool.list, of_set, next_id: pool.next }
}

fn connections_root(sets: &DataSets, connections: &Connections) -> El {
    let record = sets.file_record();
    let attrs = vec![attr("xmlns", NS_2012), attr("NextID", connections.next_id.to_string())];
    let attrs = match record {
        Some(r) => with_raw(attrs, &r.connections_attrs),
        None => attrs,
    };
    let typed = connections
        .list
        .iter()
        .map(|(id, held)| {
            let mut attrs = vec![attr("ID", id.to_string())];
            attrs.extend(held.iter().map(|(k, v)| attr(k, v)));
            element("DataConnection", attrs, Vec::new())
        })
        .collect();
    let none = Passthrough::new();
    element("DataConnections", attrs, weave(typed, record.map_or(&none, |r| &r.connections_kept)))
}

// ------------------------------------------------------------------------------------------------------------ the record sets

/// The shapes of the drawing, as `(page, shape)`: what a link or a conflict may name.
fn shapes_of(doc: &Document) -> HashSet<(u32, u32)> {
    let mut out = HashSet::new();
    if doc.data_sets.iter().all(|s| s.link_count() == 0 && s.conflicts().is_empty()) {
        return out;
    }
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
}

fn column_el(column: &Column, language: &str) -> El {
    let raw = |name: &str| column.raw.get(name).map(str::to_owned);
    let data_type = match raw("DataType") {
        Some(read) if column.kind == ColumnType::String => Some(read),
        _ => (column.kind != ColumnType::String).then(|| column.kind.code().to_string()),
    };
    let unit = column.unit.as_deref().map(str::to_owned).or_else(|| (column.kind == ColumnType::Date).then(|| "DATE".to_owned()));
    let currency = column.currency.as_deref().and_then(currency_by_code).map(|c| c.id.to_string()).or_else(|| raw("Currency"));
    let optional = [
        ("LangID", raw("LangID").or_else(|| Some(language.to_owned()))),
        ("DataType", data_type),
        ("UnitType", unit),
        ("Mapped", if column.visible { raw("Mapped") } else { Some("0".to_owned()) }),
        ("Currency", currency),
        ("Calendar", column.calendar.filter(|c| *c != 0).map(|c| c.to_string()).or_else(|| raw("Calendar"))),
        ("Hyperlink", if column.hyperlink { Some("1".to_owned()) } else { raw("Hyperlink") }),
    ];
    let mut attrs = vec![
        attr("ColumnNameID", &column.identity),
        attr("Name", &column.field_name),
        attr("Label", &column.display_name),
        attr("DisplayOrder", column.order.to_string()),
        attr("DisplayWidth", column.width.to_string()),
    ];
    attrs.extend(optional.iter().filter_map(|(name, value)| value.as_deref().map(|v| attr(name, v))));
    let named: HashSet<&str> = optional.iter().map(|(name, _)| *name).collect();
    attrs.extend(column.raw.iter().filter(|(k, _)| !named.contains(k)).map(|(k, v)| attr(k, v)));
    element("DataColumn", attrs, Vec::new())
}

fn set_el(sets: &DataSets, set: &DataSet, connections: &Connections, rel_id: Option<&str>, present: &HashSet<(u32, u32)>, language: &str) -> El {
    let record = set.file_record();
    let settings = set.settings();
    let rows_read = set.read_only().is_none_or(ReadOnly::rows_read);
    let (connection, command) = connections.of_set.get(&set.id()).cloned().unwrap_or_default();
    let mut attrs = vec![attr("ID", set.id().to_string())];
    attrs.extend(connection.map(|id| attr("ConnectionID", id.to_string())));
    attrs.extend(command.map(|c| attr("Command", c)));
    attrs.push(attr("Name", set.name()));
    attrs.extend(settings.time_refreshed.as_deref().map(|t| attr("TimeRefreshed", t)));
    attrs.push(attr("NextRowID", set.next_row_id().to_string()));
    if rows_read && *set.key() == Key::RowOrder {
        attrs.push(attr("RowOrder", "1"));
    }
    if settings.overwrite {
        attrs.push(attr("RefreshOverwriteAll", "1"));
    }
    if settings.no_conflict_window {
        attrs.push(attr("RefreshNoReconciliationUI", "1"));
    }
    if settings.interval > 0 {
        attrs.push(attr("RefreshInterval", settings.interval.to_string()));
    }
    if settings.options != 0 {
        attrs.push(attr("Options", settings.options.to_string()));
    }
    // A save writes 0, which says the application works the checksum out again; a read-only data set keeps the one read.
    let checksum = record.and_then(|r| r.attrs.get("Checksum")).filter(|_| set.read_only().is_some()).unwrap_or("0");
    attrs.push(attr("Checksum", checksum));
    if let Some(record) = record {
        attrs = with_raw(attrs, &record.attrs);
    }

    let mut typed: Vec<El> = Vec::new();
    typed.extend(rel_id.map(|id| element("Rel", vec![attr("r:id", id)], Vec::new())));
    let mut columns_attrs = Vec::new();
    if let Some(sort) = sets.sort_of(set.id()) {
        columns_attrs.push(attr("SortColumn", &sort.column));
        columns_attrs.push(attr("SortAsc", if sort.ascending { "1" } else { "0" }));
    }
    if let Some(record) = record {
        columns_attrs = with_raw(columns_attrs, &record.columns_attrs);
    }
    let columns = set.columns().iter().map(|c| Node::El(column_el(c, language))).collect();
    typed.push(element("DataColumns", columns_attrs, columns));

    let mut links: Vec<_> = set.links().filter(|l| present.contains(&(l.page, l.shape))).collect();
    links.sort_by_key(|l| (l.row, l.page, l.shape));
    if rows_read && let Key::Columns(named) = set.key() {
        let by_id: HashMap<u32, &diacraft_doc::data_sets::Row> = set.rows().iter().map(|r| (r.id, &**r)).collect();
        let mut linked: Vec<u32> = links.iter().map(|l| l.row).collect();
        linked.dedup();
        for identity in named {
            let at = set.columns().iter().position(|c| c.identity == *identity);
            let values = linked
                .iter()
                .filter_map(|id| {
                    let row = by_id.get(id)?;
                    let value = at.and_then(|at| row.values.get(at)).and_then(Option::as_deref).unwrap_or_default();
                    Some(Node::El(element("RowKeyValue", vec![attr("RowID", id.to_string()), attr("Value", value)], Vec::new())))
                })
                .collect();
            typed.push(element("PrimaryKey", vec![attr("ColumnNameID", identity)], values));
        }
    }
    typed.extend(links.iter().map(|l| {
        element(
            "RowMap",
            vec![attr("RowID", l.row.to_string()), attr("PageID", l.page.to_string()), attr("ShapeID", l.shape.to_string())],
            Vec::new(),
        )
    }));
    typed.extend(set.conflicts().iter().filter(|c| present.contains(&(c.page, c.shape))).map(|c| {
        element(
            "RefreshConflict",
            vec![attr("RowID", c.row.to_string()), attr("ShapeID", c.shape.to_string()), attr("PageID", c.page.to_string())],
            Vec::new(),
        )
    }));
    typed.extend(set.link_rules().iter().filter_map(|r| {
        let (context, label) = match &r.target {
            LinkTarget::Text => ("1", ""),
            LinkTarget::Field(label) => ("2", &**label),
            LinkTarget::Name => return None,
        };
        let attrs = vec![attr("ColumnName", &r.column), attr("ContextType", context), attr("ContextTypeLabel", label)];
        Some(element("AutoLinkComparison", attrs, Vec::new()))
    }));
    let none = Passthrough::new();
    element("DataRecordSet", attrs, weave(typed, record.map_or(&none, |r| &r.kept)))
}

fn recordsets_root(doc: &Document, connections: &Connections, rel_ids: &HashMap<u32, String>) -> El {
    let sets = &doc.data_sets;
    let record = sets.file_record();
    let language = diacraft_doc::lang::document_language(doc, None);
    let present = shapes_of(doc);
    let order: String = sets.tab_order().iter().map(|id| format!("{id};")).collect();
    let attrs = vec![
        attr("xmlns", NS_2012),
        attr("xmlns:r", NS_REL),
        attr("NextID", sets.next_id().to_string()),
        attr("ActiveRecordsetID", sets.active().unwrap_or(0).to_string()),
        attr("DataWindowOrder", order),
        attr("xml:space", "preserve"),
    ];
    let attrs = match record {
        Some(r) => with_raw(attrs, &r.attrs),
        None => attrs,
    };
    let typed =
        sets.iter().map(|set| set_el(sets, set, connections, rel_ids.get(&set.id()).map(String::as_str), &present, language.as_str())).collect();
    let none = Passthrough::new();
    element("DataRecordSets", attrs, weave(typed, record.map_or(&none, |r| &r.kept)))
}

/// The bytes of a data set's rows: those the read kept for a read-only data set (`None` when the file had none), else the rowset made from the model. `true`: a character was written as a space.
fn rows_bytes(set: &DataSet, part: &str) -> R<Option<(Vec<u8>, bool)>> {
    if set.read_only().is_some() {
        return Ok(set.file_record().and_then(|r| r.rowset.as_ref()).map(|bytes| (bytes.to_vec(), false)));
    }
    let (root, cleaned) = rowset_root(set);
    // A rowset part has no XML declaration.
    Ok(Some((Tree::bare(root).bytes(part)?, cleaned)))
}

/// Whether the file has rows for the data set: every data set but a read-only one whose rows the read did not keep.
fn has_rows(set: &DataSet) -> bool {
    set.read_only().is_none() || set.file_record().is_some_and(|r| r.rowset.is_some())
}

/// Whether the rows part of `now` would be the bytes it was for `before`: the same rows, and columns of the same names and types in the same order.
fn same_rows(before: &DataSet, now: &DataSet) -> bool {
    before.read_only() == now.read_only()
        && (before.rows().is_same_list_as(now.rows()) || before.rows() == now.rows())
        && before.columns().len() == now.columns().len()
        && before.columns().iter().zip(now.columns()).all(|(a, b)| a.identity == b.identity && a.kind == b.kind)
}

// ------------------------------------------------------------------------------------------------------------ a save into a file

impl Plan<'_> {
    /// The model's data sets against the baseline's: see the module documentation.
    pub(super) fn data_sets(&mut self) -> R<()> {
        let (base, doc) = (self.base, self.doc);
        if base.data_sets == doc.data_sets {
            return Ok(());
        }
        let document = self.document_part.clone();
        let base_record = base.data_sets.file_record();
        let base_recordsets = base_record.and_then(|r| r.recordsets_part.as_deref()).filter(|n| self.alive(n)).map(str::to_owned);
        let base_connections = base_record.and_then(|r| r.connections_part.as_deref()).filter(|n| self.alive(n)).map(str::to_owned);
        // The rows part of each data set of the file.
        let base_rows: HashMap<u32, String> = base
            .data_sets
            .iter()
            .filter_map(|s| {
                let part = s.file_record()?.part.as_deref()?;
                self.alive(part).then(|| (s.id(), part.to_owned()))
            })
            .collect();
        if doc.data_sets.is_unused() {
            return Ok(());
        }
        let connections = connections(&doc.data_sets);
        let recordsets = match base_recordsets {
            Some(name) => name,
            None => {
                let name = self.data_part_name(folder_of(&document), "data/", "recordsets")?;
                self.point_at(&document, &recordsets_type(), &name)?;
                name
            }
        };
        let folder = folder_of(&recordsets).to_owned();
        let mut rel_ids: HashMap<u32, String> = HashMap::new();
        let mut kept_parts: HashSet<String> = HashSet::new();
        let mut cleaned = false;
        for set in doc.data_sets.iter() {
            if !has_rows(set) {
                continue;
            }
            let part = match base_rows.get(&set.id()) {
                Some(part) if !kept_parts.contains(&fold(part)) => part.clone(),
                _ => self.data_part_name(&folder, "", &format!("recordset{}", set.id()))?,
            };
            kept_parts.insert(fold(&part));
            let unchanged = base_rows.get(&set.id()) == Some(&part) && base.data_sets.get(set.id()).is_some_and(|b| same_rows(b, set));
            if !unchanged && let Some((bytes, spaces)) = rows_bytes(set, &part)? {
                cleaned |= spaces;
                self.write_if_changed(&part, bytes, CT_RECORDSET);
            }
            let id = self.rel_to(&recordsets, &recordset_type(), &part)?;
            rel_ids.insert(set.id(), id);
        }
        // The rows of a data set that is gone go, with their relationship.
        let gone: Vec<String> = base_rows.values().filter(|p| !kept_parts.contains(&fold(p))).cloned().collect();
        for part in gone {
            self.drop_rels_to(&recordsets, &part)?;
            self.remove_part(&part);
            self.edited = true;
        }
        let bytes = Tree::new(recordsets_root(doc, &connections, &rel_ids)).bytes(&recordsets)?;
        self.write_if_changed(&recordsets, bytes, CT_RECORDSETS);
        // A connections part is written when a data set has a connection, and a file's own is kept, empty or not.
        if !connections.list.is_empty() || base_connections.is_some() {
            let name = match base_connections {
                Some(name) => name,
                None => {
                    let name = self.data_part_name(folder_of(&document), "data/", "connections")?;
                    self.point_at(&document, &connections_type(), &name)?;
                    name
                }
            };
            let bytes = Tree::new(connections_root(&doc.data_sets, &connections)).bytes(&name)?;
            self.write_if_changed(&name, bytes, CT_CONNECTIONS);
        }
        if cleaned {
            self.warnings.push(CLEANED.to_owned());
        }
        if has_a_rule_by_name(&doc.data_sets) {
            self.warnings.push(BY_NAME.to_owned());
        }
        Ok(())
    }

    /// Writes the part when its bytes are not the ones it has.
    fn write_if_changed(&mut self, name: &str, bytes: Vec<u8>, content_type: &str) {
        if self.bytes_of(name) == Some(bytes.as_slice()) {
            return;
        }
        let new = !self.alive(name);
        self.set_part(name, bytes, new.then_some(content_type));
        self.edited = true;
    }

    /// A name for a new data part: `<folder><sub><stem>.xml`, else the next number free.
    fn data_part_name(&mut self, folder: &str, sub: &str, stem: &str) -> R<String> {
        let dir = format!("{folder}{sub}");
        let free = |plan: &Plan<'_>, name: &str| !plan.present.contains_key(&fold(name)) && !plan.reserved.contains(&fold(name));
        let preferred = format!("{dir}{stem}.xml");
        let name = if free(self, &preferred) {
            preferred
        } else {
            (2..=10_000u32)
                .map(|n| format!("{dir}{stem}-{n}.xml"))
                .find(|name| free(self, name))
                .ok_or(WriteError::Limit("no part name was left for a data part"))?
        };
        self.reserved.insert(fold(&name));
        Ok(name)
    }

    /// The document's relationship of the type leads to `name` and to no other: an older one of the type, to a part held as bytes, goes.
    fn point_at(&mut self, source: &str, ty: &str, name: &str) -> R<()> {
        let rels = self.rels_mut(source)?;
        let old: HashSet<String> = rels.rows().into_iter().filter(|r| r.ty == ty).map(|r| r.id).collect();
        rels.remove_ids(&old.iter().map(String::as_str).collect());
        let id = rels.next_id();
        rels.add(&id, ty, &relative_target(source, name));
        self.edited = true;
        Ok(())
    }

    /// The `Id` of the relationship of the type from `source` to `part`: the one there, or a new one.
    fn rel_to(&mut self, source: &str, ty: &str, part: &str) -> R<String> {
        let wanted = fold(part);
        let rels = self.rels_mut(source)?;
        let found = rels.rows().into_iter().find(|r| r.ty == ty && !r.external && resolve(source, &r.target).is_some_and(|t| fold(&t) == wanted));
        if let Some(row) = found {
            return Ok(row.id);
        }
        let id = rels.next_id();
        rels.add(&id, ty, &relative_target(source, part));
        self.edited = true;
        Ok(id)
    }

    fn drop_rels_to(&mut self, source: &str, part: &str) -> R<()> {
        let wanted = fold(part);
        let rels = self.rels_mut(source)?;
        let ids: HashSet<String> =
            rels.rows().into_iter().filter(|r| !r.external && resolve(source, &r.target).is_some_and(|t| fold(&t) == wanted)).map(|r| r.id).collect();
        rels.remove_ids(&ids.iter().map(String::as_str).collect());
        Ok(())
    }
}

// ------------------------------------------------------------------------------------------------------------ the model writer

impl Book<'_> {
    /// The data parts of a drawing written from the model alone: under the names and relationship ids they were read with where those are free.
    pub(super) fn data_sets(&mut self) -> R<()> {
        let doc = self.doc;
        let sets = &doc.data_sets;
        let document = self.document_part.clone();
        let (rs_type, conn_type) = (recordsets_type(), connections_type());
        if sets.is_unused() {
            return Ok(());
        }
        let record = sets.file_record();
        let connections = connections(sets);
        let recordsets = self.data_part(&document, &rs_type, record.and_then(|r| r.recordsets_part.as_deref()), ("data/", "recordsets", ".xml"))?;
        let folder = folder_of(&recordsets).to_owned();
        let mut rel_ids = HashMap::new();
        let mut cleaned = false;
        for set in sets.iter() {
            if !has_rows(set) {
                continue;
            }
            let wanted = set.file_record().and_then(|r| r.part.as_deref()).filter(|n| super::held::plausible(n));
            let part = match wanted {
                Some(name) if self.claim(name) => name.to_owned(),
                _ => {
                    let preferred = format!("{folder}recordset{}.xml", set.id());
                    if super::held::plausible(&preferred) && !self.is_reserved(&preferred) && self.claim(&preferred) {
                        preferred
                    } else {
                        self.fresh_name(&folder, "recordset", ".xml", |w| &mut w.other)?
                    }
                }
            };
            let Some((bytes, spaces)) = rows_bytes(set, &part)? else { continue };
            cleaned |= spaces;
            let target = relative_target(&recordsets, &part);
            let wanted_id = set.file_record().and_then(|r| r.rel_id.as_deref()).map(str::to_owned);
            let rows = self.rows_of(&recordsets);
            let id = match wanted_id {
                Some(id) if rows.push(RelRow { id: id.clone(), ty: recordset_type(), target: target.clone(), external: false }) => Some(id),
                _ => rows.add(&recordset_type(), &target, false),
            };
            match id {
                Some(id) => rel_ids.insert(set.id(), id),
                None => return Err(WriteError::Limit("no relationship id was left for a data set")),
            };
            let at = self.add_data_body(bytes);
            self.entries.push(Entry { name: part, ct: CT_RECORDSET.to_owned(), body: ModelBody::Data(at) });
        }
        let bytes = Tree::new(recordsets_root(doc, &connections, &rel_ids)).bytes(&recordsets)?;
        let at = self.add_data_body(bytes);
        self.entries.push(Entry { name: recordsets, ct: CT_RECORDSETS.to_owned(), body: ModelBody::Data(at) });
        if connections.list.is_empty() && record.and_then(|r| r.connections_part.as_deref()).is_none() {
            self.drop_document_rows(&conn_type);
        } else {
            let name = self.data_part(&document, &conn_type, record.and_then(|r| r.connections_part.as_deref()), ("data/", "connections", ".xml"))?;
            let bytes = Tree::new(connections_root(sets, &connections)).bytes(&name)?;
            let at = self.add_data_body(bytes);
            self.entries.push(Entry { name, ct: CT_CONNECTIONS.to_owned(), body: ModelBody::Data(at) });
        }
        if cleaned {
            self.warn(CLEANED.to_owned());
        }
        if has_a_rule_by_name(sets) {
            self.warn(BY_NAME.to_owned());
        }
        Ok(())
    }

    /// The part of the document's relationship of the type, when it is the one the data was read from, else a new part and a relationship to it (an older one of the type, to a part held
    /// as bytes, goes).
    fn data_part(&mut self, document: &str, ty: &str, read_as: Option<&str>, dir_file: (&str, &str, &str)) -> R<String> {
        let read_as = read_as.map(fold);
        if let Some(name) = self.usable(document, ty).filter(|name| read_as.as_deref() == Some(fold(name).as_str())) {
            self.claim(&name);
            return Ok(name);
        }
        self.drop_document_rows(ty);
        self.fresh_structural(ty, dir_file)
    }
}
