//! The window's half of the worked pattern for one catalogued master (plan 0.2.6): the Basic Flowchart's Decision as a person walks it. A new drawing whose template leaves
//! the family closed, More Shapes, a search by a keyword, a drag onto a US page and onto a metric one, a handle's drag, the shape's own Properties item and the Shape Data window, a choice and a
//! new choice of a variable list, undo and redo, Ctrl+S, and the file read again. The engine's half, in all three formats, is `stencil_pattern` of the engine's tests; each part has tests of its
//! own and is not repeated here (`stencils` and `stencil_lazy`: More Shapes and the search; `stencil_meta`: the menu; `shape_data`: the pane; `saving`: the dialogs).
//!
//! **A batch task copies this file for a master of its own**; the engine's file says which fields of the clean spec it may claim.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use egui::{Key, Modifiers};
use serde_json::{Value, json};

use crate::editing::{at, drag_tile_to, drag_with, edit_window, key, type_text};
use crate::saving::{ctrl, window_with_save};
use crate::stencil_files::rows;
use crate::support::{Rest, TempDir, Window, click, move_to, run_command};

const FAMILY: &str = "Basic Flowchart";
const KEYWORD: &str = "branch";
const TILE: &str = "shapes.tile.Decision";
/// The Decision's master identity for each unit, US then metric: its `UniqueID` and `BaseID`.
const IDENTITIES: [&str; 2] = ["{D1AC0002-0001-4000-8000-000000000002}", "{D1AC0002-0002-4000-8000-000000000002}"];
const MM25: f64 = 25.0 / 25.4;
const MM15: f64 = 15.0 / 25.4;

fn hit(w: &mut Window, name: &str) {
    let to = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, to);
    w.rest();
}

fn right_click(w: &mut Window, x: f64, y: f64) {
    let pos = at(w, x, y);
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

/// The search box emptied, the keyword typed and Enter, so that the Decision's tile is on view. The keyword may also find a legitimate master in
/// another family (an ornament's search words hold it), so what is checked is the Decision's own family heading and master key, never a global count.
fn find_the_decision(w: &mut Window) {
    // Stop search while the results are on view, else the box's cross.
    if w.state().window_state()["stencil"] == "search" {
        hit(w, "shapes.search.button");
    } else if w.state().element("shapes.filter.clear").is_some() {
        hit(w, "shapes.filter.clear");
    }
    hit(w, "shapes.filter");
    type_text(w, KEYWORD);
    key(w, Key::Enter, Modifiers::NONE);
    assert!(w.state().element(&format!("shapes.group.{FAMILY}")).is_some(), "the Decision's family heads its results");
    let tile = w.state().element("shapes.tileId.decision").or_else(|| w.state().element(TILE));
    assert!(tile.is_some_and(|e| e.enabled), "the Decision's tile is on view and works");
}

fn page_ids(w: &Window) -> Vec<u32> {
    w.state().session().document().unwrap().pages.iter().map(|p| p.id).collect()
}

fn shapes(w: &Window, page: usize) -> Vec<u32> {
    w.state().session().document().unwrap().pages.get(page).unwrap().shapes.iter().map(|s| s.id).collect()
}

/// The instance's master, by the stable identity the drawing gives it: its `UniqueID` and `BaseID`, so that a master of the same name
/// in another family cannot stand for the Decision.
#[track_caller]
fn assert_identity(w: &Window, page: usize, id: u32, want: &str) {
    let doc = w.state().session().document().unwrap();
    let shape = doc.pages.get(page).unwrap().shapes.iter().find(|s| s.id == id).unwrap();
    let master = doc.master(shape.master.expect("an instance of a master")).unwrap();
    // The `UniqueID` is a GUID of its own, and the identity of the units is the `BaseID`'s.
    assert!(master.unique_id.as_deref().is_some_and(|unique| unique != want), "UniqueID: {:?}", master.unique_id);
    assert_eq!(master.raw.get("BaseID"), Some(want), "BaseID");
}

/// The width and height of shape `id` on the page at place `page`, in inches.
fn size(w: &Window, page: usize, id: u32) -> (f64, f64) {
    let frame = diacraft_engine::draw::shape_frame(w.state().session().document().unwrap(), page_ids(w)[page], id).unwrap();
    (frame.width, frame.height)
}

#[track_caller]
fn assert_size(w: &Window, page: usize, id: u32, want: (f64, f64)) {
    let got = size(w, page, id);
    assert!((got.0 - want.0).abs() < 1e-9 && (got.1 - want.1).abs() < 1e-9, "{got:?} for {want:?}");
}

/// The shape's connection points as shares of its box, sorted: the middles of the sides, wherever its size has gone.
#[track_caller]
fn assert_sides(w: &Window, page: usize, id: u32) {
    let doc = w.state().session().document().unwrap();
    let (frame, points) = (
        diacraft_engine::draw::shape_frame(doc, page_ids(w)[page], id).unwrap(),
        diacraft_engine::draw::connection_points(doc, page_ids(w)[page], id),
    );
    let mut got: Vec<(f64, f64)> = points.iter().map(|p| ((p.x - frame.x) / frame.width, (p.y - frame.y) / frame.height)).collect();
    got.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let want = [(0.0, 0.5), (0.5, 0.0), (0.5, 1.0), (1.0, 0.5)];
    assert!(got.len() == 4 && got.iter().zip(want).all(|(g, w)| (g.0 - w.0).abs() < 1e-8 && (g.1 - w.1).abs() < 1e-8), "{got:?}");
}

fn field(w: &mut Window, page: usize, id: u32, row: &str) -> Value {
    let page = page_ids(w)[page];
    let answer = w.state_mut().execute("shapedata.list", &json!({"id": id, "page": page})).unwrap();
    answer["fields"].as_array().unwrap().iter().find(|f| f["row"] == row).unwrap().clone()
}

fn status(w: &mut Window, id: u32) -> (String, String) {
    let status = field(w, 0, id, "Status");
    (status["shown"].as_str().unwrap().to_owned(), status["format"].as_str().unwrap().to_owned())
}

/// Walks the window from a drawing that has the family closed to a saved file holding two Decisions, and gives the file back.
pub(crate) fn walk_and_save() -> (TempDir, PathBuf, [u32; 2]) {
    let dir = TempDir::new("pattern");
    let target = dir.file("decision.diacraft");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let mut w = window_with_save(&target, &asked);
    run_command(&mut w, "file.new", json!({"template":"c4_diagram"}));
    assert!(!rows(&mut w).contains(&FAMILY.to_owned()), "the template leaves the family closed");

    // More Shapes, the category, the family: not checked as open, then it has a title row once and is the one on view.
    hit(&mut w, "shapes.more");
    hit(&mut w, "shapes.category.Flowchart");
    assert!(w.state().element(&format!("shapes.open.{FAMILY}")).is_none(), "not open yet");
    hit(&mut w, &format!("shapes.more.{FAMILY}"));
    assert_eq!(w.state().window_state()["stencil"], "flowchart");
    // More Shapes stays open after the choice: Escape closes it before the search and the drags.
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(rows(&mut w).iter().filter(|n| *n == FAMILY).count(), 1);

    // On the US page: found by the keyword and dragged on.
    find_the_decision(&mut w);
    drag_tile_to(&mut w, "Decision", 4.0, 5.0);
    let us = shapes(&w, 0)[0];
    assert_identity(&w, 0, us, IDENTITIES[0]);
    assert_size(&w, 0, us, (1.0, 0.75));
    assert_sides(&w, 0, us);

    // On a metric page: the same tile drops the metric size.
    run_command(&mut w, "page.add", json!({}));
    let metric_page = page_ids(&w)[1];
    run_command(&mut w, "page.scale", json!({"page": metric_page, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
    run_command(&mut w, "page.select", json!({"id": metric_page}));
    find_the_decision(&mut w);
    drag_tile_to(&mut w, "Decision", 4.0, 5.0);
    let metric = shapes(&w, 1)[0];
    assert_identity(&w, 1, metric, IDENTITIES[1]);
    assert_size(&w, 1, metric, (MM25, MM15));
    assert_sides(&w, 1, metric);
    let first_page = page_ids(&w)[0];
    run_command(&mut w, "page.select", json!({"id": first_page}));

    // A handle: the east one of the US shape is dragged out, and the points go with the box. One step back and one forward.
    run_command(&mut w, "edit.select", json!({"ids": [us]}));
    drag_with(&mut w, (4.5, 5.0), (5.8, 5.0), Modifiers::NONE);
    let wide = size(&w, 0, us);
    assert!(wide.0 > 1.5 && (wide.1 - 0.75).abs() < 1e-9, "only the width grew: {wide:?}");
    assert_sides(&w, 0, us);
    // The preceding canvas drag gave the drawing the keyboard.
    key(&mut w, Key::Z, ctrl());
    assert_size(&w, 0, us, (1.0, 0.75));
    assert_sides(&w, 0, us);
    key(&mut w, Key::Y, ctrl());
    assert_size(&w, 0, us, wide);

    // The shape's own Properties item opens the Shape Data window, where a value is typed, a choice is picked and a new one is added.
    right_click(&mut w, 4.2, 5.0);
    hit(&mut w, "menu.ShapeAction.Row_1");
    assert_eq!(w.state().window_state()["panes"], json!([["shape_data"]]));
    hit(&mut w, "pane.data.Owner");
    type_text(&mut w, "Ada");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(field(&mut w, 0, us, "Owner")["value"], "Ada");
    let choices = ";Not Started;In Progress;Completed;Deferred;Waiting on Input";
    hit(&mut w, "pane.data.Status");
    hit(&mut w, "pane.data.Status.item.1");
    assert_eq!(status(&mut w, us), ("In Progress".to_owned(), choices.to_owned()));
    hit(&mut w, "pane.data.Status");
    hit(&mut w, "pane.data.Status.new");
    type_text(&mut w, "Blocked");
    key(&mut w, Key::Enter, Modifiers::NONE);
    let added = format!("{choices};Blocked");
    assert_eq!(status(&mut w, us), ("Blocked".to_owned(), added.clone()));
    key(&mut w, Key::Z, ctrl());
    assert_eq!(status(&mut w, us), ("In Progress".to_owned(), choices.to_owned()), "one step takes the new choice and the value back");
    key(&mut w, Key::Y, ctrl());
    assert_eq!(status(&mut w, us), ("Blocked".to_owned(), added));
    assert_size(&w, 0, us, wide);

    // Saved with Ctrl+S.
    assert!(w.state().is_dirty());
    key(&mut w, Key::S, ctrl());
    w.rest();
    assert!(!w.state().is_dirty() && target.exists(), "{:?}", w.state().notice());
    assert_eq!(asked.lock().unwrap().as_slice(), ["Drawing2.diacraft"], "the template made the second drawing");
    assert_eq!(w.state().ui_panics(), 0);
    (dir, target, [us, metric])
}

/// The window that reads the file again shows the family open, both sizes, the points on the boxes, the edited data and nothing unsaved.
#[test]
fn the_decision_is_chosen_edited_saved_and_read_again_in_the_window() {
    let (_dir, path, [us, metric]) = walk_and_save();
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "file.open", json!({ "path": path }));
    assert!(!w.state().is_dirty());
    assert!(rows(&mut w).contains(&FAMILY.to_owned()), "the family the person opened is open again");
    assert!(size(&w, 0, us).0 > 1.5);
    assert_size(&w, 1, metric, (MM25, MM15));
    assert_identity(&w, 0, us, IDENTITIES[0]);
    assert_identity(&w, 1, metric, IDENTITIES[1]);
    assert_sides(&w, 0, us);
    assert_sides(&w, 1, metric);
    assert_eq!(field(&mut w, 0, us, "Owner")["value"], "Ada");
    assert_eq!(status(&mut w, us).0, "Blocked");
    assert_eq!(field(&mut w, 1, metric, "Owner")["value"], "");
    // The pane shows the edited fields of the shape selected in the drawing read again.
    run_command(&mut w, "edit.select", json!({"ids": [us]}));
    run_command(&mut w, "window.pane", json!({"pane": "shape_data", "shown": true}));
    assert!(w.state().element("pane.data.Status").is_some());
    assert_eq!(w.state().ui_panics(), 0);
}
