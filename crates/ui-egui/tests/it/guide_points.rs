//! Guide points in the window (and the census's readings of 2026-12-11): made
//! by a drag from the corner where the rulers meet, drawn as a small cross, taken by Select by Type and not by a click, moved by a drag with the shape snapped
//! to it, deleted by Delete. The pointer and the keys are given to egui as a person's would be.

use std::path::PathBuf;
use std::time::Duration;

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable as _;
use serde_json::json;

use crate::editing::{at, click_at, drag_with, edit_window, key};
use crate::guides::{bounds, element_center, guides, near, page_id, press_and_drag, undo};
use crate::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, button, drag, fast_window_with, run_command};

/// The page's guide points as `guide.list` gives them: `ID`, x and y in paper inches.
fn points(w: &mut Window) -> Vec<(u32, f64, f64)> {
    let page = page_id(w);
    let answer = w.state_mut().execute("guide.list", &json!({"page": page})).unwrap();
    answer["points"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (u32::try_from(p["id"].as_u64().unwrap()).unwrap(), p["x"].as_f64().unwrap(), p["y"].as_f64().unwrap()))
        .collect()
}

fn add_point(w: &mut Window, x: f64, y: f64) -> u32 {
    let page = page_id(w);
    let answer = w.state_mut().execute("guide.add", &json!({"page": page, "x": x, "y": y})).unwrap();
    w.rest();
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn select_guides_by_type(w: &mut Window) {
    run_command(w, "edit.selectByType", json!({"types": ["guide"]}));
}

fn next_undo(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

fn next_redo(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_redo_label()).map(str::to_owned)
}

fn cross_of(w: &Window, id: u32) -> Option<egui::Rect> {
    w.state().element(&format!("canvas.guide_point.{id}")).map(|e| e.rect)
}

/// The middle of a shape's box on the page.
fn middle(w: &Window, id: u32) -> (f64, f64) {
    let (l, b, r, t) = bounds(w, id);
    ((l + r) / 2.0, (b + t) / 2.0)
}

#[test]
fn a_drag_from_the_rulers_corner_places_a_guide_point_where_it_is_let_go() {
    // V12.
    let mut w = edit_window([1280.0, 900.0]);
    let revision = w.state().session().revision();
    let corner = element_center(&w, "canvas.ruler.corner");
    let to = at(&w, 2.0, 3.0);
    press_and_drag(&mut w, corner, to);
    // While it is dragged: two crossed lines through the pointer, across the drawing area.
    let canvas = w.state().element("canvas").unwrap().rect;
    let upright = w.state().element("canvas.corner_drag.vertical").expect("an upright line").rect;
    let level = w.state().element("canvas.corner_drag.horizontal").expect("a level line").rect;
    assert!(near(f64::from(upright.center().x), f64::from(to.x), 1.0) && upright.height() >= canvas.height() - 1.0, "{upright:?}");
    assert!(near(f64::from(level.center().y), f64::from(to.y), 1.0) && level.width() >= canvas.width() - 1.0, "{level:?}");
    assert_eq!(w.state().session().revision(), revision, "nothing is sent while the button is down");
    button(&mut w, to, false);
    w.rest();
    let made = points(&mut w);
    assert_eq!(made.len(), 1, "{made:?}");
    let (id, x, y) = made[0];
    assert!(near(x, 2.0, 1e-2) && near(y, 3.0, 1e-2), "{made:?}");
    assert!(guides(&w).is_empty(), "and no line guide");
    assert_eq!(w.state().session().revision(), revision + 1, "one command");
    assert_eq!(next_undo(&w).as_deref(), Some("Add Guide"));
    assert_eq!(w.state().selected_guide_id(), Some(id), "the new point is selected");
    // Drawn as a small cross at the drop point.
    let cross = cross_of(&w, id).expect("the point is drawn");
    let there = at(&w, x, y);
    assert!(near(f64::from(cross.center().x), f64::from(there.x), 1.0) && near(f64::from(cross.center().y), f64::from(there.y), 1.0), "{cross:?}");
    assert!(cross.width() <= 40.0 && cross.height() <= 40.0, "a small cross: {cross:?}");
    undo(&mut w);
    assert!(points(&mut w).is_empty());
    assert_eq!(next_redo(&w).as_deref(), Some("Add Guide"));
    run_command(&mut w, "edit.redo", json!({}));
    assert_eq!(points(&mut w).len(), 1);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_corner_drag_let_go_off_the_page_area_or_dropped_by_escape_makes_nothing() {
    let mut w = edit_window([1280.0, 900.0]);
    let revision = w.state().session().revision();
    let corner = element_center(&w, "canvas.ruler.corner");
    let inside = at(&w, 5.0, 5.0);
    press_and_drag(&mut w, corner, inside);
    for step in 1..=3 {
        crate::support::move_to(&mut w, inside + (corner - inside) * (step as f32 / 3.0));
    }
    button(&mut w, corner, false);
    w.rest();
    assert!(points(&mut w).is_empty(), "let go over the corner");
    press_and_drag(&mut w, corner, inside);
    key(&mut w, Key::Escape, Modifiers::NONE);
    button(&mut w, inside, false);
    w.rest();
    assert!(points(&mut w).is_empty(), "Escape dropped it");
    assert_eq!(w.state().session().revision(), revision);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn with_guides_clear_the_cross_is_not_drawn_and_a_corner_drag_shows_them_again() {
    let mut w = edit_window([1280.0, 900.0]);
    let id = add_point(&mut w, 2.0, 3.0);
    assert!(cross_of(&w, id).is_some());
    run_command(&mut w, "view.guides", json!({"on": false}));
    assert!(cross_of(&w, id).is_none(), "hidden with the Guides box clear");
    let corner = element_center(&w, "canvas.ruler.corner");
    let to = at(&w, 5.0, 4.0);
    drag(&mut w, corner, to - corner);
    w.rest();
    assert_eq!(w.state().window_state()["guides"], json!(true), "the drag shows the guides again");
    assert_eq!(points(&mut w).len(), 2);
    assert!(cross_of(&w, id).is_some());
}

#[test]
fn a_click_on_the_cross_selects_nothing_and_neither_does_tab() {
    // V14.
    let mut w = edit_window([1280.0, 900.0]);
    add_point(&mut w, 2.0, 3.0);
    click_at(&mut w, 2.0, 3.0);
    assert_eq!(w.state().selected_guide_id(), None);
    assert!(w.state().selection().is_empty());
    key(&mut w, Key::Tab, Modifiers::NONE);
    assert_eq!(w.state().selected_guide_id(), None);
    assert!(w.state().selection().is_empty());
    // A point just dropped from the corner is selected, and a click on its cross lets it go.
    let corner = element_center(&w, "canvas.ruler.corner");
    let to = at(&w, 6.0, 5.0);
    drag(&mut w, corner, to - corner);
    w.rest();
    assert!(w.state().selected_guide_id().is_some());
    let revision = w.state().session().revision();
    click_at(&mut w, 6.0, 5.0);
    assert_eq!(w.state().selected_guide_id(), None);
    assert_eq!(w.state().session().revision(), revision, "a click moves nothing");
    // A drag that starts on a cross that is not selected leaves the point where it is.
    let before = points(&mut w);
    let (from, to) = (at(&w, 6.0, 5.0), at(&w, 7.0, 5.0));
    drag(&mut w, from, to - from);
    w.rest();
    assert_eq!(points(&mut w), before);
    assert_eq!(w.state().session().revision(), revision);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn select_by_type_takes_the_point_and_a_drag_moves_it_with_the_square_snapped_to_it() {
    // V14, and the census's reading that a shape snapped to a point follows it.
    let mut w = edit_window([1280.0, 900.0]);
    let id = add_point(&mut w, 2.0, 3.0);
    let page = page_id(&w);
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": "square", "page": page, "x": 2.0396, "y": 3.0, "snap": true})).unwrap();
    let square = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    w.rest();
    assert!(near(middle(&w, square).0, 2.0, 1e-9) && near(middle(&w, square).1, 3.0, 1e-9), "{:?}", middle(&w, square));
    let revision = w.state().session().revision();
    select_guides_by_type(&mut w);
    assert_eq!(w.state().selected_guide_id(), Some(id));
    assert!(w.state().selection().is_empty(), "no ordinary shape is selected");
    assert_eq!(w.state().session().revision(), revision, "selecting makes no undo step");
    // The press is on the cross, which lies over the square: the selected point is what moves.
    let (from, to) = (at(&w, 2.0, 3.0), at(&w, 3.0, 3.0));
    press_and_drag(&mut w, from, to);
    let cross = cross_of(&w, id).expect("drawn while it is dragged");
    assert!(near(f64::from(cross.center().x), f64::from(to.x), 1.0), "drawn where it goes: {cross:?}");
    assert_eq!(w.state().session().revision(), revision, "nothing is sent while the button is down");
    button(&mut w, to, false);
    w.rest();
    let moved = points(&mut w);
    assert!(near(moved[0].1, 3.0, 1e-2) && near(moved[0].2, 3.0, 1e-2), "{moved:?}");
    let (mx, my) = middle(&w, square);
    assert!(near(mx, moved[0].1, 1e-9) && near(my, moved[0].2, 1e-9), "the square follows: {mx} {my}");
    assert_eq!(w.state().session().revision(), revision + 1, "one command");
    assert_eq!(next_undo(&w).as_deref(), Some("Move Objects"));
    undo(&mut w);
    let back = points(&mut w);
    assert!(near(back[0].1, 2.0, 1e-9) && near(back[0].2, 3.0, 1e-9), "{back:?}");
    assert!(near(middle(&w, square).0, 2.0, 1e-9), "one Ctrl+Z puts both back");
    assert_eq!(next_undo(&w).as_deref(), Some("Drop On Page"));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn delete_removes_the_selected_point_in_one_step_named_delete() {
    let mut w = edit_window([1280.0, 900.0]);
    let id = add_point(&mut w, 2.0, 3.0);
    select_guides_by_type(&mut w);
    assert_eq!(w.state().selected_guide_id(), Some(id));
    let revision = w.state().session().revision();
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(points(&mut w).is_empty());
    assert_eq!(w.state().session().revision(), revision + 1);
    assert_eq!(next_undo(&w).as_deref(), Some("Delete"));
    assert_eq!(w.state().selected_guide_id(), None);
    undo(&mut w);
    assert_eq!(points(&mut w).len(), 1);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_status_bar_says_where_the_selected_point_is() {
    let mut w = edit_window([1280.0, 900.0]);
    add_point(&mut w, 2.0, 3.0);
    select_guides_by_type(&mut w);
    assert_eq!(w.state().selection_summary().as_deref(), Some("Guide point at 2 in, 3 in"));
}

#[test]
fn select_by_type_guides_takes_a_line_guide_too() {
    let mut w = edit_window([1280.0, 900.0]);
    let line = crate::guides::add_guide(&mut w, "vertical", 4.0);
    select_guides_by_type(&mut w);
    assert_eq!(w.state().selected_guide_id(), Some(line));
}

#[test]
fn size_and_position_and_shape_data_name_the_selected_point() {
    let mut w = edit_window([1280.0, 900.0]);
    let id = add_point(&mut w, 2.0, 3.0);
    select_guides_by_type(&mut w);
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
    w.get_by_label(&format!("Size & Position - Sheet.{id}"));
    let shown = |w: &Window, name: &str| w.state().pane_field_text(name).unwrap_or_else(|| panic!("{name} was not drawn")).to_owned();
    assert_eq!(shown(&w, "pane.size.x"), "2 in");
    assert_eq!(shown(&w, "pane.size.y"), "3 in");
    assert_eq!(shown(&w, "pane.size.width"), "0 in");
    assert_eq!(shown(&w, "pane.size.height"), "0 in");
    assert!(!w.state().element("pane.size.x").unwrap().enabled, "a point is moved on the drawing");
    // A click on the cross: the pane loses its target.
    click_at(&mut w, 2.0, 3.0);
    w.get_by_label("Size & Position");
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": false}));
    select_guides_by_type(&mut w);
    run_command(&mut w, "window.pane", json!({"pane": "shape_data", "shown": true}));
    w.get_by_label(&format!("Shape Data - Sheet.{id}"));
    click_at(&mut w, 2.0, 3.0);
    w.get_by_label("Shape Data - ThePage");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The guides selected, as the window state names them (`selectedGuides`), in order of `ID`.
fn selected_guides(w: &Window) -> Vec<u64> {
    let mut ids: Vec<u64> =
        w.state().window_state()["selectedGuides"].as_array().map(|list| list.iter().filter_map(|v| v.as_u64()).collect()).unwrap_or_default();
    ids.sort_unstable();
    ids
}

/// A page with two guide points and a vertical line guide, as the census read it: the ids of the first point, the second point and the line.
fn two_points_and_a_line(w: &mut Window) -> [u32; 3] {
    let first = add_point(w, 2.0, 3.0);
    let second = add_point(w, 5.0, 1.0);
    let line = crate::guides::add_guide(w, "vertical", 8.0);
    [first, second, line]
}

fn sorted(ids: [u32; 3]) -> Vec<u64> {
    let mut ids: Vec<u64> = ids.iter().map(|id| u64::from(*id)).collect();
    ids.sort_unstable();
    ids
}

#[test]
fn select_by_type_guides_selects_every_guide_of_the_page_with_no_count_and_no_step() {
    // Two points and a line, only Guides ticked: all three selected, no number of selected items in the status bar, no step.
    let mut w = edit_window([1280.0, 900.0]);
    let ids = two_points_and_a_line(&mut w);
    let revision = w.state().session().revision();
    select_guides_by_type(&mut w);
    assert_eq!(selected_guides(&w), sorted(ids), "every guide of the page is selected");
    assert_eq!(w.state().selected_guide_id(), None, "no one guide is the selection");
    assert!(w.state().selection().is_empty(), "and no shape");
    assert_eq!(w.state().notice(), None, "no word of how many more were found");
    assert_eq!(w.state().selection_summary(), None, "the status bar says nothing of the selection");
    assert_eq!(w.state().session().revision(), revision, "no undo step");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn delete_removes_every_selected_guide_in_one_step_named_delete_and_one_undo_brings_them_back() {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = two_points_and_a_line(&mut w);
    select_guides_by_type(&mut w);
    assert_eq!(selected_guides(&w), sorted(ids));
    let revision = w.state().session().revision();
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(points(&mut w).is_empty() && guides(&w).is_empty(), "all three are gone");
    assert_eq!(w.state().session().revision(), revision + 1, "one command");
    assert_eq!(next_undo(&w).as_deref(), Some("Delete"));
    assert!(selected_guides(&w).is_empty());
    undo(&mut w);
    assert_eq!(points(&mut w).len(), 2, "one Undo brings both points back");
    assert_eq!(guides(&w).len(), 1, "and the line");
    assert_eq!(next_undo(&w).as_deref(), Some("Add Guide"), "and the next Undo is the last guide made");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn delete_with_a_glued_line_guide_and_a_point_among_the_selected_removes_both_and_the_shape_stays() {
    // Census addendum: a glued line guide is deleted with no prompt, the shape stays, the step is Delete, one Undo brings the guide and the hold back.
    let mut w = edit_window([1280.0, 900.0]);
    let (rectangle, glued) = crate::guides::rectangle_and_guide(&mut w);
    drag_with(&mut w, (7.0, 4.0), (4.8, 4.0), Modifiers::NONE);
    assert_eq!(crate::guides::held_to(&w, glued), vec![rectangle]);
    let point = add_point(&mut w, 2.0, 6.0);
    select_guides_by_type(&mut w);
    let mut both = vec![u64::from(glued), u64::from(point)];
    both.sort_unstable();
    assert_eq!(selected_guides(&w), both, "the glued line and the point");
    let place = bounds(&w, rectangle);
    let revision = w.state().session().revision();
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(points(&mut w).is_empty() && guides(&w).is_empty(), "both are deleted");
    assert_eq!(w.state().session().revision(), revision + 1, "one command");
    assert_eq!(next_undo(&w).as_deref(), Some("Delete"));
    assert_eq!(w.state().notice(), None, "no refusal");
    assert!(selected_guides(&w).is_empty());
    assert_eq!(bounds(&w, rectangle), place, "the rectangle stays where it is");
    undo(&mut w);
    assert_eq!((points(&mut w).len(), guides(&w).len()), (1, 1), "one Undo brings both back");
    assert_eq!(crate::guides::held_to(&w, glued), vec![rectangle], "and the hold");
}

#[test]
fn delete_of_a_selected_line_guide_is_one_step_named_delete_as_a_points_is() {
    // Census, step 1: a click selected the vertical line guide, Delete removed it, the Undo caption was Delete, one Ctrl+Z restored it.
    let mut w = edit_window([1280.0, 900.0]);
    let line = crate::guides::add_guide(&mut w, "vertical", 4.0);
    click_at(&mut w, 4.0, 6.5);
    assert_eq!(w.state().selected_guide_id(), Some(line), "the click selected the line guide");
    let revision = w.state().session().revision();
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(guides(&w).is_empty());
    assert_eq!(w.state().session().revision(), revision + 1, "one command");
    assert_eq!(next_undo(&w).as_deref(), Some("Delete"));
    undo(&mut w);
    assert_eq!(guides(&w).len(), 1, "one Ctrl+Z restores it");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A guide point at (2, 3) and a square dropped on it and held to it: the ids of the point and of the square.
fn point_and_square(w: &mut Window) -> (u32, u32) {
    let point = add_point(w, 2.0, 3.0);
    let page = page_id(w);
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": "square", "page": page, "x": 2.0396, "y": 3.0, "snap": true})).unwrap();
    let square = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    w.rest();
    assert!(near(middle(w, square).0, 2.0, 1e-9) && near(middle(w, square).1, 3.0, 1e-9), "{:?}", middle(w, square));
    (point, square)
}

#[test]
fn delete_of_a_point_a_square_is_held_to_removes_it_and_leaves_the_square_and_one_undo_brings_the_hold_back() {
    // Census: no prompt, the square stays at (2, 3), the step is Delete, one Ctrl+Z restores the point and a drag of it carries the square again.
    let mut w = edit_window([1280.0, 900.0]);
    let (point, square) = point_and_square(&mut w);
    select_guides_by_type(&mut w);
    assert_eq!(w.state().selected_guide_id(), Some(point));
    let revision = w.state().session().revision();
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(points(&mut w).is_empty(), "the point is gone");
    assert_eq!(w.state().session().revision(), revision + 1, "one command");
    assert_eq!(next_undo(&w).as_deref(), Some("Delete"));
    assert_eq!(w.state().notice(), None, "no refusal and no prompt");
    assert!(near(middle(&w, square).0, 2.0, 1e-9) && near(middle(&w, square).1, 3.0, 1e-9), "the square stays where it is");
    assert!(selected_guides(&w).is_empty());
    undo(&mut w);
    assert_eq!(points(&mut w).len(), 1, "one Ctrl+Z brings the point back");
    select_guides_by_type(&mut w);
    let (from, to) = (at(&w, 2.0, 3.0), at(&w, 3.0, 3.0));
    press_and_drag(&mut w, from, to);
    button(&mut w, to, false);
    w.rest();
    let moved = points(&mut w);
    let (mx, my) = middle(&w, square);
    assert!(near(mx, moved[0].1, 1e-9) && near(my, moved[0].2, 1e-9), "the square is held to it again and follows: {mx} {my} {moved:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn delete_of_a_held_point_and_a_free_line_removes_both_in_one_step() {
    let mut w = edit_window([1280.0, 900.0]);
    let (_, square) = point_and_square(&mut w);
    crate::guides::add_guide(&mut w, "horizontal", 8.0);
    select_guides_by_type(&mut w);
    assert_eq!(selected_guides(&w).len(), 2);
    let revision = w.state().session().revision();
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(points(&mut w).is_empty() && guides(&w).is_empty(), "both are gone");
    assert_eq!(w.state().session().revision(), revision + 1);
    assert_eq!(next_undo(&w).as_deref(), Some("Delete"));
    assert_eq!(w.state().notice(), None);
    assert!(near(middle(&w, square).0, 2.0, 1e-9));
}

/// A rectangle clear of the guides, then two guide points and a vertical line guide: the rectangle's id and the ids of the first point, the second point and the line.
fn rectangle_two_points_and_a_line(w: &mut Window) -> (u32, [u32; 3]) {
    let page = page_id(w);
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 6.0, "y": 5.0})).unwrap();
    let rectangle = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    w.rest();
    (rectangle, two_points_and_a_line(w))
}

fn select_shapes_and_guides(w: &mut Window) {
    run_command(w, "edit.selectByType", json!({"types": ["shape", "guide"]}));
}

#[test]
fn select_by_type_with_shapes_and_guides_selects_both_and_one_delete_removes_all_four_in_one_step() {
    // Census, step 2: Shapes and Guides ticked: the drawn rectangle, both points and the line selected together; one Delete, one step Delete; one Ctrl+Z restores them.
    let mut w = edit_window([1280.0, 900.0]);
    let (rectangle, ids) = rectangle_two_points_and_a_line(&mut w);
    let revision = w.state().session().revision();
    select_shapes_and_guides(&mut w);
    assert_eq!(w.state().selection(), &[rectangle], "the shape is selected");
    assert_eq!(selected_guides(&w), sorted(ids), "and the guides with it");
    assert_eq!(w.state().notice(), None);
    assert_eq!(w.state().session().revision(), revision, "no undo step");
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(crate::editing::shape_ids(&w).is_empty(), "all four are gone");
    assert_eq!(w.state().session().revision(), revision + 1, "one command");
    assert_eq!(next_undo(&w).as_deref(), Some("Delete"));
    assert!(w.state().selection().is_empty() && selected_guides(&w).is_empty());
    undo(&mut w);
    assert_eq!(crate::editing::shape_ids(&w).len(), 4, "one Ctrl+Z restores all four");
    assert_eq!((points(&mut w).len(), guides(&w).len()), (2, 1));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn deleting_a_shape_and_the_guide_it_is_held_to_together_restores_the_hold_with_one_undo() {
    let mut w = edit_window([1280.0, 900.0]);
    let (point, square) = point_and_square(&mut w);
    crate::guides::add_guide(&mut w, "horizontal", 8.0);
    select_shapes_and_guides(&mut w);
    assert_eq!(w.state().selection(), &[square]);
    assert_eq!(selected_guides(&w).len(), 2);
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(crate::editing::shape_ids(&w).is_empty());
    assert_eq!(next_undo(&w).as_deref(), Some("Delete"));
    undo(&mut w);
    w.state_mut().execute("guide.move", &json!({"id": point, "x": 3.0, "y": 3.0})).unwrap();
    w.rest();
    let (mx, my) = middle(&w, square);
    assert!(near(mx, 3.0, 1e-9) && near(my, 3.0, 1e-9), "the square is held to the restored point: {mx} {my}");
}

#[test]
fn a_shape_command_acts_on_the_shapes_of_a_mixed_selection_and_the_panes_say_how_many_objects() {
    let mut w = edit_window([1280.0, 900.0]);
    let (rectangle, _) = rectangle_two_points_and_a_line(&mut w);
    select_shapes_and_guides(&mut w);
    assert_eq!(w.state().selection_summary(), None, "the status bar gives no size for a mixed selection");
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
    assert!(w.query_by_label_contains("1 shape and 3 guides are selected").is_some(), "Size & Position says what is selected");
    assert!(w.state().pane_field_text("pane.size.x").is_none_or(str::is_empty));
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": false}));
    run_command(&mut w, "window.pane", json!({"pane": "shape_data", "shown": true}));
    assert!(w.query_by_label_contains("1 shape and 3 guides are selected").is_some(), "Shape Data says it too");
    // Duplicate copies the shapes of the selection and no guide.
    let before = crate::editing::shape_ids(&w).len();
    run_command(&mut w, "clipboard.duplicate", json!({}));
    assert_eq!(crate::editing::shape_ids(&w).len(), before + 1, "one copy of the rectangle {rectangle}, none of a guide");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_drag_of_one_of_several_selected_guides_moves_every_selected_guide_by_the_same_offset_in_one_step_named_move_objects() {
    // Census, step 3: two points and a vertical line selected, the first point dragged 1 in right: all three moved 1 in, one step. A line moves across its own direction only:
    // the along-the-line part of the offset (here 1 in up) moves the points and leaves the vertical line at the same height.
    let mut w = edit_window([1280.0, 900.0]);
    let [first, second, line] = two_points_and_a_line(&mut w);
    select_guides_by_type(&mut w);
    let revision = w.state().session().revision();
    let (from, to) = (at(&w, 2.0, 3.0), at(&w, 3.0, 4.0));
    press_and_drag(&mut w, from, to);
    assert_eq!(w.state().session().revision(), revision, "nothing is sent while the button is down");
    button(&mut w, to, false);
    w.rest();
    let now = points(&mut w);
    let place = |id: u32| now.iter().find(|p| p.0 == id).map(|p| (p.1, p.2)).unwrap();
    assert!(near(place(first).0, 3.0, 1e-2) && near(place(first).1, 4.0, 1e-2), "the point dragged: {now:?}");
    assert!(near(place(second).0, 6.0, 1e-2) && near(place(second).1, 2.0, 1e-2), "the other point by the same offset: {now:?}");
    assert!(near(guides(&w)[0].at, 9.0, 1e-2), "the vertical line by the horizontal part: {:?}", guides(&w));
    assert_eq!(w.state().session().revision(), revision + 1, "one command");
    assert_eq!(next_undo(&w).as_deref(), Some("Move Objects"));
    assert_eq!(selected_guides(&w), sorted([first, second, line]), "all three stay selected");
    undo(&mut w);
    let back = points(&mut w);
    assert!(near(back[0].1, 2.0, 1e-9) && near(back[1].1, 5.0, 1e-9) && near(guides(&w)[0].at, 8.0, 1e-9), "one Ctrl+Z puts all three back");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_drag_of_a_selected_line_among_several_moves_them_all_across_the_line_and_a_lone_drag_keeps_its_names() {
    let mut w = edit_window([1280.0, 900.0]);
    let [first, _, _] = two_points_and_a_line(&mut w);
    select_guides_by_type(&mut w);
    // The press is on the line at x = 8, high up where nothing else is; the drag goes 1 in right and 1 in down: only the horizontal part is read.
    let (from, to) = (at(&w, 8.0, 7.0), at(&w, 9.0, 6.0));
    press_and_drag(&mut w, from, to);
    button(&mut w, to, false);
    w.rest();
    assert!(near(guides(&w)[0].at, 9.0, 1e-2), "the line moved across: {:?}", guides(&w));
    let now = points(&mut w);
    assert!(near(now[0].1, 3.0, 1e-2) && near(now[0].2, 3.0, 1e-2), "the points by the horizontal part only: {now:?}");
    assert_eq!(next_undo(&w).as_deref(), Some("Move Objects"));
    assert_eq!(selected_guides(&w).len(), 3);
    // A lone line guide's drag is Set Pin and a lone point's is Move Objects, as before.
    undo(&mut w);
    click_at(&mut w, 6.0, 8.0);
    let lone = crate::guides::add_guide(&mut w, "vertical", 4.0);
    click_at(&mut w, 4.0, 7.0);
    assert_eq!(w.state().selected_guide_id(), Some(lone));
    let (from, to) = (at(&w, 4.0, 7.0), at(&w, 4.5, 7.0));
    press_and_drag(&mut w, from, to);
    button(&mut w, to, false);
    w.rest();
    assert_eq!(next_undo(&w).as_deref(), Some("Set Pin"));
    assert_ne!(first, lone);
}

#[test]
fn size_and_position_and_shape_data_say_how_many_guides_are_selected() {
    let mut w = edit_window([1280.0, 900.0]);
    two_points_and_a_line(&mut w);
    select_guides_by_type(&mut w);
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
    assert!(w.query_all_by_label("Size & Position").next().is_some(), "the title names no guide");
    assert!(w.query_by_label_contains("3 guides are selected").is_some(), "Size & Position says how many");
    for name in ["pane.size.x", "pane.size.y", "pane.size.width", "pane.size.height", "pane.size.angle"] {
        assert!(w.state().pane_field_text(name).is_none_or(str::is_empty), "{name} shows no one guide's value");
        assert!(!w.state().element(name).unwrap().enabled, "{name} takes no typing");
    }
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": false}));
    run_command(&mut w, "window.pane", json!({"pane": "shape_data", "shown": true}));
    assert!(w.query_all_by_label("Shape Data").next().is_some(), "the title names no guide");
    assert!(w.query_by_label_contains("3 guides are selected").is_some(), "Shape Data says how many");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Writes pictures of the window into the folder `GUIDE_POINT_FRAMES` names, when it names one, for a person to look at: the drag from the corner, the placed
/// point, the selected point with a square snapped to it and Size & Position, and that drag under way, in a wide and in a narrow window. Nothing is asserted.
#[test]
fn pictures_of_guide_points() {
    let Some(dir) = std::env::var_os("GUIDE_POINT_FRAMES") else { return };
    // The narrow window is zoomed out: at 100% the places the pictures use are off its drawing area.
    for (width, height, percent, tag) in [(1280.0_f32, 900.0_f32, 100, "wide"), (800.0, 600.0, 30, "narrow")] {
        let textures = Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let mut w = fast_window_with(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [width, height], textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": percent}));
        let shot = |w: &mut Window, name: &str| {
            w.advance(Duration::from_secs(1));
            // A number of frames and not `rest`: a drag under way asks for another frame every frame.
            w.run_steps(4);
            let frame = paint(w, &textures);
            save_png(&PathBuf::from(&dir).join(format!("{tag}-{name}.png")), frame);
        };
        let corner = element_center(&w, "canvas.ruler.corner");
        let to = at(&w, 2.0, 3.0);
        press_and_drag(&mut w, corner, to);
        shot(&mut w, "1-drag-from-corner");
        button(&mut w, to, false);
        w.rest();
        shot(&mut w, "2-placed-and-selected");
        click_at(&mut w, 2.0, 3.0);
        shot(&mut w, "3-placed-not-selected");
        let page = page_id(&w);
        w.state_mut().execute("shape.drop", &json!({"master": "square", "page": page, "x": 2.03, "y": 3.0, "snap": true})).unwrap();
        w.rest();
        select_guides_by_type(&mut w);
        run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
        shot(&mut w, "4-selected-with-square");
        let (from, to) = (at(&w, 2.0, 3.0), at(&w, 3.5, 2.0));
        press_and_drag(&mut w, from, to);
        shot(&mut w, "5-dragging-with-square");
        button(&mut w, to, false);
        w.rest();
        shot(&mut w, "6-moved");
    }
}

/// Writes pictures of the window into the folder `GUIDE_SELECT_FRAMES` names, when it names one, for a person to look at: several guides selected with Size & Position and Shape Data
/// open, and the same guides after a Delete while a shape is held to one of them (the shape stays), in a wide and in a narrow window. Nothing is asserted.
#[test]
fn pictures_of_several_guides_selected() {
    let Some(dir) = std::env::var_os("GUIDE_SELECT_FRAMES") else { return };
    for (width, height, percent, tag) in [(1280.0_f32, 900.0_f32, 100, "wide"), (800.0, 600.0, 30, "narrow")] {
        let textures = Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let mut w = fast_window_with(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [width, height], textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": percent}));
        let shot = |w: &mut Window, name: &str| {
            w.advance(Duration::from_secs(1));
            w.run_steps(4);
            let frame = paint(w, &textures);
            save_png(&PathBuf::from(&dir).join(format!("{tag}-{name}.png")), frame);
        };
        two_points_and_a_line(&mut w);
        shot(&mut w, "1-placed-nothing-selected");
        select_guides_by_type(&mut w);
        run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
        run_command(&mut w, "window.pane", json!({"pane": "shape_data", "shown": true}));
        shot(&mut w, "2-all-three-selected-with-the-panes");
        // A rectangle dropped with its left side near the line guide at 8 in is held to it: the Delete below removes the guides and the rectangle stays.
        let page = page_id(&w);
        w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 8.8, "y": 4.0, "snap": true})).unwrap();
        w.rest();
        select_guides_by_type(&mut w);
        key(&mut w, Key::Delete, Modifiers::NONE);
        shot(&mut w, "3-deleted-with-a-shape-held-to-one");
    }
}

/// Writes pictures of the window into the folder `GUIDE_SELECT_FRAMES` names, when it names one: a rectangle selected with two points and a line (Select by Type with Shapes and
/// Guides) and the panes that say so, then one of the points dragged, which carries the others with it, and the same after the button is let go, in a wide and in a narrow window.
/// Nothing is asserted.
#[test]
fn pictures_of_a_mixed_selection_and_of_guides_dragged_together() {
    let Some(dir) = std::env::var_os("GUIDE_SELECT_FRAMES") else { return };
    for (width, height, percent, tag) in [(1280.0_f32, 900.0_f32, 100, "wide"), (800.0, 600.0, 30, "narrow")] {
        let textures = Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let mut w = fast_window_with(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [width, height], textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": percent}));
        let shot = |w: &mut Window, name: &str| {
            w.advance(Duration::from_secs(1));
            w.run_steps(4);
            let frame = paint(w, &textures);
            save_png(&PathBuf::from(&dir).join(format!("{tag}-{name}.png")), frame);
        };
        rectangle_two_points_and_a_line(&mut w);
        select_shapes_and_guides(&mut w);
        run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
        run_command(&mut w, "window.pane", json!({"pane": "shape_data", "shown": true}));
        shot(&mut w, "4-shapes-and-guides-selected");
        let (from, to) = (at(&w, 2.0, 3.0), at(&w, 3.0, 4.0));
        press_and_drag(&mut w, from, to);
        shot(&mut w, "5-dragging-the-guides-together");
        button(&mut w, to, false);
        w.rest();
        shot(&mut w, "6-moved-together");
    }
}
