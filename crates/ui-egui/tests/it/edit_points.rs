//! Edit Points in the window: the Pencil on one selected shape shows its vertices and the
//! middle of each segment, and reshapes the shape by them. The pointer and the keyboard are given to egui as a person's would be, and what is checked is the document they changed
//! through `shape.vertex_move`, `shape.vertex_add`, `shape.vertex_delete`, `shape.segment_bend` and `shape.arc_eccentricity`, one undo step each.

use diacraft_doc::{CellAddr, Owner, Resolver, SectionKey, SheetRef};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers, Pos2};
use serde_json::{Value, json};

use crate::editing::{at, click_at, click_with, drag_with, edit_window, key, shape_ids};
use crate::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, button, move_to, run_command};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// A drawn open path through (4,3), (6,3), (6,4), (4,4) with the Line tool, selected, and the Pencil on.
fn pencil_on_a_path(w: &mut Window) -> u32 {
    let first = draw(w, json!({"page": 1, "tool": "line", "points": [[4, 3], [6, 3]]}));
    draw(w, json!({"page": 1, "tool": "line", "points": [[6, 3], [6, 4]], "continue": first}));
    draw(w, json!({"page": 1, "tool": "line", "points": [[6, 4], [4, 4]], "continue": first}));
    w.state_mut().select(&[first]);
    run_command(w, "tool.pencil", json!({}));
    w.rest();
    first
}

fn draw(w: &mut Window, params: Value) -> u32 {
    let answer = w.state_mut().execute("shape.draw", &params).unwrap();
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// What the window's state says of the marks.
fn points(w: &Window) -> Value {
    w.state().window_state()["points"].clone()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn next_undo(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

/// The vertices of the shape on the page, as the engine lists them.
fn vertices(w: &mut Window, id: u32) -> Value {
    w.state_mut().execute("shape.vertices", &json!({"id": id})).unwrap()
}

/// The kinds of the rows of the first section of the shape.
fn kinds(w: &Window, id: u32) -> Vec<String> {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let rows = Resolver::new(doc).effective_rows(&SheetRef::Shape(at), &SectionKey::new("Geometry", Some(0))).unwrap();
    rows.iter().map(|r| r.row_type.as_deref().unwrap_or("").to_owned()).collect()
}

/// A cell of a row of the first section, as a number.
fn row_cell(w: &Window, id: u32, row: u32, cell: &str) -> f64 {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let addr = CellAddr::in_row("Geometry", Some(0), diacraft_doc::RowKey::Ix(row), cell);
    Resolver::new(doc)
        .resolve(&SheetRef::Shape(at), &addr)
        .and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        .unwrap_or(f64::NAN)
}

/// The point of the mark of `kind` of row `row`, in inches.
fn mark(w: &Window, kind: &str, row: u64) -> (f64, f64) {
    let state = points(w);
    let found = state["marks"]
        .as_array()
        .and_then(|m| m.iter().find(|m| m["kind"] == kind && m["row"] == row))
        .unwrap_or_else(|| panic!("no {kind} mark of row {row}: {state}"));
    (found["at"][0].as_f64().unwrap(), found["at"][1].as_f64().unwrap())
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-3
}

fn near_p(a: (f64, f64), b: (f64, f64)) -> bool {
    near(a.0, b.0) && near(a.1, b.1)
}

// ---- what shows -----------------------------------------------------------------------------------------------------------------------

#[test]
fn the_marks_show_only_with_the_pencil_on_and_one_shape_selected() {
    let mut w = edit_window(WIDE);
    let id = draw(&mut w, json!({"page": 1, "tool": "line", "points": [[4, 3], [6, 3]]}));
    draw(&mut w, json!({"page": 1, "tool": "line", "points": [[6, 3], [6, 4]], "continue": id}));
    let other = draw(&mut w, json!({"page": 1, "tool": "rectangle", "points": [[8, 5], [9, 6]]}));
    w.state_mut().select(&[id]);
    w.rest();
    assert_eq!(points(&w), Value::Null, "the Pointer Tool shows no marks");
    run_command(&mut w, "tool.pencil", json!({}));
    w.rest();
    let state = points(&w);
    assert_eq!(state["shape"], json!(id));
    let marks = state["marks"].as_array().unwrap();
    assert_eq!(marks.iter().filter(|m| m["kind"] == "vertex").count(), 3, "{state}");
    assert_eq!(marks.iter().filter(|m| m["kind"] == "control").count(), 2, "a round mark at the middle of each segment: {state}");
    assert!(near_p(mark(&w, "vertex", 2), (6.0, 3.0)) && near_p(mark(&w, "control", 2), (5.0, 3.0)));
    assert!(marks.iter().all(|m| m["editable"] == json!(true)));
    // Nothing selected, or two shapes: no marks.
    w.state_mut().select(&[]);
    w.rest();
    assert_eq!(points(&w), Value::Null);
    w.state_mut().select(&[id, other]);
    w.rest();
    assert_eq!(points(&w), Value::Null, "two shapes are no one shape");
    w.state_mut().select(&[other]);
    w.rest();
    assert_ne!(points(&w), Value::Null, "a rectangle shows its corners");
    run_command(&mut w, "tool.pointer", json!({}));
    w.rest();
    assert_eq!(points(&w), Value::Null);
}

// ---- a drawn line (1-D) ---------------------------------------------------------------------------------------------------------------

/// A number a cell of shape `id` holds.
fn cell(w: &Window, id: u32, name: &str) -> Option<f64> {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    Resolver::new(doc).resolve(&SheetRef::Shape(at), &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number())
}

#[test]
fn the_pencil_marks_a_drawn_line_and_dragging_its_start_or_bending_it_keeps_it_a_line_with_two_ends() {
    let mut w = edit_window(WIDE);
    let id = draw(&mut w, json!({"page": 1, "tool": "line", "points": [[4, 3], [7, 3]]}));
    w.state_mut().select(&[id]);
    run_command(&mut w, "tool.pencil", json!({}));
    w.rest();
    let state = points(&w);
    assert_eq!(state["shape"], json!(id), "a drawn line has its marks: {state}");
    let marks = state["marks"].as_array().unwrap();
    assert_eq!(marks.iter().filter(|m| m["kind"] == "vertex").count(), 2, "{state}");
    assert_eq!(marks.iter().filter(|m| m["kind"] == "control").count(), 1, "{state}");
    // The start vertex is dragged down an inch: the line keeps its two ends.
    let steps = undo_steps(&w);
    drag_with(&mut w, (4.0, 3.0), (4.0, 2.0), Modifiers::ALT);
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(next_undo(&w).as_deref(), Some("Move Vertex"));
    assert!(near(cell(&w, id, "BeginY").unwrap(), 2.0) && near(cell(&w, id, "EndY").unwrap(), 3.0), "{:?}", cell(&w, id, "BeginY"));
    assert_eq!(kinds(&w, id), ["MoveTo", "LineTo"]);
    // Its middle mark bends it into an arc that is still a line with two ends.
    let middle = mark(&w, "control", 2);
    drag_with(&mut w, middle, (5.5, 4.0), Modifiers::ALT);
    assert_eq!(kinds(&w, id), ["MoveTo", "EllipticalArcTo"]);
    assert!(cell(&w, id, "BeginX").is_some() && cell(&w, id, "Height").unwrap() > 0.1);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_level_drawn_line_selected_has_no_leg_handle_only_its_two_ends() {
    let mut w = edit_window(WIDE);
    let id = draw(&mut w, json!({"page": 1, "tool": "line", "points": [[3, 3], [7, 3]]}));
    w.state_mut().select(&[id]);
    w.rest();
    assert!(w.state().element("connector.leg.0").is_none(), "no leg handle");
    assert!(w.state().connector_end_point(id, false).is_some() && w.state().connector_end_point(id, true).is_some(), "two end handles");
}

#[test]
fn the_pencil_marks_no_connector() {
    let mut w = edit_window(WIDE);
    let answer = w.state_mut().execute("connector.add", &json!({"from": {"x": 3, "y": 3}, "to": {"x": 6, "y": 5}})).unwrap();
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    w.state_mut().select(&[id]);
    run_command(&mut w, "tool.pencil", json!({}));
    w.rest();
    assert_eq!(points(&w), Value::Null);
}

// ---- move ----------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_drag_of_a_vertex_calls_shape_vertex_move_once_on_release_and_not_at_each_frame() {
    let mut w = edit_window(WIDE);
    let id = pencil_on_a_path(&mut w);
    let steps = undo_steps(&w);
    let (from, to) = (at(&w, 6.0, 3.0), at(&w, 7.0, 2.0));
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    for step in 1..=6 {
        move_to(&mut w, from + (to - from) * (step as f32 / 6.0));
        assert_eq!(undo_steps(&w), steps, "no step is taken while the drag is on");
    }
    button(&mut w, to, false);
    w.rest();
    assert_eq!(undo_steps(&w), steps + 1, "one step for the release");
    assert_eq!(next_undo(&w).as_deref(), Some("Move Vertex"));
    let listing = vertices(&mut w, id);
    let rows = listing["sections"][0]["rows"].as_array().unwrap();
    assert!(near_p((rows[1]["x"].as_f64().unwrap(), rows[1]["y"].as_f64().unwrap()), (7.0, 2.0)), "{listing}");
    assert!(near_p((rows[2]["x"].as_f64().unwrap(), rows[2]["y"].as_f64().unwrap()), (6.0, 4.0)), "the other vertices stay");
    assert_eq!(shape_ids(&w), vec![id], "a press on a vertex draws no new shape");
    assert_eq!(points(&w)["vertex"], json!([0, 2]), "the vertex stays selected");
    // Undo gives the path back.
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    let listing = vertices(&mut w, id);
    assert!(near(listing["sections"][0]["rows"][1]["x"].as_f64().unwrap(), 6.0));
}

#[test]
fn a_click_on_a_vertex_selects_it_and_sends_nothing_and_a_drag_back_to_where_it_began_sends_nothing() {
    let mut w = edit_window(WIDE);
    let _id = pencil_on_a_path(&mut w);
    let steps = undo_steps(&w);
    click_at(&mut w, 6.0, 4.0);
    assert_eq!(points(&w)["vertex"], json!([0, 3]));
    assert_eq!(undo_steps(&w), steps);
    let (from, away) = (at(&w, 6.0, 3.0), at(&w, 7.0, 3.0));
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    move_to(&mut w, away);
    move_to(&mut w, from);
    button(&mut w, from, false);
    w.rest();
    assert_eq!(undo_steps(&w), steps, "a drag that came back changes nothing");
}

#[test]
fn a_press_on_the_end_vertex_of_an_open_path_goes_on_drawing_from_it() {
    let mut w = edit_window(WIDE);
    let id = pencil_on_a_path(&mut w);
    let rows = kinds(&w, id).len();
    drag_with(&mut w, (4.0, 4.0), (3.0, 5.5), Modifiers::NONE);
    assert_eq!(shape_ids(&w), vec![id], "the path goes on in the same shape");
    assert!(kinds(&w, id).len() > rows);
}

// ---- add, delete -------------------------------------------------------------------------------------------------------------------------

#[test]
fn ctrl_click_on_the_outline_adds_a_vertex_there() {
    let mut w = edit_window(WIDE);
    let id = pencil_on_a_path(&mut w);
    let steps = undo_steps(&w);
    click_with(&mut w, (5.5, 3.0), Modifiers::CTRL);
    assert_eq!(kinds(&w, id).len(), 5);
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(next_undo(&w).as_deref(), Some("Add Vertex"));
    let listing = vertices(&mut w, id);
    assert!(
        near_p((listing["sections"][0]["rows"][1]["x"].as_f64().unwrap(), listing["sections"][0]["rows"][1]["y"].as_f64().unwrap()), (5.5, 3.0)),
        "the new vertex ends the first half of the segment: {listing}"
    );
    // A Ctrl-click away from the outline does nothing.
    click_with(&mut w, (8.0, 7.0), Modifiers::CTRL);
    assert_eq!(kinds(&w, id).len(), 5);
}

#[test]
fn delete_with_a_vertex_selected_takes_the_vertex_out_and_not_the_shape() {
    let mut w = edit_window(WIDE);
    let id = pencil_on_a_path(&mut w);
    click_at(&mut w, 6.0, 4.0);
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert_eq!(shape_ids(&w), vec![id], "the shape stays");
    assert_eq!(kinds(&w, id).len(), 3);
    assert_eq!(next_undo(&w).as_deref(), Some("Delete Vertex"));
    assert_eq!(points(&w)["vertex"], Value::Null, "the vertex that went is not selected");
    // With no vertex selected, Delete deletes the shape as it did.
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(shape_ids(&w).is_empty());
}

// ---- bend ------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_drag_of_the_round_mark_bends_the_segment_into_an_elliptical_arc() {
    let mut w = edit_window(WIDE);
    let id = pencil_on_a_path(&mut w);
    let steps = undo_steps(&w);
    drag_with(&mut w, (5.0, 3.0), (5.0, 2.25), Modifiers::NONE);
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(next_undo(&w).as_deref(), Some("Change Segment"));
    assert_eq!(kinds(&w, id)[1], "EllipticalArcTo");
    assert!(near_p(mark(&w, "control", 2), (5.0, 2.25)), "the round mark is where it was put");
}

// ---- the locks --------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_shape_with_lockvtxedit_shows_grey_marks_and_refuses() {
    let mut w = edit_window(WIDE);
    let id = pencil_on_a_path(&mut w);
    w.state_mut().execute("shape.protect", &json!({"ids": [id], "locks": {"LockVtxEdit": true}})).unwrap();
    w.rest();
    let state = points(&w);
    assert!(state["marks"].as_array().unwrap().iter().all(|m| m["editable"] == json!(false)), "{state}");
    let steps = undo_steps(&w);
    drag_with(&mut w, (6.0, 3.0), (7.0, 2.0), Modifiers::NONE);
    assert_eq!(undo_steps(&w), steps, "nothing was sent");
    assert_eq!(shape_ids(&w), vec![id], "and no stroke was drawn from the mark");
    let listing = vertices(&mut w, id);
    assert!(near(listing["sections"][0]["rows"][1]["x"].as_f64().unwrap(), 6.0));
}

// ---- Escape ------------------------------------------------------------------------------------------------------------------------------

#[test]
fn escape_clears_the_vertex_selected_and_a_second_escape_leaves_the_tool() {
    let mut w = edit_window(WIDE);
    let _id = pencil_on_a_path(&mut w);
    click_at(&mut w, 6.0, 4.0);
    assert_eq!(points(&w)["vertex"], json!([0, 3]));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(points(&w)["vertex"], Value::Null);
    assert_eq!(w.state().tool().name(), "pencil", "the tool stays for the first Escape");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().tool().name(), "pointer");
}

// ---- the keys -----------------------------------------------------------------------------------------------------

/// The step of an arrow key, in inches: how far a click of the ruler's tick is on the screen, read from where the page puts two points an inch apart.
fn inches_per_point(w: &Window) -> f64 {
    1.0 / f64::from((at(w, 7.0, 3.0) - at(w, 6.0, 3.0)).x)
}

fn vertex_at(w: &mut Window, id: u32, row: usize) -> (f64, f64) {
    let listing = vertices(w, id);
    let r = &listing["sections"][0]["rows"][row];
    (r["x"].as_f64().unwrap(), r["y"].as_f64().unwrap())
}

#[test]
fn ep_v10_tab_steps_through_the_vertices_the_arrows_move_the_one_selected_and_delete_takes_it_out() {
    let mut w = edit_window(WIDE);
    let id = pencil_on_a_path(&mut w);
    click_at(&mut w, 6.0, 3.0);
    assert_eq!(points(&w)["vertex"], json!([0, 2]));
    let steps = undo_steps(&w);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    let moved = vertex_at(&mut w, id, 1);
    let step = moved.0 - 6.0;
    assert!(step > 0.0 && near(moved.1, 3.0), "the vertex went right by the step of a nudge: {moved:?}");
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(next_undo(&w).as_deref(), Some("Move Vertex"));
    assert_eq!(points(&w)["vertex"], json!([0, 2]), "it stays selected");
    assert_eq!(shape_ids(&w), vec![id], "the shape did not move");
    // Shift with an arrow: one screen point.
    key(&mut w, Key::ArrowUp, Modifiers::SHIFT);
    let finer = vertex_at(&mut w, id, 1);
    assert!((finer.1 - 3.0 - inches_per_point(&w)).abs() < 0.002, "{finer:?}");
    // Tab selects the next vertex and Shift+Tab the one before.
    key(&mut w, Key::Tab, Modifiers::NONE);
    assert_eq!(points(&w)["vertex"], json!([0, 3]));
    key(&mut w, Key::Tab, Modifiers::SHIFT);
    assert_eq!(points(&w)["vertex"], json!([0, 2]));
    key(&mut w, Key::Tab, Modifiers::SHIFT);
    assert_eq!(points(&w)["vertex"], json!([0, 1]));
    key(&mut w, Key::Tab, Modifiers::SHIFT);
    assert_eq!(points(&w)["vertex"], json!([0, 4]), "round the path");
    // Delete takes the vertex that is selected out.
    key(&mut w, Key::Tab, Modifiers::NONE);
    key(&mut w, Key::Tab, Modifiers::NONE);
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert_eq!(kinds(&w, id).len(), 3);
}

#[test]
fn ep_v10_insert_adds_a_vertex_in_the_middle_of_the_next_segment_and_at_the_last_vertex_says_so() {
    let mut w = edit_window(WIDE);
    let id = pencil_on_a_path(&mut w);
    click_at(&mut w, 6.0, 3.0);
    let steps = undo_steps(&w);
    key(&mut w, Key::Insert, Modifiers::NONE);
    assert_eq!(kinds(&w, id).len(), 5);
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(next_undo(&w).as_deref(), Some("Add Vertex"));
    let listing = vertices(&mut w, id);
    let added = &listing["sections"][0]["rows"][2];
    assert!(
        near_p((added["x"].as_f64().unwrap(), added["y"].as_f64().unwrap()), (6.0, 3.5)),
        "the middle of the segment from row 2 to row 3: {listing}"
    );
    assert_eq!(points(&w)["vertex"], json!([0, 3]), "the new vertex is the one selected");
    // The last vertex of an open path has no next segment: nothing changes, no step is taken, and the status bar says so.
    key(&mut w, Key::Tab, Modifiers::SHIFT);
    key(&mut w, Key::Tab, Modifiers::SHIFT);
    key(&mut w, Key::Tab, Modifiers::SHIFT);
    let last = points(&w)["vertex"].clone();
    assert_eq!(last, json!([0, 5]), "the last vertex is selected");
    let steps = undo_steps(&w);
    key(&mut w, Key::Insert, Modifiers::NONE);
    assert_eq!(undo_steps(&w), steps, "no undo step");
    assert_eq!(kinds(&w, id).len(), 5);
    assert!(w.state().notice().is_some_and(|n| n.contains("No segment follows")), "{:?}", w.state().notice());
}

#[test]
fn the_arrow_keys_move_the_shape_when_no_vertex_is_selected() {
    let mut w = edit_window(WIDE);
    let id = pencil_on_a_path(&mut w);
    let before = vertex_at(&mut w, id, 1);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    let after = vertex_at(&mut w, id, 1);
    assert!(after.0 > before.0 + 1.0e-6, "the shape moved: {before:?} {after:?}");
    assert_eq!(points(&w)["vertex"], Value::Null);
}

#[test]
fn each_vertex_is_named_to_a_screen_reader_with_its_place_and_the_one_selected_says_so() {
    use egui_kittest::kittest::Queryable;
    let mut w = edit_window(WIDE);
    let _id = pencil_on_a_path(&mut w);
    w.rest();
    assert!(w.query_by_label_contains("vertex 1 of 4, at 4 in, 3 in").is_some());
    assert!(w.query_by_label_contains("vertex 2 of 4, at 6 in, 3 in").is_some());
    assert!(w.query_by_label_contains("vertex 4 of 4").is_some());
    assert!(w.query_by_label_contains("vertex 5 of 4").is_none());
}

#[test]
fn each_vertex_is_named_to_a_screen_reader_in_the_pages_measurement_unit() {
    use egui_kittest::kittest::Queryable;
    let mut w = edit_window(WIDE);
    let _id = pencil_on_a_path(&mut w);
    w.state_mut().execute("page.units", &json!({"units": "MM", "page": 1})).unwrap();
    w.rest();
    assert!(w.query_by_label_contains("vertex 1 of 4, at 101.6 mm, 76.2 mm").is_some());
    assert!(w.query_by_label_contains("vertex 2 of 4, at 152.4 mm, 76.2 mm").is_some());
    assert!(w.query_by_label_contains("vertex 4 of 4, at 101.6 mm, 101.6 mm").is_some());
}

// ---- the eccentricity handles ----------------------------------------------------------------------------------------------

#[test]
fn ctrl_press_on_the_round_mark_of_an_elliptical_arc_shows_two_handles_and_a_drag_of_one_changes_the_arc() {
    let mut w = edit_window(WIDE);
    let id = pencil_on_a_path(&mut w);
    drag_with(&mut w, (5.0, 3.0), (5.0, 2.25), Modifiers::NONE);
    assert_eq!(kinds(&w, id)[1], "EllipticalArcTo");
    assert_eq!(points(&w)["handles"], Value::Null, "no handles before Ctrl");
    click_with(&mut w, (5.0, 2.25), Modifiers::CTRL);
    let handles = points(&w)["handles"].clone();
    assert!(handles["major"].is_array() && handles["minor"].is_array() && handles["centre"].is_array(), "{handles}");
    assert_eq!(points(&w)["ecc"], json!([0, 2]));
    let ratio = row_cell(&w, id, 2, "D");
    assert!(near(ratio, 1.0), "a circle at first: {ratio}");
    let steps = undo_steps(&w);
    // Pull the minor handle in to four fifths of its distance from the centre: the arc is more eccentric.
    let (centre, minor) = (handles["centre"].clone(), handles["minor"].clone());
    let c = (centre[0].as_f64().unwrap(), centre[1].as_f64().unwrap());
    let m = (minor[0].as_f64().unwrap(), minor[1].as_f64().unwrap());
    let to = (c.0 + 0.8 * (m.0 - c.0), c.1 + 0.8 * (m.1 - c.1));
    drag_with(&mut w, m, to, Modifiers::NONE);
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(next_undo(&w).as_deref(), Some("Change Arc"));
    let ratio = row_cell(&w, id, 2, "D");
    assert!(ratio > 1.1 && ratio < 1.4, "the ratio went up by about a quarter: {ratio}");
    // Esc clears the handles.
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(points(&w)["handles"], Value::Null);
}

/// The handles an arc showed before its shape was locked stay shown, grey as the marks are, and a drag of one is refused.
#[test]
fn the_eccentricity_handles_of_a_shape_locked_against_vertex_edits_are_grey_and_refuse() {
    let mut w = edit_window(WIDE);
    let id = pencil_on_a_path(&mut w);
    drag_with(&mut w, (5.0, 3.0), (5.0, 2.25), Modifiers::NONE);
    assert_eq!(kinds(&w, id)[1], "EllipticalArcTo");
    click_with(&mut w, (5.0, 2.25), Modifiers::CTRL);
    assert_eq!(points(&w)["handles"]["editable"], json!(true), "the handles show before the lock");
    w.state_mut().execute("shape.protect", &json!({"ids": [id], "locks": {"LockVtxEdit": true}})).unwrap();
    w.rest();
    let handles = points(&w)["handles"].clone();
    assert!(handles.is_object(), "the handles shown before the lock stay shown: {handles}");
    assert_eq!(handles["editable"], json!(false), "they are drawn grey as the marks are: {handles}");
    let steps = undo_steps(&w);
    let (centre, minor) = (handles["centre"].clone(), handles["minor"].clone());
    let c = (centre[0].as_f64().unwrap(), centre[1].as_f64().unwrap());
    let m = (minor[0].as_f64().unwrap(), minor[1].as_f64().unwrap());
    let to = (c.0 + 0.8 * (m.0 - c.0), c.1 + 0.8 * (m.1 - c.1));
    drag_with(&mut w, m, to, Modifiers::NONE);
    assert_eq!(undo_steps(&w), steps, "a drag of a grey handle is refused and takes no step");
    assert!(near(row_cell(&w, id, 2, "D"), 1.0), "the arc is unchanged");
    assert_eq!(shape_ids(&w), vec![id], "and no stroke was drawn from the handle");
}

// ---- pictures ---------------------------------------------------------------------------------------------------------------------------

/// A window on a new drawing painted in software, so that a person can look at a frame.
fn painted(textures: &Textures) -> Window {
    let session = diacraft_testkit::fixtures::landscape_session();
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
    let mut w = egui_kittest::Harness::builder().with_size(WIDE).with_pixels_per_point(1.0).renderer(textures.clone()).build_eframe(|_| {
        app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
    });
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w
}

/// Pictures of a line being drawn from the connection point of one rectangle to that of another, with the marks of the ends a release would glue, and of the line after the second rectangle
/// was moved, written to the folder `DRAWN_SHOTS` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the glue at draw time to DRAWN_SHOTS, for a person to look at"]
fn a_look_at_the_glue_while_drawing() {
    let dir = std::path::PathBuf::from(std::env::var_os("DRAWN_SHOTS").expect("DRAWN_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    let textures = Textures::default();
    let mut w = painted(&textures);
    let rectangle_at = |w: &mut Window, x: f64, y: f64| {
        let dropped = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": y})).unwrap();
        u32::try_from(dropped["id"].as_u64().unwrap()).unwrap()
    };
    rectangle_at(&mut w, 3.0, 5.0);
    let second = rectangle_at(&mut w, 7.0, 3.0);
    w.state_mut().select(&[]);
    run_command(&mut w, "tool.line", json!({}));
    w.rest();
    // The right side of the first rectangle and the left side of the second.
    let (from, to) = (at(&w, 3.75, 5.0), at(&w, 6.25, 3.0));
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    move_to(&mut w, to);
    move_to(&mut w, to);
    save_png(&dir.join("line-being-drawn-between-two-points.png"), paint(&w, &textures));
    button(&mut w, to, false);
    w.rest();
    w.state_mut().execute("shape.move", &json!({"ids": [second], "dx": 0.0, "dy": -1.0})).unwrap();
    w.rest();
    save_png(&dir.join("glued-line-after-its-rectangle-moved.png"), paint(&w, &textures));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of a freehand curve (a line with two ends), of a drawn line glued to a rectangle and of an arc flipped top to bottom, written to the folder `DRAWN_SHOTS` names. Not a test of
/// anything.
#[test]
#[ignore = "writes pictures of drawn curves to DRAWN_SHOTS, for a person to look at"]
fn a_look_at_the_drawn_curves() {
    let dir = std::path::PathBuf::from(std::env::var_os("DRAWN_SHOTS").expect("DRAWN_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    let textures = Textures::default();
    let mut w = painted(&textures);
    let wave: Vec<[f64; 2]> = (0..=60)
        .map(|i| {
            let t = f64::from(i) / 60.0;
            [2.0 + 4.0 * t, 6.0 + 0.7 * (t * std::f64::consts::TAU).sin()]
        })
        .collect();
    let curve = draw(&mut w, json!({"page": 1, "tool": "freeform", "points": wave}));
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 8.0, "y": 3.0})).unwrap();
    let rectangle = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    let line = draw(&mut w, json!({"page": 1, "tool": "line", "points": [[2, 1.5], [4, 1.5]]}));
    w.state_mut().execute("connector.reconnect", &json!({"id": line, "end": "end", "target": {"id": rectangle}})).unwrap();
    let arc = draw(&mut w, json!({"page": 1, "tool": "arc", "points": [[2, 3], [5, 3]]}));
    w.state_mut().execute("shape.flip", &json!({"ids": [arc], "axis": "vertical"})).unwrap();
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
    for (id, name) in [(curve, "freeform-curve-selected.png"), (line, "glued-line-selected.png"), (arc, "arc-flipped-top-to-bottom.png")] {
        w.state_mut().select(&[id]);
        w.rest();
        save_png(&dir.join(name), paint(&w, &textures));
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of what the drawing tools make (a line with words, an arc, a line made 2-D), with their handles and marks, written to the folder `DRAWN_SHOTS` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of drawn lines to DRAWN_SHOTS, for a person to look at"]
fn a_look_at_the_drawn_lines() {
    let dir = std::path::PathBuf::from(std::env::var_os("DRAWN_SHOTS").expect("DRAWN_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    let textures = Textures::default();
    let mut w = painted(&textures);
    let line = draw(&mut w, json!({"page": 1, "tool": "line", "points": [[2, 5], [5, 7]]}));
    let arc = draw(&mut w, json!({"page": 1, "tool": "arc", "points": [[6, 5], [9, 5]]}));
    w.state_mut().execute("shape.set_text", &json!({"id": line, "text": "T1"})).unwrap();
    let path = draw(&mut w, json!({"page": 1, "tool": "line", "points": [[2, 2], [4, 3]]}));
    draw(&mut w, json!({"page": 1, "tool": "line", "points": [[4, 3], [6, 3]], "continue": path}));
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
    w.state_mut().select(&[line]);
    w.rest();
    save_png(&dir.join("line-selected-with-pointer.png"), paint(&w, &textures));
    w.state_mut().select(&[arc]);
    w.rest();
    save_png(&dir.join("arc-selected-with-pointer.png"), paint(&w, &textures));
    w.state_mut().select(&[path]);
    w.rest();
    save_png(&dir.join("path-of-two-segments-selected.png"), paint(&w, &textures));
    w.state_mut().select(&[arc]);
    run_command(&mut w, "tool.pencil", json!({}));
    w.rest();
    save_png(&dir.join("arc-with-pencil-marks.png"), paint(&w, &textures));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of the marks the Pencil shows, written to the folder `EDIT_POINTS_SHOTS` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Pencil's marks to EDIT_POINTS_SHOTS, for a person to look at"]
fn a_look_at_the_marks() {
    let dir = std::path::PathBuf::from(std::env::var_os("EDIT_POINTS_SHOTS").expect("EDIT_POINTS_SHOTS names the folder to write to"));
    let textures = Textures::default();
    let mut w = painted(&textures);
    let id = pencil_on_a_path(&mut w);
    save_png(&dir.join("marks-open-path.png"), paint(&w, &textures));
    // A vertex selected, and the drag of another with its preview.
    click_at(&mut w, 6.0, 4.0);
    save_png(&dir.join("vertex-selected.png"), paint(&w, &textures));
    let (from, to): (Pos2, Pos2) = (at(&w, 6.0, 3.0), at(&w, 7.0, 2.0));
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    for step in 1..=6 {
        move_to(&mut w, from + (to - from) * (step as f32 / 6.0));
    }
    save_png(&dir.join("vertex-drag-preview.png"), paint(&w, &textures));
    button(&mut w, to, false);
    w.rest();
    // A bent segment, its handles, and a locked shape. The first segment now runs from (4,3) to (7,2), and the round mark at its middle is at (5.5,2.5).
    drag_with(&mut w, (5.5, 2.5), (5.0, 1.8), Modifiers::NONE);
    assert_eq!(kinds(&w, id)[1], "EllipticalArcTo", "the bend made an arc, so the handles show");
    click_with(&mut w, (5.0, 1.8), Modifiers::CTRL);
    assert!(points(&w)["handles"].is_object(), "the handles show");
    save_png(&dir.join("arc-handles.png"), paint(&w, &textures));
    w.state_mut().execute("shape.protect", &json!({"ids": [id], "locks": {"LockVtxEdit": true}})).unwrap();
    w.rest();
    save_png(&dir.join("locked-grey-marks.png"), paint(&w, &textures));
}
