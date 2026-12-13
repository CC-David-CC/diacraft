//! Insert › New Page › **Background Page...** opens Page Setup on Page Properties for a background page that is not made yet (the census's
//! F375 point). The dialog shows Type Background, the name Background-N (the first N no page is called by), the background None, the drawing's units and a quiet,
//! clear "Open page in new window" box; OK adds the page with what the draft holds, in one undo step, and Cancel and Esc add nothing. `page.add` itself, from a script, never opens a
//! dialog. The fixture is a US drawing (inches), so the units are pinned.

use egui::accesskit::Toggled;
use egui::{Key, Modifiers, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::editing::{key, type_text};
use crate::support::{Rest, Window, click, drawing_window, press, run_command};

fn pages(w: &Window) -> Vec<(u32, String, bool, Option<u32>)> {
    w.state().session().document().unwrap().pages.iter().map(|p| (p.id, p.name.to_string(), p.background, p.back_page)).collect()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// What the window says of the dialog's draft (`pageSetupDraft`, null while the dialog is closed).
fn draft(w: &Window) -> Value {
    w.state().window_state()["pageSetupDraft"].clone()
}

/// The window on the Insert tab, with New Page › Background Page... chosen as a person chooses it: New Page is a split button, so
/// its arrow, "New Page options", opens the menu.
fn background_page_item(w: &mut Window) {
    run_command(w, "window.tab", json!({"tab": "Insert"}));
    w.get_by_label("New Page options").click();
    w.step();
    w.step();
    let item = w.get_by_label("Background Page...");
    assert!(!item.accesskit_node().is_disabled(), "the item works in a drawing");
    item.click();
    w.rest();
}

fn opened() -> Window {
    let mut w = drawing_window([1280.0, 900.0]);
    background_page_item(&mut w);
    w
}

/// Types `text` over what the Name box holds.
fn type_name(w: &mut Window, text: &str) {
    let at = rect_of(w, "pagesetup.name").center();
    click(w, at);
    key(w, Key::A, crate::saving::ctrl());
    type_text(w, text);
}

// ---------------------------------------------------------------------------------------------------------------------- what opens

/// F375: the item opens Page Setup on Page Properties as a new background page's draft, and adds no page yet.
#[test]
fn background_page_opens_page_setup_on_page_properties_for_a_new_background_page() {
    let w = opened();
    let state = w.state().window_state();
    assert_eq!(state["pageSetup"], "Page Properties", "the dialog opens on Page Properties");
    assert_eq!(pages(&w), [(1, "Page-1".to_owned(), false, None)], "no page is made while the dialog is open");
    let d = draft(&w);
    assert_eq!(d["new"], "background", "the draft is of a page that is not made yet");
    assert_eq!(d["type"], "background", "Type is Background");
    assert_eq!(d["name"], "Background-1");
    assert_eq!(d["background"], Value::Null, "the background is None");
    assert_eq!(d["units"], "Inches", "a US drawing: the units of the page on view, fractional inches");
    assert_eq!(d["newWindow"], false);
    // What a person sees: the Name box holds the name, Background is the Type chosen, the Background box reads None, and the new-window box is quiet and clear.
    assert_eq!(w.get_by_role_and_label(egui::accesskit::Role::TextInput, "Page name").value().as_deref(), Some("Background-1"));
    assert!(is_enabled(&w, "pagesetup.type.background") && is_enabled(&w, "pagesetup.type.foreground"));
    assert_eq!(w.get_by_role_and_label(egui::accesskit::Role::ComboBox, "Background page").value().as_deref(), Some("None"));
    assert_eq!(w.get_by_role_and_label(egui::accesskit::Role::ComboBox, "Measurement units").value().as_deref(), Some("Inches"));
    assert!(!is_enabled(&w, "pagesetup.new_window"), "one drawing window: the box is quiet");
    let new_window = w.get_by_role_and_label(egui::accesskit::Role::CheckBox, "Open page in new window");
    assert_eq!(new_window.accesskit_node().toggled(), Some(Toggled::False), "and clear");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Cancel adds nothing, and so does Esc; no undo step is made.
#[test]
fn cancel_and_escape_add_no_page() {
    let mut w = opened();
    let steps = undo_steps(&w);
    press(&mut w, "pagesetup.cancel");
    w.rest();
    assert_eq!(w.state().window_state()["pageSetup"], Value::Null, "the dialog is closed");
    assert_eq!(pages(&w), [(1, "Page-1".to_owned(), false, None)], "the page count is unchanged");
    assert_eq!(undo_steps(&w), steps, "and nothing was done to undo");
    background_page_item(&mut w);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().window_state()["pageSetup"], Value::Null);
    assert_eq!(pages(&w), [(1, "Page-1".to_owned(), false, None)]);
    assert_eq!(undo_steps(&w), steps);
}

/// OK adds Background-1 as a background page, shows it, and one Undo takes it away.
#[test]
fn ok_adds_background_1_as_a_background_page_in_one_undo_step() {
    let mut w = opened();
    let steps = undo_steps(&w);
    press(&mut w, "pagesetup.ok");
    w.rest();
    assert_eq!(w.state().window_state()["pageSetup"], Value::Null, "OK closes the dialog");
    assert_eq!(
        pages(&w),
        [(2, "Background-1".to_owned(), true, None), (1, "Page-1".to_owned(), false, None)],
        "a background page, kept before the pages that are not backgrounds as a file lists them"
    );
    assert_eq!(w.state().window_state()["page"], 2, "the new page is on view, where what is drawn on it is");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(pages(&w), [(1, "Page-1".to_owned(), false, None)]);
    // A second one is Background-2, after the first.
    background_page_item(&mut w);
    press(&mut w, "pagesetup.ok");
    w.rest();
    background_page_item(&mut w);
    assert_eq!(draft(&w)["name"], "Background-2");
    press(&mut w, "pagesetup.ok");
    w.rest();
    let names: Vec<String> = pages(&w).into_iter().map(|(_, name, ..)| name).collect();
    assert_eq!(names, ["Background-1", "Background-2", "Page-1"]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// Every field the person set reaches the new page, and all of it is one undo step: the name typed, the background chosen for it, and an orientation on another tab.
#[test]
fn ok_adds_the_page_with_every_field_of_the_draft_in_one_undo_step() {
    let mut w = drawing_window([1280.0, 900.0]);
    run_command(&mut w, "page.add", json!({"name": "Frame", "background": true}));
    background_page_item(&mut w);
    let steps = undo_steps(&w);
    type_name(&mut w, "Watermark");
    // Its own background: Frame.
    press(&mut w, "pagesetup.background");
    w.get_all_by_label("Frame").last().unwrap().click();
    w.rest();
    // And another orientation, on the Page Size tab (the page on view is landscape).
    press(&mut w, "pagesetup.tab.Page Size");
    press(&mut w, "pagesetup.orientation.portrait");
    press(&mut w, "pagesetup.ok");
    w.rest();
    assert_eq!(w.state().window_state()["pageSetup"], Value::Null, "OK closes the dialog");
    let made = pages(&w).into_iter().find(|p| p.1 == "Watermark").expect("the page is made with the name typed");
    assert!(made.2, "a background page");
    assert_eq!(made.3, Some(2), "shown over Frame");
    let setup = w.state_mut().execute("page.setup", &json!({"page": made.0})).unwrap();
    assert_eq!(setup["orientation"], "portrait");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert_eq!(w.state().session().history().unwrap().next_undo_label(), Some("Add background page"));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(pages(&w), [(2, "Frame".to_owned(), true, None), (1, "Page-1".to_owned(), false, None)], "one undo takes all of it away");
    assert_eq!(w.state().ui_panics(), 0);
}

// ---------------------------------------------------------------------------------------------------------------------- the name

/// A name already taken gives the next free one, compared without regard to case.
#[test]
fn a_name_already_taken_gives_the_next_free_one() {
    let mut w = drawing_window([1280.0, 900.0]);
    run_command(&mut w, "page.add", json!({"name": "Background-1", "background": true}));
    run_command(&mut w, "page.add", json!({"name": "background-2"}));
    background_page_item(&mut w);
    assert_eq!(draft(&w)["name"], "Background-3");
    assert_eq!(w.get_by_role_and_label(egui::accesskit::Role::TextInput, "Page name").value().as_deref(), Some("Background-3"));
    press(&mut w, "pagesetup.ok");
    w.rest();
    assert!(pages(&w).iter().any(|p| p.1 == "Background-3" && p.2));
}

/// A name changed in the draft is the new page's name.
#[test]
fn a_name_changed_in_the_draft_is_the_new_pages_name() {
    let mut w = opened();
    type_name(&mut w, "Letterhead");
    assert_eq!(draft(&w)["name"], "Letterhead");
    press(&mut w, "pagesetup.ok");
    w.rest();
    assert_eq!(pages(&w), [(2, "Letterhead".to_owned(), true, None), (1, "Page-1".to_owned(), false, None)]);
    // A name another page has is refused in words, and the dialog stays with nothing made.
    background_page_item(&mut w);
    type_name(&mut w, "page-1");
    press(&mut w, "pagesetup.ok");
    w.rest();
    assert_eq!(w.state().window_state()["pageSetup"], "Page Properties", "the dialog stays");
    assert_eq!(pages(&w).len(), 2, "nothing is made");
}

/// Type Foreground in the draft makes a page that is not a background; the name the dialog offered when it opened stays, whatever the Type is switched to
/// (owner ruling 2026-12-12, census part 60 addendum 1), and so does a name the person typed.
#[test]
fn foreground_in_the_draft_adds_a_page_that_is_not_a_background() {
    let mut w = opened();
    press(&mut w, "pagesetup.type.foreground");
    assert_eq!(draft(&w)["type"], "foreground");
    assert_eq!(draft(&w)["name"], "Background-1", "the name the dialog offered stays when the Type is switched");
    assert_eq!(w.get_by_role_and_label(egui::accesskit::Role::TextInput, "Page name").value().as_deref(), Some("Background-1"));
    press(&mut w, "pagesetup.type.background");
    assert_eq!(draft(&w)["type"], "background");
    assert_eq!(draft(&w)["name"], "Background-1", "and when it is switched back");
    type_name(&mut w, "Notes");
    press(&mut w, "pagesetup.type.foreground");
    assert_eq!(draft(&w)["name"], "Notes", "a typed name stays");
    press(&mut w, "pagesetup.ok");
    w.rest();
    assert_eq!(pages(&w), [(1, "Page-1".to_owned(), false, None), (2, "Notes".to_owned(), false, None)]);
    assert_eq!(w.state().session().history().unwrap().next_undo_label(), Some("New Page"));
}

/// OK with the Type switched and no name typed adds the page under the name the dialog offered: Background-1 as a page that is not a background.
#[test]
fn ok_with_the_type_switched_keeps_the_offered_name() {
    let mut w = opened();
    press(&mut w, "pagesetup.type.foreground");
    press(&mut w, "pagesetup.ok");
    w.rest();
    assert_eq!(pages(&w), [(1, "Page-1".to_owned(), false, None), (2, "Background-1".to_owned(), false, None)]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A dialog for a new foreground page (`window.pageSetup` with `new` `foreground`; no menu item opens it) offers `Page-N`, the page's own default name, and the name stays when
/// the Type is switched to Background; OK adds a background page of that name in one undo step.
#[test]
fn a_new_foreground_pages_name_stays_when_the_type_is_switched_to_background() {
    let mut w = drawing_window([1280.0, 900.0]);
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Properties", "new": "foreground"}));
    assert_eq!(draft(&w)["new"], "foreground");
    assert_eq!(draft(&w)["type"], "foreground");
    assert_eq!(draft(&w)["name"], "Page-2", "the name a new page is given");
    assert_eq!(pages(&w), [(1, "Page-1".to_owned(), false, None)], "no page is made while the dialog is open");
    press(&mut w, "pagesetup.type.background");
    assert_eq!(draft(&w)["type"], "background");
    assert_eq!(draft(&w)["name"], "Page-2", "the name the dialog offered stays when the Type is switched");
    assert_eq!(w.get_by_role_and_label(egui::accesskit::Role::TextInput, "Page name").value().as_deref(), Some("Page-2"));
    press(&mut w, "pagesetup.type.foreground");
    assert_eq!(draft(&w)["name"], "Page-2", "and when it is switched back");
    press(&mut w, "pagesetup.type.background");
    let steps = undo_steps(&w);
    press(&mut w, "pagesetup.ok");
    w.rest();
    assert_eq!(w.state().window_state()["pageSetup"], Value::Null, "OK closes the dialog");
    assert_eq!(pages(&w), [(2, "Page-2".to_owned(), true, None), (1, "Page-1".to_owned(), false, None)], "a background page named Page-2");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert_eq!(w.state().session().history().unwrap().next_undo_label(), Some("Add background page"));
    // The next dialog for a new foreground page offers the next number, and a page made from it with the Type as offered is a page that is not a background.
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Properties", "new": "foreground"}));
    assert_eq!(draft(&w)["name"], "Page-3");
    press(&mut w, "pagesetup.ok");
    w.rest();
    assert_eq!(pages(&w), [(2, "Page-2".to_owned(), true, None), (1, "Page-1".to_owned(), false, None), (3, "Page-3".to_owned(), false, None)]);
    run_command(&mut w, "edit.undo", json!({}));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(pages(&w), [(1, "Page-1".to_owned(), false, None)], "one undo for each page");
    assert_eq!(w.state().ui_panics(), 0);
}

// ---------------------------------------------------------------------------------------------------------------------- what stays as it was

/// `page.add` from a script, the control channel or the command line never opens a dialog: the page is made at once.
#[test]
fn page_add_from_a_script_never_opens_the_dialog() {
    let mut w = drawing_window([1280.0, 900.0]);
    run_command(&mut w, "page.add", json!({"background": true}));
    assert_eq!(w.state().window_state()["pageSetup"], Value::Null);
    assert_eq!(pages(&w), [(2, "VBackground-1".to_owned(), true, None), (1, "Page-1".to_owned(), false, None)]);
    // Blank Page still adds a page at once.
    run_command(&mut w, "window.tab", json!({"tab": "Insert"}));
    w.get_by_label("New Page options").click();
    w.step();
    w.step();
    w.get_by_label("Blank Page").click();
    w.rest();
    assert_eq!(w.state().window_state()["pageSetup"], Value::Null);
    assert_eq!(pages(&w).len(), 3);
}

/// The window command takes `new`, and refuses a word it does not know; Page Setup on an existing page has no new-window box and keeps its name.
#[test]
fn the_window_command_opens_the_draft_and_page_setup_of_a_page_is_unchanged() {
    let mut w = drawing_window([1280.0, 900.0]);
    let refused = w.state_mut().execute("window.pageSetup", &json!({"tab": "Page Properties", "new": "sideways"})).unwrap_err().to_string();
    assert!(refused.contains("background") && refused.contains("foreground"), "{refused}");
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Properties"}));
    let d = draft(&w);
    assert_eq!(d["new"], Value::Null, "the dialog of the page on view");
    assert_eq!(d["name"], "Page-1");
    assert!(w.state().element("pagesetup.new_window").is_none(), "the box is only for a page not made yet");
    assert_eq!(w.get_by_role_and_label(egui::accesskit::Role::ComboBox, "Measurement units").value().as_deref(), Some("Inches"));
    run_command(&mut w, "window.pageSetup", json!({"close": true}));
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Size", "new": "background"}));
    assert_eq!(w.state().window_state()["pageSetup"], "Page Size");
    assert_eq!(draft(&w)["new"], "background");
    assert_eq!(pages(&w).len(), 1);
}

/// A metric drawing's new page has its units.
#[test]
fn the_units_are_the_drawings() {
    let mut w = drawing_window([1280.0, 900.0]);
    run_command(&mut w, "file.new", json!({"units": "metric"}));
    background_page_item(&mut w);
    assert_eq!(draft(&w)["units"], "Millimeters");
}

/// CodeRabbit s5-13 #11: OK makes the new page with the setup the dialog showed, though a program changed the page it started from while the dialog was open.
#[test]
fn ok_gives_the_new_page_the_setup_the_dialog_showed() {
    let mut w = opened();
    let shown = w.state_mut().execute("page.setup", &json!({"page": 1})).unwrap();
    run_command(&mut w, "page.size", json!({"width": 20, "height": 30, "page": 1}));
    run_command(&mut w, "page.scale", json!({"preset": "metric_1_100", "page": 1}));
    run_command(&mut w, "page.paper", json!({"preset": "a3", "orientation": "portrait", "page": 1}));
    run_command(&mut w, "page.auto_size", json!({"on": true, "page": 1}));
    let source_now = w.state_mut().execute("page.setup", &json!({"page": 1})).unwrap();
    assert_ne!(source_now["width"], shown["width"], "the page the dialog started from changed");
    press(&mut w, "pagesetup.ok");
    w.rest();
    assert!(draft(&w).is_null(), "{}", draft(&w));
    let new_id = pages(&w).iter().find(|(_, _, background, _)| *background).unwrap().0;
    let made = w.state_mut().execute("page.setup", &json!({"page": new_id})).unwrap();
    for key in ["width", "height", "drawing", "orientation", "units", "auto_size", "scale"] {
        assert_eq!(made[key], shown[key], "{key}: {made} against {shown}");
    }
    assert_eq!(made["paper"]["orientation"], shown["paper"]["orientation"], "{made}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of the dialog for a new page, written to the folder `BGNAME_SHOTS` names: the Background Page... dialog with Foreground chosen (it keeps Background-1), and the
/// dialog for a new foreground page with Background chosen (it keeps Page-2). Not a test of anything.
#[test]
#[ignore = "writes pictures of the new page's name to BGNAME_SHOTS, for a person to look at"]
fn a_look_at_the_name_of_a_new_page_when_the_type_is_switched() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("BGNAME_SHOTS").expect("BGNAME_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    let textures = Textures::default();
    let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
        .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window_with(app, [1280.0, 900.0], textures.clone());
    w.rest();
    let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{name}.png")), paint(w, &textures));
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Properties", "new": "background"}));
    w.rest();
    shot(&w, "background-page-offered");
    press(&mut w, "pagesetup.type.foreground");
    w.rest();
    shot(&w, "background-page-type-foreground-name-kept");
    assert_eq!(draft(&w)["name"], "Background-1");
    run_command(&mut w, "window.pageSetup", json!({"close": true}));
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Properties", "new": "foreground"}));
    w.rest();
    shot(&w, "foreground-page-offered");
    press(&mut w, "pagesetup.type.background");
    w.rest();
    shot(&w, "foreground-page-type-background-name-kept");
    assert_eq!(draft(&w)["name"], "Page-2");
    assert_eq!(w.state().ui_panics(), 0);
}
