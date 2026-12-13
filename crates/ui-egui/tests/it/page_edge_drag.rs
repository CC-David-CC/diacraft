//! A Ctrl drag of the page's edge or corner with the Pointer Tool (`canvas/page_resize.rs`): what keeps the press, what cancels the drag, a refusal and Undo.
//! The window's fixture page is made 8 by 6 inches and fitted, so both paper edges show.

use diacraft_ui_egui::theme::select::BOX_MARGIN;
use egui::{Event, Modifiers, PointerButton, vec2};
use serde_json::{Value, json};

use crate::editing::{at, drag_with, edit_window, frame_of, shape_ids};
use crate::support::{Rest, Window, input, move_to, run_command};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-3
}

fn setup(w: &mut Window) -> Value {
    w.state_mut().execute("page.setup", &json!({})).unwrap()
}

/// An 8 by 6 inch page on view whole, with AutoConnect off: the window then looks at the page's shapes only when it is pressed or a shape is selected.
fn page_window() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "page.size", json!({"page": 1, "width": 8, "height": 6}));
    run_command(&mut w, "view.fitPage", json!({}));
    run_command(&mut w, "autoconnect.set", json!({"on": false}));
    w
}

/// A rectangle dropped by a command, which selects nothing.
fn drop_rectangle(w: &mut Window, x: f64, y: f64) -> u32 {
    let answer = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": y})).unwrap();
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

#[test]
fn a_ctrl_drag_from_the_edge_on_a_shape_no_one_selected_copies_it_though_the_window_had_not_looked_at_the_page() {
    let mut w = page_window();
    // The rectangle's middle on the page's right edge, dropped by a command: nothing is selected and the window has not read the page's shapes since.
    let id = drop_rectangle(&mut w, 8.0, 3.0);
    w.rest();
    assert!(w.state().selection().is_empty(), "a command selects nothing");
    let before = setup(&mut w);
    let revision = w.state().session().revision();

    drag_with(&mut w, (8.0, 3.0), (6.5, 4.5), Modifiers::COMMAND);
    assert_eq!(shape_ids(&w).len(), 2, "Ctrl and a drag on the shape copy it");
    assert_eq!(setup(&mut w), before, "the page keeps its size and its Auto Size");
    assert_eq!(w.state().session().revision(), revision + 1, "one command");
    let (x, _, width, _) = frame_of(&w, id);
    assert!(near(x + width / 2.0, 8.0), "the original stays where it was");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn ctrl_on_a_handle_round_several_shapes_at_the_page_edge_is_the_handles_and_leaves_the_page() {
    let mut w = page_window();
    let (a, b) = (drop_rectangle(&mut w, 5.0, 2.0), drop_rectangle(&mut w, 5.0, 4.0));
    // The handles round several shapes stand `BOX_MARGIN` points off their joint box: that box's right edge goes as far inside the page's right edge, so its
    // middle right handle lies on the edge and no shape is under it.
    let per_inch = f64::from(at(&w, 1.0, 0.0).x - at(&w, 0.0, 0.0).x);
    let (x, _, width, _) = frame_of(&w, a);
    let dx = 8.0 - f64::from(BOX_MARGIN) / per_inch - (x + width);
    run_command(&mut w, "shape.move", json!({"ids": [a, b], "dx": dx, "dy": 0.0, "page": 1}));
    run_command(&mut w, "edit.select", json!({"ids": [a, b]}));
    w.rest();
    let (_, low, _, _) = frame_of(&w, a);
    let (_, top, _, height) = frame_of(&w, b);
    let middle = (low + top + height) / 2.0;
    let before = setup(&mut w);

    drag_with(&mut w, (8.0, middle), (8.5, middle), Modifiers::COMMAND);
    assert_eq!(setup(&mut w), before, "the page keeps its size");
    assert_eq!(shape_ids(&w), [a, b], "no copy is made");
    let (_, _, stretched, _) = frame_of(&w, a);
    assert!(stretched > width + 0.1, "the handle stretched the shapes: {width} -> {stretched}");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn losing_the_window_focus_during_a_page_edge_drag_keeps_the_page() {
    let mut w = page_window();
    let before = setup(&mut w);
    let revision = w.state().session().revision();
    let (start, end) = (at(&w, 8.0, 2.0), at(&w, 7.0, 2.0));
    move_to(&mut w, start);
    input(&mut w, Event::PointerButton { pos: start, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::COMMAND });
    move_to(&mut w, end);
    w.step();
    assert!(w.state().element("canvas.resizePage").is_some(), "the drag is on");

    input(&mut w, Event::WindowFocused(false));
    input(&mut w, Event::PointerButton { pos: end, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::COMMAND });
    w.step();
    assert!(w.state().element("canvas.resizePage").is_none(), "the drag is over");
    assert_eq!(setup(&mut w), before);
    assert_eq!(w.state().session().revision(), revision, "nothing was sent");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_page_edge_drag_the_engine_refuses_keeps_the_page_and_says_why() {
    let mut w = page_window();
    // Auto Size on: the batch's first step turns it off, and the refusal of its second takes that back too.
    run_command(&mut w, "page.auto_size", json!({"page": 1, "on": true}));
    let id = drop_rectangle(&mut w, 4.0, 3.0);
    run_command(&mut w, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "PinX", "formula": "GUARD(4)"}));
    let before = setup(&mut w);
    assert_eq!(before["auto_size"], true);
    let revision = w.state().session().revision();

    // The left edge dragged an inch inwards would carry the shape an inch to the left, which the GUARD on its pin forbids.
    drag_with(&mut w, (0.0, 1.0), (1.0, 1.0), Modifiers::COMMAND);
    assert_eq!(setup(&mut w), before, "the page keeps its size and its Auto Size");
    assert_eq!(w.state().session().revision(), revision);
    let notice = w.state().notice().expect("the status bar says why").to_owned();
    assert!(notice.contains("GUARD"), "{notice}");
    let (x, _, width, _) = frame_of(&w, id);
    assert!(near(x + width / 2.0, 4.0));
}

#[test]
fn one_undo_takes_back_a_left_edge_drag_with_its_auto_size_and_its_carry() {
    let mut w = page_window();
    run_command(&mut w, "page.auto_size", json!({"page": 1, "on": true}));
    let id = drop_rectangle(&mut w, 3.0, 3.0);
    let before = setup(&mut w);

    drag_with(&mut w, (0.0, 1.0), (1.0, 1.0), Modifiers::COMMAND);
    let resized = setup(&mut w);
    assert!(near(resized["width"].as_f64().unwrap(), 7.0), "{resized}");
    assert_eq!(resized["auto_size"], false);
    let (x, _, width, _) = frame_of(&w, id);
    assert!(near(x + width / 2.0, 2.0), "the shape keeps its place on paper: one inch nearer the new left edge");
    assert_eq!(w.state().session().history().unwrap().next_undo_label(), Some("Resize page"));

    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(setup(&mut w), before, "the size and Auto Size come back together");
    let (x, _, width, _) = frame_of(&w, id);
    assert!(near(x + width / 2.0, 3.0));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A window that changes its size during the drag moves the paper on the screen, and the preview goes with the paper: the page is then what the preview showed. Wrong result caught: a
/// preview left where the paper was.
#[test]
fn the_preview_of_a_page_edge_drag_stays_on_the_paper_when_the_window_changes_its_size() {
    let mut w = page_window();
    let (start, end) = (at(&w, 8.0, 2.0), at(&w, 6.0, 2.0));
    move_to(&mut w, start);
    input(&mut w, Event::PointerButton { pos: start, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::COMMAND });
    move_to(&mut w, end);
    w.step();
    // The label of the size stands at the preview's right edge, which is 6 of the paper's 8 inches from its left.
    let paper = |w: &Window| w.state().canvas_report().page.unwrap();
    let off = |w: &Window| {
        let label = w.state().element("canvas.resizePage").expect("the drag is on").rect;
        label.left() - (paper(w).left() + paper(w).width() * 0.75)
    };
    assert!(off(&w).abs() < 1.0, "{}", off(&w));
    let before = paper(&w);
    w.set_size(vec2(1480.0, 1000.0));
    w.step();
    w.step();
    assert!((paper(&w).left() - before.left()).abs() > 50.0, "the paper moved with the window: {before:?} -> {:?}", paper(&w));
    assert!(off(&w).abs() < 1.0, "the preview went with it: it is {} points off", off(&w));

    input(&mut w, Event::PointerButton { pos: end, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::COMMAND });
    w.rest();
    let resized = setup(&mut w);
    assert!(near(resized["width"].as_f64().unwrap(), 6.0), "{resized}");
    assert_eq!(w.state().ui_panics(), 0);
}
