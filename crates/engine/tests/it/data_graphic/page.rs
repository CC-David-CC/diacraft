//! A data graphic as the page holds it, in the reference application's saved form,
//! through `Session::execute` as the control channel, the CLI and MCP call the commands. A host written by a reference file is built in the test, since no file of the reference
//! application is used.

use std::sync::Arc;

use diacraft_doc::{Document, FormulaSlot, Master, RowKey, SectionKey, Shape, ShapeList, ShapeType};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::{doc, num, shape, user_of};
use crate::clip_shapes::{fragment_of, paste_from};
use crate::edit::drop_shape;
use crate::{blank_session, check_session, run, snapshot};

fn undo_steps(s: &Session) -> usize {
    snapshot(s).undo_steps
}

/// A square of 1 by 1 inch whose middle is at (`x`, 5), with Shape Data fields `(name, type, value)`, each named by its label.
fn square(s: &mut Session, x: f64, fields: &[(&str, &str, &str)]) -> u32 {
    let id = drop_shape(s, "rectangle", x, 5.0);
    run(s, "shape.resize", json!({"id": id, "x": x - 0.5, "y": 4.5, "width": 1.0, "height": 1.0}));
    let fields: Vec<Json> = fields.iter().map(|(name, kind, value)| json!({"label": name, "name": name, "type": kind, "value": value})).collect();
    run(s, "shapedata.define", json!({"id": id, "fields": fields}));
    id
}

fn alpha(s: &mut Session) -> u32 {
    square(s, 2.0, &[("Name", "string", "Alpha"), ("Progress", "number", "21"), ("Status", "string", "On")])
}

fn define(s: &mut Session, name: &str, items: Json) {
    run(s, "data_graphic.define", json!({"name": name, "items": items}));
}

fn give(s: &mut Session, name: &str, ids: &[u32]) -> Json {
    run(s, "data_graphic.apply", json!({"graphic": name, "ids": ids}))
}

fn text_item(field: &str) -> Json {
    json!({"type": "text", "field": field})
}

fn bar_item(field: &str) -> Json {
    json!({"type": "data_bar", "field": field})
}

/// The Name and Progress items, in the order they were made.
fn two_items() -> Json {
    json!([text_item("{Name}"), bar_item("{Progress}")])
}

/// The third item: Status as a Text callout with its own position, Left and Top.
fn three_items() -> Json {
    json!([text_item("{Name}"), bar_item("{Progress}"), {"type": "text", "field": "{Status}", "use_default_position": false, "horizontal": "left", "vertical": "top"}])
}

fn master<'d>(d: &'d Document, name: &str) -> &'d Master {
    let found: Vec<&Master> = d.masters.iter().map(|m| &**m).filter(|m| m.name_u.as_deref() == Some(name)).collect();
    assert_eq!(found.len(), 1, "one master called {name}");
    found[0]
}

fn master_id(s: &Session, name: &str) -> u32 {
    master(doc(s), name).id
}

/// The name of the master a shape is an instance of.
fn master_name_of(s: &Session, shape: &Shape) -> String {
    let id = shape.master.unwrap_or_else(|| panic!("shape {} is no instance of a master", shape.id));
    doc(s).master(id).and_then(|m| m.name_u.as_deref()).unwrap_or_else(|| panic!("master {id} has no name")).to_owned()
}

/// The members of shape `host` that draw its data graphic, in the order the host holds them: its members that say `visDGCalloutItem`.
fn members(s: &Session, host: u32) -> Vec<Shape> {
    shape(s, host).children.iter().filter(|c| user_of(c, "visDGCalloutItem").is_some()).map(|c| (**c).clone()).collect()
}

fn member_ids(s: &Session, host: u32) -> Vec<u32> {
    members(s, host).iter().map(|m| m.id).collect()
}

fn cell_text(shape: &Shape, section: &str, row: &str, cell: &str) -> Option<String> {
    shape.sheet.section(&SectionKey::new(section, None))?.row(&RowKey::name(row))?.cells.get(cell)?.value.as_ref().map(|v| v.text().to_owned())
}

fn formula_text(shape: &Shape, section: &str, row: &str, cell: &str) -> String {
    let cell = shape.sheet.section(&SectionKey::new(section, None)).and_then(|s| s.row(&RowKey::name(row))).and_then(|r| r.cells.get(cell));
    match cell.map(|c| &c.formula) {
        Some(FormulaSlot::Local(f)) => f.source.to_string(),
        _ => String::new(),
    }
}

/// The `SortKey` of the value a member shows: the label of its field.
fn field_of(member: &Shape) -> String {
    cell_text(member, "Property", "msvCalloutField", "SortKey").unwrap_or_default()
}

/// A point written `PNT(x,y)`.
fn point(text: &str) -> (f64, f64) {
    let inner = text.trim().strip_prefix("PNT(").and_then(|t| t.strip_suffix(')')).unwrap_or_else(|| panic!("{text} is no point"));
    let (x, y) = inner.split_once(',').unwrap_or_else(|| panic!("{text} is no point"));
    (x.trim().parse().unwrap(), y.trim().parse().unwrap())
}

/// The row of the page layer called `name`, as `layer.list` gives it.
fn layer_row(s: &mut Session, name: &str) -> Json {
    let listed = run(s, "layer.list", json!({}));
    let found: Vec<Json> = listed["layers"].as_array().unwrap().iter().filter(|l| l["name"] == name).cloned().collect();
    assert_eq!(found.len(), 1, "one layer called {name}: {listed}");
    found.into_iter().next().unwrap()
}

/// A shape and every shape inside it, a deleted-member marker apart.
fn every(shape: &Shape) -> Vec<&Shape> {
    let mut out = vec![shape];
    for child in shape.children.iter().filter(|c| !c.del) {
        out.extend(every(child));
    }
    out
}

fn layer_list(shape: &Shape) -> Option<String> {
    shape.sheet.cell("LayerMember").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

/// Changes the shape `host` of page 1 in the document itself, as one step: how a test writes what a file would hold.
fn edit_host(s: &mut Session, host: u32, change: impl FnOnce(&mut Shape)) {
    s.edit("Test edit", |doc| {
        let at_page = doc.pages.iter().position(|p| p.id == 1).unwrap();
        let page = Arc::make_mut(doc.pages.get_mut(at_page).unwrap());
        let at = page.shapes.iter().position(|x| x.id == host).unwrap();
        change(Arc::make_mut(page.shapes.get_mut(at).unwrap()));
        Ok(())
    })
    .unwrap();
}

// ----: the host and its members ------------------------------------------------------------------------------------------

/// The drawing: the square with Name Alpha and Progress 21, given the two items. → the session and the square.
pub(super) fn vector() -> (Session, u32) {
    let mut s = blank_session();
    let a = alpha(&mut s);
    define(&mut s, "Data Graphic", two_items());
    give(&mut s, "Data Graphic", &[a]);
    (s, a)
}

#[test]
fn a_host_names_its_definition_by_use_and_says_the_default_position() {
    let (s, a) = vector();
    let host = shape(&s, a);
    assert_eq!(host.kind, ShapeType::Group, "the square keeps its ID and is a group");
    let unique = master(doc(&s), "Data Graphic").unique_id.as_deref().unwrap().to_ascii_uppercase();
    assert_eq!(formula_text(&host, "User", "visDGDisplayFormat", "Value").to_ascii_uppercase(), format!("USE({unique})"));
    assert_eq!(user_of(&host, "visDGDisplayFormat").as_deref(), Some("254"));
    assert_eq!(point(&user_of(&host, "visDGDefaultPos").unwrap()), (6.0, 3.0));
    assert_eq!(layer_list(&host), None, "the host is on no layer");
    assert_eq!(user_of(&host, "DiaCraftDataGraphicName"), None);
    check_session(&s).unwrap();
}

/// A member: an instance of its style's master, named as it, at the default position, with no row that says which item it is.
fn check_member(s: &Session, member: &Shape, style: &str) {
    assert_eq!(member.kind, ShapeType::Group, "{style}");
    assert_eq!(member.master, Some(master_id(s, style)), "{style}");
    assert_eq!(member.name_u.as_deref(), Some(style), "{style}");
    assert_eq!(point(&user_of(member, "visDGDefaultPos").unwrap()), (5.0, 2.0), "{style}: the default, each less one");
    assert_eq!(user_of(member, "visDGCalloutItem").as_deref(), Some("0"), "{style}");
    for row in ["visDGItemID", "visDGStackHeight", "DiaCraftDataGraphicItem", "DiaCraftDataGraphicPlace"] {
        assert_eq!(user_of(member, row), None, "{style}: {row}");
    }
}

/// Each shape inside a member stands for a shape of its style's master.
fn check_parts(s: &Session, member: &Shape, style: &str) {
    let top = master(doc(s), style).shapes.get(0).unwrap();
    assert!(member.children.iter().any(|c| !c.del), "{style}: the member holds its drawing");
    for part in member.children.iter().filter(|c| !c.del) {
        let stands_for = part.master_shape.unwrap_or_else(|| panic!("{style}: shape {} has no MasterShape", part.id));
        assert!(top.children.iter().any(|m| m.id == stands_for), "{style}: shape {} stands for no shape of the master", part.id);
    }
}

#[test]
fn the_members_are_instances_of_the_style_masters_the_last_item_first() {
    let (s, a) = vector();
    let drawn = members(&s, a);
    assert_eq!(drawn.len(), 2);
    for (member, style) in drawn.iter().zip(["Progress bar", "Text callout"]) {
        check_member(&s, member, style);
        check_parts(&s, member, style);
    }
    assert_eq!((field_of(&drawn[0]), field_of(&drawn[1])), ("Progress".to_owned(), "Name".to_owned()));
    assert_eq!(cell_text(&drawn[0], "Property", "msvCalloutField", "Value").as_deref(), Some("21"));
    assert_eq!(cell_text(&drawn[1], "Property", "msvCalloutField", "Value").as_deref(), Some("Alpha"));
    check_session(&s).unwrap();
}

#[test]
fn every_member_and_every_shape_inside_it_is_on_the_data_graphic_layer() {
    let (mut s, a) = vector();
    let layer = layer_row(&mut s, "Data Graphic");
    assert_eq!((layer["visible"].as_bool(), layer["print"].as_bool()), (Some(true), Some(true)));
    let ix = layer["id"].to_string();
    let drawn = members(&s, a);
    let inside: Vec<&Shape> = drawn.iter().flat_map(every).collect();
    assert!(inside.len() > drawn.len());
    for sh in inside {
        assert_eq!(layer_list(sh).as_deref(), Some(ix.as_str()), "shape {}", sh.id);
    }
}

#[test]
fn the_items_are_drawn_over_the_shape_after_a_redraw_and_after_another_graphic() {
    let mut s = blank_session();
    let a = alpha(&mut s);
    define(&mut s, "Data Graphic", two_items());
    give(&mut s, "Data Graphic", &[a]);
    assert_eq!(num(&s, a, "DisplayMode"), 1.0);
    move_the_default(&mut s);
    assert_eq!(num(&s, a, "DisplayMode"), 1.0, "after a redraw");
    define(&mut s, "Other", json!([bar_item("{Progress}")]));
    give(&mut s, "Other", &[a]);
    assert_eq!(num(&s, a, "DisplayMode"), 1.0, "after another graphic");
}

// ----: the tie is the order, and a move keeps every ID --------------------------------------------------------------------

/// The drawing: the square given the three items. → the session and the square.
fn three() -> (Session, u32) {
    let mut s = blank_session();
    let a = alpha(&mut s);
    define(&mut s, "Data Graphic", three_items());
    give(&mut s, "Data Graphic", &[a]);
    (s, a)
}

#[test]
fn the_members_stand_in_the_reverse_of_the_list_and_only_the_default_ones_say_a_position() {
    let (s, a) = three();
    let drawn = members(&s, a);
    assert_eq!(drawn.iter().map(field_of).collect::<Vec<_>>(), ["Status", "Progress", "Name"]);
    assert_eq!(drawn.iter().map(|m| master_name_of(&s, m)).collect::<Vec<_>>(), ["Text callout", "Progress bar", "Text callout"]);
    assert_eq!(drawn.iter().map(|m| m.name_u.as_deref()).collect::<Vec<_>>(), [Some("Text callout"), Some("Progress bar"), None]);
    for member in &drawn {
        assert_eq!(user_of(member, "visDGCalloutItem").as_deref(), Some("0"));
        for row in ["visDGItemID", "DiaCraftDataGraphicItem", "DiaCraftDataGraphicPlace"] {
            assert_eq!(user_of(member, row), None, "{row}");
        }
    }
    assert_eq!(user_of(&drawn[0], "visDGDefaultPos"), None, "Status has its own position");
    for member in &drawn[1..] {
        assert_eq!(point(&user_of(member, "visDGDefaultPos").unwrap()), (5.0, 2.0));
    }
}

#[test]
fn a_move_in_the_list_reorders_the_same_members_as_one_step() {
    let (mut s, a) = three();
    let ids = member_ids(&s, a);
    let steps = undo_steps(&s);
    run(&mut s, "data_graphic.item_move", json!({"name": "Data Graphic", "index": 3, "to": 2}));
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert_eq!(member_ids(&s, a), [ids[1], ids[0], ids[2]], "Progress, Status, Name: the same three shapes");
    assert_eq!(members(&s, a).iter().map(field_of).collect::<Vec<_>>(), ["Progress", "Status", "Name"]);
    check_session(&s).unwrap();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(member_ids(&s, a), ids);
}

// ----: a host written in the reference's form ----------------------------------------------------------------------

/// A host as a reference file writes it: two sub-shapes of its own, then the three members, with no item rows.
fn in_the_references_form(s: &mut Session) -> (u32, Vec<u32>) {
    let a = alpha(s);
    define(s, "Data Graphic", three_items());
    give(s, "Data Graphic", &[a]);
    let ids = member_ids(s, a);
    edit_host(s, a, |host| {
        for (at, id) in [901_u32, 902].into_iter().enumerate() {
            host.insert_member(at, Arc::new(Shape::new(id))).unwrap();
        }
    });
    (a, ids)
}

fn all_children(s: &Session, host: u32) -> Vec<u32> {
    shape(s, host).children.iter().filter(|c| !c.del).map(|c| c.id).collect()
}

fn move_the_default(s: &mut Session) {
    run(s, "data_graphic.edit", json!({"name": "Data Graphic", "default_position": {"horizontal": "far_left"}}));
}

#[test]
fn a_redraw_ties_the_members_by_order_and_keeps_their_ids_beside_the_hosts_own_shapes() {
    let mut s = blank_session();
    let (a, ids) = in_the_references_form(&mut s);
    move_the_default(&mut s);
    assert_eq!(all_children(&s, a), [901, 902, ids[0], ids[1], ids[2]], "the host's own shapes first, the members as they were");
    check_session(&s).unwrap();
}

#[test]
fn a_member_of_the_wrong_master_is_replaced_and_the_others_keep_their_ids() {
    let mut s = blank_session();
    let (a, ids) = in_the_references_form(&mut s);
    let wrong = master_id(&s, "Text callout");
    edit_host(&mut s, a, |host| host.edit_members(|list| Arc::make_mut(list.get_mut(3).unwrap()).master = Some(wrong)));
    move_the_default(&mut s);
    let now = member_ids(&s, a);
    assert_eq!(now.len(), 3);
    assert_eq!((now[0], now[2]), (ids[0], ids[2]), "the others keep their IDs");
    assert!(!ids.contains(&now[1]), "a new instance has a new ID");
    assert_eq!(master_name_of(&s, &members(&s, a)[1]), "Progress bar");
    check_session(&s).unwrap();
}

#[test]
fn a_member_too_many_is_taken_out() {
    let mut s = blank_session();
    let (a, ids) = in_the_references_form(&mut s);
    let mut extra = members(&s, a)[2].clone();
    extra.id = 950;
    extra.edit_members(|list| *list = ShapeList::new());
    edit_host(&mut s, a, |host| host.push_member(Arc::new(extra)));
    assert_eq!(member_ids(&s, a).len(), 4);
    move_the_default(&mut s);
    assert_eq!(member_ids(&s, a), ids, "the extra one went");
    check_session(&s).unwrap();
}

// ----: where a member that was moved stays ---------------------------------------------------------------------------------

#[test]
fn a_member_moved_by_hand_keeps_its_pins_when_the_default_position_changes() {
    let mut s = blank_session();
    let a = alpha(&mut s);
    define(&mut s, "Data Graphic", two_items());
    give(&mut s, "Data Graphic", &[a]);
    let moved = member_ids(&s, a)[0];
    run(&mut s, "shape.move", json!({"ids": [moved], "dx": 0.5, "dy": 0.75}));
    let pins = (num(&s, moved, "PinX"), num(&s, moved, "PinY"));
    move_the_default(&mut s);
    assert_eq!(member_ids(&s, a)[0], moved);
    assert_eq!((num(&s, moved, "PinX"), num(&s, moved, "PinY")), pins);
    check_session(&s).unwrap();
}

#[test]
fn a_member_whose_pins_follow_the_shape_in_another_form_keeps_them_until_its_position_changes() {
    let mut s = blank_session();
    let a = square(&mut s, 3.0, &[("Progress", "number", "21")]);
    define(&mut s, "Data Graphic", json!([bar_item("{Progress}")]));
    give(&mut s, "Data Graphic", &[a]);
    let member = member_ids(&s, a)[0];
    let (x, y) = (format!("Sheet.{a}!Width*1.5"), format!("Sheet.{a}!Height*0.25"));
    run(&mut s, "sheet.set_cell", json!({"id": member, "cell": "PinX", "formula": x}));
    run(&mut s, "sheet.set_cell", json!({"id": member, "cell": "PinY", "formula": y}));
    let kept = |s: &Session| (pin_formula_in(s, a, member, "PinX"), pin_formula_in(s, a, member, "PinY"));
    let theirs = (x.clone(), y.clone());

    run(&mut s, "shapedata.set", json!({"id": a, "row": "Progress", "value": "70"}));
    assert_eq!(kept(&s), theirs, "a value change leaves the pins");
    run(&mut s, "data_graphic.edit", json!({"name": "Data Graphic", "hides_text": true}));
    assert_eq!(member_ids(&s, a), [member], "a redraw that changes no position keeps the member");
    assert_eq!(kept(&s), theirs, "and its pins");

    move_the_default(&mut s);
    let ours = pin_formula_in(&s, a, member, "PinX");
    assert!(ours.starts_with(&format!("Sheet.{a}!Width*")) && ours.contains("+Width*"), "drawn in DiaCraft's form: {ours}");
    assert_ne!(pin_formula_in(&s, a, member, "PinY"), theirs.1);
    check_session(&s).unwrap();
}

/// The formula of a cell of the member `member` of the host `host`, with no space.
fn pin_formula_in(s: &Session, host: u32, member: u32, name: &str) -> String {
    let drawn = shape(s, host).children.iter().find(|c| c.id == member).cloned().unwrap_or_else(|| panic!("no member {member}"));
    match drawn.sheet.cell(name).map(|c| &c.formula) {
        Some(FormulaSlot::Local(f)) => f.source.chars().filter(|c| !c.is_whitespace()).collect(),
        _ => String::new(),
    }
}

// ---- a redraw after a change ----------------------------------------------------------------------------------------------------

#[test]
fn a_style_change_replaces_the_member_and_a_value_change_keeps_it() {
    let mut s = blank_session();
    let a = alpha(&mut s);
    define(&mut s, "Data Graphic", json!([text_item("{Name}")]));
    give(&mut s, "Data Graphic", &[a]);
    let first = member_ids(&s, a)[0];

    run(&mut s, "shapedata.set", json!({"id": a, "row": "Name", "value": "Beta"}));
    assert_eq!(member_ids(&s, a), [first], "a value change keeps the member");
    assert_eq!(cell_text(&members(&s, a)[0], "Property", "msvCalloutField", "Value").as_deref(), Some("Beta"));

    run(&mut s, "data_graphic.item", json!({"name": "Data Graphic", "index": 1, "item": {"type": "text", "field": "{Name}", "style": "Sail Tag"}}));
    let now = members(&s, a);
    assert_eq!(now.len(), 1);
    assert_ne!(now[0].id, first, "a style change makes a new member");
    assert_eq!(now[0].master, Some(master_id(&s, "Sail Tag")));
    check_session(&s).unwrap();
}

#[test]
fn a_details_change_is_held_on_the_member_only_where_it_differs_from_the_style() {
    let mut s = blank_session();
    let a = alpha(&mut s);
    define(&mut s, "Data Graphic", json!([{"type": "text", "field": "{Name}", "details": {"Border Type": "Outline"}}]));
    give(&mut s, "Data Graphic", &[a]);
    let member = &members(&s, a)[0];
    assert_eq!(cell_text(member, "Property", "msvCalloutPropBorder", "Value").as_deref(), Some("Outline"));
    assert_eq!(cell_text(member, "Property", "msvCalloutPropFill", "Value"), None, "the style's own value is inherited");
    check_session(&s).unwrap();
}

// ---- the border ----------------------------------------------------------------------------------------------------------------

#[test]
fn show_border_gives_each_host_an_instance_of_one_border_rectangle_first() {
    let mut s = blank_session();
    let a = square(&mut s, 2.0, &[("Progress", "number", "21")]);
    let b = square(&mut s, 6.0, &[("Progress", "number", "40")]);
    run(&mut s, "data_graphic.define", json!({"name": "Data Graphic", "show_border": true, "items": [bar_item("{Progress}")]}));
    give(&mut s, "Data Graphic", &[a, b]);
    let border = master_id(&s, "Border rectangle");
    assert_eq!(master(doc(&s), "Border rectangle").raw.get("MasterType"), Some("2"));
    for host in [a, b] {
        let drawn = members(&s, host);
        assert_eq!(drawn.len(), 2, "the border and the bar");
        assert_eq!(drawn[0].master, Some(border), "the border first");
        assert_eq!(point(&user_of(&drawn[0], "visDGDefaultPos").unwrap()), (5.0, 2.0));
        assert_eq!(user_of(&drawn[0], "visDGCalloutItem").as_deref(), Some("0"));
    }
    run(&mut s, "data_graphic.edit", json!({"name": "Data Graphic", "show_border": false}));
    assert_eq!(members(&s, a).len(), 1);
    check_session(&s).unwrap();
}

// ----: a host that names no definition ------------------------------------------------------------------------------------

fn listed(s: &mut Session) -> Json {
    run(s, "data_graphic.list", json!({"page": 1}))["shapes"].clone()
}

#[test]
fn a_host_that_names_no_master_is_listed_with_no_definition_and_a_graphic_replaces_it() {
    let mut s = blank_session();
    let a = alpha(&mut s);
    define(&mut s, "Data Graphic", two_items());
    give(&mut s, "Data Graphic", &[a]);
    let drawn = member_ids(&s, a);
    let name_it = |s: &mut Session, formula: String| {
        run(s, "sheet.set_cell", json!({"id": a, "cell": "User.visDGDisplayFormat", "formula": formula}));
    };

    name_it(&mut s, "USE({00000000-0000-0000-0000-000000000000})".to_owned());
    assert_eq!(listed(&mut s), json!([{"shape": a, "definition": null, "items": []}]));
    assert_eq!(member_ids(&s, a), drawn, "drawn as it is");
    run(&mut s, "data_graphic.edit", json!({"name": "Data Graphic", "default_position": {"horizontal": "far_left"}}));
    assert_eq!(member_ids(&s, a), drawn, "a change of a definition does not reach it");

    // The ID in lower case, and the master's name in quotes, name the same definition.
    let unique = master(doc(&s), "Data Graphic").unique_id.as_deref().unwrap().to_ascii_lowercase();
    let items = json!([{"type": "text", "field": "{Name}"}, {"type": "data_bar", "field": "{Progress}"}]);
    for formula in [format!("USE({unique})"), "USE(\"data graphic\")".to_owned()] {
        name_it(&mut s, formula.clone());
        assert_eq!(listed(&mut s), json!([{"shape": a, "definition": "Data Graphic", "items": items}]), "{formula}");
    }

    name_it(&mut s, "USE({00000000-0000-0000-0000-000000000000})".to_owned());
    define(&mut s, "Other", json!([bar_item("{Progress}")]));
    give(&mut s, "Other", &[a]);
    assert_eq!(listed(&mut s), json!([{"shape": a, "definition": "Other", "items": [{"type": "data_bar", "field": "{Progress}"}]}]));
    assert_eq!(members(&s, a).len(), 1);
    check_session(&s).unwrap();
}

// ---- a copy takes what it names --------------------------------------------------------------------------------------------------

#[test]
fn a_pasted_host_brings_its_definition_and_the_masters_of_its_styles() {
    let mut source = blank_session();
    let a = alpha(&mut source);
    run(&mut source, "data_graphic.define", json!({"name": "Data Graphic", "show_border": true, "items": two_items()}));
    give(&mut source, "Data Graphic", &[a]);
    run(&mut source, "edit.copy", json!({"ids": [a]}));
    let fragment = fragment_of(&source);

    let mut dest = blank_session();
    let pasted = paste_from(&mut dest, &fragment)["ids"][0].as_u64().and_then(|n| u32::try_from(n).ok()).unwrap();
    let drawn = members(&dest, pasted);
    assert_eq!(drawn.iter().map(|m| master_name_of(&dest, m)).collect::<Vec<_>>(), ["Border rectangle", "Progress bar", "Text callout"]);
    let unique = master(doc(&dest), "Data Graphic").unique_id.as_deref().unwrap().to_ascii_uppercase();
    assert_eq!(formula_text(&shape(&dest, pasted), "User", "visDGDisplayFormat", "Value").to_ascii_uppercase(), format!("USE({unique})"));
    assert_eq!(listed(&mut dest)[0]["definition"], "Data Graphic");
    run(&mut dest, "data_graphic.item_delete", json!({"name": "Data Graphic", "index": 1}));
    assert_eq!(members(&dest, pasted).len(), 2, "an edit here draws the pasted shape");
    check_session(&dest).unwrap();
}

// ---- only a data graphic's shapes are its parts ------------------------------------------------------------------------------------

#[test]
fn an_icon_dropped_from_the_icon_sets_stencil_is_no_part_of_a_data_graphic() {
    let mut s = blank_session();
    let icon = drop_shape(&mut s, "icon-sets.colored-shapes", 3.0, 3.0);
    let other = drop_shape(&mut s, "rectangle", 5.0, 3.0);
    let group = run(&mut s, "shape.group", json!({"ids": [icon, other]}))["id"].as_u64().and_then(|n| u32::try_from(n).ok()).unwrap();
    assert_eq!(listed(&mut s), json!([]));
    run(&mut s, "shape.ungroup", json!({"ids": [group]}));
    check_session(&s).unwrap();
}
