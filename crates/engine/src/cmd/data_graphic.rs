//! The Data tab's Data Graphics: the sixteen styles (`data_graphic.designs`), applying one or a data graphic of the drawing's to shapes and taking it off
//! (`data_graphic.apply`, `data_graphic.remove`) and what the graphics of a page show (`data_graphic.list`). The rules are named in `draw/data_graphic/mod.rs`, in
//! `draw/data_graphic/host.rs` and in `docs/editing-commands.md`, "Data graphics".
//! The commands of the drawing's data graphic definitions are `data_graphic_definitions.rs`, and their JSON is `data_graphic_json.rs`.

use std::collections::HashMap;

use serde_json::{Value, json};

use super::data_graphic_json::definition_json;
use super::params::{optional_bool, optional_number, optional_whole, page_for};
use super::{CommandSpec, always, has_document, optional_text, required_text};
use crate::Session;
use crate::draw::data_graphic::{self, Design, MAX_HOSTS, Request, definition, legend};
use crate::draw::data_linking;
use crate::error::{Result, bad, failed};
use crate::undo_label;

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "data_graphic.designs",
            "Data Graphic Styles",
            ["Data", "Data Graphics"],
            None,
            "none",
            always,
            designs
        ),
        cmd!(
            "data_graphic.apply",
            "Data Graphics",
            ["Data", "Data Graphics"],
            None,
            "design: text, optional, the id of a style in data_graphic.designs (give design or graphic, not both); \
             graphic: text, optional, the name of a data graphic of the drawing (data_graphic.define); \
             ids: array of 1 to 256 whole numbers, the shapes to give the graphic (a graphic or a part of one among them stands for the shape it shows): each gets it in place of any it had. \
             Needed with design, and optional with graphic, where without it every shape of the page that holds one of the data graphic's Shape Data fields gets it; \
             field: text, optional, with design, the name of the Shape Data row a style that follows a field follows (needed for estuary-gauge, ink-reservoir, tidal-orbit, harbor-dial and sail-tag, \
             and refused by the other styles, which show their sample values); \
             min: number, optional, with design, the value a style that draws a number draws empty, in the field's unit, so 20 is 20% for a percentage (default 0); \
             max: number, optional, with design, the value it draws full (default 100); \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes of ids, or the first page that is not a background). \
             One undo step. A design draws a group of editable shapes below each shape, and the shapes and their data are not changed. A data graphic of the drawing turns each shape into a group \
             that holds one member for each item it draws, with the shape's own ID, geometry, text and connections, and its Color by Value items colour the shape. The graphics and the members are on the page's Data Graphic layer, which Layer Properties shows and prints. It answers page, changed, \
             and for a design design, linked, field and graphics, and for a data graphic graphic and shapes",
            has_document,
            apply
        ),
        cmd!(
            "data_graphic.remove",
            "No Data Graphic",
            ["Data", "Data Graphics"],
            None,
            "ids: array of 1 to 256 whole numbers, shapes whose graphics to take off, or graphics or parts of them; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes of ids). \
             The shapes and their data stay, and a shape coloured by its value gets its own colours and its hidden text back. A shape a data graphic made a group stays one, and the page's Data Graphic layer stays. \
             It answers page, changed, removed, the graphics and members taken away, and shapes, the shapes whose data graphic of the drawing went. Taking off nothing is no undo step",
            has_document,
            remove
        ),
        cmd!(
            "data_graphic.after_link",
            "Apply after Linking Data to Shapes",
            ["Data", "Advanced Data Linking"],
            None,
            "on: true or false, optional, true to give each newly linked shape that has no data graphic one (data.link, data.autolink) and false to give it none, and without it the setting is switched. \
             The drawing keeps it in the document sheet's DataGraphicAfterLink cell, and a drawing with no such cell has it on. It answers on, the setting now, and changed. A call that changes nothing is no undo step",
            has_document,
            after_link
        ),
        cmd!(
            "data_graphic.legend",
            "Insert Legend",
            ["Data", "Display Data"],
            None,
            "direction: text, horizontal or vertical, how the field containers of the legend lie: side by side or one under the next; \
             page: whole number, optional, the id of the page (default: the first page that is not a background). \
             One undo step, Insert Legend. It puts one legend on the page for the data graphics the page shows: an outer list that holds one field container for each field an item of a data graphic \
             shows, in the order the fields first appear, each with the field's name and an inner list of its entries. A Color by Value item gives a swatch for each of its assignments, an Icon Set item an icon for each \
             rule that is not [Not Used], a Text item a text entry and a Data Bar none. The legend stands to the right of everything on the page and is static: it does not follow later changes, and a new legend is \
             inserted to show them. A second call makes a second legend and leaves the first as it is. A page that shows no data graphic is refused in words. \
             It answers page, direction, legend (the id of the outer list) and fields, each with its heading, container, list and entries",
            has_document,
            legend
        ),
        cmd!(
            query "data_graphic.list",
            "List Data Graphics",
            ["Data", "Data Graphics"],
            None,
            "id: whole number, optional, a shape: only its graphic (or the graphic it is) and what it has; \
             page: whole number, optional, the id of the page (default: the first page with the shape, else the first page that is not a background). \
             It answers graphics, the data graphics drawn on the page, definitions, every data graphic definition of the drawing with its settings and items, and shapes, the shapes of the page that have a definition, with its name and the type and field of each item (null and no item for a shape that names a data graphic the drawing has not)",
            has_document,
            list
        ),
    ]
}

fn design_json(d: &Design) -> Value {
    let (row, column) = d.place();
    let inks: Vec<String> = d.inks.iter().map(|ink| ink.hex()).collect();
    json!({
        "id": d.id,
        "name": d.name,
        "board": d.board(),
        "row": row,
        "column": column,
        "width": d.size.0,
        "height": d.size.1,
        "follows": d.follows.map(data_graphic::Follows::word),
        "linked": d.follows.is_some(),
        "inks": inks,
    })
}

/// → `{designs}`: in board order, each with what it follows (`min_max`, `text` or null for a style that shows its sample). The list does not depend on the document.
fn designs(_: &mut Session, _: &Value) -> Result<Value> {
    Ok(json!({ "designs": data_graphic::designs().iter().map(design_json).collect::<Vec<_>>() }))
}

/// The shapes a call names: `ids`, at most [`MAX_HOSTS`].
pub(super) fn named(p: &Value, cmd: &str) -> Result<Vec<u32>> {
    let words = || bad(cmd, format!("`ids` must be an array of 1 to {MAX_HOSTS} shape ids"));
    let Some(Value::Array(items)) = p.get("ids") else { return Err(words()) };
    if items.is_empty() || items.len() > MAX_HOSTS {
        return Err(bad(cmd, format!("`ids` must be an array of 1 to {MAX_HOSTS} shape ids: at most {MAX_HOSTS} shapes at once")));
    }
    items.iter().map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(words)).collect()
}

pub(super) fn page_of(s: &Session, p: &Value, ids: &[u32], cmd: &str) -> Result<u32> {
    let named = optional_whole(p, "page", cmd)?;
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    page_for(doc, named, ids, cmd)
}

/// Gives shapes a data graphic → `{page, design, changed, linked, field, graphics: [{shape, graphic}]}` for a design, `{page, graphic, changed, shapes}` for a data graphic of the drawing.
fn apply(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data_graphic.apply";
    let given = |key: &str| p.get(key).is_some_and(|v| !v.is_null());
    match (given("design"), given("graphic")) {
        (false, true) => apply_graphic(s, p),
        (true, false) => apply_design(s, p),
        _ => Err(bad(ID, "give `design` or `graphic`, one of the two")),
    }
}

/// `data_graphic.apply` with a data graphic of the drawing.
fn apply_graphic(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data_graphic.apply";
    let name = required_text(p, "graphic", ID)?.to_owned();
    if ["field", "min", "max"].iter().any(|key| p.get(*key).is_some_and(|v| !v.is_null())) {
        return Err(bad(ID, "`field`, `min` and `max` are for a `design`: a data graphic's items name their own fields"));
    }
    let ids = match p.get("ids") {
        Some(v) if !v.is_null() => named(p, ID)?,
        _ => Vec::new(),
    };
    let page = page_of(s, p, &ids, ID)?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    // The name as the drawing writes it.
    let name =
        definition::find(doc, &name).ok_or_else(|| failed(ID, format!("there is no data graphic called `{}`", crate::error::shown(&name))))?.name;
    // With nothing named, every shape of the page that holds a field the graphic shows.
    let ids = if ids.is_empty() { data_graphic::holders(doc, page, &name).map_err(|e| e.into_engine(ID))? } else { ids };
    if ids.is_empty() {
        return Ok(json!({"page": page, "graphic": name, "changed": false, "shapes": []}));
    }
    let above = s.id_floor(page);
    let given = s.edit("Data graphic", |doc| data_graphic::apply_definition(doc, page, &ids, &name, above).map_err(|e| e.into_engine(ID)))?;
    s.note_id(page, given.highest);
    Ok(json!({"page": page, "graphic": name, "changed": true, "shapes": given.shapes}))
}

/// `data_graphic.apply` with one of the sixteen designs.
fn apply_design(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data_graphic.apply";
    let word = required_text(p, "design", ID)?;
    let design = data_graphic::design(word).ok_or_else(|| {
        let known: Vec<&str> = data_graphic::designs().iter().map(|d| d.id).collect();
        bad(ID, format!("there is no data graphic design `{}`; the designs are {}", crate::error::shown(word), known.join(", ")))
    })?;
    let ids = named(p, ID)?;
    let field = optional_text(p, "field", ID)?;
    let (min, max) = (optional_number(p, "min", ID)?, optional_number(p, "max", ID)?);
    let page = page_of(s, p, &ids, ID)?;
    // New ids are above every id the session has given on the page.
    let above = s.id_floor(page);
    let applied = s.edit("Data graphic", |doc| {
        data_graphic::apply(doc, page, &Request { design, ids: &ids, field, min, max, above }).map_err(|e| e.into_engine(ID))
    })?;
    s.note_id(page, applied.highest);
    let graphics: Vec<Value> = applied.made.iter().map(|m| json!({"shape": m.shape, "graphic": m.graphic})).collect();
    let field = design.follows.and(field).map(|f| f.strip_prefix("Prop.").unwrap_or(f));
    Ok(json!({"page": page, "design": design.id, "changed": true, "linked": design.follows.is_some(), "field": field, "graphics": graphics}))
}

/// Takes data graphics off → `{page, changed, removed, shapes}`.
fn remove(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data_graphic.remove";
    let ids = named(p, ID)?;
    let page = page_of(s, p, &ids, ID)?;
    let removed = s.edit_if(undo_label::REMOVE_DATA_GRAPHIC, |doc| {
        let removed = data_graphic::remove(doc, page, &ids).map_err(|e| e.into_engine(ID))?;
        let changed = removed.changed();
        Ok((removed, changed))
    })?;
    Ok(json!({"page": page, "changed": removed.changed(), "removed": removed.graphics, "shapes": removed.shapes}))
}

/// Turns Apply after Linking Data to Shapes on or off → `{on, changed}`.
fn after_link(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data_graphic.after_link";
    let named = optional_bool(p, "on", ID)?;
    let was = s.document().map(data_linking::graphic_after_link).ok_or_else(|| failed(ID, "no document open"))?;
    let on = named.unwrap_or(!was);
    let changed = s.edit_if(undo_label::APPLY_AFTER_LINK, |doc| {
        let changed = data_linking::set_graphic_after_link(doc, on).map_err(|e| e.into_engine(ID))?;
        Ok((changed, changed))
    })?;
    Ok(json!({"on": on, "changed": changed}))
}

/// Insert Legend → `{page, direction, legend, fields: [{heading, container, list, entries}]}`.
fn legend(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data_graphic.legend";
    let word = required_text(p, "direction", ID)?;
    let direction = legend::Direction::parse(word)
        .ok_or_else(|| bad(ID, format!("`direction` must be `horizontal` or `vertical`, not `{}`", crate::error::shown(word))))?;
    let page = page_of(s, p, &[], ID)?;
    let above = s.id_floor(page);
    let follow = s.apply_theme_to_new_shapes();
    let made = s.edit(undo_label::INSERT_LEGEND, |doc| legend::insert(doc, page, direction, above, follow).map_err(|e| e.into_engine(ID)))?;
    s.note_id(page, made.highest);
    let fields: Vec<Value> =
        made.fields.iter().map(|f| json!({"heading": f.heading, "container": f.container, "list": f.list, "entries": f.entries})).collect();
    Ok(json!({"page": page, "direction": direction.word(), "legend": made.legend, "fields": fields}))
}

/// The graphics of a page → `{page, graphics: [{graphic, shape, design, name, linked, field, min, max, share}], definitions: [..], shapes: [{shape, definition, items: [{type, field}]}]}`.
fn list(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data_graphic.list";
    let id = optional_whole(p, "id", ID)?;
    let page = page_of(s, p, id.as_slice(), ID)?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let found = data_graphic::list(doc, page, id).map_err(|e| e.into_engine(ID))?;
    let graphics: Vec<Value> = found
        .iter()
        .map(|i| {
            json!({
                "graphic": i.graphic, "shape": i.shape, "design": i.design, "name": i.name, "linked": i.linked,
                "field": i.field, "min": i.min, "max": i.max, "share": i.share,
            })
        })
        .collect();
    let definitions = definition::definitions(doc);
    let by_name: HashMap<String, &definition::Definition> = definitions.iter().map(|d| (d.name.to_lowercase(), d)).collect();
    let shapes: Vec<Value> = definition::hosts_on(doc, page, id)
        .map_err(|e| e.into_engine(ID))?
        .iter()
        .map(|host| {
            let items: Vec<Value> = by_name
                .get(&host.definition.to_lowercase())
                .map_or_else(Vec::new, |d| d.items.iter().map(|i| json!({"type": i.kind.word(), "field": i.field})).collect());
            // A shape that names a data graphic the drawing has not names none.
            let definition = (!host.definition.is_empty()).then_some(host.definition.as_str());
            json!({"shape": host.shape, "definition": definition, "items": items})
        })
        .collect();
    let definitions: Vec<Value> = definitions.iter().map(definition_json).collect();
    Ok(json!({"page": page, "graphics": graphics, "definitions": definitions, "shapes": shapes}))
}
