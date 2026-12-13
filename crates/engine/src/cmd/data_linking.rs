//! Linking rows of a data set to shapes: `data.link`, `data.unlink`, `data.autolink` and `data.create_shapes`. The rules are parts C and D
//! and `docs/editing-commands.md`, "Linking rows to shapes"; the work is [`crate::draw::data_linking`].
//!
//! Each is one undo step, named it. A command never opens a dialog: where a person would be asked whether to replace a link (the rule Prompt on existing link),
//! a caller says so with `replace`.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::data_sets::{DataSet, LinkReplace, LinkRule, LinkTarget, MAX_LINK_RULES, MAX_SHAPES_PER_DATA_COMMAND};
use diacraft_doc::{Document, SheetRef};
use serde_json::{Value, json};

use super::data_link::{data_set, has_data_set, no_set, set_answer, the_document};
use super::params::{optional_bool, optional_number, optional_whole, page_for, required_ids, units_per_inch};
use super::{CommandSpec, optional_text, required_text, required_u32};
use crate::draw::data_linking::{self, Decorated, Linked};
use crate::draw::{self, layers};
use crate::error::{Result, bad, failed};
use crate::stencil::{self, PartKind};
use crate::{Session, find_command};

// The names of the undo steps: Link Row to Shape and the two of rows dropped on the page as the reference was seen to call them (2026-12-13), the others in the
// build's own words until a census reads them.
const LINK_STEP: &str = "Link Row to Shape";
const AUTOLINK_STEP: &str = "Link Rows to Shapes";
const UNLINK_STEP: &str = "Unlink";
const CREATE_ONE_STEP: &str = "Drop On Page";
const CREATE_MANY_STEP: &str = "Drop Many Linked Shapes";

/// How far right and down of the shape before it each shape made from rows is, in inches: 6 mm in a metric drawing, where the census read 28 and 29 pixels for the second shape
/// and 56 and 57 for the third at 120 DPI (2026-12-13), and a quarter of an inch in a drawing in US units, which is ours.
const STEP_US: f64 = 0.25;
const STEP_METRIC: f64 = 6.0 / 25.4;

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "data.link",
            "Link Row to Shape",
            ["Data", "External Data"],
            None,
            "set: whole number, the id of a data set as data.sets lists it; \
             row: whole number, the id of a row as data.rows lists it; \
             shapes: array of 1 to 4096 whole numbers, the shapes to link to the row, members of groups too, none of them a guide; \
             replace: true or false, optional, whether a shape linked to another row of the set takes this one. Left out, a set whose link replace rule is always replaces the link, \
             a set whose rule is prompt refuses (the window asks and sends true) and a set whose rule is never refuses whatever replace says; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes). \
             Each linked shape takes a Shape Data field for each shown column, or its own field of the column's name or heading takes the value, with DataLinked 1, \
             and a shape with no data graphic gets one while the drawing's Apply after Linking Data is on. One undo step called Link Row to Shape. \
             Answers {changed, page, linked, graphics, sets}, and notes when there are some",
            has_data_set,
            link
        ),
        cmd!(
            "data.unlink",
            "Unlink",
            ["Data", "External Data"],
            None,
            "shapes: array of 1 to 4096 whole numbers, optional, the shapes to unlink (give shapes or rows, not both); \
             rows: array of 1 to 4096 whole numbers, optional, the rows to unlink from every shape they are linked to, with set; \
             set: whole number, optional with shapes (default: every data set), needed with rows, the id of a data set as data.sets lists it; \
             page: whole number, optional with shapes, the id of the page (default: the first page holding all the shapes). \
             The shapes keep their fields and values, with DataLinked 0, so a refresh no longer changes them. Unlinking nothing is no undo step, else one called Unlink. \
             Answers {changed, unlinked, sets}, where unlinked lists {set, page, shape, row}",
            has_data_set,
            unlink
        ),
        cmd!(
            "data.autolink",
            "Link Data",
            ["Data", "Advanced Data Linking"],
            None,
            "set: whole number, the id of a data set as data.sets lists it; \
             rules: array of 1 to 8 objects {column, to, label}, all of which a shape must match. column is the identity of a column of the set, to is text (the shape's text), \
             name (the shape's name) or field (a Shape Data field of the shape), and label names that field by its label. The value of the column, as it is shown, equals what the \
             shape holds exactly, and a shape that matches two rows takes the one with the lowest id; \
             shapes: array of 1 to 4096 whole numbers, optional, the shapes to look at (default: every top-level shape of the page, without guides, data graphics and shapes on locked layers); \
             replace: true or false, optional, whether a shape linked to another row of the set takes the one it matches (default: false when the set's link replace rule is never, else true); \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes, else the first page that is not a background). \
             The rules are kept with the data set, the linked shapes take their fields as data.link gives them, and a linked shape with no data graphic gets one while the drawing's \
             Apply after Linking Data is on. One undo step called Link Rows to Shapes. Answers {changed, page, linked, kept, unmatched, graphics, sets}, where linked lists {shape, row} \
             and kept the shapes that match a row but keep their link, with locked and notes when there are some",
            has_data_set,
            autolink
        ),
        cmd!(
            "data.create_shapes",
            "Create Shapes from Data",
            ["Data", "External Data"],
            None,
            "set: whole number, the id of a data set as data.sets lists it; \
             rows: array of 1 to 4096 whole numbers, the ids of the rows, one shape each, a row named twice once; \
             master: text, optional, the id or the name of the master to make the shapes from, as shape.drop takes it (default: the Rectangle of the basic stencil); \
             stencil: text, optional, the stencil of the master, as shape.drop takes it; \
             at: object {x, y}, optional, the centre of the first shape in inches from the page's left and bottom edges (default: the middle of the page); \
             page: whole number, optional, the id of the page (default: the first page that is not a background). \
             Each shape is linked to its row and takes its fields, with no text. While the drawing's Apply after Linking Data is on it gets the data graphic of a shape of the page \
             linked to the same row, else one named after the data set, with a flag for the value of the first shown text column and a progress bar of the last shown number or currency \
             column. The first is centred at at, and each of the next is a quarter of an inch (6 mm in a \
             metric drawing) to the right of the one before and as far below it. One undo step, called Drop On Page for one row and Drop Many Linked Shapes for more. \
             Answers {changed, page, ids, linked, graphics, sets}, where graphics lists the shapes given a data graphic, and notes when there are some",
            has_data_set,
            create_shapes
        ),
    ]
}

/// The `rows` list: between 1 and 4,096 whole numbers, each once, in the order given.
fn row_list(p: &Value, cmd: &str) -> Result<Vec<u32>> {
    let wrong = || bad(cmd, format!("`rows` must be an array of 1 to {MAX_SHAPES_PER_DATA_COMMAND} row ids"));
    let Some(Value::Array(items)) = p.get("rows") else { return Err(wrong()) };
    if items.is_empty() || items.len() > MAX_SHAPES_PER_DATA_COMMAND {
        return Err(wrong());
    }
    let mut seen = HashSet::new();
    let mut rows = Vec::with_capacity(items.len());
    for item in items {
        let row = item.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(wrong)?;
        if seen.insert(row) {
            rows.push(row);
        }
    }
    Ok(rows)
}

/// The `shapes` list, each once, in the order given; `None` when it is left out.
fn shape_list(p: &Value, cmd: &str) -> Result<Option<Vec<u32>>> {
    if p.get("shapes").is_none_or(Value::is_null) {
        return Ok(None);
    }
    let mut seen = HashSet::new();
    Ok(Some(required_ids(p, "shapes", cmd)?.into_iter().filter(|id| seen.insert(*id)).collect()))
}

fn page_of(s: &Session, p: &Value, shapes: &[u32], cmd: &str) -> Result<u32> {
    let named = optional_whole(p, "page", cmd)?;
    page_for(the_document(s, cmd)?, named, shapes, cmd)
}

/// A data set DiaCraft could not read in full from its file takes no new link: its links can only be removed.
fn must_take_links(data: &DataSet, cmd: &str) -> Result<()> {
    if data.read_only().is_some() {
        let name = crate::error::shown(data.name());
        return Err(failed(cmd, format!("the data set \"{name}\" is read only: DiaCraft cannot update its source, so its rows cannot be linked")));
    }
    Ok(())
}

fn must_have_row(data: &DataSet, row: u32, cmd: &str) -> Result<()> {
    if data.row(row).is_none() {
        return Err(bad(cmd, format!("data set {} has no row {row}", data.id())));
    }
    Ok(())
}

/// `{sets}` for the data sets `ids`, as they are now.
fn sets_answer(doc: &Document, ids: &[u32], cmd: &str) -> Result<Vec<Value>> {
    ids.iter().map(|&id| doc.data_sets.get(id).map(|set| set_answer(&doc.data_sets, set)).ok_or_else(|| no_set(cmd, id))).collect()
}

fn with_notes(mut answer: Value, notes: &[String]) -> Value {
    if !notes.is_empty() {
        answer["notes"] = json!(notes);
    }
    answer
}

// ------------------------------------------------------------------------------------------------------------ data.link

/// Whether a link by hand may take the place of the link a shape has: the set's rule decides, and a caller that is asked says yes with `replace`.
fn check_replacing(data: &DataSet, page: u32, row: u32, shapes: &[u32], replace: Option<bool>, cmd: &str) -> Result<()> {
    let linked = shapes.iter().find_map(|&shape| data.row_of_shape(page, shape).filter(|&r| r != row).map(|r| (shape, r)));
    let Some((shape, other)) = linked else { return Ok(()) };
    let said = format!("shape {shape} is linked to row {other} of this data set");
    match data.settings().replace_links {
        LinkReplace::Never => Err(failed(cmd, format!("{said}, which never replaces a link (its Source Properties): unlink the shape first"))),
        LinkReplace::Prompt if replace != Some(true) => Err(failed(cmd, format!("{said}: give replace true to replace the link"))),
        LinkReplace::Always if replace == Some(false) => Err(failed(cmd, format!("{said}, and replace is false"))),
        _ => Ok(()),
    }
}

fn link(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data.link";
    let set = required_u32(p, "set", ID)?;
    let row = required_u32(p, "row", ID)?;
    let shapes = shape_list(p, ID)?.ok_or_else(|| bad(ID, "missing `shapes`"))?;
    let replace = optional_bool(p, "replace", ID)?;
    let page = page_of(s, p, &shapes, ID)?;
    let above = s.id_floor(page);
    let (linked, decorated) = s.edit_if(LINK_STEP, |doc| {
        let data = data_set(&doc.data_sets, set, ID)?;
        must_take_links(data, ID)?;
        must_have_row(data, row, ID)?;
        check_replacing(data, page, row, &shapes, replace, ID)?;
        let pairs: Vec<(u32, u32)> = shapes.iter().map(|&shape| (shape, row)).collect();
        let linked = data_linking::link(doc, page, set, &pairs).map_err(|e| e.into_engine(ID))?;
        let decorated = data_linking::graphics_after_link(doc, page, set, &linked, above, Linked::ByHand).map_err(|e| e.into_engine(ID))?;
        let changed = !linked.is_empty();
        Ok(((linked, decorated), changed))
    })?;
    let Decorated { highest, given: graphics, notes } = decorated;
    s.note_id(page, highest);
    let sets = sets_answer(the_document(s, ID)?, &[set], ID)?;
    let answer = json!({"changed": !linked.is_empty(), "page": page, "linked": linked, "graphics": graphics, "sets": sets});
    Ok(with_notes(answer, &notes))
}

// ------------------------------------------------------------------------------------------------------------ data.unlink

/// What a call of `data.unlink` takes: for each data set, the shapes `(page, shape)`.
type ToUnlink = Vec<(u32, Vec<(u32, u32)>)>;

/// What a call of `data.unlink` names: the shapes of a page, in one data set or in all, or the shapes the rows of one set are linked to.
fn what_to_unlink(s: &Session, p: &Value, cmd: &str) -> Result<ToUnlink> {
    let set = optional_whole(p, "set", cmd)?;
    let shapes = shape_list(p, cmd)?;
    let rows = p.get("rows").filter(|v| !v.is_null()).map(|_| row_list(p, cmd)).transpose()?;
    let doc = the_document(s, cmd)?;
    match (shapes, rows) {
        (Some(shapes), None) => {
            let page = page_of(s, p, &shapes, cmd)?;
            for &shape in &shapes {
                draw::require_shape_indexed(doc, page, shape).map_err(|e| e.into_engine(cmd))?;
            }
            let at: Vec<(u32, u32)> = shapes.iter().map(|&shape| (page, shape)).collect();
            Ok(match set {
                Some(set) => {
                    data_set(&doc.data_sets, set, cmd)?;
                    vec![(set, at)]
                }
                None => doc.data_sets.iter().map(|data| (data.id(), at.clone())).collect(),
            })
        }
        (None, Some(rows)) => {
            let set = set.ok_or_else(|| bad(cmd, "give `set`, the data set of the rows"))?;
            let data = data_set(&doc.data_sets, set, cmd)?;
            let by_row = data.shapes_by_row();
            let mut at = Vec::new();
            for row in rows {
                must_have_row(data, row, cmd)?;
                at.extend(by_row.get(&row).into_iter().flatten().copied());
            }
            if at.len() > MAX_SHAPES_PER_DATA_COMMAND {
                return Err(failed(cmd, format!("these rows link {} shapes, and one call unlinks at most {MAX_SHAPES_PER_DATA_COMMAND}", at.len())));
            }
            Ok(vec![(set, at)])
        }
        (Some(_), Some(_)) => Err(bad(cmd, "give `shapes` or `rows`, not both")),
        (None, None) => Err(bad(cmd, "give `shapes` or `rows`")),
    }
}

/// A shape on a locked layer is not changed: the shapes the rows name are found here, those a call names are asked before it runs.
pub(super) fn refuse_locked(doc: &Document, at: &[(u32, u32)], cmd: &str) -> Result<()> {
    let mut pages: std::collections::BTreeMap<u32, Vec<u32>> = std::collections::BTreeMap::new();
    for &(page, shape) in at {
        pages.entry(page).or_default().push(shape);
    }
    for (page, shapes) in pages {
        if let Some((id, layer)) = layers::first_locked(doc, page, &shapes).map_err(|e| e.into_engine(cmd))? {
            return Err(bad(cmd, layers::locked_words(id, &layer)));
        }
    }
    Ok(())
}

fn unlink(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data.unlink";
    let wanted = what_to_unlink(s, p, ID)?;
    for (set, at) in &wanted {
        let doc = the_document(s, ID)?;
        let data = data_set(&doc.data_sets, *set, ID)?;
        let linked: Vec<(u32, u32)> = at.iter().copied().filter(|&(page, shape)| data.row_of_shape(page, shape).is_some()).collect();
        refuse_locked(doc, &linked, ID)?;
    }
    let taken = s.edit_if(UNLINK_STEP, |doc| {
        let mut taken = Vec::new();
        for (set, at) in &wanted {
            taken.extend(data_linking::unlink(doc, *set, at).map_err(|e| e.into_engine(ID))?);
        }
        let changed = !taken.is_empty();
        Ok((taken, changed))
    })?;
    let mut changed_sets: Vec<u32> = taken.iter().map(|u| u.set).collect();
    changed_sets.dedup();
    let sets = sets_answer(the_document(s, ID)?, &changed_sets, ID)?;
    let unlinked: Vec<Value> = taken.iter().map(|u| json!({"set": u.set, "page": u.page, "shape": u.shape, "row": u.row})).collect();
    Ok(json!({"changed": !unlinked.is_empty(), "unlinked": unlinked, "sets": sets}))
}

// ------------------------------------------------------------------------------------------------------------ data.autolink

/// The `rules` of Link Data: 1 to 8 objects `{column, to, label}`.
fn rules_of(p: &Value, cmd: &str) -> Result<Vec<LinkRule>> {
    let wrong = || bad(cmd, format!("`rules` must be an array of 1 to {MAX_LINK_RULES} objects {{column, to, label}}"));
    let Some(Value::Array(items)) = p.get("rules") else { return Err(wrong()) };
    if items.is_empty() || items.len() > MAX_LINK_RULES {
        return Err(wrong());
    }
    items
        .iter()
        .map(|item| {
            let Value::Object(object) = item else { return Err(wrong()) };
            if let Some(unknown) = object.keys().find(|k| !matches!(k.as_str(), "column" | "to" | "label")) {
                return Err(bad(cmd, format!("a rule takes column, to and label, not `{}`", crate::error::shown(unknown))));
            }
            let column = required_text(item, "column", cmd)?;
            let label = optional_text(item, "label", cmd)?;
            let target = match (required_text(item, "to", cmd)?, label) {
                ("text", None) => LinkTarget::Text,
                ("name", None) => LinkTarget::Name,
                ("field", Some(label)) => LinkTarget::Field(Arc::from(label)),
                ("field", None) => return Err(bad(cmd, "a rule `to` field needs `label`, the label of the Shape Data field")),
                ("text" | "name", Some(_)) => return Err(bad(cmd, "`label` goes with `to` field only")),
                _ => return Err(bad(cmd, "`to` must be text, name or field")),
            };
            Ok(LinkRule { column: Arc::from(column), target })
        })
        .collect()
}

fn autolink(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data.autolink";
    let set = required_u32(p, "set", ID)?;
    let rules = rules_of(p, ID)?;
    let shapes = shape_list(p, ID)?;
    let replace = optional_bool(p, "replace", ID)?;
    let doc = the_document(s, ID)?;
    let page = match (optional_whole(p, "page", ID)?, &shapes) {
        (Some(page), _) => page,
        (None, Some(shapes)) => page_for(doc, None, shapes, ID)?,
        (None, None) => doc.first_foreground_page().map(|first| first.id).ok_or_else(|| bad(ID, "the document has no pages"))?,
    };
    let data = data_set(&doc.data_sets, set, ID)?;
    must_take_links(data, ID)?;
    let replace = replace.unwrap_or(data.settings().replace_links != LinkReplace::Never);
    // Pairs not used before are kept with the data set, which changes the drawing even when no shape matches them.
    let new_rules = data.link_rules() != rules;
    let above = s.id_floor(page);
    let (matched, linked, decorated) = s.edit_if(AUTOLINK_STEP, |doc| {
        let matched = data_linking::matching(doc, page, set, &rules, shapes.as_deref(), replace, None).map_err(|e| e.into_engine(ID))?;
        if new_rules {
            let data = Arc::make_mut(&mut doc.data_sets).get_mut(set).ok_or_else(|| no_set(ID, set))?;
            data.set_link_rules(rules.clone()).map_err(|e| bad(ID, e.to_string()))?;
        }
        let linked = data_linking::link(doc, page, set, &matched.pairs).map_err(|e| e.into_engine(ID))?;
        let decorated = data_linking::graphics_after_link(doc, page, set, &linked, above, Linked::ByHand).map_err(|e| e.into_engine(ID))?;
        let changed = new_rules || !linked.is_empty();
        Ok(((matched, linked, decorated), changed))
    })?;
    let Decorated { highest, given: graphics, notes } = decorated;
    s.note_id(page, highest);
    let doc = the_document(s, ID)?;
    let data = data_set(&doc.data_sets, set, ID)?;
    let rows: Vec<Value> = linked.iter().filter_map(|&shape| data.row_of_shape(page, shape).map(|row| json!({"shape": shape, "row": row}))).collect();
    let sets = sets_answer(doc, &[set], ID)?;
    let mut answer = json!({
        "changed": new_rules || !rows.is_empty(), "page": page, "linked": rows, "kept": matched.kept, "unmatched": matched.unmatched, "graphics": graphics, "sets": sets
    });
    if matched.locked > 0 {
        answer["locked"] = json!(matched.locked);
    }
    Ok(with_notes(answer, &notes))
}

// ------------------------------------------------------------------------------------------------------------ data.create_shapes

/// The point `at` of `p`, `{x, y}` in inches, or none.
fn point_at(p: &Value, cmd: &str) -> Result<Option<(f64, f64)>> {
    match p.get("at") {
        None | Some(Value::Null) => Ok(None),
        Some(at @ Value::Object(object)) => {
            if object.keys().any(|k| !matches!(k.as_str(), "x" | "y")) {
                return Err(bad(cmd, "`at` takes x and y"));
            }
            match (optional_number(at, "x", cmd)?, optional_number(at, "y", cmd)?) {
                (Some(x), Some(y)) => Ok(Some((x, y))),
                _ => Err(bad(cmd, "`at` needs both x and y")),
            }
        }
        Some(_) => Err(bad(cmd, "`at` must be an object {x, y}")),
    }
}

/// A master that places a shape of its own can hold a row: one that builds a report, a group by a rule, a lane or a pool does not. One the lookup does not find is left to
/// `shape.drop` to refuse in its words.
fn check_master(master: &str, from: Option<&str>, cmd: &str) -> Result<()> {
    let spec = match from {
        Some(id) => stencil::named_stencil(id).and_then(|st| stencil::find_master_in(st, master)),
        None => stencil::find_master(master),
    };
    let Some(spec) = spec else { return Ok(()) };
    let builds = spec.report().is_some()
        || spec.built_group().is_some()
        || stencil::hooks::lays_lanes(spec)
        || matches!(spec.part_kind(), Some(PartKind::Pool | PartKind::Lane));
    if builds {
        return Err(bad(cmd, "that master places no shape of its own that can hold a row's data: choose another master"));
    }
    Ok(())
}

/// The middle of page `page`, in paper inches.
fn middle_of(doc: &Document, page: u32) -> (f64, f64) {
    let reader = draw::Reader::new(doc);
    let k = units_per_inch(doc, page);
    let half = |name: &str| {
        let n = reader.number(&SheetRef::Page(page), name) / k / 2.0;
        if n.is_finite() { n } else { 0.0 }
    };
    (half("PageWidth"), half("PageHeight"))
}

/// What the command was asked, checked before anything is made.
struct Wanted {
    set: u32,
    rows: Vec<u32>,
    master: String,
    from: Option<String>,
    page: u32,
    at: (f64, f64),
    step: f64,
}

impl Wanted {
    /// The name of the undo step: one row dropped and several dropped are two in the reference.
    fn caption(&self) -> &'static str {
        if self.rows.len() > 1 { CREATE_MANY_STEP } else { CREATE_ONE_STEP }
    }
}

fn wanted(s: &Session, p: &Value, cmd: &str) -> Result<Wanted> {
    let set = required_u32(p, "set", cmd)?;
    let rows = row_list(p, cmd)?;
    let master = p.get("master").filter(|v| !v.is_null()).map(|_| super::stencils::master_key(p, cmd)).transpose()?;
    let from = optional_text(p, "stencil", cmd)?;
    let (master, from) = match (master, from) {
        (Some(master), from) => (master, from.map(str::to_owned)),
        (None, None) => ("rectangle".to_owned(), Some("basic".to_owned())),
        (None, Some(_)) => return Err(bad(cmd, "`stencil` goes with `master`")),
    };
    check_master(&master, from.as_deref(), cmd)?;
    let at = point_at(p, cmd)?;
    let doc = the_document(s, cmd)?;
    let page = match optional_whole(p, "page", cmd)? {
        Some(page) if doc.page(page).is_some() => page,
        Some(page) => return Err(bad(cmd, format!("there is no page {page}"))),
        None => doc.first_foreground_page().map(|first| first.id).ok_or_else(|| bad(cmd, "the document has no pages"))?,
    };
    let data = data_set(&doc.data_sets, set, cmd)?;
    must_take_links(data, cmd)?;
    for &row in &rows {
        must_have_row(data, row, cmd)?;
    }
    let step = if stencil::Units::of_page(doc, page) == stencil::Units::Metric { STEP_METRIC } else { STEP_US };
    let at = at.unwrap_or_else(|| middle_of(doc, page));
    Ok(Wanted { set, rows, master, from, page, at, step })
}

/// Drops one shape of the master for each row, in the places, links them and gives them their data graphic: the drops and the link are steps of the one the caller opened.
/// → the shapes, and what the graphics made.
fn make_shapes(s: &mut Session, w: &Wanted, cmd: &str) -> Result<(Vec<u32>, Decorated)> {
    let dropping = find_command("shape.drop").ok_or_else(|| failed(cmd, "there is no command that drops a shape"))?;
    let mut made = Vec::with_capacity(w.rows.len());
    for (n, &row) in w.rows.iter().enumerate() {
        let along = n as f64 * w.step;
        let (x, y) = (w.at.0 + along, w.at.1 - along);
        let mut params = json!({"master": w.master, "page": w.page, "x": x, "y": y});
        if let Some(from) = &w.from {
            params["stencil"] = json!(from);
        }
        let dropped = s.run_spec(dropping, &params)?;
        let id = dropped["id"]
            .as_u64()
            .and_then(|id| u32::try_from(id).ok())
            .ok_or_else(|| failed(cmd, "the master placed no shape to hold the row's data"))?;
        made.push((id, row));
    }
    let (page, set) = (w.page, w.set);
    let above = s.id_floor(page);
    // The shapes get a data graphic as the owner ruled on the census reading of it ((a)): `draw/data_linking/dropped.rs`.
    let decorated = s.edit(w.caption(), |doc| {
        let linked = data_linking::link(doc, page, set, &made).map_err(|e| e.into_engine(cmd))?;
        data_linking::graphics_after_link(doc, page, set, &linked, above, Linked::Dropped).map_err(|e| e.into_engine(cmd))
    })?;
    s.note_id(page, decorated.highest);
    Ok((made.into_iter().map(|(id, _)| id).collect(), decorated))
}

fn create_shapes(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data.create_shapes";
    let w = wanted(s, p, ID)?;
    // In a batch the steps are the batch's already.
    let (ids, decorated) = if s.in_group() { make_shapes(s, &w, ID)? } else { s.grouped(w.caption(), |s| make_shapes(s, &w, ID))? };
    let doc = the_document(s, ID)?;
    let data = data_set(&doc.data_sets, w.set, ID)?;
    let linked: Vec<Value> =
        ids.iter().filter_map(|&shape| data.row_of_shape(w.page, shape).map(|row| json!({"shape": shape, "row": row}))).collect();
    let sets = sets_answer(doc, &[w.set], ID)?;
    let answer = json!({"changed": true, "page": w.page, "ids": ids, "linked": linked, "graphics": decorated.given, "sets": sets});
    Ok(with_notes(answer, &decorated.notes))
}
