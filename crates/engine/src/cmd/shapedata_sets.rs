//! The shape data sets commands: `shapedata.sets`, `shapedata.set_add`, `shapedata.set_rename`,
//! `shapedata.set_define`, `shapedata.set_delete` and `shapedata.set_apply`. Each is what one action of the Shape Data Sets window does, without a dialog, and one undo step. The rules are in
//! `draw/shapedata_sets.rs` and in `docs/editing-commands.md`, "Shape data sets". The undo step names but Apply's are ours until census part 29, ask 4, is read. A shape (or master) with `LockCustProp` on refuses a delete of a set it holds and an apply that names it, whole.

use diacraft_doc::{MAX_SHAPE_DATA_SETS, Owner, ShapeRef};
use serde_json::{Value, json};

use super::params::{MAX_IDS, optional_bool, optional_whole, page_for, required_ids};
use super::shapedata::{field_json, specs_of};
use super::{CommandSpec, has_document, required_u32};
use crate::Session;
use crate::draw::require_shape_ref;
use crate::draw::shapedata_sets::{self as sets, Source};
use crate::error::{Result, bad, failed};
use crate::undo_label;

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(query "shapedata.sets", "Shape Data Sets", ["Data", "Show/Hide"], None, "none", has_document, list),
        cmd!(
            "shapedata.set_add",
            "Add Shape Data Set",
            ["Data", "Show/Hide"],
            None,
            "name: text, the new set's name, at most 128 characters with no semicolon, that no other set of the drawing has in any case; \
             source: text, optional, what the set is made from: new (the default, one String field Property1), shape (a copy of the definitions of the fields of the shape named by shape, values included) \
             or set (a copy of the fields of the set from); \
             shape: whole number, the shape copied, only with source shape, which is only read and may be on a locked layer; \
             from: text, the name of the set copied, only with source set; \
             page: whole number, optional, only with source shape, the id of the page (default: the first page with the shape). \
             Answers {name, fields}, each field as shapedata.sets gives it. One undo step",
            has_document,
            add
        ),
        cmd!(
            "shapedata.set_rename",
            "Rename Shape Data Set",
            ["Data", "Show/Hide"],
            None,
            "name: text, the set, as shapedata.sets names it; \
             to: text, its new name, at most 128 characters with no semicolon, that no other set has in any case. \
             The shapes the set was applied to record the new name. Answers {name, changed}. One undo step, and a name that is the set's own is none",
            has_document,
            rename
        ),
        cmd!(
            "shapedata.set_define",
            "Define Shape Data Set",
            ["Data", "Show/Hide"],
            None,
            "name: text, the set; \
             fields: array of objects, the set's whole list of fields, as shapedata.define takes a shape's: a field that gives row keeps that field, one with no row is new and a field the list leaves out is \
             taken out of the set. The shapes the set was applied to do not change, only what a later apply writes. Answers {name, changed, fields, notes}. One undo step, and a list that changes \
             nothing is none",
            has_document,
            define
        ),
        cmd!(
            "shapedata.set_delete",
            "Delete Shape Data Set",
            ["Data", "Show/Hide"],
            None,
            "name: text, the set. Every shape and master it was applied to loses the fields it put there, and no other field. A shape or master it was applied to whose LockCustProp is set refuses the \
             whole delete in words: nothing changes and there is no undo step. Answers {name, shapes}, how many shapes lost fields or their record of the set. One undo step",
            has_document,
            delete
        ),
        cmd!(
            "shapedata.set_apply",
            "Apply Shape Data Set",
            ["Data", "Show/Hide"],
            None,
            "sets: array of text, the names of the sets, whose fields are added to every shape named. When two of them have a field of one row name and one label the set the drawing lists first gives it, and with two labels each gives its own; \
             ids: array of whole numbers, optional, the shapes of one page, at least one of ids and masters; \
             masters: array of whole numbers, optional, ids of masters of the drawing, whose first shape is given the fields; \
             remove_existing: true or false, optional (default false), true takes away from each shape the fields of the sets applied to it before, and not the shape's own; \
             page: whole number, optional, the id of the page of the shapes (default: the first page with them). \
             A field the set gave the shape before, or one with the same row name and label, is written over by the set's and keeps the shape's value when it had one. A field of another label that \
             has the row name stays as it is, and the set's gets a new row, named with _2, _3 and so on after its own name. A call that names a shape whose LockCustProp is set, or a master whose \
             first shape has it, is refused whole in words: no shape changes and there is no undo step. Answers {changed, shapes, notes}: notes say which values of a set were left \
             out because their field's type does not take them. One undo step",
            has_document,
            apply
        ),
    ]
}

fn text_param(p: &Value, key: &str, cmd: &str) -> Result<Option<String>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(bad(cmd, format!("`{key}` must be text"))),
    }
}

fn required_text(p: &Value, key: &str, cmd: &str) -> Result<String> {
    text_param(p, key, cmd)?.ok_or_else(|| bad(cmd, format!("missing `{key}`")))
}

/// A set as `shapedata.sets` lists it.
fn set_json(set: &diacraft_doc::ShapeDataSet) -> Value {
    json!({
        "name": &*set.name,
        "fields": set.fields.iter().map(|f| field_json(&sets::field_of(f))).collect::<Vec<_>>(),
    })
}

/// The set named `name` as the drawing holds it now.
fn answer_set(s: &Session, name: &str, cmd: &str) -> Result<Value> {
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    doc.shape_data_sets.set(name).map(|set| set_json(set)).ok_or_else(|| failed(cmd, "the set went away"))
}

/// The drawing's sets → `{sets}`.
fn list(s: &mut Session, _p: &Value) -> Result<Value> {
    const ID: &str = "shapedata.sets";
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    Ok(json!({ "sets": doc.shape_data_sets.sets.iter().map(|set| set_json(set)).collect::<Vec<_>>() }))
}

/// Adds a set → `{name, fields}`.
fn add(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shapedata.set_add";
    let name = required_text(p, "name", ID)?;
    let source_word = text_param(p, "source", ID)?.unwrap_or_else(|| "new".to_owned());
    let given = |key: &str| p.get(key).is_some_and(|v| !v.is_null());
    for (key, goes_with) in [("shape", "shape"), ("page", "shape"), ("from", "set")] {
        if given(key) && source_word != goes_with {
            return Err(bad(ID, format!("`{key}` goes only with source {goes_with}")));
        }
    }
    let source = match source_word.as_str() {
        "new" => Source::New,
        "shape" => {
            let id = required_u32(p, "shape", ID)?;
            let named = optional_whole(p, "page", ID)?;
            let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
            Source::Shape { page: page_for(doc, named, &[id], ID)?, id }
        }
        "set" => Source::Set(required_text(p, "from", ID)?),
        other => return Err(bad(ID, format!("there is no source `{}`: the sources are new, shape and set", crate::error::shown(other)))),
    };
    let made = s.edit(undo_label::ADD_SHAPE_DATA_SET, |doc| {
        sets::add(doc, &name, &source).map_err(|e| e.into_engine(ID))?;
        sets::checked_name(&name).map_err(|e| e.into_engine(ID))
    })?;
    answer_set(s, &made, ID)
}

/// Renames a set → `{name, changed}`.
fn rename(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shapedata.set_rename";
    let name = required_text(p, "name", ID)?;
    let to = required_text(p, "to", ID)?;
    let changed = s.edit_if(undo_label::RENAME_SHAPE_DATA_SET, |doc| {
        let changed = sets::rename(doc, &name, &to).map_err(|e| e.into_engine(ID))?;
        Ok((changed, changed))
    })?;
    let now = sets::checked_name(&to).map_err(|e| e.into_engine(ID))?;
    Ok(json!({ "name": now, "changed": changed }))
}

/// Defines a set's whole list of fields → `{name, changed, fields, notes}`.
fn define(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shapedata.set_define";
    let name = required_text(p, "name", ID)?;
    let specs = specs_of(p, ID)?;
    let (changed, notes) = s.edit_if(undo_label::DEFINE_SHAPE_DATA_SET, |doc| {
        let (changed, notes) = sets::define(doc, &name, &specs).map_err(|e| e.into_engine(ID))?;
        Ok(((changed, notes), changed))
    })?;
    let mut out = answer_set(s, &name, ID)?;
    if let Some(map) = out.as_object_mut() {
        map.insert("changed".to_owned(), json!(changed));
        map.insert("notes".to_owned(), json!(notes));
    }
    Ok(out)
}

/// Deletes a set and what it put on shapes → `{name, shapes}`; refused whole, with no undo step, when a shape it was applied to is protected.
fn delete(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shapedata.set_delete";
    let name = required_text(p, "name", ID)?;
    let done = s.edit(undo_label::DELETE_SHAPE_DATA_SET, |doc| sets::delete(doc, &name).map_err(|e| e.into_engine(ID)))?;
    Ok(json!({ "name": name, "shapes": done.shapes }))
}

/// The names `sets` lists.
fn names_of(p: &Value, cmd: &str) -> Result<Vec<String>> {
    let Some(Value::Array(items)) = p.get("sets") else {
        return Err(bad(cmd, "`sets` must be an array of the names of shape data sets"));
    };
    if items.is_empty() || items.len() > MAX_SHAPE_DATA_SETS {
        return Err(bad(cmd, format!("`sets` must hold between 1 and {MAX_SHAPE_DATA_SETS} names")));
    }
    items.iter().map(|v| v.as_str().map(str::to_owned).ok_or_else(|| bad(cmd, "`sets` must be an array of the names of shape data sets"))).collect()
}

/// Applies sets to shapes and masters → `{changed, shapes, notes}`; refused whole, with no undo step, when a shape named is protected.
fn apply(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shapedata.set_apply";
    let names = names_of(p, ID)?;
    let remove = optional_bool(p, "remove_existing", ID)?.unwrap_or(false);
    let given = |key: &str| p.get(key).is_some_and(|v| !v.is_null());
    let ids = if given("ids") { required_ids(p, "ids", ID)? } else { Vec::new() };
    let masters: Vec<u32> = match p.get("masters") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(items)) if (1..=MAX_IDS).contains(&items.len()) => items
            .iter()
            .map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(|| bad(ID, "`masters` must be an array of master ids")))
            .collect::<Result<_>>()?,
        Some(_) => return Err(bad(ID, format!("`masters` must hold between 1 and {MAX_IDS} master ids"))),
    };
    if ids.is_empty() && masters.is_empty() {
        return Err(bad(ID, "give `ids`, the shapes, or `masters`"));
    }
    let named = optional_whole(p, "page", ID)?;
    let mut targets: Vec<ShapeRef> = Vec::new();
    if !ids.is_empty() {
        let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
        let page = page_for(doc, named, &ids, ID)?;
        // A shape whose LockCustProp is on refuses the whole call, which `sets::apply` sees.
        let mut seen = std::collections::HashSet::new();
        for id in ids.into_iter().filter(|id| seen.insert(*id)) {
            targets.push(require_shape_ref(doc, page, id).map_err(|e| e.into_engine(ID))?);
        }
    }
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let mut seen = std::collections::HashSet::new();
    for master in masters.into_iter().filter(|m| seen.insert(*m)) {
        let found = doc.master(master).ok_or_else(|| bad(ID, format!("there is no master {master}")))?;
        if found.shapes.is_empty() {
            return Err(bad(ID, format!("the master {master} has no shape")));
        }
        targets.push(ShapeRef::top(Owner::Master(master), 0));
    }
    let done = s.edit_if(undo_label::APPLY_SET, |doc| {
        let done = sets::apply(doc, &targets, &names, remove).map_err(|e| e.into_engine(ID))?;
        let changed = done.changed;
        Ok((done, changed))
    })?;
    Ok(json!({ "changed": done.changed, "shapes": done.shapes, "notes": done.notes }))
}
