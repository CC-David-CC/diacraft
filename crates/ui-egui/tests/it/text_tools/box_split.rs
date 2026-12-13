//! Insert, Text Box: a split button whose own part is the row of its menu chosen last, Draw Horizontal Text Box or Vertical Text Box. The person's
//! pointer is given to egui, and what is checked is the caption of the button's own part and the tool a press on it turns on.

use std::time::Duration;

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers, vec2};
use serde_json::json;

use crate::draw_tools::part_caption;
use crate::editing::{click_at, key, shape_ids, type_text};
use crate::saving::ctrl;
use crate::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, fast_window_with, press, run_command};

const SPLIT: &str = "ribbon.Insert.TextBoxInsertMenu";

/// The window on the Insert tab, with a renderer that keeps its textures, so that a frame can be written out for a person to look at.
fn insert_window(size: [f32; 2]) -> (Window, Textures) {
    let textures = Textures::default();
    let session = diacraft_testkit::fixtures::landscape_session();
    let mut w = fast_window_with(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), size, textures.clone());
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    run_command(&mut w, "window.tab", json!({"tab": "Insert"}));
    (w, textures)
}

/// Writes the window's frame as `<name>.png` into the folder `TEXTBOX_FRAMES` names, when it names one. Nothing is asserted on it.
fn look(w: &mut Window, textures: &Textures, name: &str) {
    let Some(dir) = std::env::var_os("TEXTBOX_FRAMES") else { return };
    w.advance(Duration::from_secs(1));
    w.rest();
    let frame = paint(w, textures);
    save_png(&std::path::PathBuf::from(dir).join(format!("{name}.png")), frame);
}

/// Chooses the row `row` from the arrow of the Text Box button.
fn choose(w: &mut Window, row: &str) {
    press(w, &format!("{SPLIT}.menu"));
    w.rest();
    press(w, &format!("menu.{row}"));
    w.rest();
}

fn caption(w: &Window) -> Option<String> {
    part_caption(w, SPLIT, "main")
}

/// Presses the button's own part and says which tool is on.
fn tool_after_pressing(w: &mut Window) -> &'static str {
    press(w, &format!("{SPLIT}.main"));
    w.rest();
    w.state().tool().name()
}

/// A new window's button reads Text Box. Choosing Vertical Text Box closes the menu, makes nothing and moves the button, which reads Vertical Text Box. Its arrow
/// keeps its name.
#[test]
fn choosing_vertical_text_box_moves_the_button_and_makes_nothing() {
    let (mut w, textures) = insert_window([1280.0, 900.0]);
    assert_eq!(caption(&w).as_deref(), Some("Text Box"), "a new window's button");
    look(&mut w, &textures, "01-new-window");
    let revision = w.state().session().revision();
    choose(&mut w, "TextBoxInsertVertical");
    assert!(w.state().element("menu.TextBoxInsertVertical").is_none(), "the menu closed");
    assert_eq!(w.state().tool().name(), "vertical_text");
    assert_eq!(w.state().session().revision(), revision, "nothing is made before a gesture on the page");
    assert_eq!(caption(&w).as_deref(), Some("Vertical Text Box"));
    assert_eq!(part_caption(&w, SPLIT, "menu").as_deref(), Some("Text Box options"), "the arrow keeps its name");
    look(&mut w, &textures, "02-vertical-chosen");
}

/// The button keeps the choice after the tool is left, and its own part turns the vertical tool on: a click on the page then makes a vertical box.
#[test]
fn the_moved_button_turns_the_vertical_tool_on_again() {
    let (mut w, textures) = insert_window([1280.0, 900.0]);
    choose(&mut w, "TextBoxInsertVertical");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(caption(&w).as_deref(), Some("Vertical Text Box"), "the button keeps the choice");
    assert_eq!(tool_after_pressing(&mut w), "vertical_text");
    click_at(&mut w, 4.0, 6.0);
    type_text(&mut w, "Vertical");
    look(&mut w, &textures, "03-editor-of-a-vertical-box");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(shape_ids(&w).len(), 1);
    look(&mut w, &textures, "04-the-box-made");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Choosing Draw Horizontal Text Box again puts the button back as it was.
#[test]
fn choosing_the_horizontal_row_puts_the_button_back() {
    let (mut w, _) = insert_window([1280.0, 900.0]);
    choose(&mut w, "TextBoxInsertVertical");
    choose(&mut w, "TextBoxInsertHorizontal");
    assert_eq!(w.state().tool().name(), "text");
    assert_eq!(caption(&w).as_deref(), Some("Text Box"));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(tool_after_pressing(&mut w), "text");
}

/// Only a row chosen in its menu moves the button: a tool turned on another way (a command, Ctrl+2) leaves it.
#[test]
fn only_a_choice_in_its_menu_moves_the_button() {
    let (mut w, _) = insert_window([1280.0, 900.0]);
    run_command(&mut w, "tool.vertical_text", json!({}));
    assert_eq!(caption(&w).as_deref(), Some("Text Box"), "a command is not a choice in the menu");
    key(&mut w, Key::Escape, Modifiers::NONE);
    choose(&mut w, "TextBoxInsertVertical");
    key(&mut w, Key::Num2, ctrl());
    assert_eq!(w.state().tool().name(), "text", "Ctrl+2 is the Text tool");
    assert_eq!(caption(&w).as_deref(), Some("Vertical Text Box"), "and it leaves the button as chosen");
}

/// The choice is the window's, not the drawing's: a new drawing in the window keeps it, and another window starts at Text Box.
#[test]
fn the_choice_is_the_windows() {
    let (mut first, _) = insert_window([1280.0, 900.0]);
    choose(&mut first, "TextBoxInsertVertical");
    run_command(&mut first, "file.new", json!({"units": "us"}));
    run_command(&mut first, "window.tab", json!({"tab": "Insert"}));
    assert_eq!(caption(&first).as_deref(), Some("Vertical Text Box"));
    let (second, _) = insert_window([1280.0, 900.0]);
    assert_eq!(caption(&second).as_deref(), Some("Text Box"), "another window is not changed");
}

/// In a narrow window the group is compact and the button is an icon with its arrow: it still turns on the tool chosen last.
#[test]
fn the_compact_button_turns_on_the_choice_too() {
    let (mut w, textures) = insert_window([1280.0, 900.0]);
    choose(&mut w, "TextBoxInsertVertical");
    key(&mut w, Key::Escape, Modifiers::NONE);
    let large = w.state().element(&format!("{SPLIT}.main")).expect("the button is drawn").rect.height();
    let mut compact = false;
    for width in (0..45).map(|step| 1400.0 - 20.0 * step as f32) {
        w.set_size(vec2(width, 900.0));
        w.rest();
        compact = w.state().element(&format!("{SPLIT}.main")).is_some_and(|e| e.rect.height() < large * 0.75);
        if compact {
            break;
        }
    }
    assert!(compact, "the Text group is compact at some width");
    assert_eq!(caption(&w).as_deref(), Some("Vertical Text Box"), "the compact button is named for its choice");
    look(&mut w, &textures, "05-compact");
    assert_eq!(tool_after_pressing(&mut w), "vertical_text");
}
