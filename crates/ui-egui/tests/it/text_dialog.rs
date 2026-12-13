//! The Text dialog's six tabs: Font, Character, Paragraph, Text Block, Tabs and Bullets. Each test opens
//! the dialog on a selected rectangle with text, changes a field as a person would (the pointer and the keys given to egui), presses OK, reads the cell the
//! field writes and takes the change back with one undo.

use egui::accesskit::{Role, Toggled};
use egui::{Key, Modifiers, Rect};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::json;

use diacraft_engine::doc::{CellAddr, Lookup, Owner, RowKey};

use crate::editing::{drag_tile_to, drag_with, edit_window, key, shape_ids, type_text};
use crate::saving::ctrl;
use crate::support::{Rest, Window, click, elements_named, run_command};

/// A rectangle dropped at (4, 5) with the text "Hello", selected, on the US Letter fixture page (inches).
/// A rectangle drawn with the Rectangle tool, which holds the document's default cells (the Basic Shapes
/// Rectangle holds its own text size), with the words "Hello", selected.
fn window_with_drawn_text() -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[4.0, 5.0], [6.0, 6.0]]}));
    let id = shape_ids(&w)[0];
    run_command(&mut w, "shape.set_text", json!({"id": id, "text": "Hello"}));
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    w.rest();
    (w, id)
}

fn window_with_text() -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "shape.set_text", json!({"id": id, "text": "Hello"}));
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    w.rest();
    (w, id)
}

/// Settings that cannot be read are said in words, and no blank dialog is opened to write them back.
#[test]
fn settings_that_cannot_be_read_are_said_and_open_no_dialog() {
    let (mut w, id) = window_with_text();
    w.state_mut().execute("shape.delete", &json!({"ids": [id], "page": 1})).expect("the shape is deleted");
    let error = w.state_mut().execute("window.textDialog", &json!({"tab": "Font"})).expect_err("the settings cannot be read");
    assert!(error.to_string().contains("has no shape"), "{error}");
    assert_eq!(dialog_tab(&w), serde_json::Value::Null, "no blank dialog is opened");
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn click_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    click(w, at);
    w.rest();
}

/// Types `text` in the box `name`, replacing what it held.
fn type_in(w: &mut Window, name: &str, text: &str) {
    click_on(w, name);
    key(w, Key::A, ctrl());
    type_text(w, text);
    w.rest();
}

/// Types `text` in the box with this accessible name, replacing what it held, after bringing the box into view by focusing it (a box below the
/// visible part of a tall tab takes no click at its place).
fn type_in_focused(w: &mut Window, label: &str, text: &str) {
    w.get_by_role_and_label(Role::TextInput, label).focus();
    w.rest();
    key(w, Key::A, ctrl());
    type_text(w, text);
    w.rest();
}

/// The text the box with this accessible name shows.
fn shown(w: &Window, label: &str) -> String {
    w.get_by_role_and_label(Role::TextInput, label).value().unwrap_or_default()
}

/// Whether the radio button or check box with this accessible name is on.
fn is_on(w: &Window, label: &str) -> bool {
    w.get_by_role_and_label(Role::RadioButton, label).accesskit_node().toggled() == Some(Toggled::True)
}

fn dialog_tab(w: &Window) -> serde_json::Value {
    w.state().window_state()["textDialog"].clone()
}

fn open(w: &mut Window, tab: &str) {
    run_command(w, "window.textDialog", json!({"tab": tab}));
    w.rest();
    assert_eq!(dialog_tab(w), json!(tab));
}

/// The value the shape holds itself in row `ix` of `section` (`None`: a cell directly under it).
fn held(w: &Window, id: u32, section: Option<&str>, ix: u32, name: &str) -> Option<String> {
    let doc = w.state().session().document()?;
    let page = doc.pages.get(0)?.id;
    let shape = doc.shape(&doc.find_shape(Owner::Page(page), id)?)?;
    let addr = match section {
        Some(section) => CellAddr::in_row(section, None, RowKey::Ix(ix), name),
        None => CellAddr::direct(name),
    };
    match shape.sheet.lookup(&addr) {
        Lookup::Found(c) => c.value.as_ref().map(|v| v.text().to_owned()),
        _ => None,
    }
}

fn held_number(w: &Window, id: u32, section: Option<&str>, ix: u32, name: &str) -> Option<f64> {
    held(w, id, section, ix, name).and_then(|t| t.parse::<f64>().ok())
}

/// The formula the shape holds itself in row `ix` of `section` (`None`: a cell directly under it).
fn held_formula(w: &Window, id: u32, section: Option<&str>, ix: u32, name: &str) -> Option<String> {
    let doc = w.state().session().document()?;
    let page = doc.pages.get(0)?.id;
    let shape = doc.shape(&doc.find_shape(Owner::Page(page), id)?)?;
    let addr = match section {
        Some(section) => CellAddr::in_row(section, None, RowKey::Ix(ix), name),
        None => CellAddr::direct(name),
    };
    match shape.sheet.lookup(&addr) {
        Lookup::Found(c) => c.formula.text().map(str::to_owned),
        _ => None,
    }
}

/// The words of every label the window shows, such as the dialog's complaint.
fn labels(w: &Window) -> Vec<String> {
    w.query_all(By::new().role(Role::Label))
        .filter_map(|n| n.accesskit_node().label().map(|v| v.to_string()).or_else(|| n.accesskit_node().value().map(|v| v.to_string())))
        .collect()
}

/// The hex of the palette swatch named `pick` on the page's theme.
fn theme_colour(w: &mut Window, pick: &str) -> String {
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    let colors = w.state_mut().execute("theme.colors", &json!({"page": page})).unwrap();
    let all = colors["theme_colors"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|c| c["swatches"].as_array().unwrap().iter())
        .chain(colors["variant_colors"].as_array().unwrap().iter());
    all.into_iter().find(|s| s["pick"] == pick).unwrap_or_else(|| panic!("no swatch {pick}"))["hex"].as_str().unwrap().to_owned()
}

fn near(a: Option<f64>, b: f64) -> bool {
    a.is_some_and(|a| (a - b).abs() < 1.0e-6)
}

fn revision(w: &Window) -> u64 {
    w.state().session().revision()
}

fn undo(w: &mut Window) {
    run_command(w, "edit.undo", json!({}));
    w.rest();
}

/// OK: the dialog closes and what was changed is one command, one undo step.
fn ok_is_one_step(w: &mut Window) {
    let before = revision(w);
    click_on(w, "textdialog.ok");
    assert!(dialog_tab(w).is_null(), "OK closes the dialog");
    assert_eq!(revision(w), before + 1, "one command");
}

// ---- the frame ---------------------------------------------------------------------------------------------------------------------------

/// The tab strip holds the six tabs of R1 in order.
#[test]
fn the_dialog_has_six_tabs_in_order() {
    let (mut w, _) = window_with_text();
    open(&mut w, "Font");
    let tabs: Vec<(String, f32)> = elements_named(&w, "textdialog.tab.")
        .into_iter()
        .map(|(name, rect, _)| (name.trim_start_matches("textdialog.tab.").to_owned(), rect.left()))
        .collect();
    let mut by_place = tabs.clone();
    by_place.sort_by(|a, b| a.1.total_cmp(&b.1));
    let names: Vec<&str> = by_place.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["Font", "Character", "Paragraph", "Text Block", "Tabs", "Bullets"]);
    for tab in ["Character", "Tabs", "Bullets"] {
        run_command(&mut w, "window.textDialog", json!({"tab": tab}));
        w.rest();
        assert_eq!(dialog_tab(&w), json!(tab), "window.textDialog opens the {tab} tab");
    }
    run_command(&mut w, "window.textDialog", json!({"close": true}));
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- V5 ----------------------------------------------------------------------------------------------------------------------------------

/// A rectangle whose text has the default cells shows 12 pt, Scale 100%, Spacing Normal, Alignment Centered, indents 0, Before and After 0 pt,
/// Line 120%, the vertical alignment Middle, margins 4 pt and Bullets None; the Size list is 6 to 60 points.
#[test]
fn v5_the_dialog_shows_the_default_cells_as_the_census_saw_them() {
    // The rectangle has the default cells: one drawn with the Rectangle tool.
    let (mut w, _) = window_with_drawn_text();
    open(&mut w, "Font");
    assert_eq!(shown(&w, "Font size"), "12");
    click_on(&mut w, "textdialog.size.list");
    let mut sizes: Vec<u32> = elements_named(&w, "textdialog.size.item.")
        .into_iter()
        .filter_map(|(name, _, _)| name.trim_start_matches("textdialog.size.item.").parse().ok())
        .collect();
    sizes.sort_unstable();
    assert_eq!(sizes, [6, 8, 9, 10, 11, 12, 14, 16, 18, 24, 30, 36, 48, 60]);
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    assert_eq!(dialog_tab(&w), json!("Font"), "Escape closes the list and not the dialog");
    assert_eq!(shown(&w, "Text transparency"), "0%");
    click_on(&mut w, "textdialog.tab.Character");
    assert_eq!(shown(&w, "Scale"), "100%");
    assert_eq!(shown(&w, "Spacing by"), "0 pt");
    assert!(is_on(&w, "Normal spacing"));
    click_on(&mut w, "textdialog.tab.Paragraph");
    assert!(is_on(&w, "Centered"));
    for label in ["Before text", "After text", "First line"] {
        assert_eq!(shown(&w, label), "0 in", "{label}");
    }
    assert_eq!(shown(&w, "Space before"), "0 pt");
    assert_eq!(shown(&w, "Space after"), "0 pt");
    assert_eq!(shown(&w, "Line spacing"), "120%");
    click_on(&mut w, "textdialog.tab.Text Block");
    assert!(is_on(&w, "Middle"));
    for label in ["Left margin", "Right margin", "Top margin", "Bottom margin"] {
        assert_eq!(shown(&w, label), "4 pt", "{label}");
    }
    click_on(&mut w, "textdialog.tab.Tabs");
    assert_eq!(shown(&w, "Default tab stops"), "0.5 in");
    assert!(is_on(&w, "Left tab"), "Left is chosen for a new stop");
    click_on(&mut w, "textdialog.tab.Bullets");
    assert!(is_on(&w, "No bullet"));
    for (name, label) in [
        ("textdialog.bullet.chars", "Bullet characters"),
        ("textdialog.bullet.size", "Bullet font size"),
        ("textdialog.bullet.position", "Text position"),
    ] {
        assert!(!is_enabled(&w, name), "{label} is greyed while None is chosen");
    }
    assert_eq!(shown(&w, "Bullet font size"), "100%");
    assert_eq!(shown(&w, "Text position"), "0 in");
    let before = revision(&w);
    click_on(&mut w, "textdialog.ok");
    assert_eq!(revision(&w), before, "OK with nothing changed writes nothing");
}

// ---- one test per tab: open, change a field, OK, read the cell, undo ---------------------------------------------------------------------

#[test]
fn font_tab_size_from_the_list_position_and_transparency() {
    let (mut w, id) = window_with_text();
    open(&mut w, "Font");
    click_on(&mut w, "textdialog.size.list");
    click_on(&mut w, "textdialog.size.item.24");
    assert_eq!(shown(&w, "Font size"), "24", "the size chosen is in the box");
    click_on(&mut w, "textdialog.position");
    click_on(&mut w, "textdialog.position.item.superscript");
    type_in(&mut w, "textdialog.transparency", "40");
    ok_is_one_step(&mut w);
    assert!(near(held_number(&w, id, Some("Character"), 0, "Size"), 24.0 / 72.0));
    assert_eq!(held(&w, id, Some("Character"), 0, "Pos").as_deref(), Some("1"));
    assert!(near(held_number(&w, id, Some("Character"), 0, "ColorTrans"), 0.4));
    undo(&mut w);
    assert_eq!(held(&w, id, Some("Character"), 0, "Pos"), None, "one undo takes it all back");
    assert!(!near(held_number(&w, id, Some("Character"), 0, "Size"), 24.0 / 72.0));
}

/// With the find box empty the Language list holds every language a person can pick, none left out.
#[test]
fn the_language_list_holds_every_language() {
    let (mut w, _) = window_with_text();
    open(&mut w, "Font");
    click_on(&mut w, "textdialog.language");
    let all = diacraft_engine::doc::lang::known();
    let missing: Vec<&&str> = all.iter().filter(|tag| w.state().element(&format!("textdialog.language.item.{tag}")).is_none()).collect();
    assert!(missing.is_empty(), "{} of {} not listed: {missing:?}", missing.len(), all.len());
}

#[test]
fn font_tab_case_and_language() {
    let (mut w, id) = window_with_text();
    open(&mut w, "Font");
    click_on(&mut w, "textdialog.case");
    click_on(&mut w, "textdialog.case.item.all_caps");
    click_on(&mut w, "textdialog.language");
    // The list opens with the box that narrows it in hand.
    type_text(&mut w, "France");
    w.rest();
    click_on(&mut w, "textdialog.language.item.fr-FR");
    ok_is_one_step(&mut w);
    assert_eq!(held(&w, id, Some("Character"), 0, "Case").as_deref(), Some("1"));
    assert_eq!(held(&w, id, Some("Character"), 0, "LangID").as_deref(), Some("fr-FR"));
    undo(&mut w);
    assert_eq!(held(&w, id, Some("Character"), 0, "LangID"), None);
}

#[test]
fn a_theme_text_colour_put_back_writes_no_color_and_keeps_the_theme_formula() {
    let (mut w, id) = window_with_text();
    run_command(&mut w, "text.format", json!({"ids": [id], "color": "theme:accent2"}));
    w.rest();
    let colour = theme_colour(&mut w, "theme:accent2");
    let formula = held_formula(&w, id, Some("Character"), 0, "Color");
    assert_eq!(formula.as_deref(), Some(r#"THEMEGUARD(THEMEVAL("AccentColor2"))"#), "the cell follows the theme");
    open(&mut w, "Font");
    click_on(&mut w, "textdialog.colour.#ffffff");
    type_in_focused(&mut w, "Other colour", &colour);
    let before = revision(&w);
    click_on(&mut w, "textdialog.ok");
    assert_eq!(revision(&w), before, "the original colour sends nothing");
    assert_eq!(held_formula(&w, id, Some("Character"), 0, "Color"), formula, "the theme formula stays");
}

#[test]
fn character_tab_scale_and_spacing() {
    let (mut w, id) = window_with_text();
    open(&mut w, "Character");
    click_on(&mut w, "textdialog.scale.list");
    click_on(&mut w, "textdialog.scale.item.150");
    assert_eq!(shown(&w, "Scale"), "150%");
    assert!(!is_enabled(&w, "textdialog.spacing.by"), "By is greyed while the spacing is Normal");
    click_on(&mut w, "textdialog.spacing.condensed");
    assert!(is_enabled(&w, "textdialog.spacing.by"));
    type_in(&mut w, "textdialog.spacing.by", "1.5");
    ok_is_one_step(&mut w);
    assert!(near(held_number(&w, id, Some("Character"), 0, "FontScale"), 1.5));
    assert!(near(held_number(&w, id, Some("Character"), 0, "Letterspace"), -1.5 / 72.0), "condensed is a negative Letterspace");
    // The dialog opens again on what the cells hold.
    open(&mut w, "Character");
    assert!(is_on(&w, "Condensed spacing"));
    assert_eq!(shown(&w, "Spacing by"), "1.5 pt");
    click_on(&mut w, "textdialog.cancel");
    undo(&mut w);
    assert_eq!(held(&w, id, Some("Character"), 0, "FontScale"), None);
}

#[test]
fn normal_spacing_does_not_read_the_by_box_it_disabled() {
    let (mut w, _) = window_with_text();
    open(&mut w, "Character");
    click_on(&mut w, "textdialog.spacing.expanded");
    type_in(&mut w, "textdialog.spacing.by", "not a number");
    click_on(&mut w, "textdialog.spacing.normal");
    assert!(!is_enabled(&w, "textdialog.spacing.by"), "By is greyed again");
    click_on(&mut w, "textdialog.ok");
    assert_eq!(dialog_tab(&w), serde_json::Value::Null, "the disabled box does not refuse OK");
}

#[test]
fn paragraph_tab_indents_and_spacing() {
    let (mut w, id) = window_with_text();
    open(&mut w, "Paragraph");
    type_in(&mut w, "textdialog.ind_left", "0.5");
    type_in(&mut w, "textdialog.ind_first", "-0.25 in");
    type_in(&mut w, "textdialog.space_before", "6");
    type_in(&mut w, "textdialog.line", "150%");
    click_on(&mut w, "textdialog.align.left");
    ok_is_one_step(&mut w);
    assert!(near(held_number(&w, id, Some("Paragraph"), 0, "IndLeft"), 0.5));
    assert!(near(held_number(&w, id, Some("Paragraph"), 0, "IndFirst"), -0.25));
    assert!(near(held_number(&w, id, Some("Paragraph"), 0, "SpBefore"), 6.0 / 72.0));
    assert!(near(held_number(&w, id, Some("Paragraph"), 0, "SpLine"), -1.5));
    assert_eq!(held(&w, id, Some("Paragraph"), 0, "HorzAlign").as_deref(), Some("0"));
    assert_eq!(held(&w, id, Some("Paragraph"), 0, "IndRight"), None, "what was not changed is not written");
    undo(&mut w);
    assert_eq!(held(&w, id, Some("Paragraph"), 0, "IndLeft"), None);
    // A line height in points, and a refusal in words that keeps the dialog open.
    open(&mut w, "Paragraph");
    type_in(&mut w, "textdialog.line", "14 pt");
    type_in(&mut w, "textdialog.ind_right", "abc");
    let before = revision(&w);
    click_on(&mut w, "textdialog.ok");
    assert_eq!(dialog_tab(&w), json!("Paragraph"), "a value that is no length keeps the dialog open");
    assert_eq!(revision(&w), before);
    type_in(&mut w, "textdialog.ind_right", "0");
    ok_is_one_step(&mut w);
    assert!(near(held_number(&w, id, Some("Paragraph"), 0, "SpLine"), 14.0 / 72.0));
}

#[test]
fn text_block_tab_margins() {
    let (mut w, id) = window_with_text();
    open(&mut w, "Text Block");
    type_in(&mut w, "textdialog.margin.left", "8");
    ok_is_one_step(&mut w);
    assert!(near(held_number(&w, id, None, 0, "LeftMargin"), 8.0 / 72.0));
    undo(&mut w);
    assert_eq!(held(&w, id, None, 0, "LeftMargin"), None);
}

#[test]
fn tabs_tab_add_modify_remove_and_the_default_distance() {
    let (mut w, id) = window_with_text();
    open(&mut w, "Tabs");
    type_in(&mut w, "textdialog.tabs.position", "1");
    click_on(&mut w, "textdialog.tabs.add");
    type_in(&mut w, "textdialog.tabs.position", "3");
    click_on(&mut w, "textdialog.tabs.align.decimal");
    click_on(&mut w, "textdialog.tabs.add");
    assert_eq!(elements_named(&w, "textdialog.tabs.stop.").len(), 2, "two stops listed");
    type_in(&mut w, "textdialog.tabs.default", "0.75");
    ok_is_one_step(&mut w);
    assert!(near(held_number(&w, id, Some("Tabs"), 0, "Position0"), 1.0));
    assert_eq!(held(&w, id, Some("Tabs"), 0, "Alignment0").as_deref(), Some("0"));
    assert!(near(held_number(&w, id, Some("Tabs"), 0, "Position1"), 3.0));
    assert_eq!(held(&w, id, Some("Tabs"), 0, "Alignment1").as_deref(), Some("3"));
    assert!(near(held_number(&w, id, None, 0, "DefaultTabStop"), 0.75));
    // The dialog lists the stops the text has; Modify moves the one selected, Remove takes it out.
    open(&mut w, "Tabs");
    assert_eq!(elements_named(&w, "textdialog.tabs.stop.").len(), 2);
    click_on(&mut w, "textdialog.tabs.stop.1");
    type_in(&mut w, "textdialog.tabs.position", "2.5");
    click_on(&mut w, "textdialog.tabs.align.right");
    click_on(&mut w, "textdialog.tabs.modify");
    click_on(&mut w, "textdialog.tabs.stop.0");
    click_on(&mut w, "textdialog.tabs.remove");
    assert_eq!(elements_named(&w, "textdialog.tabs.stop.").len(), 1);
    ok_is_one_step(&mut w);
    assert!(near(held_number(&w, id, Some("Tabs"), 0, "Position0"), 2.5));
    assert_eq!(held(&w, id, Some("Tabs"), 0, "Alignment0").as_deref(), Some("2"));
    assert_eq!(held(&w, id, Some("Tabs"), 0, "Position1"), None);
    // Remove All.
    open(&mut w, "Tabs");
    click_on(&mut w, "textdialog.tabs.remove_all");
    assert!(elements_named(&w, "textdialog.tabs.stop.").is_empty());
    ok_is_one_step(&mut w);
    assert_eq!(held(&w, id, Some("Tabs"), 0, "Position0"), None);
    undo(&mut w);
    assert!(near(held_number(&w, id, Some("Tabs"), 0, "Position0"), 2.5), "undo brings the stop back");
}

#[test]
fn modifying_only_a_stops_alignment_keeps_its_stored_position() {
    let (mut w, id) = window_with_text();
    run_command(&mut w, "format.text", json!({"tabs": [{"position": 1.23456, "alignment": "left"}]}));
    open(&mut w, "Tabs");
    click_on(&mut w, "textdialog.tabs.stop.0");
    click_on(&mut w, "textdialog.tabs.align.right");
    click_on(&mut w, "textdialog.tabs.modify");
    ok_is_one_step(&mut w);
    let position = held_number(&w, id, Some("Tabs"), 0, "Position0").expect("the stop is written");
    assert!((position - 1.23456).abs() < 1.0e-9, "the stored position is kept: {position}");
    assert_eq!(held(&w, id, Some("Tabs"), 0, "Alignment0").as_deref(), Some("2"), "the alignment became Right");
}

#[test]
fn modify_refuses_a_stop_at_a_position_the_list_already_has() {
    let (mut w, _) = window_with_text();
    open(&mut w, "Tabs");
    for position in ["1", "2"] {
        type_in(&mut w, "textdialog.tabs.position", position);
        click_on(&mut w, "textdialog.tabs.add");
    }
    assert_eq!(elements_named(&w, "textdialog.tabs.stop.").len(), 2);
    click_on(&mut w, "textdialog.tabs.stop.0");
    type_in(&mut w, "textdialog.tabs.position", "2");
    click_on(&mut w, "textdialog.tabs.modify");
    let stops = elements_named(&w, "textdialog.tabs.stop.");
    assert_eq!(stops.len(), 2, "both stops are kept");
    assert!(labels(&w).iter().any(|words| words.contains("already")), "the dialog says why: {:?}", labels(&w));
    click_on(&mut w, "textdialog.tabs.stop.0");
    assert_eq!(shown(&w, "Tab stop position"), "1 in", "the first stop kept its position");
    click_on(&mut w, "textdialog.tabs.stop.1");
    assert_eq!(shown(&w, "Tab stop position"), "2 in", "the second stop kept its position");
}

#[test]
fn remove_after_modify_removes_the_stop_that_was_modified() {
    let (mut w, id) = window_with_text();
    open(&mut w, "Tabs");
    for position in ["1", "2"] {
        type_in(&mut w, "textdialog.tabs.position", position);
        click_on(&mut w, "textdialog.tabs.add");
    }
    click_on(&mut w, "textdialog.tabs.stop.0");
    type_in(&mut w, "textdialog.tabs.position", "3");
    click_on(&mut w, "textdialog.tabs.modify");
    click_on(&mut w, "textdialog.tabs.remove");
    assert_eq!(elements_named(&w, "textdialog.tabs.stop.").len(), 1);
    ok_is_one_step(&mut w);
    assert!(near(held_number(&w, id, Some("Tabs"), 0, "Position0"), 2.0), "the stop modified is the one removed");
    assert_eq!(held(&w, id, Some("Tabs"), 0, "Position1"), None);
}

#[test]
fn bullets_tab_style_characters_size_and_position() {
    let (mut w, id) = window_with_text();
    open(&mut w, "Bullets");
    click_on(&mut w, "textdialog.bullet.3");
    assert!(is_on(&w, "Square bullet"));
    assert!(is_enabled(&w, "textdialog.bullet.chars"), "the boxes wake when a style is chosen");
    type_in(&mut w, "textdialog.bullet.size", "80%");
    type_in(&mut w, "textdialog.bullet.position", "0.3");
    ok_is_one_step(&mut w);
    assert_eq!(held(&w, id, Some("Paragraph"), 0, "Bullet").as_deref(), Some("3"));
    assert!(near(held_number(&w, id, Some("Paragraph"), 0, "BulletFontSize"), -0.8));
    assert!(near(held_number(&w, id, Some("Paragraph"), 0, "TextPosAfterBullet"), 0.3));
    open(&mut w, "Bullets");
    type_in(&mut w, "textdialog.bullet.chars", "»");
    ok_is_one_step(&mut w);
    assert_eq!(held(&w, id, Some("Paragraph"), 0, "BulletStr").as_deref(), Some("»"));
    undo(&mut w);
    assert_eq!(held(&w, id, Some("Paragraph"), 0, "BulletStr"), None);
    undo(&mut w);
    assert_eq!(held(&w, id, Some("Paragraph"), 0, "Bullet"), None, "the bullet's own step");
}

/// Cancel writes nothing, whatever the tabs changed.
#[test]
fn cancel_writes_nothing_from_any_tab() {
    let (mut w, _) = window_with_text();
    open(&mut w, "Character");
    let before = revision(&w);
    click_on(&mut w, "textdialog.spacing.expanded");
    click_on(&mut w, "textdialog.tab.Bullets");
    click_on(&mut w, "textdialog.bullet.1");
    click_on(&mut w, "textdialog.tab.Tabs");
    type_in(&mut w, "textdialog.tabs.position", "1");
    click_on(&mut w, "textdialog.tabs.add");
    click_on(&mut w, "textdialog.cancel");
    assert!(dialog_tab(&w).is_null());
    assert_eq!(revision(&w), before);
}

/// The six tabs fit a short narrow window: every control is inside the window's width, the tab strip and the buttons are on screen, and the frame raises
/// nothing (a tab taller than the window scrolls).
#[test]
fn every_tab_draws_in_a_small_window() {
    let mut w = edit_window([640.0, 520.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "shape.set_text", json!({"id": id, "text": "Hello"}));
    let screen = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 520.0)).expand(1.0);
    for tab in ["Font", "Character", "Paragraph", "Text Block", "Tabs", "Bullets"] {
        open(&mut w, tab);
        for (name, rect, _) in elements_named(&w, "textdialog.") {
            assert!(rect.left() >= screen.left() && rect.right() <= screen.right(), "{tab}: {name} at {rect:?} is outside the window's width");
        }
        for name in ["textdialog.ok", "textdialog.cancel", "textdialog.tab.Font", "textdialog.tab.Bullets"] {
            assert!(screen.contains_rect(rect_of(&w, name)), "{tab}: {name} is off screen");
        }
    }
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- shapes whose stops differ (R6 "Several shapes whose stops differ" and "Whose stops, and what the edits do") ---------------------

/// Two rectangles with text, the first with one Left stop at 1 in and the second with one at 2 in (the drawing) → the window and their ids.
fn window_with_two_stop_lists() -> (Window, u32, u32) {
    let (mut w, first) = window_with_text();
    drag_tile_to(&mut w, "Rectangle", 8.0, 5.0);
    let second = *shape_ids(&w).iter().find(|id| **id != first).unwrap();
    run_command(&mut w, "shape.set_text", json!({"id": second, "text": "World"}));
    for (id, position) in [(first, 1.0), (second, 2.0)] {
        run_command(&mut w, "text.format", json!({"ids": [id], "tabs": [{"position": position, "alignment": "left"}]}));
    }
    (w, first, second)
}

/// Selects `ids` in that order, and opens the Tabs tab.
fn open_tabs_on(w: &mut Window, ids: [u32; 2]) {
    run_command(w, "edit.select", json!({"ids": ids}));
    w.rest();
    open(w, "Tabs");
}

/// The rows the Tab stops list shows, from the top: place and alignment.
fn listed(w: &Window) -> Vec<String> {
    elements_named(w, "textdialog.tabs.stop.")
        .iter()
        .enumerate()
        .map(|(n, _)| {
            let at = rect_of(w, &format!("textdialog.tabs.stop.{n}")).center();
            w.query_all(By::new().role(Role::Button))
                .find(|node| node.rect().center().distance(at) < 1.0)
                .and_then(|node| node.accesskit_node().label().map(|v| v.split_whitespace().collect::<Vec<_>>().join(" ")))
                .unwrap_or_default()
        })
        .collect()
}

/// The stops the shape holds in its `Tabs` row 0: place and alignment cell, from `Position0`.
fn held_stops(w: &Window, id: u32) -> Vec<(f64, String)> {
    (0..60)
        .map_while(|j| {
            let position = held_number(w, id, Some("Tabs"), 0, &format!("Position{j}"))?;
            let align = held(w, id, Some("Tabs"), 0, &format!("Alignment{j}")).unwrap_or_default();
            Some(((position * 1.0e6).round() / 1.0e6, align))
        })
        .collect()
}

fn left_stops(places: &[f64]) -> Vec<(f64, String)> {
    places.iter().map(|p| (*p, "0".to_owned())).collect()
}

/// With the second selected and then the first, the list is the first shape selected's, "2 in Left", and Add is live. Add 3 in and OK: each shape
/// gains the stop beside its own, in one undo step; one Undo gives each its list back. Modify and Remove take the stop selected.
#[test]
fn v6_a_mixed_selection_lists_the_first_shapes_stops_and_gives_each_shape_the_stop_added() {
    let (mut w, first, second) = window_with_two_stop_lists();
    open_tabs_on(&mut w, [second, first]);
    assert_eq!(listed(&w), ["2 in Left"], "the first shape selected is the second rectangle");
    assert!(is_enabled(&w, "textdialog.tabs.add"));
    w.get_by_label_contains("first shape");
    w.get_by_label_contains("keeps its other stops");
    // With no stop selected there is nothing for Modify or Remove to take; a stop selected is their target.
    assert!(!is_enabled(&w, "textdialog.tabs.modify") && !is_enabled(&w, "textdialog.tabs.remove"));
    click_on(&mut w, "textdialog.tabs.stop.0");
    assert!(is_enabled(&w, "textdialog.tabs.modify"), "Modify takes the stop shown");
    assert!(is_enabled(&w, "textdialog.tabs.remove"), "Remove takes the stop shown");
    assert!(is_enabled(&w, "textdialog.tabs.remove_all"));
    type_in(&mut w, "textdialog.tabs.position", "3");
    click_on(&mut w, "textdialog.tabs.add");
    assert_eq!(listed(&w), ["2 in Left", "3 in Left"]);
    ok_is_one_step(&mut w);
    assert_eq!(held_stops(&w, first), left_stops(&[1.0, 3.0]), "the first rectangle keeps 1 in, and has no 2 in");
    assert_eq!(held_stops(&w, second), left_stops(&[2.0, 3.0]));
    undo(&mut w);
    assert_eq!(held_stops(&w, first), left_stops(&[1.0]), "one Undo gives each its own list back");
    assert_eq!(held_stops(&w, second), left_stops(&[2.0]));
}

/// **V6**, the other order: the list is the first rectangle's, "1 in Left"; Cancel writes nothing.
#[test]
fn v6_the_other_order_lists_the_other_shapes_stops() {
    let (mut w, first, second) = window_with_two_stop_lists();
    open_tabs_on(&mut w, [first, second]);
    assert_eq!(listed(&w), ["1 in Left"]);
    let before = revision(&w);
    click_on(&mut w, "textdialog.cancel");
    assert_eq!(revision(&w), before);
}

/// An OK with nothing added, and a refused Add (the list shown has that place), write nothing: no shape is given the list shown.
#[test]
fn a_mixed_selection_with_nothing_added_writes_nothing() {
    let (mut w, first, second) = window_with_two_stop_lists();
    open_tabs_on(&mut w, [second, first]);
    let before = revision(&w);
    type_in(&mut w, "textdialog.tabs.position", "2");
    click_on(&mut w, "textdialog.tabs.add");
    assert!(labels(&w).iter().any(|words| words.contains("already")), "the list shown has 2 in: {:?}", labels(&w));
    assert_eq!(listed(&w), ["2 in Left"]);
    click_on(&mut w, "textdialog.ok");
    assert!(dialog_tab(&w).is_null());
    assert_eq!(revision(&w), before, "nothing was added, so nothing is written");
    assert_eq!(held_stops(&w, first), left_stops(&[1.0]));
    assert_eq!(held_stops(&w, second), left_stops(&[2.0]));
}

/// The same from the other order (the list opens as "1 in Left"): Add 2 in Right is a new slot 2. The first shape holds 1 in and 2 in Right. The second keeps its own 2 in Left in slot 1, and
/// slot 2 writes 2 in Right at that place, which takes the place of the stop it kept (ours: no place holds two stops).
#[test]
fn a_stop_added_at_a_place_another_shape_holds_takes_that_stops_place_on_it() {
    let (mut w, first, second) = window_with_two_stop_lists();
    open_tabs_on(&mut w, [first, second]);
    type_in(&mut w, "textdialog.tabs.position", "2");
    click_on(&mut w, "textdialog.tabs.align.right");
    click_on(&mut w, "textdialog.tabs.add");
    assert_eq!(listed(&w), ["1 in Left", "2 in Right"]);
    ok_is_one_step(&mut w);
    assert_eq!(held_stops(&w, first), cells(&[(1.0, "0"), (2.0, "2")]));
    assert_eq!(held_stops(&w, second), cells(&[(2.0, "2")]));
    undo(&mut w);
    assert_eq!(held_stops(&w, first), left_stops(&[1.0]));
    assert_eq!(held_stops(&w, second), left_stops(&[2.0]));
}

/// The two shapes with the second selected first, so that the list reads "2 in Left": where each of the edits starts.
fn mixed_showing_two_inches() -> (Window, u32, u32) {
    let (mut w, first, second) = window_with_two_stop_lists();
    open_tabs_on(&mut w, [second, first]);
    assert_eq!(listed(&w), ["2 in Left"]);
    (w, first, second)
}

/// Stops as [`held_stops`] gives them: a place and the cell of an alignment.
fn cells(list: &[(f64, &str)]) -> Vec<(f64, String)> {
    list.iter().map(|(place, align)| (*place, (*align).to_owned())).collect()
}

/// OK is one step that leaves both shapes with `want`, and one Undo gives back the first its 1 in and the second its 2 in.
fn ok_gives_both(w: &mut Window, first: u32, second: u32, want: &[(f64, &str)]) {
    ok_is_one_step(w);
    assert_eq!(held_stops(w, first), cells(want), "the first rectangle");
    assert_eq!(held_stops(w, second), cells(want), "the second rectangle");
    undo(w);
    assert_eq!(held_stops(w, first), left_stops(&[1.0]), "one Undo gives each its own list back");
    assert_eq!(held_stops(w, second), left_stops(&[2.0]));
}

/// Remove of the stop shown leaves no stop on either shape.
#[test]
fn v6_remove_of_the_shown_stop_takes_every_stop_from_every_shape() {
    let (mut w, first, second) = mixed_showing_two_inches();
    click_on(&mut w, "textdialog.tabs.stop.0");
    click_on(&mut w, "textdialog.tabs.remove");
    assert!(listed(&w).is_empty());
    ok_gives_both(&mut w, first, second, &[]);
}

/// Remove All leaves no stop on either shape.
#[test]
fn v6_remove_all_takes_every_stop_from_every_shape() {
    let (mut w, first, second) = mixed_showing_two_inches();
    click_on(&mut w, "textdialog.tabs.remove_all");
    assert!(listed(&w).is_empty());
    ok_gives_both(&mut w, first, second, &[]);
}

/// Modify of the stop shown to 2 in Right gives both shapes 2 in Right alone, so the first loses its 1 in.
#[test]
fn v6_modify_of_the_shown_stop_gives_every_shape_the_list() {
    let (mut w, first, second) = mixed_showing_two_inches();
    click_on(&mut w, "textdialog.tabs.stop.0");
    click_on(&mut w, "textdialog.tabs.align.right");
    click_on(&mut w, "textdialog.tabs.modify");
    assert_eq!(listed(&w), ["2 in Right"]);
    ok_gives_both(&mut w, first, second, &[(2.0, "2")]);
}

/// Add 1 in Right, a place the first shape holds, gives both shapes 1 in Right and 2 in Left.
#[test]
fn v6_add_at_a_place_a_shape_holds_gives_every_shape_the_list() {
    let (mut w, first, second) = mixed_showing_two_inches();
    type_in(&mut w, "textdialog.tabs.position", "1");
    click_on(&mut w, "textdialog.tabs.align.right");
    click_on(&mut w, "textdialog.tabs.add");
    assert_eq!(listed(&w), ["1 in Right", "2 in Left"]);
    ok_gives_both(&mut w, first, second, &[(1.0, "2"), (2.0, "0")]);
}

/// A stop added at a fresh place, then one at a held place: the whole list, the fresh one in it, goes to both.
#[test]
fn an_add_at_a_held_place_after_a_fresh_one_gives_every_shape_the_whole_list() {
    let (mut w, first, second) = mixed_showing_two_inches();
    for place in ["3", "1"] {
        type_in(&mut w, "textdialog.tabs.position", place);
        click_on(&mut w, "textdialog.tabs.add");
    }
    assert_eq!(listed(&w), ["1 in Left", "2 in Left", "3 in Left"]);
    ok_gives_both(&mut w, first, second, &[(1.0, "0"), (2.0, "0"), (3.0, "0")]);
}

/// A stop added in the dialog was not one the list showed when it opened: modified to another fresh stop, it still goes beside each shape's own.
#[test]
fn modify_of_an_added_stop_adds_it_beside_each_shapes_own() {
    let (mut w, first, second) = mixed_showing_two_inches();
    type_in(&mut w, "textdialog.tabs.position", "3");
    click_on(&mut w, "textdialog.tabs.add");
    click_on(&mut w, "textdialog.tabs.stop.1");
    click_on(&mut w, "textdialog.tabs.align.right");
    click_on(&mut w, "textdialog.tabs.modify");
    assert_eq!(listed(&w), ["2 in Left", "3 in Right"]);
    ok_is_one_step(&mut w);
    assert_eq!(held_stops(&w, first), cells(&[(1.0, "0"), (3.0, "2")]), "the first keeps its 1 in");
    assert_eq!(held_stops(&w, second), cells(&[(2.0, "0"), (3.0, "2")]));
}

/// OK writes nothing (the list ends as it opened): both shapes keep their own stops.
fn ok_changes_nothing(w: &mut Window, first: u32, second: u32) {
    assert_eq!(listed(w), ["2 in Left"], "the list ends as it opened");
    let before = revision(w);
    click_on(w, "textdialog.ok");
    assert!(dialog_tab(w).is_null());
    assert_eq!(revision(w), before, "nothing is written");
    assert_eq!(held_stops(w, first), left_stops(&[1.0]), "the first rectangle keeps its own");
    assert_eq!(held_stops(w, second), left_stops(&[2.0]));
}

/// A new stop added and removed again leaves the list as it opened, and OK writes nothing: no shape is given the list shown.
#[test]
fn an_added_stop_removed_again_changes_nothing() {
    let (mut w, first, second) = mixed_showing_two_inches();
    type_in(&mut w, "textdialog.tabs.position", "3");
    click_on(&mut w, "textdialog.tabs.add");
    click_on(&mut w, "textdialog.tabs.stop.1");
    click_on(&mut w, "textdialog.tabs.remove");
    ok_changes_nothing(&mut w, first, second);
}

/// The same with a stop added at a place a shape holds: removed again, the list ends as it opened.
#[test]
fn an_add_at_a_held_place_removed_again_changes_nothing() {
    let (mut w, first, second) = mixed_showing_two_inches();
    type_in(&mut w, "textdialog.tabs.position", "1");
    click_on(&mut w, "textdialog.tabs.add");
    click_on(&mut w, "textdialog.tabs.stop.0");
    click_on(&mut w, "textdialog.tabs.remove");
    ok_changes_nothing(&mut w, first, second);
}

/// A shown stop modified and modified back ends as it opened.
#[test]
fn a_shown_stop_changed_and_changed_back_changes_nothing() {
    let (mut w, first, second) = mixed_showing_two_inches();
    click_on(&mut w, "textdialog.tabs.stop.0");
    for align in ["right", "left"] {
        click_on(&mut w, &format!("textdialog.tabs.align.{align}"));
        click_on(&mut w, "textdialog.tabs.modify");
    }
    ok_changes_nothing(&mut w, first, second);
}

/// Remove All is asked of every shape even when the list it shows opened empty (the first shape has no stop): it is not "no change".
#[test]
fn remove_all_of_an_empty_shown_list_still_clears_every_shape() {
    let (mut w, first, second) = window_with_two_stop_lists();
    run_command(&mut w, "text.format", json!({"ids": [first], "tabs": []}));
    open_tabs_on(&mut w, [first, second]);
    assert!(listed(&w).is_empty());
    click_on(&mut w, "textdialog.tabs.remove_all");
    ok_is_one_step(&mut w);
    assert!(held_stops(&w, first).is_empty());
    assert!(held_stops(&w, second).is_empty(), "the second rectangle loses its 2 in");
}

/// A Modify that is refused (the list has a stop at that place) changes nothing, so what was added still goes beside each shape's own.
#[test]
fn a_refused_modify_on_a_mixed_selection_keeps_each_shapes_own_stops() {
    let (mut w, first, second) = mixed_showing_two_inches();
    type_in(&mut w, "textdialog.tabs.position", "3");
    click_on(&mut w, "textdialog.tabs.add");
    click_on(&mut w, "textdialog.tabs.stop.0");
    type_in(&mut w, "textdialog.tabs.position", "3");
    click_on(&mut w, "textdialog.tabs.modify");
    assert!(labels(&w).iter().any(|words| words.contains("already")), "the list shown has 3 in: {:?}", labels(&w));
    assert_eq!(listed(&w), ["2 in Left", "3 in Left"]);
    ok_is_one_step(&mut w);
    assert_eq!(held_stops(&w, first), left_stops(&[1.0, 3.0]));
    assert_eq!(held_stops(&w, second), left_stops(&[2.0, 3.0]));
}

/// A Modify that leaves the stop as it was has changed nothing: OK writes nothing, and no shape is given the list shown.
#[test]
fn a_modify_that_changes_nothing_keeps_each_shapes_own_stops() {
    let (mut w, first, second) = mixed_showing_two_inches();
    click_on(&mut w, "textdialog.tabs.stop.0");
    click_on(&mut w, "textdialog.tabs.modify");
    let before = revision(&w);
    click_on(&mut w, "textdialog.ok");
    assert!(dialog_tab(&w).is_null());
    assert_eq!(revision(&w), before);
    assert_eq!(held_stops(&w, first), left_stops(&[1.0]));
    assert_eq!(held_stops(&w, second), left_stops(&[2.0]));
}

/// A rubber band round both lists the backmost shape's stops (the one drawn first), "1 in Left".
#[test]
fn v6_a_rubber_band_lists_the_backmost_shapes_stops() {
    let (mut w, first, second) = window_with_two_stop_lists();
    run_command(&mut w, "edit.select", json!({"ids": []}));
    drag_with(&mut w, (2.5, 6.8), (9.8, 3.2), Modifiers::NONE);
    assert_eq!(w.state().selection(), [first, second], "back to front");
    open(&mut w, "Tabs");
    assert_eq!(listed(&w), ["1 in Left"]);
}

/// Remove All gives the shapes one empty list, and what was added before it goes with it: the next Add and OK give both that list.
#[test]
fn remove_all_on_a_mixed_selection_gives_the_shapes_one_list() {
    let (mut w, first, second) = window_with_two_stop_lists();
    open_tabs_on(&mut w, [second, first]);
    type_in(&mut w, "textdialog.tabs.position", "3");
    click_on(&mut w, "textdialog.tabs.add");
    click_on(&mut w, "textdialog.tabs.remove_all");
    assert!(listed(&w).is_empty());
    type_in(&mut w, "textdialog.tabs.position", "4");
    click_on(&mut w, "textdialog.tabs.add");
    assert!(is_enabled(&w, "textdialog.tabs.add"));
    ok_is_one_step(&mut w);
    assert_eq!(held_stops(&w, first), left_stops(&[4.0]));
    assert_eq!(held_stops(&w, second), left_stops(&[4.0]));
    undo(&mut w);
    assert_eq!(held_stops(&w, first), left_stops(&[1.0]));
    assert_eq!(held_stops(&w, second), left_stops(&[2.0]));
}

/// A shape holding 60 stops takes a new slot 2 in place of its own second stop: it holds 60 stops still, so nothing is refused, and the other shape gains the stop (the slot law never passes the
/// longest of the lists).
#[test]
fn a_mixed_selection_a_shape_of_which_is_full_takes_the_slot_in_place_of_a_stop() {
    let (mut w, first, second) = window_with_two_stop_lists();
    let sixty: Vec<serde_json::Value> = (1..=60).map(|n| json!({"position": f64::from(n) * 0.1})).collect();
    run_command(&mut w, "text.format", json!({"ids": [first], "tabs": sixty}));
    open_tabs_on(&mut w, [second, first]);
    type_in(&mut w, "textdialog.tabs.position", "9");
    click_on(&mut w, "textdialog.tabs.add");
    ok_is_one_step(&mut w);
    assert_eq!(held_stops(&w, first).len(), 60, "slot 2 took the place of its second stop");
    assert!(held_stops(&w, first).iter().any(|(place, _)| (*place - 9.0).abs() < 1.0e-9));
    assert!(held_stops(&w, first).iter().all(|(place, _)| (*place - 0.2).abs() > 1.0e-9));
    assert_eq!(held_stops(&w, second), left_stops(&[2.0, 9.0]));
}

// ---- the slot law (census answers (c)) -----------------------------------------------

/// Rectangle 1 holds 1 in Left and Rectangle 2 2 in Left, Rectangle 2 selected first. Add 0.5 in Left and OK: both hold exactly 0.5 in and 2 in, so Rectangle 1's own 1 in
/// is gone (slot 1 changed and slot 2 is new). One Undo gives back 1 in and 2 in.
#[test]
fn cm16_96_a_stop_added_before_the_shown_one_gives_both_shapes_the_slots() {
    let (mut w, first, second) = mixed_showing_two_inches();
    type_in(&mut w, "textdialog.tabs.position", "0.5");
    click_on(&mut w, "textdialog.tabs.add");
    assert_eq!(listed(&w), ["0.5 in Left", "2 in Left"]);
    ok_gives_both(&mut w, first, second, &[(0.5, "0"), (2.0, "0")]);
}

/// A group of Rectangle 1 (1 in Left) and Rectangle 2 (2 in Left), and a free Rectangle 3 holding 4 in Left, dropped clear of the group → the window, the group and the three rectangles.
fn window_with_group_and_free_stop_lists() -> (Window, u32, u32, u32, u32) {
    let (mut w, group, first, second) = window_with_grouped_stop_lists();
    drag_tile_to(&mut w, "Rectangle", 6.0, 2.0);
    let free = *shape_ids(&w).iter().find(|id| **id != group).expect("the free rectangle");
    run_command(&mut w, "shape.set_text", json!({"id": free, "text": "Free"}));
    run_command(&mut w, "text.format", json!({"ids": [free], "tabs": [{"position": 4.0, "alignment": "left"}]}));
    (w, group, first, second, free)
}

/// **(c)**: the group selected first and the free rectangle second, so the list is the group's, empty. Add 5 in Left and OK: the group, both members and the free rectangle hold
/// 5 in Left alone, one row each, in one undo step. One Undo gives back 1, 2 and 4 in and the group's empty section.
#[test]
fn cm16_118_c_a_group_beside_a_free_shape_gives_everything_the_stop() {
    let (mut w, group, first, second, free) = window_with_group_and_free_stop_lists();
    open_tabs_on(&mut w, [group, free]);
    assert!(listed(&w).is_empty(), "the group's own list, empty: {:?}", listed(&w));
    type_in(&mut w, "textdialog.tabs.position", "5");
    click_on(&mut w, "textdialog.tabs.add");
    assert_eq!(listed(&w), ["5 in Left"]);
    ok_is_one_step(&mut w);
    for id in [group, first, second, free] {
        assert_eq!(held_stops(&w, id), left_stops(&[5.0]), "shape {id}: 5 in alone");
        assert_eq!(held(&w, id, Some("Tabs"), 1, "Position0"), None, "shape {id}: one row");
    }
    assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label()), Some("Character Properties"));
    undo(&mut w);
    assert!(held_stops(&w, group).is_empty(), "the group's empty section comes back");
    assert_eq!(held_stops(&w, first), left_stops(&[1.0]));
    assert_eq!(held_stops(&w, second), left_stops(&[2.0]));
    assert_eq!(held_stops(&w, free), left_stops(&[4.0]));
}

/// The slot law on a group that holds a list of its own, beside a shape: a changed slot goes to every shape and a slot the change does not reach keeps each shape's own stop.
#[test]
fn a_changed_slot_of_a_groups_list_reaches_the_free_shape_and_keeps_its_other_stops() {
    let (mut w, group, first, second, free) = window_with_group_and_free_stop_lists();
    run_command(&mut w, "text.format", json!({"ids": [group], "tabs": [{"position": 3.0, "alignment": "left"}]}));
    run_command(
        &mut w,
        "text.format",
        json!({"ids": [free], "tabs": [{"position": 3.0, "alignment": "left"}, {"position": 8.0, "alignment": "left"}]}),
    );
    open_tabs_on(&mut w, [group, free]);
    assert_eq!(listed(&w), ["3 in Left"]);
    click_on(&mut w, "textdialog.tabs.stop.0");
    type_in(&mut w, "textdialog.tabs.position", "4");
    click_on(&mut w, "textdialog.tabs.modify");
    assert_eq!(listed(&w), ["4 in Left"]);
    ok_is_one_step(&mut w);
    for id in [group, first, second] {
        assert_eq!(held_stops(&w, id), left_stops(&[4.0]), "shape {id}");
    }
    assert_eq!(held_stops(&w, free), left_stops(&[4.0, 8.0]), "the free rectangle's slot 2 stays");
}

// ---- one selected shape that holds several (census answer) ------------------------

/// The drawing of [`window_with_two_stop_lists`] (Rectangle 1 with 1 in Left, Rectangle 2 with 2 in Left), grouped, the group selected → the window, the group and the two rectangles.
fn window_with_grouped_stop_lists() -> (Window, u32, u32, u32) {
    let (mut w, first, second) = window_with_two_stop_lists();
    run_command(&mut w, "shape.group", json!({"ids": [first, second]}));
    let group = shape_ids(&w)[0];
    run_command(&mut w, "edit.select", json!({"ids": [group]}));
    w.rest();
    (w, group, first, second)
}

/// The group selected, the Tabs list is the group's own, which holds none, and Remove is off; a group is one shape, so the list is not "the first shape's" of a mixed selection.
#[test]
fn cm16_104_a_selected_group_lists_its_own_stops_and_is_never_mixed() {
    let (mut w, group, _first, _second) = window_with_grouped_stop_lists();
    open(&mut w, "Tabs");
    assert!(listed(&w).is_empty(), "the group's own stops, none: {:?}", listed(&w));
    assert!(is_enabled(&w, "textdialog.tabs.add"));
    assert!(!is_enabled(&w, "textdialog.tabs.remove"), "Remove is off on an empty list");
    assert!(!is_enabled(&w, "textdialog.tabs.remove_all"), "and Remove All too: there is nothing to remove");
    assert!(w.query_by_label_contains("first shape").is_none(), "one group is one shape: no note of a mixed list");
    assert!(held_stops(&w, group).is_empty());
}

/// Add 3 in Left and OK: the group and both rectangles each hold one row with 3 in Left alone, in one undo step "Character Properties"; one Undo gives back each rectangle's own stop. Then 1 in Right: each holds that alone.
#[test]
fn cm16_104_add_on_a_group_gives_the_group_and_every_member_the_list() {
    let (mut w, group, first, second) = window_with_grouped_stop_lists();
    open(&mut w, "Tabs");
    type_in(&mut w, "textdialog.tabs.position", "3");
    click_on(&mut w, "textdialog.tabs.add");
    assert_eq!(listed(&w), ["3 in Left"]);
    ok_is_one_step(&mut w);
    for id in [group, first, second] {
        assert_eq!(held_stops(&w, id), left_stops(&[3.0]), "shape {id}: the rectangles' own 1 in and 2 in are gone");
    }
    assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label()), Some("Character Properties"));
    undo(&mut w);
    assert!(held_stops(&w, group).is_empty(), "the group's empty section comes back");
    assert_eq!(held_stops(&w, first), left_stops(&[1.0]));
    assert_eq!(held_stops(&w, second), left_stops(&[2.0]));
    // The group selected again, 1 in Right, a place Rectangle 1 held: each holds that alone.
    run_command(&mut w, "edit.select", json!({"ids": [group]}));
    open(&mut w, "Tabs");
    type_in(&mut w, "textdialog.tabs.position", "1");
    click_on(&mut w, "textdialog.tabs.align.right");
    click_on(&mut w, "textdialog.tabs.add");
    ok_is_one_step(&mut w);
    for id in [group, first, second] {
        assert_eq!(held_stops(&w, id), cells(&[(1.0, "2")]), "shape {id}: 1 in Right alone");
    }
}

/// With the group's own list given, the dialog on the group shows it, and Remove takes it from the group and every member.
#[test]
fn cm16_104_remove_on_a_group_takes_the_list_from_every_member() {
    let (mut w, group, first, second) = window_with_grouped_stop_lists();
    run_command(&mut w, "text.format", json!({"ids": [group], "tabs": [{"position": 3, "alignment": "left"}]}));
    open(&mut w, "Tabs");
    assert_eq!(listed(&w), ["3 in Left"]);
    click_on(&mut w, "textdialog.tabs.stop.0");
    click_on(&mut w, "textdialog.tabs.remove");
    ok_is_one_step(&mut w);
    for id in [group, first, second] {
        assert!(held_stops(&w, id).is_empty(), "shape {id}");
    }
}

/// A rectangle selected alone inside the group is a shape of its own: the list shows its own 2 in Left.
#[test]
fn cm16_104_a_member_selected_alone_lists_its_own_stops() {
    let (mut w, group, first, second) = window_with_grouped_stop_lists();
    run_command(&mut w, "edit.select", json!({"ids": [second]}));
    w.rest();
    open(&mut w, "Tabs");
    assert_eq!(listed(&w), ["2 in Left"]);
    click_on(&mut w, "textdialog.cancel");
    run_command(&mut w, "edit.select", json!({"ids": [first]}));
    w.rest();
    open(&mut w, "Tabs");
    assert_eq!(listed(&w), ["1 in Left"]);
    let _ = group;
}

/// Pictures of the Tabs tab on a selected group and on a member selected alone, written to the folder `TABS_INNER_SHOTS` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Tabs tab to TABS_INNER_SHOTS, for a person to look at"]
fn a_look_at_the_tabs_tab_on_a_group() {
    let dir = std::path::PathBuf::from(std::env::var_os("TABS_INNER_SHOTS").expect("TABS_INNER_SHOTS names the folder to write to"));
    let textures = crate::stencils::Textures::default();
    let session = diacraft_testkit::fixtures::landscape_session();
    let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window_with(app, [1280.0, 900.0], textures.clone());
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    for (x, words, place) in [(2.0, "Rectangle 1", 1.0), (6.0, "Rectangle 2", 2.0)] {
        run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[x, 5.0], [x + 2.0, 6.0]]}));
        let id = *shape_ids(&w).last().unwrap();
        run_command(&mut w, "shape.set_text", json!({"id": id, "text": words}));
        run_command(&mut w, "text.format", json!({"ids": [id], "tabs": [{"position": place, "alignment": "left"}]}));
    }
    let ids = shape_ids(&w);
    run_command(&mut w, "shape.group", json!({"ids": ids}));
    let group = shape_ids(&w)[0];
    run_command(&mut w, "edit.select", json!({"ids": [group]}));
    w.rest();
    open(&mut w, "Tabs");
    crate::stencils::save_png(&dir.join("group-own-list.png"), crate::stencils::paint(&w, &textures));
    type_in(&mut w, "textdialog.tabs.position", "3");
    click_on(&mut w, "textdialog.tabs.add");
    crate::stencils::save_png(&dir.join("group-added.png"), crate::stencils::paint(&w, &textures));
    click_on(&mut w, "textdialog.ok");
    run_command(&mut w, "edit.select", json!({"ids": [ids[1]]}));
    w.rest();
    open(&mut w, "Tabs");
    crate::stencils::save_png(&dir.join("member-after-ok.png"), crate::stencils::paint(&w, &textures));
}

/// Pictures of the Tabs tab on two rectangles whose stops differ, before and after an Add and OK, written to the folder `TABS_SLOTS_SHOTS` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Tabs tab to TABS_SLOTS_SHOTS, for a person to look at"]
fn a_look_at_the_tabs_tab_on_shapes_whose_stops_differ() {
    let dir = std::path::PathBuf::from(std::env::var_os("TABS_SLOTS_SHOTS").expect("TABS_SLOTS_SHOTS names the folder to write to"));
    let textures = crate::stencils::Textures::default();
    let session = diacraft_testkit::fixtures::landscape_session();
    let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window_with(app, [1280.0, 900.0], textures.clone());
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    for (x, words, place) in [(2.0, "Rectangle 1", 1.0), (6.0, "Rectangle 2", 2.0)] {
        run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[x, 5.0], [x + 2.0, 6.0]]}));
        let id = *shape_ids(&w).last().unwrap();
        run_command(&mut w, "shape.set_text", json!({"id": id, "text": words}));
        run_command(&mut w, "text.format", json!({"ids": [id], "tabs": [{"position": place, "alignment": "left"}]}));
    }
    let ids = shape_ids(&w);
    open_tabs_on(&mut w, [ids[1], ids[0]]);
    crate::stencils::save_png(&dir.join("mixed-opened.png"), crate::stencils::paint(&w, &textures));
    type_in(&mut w, "textdialog.tabs.position", "0.5");
    click_on(&mut w, "textdialog.tabs.add");
    crate::stencils::save_png(&dir.join("mixed-added.png"), crate::stencils::paint(&w, &textures));
    click_on(&mut w, "textdialog.ok");
    open_tabs_on(&mut w, [ids[0], ids[1]]);
    crate::stencils::save_png(&dir.join("first-after-ok.png"), crate::stencils::paint(&w, &textures));
}
