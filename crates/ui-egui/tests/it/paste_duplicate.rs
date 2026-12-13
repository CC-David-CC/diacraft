//! Duplicate while a shape's text is edited: the Paste menu's row
//! is captioned Duplicate and live, it and Ctrl+D end the edit and copy the shape, and one Undo takes the copy away and opens the original's text editor again.
//! The pointer and the keys are given to egui as a person's would be, and what is checked is the drawing, the undo steps and the editor.

use diacraft_engine::draw::text_view;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::clipboard::page_step;
use crate::editing::{edit_window, frame_of, key, legacy_drop, shape_ids, type_text};
use crate::support::{Rest, Window, press, run_command};

const CTRL: Modifiers = Modifiers::COMMAND;
const NONE: Modifiers = Modifiers::NONE;

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn editing(w: &Window) -> bool {
    w.state().window_state()["editingText"].as_bool().unwrap()
}

/// The characters shape `id` of the first page holds.
fn text_of(w: &Window, id: u32) -> String {
    text_view(w.state().session().document().unwrap(), page_id(w), id).unwrap().chars
}

/// The name of the step Undo would take back.
fn last_step(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

fn centre_of(w: &Window, id: u32) -> (f64, f64) {
    let (x, y, width, height) = frame_of(w, id);
    (x + width / 2.0, y + height / 2.0)
}

/// Runs a command and gives the `ID` it answers.
fn made(w: &mut Window, id: &str, params: Value) -> u32 {
    let answer = w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("`{id}` failed: {e}"));
    w.rest();
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// The drawing in the window `w`: a rectangle holding "abc", copied, and its text open with the caret after "abc". → its `ID`.
fn open_abc(w: &mut Window) -> u32 {
    let id = legacy_drop(w, "rectangle", 3.0, 6.0);
    let page = page_id(w);
    run_command(w, "shape.set_text", json!({"id": id, "text": "abc", "page": page}));
    w.state_mut().select(&[id]);
    w.rest();
    run_command(w, "clipboard.copy", json!({}));
    run_command(w, "window.editText", json!({"id": id}));
    key(w, Key::End, NONE);
    assert_eq!(w.state().edited_text_selection(), Some((3, 3)), "the caret is after the text");
    id
}

fn editing_abc() -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    let id = open_abc(&mut w);
    (w, id)
}

/// The edit ended and there is one copy of `original`, selected, a step right and down of it, both holding `text`, with the step Duplicate on top. → the copy.
fn duplicated(w: &Window, original: u32, text: &str) -> u32 {
    assert!(!editing(w), "the edit ended");
    let ids = shape_ids(w);
    assert_eq!(ids.len(), 2, "one copy: {ids:?}");
    assert_eq!(ids[0], original);
    let copy = ids[1];
    assert_eq!(w.state().selection(), [copy], "the copy is selected");
    assert_eq!((text_of(w, original).as_str(), text_of(w, copy).as_str()), (text, text), "both hold the text and nothing was pasted into it");
    let (step, (x, y), (cx, cy)) = (page_step(w), centre_of(w, original), centre_of(w, copy));
    assert!((cx - x - step).abs() < 1e-6 && (y - cy - step).abs() < 1e-6, "a step right and down: ({}, {})", cx - x, cy - y);
    assert_eq!(last_step(w).as_deref(), Some("Duplicate"));
    copy
}

/// The editor is open on `shape` alone, holding `text` with the caret at its end.
fn open_on(w: &Window, shape: u32, text: &str) {
    assert!(editing(w), "the text editor is open again");
    assert_eq!(w.state().edited_text_shape(), Some(shape));
    assert_eq!(w.state().edited_text(), Some(text));
    let end = text.chars().count();
    assert_eq!(w.state().edited_text_selection(), Some((end, end)), "with the caret at the end");
}

/// After the one Undo: the copy gone, the Undo button reading Set Text, and the editor open on the original.
fn the_undo_took_the_copy_and_opened_the_editor(w: &Window, original: u32, text: &str) {
    assert_eq!(shape_ids(w), [original], "the copy is gone");
    assert_eq!(last_step(w).as_deref(), Some("Set Text"));
    w.get_by_role_and_label(Role::Button, "Undo Set Text");
    assert_eq!(w.state().selection(), [original]);
    open_on(w, original, text);
}

/// V15 by the menu: the row is captioned Duplicate and live while the text is edited; chosen, it ends the edit and copies the shape; one Undo on the Quick
/// Access Toolbar takes the copy away and opens the editor again, which has the keyboard.
#[test]
fn the_menus_duplicate_while_text_is_edited_copies_the_shape_and_one_undo_opens_the_editor_again() {
    let (mut w, original) = editing_abc();
    press(&mut w, "ribbon.Home.PasteMenu.menu");
    w.rest();
    assert!(w.state().element("menu.PasteDuplicate").is_some_and(|e| e.enabled), "the row is live while the text is edited");
    w.get_by_role_and_label(Role::Button, "Duplicate");
    assert!(w.query_by_label("Paste Duplicate").is_none(), "the row is not called Paste Duplicate");
    assert!(editing(&w), "opening the menu leaves the box open");
    press(&mut w, "menu.PasteDuplicate");
    w.rest();
    duplicated(&w, original, "abc");
    press(&mut w, "qat.Undo");
    w.rest();
    the_undo_took_the_copy_and_opened_the_editor(&w, original, "abc");
    type_text(&mut w, "!");
    assert_eq!(w.state().edited_text(), Some("abc!"), "the editor has the keyboard");
}

/// V15 by Ctrl+D, with a caret and with the text selected: the same copy and the same steps, and the text is not replaced.
#[test]
fn ctrl_d_in_the_open_editor_does_the_same_with_a_caret_and_with_the_text_selected() {
    for select_all in [false, true] {
        let (mut w, original) = editing_abc();
        if select_all {
            key(&mut w, Key::A, CTRL);
            assert_eq!(w.state().edited_text_selection(), Some((0, 3)));
        }
        key(&mut w, Key::D, CTRL);
        duplicated(&w, original, "abc");
        key(&mut w, Key::Z, CTRL);
        the_undo_took_the_copy_and_opened_the_editor(&w, original, "abc");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// What was typed is sent first, as its own step; the copy holds it; the second Undo (after the editor is closed again) takes the typing back and opens no editor.
#[test]
fn what_was_typed_is_sent_first_as_its_own_step() {
    let (mut w, original) = editing_abc();
    type_text(&mut w, "d");
    assert_eq!(w.state().edited_text(), Some("abcd"));
    key(&mut w, Key::D, CTRL);
    duplicated(&w, original, "abcd");
    key(&mut w, Key::Z, CTRL);
    the_undo_took_the_copy_and_opened_the_editor(&w, original, "abcd");
    key(&mut w, Key::Escape, NONE);
    assert!(!editing(&w));
    key(&mut w, Key::Z, CTRL);
    assert_eq!(text_of(&w, original), "abc", "the typing was a step of its own");
    assert!(!editing(&w), "a step that closed no editor opens none");
}

/// Only the shape's own text box counts: with the Font box holding the keyboard over the open editor, Ctrl+D is that box's.
#[test]
fn ctrl_d_while_another_text_box_has_the_keyboard_duplicates_nothing() {
    let (mut w, original) = editing_abc();
    press(&mut w, "ribbon.Home.Font");
    w.rest();
    assert!(w.state().element("font.filter").is_some(), "the font list is open and its box has the keyboard");
    assert!(editing(&w), "and the shape's editor is open under it");
    let revision = w.state().session().revision();
    key(&mut w, Key::D, CTRL);
    assert_eq!(shape_ids(&w), [original], "nothing was duplicated");
    assert_eq!(w.state().session().revision(), revision);
}

/// The editor opens again for the step that closed it and for no other: not for a Duplicate made with no editor open, not for a step made after, not by a Redo.
#[test]
fn only_the_step_that_closed_an_editor_opens_one_again() {
    let (mut w, original) = editing_abc();
    key(&mut w, Key::Escape, NONE);
    key(&mut w, Key::D, CTRL);
    key(&mut w, Key::Z, CTRL);
    assert_eq!(shape_ids(&w), [original]);
    assert!(!editing(&w), "no editor was open when this Duplicate was made");
    // A step made after the one that closed an editor is undone first and opens none; the next Undo opens it.
    run_command(&mut w, "window.editText", json!({"id": original}));
    key(&mut w, Key::D, CTRL);
    key(&mut w, Key::ArrowRight, NONE);
    assert_eq!(last_step(&w).as_deref(), Some("Move Objects"));
    key(&mut w, Key::Z, CTRL);
    assert!(!editing(&w), "the move closed no editor");
    assert_eq!(shape_ids(&w).len(), 2);
    key(&mut w, Key::Z, CTRL);
    assert_eq!(shape_ids(&w), [original]);
    open_on(&w, original, "abc");
    // Put again and undone again, the same step opens it again.
    key(&mut w, Key::Escape, NONE);
    run_command(&mut w, "edit.redo", json!({}));
    assert_eq!(shape_ids(&w).len(), 2);
    assert!(!editing(&w), "a Redo opens none");
    run_command(&mut w, "edit.undo", json!({}));
    open_on(&w, original, "abc");
    // A new Duplicate in its place, with no editor open, is not that step.
    key(&mut w, Key::Escape, NONE);
    key(&mut w, Key::D, CTRL);
    key(&mut w, Key::Z, CTRL);
    assert_eq!(shape_ids(&w), [original]);
    assert!(!editing(&w));
}

/// A View setting changed in between is no step, and neither is another page shown: the Undo shows the step's page again and opens the editor there.
#[test]
fn the_editor_opens_again_after_a_view_setting_and_on_the_page_of_the_step() {
    let mut w = edit_window([1280.0, 900.0]);
    let first = page_id(&w);
    let second = made(&mut w, "page.add", json!({}));
    run_command(&mut w, "page.select", json!({"id": first}));
    let original = open_abc(&mut w);
    key(&mut w, Key::D, CTRL);
    run_command(&mut w, "window.settings.set", json!({"grid": false}));
    run_command(&mut w, "page.select", json!({"id": second}));
    assert_eq!(w.state().window_state()["page"], second);
    key(&mut w, Key::Z, CTRL);
    assert_eq!(w.state().window_state()["page"], first, "the page of the step is shown again");
    assert_eq!(shape_ids(&w), [original]);
    open_on(&w, original, "abc");
}

/// A group that sends its text to a member (`IsTextEditTarget` FALSE): the group is duplicated, and the Undo selects the group and opens the member's editor.
#[test]
fn a_group_that_sends_its_text_to_a_member_opens_that_members_editor_again() {
    let mut w = edit_window([1280.0, 900.0]);
    let page = page_id(&w);
    let members: Vec<u32> = [("Attributes", 6.0), ("Name", 7.0)]
        .into_iter()
        .map(|(text, y)| {
            let id = made(&mut w, "shape.drop", json!({"master": "rectangle", "page": page, "x": 4.0, "y": y}));
            run_command(&mut w, "shape.set_text", json!({"id": id, "text": text, "page": page}));
            id
        })
        .collect();
    let group = made(&mut w, "shape.group", json!({"ids": members, "page": page}));
    run_command(&mut w, "sheet.set_cell", json!({"id": group, "page": page, "cell": "IsTextEditTarget", "formula": "FALSE"}));
    w.state_mut().select(&[group]);
    w.rest();
    key(&mut w, Key::F2, NONE);
    assert_eq!(w.state().edited_text_shape(), Some(members[1]), "the member on top takes the group's text");
    key(&mut w, Key::D, CTRL);
    assert_eq!(shape_ids(&w).len(), 2, "the group and its copy");
    key(&mut w, Key::Z, CTRL);
    assert_eq!(shape_ids(&w), [group]);
    assert_eq!(w.state().selection(), [group], "the group is selected");
    assert_eq!(w.state().edited_text_shape(), Some(members[1]));
    assert_eq!(w.state().edited_text(), Some("Name"));
}

/// Pictures of the Paste menu over the open editor, of the copy it makes and of the editor the Undo opens again, written to `PASTEDUP_DUMP` for a person to
/// look at: a wide light window and a narrow dark one. Not a test of anything.
#[test]
#[ignore = "writes pictures of Duplicate during a text edit to PASTEDUP_DUMP, for a person to look at"]
fn a_look_at_duplicate_while_text_is_edited() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("PASTEDUP_DUMP").expect("PASTEDUP_DUMP names the folder to write to"));
    for (theme, width) in [("light", 1280.0_f32), ("dark", 900.0)] {
        let textures = Textures::default();
        let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([width, 800.0])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        open_abc(&mut w);
        press(&mut w, "ribbon.Home.PasteMenu.menu");
        w.rest();
        save_png(&dir.join(format!("{theme}-1-menu.png")), paint(&w, &textures));
        press(&mut w, "menu.PasteDuplicate");
        w.rest();
        save_png(&dir.join(format!("{theme}-2-duplicated.png")), paint(&w, &textures));
        key(&mut w, Key::Z, CTRL);
        save_png(&dir.join(format!("{theme}-3-undone.png")), paint(&w, &textures));
    }
}
