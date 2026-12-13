//! A shape's own ScreenTip: Insert, Text, ScreenTip edits its `Comment` cell, and the window's one tip widget shows it once the pointer has
//! rested on the shape. Not the gallery tile's tip, a threaded comment or a Shape Data prompt. A tip is found by what the frame paints.

use diacraft_engine::draw::screen_tip::MAX_BYTES;
use egui::{Key, Modifiers, Pos2};
use serde_json::{Value, json};

use crate::editing::{at, drag_tile_to, edit_window, key_without_waiting, shape_ids, type_text};
use crate::support::{Rest, TempDir, Window, move_to, press, run_command};

const SIZE: [f32; 2] = [1280.0, 900.0];

fn tip(w: &mut Window, id: u32) -> Value {
    w.state_mut().execute("shape.screen_tip", &json!({"page": 1, "id": id})).unwrap()["text"].clone()
}

/// Every text the last frame painted.
fn painted(w: &Window) -> Vec<String> {
    fn walk(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(t) => out.push(t.galley.text().to_owned()),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

fn shows(w: &Window, words: &str) -> bool {
    painted(w).iter().any(|text| text == words)
}

/// Frames of 1/60 s: `n` of them pass `n / 60` seconds of the window's time, which is what a tip waits in.
fn frames(w: &mut Window, n: usize) {
    for _ in 0..n {
        w.step();
    }
}

/// The pointer comes to `to` from a bare place of the page and rests there for about two seconds.
fn rest_at(w: &mut Window, to: Pos2) {
    let bare = at(w, 7.0, 3.0);
    move_to(w, bare);
    frames(w, 3);
    move_to(w, to);
    frames(w, 120);
}

/// A window with one rectangle at (4, 5) that holds the tip `Pump 3`, the pointer far from it and nothing selected.
fn with_a_tip() -> (Window, u32) {
    let mut w = edit_window(SIZE);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "shape.set_screen_tip", json!({"page": 1, "id": id, "text": "Pump 3"}));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    w.rest();
    (w, id)
}

#[test]
fn insert_screentip_opens_the_dialog_and_ok_writes_the_cell() {
    let mut w = edit_window(SIZE);
    run_command(&mut w, "window.tab", json!({"tab": "Insert"}));
    assert!(!w.state().element("ribbon.Insert.ScreenTip").unwrap().enabled);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    let before = w.state().session().history().unwrap().undo_len();
    assert!(w.state().element("ribbon.Insert.ScreenTip").unwrap().enabled);
    press(&mut w, "ribbon.Insert.ScreenTip");
    w.rest();
    assert_eq!(w.state().window_state()["screenTip"]["id"], id);
    press(&mut w, "screentip.text");
    type_text(&mut w, "Pressure check");
    assert_eq!(tip(&mut w, id), "");
    press(&mut w, "screentip.cancel");
    w.rest();
    assert_eq!(tip(&mut w, id), "");
    assert_eq!(w.state().session().history().unwrap().undo_len(), before);

    press(&mut w, "ribbon.Insert.ScreenTip");
    w.rest();
    press(&mut w, "screentip.text");
    type_text(&mut w, "Pressure check");
    press(&mut w, "screentip.ok");
    w.rest();
    assert_eq!(tip(&mut w, id), "Pressure check");
    assert_eq!(w.state().session().history().unwrap().undo_len(), before + 1);
    assert!(w.state().window_state()["screenTip"].is_null());
}

/// Cancel and Escape change nothing, and the button is greyed with several shapes selected as it is with none.
#[test]
fn escape_closes_the_dialog_with_no_change_and_several_shapes_leave_the_button_greyed() {
    let mut w = edit_window(SIZE);
    drag_tile_to(&mut w, "Rectangle", 3.0, 5.0);
    drag_tile_to(&mut w, "Rectangle", 6.0, 5.0);
    let ids = shape_ids(&w);
    run_command(&mut w, "edit.select", json!({ "ids": ids }));
    w.rest();
    run_command(&mut w, "window.tab", json!({"tab": "Insert"}));
    assert!(!w.state().element("ribbon.Insert.ScreenTip").unwrap().enabled, "two shapes are selected");
    assert!(w.state_mut().execute("window.screenTip", &json!({})).is_err(), "the command says why");
    run_command(&mut w, "edit.select", json!({"ids": [ids[0]]}));
    run_command(&mut w, "window.screenTip", json!({}));
    w.rest();
    assert_eq!(w.state().window_state()["screenTip"]["id"], ids[0]);
    let before = w.state().session().history().unwrap().undo_len();
    press(&mut w, "screentip.text");
    type_text(&mut w, "Never saved");
    key_without_waiting(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    assert!(w.state().window_state()["screenTip"].is_null(), "Escape closes the dialog");
    assert_eq!(tip(&mut w, ids[0]), "");
    assert_eq!(w.state().session().history().unwrap().undo_len(), before);
}

/// A shape whose `Comment` is `Pump 3` and the pointer resting on it show the tip `Pump 3`; with Show other ScreenTips off none; with the ScreenTip style
/// Don't show ScreenTips and Show other ScreenTips on, the tip. Wrong result caught: one setting governing every kind of tip.
#[test]
fn v18_a_shape_s_tip_obeys_show_other_screentips_and_not_the_style() {
    let (mut w, _) = with_a_tip();
    let shape = at(&w, 4.0, 5.0);
    rest_at(&mut w, shape);
    assert!(shows(&w, "Pump 3"), "{:?}", painted(&w));
    run_command(&mut w, "window.otherTips", json!({ "shown": false }));
    rest_at(&mut w, shape);
    assert!(!shows(&w, "Pump 3"), "Show other ScreenTips off");
    run_command(&mut w, "window.screentipStyle", json!({"style": "none"}));
    run_command(&mut w, "window.otherTips", json!({ "shown": true }));
    rest_at(&mut w, shape);
    assert!(shows(&w, "Pump 3"), "the style list does not govern it");
}

/// For the drawing: nothing before the pointer has rested 0.6 s, one tip at a time, gone with the pointer's leaving the shape, and none for a shape with no tip, with
/// AutoConnect off and nothing selected on a drawing just opened (no scene has been asked for yet).
#[test]
fn a_shape_s_tip_waits_for_the_rest_goes_with_the_pointer_and_needs_no_autoconnect() {
    let (mut w, id) = with_a_tip();
    run_command(&mut w, "view.autoConnect", json!({"on": false}));
    let dir = TempDir::new("screen-tip-hover");
    let path = dir.file("drawing.diacraft");
    run_command(&mut w, "file.save_as", json!({"path": path}));
    run_command(&mut w, "file.open", json!({"path": path}));
    assert!(w.state().selection().is_empty());
    let shape = at(&w, 4.0, 5.0);
    let bare = at(&w, 7.0, 3.0);
    move_to(&mut w, bare);
    frames(&mut w, 3);
    move_to(&mut w, shape);
    frames(&mut w, 20);
    assert!(!shows(&w, "Pump 3"), "not before the pointer has rested");
    frames(&mut w, 30);
    assert!(shows(&w, "Pump 3"), "after 0.6 s");
    move_to(&mut w, bare);
    frames(&mut w, 3);
    assert!(!shows(&w, "Pump 3"), "gone when the pointer leaves the shape");
    // A shape that has no tip shows none: the empty text clears the tip.
    run_command(&mut w, "shape.set_screen_tip", json!({"page": 1, "id": id, "text": ""}));
    rest_at(&mut w, shape);
    assert!(!shows(&w, "Pump 3"), "the tip was cleared");
}

/// A click closes a tip, as it does a ribbon control's, and the next rest on the shape shows it again.
#[test]
fn a_click_on_the_shape_takes_its_tip_away_and_a_new_rest_shows_it_again() {
    let (mut w, _) = with_a_tip();
    let shape = at(&w, 4.0, 5.0);
    rest_at(&mut w, shape);
    assert!(shows(&w, "Pump 3"));
    crate::support::click(&mut w, shape);
    frames(&mut w, 20);
    assert!(!shows(&w, "Pump 3"), "a click");
    rest_at(&mut w, shape);
    assert!(shows(&w, "Pump 3"), "after the pointer has left and come back");
}

#[test]
fn confirming_the_shown_prefix_does_not_replace_a_longer_imported_tip() {
    let mut w = edit_window(SIZE);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "shape.set_screen_tip", json!({"page": 1, "id": id, "text": "old tip"}));
    // The workbook cell can already contain more than the size the dialog is willing to edit.
    let long = "é".repeat(MAX_BYTES / 2 + 100);
    run_command(&mut w, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Comment", "formula": format!("=\"{long}\"")}));
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    let before = w.state().session().history().unwrap().undo_len();
    run_command(&mut w, "window.screenTip", json!({}));
    assert_eq!(w.state().window_state()["screenTip"]["truncated"], true);
    press(&mut w, "screentip.ok");
    w.rest();
    assert_eq!(w.state().session().history().unwrap().undo_len(), before);
    let read = w.state_mut().execute("shape.screen_tip", &json!({"page": 1, "id": id})).unwrap();
    assert_eq!(read["truncated"], true);
}

/// A tip a file holds with lines ended by a carriage return and a line feed shows as lines, and the dialog edits it: the dialog sends line feeds, which the engine takes where
/// it refuses a carriage return.
#[test]
fn a_tip_with_carriage_returns_shows_as_lines_and_the_dialog_edits_it() {
    let (mut w, id) = with_a_tip();
    run_command(&mut w, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Comment", "formula": "=\"Line one\"&CHAR(13)&CHAR(10)&\"Line two\""}));
    let shape = at(&w, 4.0, 5.0);
    rest_at(&mut w, shape);
    assert!(shows(&w, "Line one\nLine two"), "{:?}", painted(&w));
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    run_command(&mut w, "window.screenTip", json!({}));
    w.rest();
    assert_eq!(w.state().window_state()["screenTip"]["text"], "Line one\nLine two");
    press(&mut w, "screentip.text");
    type_text(&mut w, " checked");
    press(&mut w, "screentip.ok");
    w.rest();
    assert!(w.state().window_state()["screenTip"].is_null(), "{}", w.state().window_state()["screenTip"]);
    let text = tip(&mut w, id);
    let text = text.as_str().unwrap_or_default();
    assert!(text.contains("checked") && text.contains('\n') && !text.contains('\r'), "{text:?}");
}

/// OK on a tip the engine refuses keeps the dialog open with the engine's words, and changes nothing: a `Comment` held by GUARD.
#[test]
fn a_refused_tip_keeps_the_dialog_open_with_the_reason() {
    let (mut w, id) = with_a_tip();
    run_command(&mut w, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Comment", "formula": "=GUARD(\"Pump 3\")"}));
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    let before = w.state().session().history().unwrap().undo_len();
    run_command(&mut w, "window.screenTip", json!({}));
    w.rest();
    press(&mut w, "screentip.text");
    type_text(&mut w, " and 4");
    press(&mut w, "screentip.ok");
    w.rest();
    let state = w.state().window_state()["screenTip"].clone();
    assert!(state["error"].as_str().is_some_and(|words| words.contains("GUARD")), "{state}");
    assert_eq!(tip(&mut w, id), "Pump 3");
    assert_eq!(w.state().session().history().unwrap().undo_len(), before);
    press(&mut w, "screentip.cancel");
    w.rest();
    assert!(w.state().window_state()["screenTip"].is_null());
}

/// A text past the cap greys OK and says why: the box counts characters, and the cap is in bytes.
#[test]
fn a_text_past_the_cap_greys_ok_and_says_why() {
    let (mut w, id) = with_a_tip();
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    run_command(&mut w, "window.screenTip", json!({}));
    w.rest();
    press(&mut w, "screentip.text");
    type_text(&mut w, &"é".repeat(MAX_BYTES / 2));
    assert!(!w.state().element("screentip.ok").unwrap().enabled, "past {MAX_BYTES} bytes");
    assert!(shows(&w, &format!("A ScreenTip is at most {MAX_BYTES} bytes.")), "{:?}", painted(&w));
    key_without_waiting(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    assert_eq!(tip(&mut w, id), "Pump 3");
}

/// The dialog comes to rest after its text changed by many lines: the card takes a few frames to its new size and its place.
fn settle(w: &mut Window) {
    frames(w, 12);
    w.rest();
}

/// Opens the dialog on the shape selected.
fn open_dialog(w: &mut Window) {
    w.state_mut().execute("window.screenTip", &json!({})).unwrap();
    settle(w);
}

/// A tip of a hundred short lines, pasted or held by a file, scrolls in its box: the text, OK and Cancel stay in the window, and OK keeps every line. Wrong result caught: a box
/// that grows with its text pushes the buttons out of the window.
#[test]
fn a_tip_of_many_lines_scrolls_in_its_box_and_the_buttons_stay_in_the_window() {
    let inside = |w: &Window, what: &str| {
        let screen = w.ctx.content_rect();
        for name in ["screentip.text", "screentip.ok", "screentip.cancel"] {
            let rect = w.state().element(name).unwrap().rect;
            assert!(screen.contains_rect(rect), "{what}: {name} at {rect:?} is outside {screen:?}");
        }
    };
    let (mut w, id) = with_a_tip();
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    run_command(&mut w, "window.screenTip", json!({}));
    w.rest();
    press(&mut w, "screentip.text");
    key_without_waiting(&mut w, Key::A, Modifiers::COMMAND);
    let lines = (1..=100).map(|n| format!("Step {n}")).collect::<Vec<_>>().join("\n");
    w.input_mut().events.push(egui::Event::Paste(lines.clone()));
    settle(&mut w);
    assert_eq!(w.state().window_state()["screenTip"]["text"], lines.as_str());
    inside(&w, "pasted");
    press(&mut w, "screentip.ok");
    w.rest();
    assert!(w.state().window_state()["screenTip"].is_null(), "OK was pressed");
    assert_eq!(tip(&mut w, id), lines.as_str());
    // Opened again on the long tip, and in a low window.
    open_dialog(&mut w);
    inside(&w, "opened again");
    w.set_size(egui::vec2(700.0, 320.0));
    settle(&mut w);
    inside(&w, "in a low window");
    press(&mut w, "screentip.cancel");
    w.rest();
    assert!(w.state().window_state()["screenTip"].is_null(), "Cancel was pressed");
}

/// Pictures of the ScreenTip dialog with a short tip and with a long one, written to the folder `SCREEN_TIP_SHOTS` names, for a person to look at.
#[test]
#[ignore = "writes pictures of the ScreenTip dialog to SCREEN_TIP_SHOTS"]
fn a_look_at_the_screentip_dialog() {
    let dir = std::path::PathBuf::from(std::env::var_os("SCREEN_TIP_SHOTS").expect("SCREEN_TIP_SHOTS names the folder to write to"));
    let textures = crate::stencils::Textures::default();
    let session = diacraft_testkit::fixtures::landscape_session();
    let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window_with(app, SIZE, textures.clone());
    w.rest();
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    let long = (1..=100).map(|n| format!("Step {n}")).collect::<Vec<_>>().join("\n");
    for (name, text) in [("1-short.png", "Pump 3"), ("2-long.png", long.as_str())] {
        run_command(&mut w, "shape.set_screen_tip", json!({"page": 1, "id": id, "text": text}));
        run_command(&mut w, "edit.select", json!({"ids": [id]}));
        open_dialog(&mut w);
        crate::stencils::save_png(&dir.join(name), crate::stencils::paint(&w, &textures));
        press(&mut w, "screentip.cancel");
        w.rest();
    }
}
