//! The commands of data graphic definitions: `data_graphic.define`, `data_graphic.edit`, `data_graphic.item`,
//! `data_graphic.item_delete` and `data_graphic.item_move`. The rules are named in `draw/data_graphic/definition.rs`. An item's number counts from 1, in the order the items are drawn.
//! Each command is one undo step, and draws again, in the same step, every shape that has the definition it changes.

use std::collections::HashMap;

use serde_json::{Value, json};

use super::data_graphic::{named, page_of};
use super::data_graphic_json as json_of;
use super::params::{optional_bool, optional_whole};
use super::{CommandSpec, has_document, optional_text, required_text};
use crate::Session;
use crate::draw::data_graphic;
use crate::draw::data_graphic::catalog;
use crate::draw::data_graphic::definition::{self, Definition, MAX_ITEMS, Position};
use crate::error::{Result, bad, failed, shown};

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "data_graphic.define",
            "New Data Graphic",
            ["Data", "Data Graphics"],
            None,
            "items: array of 0 to 32 objects, the items of the data graphic in the order they are drawn, each as data_graphic.item takes one; \
             name: text, optional, 1 to 255 characters, the name of the data graphic: a name the drawing has already, in any letter case, replaces that definition (default: Data Graphic, then Data Graphic.<n>, n the number of the new master); \
             default_position: object, optional, where the items go that use the default position, {horizontal, vertical}: horizontal is a number from 0 to 6 or far_left, left_edge, left, center, right, right_edge or far_right, \
             vertical is a number from 0 to 6 or below, bottom_edge, bottom, middle, top, top_edge or above (default far_right and middle); \
             show_border: boolean, optional, show a border round the items at the default position (default false); \
             hides_text: boolean, optional, hide the shape's text when the data graphic is applied (default false); \
             hidden: boolean, optional, hide the data graphic from the gallery (default false). \
             The drawing keeps the definition, and every shape that has one of that name is drawn again",
            has_document,
            define
        ),
        cmd!(
            "data_graphic.edit",
            "Edit Data Graphic",
            ["Data", "Data Graphics"],
            None,
            "name: text, the data graphic to change; \
             items: array, optional, the new list of items, each as data_graphic.item takes one; \
             default_position: object, optional, {horizontal, vertical} as data_graphic.define takes it, a part left out staying as it is; \
             show_border: boolean, optional; \
             hides_text: boolean, optional; \
             scope: text, optional, all (the default) draws every shape that has the data graphic again, selected gives the change to the shapes of ids alone: they get a copy of the data graphic \
             under the next free Data Graphic name, and the others keep it as it was; \
             ids: array of 1 to 256 whole numbers, optional, the shapes for scope selected; \
             page: whole number, optional, with ids, the id of their page (default: the first page holding them). \
             It answers name, the data graphic that was changed, changed and items. A call that changes nothing is no undo step",
            has_document,
            edit
        ),
        cmd!(
            "data_graphic.item",
            "Edit Item",
            ["Data", "Data Graphics"],
            None,
            "name: text, the data graphic; \
             item: object, the item: type is text, data_bar, icon_set or color_by_value, and field is a Shape Data label in braces like {Cost} or a ShapeSheet expression like Sheet.5!Width. \
             For the first three types, style is the name of a style of the type (default Text callout, Progress bar and Boxes), details an object of the style's settings by name (a setting left out keeps its default), \
             use_default_position true or false, and horizontal and vertical the item's own position as in data_graphic.define (an item at the default position uses the default). \
             An icon_set item takes rules, exactly 5 objects {operator, operands}: operator is not_used, equals, does_not_equal, greater_than, greater_than_or_equal_to, less_than, less_than_or_equal_to, between, not_between, contains or does_not_contain, \
             and operands holds one value, or two for between and not_between, each a text, a number or {kind, value} with kind value, date, expression or field. \
             A color_by_value item takes coloring_method, unique (the default) or range, and assignments, up to 256 objects {value, fill, text_color} for unique or {from, to, fill, text_color} for range, \
             with fill a colour like #3C78D8 or theme:accent2 and text_color a colour or default, and a range row may leave fill out, and any row may give it as null (no colour: a range row shows the drawing theme's fill mixed with white by its place, a unique-value row colours nothing), \
             and other_assignments, the rows of the method the item does not use, in the same form, kept with the item. Every type takes tag, a text the application does not use; \
             index: whole number, optional, the item to replace, counting from 1 (default: a new item is added at the end)",
            has_document,
            item
        ),
        cmd!(
            "data_graphic.rename",
            "Rename Data Graphic",
            ["Data", "Data Graphics"],
            None,
            "name: text, the data graphic to rename; to: text, its new name, 1 to 255 characters. \
             The shapes that have the data graphic keep it, and its items stay. A name another master of the drawing has is refused, in any letter case, and the name it has already is no undo step. \
             It answers from, name and changed",
            has_document,
            rename
        ),
        cmd!(
            "data_graphic.duplicate",
            "Duplicate Data Graphic",
            ["Data", "Data Graphics"],
            None,
            "name: text, the data graphic to copy; to: text, optional, the copy's name (default: the name, a space and the lowest number from 2 that no master of the drawing has). \
             The copy has the items and settings of the data graphic and no shape. It answers from and name, the copy's",
            has_document,
            duplicate
        ),
        cmd!(
            "data_graphic.delete",
            "Delete Data Graphic",
            ["Data", "Data Graphics"],
            None,
            "name: text, the data graphic to delete. \
             It takes the graphic off every shape that has it, on every page, as data_graphic.remove does (the shapes and their data stay, and a shape coloured by its value gets its own colours back), \
             and then takes the data graphic out of the drawing, in one undo step. The masters of its styles stay. A shape on a locked layer that has it refuses the delete. It answers name and shapes, how many shapes had it",
            has_document,
            delete
        ),
        cmd!(
            "data_graphic.item_delete",
            "Delete Item",
            ["Data", "Data Graphics"],
            None,
            "name: text, the data graphic; index: whole number, the item to take out, counting from 1",
            has_document,
            item_delete
        ),
        cmd!(
            "data_graphic.item_move",
            "Move Item",
            ["Data", "Data Graphics"],
            None,
            "name: text, the data graphic; index: whole number, the item to move, counting from 1; to: whole number, the place it goes to, counting from 1. \
             The color_by_value items stand first, and a move of one, or past one, changes nothing",
            has_document,
            item_move
        ),
    ]
}

/// The value `p` gives for `key`, which it must give.
fn needed<'a>(p: &'a Value, key: &str, cmd: &str) -> Result<&'a Value> {
    p.get(key).filter(|v| !v.is_null()).ok_or_else(|| bad(cmd, format!("missing `{key}`")))
}

/// The definition `name` names.
fn existing(s: &Session, p: &Value, cmd: &str) -> Result<Definition> {
    let name = required_text(p, "name", cmd)?;
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    definition::find(doc, name).ok_or_else(|| failed(cmd, format!("there is no data graphic called `{}`", shown(name))))
}

/// The place in a list of `len` items, from 0, that the number `p` gives for `key` names, from 1.
fn place(p: &Value, key: &str, len: usize, cmd: &str) -> Result<usize> {
    let number = optional_whole(p, key, cmd)?.ok_or_else(|| bad(cmd, format!("missing `{key}`")))?;
    usize::try_from(number)
        .ok()
        .and_then(|n| n.checked_sub(1))
        .filter(|at| *at < len)
        .ok_or_else(|| bad(cmd, format!("`{key}` is a number from 1 to {len}: the data graphic has {len} items")))
}

/// The id of each page that new shapes are to be above.
fn floors(s: &Session) -> HashMap<u32, u32> {
    s.document().map(|doc| doc.pages.iter().map(|p| (p.id, s.id_floor(p.id))).collect()).unwrap_or_default()
}

/// Tells the session the ids a redraw gave.
fn note_ids(s: &mut Session, given: &HashMap<u32, u32>) {
    for (page, highest) in given {
        s.note_id(*page, *highest);
    }
}

/// Puts the changed definition into the drawing as one step named `label`, where it differs from `before`, and draws the shapes that have it again. → whether it did.
fn store(s: &mut Session, label: &str, before: &Definition, mut after: Definition, cmd: &str) -> Result<bool> {
    after.settle();
    let changed = !after.same_content(before);
    let floors = floors(s);
    let given = s.edit_if(label, |doc| {
        let mut given = HashMap::new();
        if changed {
            let name = after.name.clone();
            definition::put(doc, after).map_err(|e| e.into_engine(cmd))?;
            given = data_graphic::redraw(doc, &name, Some(before), &floors).map_err(|e| e.into_engine(cmd))?;
        }
        Ok((given, changed))
    })?;
    note_ids(s, &given);
    Ok(changed)
}

/// Makes a definition, or replaces one → `{name, replaced, items}`.
fn define(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data_graphic.define";
    let list = needed(p, "items", ID)?;
    let default_position = match p.get("default_position").filter(|v| !v.is_null()) {
        Some(v) => json_of::default_position(v, Position::default(), ID)?,
        None => Position::default(),
    };
    let items = json_of::items(list, default_position, ID)?;
    let name = match optional_text(p, "name", ID)? {
        Some(name) => {
            definition::check_name(name).map_err(|e| bad(ID, e))?;
            name.to_owned()
        }
        None => definition::next_name(s.document().ok_or_else(|| failed(ID, "no document open"))?),
    };
    let new = Definition {
        hidden: optional_bool(p, "hidden", ID)?.unwrap_or(false),
        show_border: optional_bool(p, "show_border", ID)?.unwrap_or(false),
        hides_text: optional_bool(p, "hides_text", ID)?.unwrap_or(false),
        default_position,
        items,
        ..Definition::new(&name)
    };
    let count = new.items.len();
    let floors = floors(s);
    let (replaced, name, given) = s.edit("Define data graphic", |doc| {
        // What the shapes show now: their members are told apart by it.
        let was = definition::find(doc, &name);
        let replaced = definition::put(doc, new).map_err(|e| e.into_engine(ID))?;
        // A definition replaced keeps the spelling of its name.
        let stored = definition::find(doc, &name).map_or(name, |d| d.name);
        let given = data_graphic::redraw(doc, &stored, was.as_ref(), &floors).map_err(|e| e.into_engine(ID))?;
        Ok((replaced, stored, given))
    })?;
    note_ids(s, &given);
    Ok(json!({"name": name, "replaced": replaced, "items": count}))
}

/// The shapes `scope: selected` names, with their page; `None` for every shape that has the data graphic.
fn selected(s: &Session, p: &Value, cmd: &str) -> Result<Option<(u32, Vec<u32>)>> {
    let given = p.get("ids").is_some_and(|v| !v.is_null());
    match optional_text(p, "scope", cmd)? {
        None | Some("all") if given => Err(bad(cmd, "`ids` goes with `scope` selected")),
        None | Some("all") => Ok(None),
        Some("selected") => {
            let ids = named(p, cmd)?;
            let page = page_of(s, p, &ids, cmd)?;
            Ok(Some((page, ids)))
        }
        Some(_) => Err(bad(cmd, "`scope` is all or selected")),
    }
}

/// Renames a data graphic → `{from, name, changed}`.
fn rename(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data_graphic.rename";
    let from = required_text(p, "name", ID)?;
    let to = required_text(p, "to", ID)?;
    let renamed = s.edit_if("Rename Data Graphic", |doc| {
        let renamed = catalog::rename(doc, from, to).map_err(|e| e.into_engine(ID))?;
        let changed = renamed.is_some();
        Ok((renamed, changed))
    })?;
    Ok(json!({"from": from, "name": renamed.as_deref().unwrap_or(to), "changed": renamed.is_some()}))
}

/// Makes a copy of a data graphic → `{from, name}`.
fn duplicate(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data_graphic.duplicate";
    let from = required_text(p, "name", ID)?;
    let to = optional_text(p, "to", ID)?;
    let name = s.edit("Duplicate Data Graphic", |doc| catalog::duplicate(doc, from, to).map_err(|e| e.into_engine(ID)))?;
    Ok(json!({"from": from, "name": name}))
}

/// Deletes a data graphic and takes it off the shapes that have it → `{name, shapes}`.
fn delete(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data_graphic.delete";
    let name = required_text(p, "name", ID)?;
    let deleted = s.edit("Delete Data Graphic", |doc| catalog::delete(doc, name).map_err(|e| e.into_engine(ID)))?;
    Ok(json!({"name": deleted.name, "shapes": deleted.shapes}))
}

/// Changes the settings of a definition → `{name, changed, items}`.
fn edit(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data_graphic.edit";
    let before = existing(s, p, ID)?;
    let only = selected(s, p, ID)?;
    let mut after = before.clone();
    if let Some(v) = p.get("default_position").filter(|v| !v.is_null()) {
        after.default_position = json_of::default_position(v, before.default_position, ID)?;
    }
    if let Some(v) = p.get("items").filter(|v| !v.is_null()) {
        after.items = json_of::items(v, after.default_position, ID)?;
    }
    if let Some(on) = optional_bool(p, "show_border", ID)? {
        after.show_border = on;
    }
    if let Some(on) = optional_bool(p, "hides_text", ID)? {
        after.hides_text = on;
    }
    let (name, count) = (before.name.clone(), after.items.len());
    after.settle();
    match only {
        Some((page, ids)) if !after.same_content(&before) => {
            let above = s.id_floor(page);
            let (name, highest) = s.edit("Edit data graphic", |doc| {
                let mut copy = after;
                copy.name = definition::next_name(doc);
                let name = copy.name.clone();
                definition::put(doc, copy).map_err(|e| e.into_engine(ID))?;
                let given = data_graphic::apply_definition(doc, page, &ids, &name, above).map_err(|e| e.into_engine(ID))?;
                Ok((name, given.highest))
            })?;
            s.note_id(page, highest);
            Ok(json!({"name": name, "changed": true, "items": count}))
        }
        Some(_) => Ok(json!({"name": name, "changed": false, "items": count})),
        None => {
            let changed = store(s, "Edit data graphic", &before, after, ID)?;
            Ok(json!({"name": name, "changed": changed, "items": count}))
        }
    }
}

/// Adds an item, or replaces one → `{name, changed, index, items}`.
fn item(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data_graphic.item";
    let before = existing(s, p, ID)?;
    let mut new = json_of::item(needed(p, "item", ID)?, before.default_position, ID)?;
    let mut after = before.clone();
    // The number of the item added or replaced: 0 for one added, which has none yet.
    let number = if p.get("index").is_some_and(|v| !v.is_null()) {
        let at = place(p, "index", after.items.len(), ID)?;
        let Some(slot) = after.items.get_mut(at) else { return Err(failed(ID, "the item is not there")) };
        // An item edited is the item it was.
        new.number = slot.number;
        *slot = new;
        slot.number
    } else {
        if after.items.len() >= MAX_ITEMS {
            return Err(failed(ID, format!("a data graphic holds at most {MAX_ITEMS} items")));
        }
        after.items.push(new);
        0
    };
    // Where it stands once the list is in its order.
    after.settle();
    let index = after.items.iter().position(|i| i.number == number).map_or(after.items.len(), |at| at + 1);
    let (name, count) = (before.name.clone(), after.items.len());
    let changed = store(s, "Edit data graphic item", &before, after, ID)?;
    Ok(json!({"name": name, "changed": changed, "index": index, "items": count}))
}

/// Takes an item out → `{name, changed, items}`.
fn item_delete(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data_graphic.item_delete";
    let before = existing(s, p, ID)?;
    let at = place(p, "index", before.items.len(), ID)?;
    let mut after = before.clone();
    after.items.remove(at);
    let (name, count) = (before.name.clone(), after.items.len());
    let changed = store(s, "Delete data graphic item", &before, after, ID)?;
    Ok(json!({"name": name, "changed": changed, "items": count}))
}

/// Moves an item to another place in the drawing order → `{name, changed, items}`.
fn item_move(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data_graphic.item_move";
    let before = existing(s, p, ID)?;
    let count = before.items.len();
    let (from, to) = (place(p, "index", count, ID)?, place(p, "to", count, ID)?);
    let mut after = before.clone();
    // A Color by Value item draws no member and stands first: a move of one, or past one, changes nothing.
    after.move_item(from, to);
    let name = before.name.clone();
    let changed = store(s, "Move data graphic item", &before, after, ID)?;
    Ok(json!({"name": name, "changed": changed, "items": count}))
}
