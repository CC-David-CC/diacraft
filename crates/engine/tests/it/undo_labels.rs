//! What each step of the undo history is called: the reference's names, chosen by what the edit did, where the census has read them, and DiaCraft's own for
//! the gestures it has not read yet. The names are asked of the history, as the window's Undo and Redo buttons ask them, and of `edit.undo` and `edit.redo`, as a program does.

use diacraft_doc::{Cell, CellAddr, Owner, SheetRef, Value};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::edit::{doc, drop_shape, id_of};
use crate::native_common::Dir;
use crate::swimlane::codes;
use crate::{blank_session, check_session, run};

fn mm(v: f64) -> f64 {
    v / 25.4
}

/// The name of the step undo would take back.
fn last(s: &Session) -> &str {
    s.history().and_then(|h| h.next_undo_label()).expect("an undo step")
}

fn steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// The census's Class: 65 x 26.7785 mm, its left edge at 92.5 mm and its bottom edge at 133.2215 mm.
const LEFT: f64 = 92.5;
const BOTTOM: f64 = 133.2215;
const WIDE: f64 = 65.0;
const TALL: f64 = 26.7785;
const MID_X: f64 = LEFT + WIDE / 2.0;
const MID_Y: f64 = BOTTOM + TALL / 2.0;

/// Drops the master with its middle at `(x, y)` millimetres.
fn dropped_mm(s: &mut Session, master: &str, (x, y): (f64, f64)) -> u32 {
    drop_shape(s, master, mm(x), mm(y))
}

/// A metric drawing of the UML Class template (an A4 landscape page, 1:1) with the census's Class on it.
fn class_page() -> (Session, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "uml_class", "units": "metric"}));
    let class = dropped_mm(&mut s, "uml-class.class", (MID_X, MID_Y));
    (s, class)
}

/// The items the Class names under code 2, in order.
fn items(s: &Session, class: u32) -> Vec<u32> {
    codes(doc(s), class).get(&2).cloned().unwrap_or_default()
}

/// The middle of the shape's box, in millimetres.
fn middle_mm(s: &Session, id: u32) -> (f64, f64) {
    let b = crate::container::boxed(doc(s), id);
    ((b.0 + b.2) / 2.0 * 25.4, (b.1 + b.3) / 2.0 * 25.4)
}

/// The params of the `shape.move` that takes the middle of `id` to `(x, y)` millimetres.
fn to_mm(s: &Session, id: u32, (x, y): (f64, f64)) -> Json {
    let now = middle_mm(s, id);
    json!({"ids": [id], "dx": mm(x - now.0), "dy": mm(y - now.1)})
}

fn undo(s: &mut Session) -> String {
    run(s, "edit.undo", json!({}))["label"].as_str().expect("a label").to_owned()
}

fn redo(s: &mut Session) -> String {
    run(s, "edit.redo", json!({}))["label"].as_str().expect("a label").to_owned()
}

// ----: an AutoConnect with a master is a drop ---------------------------------------------------------------------------------------------

/// The shapes on page 1, connectors included.
fn shapes_on_page(s: &Session) -> usize {
    doc(s).page(1).unwrap().shapes.len()
}

#[test]
fn an_autoconnect_with_a_master_is_drop_on_page_and_one_undo_takes_the_shape_and_its_connector() {
    // The census's four tiles are three page-sized masters and the Projection symbol; a Basic Shapes Rectangle and a classifier stand for every other master.
    for master in ["title-blocks.frame", "title-blocks.zones-4", "title-blocks.projection-symbol", "rectangle", "uml-class.class"] {
        let mut s = blank_session();
        let source = drop_shape(&mut s, "rectangle", 2.0, 4.0);
        let before = (shapes_on_page(&s), steps(&s));
        let out = run(&mut s, "connector.autoconnect", json!({"from": source, "direction": "right", "master": master}));
        assert!(out["connector"].as_u64().is_some(), "{master}: joined: {out}");
        assert_eq!(last(&s), "Drop On Page", "{master}");
        assert_eq!(steps(&s), before.1 + 1, "{master}: one step");
        assert_eq!(undo(&mut s), "Drop On Page", "{master}: edit.undo answers the same name");
        assert_eq!(shapes_on_page(&s), before.0, "{master}: the shape and its connector go in one undo");
        assert_eq!(redo(&mut s), "Drop On Page", "{master}");
        check_session(&s).unwrap();
    }
}

#[test]
fn an_autoconnect_with_a_stencil_files_master_is_drop_on_page() {
    let (mut s, _dir) = crate::stencil_open::with_stencil();
    let source = drop_shape(&mut s, "rectangle", 2.0, 4.0);
    run(&mut s, "connector.autoconnect", json!({"from": source, "direction": "right", "stencil": "file-1", "master": "Process"}));
    assert_eq!(last(&s), "Drop On Page");
}

#[test]
fn an_autoconnect_with_no_master_keeps_autoconnect() {
    // A click that finds no neighbour copies the shape, one that finds one joins it, a drag joins the shape it names, and a call with none of these copies: none is a drop of a master,
    // and the census has read none.
    let mut s = blank_session();
    let source = drop_shape(&mut s, "rectangle", 2.0, 4.0);
    run(&mut s, "connector.autoconnect", json!({"from": source, "direction": "up"}));
    assert_eq!(last(&s), "AutoConnect", "a copy");
    run(&mut s, "connector.autoconnect", json!({"from": source, "direction": "right", "existing": true}));
    assert_eq!(last(&s), "AutoConnect", "a click with no neighbour copies");
    let beside = drop_shape(&mut s, "rectangle", 2.0, 1.0);
    run(&mut s, "connector.autoconnect", json!({"from": source, "direction": "down", "existing": true}));
    assert_eq!(last(&s), "AutoConnect", "a click joins the neighbour");
    run(&mut s, "connector.autoconnect", json!({"from": beside, "direction": "left", "to": source}));
    assert_eq!(last(&s), "AutoConnect", "a drag onto a shape");
    check_session(&s).unwrap();
}

// ----: a drop, by whether it joins ----------------------------------------------------------------------------------------------------------------------

#[test]
fn a_member_dropped_so_that_it_joins_is_insert_into_list_and_one_that_stays_free_is_drop_on_page() {
    let (mut s, class) = class_page();
    let was = items(&s, class);
    // 2 mm below the bottom edge, under its middle: it joins.
    let joined = dropped_mm(&mut s, "uml-class.member", (MID_X, BOTTOM - 2.0));
    assert!(items(&s, class).contains(&joined), "the fixture: it joins");
    assert_eq!(last(&s), "Insert into List");
    assert_eq!(undo(&mut s), "Insert into List", "edit.undo answers the same name");
    assert_eq!(items(&s, class), was);
    assert_eq!(redo(&mut s), "Insert into List");
    undo(&mut s);
    // 2 mm left of the left edge at mid-height: it stays free.
    let free = dropped_mm(&mut s, "uml-class.member", (LEFT - 2.0, MID_Y));
    assert!(!items(&s, class).contains(&free), "the fixture: it stays free");
    assert_eq!(last(&s), "Drop On Page");
    // A Separator joins as a Member does.
    let sep = dropped_mm(&mut s, "uml-class.separator", (MID_X, BOTTOM + 0.5));
    assert!(items(&s, class).contains(&sep));
    assert_eq!(last(&s), "Insert into List");
    // A Rectangle dropped anywhere, over the Class too: it joins nothing.
    drop_shape(&mut s, "rectangle", mm(30.0), mm(30.0));
    assert_eq!(last(&s), "Drop On Page");
    dropped_mm(&mut s, "rectangle", (MID_X, MID_Y));
    assert_eq!(last(&s), "Drop On Page");
    check_session(&s).unwrap();
}

#[test]
fn a_class_dropped_is_drop_on_page_though_the_items_it_makes_join_it() {
    let (s, class) = class_page();
    assert!(!items(&s, class).is_empty(), "the fixture: the drop made its items");
    assert_eq!(last(&s), "Drop On Page");
}

#[test]
fn a_drop_of_a_stencil_files_master_and_of_a_built_group_is_drop_on_page() {
    let (mut s, _dir) = crate::stencil_open::with_stencil();
    run(&mut s, "shape.drop", json!({"master": "Process", "stencil": "file-1", "page": 1, "x": 3.0, "y": 3.0}));
    assert_eq!(last(&s), "Drop On Page", "the stencil file's master");
    run(&mut s, "shape.drop", json!({"master": "garden-planning.planting-key", "page": 1, "x": 3.0, "y": 6.0}));
    assert_eq!(last(&s), "Drop On Page", "the group a rule builds");
}

#[test]
fn a_shape_dropped_or_moved_into_a_container_keeps_the_commands_name() {
    // A container is no classifier's list.
    let mut s = blank_session();
    let container = id_of(&run(&mut s, "container.add", json!({"page": 1, "x": 5.0, "y": 5.0, "width": 4.0, "height": 3.0})));
    let inside = drop_shape(&mut s, "rectangle", 5.0, 5.0);
    assert_eq!(crate::container::members(&mut s, container), [inside], "the fixture: it joins the container");
    assert_eq!(last(&s), "Drop On Page");
    let out = drop_shape(&mut s, "rectangle", 9.0, 2.0);
    run(&mut s, "shape.move", json!({"ids": [out], "dx": -4.0, "dy": 3.0}));
    assert!(crate::container::members(&mut s, container).contains(&out), "the fixture: moved in");
    assert_eq!(last(&s), "Move Object");
}

// ----: a drag, by what it joined or left -----------------------------------------------------------------------------------------------------------------

#[test]
fn a_move_is_insert_into_list_remove_from_list_or_move_object_by_its_result() {
    let (mut s, class) = class_page();
    let free = dropped_mm(&mut s, "uml-class.member", (211.0, 150.0));
    let first = items(&s, class)[0];
    // Into the band 6 mm below the bottom edge: it joins.
    let params = to_mm(&s, free, (MID_X, BOTTOM - 6.0));
    run(&mut s, "shape.move", params);
    assert!(items(&s, class).contains(&free));
    assert_eq!(last(&s), "Insert into List");
    assert_eq!(undo(&mut s), "Insert into List");
    // The first item onto empty paper: it leaves.
    let params = to_mm(&s, first, (211.0, 40.0));
    run(&mut s, "shape.move", params);
    assert!(!items(&s, class).contains(&first));
    assert_eq!(last(&s), "Remove from List");
    undo(&mut s);
    // The Class by its header, 30 mm right: nothing joins or leaves.
    run(&mut s, "shape.move", json!({"ids": [class], "dx": mm(30.0), "dy": 0.0}));
    assert_eq!(last(&s), "Move Object");
    undo(&mut s);
    // An item moved inside its own list (a reorder) is the third case.
    let [a, _, c] = <[u32; 3]>::try_from(items(&s, class)).expect("three items");
    let params = to_mm(&s, a, (MID_X, middle_mm(&s, c).1 - 1.0));
    run(&mut s, "shape.move", params);
    assert!(items(&s, class).contains(&a), "the fixture: still in the list");
    assert_eq!(last(&s), "Move Object");
    check_session(&s).unwrap();
}

#[test]
fn an_item_moved_from_one_class_to_another_is_insert_into_list() {
    let (mut s, first_class) = class_page();
    let other = dropped_mm(&mut s, "uml-class.class", (MID_X + 120.0, MID_Y));
    let item = items(&s, first_class)[0];
    let other_bottom = crate::container::boxed(doc(&s), other).1 * 25.4;
    let params = to_mm(&s, item, (MID_X + 120.0, other_bottom - 2.0));
    run(&mut s, "shape.move", params);
    assert!(items(&s, other).contains(&item) && !items(&s, first_class).contains(&item), "the fixture: it changed lists");
    assert_eq!(last(&s), "Insert into List");
}

#[test]
fn a_move_of_several_shapes_keeps_move_shapes_unless_a_list_changes() {
    // A drag, or an arrow key, on several shapes is not read yet. A list that changes names the step all the same.
    let (mut s, class) = class_page();
    let a = drop_shape(&mut s, "rectangle", mm(30.0), mm(30.0));
    let b = drop_shape(&mut s, "rectangle", mm(80.0), mm(30.0));
    run(&mut s, "shape.move", json!({"ids": [a, b], "dx": mm(1.0), "dy": 0.0}));
    assert_eq!(last(&s), "Move shapes");
    run(&mut s, "shape.move", json!({"ids": [a, b], "dx": mm(1.0), "dy": 0.0, "keys": true}));
    assert_eq!(last(&s), "Move shapes", "an arrow key on several");
    let free = dropped_mm(&mut s, "uml-class.member", (211.0, 150.0));
    let (x, y) = middle_mm(&s, free);
    run(&mut s, "shape.move", json!({"ids": [free, a], "dx": mm(MID_X - x), "dy": mm(BOTTOM - 6.0 - y)}));
    assert!(items(&s, class).contains(&free), "the fixture: one of the two joins");
    assert_eq!(last(&s), "Insert into List");
}

#[test]
fn an_arrow_key_is_move_objects_and_a_program_move_is_move_object() {
    // The window's arrow keys send `keys: true`.
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 0.1, "dy": 0.0, "keys": true}));
    assert_eq!(last(&s), "Move Objects");
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 0.1, "dy": 0.0}));
    assert_eq!(last(&s), "Move Object");
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 0.1, "dy": 0.0, "keys": false}));
    assert_eq!(last(&s), "Move Object");
    // A key that takes an item out of its list is named by the result, as a drag is.
    let (mut s, class) = class_page();
    let item = items(&s, class)[0];
    run(&mut s, "shape.move", json!({"ids": [item], "dx": mm(100.0), "dy": mm(-90.0), "keys": true}));
    assert_eq!(last(&s), "Remove from List");
}

#[test]
fn keys_is_a_boolean_or_left_out() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let refused = s.execute("shape.move", &json!({"ids": [a], "dx": 0.1, "dy": 0.0, "keys": "yes"}));
    assert!(refused.is_err(), "{refused:?}");
    assert_eq!(last(&s), "Drop On Page", "nothing changed");
}

#[test]
fn a_shape_tied_to_a_class_on_one_side_alone_is_in_no_list_until_it_joins() {
    // An item is tied both ways. A Member that names the Class while the Class names no such item is no item, so the move that makes it one is "Insert into List".
    let (mut s, class) = class_page();
    let free = dropped_mm(&mut s, "uml-class.member", (211.0, 150.0));
    // The half tie is a file's: no command writes it, so the test does.
    s.edit("test: a half tie", |d| {
        let at = SheetRef::Shape(d.find_shape(Owner::Page(1), free).unwrap());
        let formula = format!("SUM(DEPENDSON(5,Sheet.{class}!SheetRef()))");
        d.counted_mut(&at).unwrap().set_cell(&CellAddr::direct("Relationships"), Cell::with_formula(&formula, Some(Value::from_text("0")))).unwrap();
        Ok(())
    })
    .unwrap();
    assert!(!items(&s, class).contains(&free), "the fixture: the Class names no such item");
    let params = to_mm(&s, free, (MID_X, BOTTOM - 6.0));
    run(&mut s, "shape.move", params);
    assert!(items(&s, class).contains(&free), "the fixture: it joins");
    assert_eq!(last(&s), "Insert into List");
}

// ---- and the rule against renaming an older step ---------------------------------------------------------------------------------------------------------

#[test]
fn an_edit_that_changes_nothing_renames_no_older_step() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let was = steps(&s);
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 0.0, "dy": 0.0}));
    assert_eq!((steps(&s), last(&s)), (was, "Drop On Page"));
    run(&mut s, "shape.set_text", json!({"id": a, "text": ""}));
    assert_eq!((steps(&s), last(&s)), (was, "Drop On Page"));
}

// ----: the commands the census read ----------------------------------------------------------------------------------------------------------------------

#[test]
fn the_commands_of_a_selected_rectangle_take_the_references_names() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let b = drop_shape(&mut s, "rectangle", 3.2, 3.2);
    let name = |s: &mut Session, id: &str, params: Json| {
        run(s, id, params);
        last(s).to_owned()
    };
    assert_eq!(name(&mut s, "shape.order", json!({"ids": [a], "to": "front"})), "Bring to Front");
    assert_eq!(name(&mut s, "shape.order", json!({"ids": [a], "to": "back"})), "Send to Back");
    // Bring Forward and Send Backward keep theirs.
    assert_eq!(name(&mut s, "shape.order", json!({"ids": [a], "to": "forward"})), "Bring forward");
    assert_eq!(name(&mut s, "shape.order", json!({"ids": [a], "to": "backward"})), "Send backward");
    assert_eq!(name(&mut s, "shape.duplicate", json!({"ids": [a]})), "Duplicate");
    // A quarter turn, either way; any other angle, and a turn to an angle or about a point, keep today's name until a later change.
    assert_eq!(name(&mut s, "shape.rotate", json!({"ids": [a], "by": 90.0})), "Rotate Shape");
    assert_eq!(name(&mut s, "shape.rotate", json!({"ids": [a], "by": -90.0})), "Rotate Shape");
    assert_eq!(name(&mut s, "shape.rotate", json!({"ids": [a], "by": 45.0})), "Rotate shapes");
    assert_eq!(name(&mut s, "shape.rotate", json!({"ids": [a], "angle": 33.0})), "Rotate shapes");
    assert_eq!(
        name(&mut s, "shape.rotate", json!({"ids": [a, b], "by": 90.0, "about": {"x": 3.0, "y": 3.0}})),
        "Rotate shapes",
        "a handle of several shapes"
    );
    assert_eq!(name(&mut s, "shape.flip", json!({"ids": [a], "axis": "horizontal"})), "Flip Shape");
    assert_eq!(name(&mut s, "shape.flip", json!({"ids": [a], "axis": "vertical"})), "Flip Shape");
    assert_eq!(name(&mut s, "shape.change", json!({"ids": [a], "master": "ellipse"})), "Change Shape");
    assert_eq!(name(&mut s, "shape.set_text", json!({"id": b, "text": "a"})), "Set Text");
    check_session(&s).unwrap();
}

#[test]
fn a_resize_keeps_its_name_until_the_census_reads_it() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    run(&mut s, "shape.resize", json!({"id": a, "x": 2.0, "y": 2.0, "width": 2.0, "height": 1.0}));
    assert_eq!(last(&s), "Resize shape");
}

#[test]
fn a_control_handle_a_connector_leg_and_a_context_command_take_the_references_names() {
    let (mut s, class) = class_page();
    run(&mut s, "shape.move_control", json!({"id": class, "page": 1, "row": "Row_1", "dx": mm(20.0), "dy": 0.0}));
    assert_eq!(last(&s), "Modify Control");
    // Show Stereotype, from the Class's menu.
    run(&mut s, "shape.run_action", json!({"id": class, "page": 1, "row": "Row_2"}));
    assert_eq!(last(&s), "Shape Action");
    // A connector's middle leg dragged.
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 11, "height": 8.5}));
    for points in [[[2.65, 5.72], [3.75, 6.48]], [[7.15, 3.92], [8.25, 4.68]]] {
        run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": points}));
    }
    run(&mut s, "connector.add", json!({"from": {"id": 1, "point": 3}, "to": {"id": 2, "point": 1}}));
    run(&mut s, "connector.style", json!({"style": "right_angle", "ids": [3]}));
    run(&mut s, "connector.edit_path", json!({"id": 3, "leg": 1, "to": 6.0, "snap": false}));
    assert_eq!(last(&s), "Manual Edit");
    check_session(&s).unwrap();
}

#[test]
fn shape_data_comments_swimlanes_pictures_and_links_take_the_references_names() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    run(&mut s, "shapedata.define", json!({"id": a, "fields": [{"label": "Note", "type": "string", "value": "x"}]}));
    run(&mut s, "shapedata.set", json!({"id": a, "row": "Note", "value": "y"}));
    assert_eq!(last(&s), "Shape Data");
    let made = run(&mut s, "comment.add", json!({"page": 1, "id": a, "text": "first"}));
    assert_eq!(last(&s), "Modify Comment Text", "adding a comment with its text is one step");
    run(&mut s, "comment.edit", json!({"comment": made["comment"]["id"], "text": "second"}));
    assert_eq!(last(&s), "Modify Comment Text");
    run(&mut s, "hyperlink.add", json!({"ids": [a], "links": [{"address": "https://example.invalid/a"}]}));
    assert_eq!(last(&s), "Insert Hyperlinks");
    // A program's `hyperlink.set` is "Hyperlinks"; the dialog names its own step.
    run(&mut s, "hyperlink.set", json!({"id": a, "links": [{"address": "https://example.invalid/b"}]}));
    assert_eq!(last(&s), "Hyperlinks");
    run(&mut s, "hyperlink.set", json!({"id": a, "links": [], "label": "Insert Hyperlinks"}));
    assert_eq!(last(&s), "Insert Hyperlinks");
    // Format text keeps its name for a program; the Text dialog gives its own.
    run(&mut s, "text.format", json!({"ids": [a], "bold": true}));
    assert_eq!(last(&s), "Format text");
    run(&mut s, "text.format", json!({"ids": [a], "italic": true, "label": "Character Properties"}));
    assert_eq!(last(&s), "Character Properties");
    let bad = s.execute("text.format", &json!({"ids": [a], "italic": false, "label": "a\u{1}b"}));
    assert!(bad.is_err(), "a name that does not pass the rule for names: {bad:?}");
    assert_eq!(last(&s), "Character Properties", "and nothing changed");
    check_session(&s).unwrap();
}

#[test]
fn a_swimlane_or_a_pool_dropped_on_a_page_is_drop_on_page_and_one_dropped_on_a_lane_is_insert_swimlane() {
    // The first Swimlane, Swimlane (vertical) or BPMN Pool on a page with no lanes is the reference's "Drop On Page"; a Swimlane dropped on a lane is "Insert Swimlane".
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "xfunc.swimlane", "page": 1, "x": 5.0, "y": 6.0}));
    assert_eq!(last(&s), "Drop On Page", "the first Swimlane makes a whole flowchart");
    run(&mut s, "shape.drop", json!({"master": "xfunc.swimlane", "page": 1, "x": 5.0, "y": 6.0}));
    assert_eq!(last(&s), "Insert Swimlane", "dropped on a lane");
    run(&mut s, "swimlane.insert", json!({}));
    assert_eq!(last(&s), "Insert Swimlane");
    check_session(&s).unwrap();
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "xfunc.swimlane-vertical", "page": 1, "x": 5.0, "y": 6.0}));
    assert_eq!(last(&s), "Drop On Page", "the first Swimlane (vertical)");
    check_session(&s).unwrap();
    let mut s = blank_session();
    run(&mut s, "stencil.open", json!({"id": "bpmn"}));
    run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 5.0, "y": 6.0}));
    assert_eq!(last(&s), "Drop On Page", "the first BPMN Pool");
    check_session(&s).unwrap();
}

#[test]
fn the_org_chart_pictures_take_the_references_names() {
    let dir = Dir::new();
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, 4, 4);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&[180u8; 64]).unwrap();
    let file = dir.write("face.png", &out);
    let mut s = blank_session();
    let id = id_of(&run(&mut s, "shape.drop", json!({"master": "orgchart.manager", "page": 1, "x": 4.0, "y": 5.0})));
    run(&mut s, "orgchart.picture_set", json!({"id": id, "path": file}));
    assert_eq!(last(&s), "Insert Picture");
    run(&mut s, "orgchart.picture_hide", json!({"id": id}));
    assert_eq!(last(&s), "Hide Picture");
    run(&mut s, "orgchart.picture_hide", json!({"id": id, "hidden": false}));
    assert_eq!(last(&s), "Show Picture");
    run(&mut s, "orgchart.picture_delete", json!({"id": id}));
    assert_eq!(last(&s), "Delete Picture");
}

#[test]
fn a_paste_and_a_duplicate_that_join_a_list_keep_their_own_names() {
    // The copy joins and the step is still Paste or Duplicate. A paste joins by the box alone (census), so it is made inside the Class's box.
    let (mut s, class) = class_page();
    let first = items(&s, class)[0];
    run(&mut s, "edit.copy", json!({"ids": [first]}));
    let made = run(&mut s, "edit.paste", json!({"page": 1, "x": mm(MID_X), "y": mm(BOTTOM + 3.0)}));
    assert!(items(&s, class).contains(&u32::try_from(made["ids"][0].as_u64().unwrap()).unwrap()), "the fixture: the copy joins");
    assert_eq!(last(&s), "Paste");
    run(&mut s, "shape.duplicate", json!({"ids": [first]}));
    assert_eq!(last(&s), "Duplicate");
}

// ----: a batch keeps its name ----------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_batch_keeps_the_name_it_is_given_and_its_steps_names_are_not_shown() {
    let (mut s, class) = class_page();
    let was = steps(&s);
    let drop = |x: f64, y: f64| json!({"command": "shape.drop", "params": {"master": "uml-class.member", "page": 1, "x": mm(x), "y": mm(y)}});
    run(&mut s, "command.batch", json!({"label": "Insert Shapes", "commands": [drop(MID_X, BOTTOM - 2.0), drop(211.0, 150.0)]}));
    assert_eq!(steps(&s), was + 1, "one step");
    assert_eq!(last(&s), "Insert Shapes");
    run(&mut s, "command.batch", json!({"commands": [drop(40.0, 40.0)]}));
    assert_eq!(last(&s), "Batch");
    let first = items(&s, class)[0];
    run(
        &mut s,
        "command.batch",
        json!({"label": "Move", "commands": [{"command": "shape.move", "params": {"ids": [first], "dx": mm(100.0), "dy": mm(-90.0)}}]}),
    );
    assert_eq!(last(&s), "Move", "the step inside is a Remove from List, and its name is not shown");
}
