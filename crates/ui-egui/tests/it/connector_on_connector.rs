//! The end of a connector let go on another connector's line glues to a point added there (the project rule until census
//!): the mark shows before the release, a connection point within reach still wins, and with Glue to Connection points off nothing glues. The drawing is boxes of a file with no
//! `Connection` section, 2 by 1 inches, their lower left corners at (2, 6), (7, 6) and (7, 2), and the connector the tool makes from the first to the second, level along y = 6.5.

use serde_json::json;

use crate::editing::{drag_with, shape_ids};
use crate::guides::press_and_drag;
use crate::support::{Rest, TempDir, Window, button, run_command};

fn boxes_window(dir: &TempDir) -> Window {
    let shapes =
        [crate::fixture::boxed(1, 2.0, 6.0, 2.0, 1.0), crate::fixture::boxed(2, 7.0, 6.0, 2.0, 1.0), crate::fixture::boxed(3, 7.0, 2.0, 2.0, 1.0)]
            .concat();
    let path = crate::fixture::write(dir.path(), "on-connector.vsdx", &crate::fixture::page_with(&shapes));
    let mut session = diacraft_engine::Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = crate::support::fast_window(
        diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer()),
        [1280.0, 900.0],
    );
    w.rest();
    run_command(&mut w, "view.fitPage", json!({}));
    w
}

/// The `Connect` rows of the first page: the connector, the end's cell, the shape and `ToPart`.
fn rows(w: &Window) -> Vec<(u32, String, u32, u32)> {
    let page = w.state().session().document().unwrap().pages.get(0).unwrap();
    page.connects.iter().map(|c| (c.from_sheet, c.from_cell.clone().unwrap_or_default().to_string(), c.to_sheet, c.to_part.unwrap_or(0))).collect()
}

/// The connection points of shape `id`, in paper inches on the page.
fn points(w: &Window, id: u32) -> Vec<(u32, f64, f64)> {
    let doc = w.state().session().document().unwrap();
    let per_inch = diacraft_engine::draw::units_per_inch(doc, 1);
    diacraft_engine::draw::connection_points(doc, 1, id).into_iter().map(|p| (p.index, p.x / per_inch, p.y / per_inch)).collect()
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

/// The boxes, and the connector the tool makes from the first to the second (its id is 4).
fn with_connector(dir: &TempDir) -> (Window, u32) {
    let mut w = boxes_window(dir);
    run_command(&mut w, "tool.connector", json!({}));
    w.rest();
    drag_with(&mut w, (3.0, 6.5), (8.0, 6.5), egui::Modifiers::NONE);
    let connector = shape_ids(&w)[3];
    (w, connector)
}

#[test]
fn the_connector_tool_let_go_on_a_connectors_line_glues_to_a_point_added_there_and_the_mark_shows_before_the_release() {
    let dir = TempDir::new("on-line-tool");
    let (mut w, first) = with_connector(&dir);
    assert!(points(&w, first).is_empty(), "the connector the tool makes has no connection point of its own");
    run_command(&mut w, "tool.connector", json!({}));
    w.rest();
    // From the lower box to a place on the line, the button held to read the preview and the mark.
    let (from, to) = (crate::editing::at(&w, 8.0, 2.5), crate::editing::at(&w, 5.5, 6.52));
    press_and_drag(&mut w, from, to);
    let preview = w.state().drag_preview().expect("the drag is on");
    let end = preview.end.expect("the end is shown");
    assert!(near(end.0, 5.5) && near(end.1, 6.5), "the end is drawn on the line, at the nearest place of its path: {end:?}");
    assert_eq!(preview.end_on, Some(first), "the preview says which line it would be glued to");
    assert_eq!(preview.end_glued, None, "no connection point of the line is there yet");
    diacraft_ui_egui::work::reset();
    w.step();
    assert!(diacraft_ui_egui::work::work().points_marked >= 1, "the green mark is painted at the place");
    button(&mut w, to, false);
    w.rest();
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 5, "a connector was added: {ids:?}");
    let made = ids[4];
    let joins = rows(&w);
    assert!(joins.contains(&(made, "EndX".to_owned(), first, 100)), "the end is glued to the first connector's new point: {joins:?}");
    assert!(joins.contains(&(made, "BeginX".to_owned(), 3, 3)), "the begin is glued to the lower box: {joins:?}");
    let held = points(&w, first);
    assert_eq!(held.len(), 1, "one connection point was added: {held:?}");
    assert!(near(held[0].1, 5.5) && near(held[0].2, 6.5), "{held:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn an_end_dragged_onto_a_connectors_line_is_glued_and_one_within_reach_of_a_point_takes_that_point() {
    let dir = TempDir::new("on-line-end");
    let (mut w, first) = with_connector(&dir);
    // A second connector, from the lower box to a free place; its end is dragged onto the first one's line.
    run_command(&mut w, "tool.connector", json!({}));
    w.rest();
    drag_with(&mut w, (8.0, 2.5), (5.0, 4.0), egui::Modifiers::NONE);
    let second = shape_ids(&w)[4];
    run_command(&mut w, "tool.pointer", json!({}));
    run_command(&mut w, "edit.select", json!({"ids": [second]}));
    w.rest();
    let end = w.state().connector_end_point(second, true).expect("an end handle");
    let end_on_page = w.state().page_point_at(end).unwrap();
    drag_with(&mut w, end_on_page, (5.0, 6.51), egui::Modifiers::NONE);
    let held = points(&w, first);
    assert_eq!(held.len(), 1, "a point was added to the line: {held:?}");
    assert!(near(held[0].1, 5.0) && near(held[0].2, 6.5), "{held:?}");
    assert!(rows(&w).contains(&(second, "EndX".to_owned(), first, 100)), "{:?}", rows(&w));
    // A third connector's end, let go about a twentieth of an inch from that point and on the line: the connection point wins, and no second one is added.
    run_command(&mut w, "tool.connector", json!({}));
    w.rest();
    drag_with(&mut w, (8.0, 2.5), (5.05, 6.5), egui::Modifiers::NONE);
    let third = shape_ids(&w)[5];
    let joins = rows(&w);
    assert!(joins.contains(&(third, "EndX".to_owned(), first, 100)), "glued to the same point: {joins:?}");
    assert_eq!(points(&w, first).len(), 1, "still the one connection point");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn with_glue_to_connection_points_off_nothing_glues_to_a_line_and_a_connector_is_never_its_own_target() {
    let dir = TempDir::new("on-line-off");
    let (mut w, first) = with_connector(&dir);
    run_command(&mut w, "snap.set", json!({"glue": true, "glue_connection_points": false}));
    run_command(&mut w, "tool.connector", json!({}));
    w.rest();
    drag_with(&mut w, (8.0, 2.5), (5.5, 6.5), egui::Modifiers::NONE);
    let made = shape_ids(&w)[4];
    let joins = rows(&w);
    assert!(!joins.iter().any(|row| row.0 == made && row.1 == "EndX"), "the end is free with the switch off: {joins:?}");
    assert!(points(&w, first).is_empty(), "no point was added");
    // On again: the connector's own end, dragged along its own line, is let go free: it is never its own target.
    run_command(&mut w, "snap.set", json!({"glue": true, "glue_connection_points": true}));
    run_command(&mut w, "tool.pointer", json!({}));
    run_command(&mut w, "edit.select", json!({"ids": [first]}));
    w.rest();
    let end = w.state().connector_end_point(first, true).expect("an end handle");
    let end_on_page = w.state().page_point_at(end).unwrap();
    drag_with(&mut w, end_on_page, (6.0, 6.5), egui::Modifiers::NONE);
    let joins = rows(&w);
    assert!(!joins.iter().any(|row| row.0 == first && row.1 == "EndX"), "the end of the first connector is free: {joins:?}");
    assert!(points(&w, first).is_empty(), "no point was added to the connector that was dragged");
    assert_eq!(w.state().ui_panics(), 0);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ a line the Line tool drew

/// The boxes, and a line the Line tool draws from (2, 4) to (6, 4): a one-dimensional shape, level between the upper boxes and the lower one (its id is 4).
fn with_line(dir: &TempDir) -> (Window, u32) {
    let mut w = boxes_window(dir);
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2.0, 4.0], [6.0, 4.0]]}));
    w.rest();
    let line = shape_ids(&w)[3];
    (w, line)
}

#[test]
fn the_connector_tool_let_go_on_a_line_the_line_tool_drew_glues_to_a_point_added_there_and_the_mark_shows_before_the_release() {
    let dir = TempDir::new("on-open-line-tool");
    let (mut w, line) = with_line(&dir);
    assert!(points(&w, line).is_empty(), "the line the tool draws has no connection point of its own");
    run_command(&mut w, "tool.connector", json!({}));
    w.rest();
    // From the lower box to a place a little off the line, the button held to read the preview and the mark.
    let (from, to) = (crate::editing::at(&w, 8.0, 2.5), crate::editing::at(&w, 4.0, 4.02));
    press_and_drag(&mut w, from, to);
    let preview = w.state().drag_preview().expect("the drag is on");
    let end = preview.end.expect("the end is shown");
    assert!(near(end.0, 4.0) && near(end.1, 4.0), "the end is drawn on the line, at the nearest place of its path: {end:?}");
    assert_eq!(preview.end_on, Some(line), "the preview says which line it would be glued to");
    assert_eq!(preview.end_glued, None, "no connection point of the line is there yet");
    diacraft_ui_egui::work::reset();
    w.step();
    assert!(diacraft_ui_egui::work::work().points_marked >= 1, "the green mark is painted at the place");
    button(&mut w, to, false);
    w.rest();
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 5, "a connector was added: {ids:?}");
    let made = ids[4];
    let joins = rows(&w);
    assert!(joins.contains(&(made, "EndX".to_owned(), line, 100)), "the end is glued to the line's new point, not to its whole box: {joins:?}");
    assert!(!joins.iter().any(|row| row.0 == made && row.2 == line && row.3 == 3), "no whole-shape glue to the line: {joins:?}");
    let held = points(&w, line);
    assert_eq!(held.len(), 1, "one connection point was added: {held:?}");
    assert!(near(held[0].1, 4.0) && near(held[0].2, 4.0), "{held:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn an_end_dragged_onto_a_line_the_line_tool_drew_is_glued_and_one_within_reach_of_its_point_takes_that_point() {
    let dir = TempDir::new("on-open-line-end");
    let (mut w, line) = with_line(&dir);
    // A connector from the lower box to a free place; its end is dragged onto the line.
    run_command(&mut w, "tool.connector", json!({}));
    w.rest();
    drag_with(&mut w, (8.0, 2.5), (5.0, 3.0), egui::Modifiers::NONE);
    let second = shape_ids(&w)[4];
    run_command(&mut w, "tool.pointer", json!({}));
    run_command(&mut w, "edit.select", json!({"ids": [second]}));
    w.rest();
    let end = w.state().connector_end_point(second, true).expect("an end handle");
    let end_on_page = w.state().page_point_at(end).unwrap();
    drag_with(&mut w, end_on_page, (5.0, 4.01), egui::Modifiers::NONE);
    let held = points(&w, line);
    assert_eq!(held.len(), 1, "a point was added to the line: {held:?}");
    assert!(near(held[0].1, 5.0) && near(held[0].2, 4.0), "{held:?}");
    assert!(rows(&w).contains(&(second, "EndX".to_owned(), line, 100)), "{:?}", rows(&w));
    // A third connector's end, let go about a twentieth of an inch from that point and on the line: the connection point wins, and no second one is added.
    run_command(&mut w, "tool.connector", json!({}));
    w.rest();
    drag_with(&mut w, (8.0, 2.5), (5.05, 4.0), egui::Modifiers::NONE);
    let third = shape_ids(&w)[5];
    let joins = rows(&w);
    assert!(joins.contains(&(third, "EndX".to_owned(), line, 100)), "glued to the same point: {joins:?}");
    assert_eq!(points(&w, line).len(), 1, "still the one connection point");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_box_is_still_glued_whole_and_a_line_the_pointer_misses_takes_nothing() {
    let dir = TempDir::new("on-open-line-miss");
    let (mut w, line) = with_line(&dir);
    run_command(&mut w, "tool.connector", json!({}));
    w.rest();
    // Into the first box, which has no connection point: the whole of the box, as before.
    drag_with(&mut w, (8.0, 2.5), (3.0, 6.5), egui::Modifiers::NONE);
    let made = shape_ids(&w)[4];
    let joins = rows(&w);
    assert!(joins.iter().any(|row| row.0 == made && row.1 == "EndX" && row.3 == 3), "glued to the whole of the box: {joins:?}");
    assert!(points(&w, line).is_empty(), "no point was added to the line");
    // Half an inch from the line, out of reach of its path: free.
    drag_with(&mut w, (8.0, 2.5), (5.0, 3.5), egui::Modifiers::NONE);
    let free = shape_ids(&w)[5];
    assert!(!rows(&w).iter().any(|row| row.0 == free && row.1 == "EndX"), "the end is free: {:?}", rows(&w));
    assert!(points(&w, line).is_empty(), "still no point on the line");
    assert_eq!(w.state().ui_panics(), 0);
}
