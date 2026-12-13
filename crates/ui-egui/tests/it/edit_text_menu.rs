//! Edit Text (item 8): the shape menu's row after Add Comment, and the window
//! command `window.editText` behind it, open a shape's text as a double click and F2 do. The row is quiet for a text that is locked (`LockTextEdit`),
//! and the command with no `id` is refused for nothing or several shapes selected. The pointer is given
//! to the window as a person's would be, and what is checked is the text box that opens and the text the shape holds after it.

use diacraft_doc::{CellAddr, CellEdit, Owner, SheetRef, Value, WriteOrigin};
use diacraft_engine::draw::shown_text_view;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::ribbon::spec::{CANVAS_MENU, LANE_MENU, PHASE_MENU};
use egui::{Event, Key, Modifiers, Pos2};
use serde_json::json;

use crate::editing::{at, click_at, drag_tile_to, edit_window, key, shape_ids, type_text};
use crate::support::{Rest, Window, fast_window, move_to, press, run_command};

fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn page_of(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

/// The characters shape `id` of the first page shows.
fn text_of(w: &Window, id: u32) -> String {
    shown_text_view(w.state().session().document().unwrap(), page_of(w), id).unwrap().chars
}

/// Two rectangles dropped from the Shapes window, at (3, 5) and (7, 5) inches.
fn two_rectangles(w: &mut Window) -> (u32, u32) {
    drag_tile_to(w, "Rectangle", 3.0, 5.0);
    drag_tile_to(w, "Rectangle", 7.0, 5.0);
    let ids = shape_ids(w);
    assert_eq!(ids.len(), 2, "two rectangles: {ids:?}");
    (ids[0], ids[1])
}

/// Sets `LockTextEdit` of shape `id` to `formula` through the ShapeSheet's command (the shape must hold the cell already: [`locked_rectangle`]).
fn lock_text(w: &mut Window, id: u32, formula: &str) {
    run_command(w, "sheet.set_cell", json!({"id": id, "page": page_of(w), "cell": "LockTextEdit", "formula": formula}));
}

/// A window at 100% zoom on a new drawing with one rectangle at (4, 5) inches whose `LockTextEdit` is 1. The cell is written into the document before the window
/// opens: a rectangle's sheet has no Protection row that `sheet.set_cell` could write until it holds one.
fn locked_rectangle() -> (Window, u32) {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let dropped = session.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 4.0, "y": 5.0})).unwrap();
    let id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    session
        .edit("test: lock the text", |d| {
            let at = d.find_shape(Owner::Page(page), id).unwrap();
            d.write_cell(&SheetRef::Shape(at), &CellAddr::direct("LockTextEdit"), CellEdit::Value(Value::from_text("1")), WriteOrigin::Automation)
                .map(|_| ())
                .map_err(|e| diacraft_engine::EngineError::Failed { cmd: "test".into(), msg: e.to_string() })
        })
        .unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    (w, id)
}

/// Both menus hold Edit Text right after Add Comment ("... Add Comment, Edit Text, Data ..."), running `window.editText`.
#[test]
fn the_shape_and_lane_menus_hold_edit_text_after_add_comment() {
    for (name, menu) in [("CANVAS_MENU", CANVAS_MENU), ("LANE_MENU", LANE_MENU), ("PHASE_MENU", PHASE_MENU)] {
        let at = menu.iter().position(|c| c.id == "CanvasAddComment").unwrap_or_else(|| panic!("{name} has no Add Comment"));
        let row = menu.get(at + 1).unwrap_or_else(|| panic!("{name} ends at Add Comment"));
        assert_eq!((row.id, row.label, row.command), ("CanvasEditText", "Edit Text", Some("window.editText")), "{name}");
    }
}

/// A right click on a lone rectangle and Edit Text opens the rectangle's text, as F2 does: what is typed is its text, and one undo takes it back.
#[test]
fn the_shape_menu_edit_text_row_opens_the_text_of_the_shape() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    let on_shape = at(&w, 4.0, 5.0);
    right_click(&mut w, on_shape);
    assert!(is_enabled(&w, "menu.CanvasEditText"), "Edit Text is a live row of the shape's menu");
    press(&mut w, "menu.CanvasEditText");
    w.rest();
    assert_eq!(w.state().edited_text_shape(), Some(id), "the text box is open over the rectangle");
    let revision = w.state().session().revision();
    type_text(&mut w, "Pump");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().edited_text_shape(), None, "Escape ends the edit");
    assert_eq!(text_of(&w, id), "Pump");
    assert_eq!(w.state().session().revision(), revision + 1, "one edit, one step");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(text_of(&w, id), "");
}

/// The command does what the row does: with no `id` it opens the one shape selected, and with an `id` that shape, which it selects. Several shapes
/// selected and no `id` is refused in words, and so is a shape the page does not have.
#[test]
fn window_edit_text_opens_the_shape_selected_or_the_one_named() {
    let mut w = edit_window([1280.0, 900.0]);
    let (a, b) = two_rectangles(&mut w);
    run_command(&mut w, "edit.select", json!({"ids": [a]}));
    run_command(&mut w, "window.editText", json!({}));
    assert_eq!(w.state().edited_text_shape(), Some(a), "the one shape selected");
    key(&mut w, Key::Escape, Modifiers::NONE);
    run_command(&mut w, "window.editText", json!({"id": b}));
    assert_eq!(w.state().edited_text_shape(), Some(b), "the shape named");
    assert_eq!(w.state().selection(), [b], "and it is selected, as a double click selects it");
    key(&mut w, Key::Escape, Modifiers::NONE);
    run_command(&mut w, "edit.select", json!({"ids": [a, b]}));
    let several = w.state_mut().execute("window.editText", &json!({})).unwrap_err().to_string();
    assert!(several.contains("several shapes"), "{several}");
    assert_eq!(w.state().edited_text_shape(), None);
    let missing = w.state_mut().execute("window.editText", &json!({"id": 999})).unwrap_err().to_string();
    assert!(missing.contains("999"), "{missing}");
    run_command(&mut w, "edit.select", json!({"ids": []}));
    let nothing = w.state_mut().execute("window.editText", &json!({})).unwrap_err().to_string();
    assert!(nothing.contains("nothing is selected"), "{nothing}");
    assert!(w.state_mut().execute("window.editText", &json!({"id": "a"})).is_err(), "an id that is not a whole number");
    assert!(w.state_mut().execute("window.editText", &json!({"shape": a})).is_err(), "an unknown key");
}

/// With two rectangles selected, a right click on one and Edit Text opens the text of the one right-clicked.
#[test]
fn edit_text_in_the_menu_of_two_shapes_opens_the_one_right_clicked() {
    let mut w = edit_window([1280.0, 900.0]);
    let (a, b) = two_rectangles(&mut w);
    run_command(&mut w, "edit.select", json!({"ids": [a, b]}));
    let on_b = at(&w, 7.0, 5.0);
    right_click(&mut w, on_b);
    assert_eq!(w.state().selection().len(), 2, "the right click keeps both selected");
    assert!(is_enabled(&w, "menu.CanvasEditText"), "Edit Text is live for the shape right-clicked");
    press(&mut w, "menu.CanvasEditText");
    w.rest();
    assert_eq!(w.state().edited_text_shape(), Some(b), "the text of the rectangle right-clicked");
}

/// A rectangle whose text is locked (`LockTextEdit` 1, or TRUE): the row is quiet, and the command refuses in words and opens nothing.
#[test]
fn edit_text_is_quiet_for_a_locked_text() {
    for formula in ["1", "TRUE"] {
        let (mut w, id) = locked_rectangle();
        lock_text(&mut w, id, formula);
        let on_shape = at(&w, 4.0, 5.0);
        right_click(&mut w, on_shape);
        assert!(!is_enabled(&w, "menu.CanvasEditText"), "Edit Text is quiet for a locked text ({formula})");
        key(&mut w, Key::Escape, Modifiers::NONE);
        run_command(&mut w, "edit.select", json!({"ids": [id]}));
        let refused = w.state_mut().execute("window.editText", &json!({})).unwrap_err().to_string();
        assert!(refused.contains("locked"), "{refused}");
        let named = w.state_mut().execute("window.editText", &json!({"id": id})).unwrap_err().to_string();
        assert!(named.contains("locked"), "{named}");
        w.rest();
        assert_eq!(w.state().edited_text_shape(), None, "no text box opened ({formula})");
        // Unlocked again, the row is live.
        lock_text(&mut w, id, "0");
        right_click(&mut w, on_shape);
        assert!(is_enabled(&w, "menu.CanvasEditText"), "Edit Text is live again ({formula})");
    }
}

/// A connector holds text as any shape does (R7 says nothing of one-dimensional shapes): the command opens a connector's text.
#[test]
fn window_edit_text_opens_a_connectors_text() {
    let mut w = edit_window([1280.0, 900.0]);
    let page = page_of(&w);
    let added = w
        .state_mut()
        .execute("connector.add", &json!({"page": page, "from": {"x": 2.0, "y": 3.0}, "to": {"x": 6.0, "y": 3.0}}))
        .unwrap_or_else(|e| panic!("connector.add failed: {e}"));
    let id = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
    w.rest();
    run_command(&mut w, "window.editText", json!({"id": id}));
    assert_eq!(w.state().edited_text_shape(), Some(id));
    type_text(&mut w, "flow");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(text_of(&w, id), "flow");
}

// ---- A locked text opens by no way in (owner ruling Q33 (a), 2026-11-29) -----------------------------------------------------------

/// The locked rectangle of [`locked_rectangle`] with the text "Quillet", selected.
fn locked_quillet() -> (Window, u32) {
    let (mut w, id) = locked_rectangle();
    let page = page_of(&w);
    run_command(&mut w, "shape.set_text", json!({"id": id, "page": page, "text": "Quillet"}));
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    assert_eq!(w.state().selection(), [id]);
    (w, id)
}

/// What every way in to a locked text leaves: no box open, the status bar saying why, and the text as it was.
fn refused(w: &Window, id: u32, how: &str) {
    assert_eq!(w.state().edited_text_shape(), None, "{how} opened no box");
    assert!(w.state().notice().is_some_and(|n| n.contains("locked")), "{how}: the status bar says why: {:?}", w.state().notice());
    assert_eq!(text_of(w, id), "Quillet", "{how} left the text");
}

#[test]
fn f2_on_a_locked_text_opens_no_box() {
    let (mut w, id) = locked_quillet();
    key(&mut w, Key::F2, Modifiers::NONE);
    refused(&w, id, "F2");
}

#[test]
fn a_double_click_on_a_locked_text_opens_no_box() {
    let (mut w, id) = locked_quillet();
    click_at(&mut w, 4.0, 5.0);
    click_at(&mut w, 4.0, 5.0);
    refused(&w, id, "a double click");
}

#[test]
fn typing_on_a_locked_text_opens_no_box() {
    let (mut w, id) = locked_quillet();
    type_text(&mut w, "x");
    refused(&w, id, "typing");
}

/// The Text tool's click on a shape types into it, so it is refused too.
#[test]
fn the_text_tools_click_on_a_locked_text_opens_no_box() {
    let (mut w, id) = locked_quillet();
    run_command(&mut w, "tool.text", json!({}));
    click_at(&mut w, 4.0, 5.0);
    refused(&w, id, "the Text tool");
}

/// The Edit Text row's command, run as the row runs it with the shape right-clicked, is refused in words, and the window shows them.
#[test]
fn edit_text_on_a_locked_text_is_refused_in_words() {
    let (mut w, id) = locked_quillet();
    let said = w.state_mut().execute("window.editText", &json!({"id": id})).unwrap_err().to_string();
    assert!(said.contains("locked"), "{said}");
    w.rest();
    assert_eq!(w.state().edited_text_shape(), None);
    assert_eq!(text_of(&w, id), "Quillet");
}

/// The control: the same rectangle unlocked opens its text by F2, a double click, typing and Edit Text.
#[test]
fn an_unlocked_text_opens_by_every_way_in() {
    let (mut w, id) = locked_quillet();
    lock_text(&mut w, id, "0");
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    key(&mut w, Key::F2, Modifiers::NONE);
    assert_eq!(w.state().edited_text_shape(), Some(id), "F2");
    key(&mut w, Key::Escape, Modifiers::NONE);
    click_at(&mut w, 4.0, 5.0);
    click_at(&mut w, 4.0, 5.0);
    assert_eq!(w.state().edited_text_shape(), Some(id), "a double click");
    key(&mut w, Key::Escape, Modifiers::NONE);
    run_command(&mut w, "window.editText", json!({"id": id}));
    assert_eq!(w.state().edited_text_shape(), Some(id), "Edit Text");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(text_of(&w, id), "Quillet", "nothing typed, nothing changed");
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    type_text(&mut w, "Marlin");
    assert_eq!(w.state().edited_text_shape(), Some(id), "typing");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(text_of(&w, id), "Marlin", "what was typed replaced the text");
}
