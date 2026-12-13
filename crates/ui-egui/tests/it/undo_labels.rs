//! The names of the undo steps as the window shows them: the Quick Access Toolbar's Undo and Redo tips and accessible names, and what the
//! window's own gestures send (the arrow keys, the shortcuts, the Text dialog's OK). The pointer and the keys are given to egui as a person's would be.

use diacraft_engine::doc::{CellAddr, Lookup, Owner, RowKey, TextPart};
use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::editing::{click_at, edit_window, key, shape_ids, type_text};
use crate::saving::ctrl;
use crate::support::{Rest, Window, call, click, controlled, move_to, press, run_command};

/// The name of the step Undo would take back.
fn last(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

/// A window with one rectangle on the page, selected.
fn one_rectangle() -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0}));
    let id = shape_ids(&w)[0];
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    (w, id)
}

/// Whether the last frame painted a line of text that reads `words`: a tooltip's.
fn painted(w: &Window, words: &str) -> bool {
    fn walk(shape: &egui::Shape, words: &str) -> bool {
        match shape {
            egui::Shape::Text(t) => t.galley.text() == words,
            egui::Shape::Vec(inner) => inner.iter().any(|s| walk(s, words)),
            _ => false,
        }
    }
    w.output().shapes.iter().any(|clipped| walk(&clipped.shape, words))
}

/// Whether a tip's title is painted: `name`, with the key of its command in brackets.
fn painted_title(w: &Window, name: &str) -> bool {
    fn walk(shape: &egui::Shape, name: &str) -> bool {
        match shape {
            egui::Shape::Text(t) => t.galley.text().strip_prefix(name).is_some_and(|rest| rest.starts_with(" (Ctrl+")),
            egui::Shape::Vec(inner) => inner.iter().any(|s| walk(s, name)),
            _ => false,
        }
    }
    w.output().shapes.iter().any(|clipped| walk(&clipped.shape, name))
}

/// Moves the pointer onto the element `name` and lets the frames pass that a tooltip waits for.
fn hover(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    move_to(w, at);
    for _ in 0..90 {
        w.step();
    }
}

fn accessible(w: &Window, name: &str) {
    w.get_by_role_and_label(Role::Button, name);
}

// ----: the Quick Access Toolbar -------------------------------------------------------------------------------------------------------------------

#[test]
fn the_toolbar_s_undo_and_redo_name_the_step_in_their_tip_and_accessible_name() {
    let mut w = edit_window([1280.0, 900.0]);
    accessible(&w, "Undo");
    accessible(&w, "Redo");
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0}));
    accessible(&w, "Undo Drop On Page");
    accessible(&w, "Redo");
    hover(&mut w, "qat.Undo");
    assert!(painted_title(&w, "Undo Drop On Page"), "the tip");
    let undo = w.state().element("qat.Undo").unwrap().rect.center();
    click(&mut w, undo);
    w.rest();
    accessible(&w, "Redo Drop On Page");
    accessible(&w, "Undo");
    hover(&mut w, "qat.Redo");
    assert!(painted_title(&w, "Redo Drop On Page"), "the tip of Redo");
    // With nothing to take back, the dimmed tip says why.
    hover(&mut w, "qat.Undo");
    assert!(painted_title(&w, "Undo"), "the dimmed tip");
    assert!(painted(&w, "Nothing to undo"), "and why");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_gesture_that_makes_no_step_leaves_the_tips_as_they_were() {
    let (mut w, id) = one_rectangle();
    run_command(&mut w, "shape.move", json!({"ids": [id], "dx": 0.0, "dy": 0.0}));
    accessible(&w, "Undo Drop On Page");
}

// ----: the keys --------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_keys_of_a_selected_rectangle_name_their_steps_as_the_reference_does() {
    let (mut w, _) = one_rectangle();
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.1, "y": 5.1}));
    let first = shape_ids(&w)[0];
    run_command(&mut w, "edit.select", json!({"ids": [first]}));
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert_eq!(last(&w).as_deref(), Some("Move Objects"), "Right Arrow");
    accessible(&w, "Undo Move Objects");
    key(&mut w, Key::ArrowUp, Modifiers::SHIFT);
    assert_eq!(last(&w).as_deref(), Some("Move Objects"), "Shift with an arrow key");
    key(&mut w, Key::F, Modifiers { shift: true, ..ctrl() });
    assert_eq!(last(&w).as_deref(), Some("Bring to Front"));
    key(&mut w, Key::B, Modifiers { shift: true, ..ctrl() });
    assert_eq!(last(&w).as_deref(), Some("Send to Back"));
    key(&mut w, Key::R, ctrl());
    assert_eq!(last(&w).as_deref(), Some("Rotate Shape"));
    key(&mut w, Key::L, ctrl());
    assert_eq!(last(&w).as_deref(), Some("Rotate Shape"));
    key(&mut w, Key::J, ctrl());
    assert_eq!(last(&w).as_deref(), Some("Flip Shape"));
    key(&mut w, Key::H, ctrl());
    assert_eq!(last(&w).as_deref(), Some("Flip Shape"));
    key(&mut w, Key::D, ctrl());
    assert_eq!(last(&w).as_deref(), Some("Duplicate"));
    // Typing into the shape and committing it.
    w.state_mut().select(&[first]);
    w.rest();
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "a");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(last(&w).as_deref(), Some("Set Text"));
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- the Text dialog's OK -----------------------------------------------------------------------------------------------------------

fn click_on(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

fn type_in(w: &mut Window, name: &str, text: &str) {
    click_on(w, name);
    key(w, Key::A, ctrl());
    type_text(w, text);
}

/// A drawn rectangle with text, selected, and the Text dialog open on `tab`.
fn text_dialog_on(tab: &str) -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[4.0, 5.0], [6.0, 6.0]]}));
    let id = shape_ids(&w)[0];
    run_command(&mut w, "shape.set_text", json!({"id": id, "text": "Hello"}));
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    run_command(&mut w, "window.textDialog", json!({"tab": tab}));
    w
}

/// Presses OK and answers the name of the step it made.
fn ok(w: &mut Window) -> Option<String> {
    click_on(w, "textdialog.ok");
    assert!(w.state().window_state()["textDialog"].is_null(), "OK closes the dialog");
    last(w)
}

#[test]
fn the_text_dialog_s_ok_after_a_change_of_its_tabs_tab_is_character_properties() {
    let mut w = text_dialog_on("Tabs");
    type_in(&mut w, "textdialog.tabs.position", "1");
    click_on(&mut w, "textdialog.tabs.add");
    assert_eq!(ok(&mut w).as_deref(), Some("Character Properties"));
    accessible(&w, "Undo Character Properties");
}

#[test]
fn the_text_dialog_s_ok_after_a_change_of_a_tab_no_unread_row_covers_is_character_properties() {
    for (tab, picks) in
        [("Character", &["textdialog.scale.list", "textdialog.scale.item.150"][..]), ("Text Block", &["textdialog.valign.bottom"][..])]
    {
        let mut w = text_dialog_on(tab);
        for pick in picks {
            click_on(&mut w, pick);
        }
        assert_eq!(ok(&mut w).as_deref(), Some("Character Properties"), "{tab}");
    }
}

#[test]
fn the_text_dialog_s_ok_after_a_change_of_the_font_or_paragraph_tab_alone_keeps_format_text() {
    // Those two tabs are not read.
    let mut w = text_dialog_on("Font");
    click_on(&mut w, "textdialog.size.list");
    click_on(&mut w, "textdialog.size.item.24");
    assert_eq!(ok(&mut w).as_deref(), Some("Format text"), "Font");
    let mut w = text_dialog_on("Paragraph");
    type_in(&mut w, "textdialog.ind_left", "0.5");
    assert_eq!(ok(&mut w).as_deref(), Some("Format text"), "Paragraph");
    // With a change of another tab in the same OK, the dialog's name.
    let mut w = text_dialog_on("Font");
    click_on(&mut w, "textdialog.size.list");
    click_on(&mut w, "textdialog.size.item.24");
    click_on(&mut w, "textdialog.tab.Tabs");
    type_in(&mut w, "textdialog.tabs.position", "1");
    click_on(&mut w, "textdialog.tabs.add");
    assert_eq!(ok(&mut w).as_deref(), Some("Character Properties"), "Font and Tabs");
}

// ----, census: Capitalize Each Word and Paste Format ------------------------------------------------------------

/// The text the shape holds and the value of `cell` in its first `Character` row.
fn text_and_cell(w: &Window, id: u32, cell: &str) -> (Option<String>, Option<f64>) {
    let Some(doc) = w.state().session().document() else { return (None, None) };
    let Some(page) = doc.pages.get(0).map(|page| page.id) else { return (None, None) };
    let Some(at) = doc.find_shape(Owner::Page(page), id) else { return (None, None) };
    let Some(shape) = doc.shape(&at) else { return (None, None) };
    let value = match shape.sheet.lookup(&CellAddr::in_row("Character", None, RowKey::Ix(0), cell)) {
        Lookup::Found(found) => found.value.as_ref().and_then(|value| value.number()),
        _ => None,
    };
    let text = shape.text.as_ref().map(|text| {
        text.parts
            .iter()
            .filter_map(|part| match part {
                TextPart::Chars(chars) => Some(chars.as_ref()),
                _ => None,
            })
            .collect::<String>()
    });
    (text, value)
}

/// Census: Change Case's Capitalize Each Word is one step named **Capitalize Each Word**, and the letters typed are kept.
#[test]
fn capitalize_each_word_from_the_change_case_menu_names_its_undo_step() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0}));
    let id = shape_ids(&w)[0];
    run_command(&mut w, "shape.set_text", json!({"id": id, "text": "NASA plan"}));
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    press(&mut w, "ribbon.Home.ChangeCaseDialogClassic");
    w.rest();
    press(&mut w, "menu.TextInitialCaps");
    w.rest();
    assert_eq!(last(&w).as_deref(), Some("Capitalize Each Word"));
    accessible(&w, "Undo Capitalize Each Word");
    let (text, case) = text_and_cell(&w, id, "Case");
    assert_eq!(text.as_deref(), Some("NASA plan"), "the letters typed are kept");
    assert_eq!(case, Some(2.0), "`Char.Case` is 2");
}

/// Census: a Format Painter paint is one step named **Paste Format**.
#[test]
fn the_format_painter_paints_as_one_step_named_paste_format() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0}));
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 7.0, "y": 6.0}));
    let ids = shape_ids(&w);
    run_command(&mut w, "shape.format", json!({"ids": [ids[0]], "fill": "#ff0000"}));
    run_command(&mut w, "edit.select", json!({"ids": [ids[0]]}));
    w.rest();
    press(&mut w, "ribbon.Home.FormatPainter");
    w.rest();
    click_at(&mut w, 7.0, 6.0);
    assert_eq!(last(&w).as_deref(), Some("Paste Format"));
    accessible(&w, "Undo Paste Format");
}

// ----: a program reads what a person sees -------------------------------------------------------------------------------------------------------------------

#[test]
fn the_control_channel_s_edits_and_undo_answer_carry_the_same_names() {
    let (mut w, tx) = controlled();
    let run = |w: &mut Window, command: &str, params: Value| call(w, &tx, "engine.execute", json!({"command": command, "params": params})).unwrap();
    run(&mut w, "file.new", json!({}));
    let id = run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0}))["id"].clone();
    assert_eq!(last(&w).as_deref(), Some("Drop On Page"));
    run(&mut w, "shape.move", json!({"ids": [id], "dx": 1.0, "dy": 0.0}));
    assert_eq!(run(&mut w, "edit.undo", json!({}))["label"], "Move Object");
    assert_eq!(run(&mut w, "edit.redo", json!({}))["label"], "Move Object");
    w.rest();
    accessible(&w, "Undo Move Object");
}

// ---- the pictures a person looks at --------------------------------------------------------------------------------------------------------------------------------

/// Pictures of the Quick Access Toolbar's Undo and Redo tips, in each theme, written to the folder `UNDO_LABELS_DUMP` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the toolbar's tips to UNDO_LABELS_DUMP, for a person to look at"]
fn a_look_at_the_undo_and_redo_tips() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("UNDO_LABELS_DUMP").expect("UNDO_LABELS_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let mut session = diacraft_engine::Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([1280.0, 720.0])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| {
                app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
            });
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0}));
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{name}.png")), paint(w, &textures));
        hover(&mut w, "qat.Undo");
        shot(&w, "undo-tip");
        let undo = w.state().element("qat.Undo").unwrap().rect.center();
        click(&mut w, undo);
        w.rest();
        hover(&mut w, "qat.Redo");
        shot(&w, "redo-tip");
        hover(&mut w, "qat.Undo");
        shot(&w, "nothing-to-undo-tip");
    }
}
