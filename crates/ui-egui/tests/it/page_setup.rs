//! Page setup in the window: the Design tab's Page Setup group, the Page Setup dialog, the page tabs' add, menu, drag and rename, the Reorder
//! Pages dialog, and Auto Size growing the page under a view that follows the drawing. The pointer and the keyboard are given to egui as a person's
//! would be, and what is checked is the document they changed through commands.

use diacraft_engine::draw::paper::SIZES;
use egui::accesskit::Toggled;
use egui::{Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2, Rect, TouchPhase, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::editing::{at, click_at, drag_tile_to, drag_with, edit_window, frame_of, key, shape_ids, type_text};
use crate::support::{Rest, Window, click, drag, elements_named, input, move_to, press, run_command};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-3
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

/// The ids of the drawing's pages, in the order the file lists them.
fn page_ids(w: &Window) -> Vec<u32> {
    w.state().session().document().unwrap().pages.iter().map(|p| p.id).collect()
}

fn undo(w: &mut Window) {
    run_command(w, "edit.undo", json!({}));
}

/// `page.setup` of the first page (a query: it changes and journals nothing).
fn setup(w: &mut Window) -> Value {
    w.state_mut().execute("page.setup", &json!({})).unwrap()
}

fn setup_of(w: &mut Window, page: u32) -> Value {
    w.state_mut().execute("page.setup", &json!({"page": page})).unwrap()
}

/// A new drawing at 100% on the Design tab.
fn design_window() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Design"}));
    w
}

fn toggled(w: &Window, label: &str) -> Option<Toggled> {
    w.get_by_label(label).accesskit_node().toggled()
}

/// A click with the secondary button.
fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        input(w, Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
    }
    w.step();
    w.step();
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// A right click in the middle of the control named `name`.
fn right_click_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    right_click(w, at);
}

/// A click in the middle of the control named `name`.
fn click_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    click(w, at);
}

fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// Rolls the list `list` until the row `name` is inside it, where a click lands on it.
fn bring_into_list(w: &mut Window, name: &str, list: &str) {
    for _ in 0..40 {
        let (row, area) = (rect_of(w, name), rect_of(w, list));
        if row.top() >= area.top() && row.bottom() <= area.bottom() {
            return;
        }
        let pos = area.center();
        for _ in 0..3 {
            move_to(w, pos);
        }
        let dy = if row.top() < area.top() { 1.0 } else { -1.0 };
        w.input_mut().events.push(Event::MouseWheel {
            unit: MouseWheelUnit::Line,
            delta: vec2(0.0, dy),
            phase: TouchPhase::Move,
            modifiers: Modifiers::NONE,
            source: MouseWheelSource::Unknown,
        });
        for _ in 0..6 {
            w.step();
        }
    }
    panic!("{name} did not come into view");
}

fn open_dialog(w: &mut Window, tab: &str) {
    run_command(w, "window.pageSetup", json!({"tab": tab}));
    assert_eq!(w.state().window_state()["pageSetup"], tab);
}

fn ok(w: &mut Window) {
    press(w, "pagesetup.ok");
    w.rest();
}

/// Chooses the family `slug` in the Page Size tab's family box, which fills the size list with that family's sizes.
fn size_family(w: &mut Window, slug: &str) {
    press(w, "pagesetup.size.family");
    w.rest();
    press(w, &format!("pagesetup.size.family.{slug}"));
    w.rest();
}

// ---- the Design tab's Page Setup group -------------------------------------------------------------------------------------------------------

/// Orientation turns the page and the printer paper; the way the page is held is marked in its menu; the whole page is put in view; one undo step.
#[test]
fn orientation_turns_the_page_and_marks_the_way_it_is_held() {
    let mut w = design_window();
    let first = setup(&mut w);
    assert_eq!(first["orientation"], "landscape", "a new drawing is Letter on its side");
    press(&mut w, "ribbon.Design.PageOrientation");
    assert_eq!(toggled(&w, "Landscape"), Some(Toggled::True), "the page is held on its side: that row is marked");
    assert_ne!(toggled(&w, "Portrait"), Some(Toggled::True));
    let revision = w.state().session().revision();
    click_on(&mut w, "menu.PageOrientationPortrait");
    w.rest();
    assert_eq!(w.state().session().revision(), revision + 1, "one command");
    let turned = setup(&mut w);
    assert_eq!(turned["orientation"], "portrait");
    assert!(near(number(&turned["width"]), 8.5) && near(number(&turned["height"]), 11.0), "{turned}");
    assert_eq!(turned["paper"]["orientation"], "portrait", "and the paper with it");
    let area = rect_of(&w, "canvas");
    assert!(area.contains_rect(w.state().canvas_report().page.unwrap()), "the whole page is in view");
    press(&mut w, "ribbon.Design.PageOrientation");
    assert_eq!(toggled(&w, "Portrait"), Some(Toggled::True), "and the mark follows");
    w.input_mut().events.push(Event::Key { key: Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE });
    w.step();
    w.step();
    undo(&mut w);
    assert_eq!(setup(&mut w)["orientation"], "landscape");
}

/// Size lists the engine's named sizes, in their groups, marks the one the page has, and sets one: the page keeps its way round and the paper follows.
#[test]
fn size_lists_the_named_sizes_and_sets_one() {
    let mut w = design_window();
    press(&mut w, "ribbon.Design.PageSize");
    for preset in SIZES {
        assert!(w.state().element(&format!("size.item.{}", preset.id)).is_some(), "{} is listed", preset.id);
    }
    assert!(is_enabled(&w, "menu.PageFitToDrawing"), "Fit to Drawing works (fit_to_drawing.rs)");
    assert!(is_enabled(&w, "menu.MorePageSizes"));
    let revision = w.state().session().revision();
    click_on(&mut w, "size.item.legal");
    w.rest();
    assert_eq!(w.state().session().revision(), revision + 1, "one command");
    let legal = setup(&mut w);
    assert_eq!(legal["size"]["id"], "legal");
    assert_eq!(legal["orientation"], "landscape", "the page keeps its way round");
    assert!(near(number(&legal["width"]), 14.0) && near(number(&legal["height"]), 8.5), "{legal}");
    assert_eq!(legal["paper"]["kind"], 5, "and the printer paper is Legal too");
    press(&mut w, "ribbon.Design.PageSize");
    assert_eq!(toggled(&w, "Legal"), Some(Toggled::True), "the size the page has is marked");
    assert_ne!(toggled(&w, "Letter"), Some(Toggled::True));
    // More Page Sizes... is the dialog's Page Size tab.
    click_on(&mut w, "menu.MorePageSizes");
    w.rest();
    assert_eq!(w.state().window_state()["pageSetup"], "Page Size");
    assert!(w.state().is_modal_open(), "the dialog is a modal: nothing under it takes the keys or the pointer");
}

/// Auto Size is a toggle, pressed while the page grows by itself.
#[test]
fn auto_size_is_a_toggle_that_shows_whether_it_is_on() {
    let mut w = design_window();
    assert_ne!(toggled(&w, "Auto Size"), Some(Toggled::True), "a new page does not grow by itself");
    assert_eq!(setup(&mut w)["auto_size"], false);
    press(&mut w, "ribbon.Design.AutoSizePage");
    assert_eq!(setup(&mut w)["auto_size"], true);
    assert_eq!(toggled(&w, "Auto Size"), Some(Toggled::True));
    press(&mut w, "ribbon.Design.AutoSizePage");
    assert_eq!(setup(&mut w)["auto_size"], false);
    assert_ne!(toggled(&w, "Auto Size"), Some(Toggled::True));
    undo(&mut w);
    assert_eq!(setup(&mut w)["auto_size"], true, "each press is one undo step");
}

/// With Auto Size on, a drop past the right edge grows the page, and a drop past the left edge grows it on the left and carries the drawing: the
/// window reads the drawing again, and the view follows it, so that the shape dropped first stays where it was on the screen.
#[test]
fn a_drop_past_the_edge_grows_the_page_and_the_view_follows_a_drawing_that_was_carried() {
    let mut w = design_window();
    run_command(&mut w, "view.zoom", json!({"percent": 60}));
    press(&mut w, "ribbon.Design.AutoSizePage");
    drag_tile_to(&mut w, "Rectangle", 10.9, 4.0);
    let grown = setup(&mut w);
    assert!(near(number(&grown["width"]), 22.0), "the page took another sheet on the right: {}", grown["width"]);
    assert_eq!(w.state().page_view().map(|s| s.width), Some(22.0), "the window read it");
    let first = shape_ids(&w)[0];
    let doc = w.state().session().document().unwrap();
    let frame = diacraft_engine::draw::shape_frame(doc, doc.pages.get(0).unwrap().id, first).unwrap();
    let (cx, cy) = (frame.x + frame.width / 2.0, frame.y + frame.height / 2.0);
    let before = at(&w, cx, cy);
    drag_tile_to(&mut w, "Ellipse", 0.1, 4.0);
    let grown = setup(&mut w);
    assert!(near(number(&grown["width"]), 33.0), "and another on the left: {}", grown["width"]);
    let doc = w.state().session().document().unwrap();
    let frame = diacraft_engine::draw::shape_frame(doc, doc.pages.get(0).unwrap().id, first).unwrap();
    assert!(near(frame.x + frame.width / 2.0, cx + 11.0), "the engine carried the first shape: {} against {cx}", frame.x + frame.width / 2.0);
    let after = at(&w, frame.x + frame.width / 2.0, cy);
    assert!((after - before).length() < 1.5, "and the view followed: {before:?} then {after:?}");
    assert_eq!(w.state().ui_panics(), 0);
    undo(&mut w);
    assert!(near(number(&setup(&mut w)["width"]), 22.0), "the left growth was part of the drop's one undo step");
}

// ---- the Page Setup dialog -------------------------------------------------------------------------------------------------------------------

/// The launcher opens the dialog with the six tabs in the order of the spec; all six work (the last, Alt Text).
#[test]
fn the_dialog_has_the_six_tabs_of_the_spec_and_all_work() {
    let mut w = design_window();
    press(&mut w, "ribbon.Design.PageSetupDialog");
    assert_eq!(w.state().window_state()["pageSetup"], "Page Size", "the launcher opens Page Size");
    let mut tabs = elements_named(&w, "pagesetup.tab.");
    tabs.sort_by(|a, b| (a.1.min.y, a.1.min.x).partial_cmp(&(b.1.min.y, b.1.min.x)).unwrap());
    let names: Vec<&str> = tabs.iter().map(|(n, ..)| n.strip_prefix("pagesetup.tab.").unwrap()).collect();
    assert_eq!(names, ["Print Setup", "Page Size", "Drawing Scale", "Page Properties", "Layout and Routing", "Alt Text"]);
    let enabled: Vec<bool> = tabs.iter().map(|(.., e)| *e).collect();
    assert_eq!(enabled, [true; 6], "every tab works: Alt Text has its boxes");
    run_command(&mut w, "window.pageSetup", json!({"tab": "Alt Text"}));
    assert_eq!(w.state().window_state()["pageSetup"], "Alt Text", "the command opens the last tab");
    assert!(w.state_mut().execute("window.pageSetup", &json!({"tab": "Nonsense"})).is_err());
    // The launcher of the Backgrounds group opens Page Properties.
    run_command(&mut w, "window.pageSetup", json!({"close": true}));
    assert!(w.state().window_state()["pageSetup"].is_null());
    press(&mut w, "ribbon.Design.PageSetupPageDialog");
    assert_eq!(w.state().window_state()["pageSetup"], "Page Properties");
}

/// Shift+F5 opens the dialog on its Page Size tab and changes nothing, and it stands
/// aside while a shape's text box is open, so no dialog opens there.
#[test]
fn shift_f5_opens_the_page_setup_dialog_on_page_size() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 3.0, 6.0);
    let before = setup(&mut w);
    let revision = w.state().session().revision();
    let shapes = shape_ids(&w);
    key(&mut w, Key::F5, Modifiers::SHIFT);
    assert_eq!(w.state().window_state()["pageSetup"], "Page Size", "Shift+F5 opens Page Setup on Page Size");
    assert_eq!(w.state().session().revision(), revision, "opening the dialog changes nothing");
    assert_eq!(setup(&mut w), before, "and the page is as it was");
    assert_eq!(shape_ids(&w), shapes);
    run_command(&mut w, "window.pageSetup", json!({"close": true}));
    assert!(w.state().window_state()["pageSetup"].is_null());
    // The key stands aside while a text box is open.
    click_at(&mut w, 3.0, 6.0);
    key(&mut w, Key::F2, Modifiers::NONE);
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "the text box is open");
    key(&mut w, Key::F5, Modifiers::SHIFT);
    assert!(w.state().window_state()["pageSetup"].is_null(), "Shift+F5 stands aside while a text box is open");
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "the box is still open");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Shift+F11 adds a foreground page at the end, like the page on view in its
/// setup, and shows it; the selection plays no part, and one Undo takes it away and leaves the others in their order.
#[test]
fn shift_f11_adds_a_page_at_the_end_and_shows_it() {
    let mut w = design_window();
    run_command(&mut w, "page.add", json!({"name": "Second"}));
    run_command(&mut w, "page.add", json!({"name": "Third"}));
    let before = page_ids(&w);
    assert_eq!(before.len(), 3);
    run_command(&mut w, "page.select", json!({"id": before[0]}));
    run_command(&mut w, "page.size", json!({"preset": "a4"}));
    drag_tile_to(&mut w, "Rectangle", 3.0, 6.0);
    assert!(!shape_ids(&w).is_empty(), "a shape is selected");
    key(&mut w, Key::F11, Modifiers::SHIFT);
    let after = page_ids(&w);
    assert_eq!(after.len(), 4, "Shift+F11 appends one page");
    assert_eq!(after[..3], before[..], "the new page is at the end, after the others in their order");
    let made = after[3];
    assert_eq!(w.state().window_state()["page"], made, "the new page is shown");
    assert!(w.state().window_state()["textDialog"].is_null(), "Shift+F11 opens no Text dialog");
    assert_eq!(setup_of(&mut w, made)["size"]["id"], "a4", "the new page copies the setup of the page on view");
    undo(&mut w);
    assert_eq!(page_ids(&w), before, "one Undo takes the page away and keeps the others in their order");
    assert_eq!(w.state().window_state()["page"], before[0], "the first page is shown again");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The trap: F11 alone is the Text dialog and adds no page, Shift+F11 runs only the new command and opens no Text dialog,
/// and Shift+F5 still opens Page Setup on Page Size.
#[test]
fn f11_alone_opens_the_text_dialog_and_shift_f11_does_not() {
    let mut w = design_window();
    run_command(&mut w, "page.add", json!({"name": "Second"}));
    run_command(&mut w, "page.add", json!({"name": "Third"}));
    drag_tile_to(&mut w, "Rectangle", 3.0, 6.0);
    let before = page_ids(&w);
    key(&mut w, Key::F11, Modifiers::NONE);
    assert!(!w.state().window_state()["textDialog"].is_null(), "F11 alone opens the Text dialog");
    assert_eq!(page_ids(&w), before, "F11 alone adds no page");
    run_command(&mut w, "window.textDialog", json!({"close": true}));
    key(&mut w, Key::F11, Modifiers::SHIFT);
    assert!(w.state().window_state()["textDialog"].is_null(), "Shift+F11 opens no Text dialog");
    assert_eq!(page_ids(&w).len(), before.len() + 1, "Shift+F11 adds its page");
    key(&mut w, Key::F5, Modifiers::SHIFT);
    assert_eq!(w.state().window_state()["pageSetup"], "Page Size", "Shift+F5 still opens Page Setup on Page Size");
    run_command(&mut w, "window.pageSetup", json!({"close": true}));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A size and an orientation chosen in the dialog go on OK as one undo step; nothing goes before.
#[test]
fn ok_sends_the_size_and_the_orientation_as_one_undo_step_and_nothing_goes_before() {
    let mut w = design_window();
    let before = setup(&mut w);
    open_dialog(&mut w, "Page Size");
    let revision = w.state().session().revision();
    size_family(&mut w, "metric_iso");
    press(&mut w, "pagesetup.size.preset");
    w.rest();
    click_on(&mut w, "pagesetup.size.a4");
    w.rest();
    press(&mut w, "pagesetup.orientation.portrait");
    assert_eq!(w.state().session().revision(), revision, "the dialog has sent nothing yet");
    ok(&mut w);
    assert!(w.state().window_state()["pageSetup"].is_null(), "OK closes the dialog");
    let now = setup(&mut w);
    assert_eq!(now["size"]["id"], "a4");
    assert_eq!(now["orientation"], "portrait");
    assert!(near(number(&now["width"]), 210.0 / 25.4) && near(number(&now["height"]), 297.0 / 25.4), "{now}");
    assert_eq!(now["paper"]["kind"], 9, "A4 paper follows the size");
    undo(&mut w);
    assert_eq!(setup(&mut w), before, "one undo step puts the page back exactly");
}

/// Cancel and Escape close the dialog and send nothing.
#[test]
fn cancel_and_escape_send_nothing() {
    let mut w = design_window();
    let revision = w.state().session().revision();
    open_dialog(&mut w, "Page Size");
    press(&mut w, "pagesetup.size.preset");
    press(&mut w, "pagesetup.size.legal");
    press(&mut w, "pagesetup.cancel");
    w.rest();
    assert!(w.state().window_state()["pageSetup"].is_null());
    open_dialog(&mut w, "Page Size");
    press(&mut w, "pagesetup.size.preset");
    press(&mut w, "pagesetup.size.legal");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().window_state()["pageSetup"].is_null(), "Escape is Cancel");
    assert_eq!(w.state().session().revision(), revision);
    assert!(!w.state().is_dirty());
}

/// A custom size on an inch drawing is typed in inches; a text that is not a number is told in words that name the unit, and the dialog stays open.
#[test]
fn a_custom_size_is_typed_and_a_bad_number_is_refused_in_words() {
    let mut w = design_window();
    open_dialog(&mut w, "Page Size");
    press(&mut w, "pagesetup.size.custom");
    let width = rect_of(&w, "pagesetup.size.width").center();
    click(&mut w, width);
    key(&mut w, Key::A, crate::saving::ctrl());
    type_text(&mut w, "abc");
    let revision = w.state().session().revision();
    ok(&mut w);
    assert_eq!(w.state().window_state()["pageSetup"], "Page Size", "the dialog stays");
    assert_eq!(w.state().session().revision(), revision, "and nothing was sent");
    w.get_by_label_contains("numbers above 0 in inches");
    // (The words moved the dialog: the fields are found again.)
    let width = rect_of(&w, "pagesetup.size.width").center();
    click(&mut w, width);
    key(&mut w, Key::A, crate::saving::ctrl());
    type_text(&mut w, "5");
    let height = rect_of(&w, "pagesetup.size.height").center();
    click(&mut w, height);
    key(&mut w, Key::A, crate::saving::ctrl());
    type_text(&mut w, "7");
    ok(&mut w);
    let now = setup(&mut w);
    assert!(near(number(&now["width"]), 5.0) && near(number(&now["height"]), 7.0), "{now}");
    assert!(now["size"].is_null(), "a custom size is no named one");
    assert_eq!(now["orientation"], "portrait");
}

/// Turning the orientation in the dialog swaps the typed sizes, and a custom size with the orientation sends both.
#[test]
fn the_orientation_swaps_the_typed_size() {
    let mut w = design_window();
    open_dialog(&mut w, "Page Size");
    press(&mut w, "pagesetup.orientation.portrait");
    press(&mut w, "pagesetup.size.custom");
    ok(&mut w);
    let now = setup(&mut w);
    assert_eq!(now["orientation"], "portrait");
    assert!(near(number(&now["width"]), 8.5) && near(number(&now["height"]), 11.0), "the typed 11 x 8.5 swapped: {now}");
}

/// The Drawing Scale tab: a listed scale, and a custom one with units, both keep the page's size on paper.
#[test]
fn the_drawing_scale_tab_sets_a_listed_scale_and_a_custom_one() {
    let mut w = design_window();
    open_dialog(&mut w, "Drawing Scale");
    // Pre-defined scale, the Architectural family, then 1/4" = 1' 0" in the scale box.
    press(&mut w, "pagesetup.scale.predefined");
    w.rest();
    press(&mut w, "pagesetup.scale.family");
    w.rest();
    press(&mut w, "pagesetup.scale.family.architectural");
    w.rest();
    press(&mut w, "pagesetup.scale.preset");
    w.rest();
    click_on(&mut w, "pagesetup.scale.arch_1_4");
    w.rest();
    ok(&mut w);
    let now = setup(&mut w);
    assert_eq!(now["scale"]["preset"], "arch_1_4");
    assert!(near(number(&now["width"]), 11.0) && near(number(&now["height"]), 8.5), "the page keeps its size on paper: {now}");
    assert!(near(number(&now["drawing"]["width"]), 528.0), "and holds 528 drawing units across: {now}");
    // A custom scale: 1 inch on paper for 10 feet.
    open_dialog(&mut w, "Drawing Scale");
    press(&mut w, "pagesetup.scale.custom");
    for (name, text) in [("pagesetup.scale.paper", "1"), ("pagesetup.scale.drawing", "10")] {
        let field = rect_of(&w, name).center();
        click(&mut w, field);
        key(&mut w, Key::A, crate::saving::ctrl());
        type_text(&mut w, text);
    }
    // The paper's unit is inches already; the drawing's is feet.
    click_on(&mut w, "pagesetup.scale.drawing_unit");
    w.rest();
    w.get_by_label("ft").click();
    w.step();
    w.step();
    ok(&mut w);
    let now = setup(&mut w);
    assert_eq!(now["scale"]["preset"], "civil_10", "1 in = 10 ft is the listed scale of that ratio: {now}");
    assert_eq!(now["scale"]["drawing_unit"].as_str().map(str::to_lowercase), Some("ft".to_owned()));
}

/// The Print Setup tab: the printer paper and the way it is held go with `page.paper`; the page is not touched; what the engine cannot change yet
/// is drawn quiet.
#[test]
fn the_print_setup_tab_sets_the_paper_and_leaves_the_rest_quiet() {
    let mut w = design_window();
    open_dialog(&mut w, "Print Setup");
    for name in ["zoom", "fit", "margins", "centre_x", "centre_y", "grid"] {
        assert!(!is_enabled(&w, &format!("pagesetup.print.{name}")), "{name} cannot be changed yet");
    }
    let before = setup(&mut w);
    assert_eq!(before["paper"]["assumed"], true, "a new page names no paper");
    bring_into_list(&mut w, "pagesetup.paper.9", "pagesetup.paper.list");
    click_on(&mut w, "pagesetup.paper.9");
    w.rest();
    press(&mut w, "pagesetup.paper_orientation.portrait");
    ok(&mut w);
    let now = setup(&mut w);
    assert_eq!(now["paper"]["kind"], 9);
    assert_eq!(now["paper"]["orientation"], "portrait");
    assert_eq!(now["width"], before["width"], "the page's own size is not touched");
    assert_eq!(now["height"], before["height"]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// Page Properties: the page's name.
#[test]
fn the_page_properties_tab_renames_the_page() {
    let mut w = design_window();
    open_dialog(&mut w, "Page Properties");
    let name = rect_of(&w, "pagesetup.name").center();
    click(&mut w, name);
    key(&mut w, Key::A, crate::saving::ctrl());
    type_text(&mut w, "Overview");
    ok(&mut w);
    assert_eq!(setup(&mut w)["name"], "Overview");
    w.get_by_label("Overview");
    // An empty name is refused in words.
    open_dialog(&mut w, "Page Properties");
    let name = rect_of(&w, "pagesetup.name").center();
    click(&mut w, name);
    key(&mut w, Key::A, crate::saving::ctrl());
    key(&mut w, Key::Backspace, Modifiers::NONE);
    ok(&mut w);
    assert_eq!(w.state().window_state()["pageSetup"], "Page Properties", "the dialog stays");
    assert_eq!(setup(&mut w)["name"], "Overview");
}

/// A dialog that is open takes the keys and the pointer: Delete does not delete the shape under it.
#[test]
fn an_open_dialog_is_a_modal() {
    let mut w = design_window();
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    assert_eq!(shape_ids(&w).len(), 1);
    open_dialog(&mut w, "Page Size");
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert_eq!(shape_ids(&w).len(), 1, "Delete reaches nothing under the dialog");
    click_at(&mut w, 8.0, 2.0);
    assert_eq!(w.state().window_state()["pageSetup"], "Page Size", "a click on the page does not close it");
}

/// The dialog fits narrow and wide windows: every control is inside the window, and nothing overlaps its buttons.
#[test]
fn the_dialog_fits_a_narrow_window_and_a_wide_one() {
    for size in [[480.0, 360.0], [480.0, 720.0], [900.0, 600.0], [1920.0, 1080.0]] {
        let mut w = crate::support::drawing_window(size);
        for tab in ["Print Setup", "Page Size", "Drawing Scale", "Page Properties"] {
            run_command(&mut w, "window.pageSetup", json!({"tab": tab}));
            w.rest();
            let screen = Rect::from_min_size(Pos2::ZERO, vec2(size[0], size[1]));
            let ok = rect_of(&w, "pagesetup.ok");
            let cancel = rect_of(&w, "pagesetup.cancel");
            assert!(screen.contains_rect(ok) && screen.contains_rect(cancel), "the buttons are in a {size:?} window on {tab}: {ok:?} {cancel:?}");
            assert!(!ok.intersects(cancel));
            for (name, rect, _) in elements_named(&w, "pagesetup.tab.") {
                assert!(screen.contains_rect(rect), "{name} leaves a {size:?} window: {rect:?}");
            }
            // The part of the tab that shows is inside the window, and every control of it is inside the window across. What is below the part
            // that shows has been rolled out of sight: the part scrolls.
            let content = rect_of(&w, "pagesetup.content");
            assert!(screen.contains_rect(content), "the content of {tab} is in a {size:?} window: {content:?}");
            for (name, rect, _) in elements_named(&w, "pagesetup.") {
                assert!(rect.min.x >= -0.5 && rect.max.x <= size[0] + 0.5, "{name} leaves a {size:?} window on {tab}: {rect:?}");
            }
            assert_eq!(w.state().ui_panics(), 0);
        }
        run_command(&mut w, "window.pageSetup", json!({"close": true}));
    }
}

// ---- the page tabs ----------------------------------------------------------------------------------------------------------------------------

/// The plus control adds a page that has the setup of the page on view.
#[test]
fn the_plus_adds_a_page_that_copies_the_setup_of_the_page_on_view() {
    let mut w = design_window();
    run_command(&mut w, "page.size", json!({"preset": "a4"}));
    run_command(&mut w, "page.orientation", json!({"orientation": "portrait"}));
    press(&mut w, "page-tabs.add");
    w.rest();
    let two = setup_of(&mut w, 2);
    assert_eq!(two["size"]["id"], "a4");
    assert_eq!(two["orientation"], "portrait");
    assert_eq!(two["paper"]["kind"], 9);
    assert_eq!(w.state().session().document().unwrap().pages.len(), 2);
}

/// A right click on a tab opens the menu of the spec in its order; Delete and Reorder Pages need two pages, and Duplicate works (`page.duplicate`).
#[test]
fn a_tab_menu_has_the_rows_of_the_spec_and_only_what_works_is_enabled() {
    let mut w = design_window();
    right_click_on(&mut w, "page-tab.1");
    let mut rows = elements_named(&w, "page-menu.");
    rows.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y));
    let names: Vec<&str> = rows.iter().map(|(n, ..)| n.strip_prefix("page-menu.").unwrap()).collect();
    assert_eq!(names, ["Insert", "Delete", "Rename", "Duplicate", "Copy Page as Picture", "Page Setup...", "Reorder Pages..."]);
    let enabled: Vec<bool> = rows.iter().map(|(.., e)| *e).collect();
    assert_eq!(enabled, [true, false, true, true, true, true, false], "one page: nothing to delete or to put in order");
}

/// Delete takes the page out; Undo brings it back.
#[test]
fn delete_in_the_tab_menu_takes_the_page_out() {
    let mut w = design_window();
    run_command(&mut w, "page.add", json!({"name": "Second"}));
    right_click_on(&mut w, "page-tab.2");
    assert!(is_enabled(&w, "page-menu.Delete"));
    click_on(&mut w, "page-menu.Delete");
    w.rest();
    assert_eq!(w.state().session().document().unwrap().pages.len(), 1);
    assert!(w.state().element("page-tab.2").is_none());
    assert_eq!(w.state().ui_panics(), 0);
    undo(&mut w);
    assert_eq!(w.state().session().document().unwrap().pages.len(), 2);
}

/// A tab dragged to another place moves the page (`page.move`), and the marker shows where it would land.
#[test]
fn dragging_a_tab_moves_the_page() {
    let mut w = design_window();
    run_command(&mut w, "page.add", json!({"name": "Two"}));
    run_command(&mut w, "page.add", json!({"name": "Three"}));
    let order = |w: &Window| -> Vec<String> { w.state().session().document().unwrap().pages.iter().map(|p| p.name.to_string()).collect() };
    assert_eq!(order(&w), ["Page-1", "Two", "Three"]);
    let (from, to) = (rect_of(&w, "page-tab.3").center(), rect_of(&w, "page-tab.1").center() - vec2(10.0, 0.0));
    let revision = w.state().session().revision();
    drag(&mut w, from, to - from);
    w.rest();
    assert_eq!(order(&w), ["Three", "Page-1", "Two"], "the third tab went first");
    assert_eq!(w.state().session().revision(), revision + 1, "one command");
    // A drag that ends where it began moves nothing.
    let revision = w.state().session().revision();
    let tab = rect_of(&w, "page-tab.2").center();
    drag(&mut w, tab, vec2(6.0, 0.0));
    w.rest();
    assert_eq!(w.state().session().revision(), revision, "a tab let go in its own place sends nothing");
    undo(&mut w);
    assert_eq!(order(&w), ["Page-1", "Two", "Three"]);
}

/// Rename puts the name into edit in place; Enter keeps it, and Escape leaves the name as it was.
#[test]
fn rename_in_the_tab_menu_edits_the_name_in_place() {
    let mut w = design_window();
    right_click_on(&mut w, "page-tab.1");
    click_on(&mut w, "page-menu.Rename");
    w.rest();
    assert!(w.state().element("page-tab.rename").is_some(), "the name is in a box over the tab");
    type_text(&mut w, "Overview");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(w.state().element("page-tab.rename").is_none());
    assert_eq!(setup(&mut w)["name"], "Overview");
    right_click_on(&mut w, "page-tab.1");
    click_on(&mut w, "page-menu.Rename");
    w.rest();
    type_text(&mut w, "Nope");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(setup(&mut w)["name"], "Overview", "Escape keeps the name it had");
    assert!(w.state().element("page-tab.rename").is_none());
}

/// Escape in the tab's rename box leaves the box and the page's old name, and is the box's alone: a shape stays selected.
#[test]
fn escape_in_the_tab_rename_box_keeps_the_shape_selected() {
    let mut w = design_window();
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 5.0}));
    let id = shape_ids(&w)[0];
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    right_click_on(&mut w, "page-tab.1");
    click_on(&mut w, "page-menu.Rename");
    w.rest();
    assert!(w.state().element("page-tab.rename").is_some(), "the name is in a box over the tab");
    type_text(&mut w, "Nope");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().element("page-tab.rename").is_none(), "the box is gone");
    assert_eq!(setup(&mut w)["name"], "Page-1", "Escape keeps the name it had");
    assert_eq!(w.state().selection(), [id], "the Escape was the box's: the shape stays selected");
}

/// A page name has at most 31 characters: the box of a tab and the Name box of Page Setup take no more as it is typed, and what is typed past it is not sent.
#[test]
fn the_boxes_that_name_a_page_take_at_most_31_characters() {
    let mut w = design_window();
    right_click_on(&mut w, "page-tab.1");
    click_on(&mut w, "page-menu.Rename");
    w.rest();
    type_text(&mut w, &"x".repeat(40));
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(setup(&mut w)["name"], "x".repeat(31), "the tab's box stops at 31");
    // The Name box of Page Setup, on the page Insert makes.
    right_click_on(&mut w, "page-tab.1");
    click_on(&mut w, "page-menu.Insert");
    w.rest();
    let name = rect_of(&w, "pagesetup.name").center();
    click(&mut w, name);
    key(&mut w, Key::A, crate::saving::ctrl());
    type_text(&mut w, &"y".repeat(40));
    ok(&mut w);
    assert_eq!(setup_of(&mut w, 2)["name"], "y".repeat(31), "the dialog's box stops at 31");
    assert_eq!(w.state().session().document().unwrap().pages.len(), 2);
}

/// Insert makes a page like the one on view and opens Page Setup on its Page Properties.
#[test]
fn insert_makes_a_page_like_this_one_and_opens_its_properties() {
    let mut w = design_window();
    run_command(&mut w, "page.size", json!({"preset": "legal"}));
    right_click_on(&mut w, "page-tab.1");
    click_on(&mut w, "page-menu.Insert");
    w.rest();
    assert_eq!(w.state().session().document().unwrap().pages.len(), 2);
    assert_eq!(w.state().window_state()["pageSetup"], "Page Properties");
    assert_eq!(w.state().window_state()["page"], 2, "the new page is shown");
    assert_eq!(setup_of(&mut w, 2)["size"]["id"], "legal");
    // The name typed there is the new page's.
    let name = rect_of(&w, "pagesetup.name").center();
    click(&mut w, name);
    key(&mut w, Key::A, crate::saving::ctrl());
    type_text(&mut w, "Detail");
    ok(&mut w);
    assert_eq!(setup_of(&mut w, 2)["name"], "Detail");
}

/// The Reorder Pages dialog (Ctrl+Alt+P): the arrows move the page chosen, and the box renames the default names for the new places.
#[test]
fn the_reorder_pages_dialog_moves_pages_and_renumbers_their_names() {
    let mut w = design_window();
    run_command(&mut w, "page.add", json!({}));
    run_command(&mut w, "page.add", json!({}));
    let order =
        |w: &Window| -> Vec<(u32, String)> { w.state().session().document().unwrap().pages.iter().map(|p| (p.id, p.name.to_string())).collect() };
    assert_eq!(order(&w).iter().map(|p| p.0).collect::<Vec<_>>(), [1, 2, 3]);
    key(&mut w, Key::P, Modifiers { ctrl: true, command: true, alt: true, ..Modifiers::NONE });
    assert!(w.state().window_state()["reorderPages"].as_bool().unwrap(), "Ctrl+Alt+P opens it");
    press(&mut w, "reorder.page.3");
    press(&mut w, "reorder.up");
    press(&mut w, "reorder.up");
    assert_eq!(order(&w).iter().map(|p| p.0).collect::<Vec<_>>(), [3, 1, 2], "page 3 went to the front");
    assert!(!is_enabled(&w, "reorder.up"), "it cannot go further");
    assert_eq!(order(&w)[0].1, "Page-3", "the names stay while the box is off");
    press(&mut w, "reorder.renumber");
    press(&mut w, "reorder.down");
    assert_eq!(order(&w).iter().map(|p| p.0).collect::<Vec<_>>(), [1, 3, 2]);
    assert_eq!(order(&w).iter().map(|p| p.1.clone()).collect::<Vec<_>>(), ["Page-1", "Page-2", "Page-3"], "renumbered for the places they have");
    press(&mut w, "reorder.close");
    assert!(!w.state().window_state()["reorderPages"].as_bool().unwrap());
}

/// The File view's Print page opens the dialog on Print Setup, over the File view.
#[test]
fn the_print_view_opens_page_setup_on_print_setup() {
    let mut w = design_window();
    run_command(&mut w, "window.backstage", json!({"page": "Print"}));
    press(&mut w, "print.page_setup");
    w.rest();
    assert_eq!(w.state().window_state()["pageSetup"], "Print Setup");
    assert_eq!(w.state().window_state()["backstage"], "Print", "over the File view");
    press(&mut w, "pagesetup.cancel");
    w.rest();
}

/// A page set up in the dialog is saved with the drawing and read again.
#[test]
fn a_page_set_up_in_the_dialog_is_saved_and_reopened() {
    let dir = crate::support::TempDir::new("page-setup-save");
    let path = dir.file("setup.vsdx");
    let mut w = design_window();
    run_command(&mut w, "page.size", json!({"preset": "a4"}));
    run_command(&mut w, "page.scale", json!({"preset": "metric_1_100"}));
    run_command(&mut w, "page.auto_size", json!({"on": true}));
    let want = setup(&mut w);
    w.state_mut().execute("file.save_as", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut again = diacraft_engine::Session::new();
    again.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let got = again.execute("page.setup", &json!({})).unwrap();
    for key in ["width", "height", "orientation", "size", "scale", "auto_size"] {
        assert_eq!(got[key], want[key], "{key}");
    }
}

// ---- narrow windows --------------------------------------------------------------------------------------------------------------------------

/// The Page Setup group's controls and the Tools group's two new ones can be reached at every width, in the group or behind its folded button, and
/// they work from there.
#[test]
fn the_page_setup_group_and_the_text_tools_can_be_reached_in_narrow_windows() {
    for width in [480.0, 640.0, 800.0, 1280.0] {
        let mut w = crate::support::drawing_window([width, 720.0]);
        // The Design tab: Orientation, Size and Auto Size, in the group or behind its fold.
        run_command(&mut w, "window.tab", json!({"tab": "Design"}));
        if w.state().element("ribbon.Design.AutoSizePage").is_none() {
            let fold =
                w.state().element("ribbon.Design.fold.GroupPrintPreviewPageSetup").unwrap_or_else(|| panic!("no Page Setup group at {width}")).rect;
            click(&mut w, fold.center());
            w.step();
            w.step();
        }
        for id in ["PageOrientation", "PageSize", "AutoSizePage"] {
            let name = format!("ribbon.Design.{id}");
            assert!(w.state().element(&name).is_some_and(|e| e.enabled), "{name} works at {width}");
        }
        click_on(&mut w, "ribbon.Design.AutoSizePage");
        w.rest();
        assert_eq!(setup(&mut w)["auto_size"], true, "Auto Size works from where it is at {width}");
        // The Home tab: the Text tool and the Text Block tool.
        run_command(&mut w, "window.tab", json!({"tab": "Home"}));
        if w.state().element("ribbon.Home.TextBlockTool").is_none() {
            let fold = w.state().element("ribbon.Home.fold.GroupTools").unwrap_or_else(|| panic!("no Tools group at {width}")).rect;
            click(&mut w, fold.center());
            w.step();
            w.step();
        }
        for id in ["TextTool", "TextBlockTool"] {
            let name = format!("ribbon.Home.{id}");
            assert!(w.state().element(&name).is_some_and(|e| e.enabled), "{name} works at {width}");
        }
        click_on(&mut w, "ribbon.Home.TextBlockTool");
        w.rest();
        assert_eq!(w.state().window_state()["tool"], "text_block", "the Text Block tool turns on from where it is at {width}");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

// ---- hostile input ---------------------------------------------------------------------------------------------------------------------------

/// The window commands of this task refuse what they cannot take, in words, and change nothing; a page taken out under an open dialog or a name being
/// typed leaves the window as it was.
#[test]
fn the_page_setup_commands_refuse_hostile_input_and_a_page_taken_away_under_a_dialog_is_survived() {
    let mut w = design_window();
    let revision = w.state().session().revision();
    for params in [
        json!({}),
        json!({"tab": 5}),
        json!({"tab": "Page Size", "page": 99}),
        json!({"tab": "Page Size", "page": -1}),
        json!({"tab": "Page Size", "page": 1.5}),
        json!({"tab": "Page Size", "extra": true}),
        json!({"tab": "x".repeat(10_000)}),
        json!({"close": "yes"}),
    ] {
        assert!(w.state_mut().execute("window.pageSetup", &params).is_err(), "{params} is refused");
    }
    assert!(w.state().window_state()["pageSetup"].is_null());
    assert_eq!(w.state().session().revision(), revision);
    // One page: nothing to put in order.
    assert!(w.state_mut().execute("window.reorderPages", &json!({})).is_err());
    assert!(w.state_mut().execute("window.reorderPages", &json!({"close": 7})).is_err());
    // A dialog over a page that is taken away: OK says why and nothing breaks.
    run_command(&mut w, "page.add", json!({"name": "Second"}));
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Size", "page": 2}));
    press(&mut w, "pagesetup.size.preset");
    press(&mut w, "pagesetup.size.legal");
    w.state_mut().execute("page.delete", &json!({"id": 2})).unwrap();
    w.rest();
    ok(&mut w);
    assert_eq!(w.state().window_state()["pageSetup"], "Page Size", "the dialog stays, with the refusal in it");
    assert_eq!(w.state().ui_panics(), 0);
    press(&mut w, "pagesetup.cancel");
    w.rest();
    // A name being typed on a tab that goes away.
    run_command(&mut w, "page.add", json!({"name": "Third"}));
    right_click_on(&mut w, "page-tab.2");
    click_on(&mut w, "page-menu.Rename");
    w.rest();
    w.state_mut().execute("edit.undo", &json!({})).unwrap();
    w.rest();
    assert!(w.state().element("page-tab.rename").is_none(), "no box is left over a tab that is gone");
    assert_eq!(w.state().ui_panics(), 0);
}

// ----: the Page Size tab's four family names ------------------

/// The families are the rows of the family box.
#[test]
fn the_page_size_tab_shows_the_four_family_headings() {
    let mut w = design_window();
    open_dialog(&mut w, "Page Size");
    press(&mut w, "pagesetup.size.family");
    w.rest();
    for heading in ["Standard", "Metric (ISO)", "ANSI Engineering", "ANSI Architectural"] {
        w.get_by_label(heading);
    }
    assert_eq!(w.state().ui_panics(), 0);
}

// ----: the Page Size tab's entries as the census writes them ------

/// Each entry is its name, a colon and two spaces, then its size with a unit on each side; the architectural entries are the size alone.
/// The JIS group is metric too. The page is upright, so each size is written width first (since
/// a page on its side writes it height first), and each family is chosen in the family box first.
#[test]
fn the_page_size_tab_writes_the_entries_as_the_census_does() {
    let mut w = design_window();
    open_dialog(&mut w, "Page Size");
    press(&mut w, "pagesetup.orientation.portrait");
    for (row, family) in [
        ("pagesetup.size.a4", "metric_iso"),
        ("pagesetup.size.b4_jis", "jis"),
        ("pagesetup.size.ansi_c", "ansi_engineering"),
        ("pagesetup.size.arch_d", "ansi_architectural"),
    ] {
        size_family(&mut w, family);
        press(&mut w, "pagesetup.size.preset");
        w.rest();
        assert!(w.state().element(row).is_some(), "{row} is in the size box");
        let words = match row {
            "pagesetup.size.a4" => "A4:  210 mm x 297 mm",
            "pagesetup.size.b4_jis" => "B4 (JIS):  257 mm x 364 mm",
            "pagesetup.size.ansi_c" => "C:  17 in x 22 in",
            _ => "24 in x 36 in",
        };
        w.get_by_label(words);
        press(&mut w, "pagesetup.size.preset");
        w.rest();
    }
    assert_eq!(w.state().ui_panics(), 0);
}

// ----: choosing ANSI B -------------------------------------------

/// ANSI B is 11 by 17 inches, and its paper is Tabloid's, paper code 3.
#[test]
fn choosing_ansi_b_in_the_page_size_tab_sets_the_page_to_eleven_by_seventeen() {
    let mut w = design_window();
    open_dialog(&mut w, "Page Size");
    press(&mut w, "pagesetup.orientation.portrait");
    size_family(&mut w, "ansi_engineering");
    press(&mut w, "pagesetup.size.preset");
    w.rest();
    click_on(&mut w, "pagesetup.size.ansi_b");
    w.rest();
    ok(&mut w);
    let now = setup(&mut w);
    assert!(near(number(&now["width"]), 11.0) && near(number(&now["height"]), 17.0), "the page is 11 by 17 in: {now}");
    assert_eq!(now["paper"]["kind"], 3, "ANSI B prints on Tabloid's paper");
    assert_eq!(w.state().ui_panics(), 0);
}

// ----: the scales' names and headings as the census writes them -----

/// Each scale is written as the census writes it, and the civil and mechanical families capitalise each word. The
/// families are the rows of the family box and each family's scales the rows of the scale box.
#[test]
fn the_drawing_scale_tab_writes_the_scales_as_the_census_does() {
    let mut w = design_window();
    open_dialog(&mut w, "Drawing Scale");
    press(&mut w, "pagesetup.scale.predefined");
    w.rest();
    press(&mut w, "pagesetup.scale.family");
    w.rest();
    for heading in ["Civil Engineering", "Mechanical Engineering"] {
        w.get_by_label(heading);
    }
    // (The open list is closed by the click on its own row.)
    press(&mut w, "pagesetup.scale.family.architectural");
    w.rest();
    for (family, scales) in [
        ("architectural", &["1/4\" = 1' 0\"", "1½\" = 1' 0\""][..]),
        ("civil engineering", &["1\" = 10' 0\""][..]),
        ("metric", &["1 : 100"][..]),
        ("mechanical engineering", &["1/2 : 1"][..]),
    ] {
        press(&mut w, "pagesetup.scale.family");
        w.rest();
        press(&mut w, &format!("pagesetup.scale.family.{family}"));
        w.rest();
        press(&mut w, "pagesetup.scale.preset");
        w.rest();
        for words in scales {
            w.get_by_label(words);
        }
        key(&mut w, Key::Escape, Modifiers::NONE);
        w.rest();
        assert_eq!(w.state().window_state()["pageSetup"], "Drawing Scale", "Escape closed the open list, not the dialog");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

// ----: a page at 1/16 in = 1 ft opens on Custom scale ---------------

/// The removed architectural scale is no listed one, so the page's scale is read as a custom scale.
#[test]
fn a_page_at_the_removed_sixteenth_scale_opens_on_custom_scale() {
    let mut w = design_window();
    run_command(&mut w, "page.scale", json!({"paper": 1.0 / 16.0, "drawing": 1, "drawing_unit": "ft"}));
    open_dialog(&mut w, "Drawing Scale");
    assert_eq!(toggled(&w, "Custom scale"), Some(Toggled::True), "1/16 in = 1 ft is no listed scale");
    assert_ne!(toggled(&w, "Pre-defined scale"), Some(Toggled::True));
    assert_eq!(w.state().ui_panics(), 0);
}

// ----: the Reorder Pages check box's caption ------------------------

/// The check box is named "Update page names", as the census reads it.
#[test]
fn the_reorder_pages_check_box_is_named_update_page_names() {
    let mut w = design_window();
    run_command(&mut w, "page.add", json!({}));
    run_command(&mut w, "window.reorderPages", json!({}));
    assert!(w.state().window_state()["reorderPages"].as_bool().unwrap(), "the dialog is open on a two-page drawing");
    w.get_by_label("Update page names");
    assert_eq!(w.state().ui_panics(), 0);
}

// ----: Simple Horizontal-Vertical and Simple Vertical-Horizontal are styles ----

/// The page's `RouteStyle` code (a query).
fn route_style_code(w: &mut Window, page: u32) -> u64 {
    w.state_mut().execute("page.routing", &json!({"page": page})).unwrap()["style_code"].as_u64().unwrap()
}

/// The two Simple variants are entries of the Routing style list with no Direction. Each writes the `RouteStyle` that
/// Level First and Upright First wrote before, and a page holding either value opens on its style with Direction greyed.
#[test]
fn the_two_simple_variants_are_styles_with_no_direction() {
    let mut w = design_window();
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    open_dialog(&mut w, "Layout and Routing");
    press(&mut w, "pagesetup.routing.style");
    w.rest();
    for word in ["simple_horizontal_vertical", "simple_vertical_horizontal"] {
        assert!(w.state().element(&format!("pagesetup.routing.style.{word}")).is_some(), "{word} is in the Routing style list");
    }
    press(&mut w, "pagesetup.routing.style.simple_horizontal_vertical");
    w.rest();
    assert_eq!(w.state().window_state()["pageSetupRouting"]["style"], "simple_horizontal_vertical");
    assert!(!is_enabled(&w, "pagesetup.routing.direction"), "Direction is greyed for Simple Horizontal-Vertical");
    assert_eq!(w.state().window_state()["pageSetupRouting"]["directionEnabled"], false);
    ok(&mut w);
    assert_eq!(route_style_code(&mut w, page), 21, "Simple Horizontal-Vertical writes level first's 21");
    // A page that holds the value opens on the style, with Direction greyed.
    open_dialog(&mut w, "Layout and Routing");
    assert_eq!(w.state().window_state()["pageSetupRouting"]["style"], "simple_horizontal_vertical");
    assert!(!is_enabled(&w, "pagesetup.routing.direction"));
    press(&mut w, "pagesetup.cancel");
    w.rest();
    // A page holding upright first's value opens on the other style.
    run_command(&mut w, "sheet.set_cell", json!({"page": page, "cell": "RouteStyle", "formula": "22"}));
    open_dialog(&mut w, "Layout and Routing");
    assert_eq!(w.state().window_state()["pageSetupRouting"]["style"], "simple_vertical_horizontal");
    assert!(!is_enabled(&w, "pagesetup.routing.direction"), "Direction is greyed for Simple Vertical-Horizontal");
    press(&mut w, "pagesetup.cancel");
    w.rest();
    // Picking it writes the same value.
    run_command(&mut w, "sheet.set_cell", json!({"page": page, "cell": "RouteStyle", "formula": "1"}));
    open_dialog(&mut w, "Layout and Routing");
    press(&mut w, "pagesetup.routing.style");
    w.rest();
    press(&mut w, "pagesetup.routing.style.simple_vertical_horizontal");
    w.rest();
    assert!(!is_enabled(&w, "pagesetup.routing.direction"));
    ok(&mut w);
    assert_eq!(route_style_code(&mut w, page), 22, "Simple Vertical-Horizontal writes upright first's 22");
    assert_eq!(w.state().ui_panics(), 0);
}

fn drag_page_edge(w: &mut Window, from_left: bool, inches: f64, ctrl: bool) {
    let setup = setup(w);
    let [x, y, width, height] = w.state().shown_page_rect().unwrap();
    let start = Pos2::new(if from_left { x } else { x + width }, y + height * 0.66);
    let end = start + vec2((inches / number(&setup["width"])) as f32 * width, 0.0);
    let modifiers = if ctrl { Modifiers { ctrl: true, command: true, ..Modifiers::NONE } } else { Modifiers::NONE };
    move_to(w, start);
    input(w, Event::PointerButton { pos: start, button: PointerButton::Primary, pressed: true, modifiers });
    move_to(w, end);
    w.step();
    if ctrl {
        assert!(w.state().element("canvas.resizePage").is_some(), "the page's draft size is visible while dragging");
    }
    input(w, Event::PointerButton { pos: end, button: PointerButton::Primary, pressed: false, modifiers });
    w.rest();
}

#[test]
fn ctrl_drags_resize_the_page_from_right_and_left_but_an_ordinary_drag_does_not() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "page.size", json!({"page": 1, "width": 8, "height": 6}));
    drag_tile_to(&mut w, "Rectangle", 4.0, 3.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "page.auto_size", json!({"page": 1, "on": true}));
    // Both paper edges must be visible after changing the landscape fixture's size.
    run_command(&mut w, "view.fitPage", json!({}));
    let pin_x = |w: &Window| diacraft_engine::draw::shape_frame(w.state().session().document().unwrap(), 1, id).unwrap().pin_x;
    let before = pin_x(&w);
    let original_screen = at(&w, before, 3.0);

    drag_page_edge(&mut w, false, 1.0, false);
    assert!(near(number(&setup(&mut w)["width"]), 8.0));
    drag_page_edge(&mut w, false, 1.0, true);
    let right = setup(&mut w);
    assert!(near(number(&right["width"]), 9.0));
    assert_eq!(right["auto_size"], false);
    assert!(near(pin_x(&w), before));

    drag_page_edge(&mut w, true, 1.0, true);
    assert!(near(number(&setup(&mut w)["width"]), 8.0));
    assert!(near(pin_x(&w), before - 1.0));
    let screen = at(&w, before - 1.0, 3.0);
    assert!(screen.distance(original_screen) < 0.15, "left-edge carry keeps the shape on the same spot on screen");
}

#[test]
fn ctrl_drag_the_page_corner_previews_the_minimum_and_escape_keeps_the_page() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "page.size", json!({"page": 1, "width": 8, "height": 6}));
    run_command(&mut w, "page.auto_size", json!({"page": 1, "on": true}));
    let before = setup(&mut w);
    let [x, y, width, height] = w.state().shown_page_rect().unwrap();
    let top_right = Pos2::new(x + width, y);
    let past_opposite = Pos2::new(x - 15.0, y + height + 15.0);
    // macOS reports Command, not Ctrl, in a pointer event.
    let mods = Modifiers { command: true, mac_cmd: true, ..Modifiers::NONE };
    let start = |w: &mut Window| {
        move_to(w, top_right);
        input(w, Event::PointerButton { pos: top_right, button: PointerButton::Primary, pressed: true, modifiers: mods });
        move_to(w, past_opposite);
        w.step();
        assert!(w.state().element("canvas.resizePage").is_some());
    };
    let release = |w: &mut Window| {
        input(w, Event::PointerButton { pos: past_opposite, button: PointerButton::Primary, pressed: false, modifiers: mods });
        w.rest();
    };
    start(&mut w);
    assert_eq!(setup(&mut w), before, "the preview does not edit the page");
    key(&mut w, Key::Escape, mods);
    release(&mut w);
    assert_eq!(setup(&mut w), before);
    start(&mut w);
    release(&mut w);
    let resized = setup(&mut w);
    let minimum = diacraft_engine::draw::MIN_PAGE_INCHES;
    assert!(near(number(&resized["width"]), minimum));
    assert!(near(number(&resized["height"]), minimum));
    assert_eq!(resized["auto_size"], false);
}

#[test]
fn a_ctrl_drag_that_starts_on_a_shape_across_the_page_edge_copies_it_and_leaves_the_page_alone() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "page.size", json!({"page": 1, "width": 8, "height": 6}));
    run_command(&mut w, "view.fitPage", json!({}));
    // The rectangle's middle on the page's right edge: half of it lies outside the paper.
    drag_tile_to(&mut w, "Rectangle", 8.0, 3.0);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 1, "the rectangle was dropped");
    let (x, y, width, height) = frame_of(&w, ids[0]);
    assert!(x < 8.0 && x + width > 8.0, "the shape lies across the page's right edge: {x} + {width}");
    let before = setup(&mut w);
    let (press_y, revision) = (y + height / 2.0, w.state().session().revision());

    // Ctrl and a drag from the edge, on the shape: Duplicate by Ctrl-drag, not a resize of the page.
    drag_with(&mut w, (8.0, press_y), (6.0, press_y + 1.5), Modifiers::COMMAND);
    assert_eq!(shape_ids(&w).len(), 2, "a copy was made");
    let (now_x, now_y, _, _) = frame_of(&w, ids[0]);
    assert!(near(now_x, x) && near(now_y, y), "the original did not move");
    assert_eq!(w.state().session().revision(), revision + 1, "one command");
    assert_eq!(setup(&mut w), before, "the page keeps its size and its Auto Size");
    undo(&mut w);
    assert_eq!(shape_ids(&w), ids, "one undo takes the copy away");
    assert_eq!(setup(&mut w), before);

    // The same keys on the edge away from the shape resize the page.
    drag_page_edge(&mut w, false, 1.0, true);
    assert!(near(number(&setup(&mut w)["width"]), 9.0));
    assert_eq!(shape_ids(&w), ids, "no copy was made");
    assert_eq!(w.state().ui_panics(), 0);
}
