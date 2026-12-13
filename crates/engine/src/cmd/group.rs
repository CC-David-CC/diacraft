//! Group and ungroup. The rules are in `draw/group.rs` and `docs/editing-commands.md`.

use diacraft_doc::Document;
use serde_json::{Value, json};

use super::params::{optional_bool, optional_whole, required_ids};
use super::{CommandSpec, has_document};
use crate::Session;
use crate::draw;
use crate::error::{Result, bad, failed};
use crate::undo_label;

/// The undo labels of the two commands, the menu items' names (the specifications give none of their own).
const ADD_TO_GROUP: &str = "Add to Group";
const REMOVE_FROM_GROUP: &str = "Remove from Group";

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "shape.group",
            "Group Shapes",
            ["Home", "Arrange"],
            Some("Cmd+Shift+G"),
            "ids: array of whole numbers, the shapes to group, one at least, all in the page's drawing or all members of one group (not of a group with LockGroup, which is refused in words): \
             the group is a new shape whose frame is the box that holds them, in the place of the topmost, and an instance among them is given a local copy of its master's geometry and holds its width, height and pin as formulas of the group, as a file's nested instance does. \
             One shape alone makes a group that holds it, and is refused in words when it is a group or a guide (a shape named with the group it is in counts once). \
             One member of a group named alone is taken out of its group as shape.remove_from_group takes it, with the same refusals, and a new group that holds it alone is made one level up, in front of everything there (a group left with no member goes with it), \
             in one undo step named Group; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes)",
            has_document,
            group
        ),
        cmd!(
            "shape.ungroup",
            "Ungroup Shapes",
            ["Home", "Arrange"],
            Some("Cmd+Shift+U"),
            "ids: array of whole numbers, the shapes to ungroup: each one that holds members is taken apart, one level, and its members take its place \
             and draw where they did (a shape with no members is left alone, and an ungroup that finds only such shapes, one of them a group with no members, is refused in words). A shape whose only members are its data graphic's is left as it is, with nothing taken apart, \
             and makes one undo step named Ungroup. One that holds members of its own besides the graphic's is taken apart with them: the members of its graphic stay shapes of the page, \
             each an instance of its style's master that shows what it showed and is on the Data Graphic layer, the shape's Shape Data and its graphic go with it, and the step is named Ungroup. \
             A group with LockGroup, and a group inside one, is not taken apart and is listed in the answer's locked, \
             with says, the words of why, and an ungroup of only such groups is refused in words; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes)",
            has_document,
            ungroup
        ),
        cmd!(
            "shape.add_to_group",
            "Add to Group",
            ["Home", "Arrange"],
            None,
            "group: whole number, the id of the group that takes the shapes; \
             ids: array of whole numbers, the shapes to add, all in the same list as the group (the page's drawing, or the members of the group that holds both): \
             they become its front members in their drawing order and draw where they did, the group keeps its place and its frame is fitted to its members, \
             and an instance among them is given a local copy of its master's geometry and holds its width, height and pin as formulas of the group. \
             Refused in words: a group with LockGroup or inside one, a container of a design, a connector or a line into a flipped group, a shape or a member of the group on a locked layer; \
             page: whole number, optional, the id of the page (default: the first page holding the group and the shapes)",
            has_document,
            add_to_group
        ),
        cmd!(
            "shape.remove_from_group",
            "Remove from Group",
            ["Home", "Arrange"],
            None,
            "ids: array of whole numbers, the members to take out of their groups: each goes one level up, just above the group it left, and draws where it did, \
             and the group's frame is fitted to the members left. A group that loses every member it has is deleted in the same undo step, as shape.ungroup takes it away \
             (its own text, geometry and cells go, a connector glued to it keeps a plain point where its end was), its members standing in its place in their order, and the answer's deleted lists it. \
             A member of a group with LockGroup, or of a group inside one, is not taken out and is listed in the answer's locked, \
             with says, the words of why, and a call of only such members is refused in words. Refused in words: a shape in no group, \
             a shape that stands for a shape of a master, a member of a container of a design, a connector or a line out of a flipped group, a group holding a shape on a locked layer; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes)",
            has_document,
            remove_from_group
        ),
        cmd!(
            "shape.convert_to_group",
            "Convert to Group",
            ["Home", "Arrange"],
            None,
            "ids: array of whole numbers, the shapes to convert, one at least: each SVG picture among them is replaced by one group of the shapes its SVG draws, where the picture showed them, \
             and the group takes the picture's place, layers, Shape Data, user and hyperlink rows, tooltip, text and locks, and what reached the picture (glue, formulas, containers, callouts, \
             comments) reaches it. With no SVG picture among them, each plain shape (no picture, no group, no connector, in no group, a line drawn with a drawing tool among them, which stays one-dimensional) becomes a group with no members of its own in place, keeping its id, \
             name, place, cells, geometry, text and style, and is listed in converted with its own id as picture and group and 0 shapes. A shape made from a master is such a shape only with break_master, since converting it breaks its link to the master (it keeps what the master gave it). Any other shape that is no SVG picture, one locked against \
             deletion and one in a group locked against changes to its parts are left as they are, and a picture on a locked layer is passed over: each is listed in skipped, and with nothing \
             converted the call is refused in the words of the first. An SVG with content that has no editable form, and one the SVG reader does not read, refuse the whole call, and nothing changes; \
             break_master: true or false, optional (default false), true converts a shape made from a master and breaks its link to it; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes). \
             One undo step, Convert to Group. Answers {page, converted: [{picture, group, shapes}], skipped: [{id, says}], notes}",
            has_document,
            convert_to_group
        ),
    ]
}

/// Puts shapes into a group → `{page, group, added, ids}`: how many were added and their `ID`s, in drawing order.
fn add_to_group(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.add_to_group";
    let group = optional_whole(p, "group", ID)?.ok_or_else(|| bad(ID, "missing `group`, the id of the group"))?;
    let ids = required_ids(p, "ids", ID)?;
    let every: Vec<u32> = ids.iter().copied().chain([group]).collect();
    let page = target_page(s, p, &every, ID)?;
    // A group whose LockGroup is on, and a group inside one, take no member.
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let (free, passed) = draw::protect::split_ungroup(doc, page, &[group]).map_err(|problem| problem.into_engine(ID))?;
    if free.is_empty() && !passed.is_empty() {
        return Err(super::protect::refuse(ID, &passed, "changed"));
    }
    s.edit(ADD_TO_GROUP, |doc| {
        let added = draw::add_to_group(doc, page, group, &ids).map_err(|problem| problem.into_engine(ID))?;
        Ok(json!({ "page": page, "group": group, "added": added.len(), "ids": added }))
    })
}

/// Takes members out of their groups → `{page, removed, ids}`, with `locked` and `says` for the members a `LockGroup` kept.
fn remove_from_group(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.remove_from_group";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    // A member of a group whose LockGroup is on is passed over and listed, and a call of only such members is refused.
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let (ids, passed) = draw::protect::split_members(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
    if ids.is_empty() && !passed.is_empty() {
        return Err(super::protect::refuse(ID, &passed, "removed"));
    }
    let mut out = s.edit_if(REMOVE_FROM_GROUP, |doc| {
        let done = draw::remove_from_group(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
        let changed = !done.ids.is_empty();
        let mut out = json!({ "page": page, "removed": done.ids.len(), "ids": done.ids });
        // The groups that went with their last members.
        if !done.groups.is_empty()
            && let Some(map) = out.as_object_mut()
        {
            map.insert("deleted".to_owned(), json!(done.groups));
        }
        Ok((out, changed))
    })?;
    super::protect::note(&passed, "removed", &mut out);
    Ok(out)
}

/// Turns the SVG pictures among the shapes into groups of their shapes (`draw/convert_group.rs`) → `{page, converted: [{picture, group, shapes}], skipped:
/// [{id, says}], notes}`.
fn convert_to_group(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.convert_to_group";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let break_master = optional_bool(p, "break_master", ID)?.unwrap_or(false);
    let above = s.id_floor(page);
    let done = s.edit("Convert to Group", |doc| {
        draw::convert_group::convert_to_group(doc, page, &ids, above, break_master).map_err(|problem| problem.into_engine(ID))
    })?;
    s.note_id(page, done.highest);
    let converted: Vec<Value> = done.converted.iter().map(|c| json!({ "picture": c.picture, "group": c.group, "shapes": c.shapes })).collect();
    let skipped: Vec<Value> = done.skipped.iter().map(|(id, says)| json!({ "id": id, "says": says })).collect();
    Ok(json!({ "page": page, "converted": converted, "skipped": skipped, "notes": done.notes }))
}

/// The page the command works on: the one named, else the first page holding all `ids`.
fn target_page(s: &Session, p: &Value, ids: &[u32], cmd: &str) -> Result<u32> {
    let named = optional_whole(p, "page", cmd)?;
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    draw::page_holding(doc, named, ids).ok_or_else(|| bad(cmd, "the document has no pages"))
}

/// Makes a group of the shapes → `{page, id, members}`: the new group's `ID`, and how many shapes it holds.
fn group(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.group";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    // Members of a group whose LockGroup is on are not grouped apart: that would take them out of it. The call is refused whole, a group being one act.
    if let Some(doc) = s.document()
        && let Some(refusal) = draw::protect::grouping_refusal(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?
    {
        return Err(refusal.into_engine(ID));
    }
    // The `ID` is above every one the session has given on the page and the file it saved from holds (`Session::id_floor`).
    let above = s.id_floor(page);
    // A group made of one member taken out of its group is named as the reference application names it; a group of several is DiaCraft's "Group shapes".
    let made = s.edit_named(
        undo_label::GROUP_SHAPES,
        |doc| draw::group_shapes(doc, page, &ids, above).map(|made| (made, true)).map_err(|problem| problem.into_engine(ID)),
        |_, made| made.out_of_group.then_some(undo_label::GROUP),
    )?;
    s.note_id(page, made.id);
    Ok(json!({ "page": page, "id": made.id, "members": made.members }))
}

/// Takes the groups apart → `{page, ungrouped, ids}`: how many groups were taken apart, and the `ID`s of their members. When none was a group
/// the call is no undo step.
fn ungroup(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.ungroup";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    // A group whose LockGroup is on, and a group inside one, are not taken apart: passed over and listed, and a call of only such groups is refused.
    let (ids, passed) = {
        let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
        let (free, passed) = draw::protect::split_ungroup(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
        if free.is_empty() && !passed.is_empty() {
            return Err(super::protect::refuse(ID, &passed, "ungrouped"));
        }
        (free, passed)
    };
    // A shape whose only members are its data graphic's takes nothing apart, and still makes one undo step, named "Ungroup". One that holds members of its own besides them is
    // taken apart in a step of the same name; a call that names none with a data graphic makes the step "Ungroup shapes".
    let (takes_nothing_apart, label) = {
        let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
        let nothing = draw::ungroup_takes_nothing_apart(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
        let graphic = draw::ungroup_names_a_graphic(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
        (nothing, if graphic { undo_label::UNGROUP } else { undo_label::UNGROUP_SHAPES })
    };
    let take = |doc: &mut Document| -> Result<(Value, bool)> {
        let taken = draw::ungroup_shapes(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
        Ok((json!({ "page": page, "ungrouped": taken.groups, "ids": taken.members }), taken.groups > 0))
    };
    let mut out = if takes_nothing_apart { s.edit_always(label, |doc| take(doc).map(|(out, _)| out))? } else { s.edit_if(label, take)? };
    super::protect::note(&passed, "ungrouped", &mut out);
    Ok(out)
}
