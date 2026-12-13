//! The commands of the Data Graphic Fields pane: `data_graphic.fields`, the pane's nodes and fields,
//! `data_graphic.field`, its tick, and `data_graphic.position`, which moves the items of a field. The rules are named in `draw/data_graphic/data_fields.rs`. The two that change a drawing are
//! one undo step each, and a call that changes nothing is no step.

use std::collections::HashMap;

use serde_json::{Map, Value, json};

use super::data_graphic_json as json_of;
use super::params::{optional_bool, optional_whole, page_for};
use super::{CommandSpec, has_document, optional_text, required_text};
use crate::Session;
use crate::draw::data_graphic::MAX_HOSTS;
use crate::draw::data_graphic::data_fields::{self, Changed, FieldNode, PageField, Source};
use crate::draw::data_graphic::definition::{ColoringMethod, ItemType, MAX_FIELD_CHARS, Position};
use crate::draw::data_graphic::look::Look;
use crate::error::{Result, bad, failed, shown};
use crate::undo_label;

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "data_graphic.fields",
            "Data Graphic Fields",
            ["Data", "Show/Hide"],
            None,
            "page: whole number, optional, the id of the page (default: the first page holding all the shapes of ids, else the first page that is not a background); \
             ids: array of 1 to 256 whole numbers, optional, the shapes the ticks are about (default: for each field, the shapes of the page that hold it). \
             It answers nodes, what the Data Graphic Fields pane lists: a node of kind data_set for each data set of the drawing, with its id set, its name as title and its \
             columns that show, in the order of the External Data window's tabs, then a node of kind shape_data, titled Shape Data, with the fields of the shapes that no column \
             names. Each field says whether it holds a number, how many shapes hold it, whether none, some or all of the shapes asked about show it, and the item Configure opens",
            has_document,
            list_fields
        ),
        cmd!(
            "data_graphic.field",
            "Data Graphic Field",
            ["Data", "Show/Hide"],
            None,
            "field: text, the name of a field, in any letter case, with or without braces around it: the heading a data set's column shows or the label of a Shape Data field; \
             on: boolean, true shows the field and false hides it; \
             type: text, optional, with on true, text, data_bar, icon_set or color_by_value, the type of item to give (default: the type of the drawing's last item of the field); \
             style: text, optional, with on true, a style of the type as data_graphic.item names them, such as Text callout, Progress bar or Traffic signal 1 (a style alone names its type, and a type alone takes its default style); \
             coloring_method: text, optional, with type color_by_value, unique or range, how the colours are picked (default: ranges for a field of numbers, else unique values); \
             ids: array of 1 to 256 whole numbers, optional, the shapes (default: the shapes of the page that hold the field, or when hiding the shapes that show it); \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes of ids, else the first page that is not a background). \
             Showing a field gives each shape an item of it, and shapes that share a data graphic with shapes not named get one of their own. \
             With type or style a shape that has an item of that type on the field gets the style in its place, and the others get a new item (the Data Graphics gallery's tiles). \
             Showing a field a shape shows already, giving a shape the style it has, or hiding a field it does not show, is no undo step",
            has_document,
            field
        ),
        cmd!(
            "data_graphic.position",
            "Data Graphic Position",
            ["Data", "Data Graphics"],
            None,
            "field: text, the name of a field, in any letter case, with or without braces around it: the heading a data set's column shows or the label of a Shape Data field; \
             horizontal: number from 0 to 6 or far_left, left_edge, left, center, right, right_edge or far_right, optional; \
             vertical: number from 0 to 6 or below, bottom_edge, bottom, middle, top, top_edge or above, optional; \
             ids: array of 1 to 256 whole numbers, optional, the shapes (default: the shapes of the page that show the field); \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes of ids, else the first page that is not a background). \
             It needs horizontal, vertical or both, and moves only the items of that field",
            has_document,
            position
        ),
    ]
}

/// The shapes a call names, when it names any.
fn named(p: &Value, cmd: &str) -> Result<Option<Vec<u32>>> {
    let words = || bad(cmd, format!("`ids` must be an array of 1 to {MAX_HOSTS} shape ids"));
    match p.get("ids") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(items)) if !items.is_empty() && items.len() <= MAX_HOSTS => {
            items.iter().map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(words)).collect::<Result<Vec<_>>>().map(Some)
        }
        Some(_) => Err(words()),
    }
}

fn page_of(s: &Session, p: &Value, ids: &[u32], cmd: &str) -> Result<u32> {
    let named = optional_whole(p, "page", cmd)?;
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    page_for(doc, named, ids, cmd)
}

/// The label `field` names, without the braces an item writes it in.
fn label_of(p: &Value, cmd: &str) -> Result<String> {
    let text = required_text(p, "field", cmd)?;
    let label = text.strip_prefix('{').and_then(|t| t.strip_suffix('}')).unwrap_or(text);
    if label.trim().is_empty() || label.contains(['{', '}']) || label.chars().count() > MAX_FIELD_CHARS.saturating_sub(2) {
        return Err(bad(cmd, format!("`field` is the label of a Shape Data field, like Cost; not `{}`", shown(text))));
    }
    Ok(label.to_owned())
}

/// The highest shape id the session has given on each page: a new id is above it.
fn floors(s: &Session) -> HashMap<u32, u32> {
    s.document().map(|doc| doc.pages.iter().map(|p| (p.id, s.id_floor(p.id))).collect()).unwrap_or_default()
}

/// Keeps the ids a change gave, so that none is given again.
fn keep(s: &mut Session, changed: &Changed) {
    for (page, highest) in &changed.highest {
        s.note_id(*page, *highest);
    }
}

fn field_json(f: &PageField) -> Value {
    json!({
        "field": f.label,
        "number": f.number,
        "shapes": f.shapes,
        "on": f.tick.word(),
        "item": f.item.as_ref().map(|i| json!({"shape": i.shape, "name": i.graphic, "index": i.index})),
    })
}

fn node_json(node: &FieldNode) -> Value {
    let fields: Vec<Value> = node.fields.iter().map(field_json).collect();
    match node.source {
        Source::DataSet(set) => json!({"kind": "data_set", "set": set, "title": node.title, "fields": fields}),
        Source::ShapeData => json!({"kind": "shape_data", "title": node.title, "fields": fields}),
    }
}

/// The pane's nodes → `{page, nodes: [{kind, set?, title, fields: [{field, number, shapes, on, item}]}], left_out}`. A drawing with no data set and a page with no data field have no
/// node.
fn list_fields(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data_graphic.fields";
    let ids = named(p, ID)?;
    let page = page_of(s, p, ids.as_deref().unwrap_or_default(), ID)?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let found = data_fields::page_fields(doc, page, ids.as_deref()).map_err(|e| e.into_engine(ID))?;
    let nodes: Vec<Value> = found.nodes.iter().map(node_json).collect();
    Ok(json!({"page": page, "nodes": nodes, "left_out": found.left_out}))
}

/// The look a call asks for with `type` and `style`, if it asks for one.
fn look_asked(p: &Value, cmd: &str) -> Result<Option<Look>> {
    let words = optional_text(p, "type", cmd)?;
    let style = optional_text(p, "style", cmd)?;
    let method = optional_text(p, "coloring_method", cmd)?;
    if words.is_none() && style.is_none() {
        if method.is_some() {
            return Err(bad(cmd, "`coloring_method` goes with `type` color_by_value"));
        }
        return Ok(None);
    }
    let coloring = method
        .map(|m| ColoringMethod::parse(m).ok_or_else(|| bad(cmd, format!("`coloring_method` is unique or range, not `{}`", shown(m)))))
        .transpose()?;
    let kind = words
        .map(|w| ItemType::parse(w).ok_or_else(|| bad(cmd, format!("`type` is text, data_bar, icon_set or color_by_value, not `{}`", shown(w)))))
        .transpose()?;
    Look::parse(kind, style, coloring).map(Some).map_err(|e| e.into_engine(cmd))
}

/// Shows or hides a field on shapes → `{page, field, on, changed, shapes}`, and with a look its `type` and `style`.
fn field(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data_graphic.field";
    let label = label_of(p, ID)?;
    let on = optional_bool(p, "on", ID)?.ok_or_else(|| bad(ID, "missing `on`"))?;
    let look = look_asked(p, ID)?;
    if look.is_some() && !on {
        return Err(bad(ID, "`type` and `style` go with `on` true: hiding a field takes every item of it away"));
    }
    let ids = named(p, ID)?;
    let page = page_of(s, p, ids.as_deref().unwrap_or_default(), ID)?;
    let given = floors(s);
    let step = match (&look, on) {
        (Some(_), _) => undo_label::APPLY_CALLOUT,
        (None, true) => "Show data field",
        (None, false) => "Hide data field",
    };
    let changed = s.edit_if(step, |doc| {
        let changed = match &look {
            Some(look) => data_fields::give(doc, page, ids.as_deref(), &label, look, given),
            None => data_fields::show(doc, page, ids.as_deref(), &label, on, given),
        }
        .map_err(|e| e.into_engine(ID))?;
        let any = !changed.shapes.is_empty();
        Ok((changed, any))
    })?;
    keep(s, &changed);
    let mut answer = json!({"page": page, "field": label, "on": on, "changed": !changed.shapes.is_empty(), "shapes": changed.shapes});
    if let (Some(look), Some(map)) = (&look, answer.as_object_mut()) {
        map.insert("type".to_owned(), json!(look.kind.word()));
        map.insert("style".to_owned(), json!(look.style));
    }
    Ok(answer)
}

/// Moves the items of a field → `{page, field, changed, shapes}`.
fn position(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data_graphic.position";
    let label = label_of(p, ID)?;
    let given: Map<String, Value> =
        ["horizontal", "vertical"].into_iter().filter_map(|key| p.get(key).filter(|v| !v.is_null()).map(|v| (key.to_owned(), v.clone()))).collect();
    if given.is_empty() {
        return Err(bad(ID, "give `horizontal`, `vertical` or both"));
    }
    let (across, up) = (given.contains_key("horizontal"), given.contains_key("vertical"));
    let read = json_of::default_position(&Value::Object(given), Position::default(), ID)?;
    let to = (across.then_some(read.horizontal), up.then_some(read.vertical));
    let ids = named(p, ID)?;
    let page = page_of(s, p, ids.as_deref().unwrap_or_default(), ID)?;
    let given = floors(s);
    let changed = s.edit_if("Position data graphic", |doc| {
        let changed = data_fields::place(doc, page, ids.as_deref(), &label, to, given).map_err(|e| e.into_engine(ID))?;
        let any = !changed.shapes.is_empty();
        Ok((changed, any))
    })?;
    keep(s, &changed);
    Ok(json!({"page": page, "field": label, "changed": !changed.shapes.is_empty(), "shapes": changed.shapes}))
}
