//! The page tabs along the bottom of the drawing area, the status bar's page count and zoom, and the Shapes window.

use egui::{Event, Modifiers, PointerButton, Rect, vec2};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::support::{Rest, Window, click, drag, drawing_window, drawing_window_with_page_name, elements_named, input, move_to, run_command};

fn tab_names(window: &crate::support::Window) -> Vec<String> {
    let mut tabs = elements_named(window, "page-tab.");
    tabs.sort_by(|a, b| a.1.min.x.total_cmp(&b.1.min.x));
    tabs.into_iter().map(|(n, ..)| n).collect()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn creator(w: &Window) -> Option<String> {
    w.state().session().document().and_then(|doc| doc.props.creator.as_deref().map(str::to_owned))
}

/// Escape, pressed once.
fn press_escape(w: &mut Window) {
    w.input_mut().events.push(Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE });
    w.step();
    w.step();
}

/// A window with no drawing open, drawn until it settles (the editing windows zoom, which needs a drawing).
fn bare_window() -> Window {
    let app = diacraft_ui_egui::DiacraftApp::new(diacraft_engine::Session::isolated(), None);
    let mut w = crate::support::window(app, [1280.0, 800.0]);
    w.rest();
    w
}

/// The rail has Info after Open and before Save, the entry of the properties after Export is gone, and with no drawing Info is quiet.
#[test]
fn the_rail_lists_info_after_open_and_before_save() {
    let mut w = drawing_window([1280.0, 800.0]);
    run_command(&mut w, "window.backstage", json!({"page":"Home"}));
    let y = |w: &Window, n: &str| w.state().element(n).unwrap_or_else(|| panic!("{n} is not drawn")).rect.min.y;
    assert!(y(&w, "backstage.Open") < y(&w, "backstage.Info") && y(&w, "backstage.Info") < y(&w, "backstage.Save"));
    assert!(w.state().element("backstage.Properties").is_none(), "the properties have no entry of their own");
    assert!(w.state().element("backstage.Info").unwrap().enabled);
    let mut bare = bare_window();
    run_command(&mut bare, "window.backstage", json!({"page":"Home"}));
    assert!(!bare.state().element("backstage.Info").unwrap().enabled, "no drawing, nothing to show");
}

/// Info shows the summary fields and each is edited in place: typing sends nothing, leaving the box sends one command, one undo step; Escape puts the drawing's text back.
#[test]
fn the_info_page_edits_the_summary_fields_in_place() {
    let mut w = drawing_window([1280.0, 800.0]);
    run_command(&mut w, "window.backstage", json!({"page":"Home"}));
    crate::support::press(&mut w, "backstage.Info");
    assert_eq!(w.state().window_state()["backstage"], "Info");
    for key in ["title", "subject", "author", "manager", "company", "category", "keywords", "comments"] {
        assert!(w.state().element(&format!("doc-properties.{key}")).is_some_and(|e| e.enabled), "the {key} box");
    }
    let steps = undo_steps(&w);
    crate::support::press(&mut w, "doc-properties.author");
    crate::editing::type_text(&mut w, "A. Author");
    assert_eq!((creator(&w), undo_steps(&w)), (None, steps), "typing sends nothing");
    crate::support::press(&mut w, "doc-properties.company");
    assert_eq!(creator(&w).as_deref(), Some("A. Author"), "leaving the box sends it");
    assert_eq!(undo_steps(&w), steps + 1, "as one undo step");
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    assert_eq!(creator(&w), None);
    // Escape in a box puts the drawing's text back and leaves the File view where it is.
    crate::support::press(&mut w, "doc-properties.author");
    crate::editing::type_text(&mut w, "Nobody");
    press_escape(&mut w);
    assert_eq!(w.state().window_state()["backstage"], "Info", "the File view stays");
    crate::support::press(&mut w, "doc-properties.company");
    assert_eq!((creator(&w), undo_steps(&w)), (None, steps), "nothing was sent");
}

/// With no box of the Info page held, Escape leaves the File view as it does on any page.
#[test]
fn escape_leaves_the_file_view_from_the_info_page_when_no_box_is_held() {
    let mut w = drawing_window([1280.0, 800.0]);
    run_command(&mut w, "window.backstage", json!({"page":"Info"}));
    press_escape(&mut w);
    assert!(w.state().window_state()["backstage"].is_null());
}

/// What is typed in a box is sent when another entry of the rail is chosen, and when the drawing is saved.
#[test]
fn the_info_page_sends_a_box_that_is_being_typed_in_when_the_view_goes() {
    let mut w = drawing_window([1280.0, 800.0]);
    run_command(&mut w, "window.backstage", json!({"page":"Info"}));
    crate::support::press(&mut w, "doc-properties.author");
    crate::editing::type_text(&mut w, "A. Author");
    crate::support::press(&mut w, "backstage.Home");
    assert_eq!(w.state().window_state()["backstage"], "Home");
    assert_eq!(creator(&w).as_deref(), Some("A. Author"));
}

/// The button of the custom properties opens the dialog over the page: OK sends one command for the rows changed, Cancel sends nothing, and Escape closes the dialog and not the File view.
#[test]
fn the_custom_properties_dialog_applies_only_when_it_accepts() {
    let mut w = drawing_window([1280.0, 800.0]);
    run_command(&mut w, "window.backstage", json!({"page":"Info"}));
    let custom = |w: &Window| w.state().session().document().map_or(0, |doc| doc.props.custom.len());
    let steps = undo_steps(&w);
    crate::support::press(&mut w, "doc-properties.custom");
    crate::support::press(&mut w, "doc-properties.add");
    crate::support::press(&mut w, "doc-properties.cancel");
    assert_eq!((custom(&w), undo_steps(&w)), (0, steps), "Cancel sends nothing");
    crate::support::press(&mut w, "doc-properties.custom");
    press_escape(&mut w);
    assert!(w.state().element("doc-properties.ok").is_none(), "Escape closes the dialog");
    assert_eq!(w.state().window_state()["backstage"], "Info", "and not the File view");
    crate::support::press(&mut w, "doc-properties.custom");
    crate::support::press(&mut w, "doc-properties.add");
    crate::editing::type_text(&mut w, "Project");
    crate::support::press(&mut w, "doc-properties.ok");
    assert_eq!(custom(&w), 1);
    assert_eq!(undo_steps(&w), steps + 1);
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(custom(&w), 0);
}

/// Clicks the Remove button of the one row the dialog of the custom properties draws, with the pointer as a person does, and lets the dialog (which is centred, and so moves when
/// a row goes) come to rest, so that the next press finds the buttons where they are.
#[track_caller]
fn remove_the_row(w: &mut Window) {
    let at = w.query_by_label("Remove").unwrap_or_else(|| panic!("the row has no Remove button")).rect().center();
    crate::support::click(w, at);
    w.rest();
}

/// **A row added and taken away again before OK is nothing, and it does not count toward the 256 the dialog takes**: after 256 rounds of adding and removing with no row left, "Add property" is
/// still offered, and a row added then is sent.
#[test]
fn custom_property_rows_added_and_removed_do_not_use_up_the_limit() {
    let mut w = drawing_window([1280.0, 800.0]);
    run_command(&mut w, "window.backstage", json!({"page":"Info"}));
    let steps = undo_steps(&w);
    crate::support::press(&mut w, "doc-properties.custom");
    for round in 0..256 {
        assert!(w.state().element("doc-properties.add").is_some(), "round {round}: Add property is offered");
        crate::support::press(&mut w, "doc-properties.add");
        assert!(w.query_by_label("Remove").is_some(), "round {round}: the row that was added is drawn");
        remove_the_row(&mut w);
    }
    assert!(w.state().element("doc-properties.add").is_some(), "no row is left, so one may be added");
    crate::support::press(&mut w, "doc-properties.add");
    crate::editing::type_text(&mut w, "Project");
    crate::support::press(&mut w, "doc-properties.ok");
    let names = |w: &Window| {
        w.state().session().document().map_or_else(Vec::new, |doc| doc.props.custom.iter().map(|p| p.name.to_string()).collect::<Vec<_>>())
    };
    assert_eq!(names(&w), ["Project"], "the rows that were taken away are not sent");
    assert_eq!(undo_steps(&w), steps + 1);
}

/// A property the drawing has and a person takes away in the dialog is still sent as removed when a row is added after it (a row of the drawing's keeps its place for its removal).
#[test]
fn a_custom_property_the_drawing_has_is_removed_when_a_row_is_added_after_it() {
    let mut w = drawing_window([1280.0, 800.0]);
    run_command(&mut w, "document.set_properties", json!({"custom":[{"name":"Old","type":"text","value":"a"}]}));
    run_command(&mut w, "window.backstage", json!({"page":"Info"}));
    crate::support::press(&mut w, "doc-properties.custom");
    remove_the_row(&mut w);
    crate::support::press(&mut w, "doc-properties.add");
    assert!(w.query_by_label("Remove").is_some(), "the row that was added is drawn");
    crate::editing::type_text(&mut w, "New");
    crate::support::press(&mut w, "doc-properties.ok");
    let names: Vec<String> =
        w.state().session().document().map_or_else(Vec::new, |doc| doc.props.custom.iter().map(|p| p.name.to_string()).collect());
    assert_eq!(names, ["New"], "the old one is removed and the new one added");
}

/// `window.customProperties` opens the dialog of the custom properties over the drawing and `close` shuts it with nothing sent; with no drawing it is refused.
#[test]
fn the_custom_properties_command_opens_and_closes_the_dialog() {
    let mut w = drawing_window([1280.0, 800.0]);
    let steps = undo_steps(&w);
    run_command(&mut w, "window.customProperties", json!({}));
    assert!(w.state().element("doc-properties.ok").is_some(), "the dialog is open");
    assert!(w.state().element("dialog.help.custom_properties").is_some(), "with its help button");
    run_command(&mut w, "window.customProperties", json!({"close": true}));
    assert!(w.state().element("doc-properties.ok").is_none(), "and closed");
    assert_eq!(undo_steps(&w), steps, "nothing was sent");
    let mut bare = bare_window();
    assert!(bare.state_mut().execute("window.customProperties", &json!({})).is_err(), "no drawing, no dialog");
}

#[test]
fn dragging_a_shape_to_a_page_tab_previews_then_transfers_to_the_other_page() {
    let mut window = drawing_window([1280.0, 720.0]);
    run_command(&mut window, "page.add", json!({"name":"Destination"}));
    run_command(&mut window, "page.size", json!({"page":2, "width":4, "height":4}));
    run_command(&mut window, "shape.drop", json!({"page":1,"master":"rectangle","x":2,"y":2}));
    run_command(&mut window, "page.select", json!({"id":1}));
    let from = window.state().screen_point_at((2.0, 2.0)).unwrap();
    let tab = window.state().element("page-tab.2").unwrap().rect.center();
    let source_paper = window.state().canvas_report().page.unwrap();
    move_to(&mut window, from);
    crate::support::button(&mut window, from, true);
    move_to(&mut window, from + vec2(0.0, 20.0));
    move_to(&mut window, tab);
    window.advance(std::time::Duration::from_secs(1));
    window.step();
    assert_eq!(window.state().window_state()["page"], 1, "preview does not change the edit page");
    assert_ne!(window.state().canvas_report().page.unwrap(), source_paper, "the destination paper is visible");
    crate::support::button(&mut window, tab, false);
    window.rest();
    assert_eq!(window.state().window_state()["page"], 2);
    let doc = window.state().session().document().unwrap();
    assert!(doc.page(1).unwrap().shapes.is_empty());
    assert_eq!(doc.page(2).unwrap().shapes.len(), 1);
}

/// A drawing of two pages, the second 4 inches square, with a rectangle at (2, 2) on the first, which is shown. → the window, the screen point of the rectangle and the middle
/// of the second page's tab.
fn two_pages_and_a_rectangle() -> (Window, egui::Pos2, egui::Pos2) {
    let mut window = drawing_window([1280.0, 720.0]);
    run_command(&mut window, "page.add", json!({"name":"Destination"}));
    run_command(&mut window, "page.size", json!({"page":2, "width":4, "height":4}));
    run_command(&mut window, "shape.drop", json!({"page":1,"master":"rectangle","x":2,"y":2}));
    run_command(&mut window, "page.select", json!({"id":1}));
    let from = window.state().screen_point_at((2.0, 2.0)).unwrap();
    let tab = window.state().element("page-tab.2").unwrap().rect.center();
    (window, from, tab)
}

fn shapes_on(window: &Window, page: u32) -> Vec<u32> {
    window.state().session().document().unwrap().page(page).unwrap().shapes.iter().map(|s| s.id).collect()
}

#[test]
fn a_ctrl_drag_let_go_on_a_page_tab_copies_the_shape_to_that_page_and_selects_the_copy_there() {
    let (mut window, from, tab) = two_pages_and_a_rectangle();
    let original = shapes_on(&window, 1);
    move_to(&mut window, from);
    crate::editing::hold(&mut window, Modifiers::COMMAND);
    crate::support::button(&mut window, from, true);
    move_to(&mut window, from + vec2(0.0, 20.0));
    move_to(&mut window, tab);
    // Let go at once: the page shows after a rest, but a drop needs none.
    crate::support::button(&mut window, tab, false);
    crate::editing::hold(&mut window, Modifiers::NONE);
    window.rest();
    assert_eq!(window.state().window_state()["page"], 2, "the page the copy went to is shown");
    assert_eq!(shapes_on(&window, 1), original, "the original stays");
    let copies = shapes_on(&window, 2);
    assert_eq!(copies.len(), 1);
    assert_eq!(window.state().selection(), copies.as_slice(), "the copy is selected");
    assert_eq!(window.state().session().history().unwrap().next_undo_label(), Some("Copy Shapes to Page"));
}

#[test]
fn a_drag_that_leaves_the_page_tab_before_it_is_let_go_is_an_ordinary_move_on_its_page() {
    let (mut window, from, tab) = two_pages_and_a_rectangle();
    let id = shapes_on(&window, 1)[0];
    let to = window.state().screen_point_at((4.0, 2.0)).unwrap();
    let own_paper = window.state().canvas_report().page;
    move_to(&mut window, from);
    crate::support::button(&mut window, from, true);
    move_to(&mut window, from + vec2(0.0, 20.0));
    move_to(&mut window, tab);
    window.advance(std::time::Duration::from_secs(1));
    window.step();
    assert_ne!(window.state().canvas_report().page, own_paper, "the page under the tab is looked at");
    move_to(&mut window, to);
    move_to(&mut window, to);
    assert_eq!(window.state().canvas_report().page, own_paper, "back over the drawing, its own page shows again");
    crate::support::button(&mut window, to, false);
    window.rest();
    assert_eq!(window.state().window_state()["page"], 1);
    assert_eq!(shapes_on(&window, 1), [id], "the shape stays on its page");
    assert!(shapes_on(&window, 2).is_empty());
    let x = diacraft_engine::draw::shape_frame(window.state().session().document().unwrap(), 1, id).unwrap().x;
    assert!(x > 2.5, "it moved along its page: its left side is at {x}");
}

/// The last move of a drag and the release, in one frame: how they come when the frame before took long.
fn move_and_let_go_in_one_frame(window: &mut Window, at: egui::Pos2) {
    let release = Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE };
    window.input_mut().events.extend([Event::PointerMoved(at), release]);
    window.step();
    window.rest();
}

/// The page tabs are drawn before the drawing area reads the frame's pointer: a drag whose whole way to a tab and release come in one frame still goes to that tab's page. Wrong result
/// caught: the shape put under the tabs, off its own page.
#[test]
fn a_drag_whose_move_to_a_tab_and_release_come_in_one_frame_goes_to_that_page() {
    let (mut window, from, tab) = two_pages_and_a_rectangle();
    move_to(&mut window, from);
    crate::support::button(&mut window, from, true);
    move_and_let_go_in_one_frame(&mut window, tab);
    assert_eq!(window.state().window_state()["page"], 2, "the page the shape went to is shown");
    assert!(shapes_on(&window, 1).is_empty());
    assert_eq!(shapes_on(&window, 2).len(), 1);
}

#[test]
fn a_drag_that_leaves_a_tab_and_is_let_go_over_the_drawing_in_one_frame_is_a_move_on_its_page() {
    let (mut window, from, tab) = two_pages_and_a_rectangle();
    let id = shapes_on(&window, 1)[0];
    let to = window.state().screen_point_at((4.0, 2.0)).unwrap();
    move_to(&mut window, from);
    crate::support::button(&mut window, from, true);
    move_to(&mut window, from + vec2(0.0, 20.0));
    move_to(&mut window, tab);
    move_and_let_go_in_one_frame(&mut window, to);
    assert_eq!(window.state().window_state()["page"], 1);
    assert_eq!(shapes_on(&window, 1), [id], "the shape stays on its page");
    assert!(shapes_on(&window, 2).is_empty());
    let x = diacraft_engine::draw::shape_frame(window.state().session().document().unwrap(), 1, id).unwrap().x;
    assert!(x > 2.5, "it moved along its page: its left side is at {x}");
}

/// Pictures of a drag resting on a page tab, before and after the page shows, written to the folder `TRANSFER_SHOTS` names, for a person to look at.
#[test]
#[ignore = "writes pictures of a drag resting on a page tab to TRANSFER_SHOTS"]
fn a_look_at_a_drag_resting_on_a_page_tab() {
    let dir = std::path::PathBuf::from(std::env::var_os("TRANSFER_SHOTS").expect("TRANSFER_SHOTS names the folder to write to"));
    let textures = crate::stencils::Textures::default();
    let session = diacraft_testkit::fixtures::landscape_session();
    let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut window = crate::support::fast_window_with(app, [1280.0, 720.0], textures.clone());
    window.rest();
    run_command(&mut window, "page.add", json!({"name":"Destination"}));
    run_command(&mut window, "shape.drop", json!({"page":2,"master":"ellipse","x":6,"y":4}));
    run_command(&mut window, "shape.drop", json!({"page":1,"master":"rectangle","x":2,"y":2}));
    run_command(&mut window, "page.select", json!({"id":1}));
    let from = window.state().screen_point_at((2.0, 2.0)).unwrap();
    let tab = window.state().element("page-tab.2").unwrap().rect.center();
    move_to(&mut window, from);
    crate::support::button(&mut window, from, true);
    move_to(&mut window, from + vec2(0.0, 20.0));
    move_to(&mut window, tab);
    crate::stencils::save_png(&dir.join("1-over-the-tab.png"), crate::stencils::paint(&window, &textures));
    window.advance(std::time::Duration::from_secs(1));
    window.step();
    crate::stencils::save_png(&dir.join("2-the-page-shows.png"), crate::stencils::paint(&window, &textures));
    crate::support::button(&mut window, tab, false);
    window.rest();
    crate::stencils::save_png(&dir.join("3-moved.png"), crate::stencils::paint(&window, &textures));
}

/// With two pages the row holds two tabs, then All, then the add button, left to right.
#[test]
fn the_page_row_holds_a_tab_per_page_then_all_then_add() {
    let mut window = drawing_window([1280.0, 720.0]);
    assert_eq!(tab_names(&window), ["page-tab.1"]);
    window.get_by_label("Insert Page (Shift+F11)").click();
    window.step();
    window.step();
    assert_eq!(tab_names(&window), ["page-tab.1", "page-tab.2"]);
    let (all, add) = (window.state().element("page-tabs.all").unwrap().rect, window.state().element("page-tabs.add").unwrap().rect);
    let last = window.state().element("page-tab.2").unwrap().rect;
    assert!(last.right() <= all.left() && all.right() <= add.left(), "tabs, All, add: {last:?} {all:?} {add:?}");
    // The tabs show the pages' names as the document holds them.
    window.get_by_label("Page-1");
    window.get_by_label("Page-2");
}

/// A click on a tab shows that page; the status bar counts; undoing the page's addition falls back to the first page.
#[test]
fn clicking_a_tab_switches_the_page_and_the_status_bar_counts() {
    let mut window = drawing_window([1280.0, 720.0]);
    run_command(&mut window, "page.add", json!({"name": "Overview"}));
    run_command(&mut window, "page.add", json!({}));
    window.get_by_label("Page 1 of 3");
    assert_eq!(window.state().window_state()["page"], 1);
    window.get_by_label("Overview").click();
    window.step();
    window.step();
    assert_eq!(window.state().window_state()["page"], 2);
    window.get_by_label("Page 2 of 3");
    // A page that was switched to is drawn, with its own view.
    assert!(window.state().canvas_report().page.is_some());
    run_command(&mut window, "page.select", json!({"id": 3}));
    window.get_by_label("Page 3 of 3");
    // The page is the document's: undo takes the added page away and the window falls back to a page that is there.
    run_command(&mut window, "edit.undo", json!({}));
    window.get_by_label("Page 1 of 2");
    assert_eq!(window.state().window_state()["page"], 1);
    assert!(window.state_mut().execute("page.select", &json!({"id": 99})).is_err(), "no such page");
}

/// The All menu lists every page and takes you to the one chosen.
#[test]
fn the_all_menu_lists_the_pages_and_goes_to_one() {
    let mut window = drawing_window([1280.0, 720.0]);
    run_command(&mut window, "page.add", json!({"name": "Second"}));
    window.get_by_label("All").click();
    window.step();
    window.step();
    // The menu lists both pages (the tab of the second also has its name, so the row is found by its place).
    assert!(window.state().element("all-pages.1").is_some() && window.state().element("all-pages.2").is_some());
    let row = window.state().element("all-pages.2").unwrap().rect;
    click(&mut window, row.center());
    window.step();
    window.step();
    assert_eq!(window.state().window_state()["page"], 2);
}

/// A page with a very long name (one a file holds: a command that names a page takes 31 characters) has a tab of a bounded width, and the row holds.
#[test]
fn a_hostile_page_name_is_shown_safely() {
    let mut window = drawing_window_with_page_name([800.0, 500.0], &"w".repeat(250));
    run_command(&mut window, "page.add", json!({}));
    window.rest();
    let tab = window.state().element("page-tab.1").unwrap().rect;
    assert!(tab.width() <= 181.0, "{tab:?}");
    assert_eq!(window.state().ui_panics(), 0);
    let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(800.0, 500.0));
    assert!(screen.contains_rect(window.state().element("page-tabs.add").unwrap().rect));
}

/// The zoom slider, the two zoom buttons and the Fit button work, and the percentage follows.
#[test]
fn the_status_bar_zoom_controls_work() {
    let mut window = drawing_window([1280.0, 720.0]);
    run_command(&mut window, "view.zoom", json!({"percent": 100}));
    window.get_by_label("100%");
    // The buttons step through the sequences the reference application was seen to take: at one pixel to a point, 117% up from
    // 100% (that one is DiaCraft's provisional step) and back.
    window.get_by_label("Zoom In").click();
    window.step();
    window.step();
    window.get_by_label("117%");
    window.get_by_label("Zoom Out").click();
    window.step();
    window.step();
    window.get_by_label("100%");
    // Dragging the slider to the end of its track gives the largest zoom, and to its start the smallest.
    let slider = window.state().element("status.zoom_slider").unwrap().rect;
    drag(&mut window, slider.center(), vec2(slider.width(), 0.0));
    window.rest();
    assert_eq!(window.state().window_state()["zoomPercent"], 400.0);
    drag(&mut window, slider.center() + vec2(slider.width() / 2.0 - 8.0, 0.0), vec2(-slider.width(), 0.0));
    window.rest();
    assert_eq!(window.state().window_state()["zoomPercent"], 10.0);
    // Fit brings the page back inside the drawing area.
    window.get_by_label("Zoom to Fit").click();
    window.step();
    window.step();
    let area = window.state().element("canvas").unwrap().rect;
    assert!(area.contains_rect(window.state().canvas_report().page.unwrap()));
    // No selection, so no Width, Height or Angle.
    for label in ["Width", "Height", "Angle"] {
        assert!(window.query_by_label_contains(label).is_none(), "{label} shows with nothing selected");
    }
}

/// Window controls that do nothing yet are drawn disabled in the status bar.
#[test]
fn the_status_bar_buttons_that_do_nothing_are_disabled() {
    let window = drawing_window([1280.0, 720.0]);
    let e = window.state().element("status.macro").expect("status.macro is drawn");
    assert!(!e.enabled, "status.macro does nothing yet");
    // Presentation Mode works (`presentation.rs`), Switch Windows opens its menu, and the language is live text (`status_menu.rs`).
    for name in
        ["status.language", "status.switch_windows", "status.presentation", "status.zoom_in", "status.zoom_out", "status.fit", "status.zoom_slider"]
    {
        assert!(window.state().element(name).unwrap().enabled, "{name} works");
    }
    // The two unnamed view buttons are gone.
    for name in ["status.view1", "status.view2"] {
        assert!(window.state().element(name).is_none(), "{name} is not drawn");
    }
}

/// The Shapes window keeps its search box, More Shapes and the stencils' titles above the actual-master gallery.
/// Folding to a strip and unfolding leave more room for the canvas.
#[test]
fn the_shapes_window_has_a_row_for_each_stencil_and_the_tiles_of_the_current_one_and_folds() {
    let mut window = drawing_window([1280.0, 720.0]);
    let names: Vec<String> = elements_named(&window, "shapes.").into_iter().map(|(n, ..)| n).collect();
    for expected in ["shapes.collapse", "shapes.search", "shapes.more", "shapes.tile.Rectangle", "shapes.tile.Hexagon"] {
        assert!(names.iter().any(|n| n == expected), "{expected} is not drawn: {names:?}");
    }
    assert!(elements_named(&window, "shapes.tile.").iter().all(|(_, _, enabled)| *enabled));
    // The search box, More Shapes and the titles leave the gallery below them.
    let y = |n: &str| window.state().element(n).unwrap().rect.min.y;
    assert!(y("shapes.search") < y("shapes.more") && y("shapes.more") < y("shapes.stencil.Quick Shapes"));
    assert!(y("shapes.stencil.Quick Shapes") < y("shapes.divider") && y("shapes.divider") < y("shapes.tile.Rectangle"));
    assert!(elements_named(&window, "shapes.category.").is_empty(), "the categories are in More Shapes' menu");
    let canvas_before = window.state().element("canvas").unwrap().rect;
    window.get_by_label("Minimize the Shapes window").click();
    window.step();
    window.step();
    assert!(window.state().element("shapes.search").is_none() && window.state().element("shapes.strip").is_some(), "the window is folded to a strip");
    assert!(window.state().element("canvas").unwrap().rect.width() > canvas_before.width() + 100.0, "the drawing area takes the room");
    window.get_by_label("Expand the Shapes window").click();
    window.step();
    window.step();
    assert!(window.state().element("shapes.tile.Rectangle").is_some());
    // The View tab's Task Panes menu has the same switch.
    run_command(&mut window, "window.shapes", json!({"shown": false}));
    assert!(window.state().element("shapes.search").is_none() && window.state().element("shapes.strip").is_some());
    run_command(&mut window, "window.shapes", json!({}));
    assert!(window.state().element("shapes.search").is_some());
}

/// The File tab opens the File view over the window; its rail holds Home, New, Open, Account and Options, and Back leaves it.
#[test]
fn the_file_view_has_a_rail_a_blank_drawing_tile_that_works_and_a_back_button() {
    let mut window = drawing_window([1280.0, 720.0]);
    window.get_by_label("File").click();
    window.step();
    window.step();
    assert_eq!(window.state().window_state()["backstage"], "Home");
    assert!(
        window.state().element("canvas").is_none() && window.state().element("ribbon.collapse").is_none(),
        "the File view replaces the window's body"
    );
    // Home, New, Open at the top (then Save and Save As, which a file view has) and Account, Options at the bottom. Open and Save As
    // need a dialog the test window does not have; Save works (it asks for a file, once there is a dialog); Account does nothing, and Options opens
    // the Options dialog (where the Developer tab is turned on).
    let y = |n: &str| window.state().element(n).unwrap().rect.min.y;
    assert!(y("backstage.back") < y("backstage.Home") && y("backstage.Home") < y("backstage.New") && y("backstage.New") < y("backstage.Open"));
    assert!(y("backstage.Open") < y("backstage.Save") && y("backstage.Save") < y("backstage.Save As"));
    assert!(y("backstage.Save As") < y("backstage.Account") && y("backstage.Account") < y("backstage.Options"));
    for (name, enabled) in [("Home", true), ("New", true), ("Open", true), ("Save", true), ("Save As", false), ("Account", false), ("Options", true)]
    {
        assert_eq!(window.state().element(&format!("backstage.{name}")).unwrap().enabled, enabled, "{name}");
    }
    window.get_by_label("New").click();
    window.step();
    window.step();
    assert_eq!(window.state().window_state()["backstage"], "New");
    // The Blank drawing tile makes a new drawing, named for the window's second.
    // A drawing with a change that is not saved is asked about first.
    run_command(&mut window, "page.add", json!({}));
    window.get_by_label("Blank Drawing").click();
    window.rest();
    window.get_by_label("Create").click();
    window.rest();
    assert!(window.state().prompt_open(), "the drawing has an edit that is not saved: the window asks");
    assert_eq!(window.state().window_state()["backstage"], "New", "and nothing has happened yet");
    window.get_by_label("Don't Save").click();
    window.step();
    window.step();
    assert_eq!(window.state().window_state()["backstage"], serde_json::Value::Null);
    window.get_by_label("Drawing2 - DiaCraft");
    window.get_by_label("Page 1 of 1");
    // Back leaves without doing anything; so does Escape.
    run_command(&mut window, "window.backstage", json!({"page": "Home"}));
    window.get_by_label("Back").click();
    window.step();
    window.step();
    assert!(window.state().window_state()["backstage"].is_null());
    run_command(&mut window, "window.backstage", json!({"page": "New"}));
    window.input_mut().events.push(egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    window.step();
    window.step();
    assert!(window.state().window_state()["backstage"].is_null());
}

/// The Shapes window takes a third of the window at most, so a small window keeps room for the drawing: a width set in a large
/// window does not carry over.
#[test]
fn the_shapes_window_gives_way_in_a_small_window() {
    let mut window = drawing_window([1280.0, 720.0]);
    let wide = window.state().element("shapes.search").unwrap().rect.width();
    window.set_size(vec2(480.0, 600.0));
    window.rest();
    let narrow = window.state().element("shapes.search").unwrap().rect.width();
    assert!(narrow < wide, "{narrow} < {wide}");
    let canvas = window.state().element("canvas").unwrap().rect;
    assert!(canvas.width() > 480.0 * 0.5, "the drawing area keeps over half of a 480 point window: {canvas:?}");
}

/// Home keeps its full cover and usable new-drawing action inside narrow and short windows.
#[test]
fn home_cover_preserves_aspect_and_the_blank_action_on_small_windows() {
    for [width, height] in [[1280.0, 800.0], [480.0, 480.0], [320.0, 480.0]] {
        let mut window = drawing_window([width, height]);
        run_command(&mut window, "window.backstage", json!({"page": "Home"}));
        let cover = window.state().element("backstage.cover").unwrap().rect;
        let tile = window.state().element("backstage.tile.blank").unwrap().rect;
        assert!((cover.width() / cover.height() - 1672.0 / 941.0).abs() < 0.001);
        assert!(cover.right() <= width && tile.right() <= width);
        assert!(cover.bottom() < tile.top() && tile.bottom() <= height, "Home action outside {width} by {height}: {tile:?}");
        window.get_by_label("Blank drawing").click();
        window.step();
        window.step();
        assert!(window.state().window_state()["backstage"].is_null());
        window.get_by_label("Drawing2 - DiaCraft");
    }
}

/// The status bar's fit button is named Zoom to Fit.
#[test]
fn the_status_bar_fit_button_is_named_zoom_to_fit() {
    let window = drawing_window([1280.0, 720.0]);
    window.get_by_label("Zoom to Fit");
}

// The page tab's menu rows read "Page Setup..." and "Reorder Pages...".

/// A right click on a page tab lists the two rows with their dots, and Page Setup... opens the dialog.
#[test]
fn the_page_tab_menu_rows_read_page_setup_and_reorder_pages_with_their_dots() {
    let mut window = drawing_window([1280.0, 720.0]);
    run_command(&mut window, "page.add", json!({"name": "Second"}));
    right_click_on(&mut window, "page-tab.1");
    assert!(window.state().element("page-menu.Page Setup...").is_some(), "the row reads Page Setup...");
    assert!(window.state().element("page-menu.Reorder Pages...").is_some(), "the row reads Reorder Pages...");
    assert!(window.state().element("page-menu.Page Setup").is_none(), "no row reads an undotted Page Setup");
    assert!(window.state().element("page-menu.Reorder Pages").is_none(), "no row reads an undotted Reorder Pages");
    let row = window.state().element("page-menu.Page Setup...").unwrap().rect.center();
    click(&mut window, row);
    window.rest();
    assert_eq!(window.state().window_state()["pageSetup"], "Page Size", "Page Setup... opens the dialog");
}

/// A right click with the secondary button, in the middle of the control named `name`.
fn right_click_on(window: &mut Window, name: &str) {
    let at = window.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    for _ in 0..3 {
        move_to(window, at);
    }
    for pressed in [true, false] {
        input(window, Event::PointerButton { pos: at, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
    }
    window.step();
    window.step();
}
