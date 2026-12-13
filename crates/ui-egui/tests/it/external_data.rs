//! The External Data window: where it docks, its tabs, one for each data set, and the Data tab's box (vectors).
//! The pointer is given to egui as a person's would be, and what is checked is what the
//! window drew and what the drawing holds.
//!
//! No command imports a file yet, so the tests add the data sets to the model as an import will, in one undo step named Import Data.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::doc::data_sets::{Column, ColumnType, Key, NewDataSet, OPTION_NOT_IN_WINDOW, Sort, WindowState};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::accesskit::Toggled;
use egui::{Rect, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::support::{Rest, TempDir, Window, click, drag, elements_named, fast_window, move_to, press, run_command};

// ---- the drawing -------------------------------------------------------------------------------------------------------------------------

fn cells(texts: &[&str]) -> Vec<Option<Box<str>>> {
    texts.iter().map(|t| (!t.is_empty()).then(|| Box::from(*t))).collect()
}

fn column(name: &str, kind: ColumnType) -> Column {
    Column::new(name, format!("_VisDM_{name}")).of_type(kind)
}

fn table(name: &str, columns: Vec<Column>, rows: Vec<Vec<Option<Box<str>>>>) -> NewDataSet {
    NewDataSet { name: name.to_owned(), source: None, columns, rows, key: Key::RowOrder, time_refreshed: None }
}

/// The spec's test data set: Parts, the text column Part and the number column Qty, and three rows.
fn parts() -> NewDataSet {
    table(
        "Parts",
        vec![column("Part", ColumnType::String), column("Qty", ColumnType::Number)],
        vec![cells(&["Bolt", "12"]), cells(&["Nut", "40"]), cells(&["Washer", "7"])],
    )
}

/// A second data set, with two rows.
fn bins() -> NewDataSet {
    table("Bins", vec![column("Bin", ColumnType::String)], vec![cells(&["North"]), cells(&["South"])])
}

/// Adds a data set to the drawing as an import will, in one undo step, and gives its id.
fn add(s: &mut Session, new: NewDataSet) -> u32 {
    s.edit("Import Data", |d| Ok(Arc::make_mut(&mut d.data_sets).add(new).unwrap())).unwrap()
}

fn drawing(sets: Vec<NewDataSet>) -> Session {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    for set in sets {
        add(&mut s, set);
    }
    s
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

// ---- the window --------------------------------------------------------------------------------------------------------------------------

fn window_on(session: Session, size: [f32; 2]) -> Window {
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), size);
    w.rest();
    w
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn click_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    click(w, at);
    w.rest();
}

fn show(w: &mut Window) {
    run_command(w, "window.externalData", json!({"shown": true}));
}

/// What `window.externalData` answers of the window.
fn state(w: &Window) -> Value {
    w.state().window_state()["externalData"].clone()
}

fn toggled(w: &Window, label: &str) -> Option<Toggled> {
    w.get_by_label(label).accesskit_node().toggled()
}

/// The ids of the data sets whose tabs the window drew, from the left.
fn tab_ids(w: &Window) -> Vec<u32> {
    let mut tabs: Vec<(f32, u32)> = elements_named(w, "externaldata.tab.")
        .into_iter()
        .map(|(name, rect, _)| (rect.left(), name.trim_start_matches("externaldata.tab.").parse().unwrap()))
        .collect();
    tabs.sort_by(|a, b| a.0.total_cmp(&b.0));
    tabs.into_iter().map(|(_, id)| id).collect()
}

fn lines(w: &Window) -> usize {
    elements_named(w, "externaldata.line.").len()
}

/// The lowest edge of the page tabs, and the highest edge of the status bar.
fn page_tabs_bottom(w: &Window) -> f32 {
    elements_named(w, "page-tab").iter().map(|(_, r, _)| r.bottom()).fold(f32::NEG_INFINITY, f32::max)
}

fn status_bar_top(w: &Window) -> f32 {
    elements_named(w, "status.").iter().map(|(_, r, _)| r.top()).fold(f32::INFINITY, f32::min)
}

// ----: the Data tab's box --------------------------------------------------------------------------------------------------------

#[test]
fn box_shows_and_hides_window() {
    let mut w = window_on(drawing(vec![parts()]), [1280.0, 900.0]);
    assert!(!drawn(&w, "externaldata"), "a window opens with the External Data window hidden");
    let before = rect_of(&w, "canvas");
    run_command(&mut w, "window.tab", json!({"tab": "Data"}));
    assert!(w.state().element("ribbon.Data.ExternalDataWindow").unwrap().enabled, "the box works wherever there is a drawing");
    assert_eq!(toggled(&w, "External Data Window"), Some(Toggled::False));

    press(&mut w, "ribbon.Data.ExternalDataWindow");
    w.rest();
    assert_eq!(toggled(&w, "External Data Window"), Some(Toggled::True), "the box is ticked while the window shows");
    assert_eq!(state(&w)["shown"], true);
    assert_eq!(state(&w)["dock"], "bottom", "it docks below the drawing by default");
    let window = rect_of(&w, "externaldata");
    let canvas = rect_of(&w, "canvas");
    assert!(canvas.bottom() <= window.top() + 0.5, "below the drawing area: {canvas:?} {window:?}");
    assert!(page_tabs_bottom(&w) <= window.top() + 0.5, "below the page tabs");
    assert!(window.bottom() <= status_bar_top(&w) + 0.5, "above the status bar");
    assert!(canvas.height() < before.height(), "the drawing gives it room");
    assert!(drawn(&w, "externaldata.title"), "its title runs down its left edge");
    let title = rect_of(&w, "externaldata.title");
    assert!(title.left() <= window.left() + 0.5 && title.height() > title.width(), "{title:?}");
    assert_eq!(tab_ids(&w), [1], "one tab");
    assert_eq!(lines(&w), 3, "three lines");
    assert_eq!(state(&w)["tabs"], json!([1]));
    assert_eq!(state(&w)["activeSet"], 1);

    press(&mut w, "ribbon.Data.ExternalDataWindow");
    w.rest();
    assert!(!drawn(&w, "externaldata"), "the box closes it");
    assert_eq!(toggled(&w, "External Data Window"), Some(Toggled::False));
    assert_eq!(rect_of(&w, "canvas"), before, "and the drawing has its room back");
}

#[test]
fn the_command_shows_hides_and_toggles_the_window_and_makes_no_undo_step() {
    let mut w = window_on(drawing(vec![parts()]), [1280.0, 900.0]);
    let steps = undo_steps(&w);
    run_command(&mut w, "window.externalData", json!({}));
    assert!(drawn(&w, "externaldata"), "with nothing it toggles");
    run_command(&mut w, "window.externalData", json!({}));
    assert!(!drawn(&w, "externaldata"));
    run_command(&mut w, "window.externalData", json!({"shown": true}));
    run_command(&mut w, "window.externalData", json!({"shown": true}));
    assert!(drawn(&w, "externaldata"), "shown twice is shown");
    assert_eq!(undo_steps(&w), steps, "showing a window is no edit of the drawing");
    let refused = w.state_mut().execute("window.externalData", &json!({"dock": "left"})).unwrap_err().to_string();
    assert!(refused.contains("bottom") && refused.contains("right"), "{refused}");
    assert!(w.state_mut().execute("window.externalData", &json!({"side": "right"})).is_err(), "an unknown key is refused");
}

// ----: the empty window ----------------------------------------------------------------------------------------------------

/// Census: with no data set the window shows one enabled button, Quick Link Data to Shapes..., and no text, no grid and no tab. Its place is ours, and so is what it opens
/// (`window.quickImport`): what the reference's button opens was not read.
#[test]
fn a_drawing_with_no_data_set_shows_one_button_that_opens_quick_import() {
    let mut w = window_on(drawing(Vec::new()), [1280.0, 900.0]);
    show(&mut w);
    assert!(drawn(&w, "externaldata"), "the window can still be shown");
    assert!(drawn(&w, "externaldata.empty.quick_link"), "the one button");
    assert!(w.state().element("externaldata.empty.quick_link").unwrap().enabled, "and it can be used");
    assert!(!drawn(&w, "externaldata.empty"), "the line of words has gone");
    assert!(w.query_by_label_contains("No data has been imported").is_none(), "no words");
    let button = w.get_by_role_and_label(egui::accesskit::Role::Button, "Quick Link Data to Shapes...");
    assert!(!button.accesskit_node().is_disabled(), "a button with that name, live");
    assert!(tab_ids(&w).is_empty(), "no tab");
    assert_eq!(lines(&w), 0, "no line");
    assert!(elements_named(&w, "externaldata.heading.").is_empty(), "no heading");
    assert_eq!(state(&w)["activeSet"], Value::Null);
    // What the window holds besides: its strip with the menu, the title and Close.
    let mut names: Vec<String> = elements_named(&w, "externaldata").into_iter().map(|(name, _, _)| name).collect();
    names.sort();
    assert_eq!(
        names,
        ["externaldata", "externaldata.close", "externaldata.empty.quick_link", "externaldata.menu", "externaldata.title"],
        "the window, its strip and the button, and nothing else"
    );
    // It is in the window's empty area, right of the strip.
    let (window, strip, at) = (rect_of(&w, "externaldata"), rect_of(&w, "externaldata.title"), rect_of(&w, "externaldata.empty.quick_link"));
    assert!(window.contains_rect(at) && at.left() >= strip.right() - 0.5, "{window:?} {strip:?} {at:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Census: the button sends `window.quickImport`, which opens Quick Import, and makes no step of Undo.
#[test]
fn the_button_of_the_empty_window_sends_quick_import() {
    let mut w = window_on(drawing(Vec::new()), [1280.0, 900.0]);
    show(&mut w);
    let steps = undo_steps(&w);
    assert!(w.state().window_state()["quickImport"].is_null(), "Quick Import is closed");
    click_on(&mut w, "externaldata.empty.quick_link");
    assert!(w.state().window_state()["quickImport"].is_object(), "the button opened Quick Import: {}", w.state().window_state()["quickImport"]);
    assert_eq!(undo_steps(&w), steps, "and opening a box is no step of Undo");
}

/// Census: in a blank drawing with no data set the Data tab's box shows the window with that one button, unticking it closes the window and ticking it opens it again.
#[test]
fn the_box_of_the_data_tab_shows_and_closes_the_empty_window() {
    let mut w = window_on(drawing(Vec::new()), [1280.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Data"}));
    assert_eq!(toggled(&w, "External Data Window"), Some(Toggled::False));
    for round in 0..2 {
        press(&mut w, "ribbon.Data.ExternalDataWindow");
        w.rest();
        assert_eq!(toggled(&w, "External Data Window"), Some(Toggled::True), "ticked, round {round}");
        assert!(drawn(&w, "externaldata") && drawn(&w, "externaldata.empty.quick_link"), "the window with its one button, round {round}");
        press(&mut w, "ribbon.Data.ExternalDataWindow");
        w.rest();
        assert_eq!(toggled(&w, "External Data Window"), Some(Toggled::False), "cleared, round {round}");
        assert!(!drawn(&w, "externaldata"), "the window is closed, round {round}");
    }
}

#[test]
fn a_data_set_the_file_marks_as_not_shown_has_no_tab() {
    let mut s = drawing(vec![parts(), bins()]);
    s.edit("test: a set a file keeps out of the window", |d| {
        Arc::make_mut(&mut d.data_sets).get_mut(1).unwrap().settings_mut().options = OPTION_NOT_IN_WINDOW;
        Ok(())
    })
    .unwrap();
    let mut w = window_on(s, [1280.0, 900.0]);
    show(&mut w);
    assert_eq!(tab_ids(&w), [2]);
    assert_eq!(state(&w)["activeSet"], 2);
}

// ----: the tabs -----------------------------------------------------------------------------------------------------------------------

#[test]
fn a_click_on_a_tab_makes_its_data_set_active_without_an_undo_step() {
    let mut w = window_on(drawing(vec![parts(), bins()]), [1280.0, 900.0]);
    show(&mut w);
    assert_eq!(tab_ids(&w), [1, 2], "the tabs follow the order the sets were made when no order is stored");
    assert_eq!(state(&w)["activeSet"], 1, "with no tab stored the first is in front");
    assert_eq!(lines(&w), 3);
    let steps = undo_steps(&w);

    click_on(&mut w, "externaldata.tab.2");
    assert_eq!(w.state().session().document().unwrap().data_sets.active(), Some(2), "the drawing keeps the tab in front (data.view)");
    assert_eq!(state(&w)["activeSet"], 2);
    assert_eq!(lines(&w), 2, "the window lists the rows of that data set");
    assert_eq!(toggled(&w, "Bins"), Some(Toggled::True), "the tab says it is the one in front");
    assert_eq!(undo_steps(&w), steps, "and it is no undo step");
}

// ----: an import ---------------------------------------------------------------------------------------------------------------------

#[test]
fn import_opens_window_on_new_tab() {
    // Three imports, taken back: redoing one is an import happening while the window runs.
    let mut s = drawing(vec![parts(), bins(), table("Third", vec![column("A", ColumnType::String)], vec![cells(&["a"])])]);
    for _ in 0..3 {
        s.execute("edit.undo", &json!({})).unwrap();
    }
    assert!(s.document().unwrap().data_sets.is_empty());
    let mut w = window_on(s, [1280.0, 900.0]);
    assert!(!drawn(&w, "externaldata"));

    run_command(&mut w, "edit.redo", json!({}));
    assert!(drawn(&w, "externaldata"), "an import shows the window");
    assert_eq!(tab_ids(&w), [1]);
    assert_eq!(state(&w)["activeSet"], 1);

    run_command(&mut w, "edit.redo", json!({}));
    assert_eq!(tab_ids(&w), [1, 2], "the new tab goes at the end");
    assert_eq!(state(&w)["activeSet"], 2, "and comes to the front while the window shows");
    assert_eq!(w.state().session().document().unwrap().data_sets.active(), Some(2), "the drawing keeps it");

    run_command(&mut w, "window.externalData", json!({"shown": false}));
    run_command(&mut w, "edit.redo", json!({}));
    assert!(drawn(&w, "externaldata"), "whether it was shown before or not");
    assert_eq!(state(&w)["activeSet"], 3);
}

#[test]
fn a_removed_data_set_brought_back_by_undo_does_not_open_the_window() {
    let mut w = window_on(drawing(vec![parts(), bins()]), [1280.0, 900.0]);
    run_command(&mut w, "data.set", json!({"set": 2, "remove": true}));
    assert!(!drawn(&w, "externaldata"));
    run_command(&mut w, "edit.undo", json!({}));
    assert!(!drawn(&w, "externaldata"), "that is no import");
    run_command(&mut w, "edit.redo", json!({}));
    assert!(!drawn(&w, "externaldata"));
}

// ----: what the drawing stores ------------------------------------------------------------------------------------------------

#[test]
fn tab_order_and_active_survive_vsdx_and_diacraft_round_trip() {
    let dir = TempDir::new("extdata-roundtrip");
    for name in ["sets.vsdx", "sets.diacraft"] {
        let path = dir.file(name);
        let mut s = drawing(vec![parts(), bins()]);
        s.execute("data.view", &json!({"order": [2, 1], "active": 1})).unwrap();
        s.execute("file.save_as", &json!({"path": path.to_str().unwrap()})).unwrap();

        let mut w = window_on(drawing(Vec::new()), [1280.0, 900.0]);
        run_command(&mut w, "file.open", json!({"path": path.to_str().unwrap()}));
        assert!(!drawn(&w, "externaldata"), "{name}: opening a drawing is not an import: the window stays as it was");
        show(&mut w);
        assert_eq!(tab_ids(&w), [2, 1], "{name}: Bins, then Parts");
        assert_eq!(state(&w)["activeSet"], 1, "{name}: Parts is in front");
        assert_eq!(lines(&w), 3);
    }
}

#[test]
fn the_stored_order_and_the_tab_in_front_are_the_drawings() {
    // Without the file: the window shows what `data.view` stores in the drawing.
    let mut s = drawing(vec![parts(), bins()]);
    s.execute("data.view", &json!({"order": [2, 1], "active": 1})).unwrap();
    let mut w = window_on(s, [1280.0, 900.0]);
    show(&mut w);
    assert_eq!(tab_ids(&w), [2, 1], "Bins, then Parts");
    assert_eq!(state(&w)["activeSet"], 1, "Parts is in front");
    assert_eq!(lines(&w), 3);
}

#[test]
fn a_drawing_that_replaces_the_one_on_view_does_not_open_the_window() {
    // A new drawing starts its data set ids again: nothing was imported.
    let mut w = window_on(drawing(vec![parts()]), [1280.0, 900.0]);
    run_command(&mut w, "file.new", json!({}));
    assert!(!drawn(&w, "externaldata"));
    run_command(&mut w, "window.externalData", json!({"shown": true}));
    assert!(tab_ids(&w).is_empty(), "the new drawing has no data set");
}

#[test]
fn stored_order_skips_unknown_ids_and_appends_unnamed() {
    // An order that names a set that is not there, leaves one out, a tab in front that is not there and a sort by a column that is not there.
    let mut s = drawing(vec![parts(), bins()]);
    s.edit("test: a hostile view", |d| {
        Arc::make_mut(&mut d.data_sets).set_window(WindowState {
            order: vec![99, 2],
            active: Some(99),
            sorts: vec![Sort { set: 2, column: Arc::from("Nope"), ascending: false }, Sort { set: 99, column: Arc::from("Part"), ascending: true }],
            refresh_on_open: false,
        });
        Ok(())
    })
    .unwrap();
    let mut w = window_on(s, [1280.0, 900.0]);
    show(&mut w);
    assert_eq!(tab_ids(&w), [2, 1], "no tab for 99, and Parts after the one the order names");
    assert_eq!(state(&w)["activeSet"], 2, "a tab in front that is not there gives the first");
    assert_eq!(lines(&w), 2);
}

#[test]
fn hostile_widths_and_values_do_not_break_the_window() {
    // Widths of nothing and of billions of pixels, as a file might hold them (a reader does not hold a width to the range a command does), and a value of 100,000
    // characters with control characters in it.
    let mut hostile = parts();
    hostile.columns[0].width = 0;
    hostile.columns[1].width = u32::MAX;
    let long = "x".repeat(100_000);
    hostile.rows.push(cells(&[long.as_str(), "a\u{0}b\r\nc\u{202e}d"]));
    let mut w = window_on(drawing(vec![hostile]), [900.0, 700.0]);
    show(&mut w);
    assert_eq!(lines(&w), 4);
    assert_eq!(w.state().ui_panics(), 0);
}

// ----: where it docks ------------------------------------------------------------------------------------------------------

#[test]
fn header_menu_moves_window_between_docks_keeping_tab_and_selection() {
    let mut s = drawing(vec![parts(), bins()]);
    s.execute("data.view", &json!({"active": 2})).unwrap();
    let mut w = window_on(s, [1280.0, 900.0]);
    show(&mut w);
    assert_eq!(state(&w)["dock"], "bottom");

    click_on(&mut w, "externaldata.menu");
    for item in ["externaldata.menu.bottom", "externaldata.menu.right", "externaldata.menu.close"] {
        assert!(drawn(&w, item), "{item}");
    }
    assert_eq!(toggled(&w, "Dock at Bottom"), Some(Toggled::True), "the place it has is checked");
    assert_eq!(toggled(&w, "Dock at Right"), Some(Toggled::False));
    click_on(&mut w, "externaldata.menu.right");
    assert_eq!(state(&w)["dock"], "right");
    let pane = rect_of(&w, "pane.external_data");
    let canvas = rect_of(&w, "canvas");
    assert!(pane.left() >= canvas.right() - 0.5, "a pane of the right dock: {pane:?} {canvas:?}");
    assert_eq!(w.state().pane_layout(), [["external_data"]]);
    assert_eq!(tab_ids(&w), [1, 2], "the same tabs");
    assert_eq!(state(&w)["activeSet"], 2, "Bins is still in front");
    assert_eq!(lines(&w), 2);

    click_on(&mut w, "pane.external_data.menu");
    assert_eq!(toggled(&w, "Dock at Right"), Some(Toggled::True));
    assert_eq!(toggled(&w, "Dock at Bottom"), Some(Toggled::False));
    click_on(&mut w, "externaldata.menu.bottom");
    assert_eq!(state(&w)["dock"], "bottom");
    assert!(!drawn(&w, "pane.external_data"), "and the right dock has gone");
    assert!(w.state().pane_layout().is_empty());
    assert!(page_tabs_bottom(&w) <= rect_of(&w, "externaldata").top() + 0.5, "back below the page tabs");
    assert_eq!(state(&w)["activeSet"], 2);
}

#[test]
fn the_header_menu_and_the_pane_close_button_close_the_window() {
    let mut w = window_on(drawing(vec![parts()]), [1280.0, 900.0]);
    show(&mut w);
    click_on(&mut w, "externaldata.menu");
    click_on(&mut w, "externaldata.menu.close");
    assert!(!drawn(&w, "externaldata"));
    assert_eq!(state(&w)["shown"], false);

    run_command(&mut w, "window.externalData", json!({"dock": "right", "shown": true}));
    click_on(&mut w, "pane.external_data.close");
    assert_eq!(state(&w)["shown"], false, "closing the pane closes the window");
    assert_eq!(state(&w)["dock"], "right", "and its place is kept");
    run_command(&mut w, "window.tab", json!({"tab": "Data"}));
    assert_eq!(toggled(&w, "External Data Window"), Some(Toggled::False), "a person who closes it clears the box");
    press(&mut w, "ribbon.Data.ExternalDataWindow");
    w.rest();
    assert!(drawn(&w, "pane.external_data"), "the box brings it back where it docks");
}

/// Census: the window's own Close, on the strip at the left of the window below the drawing, closes it and clears the Data tab's box. It sends `window.externalData`
/// with `shown` false, as the header menu's Close does, and the menu keeps its Close.
#[test]
fn the_close_button_of_the_strip_closes_the_window_and_clears_the_box() {
    let mut w = window_on(drawing(vec![parts()]), [1280.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Data"}));
    press(&mut w, "ribbon.Data.ExternalDataWindow");
    w.rest();
    assert_eq!(toggled(&w, "External Data Window"), Some(Toggled::True), "the box is ticked while the window shows");
    assert!(drawn(&w, "externaldata.close"), "Close is on the strip");
    assert!(w.state().element("externaldata.close").unwrap().enabled);
    assert!(!w.get_by_role_and_label(egui::accesskit::Role::Button, "Close External Data").accesskit_node().is_disabled(), "a named button");
    let (window, close, menu, title) =
        (rect_of(&w, "externaldata"), rect_of(&w, "externaldata.close"), rect_of(&w, "externaldata.menu"), rect_of(&w, "externaldata.title"));
    assert!(
        close.left() >= window.left() - 0.5 && close.right() <= title.right() + 0.5,
        "on the strip, which holds the title: {window:?} {close:?} {title:?}"
    );
    assert!(!close.intersects(menu) && !close.intersects(title) && !menu.intersects(title), "nothing over another: {close:?} {menu:?} {title:?}");
    let steps = undo_steps(&w);
    click_on(&mut w, "externaldata.close");
    assert!(!drawn(&w, "externaldata"), "the window is closed");
    assert_eq!(state(&w)["shown"], false);
    assert_eq!(toggled(&w, "External Data Window"), Some(Toggled::False), "and the box reads clear");
    assert_eq!(undo_steps(&w), steps, "closing a window is no step of Undo");
    // The header menu keeps its Close.
    show(&mut w);
    click_on(&mut w, "externaldata.menu");
    assert!(drawn(&w, "externaldata.menu.close"), "the menu has Close still");
}

/// Census: Close is on the strip of the empty window too, and at the least height of the window the strip's three parts still stand clear of one another.
#[test]
fn the_strip_holds_close_the_menu_and_the_title_at_every_height() {
    for lines in [0, 3] {
        let sets = if lines == 0 { Vec::new() } else { vec![parts()] };
        let mut w = window_on(drawing(sets), [1280.0, 420.0]);
        show(&mut w);
        let (window, close, menu, title) =
            (rect_of(&w, "externaldata"), rect_of(&w, "externaldata.close"), rect_of(&w, "externaldata.menu"), rect_of(&w, "externaldata.title"));
        for (name, r) in [("close", close), ("menu", menu), ("title", title)] {
            assert!(window.contains_rect(r), "{name} is inside the window: {window:?} {r:?}");
        }
        assert!(!close.intersects(menu) && !close.intersects(title) && !menu.intersects(title), "{close:?} {menu:?} {title:?}");
        assert!(title.height() >= 20.0, "the title keeps room to be read: {title:?}");
        click_on(&mut w, "externaldata.close");
        assert!(!drawn(&w, "externaldata"), "Close closes it, with {lines} lines");
    }
}

/// Census: Close is drawn as the right-hand panes draw theirs and has a ScreenTip. At the right dock the pane has its own close button and the strip is not drawn.
#[test]
fn the_close_button_has_a_screen_tip_and_the_right_dock_keeps_the_panes_close() {
    let mut w = window_on(drawing(vec![parts()]), [1280.0, 900.0]);
    show(&mut w);
    let at = rect_of(&w, "externaldata.close").center();
    move_to(&mut w, pos2(640.0, 300.0));
    for _ in 0..3 {
        w.step();
    }
    move_to(&mut w, at);
    for _ in 0..120 {
        w.step();
    }
    let painted = painted_texts(&w);
    assert!(painted.iter().any(|t| t == "Close External Data"), "the ScreenTip names it: {painted:?}");
    run_command(&mut w, "window.externalData", json!({"dock": "right"}));
    assert!(!drawn(&w, "externaldata.close"), "at the right the pane has its own");
    assert!(drawn(&w, "pane.external_data.close"));
}

/// Every text the last frame painted.
fn painted_texts(w: &Window) -> Vec<String> {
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

#[test]
fn the_right_dock_shares_a_space_with_the_other_panes() {
    let mut w = window_on(drawing(vec![parts()]), [1280.0, 900.0]);
    run_command(&mut w, "window.pane", json!({"pane": "shape_data", "shown": true}));
    run_command(&mut w, "window.pane", json!({"pane": "external_data", "shown": true}));
    assert!(drawn(&w, "externaldata"), "window.pane shows it where it docks");
    assert_eq!(state(&w)["dock"], "bottom");
    run_command(&mut w, "window.pane", json!({"pane": "external_data"}));
    assert!(!drawn(&w, "externaldata"), "and toggles it");

    show(&mut w);
    run_command(&mut w, "window.paneDock", json!({"pane": "external_data", "with": "shape_data"}));
    assert_eq!(state(&w)["dock"], "right", "docking it with a pane moves it to the right");
    assert_eq!(w.state().pane_layout(), [vec!["shape_data", "external_data"]]);
    assert!(drawn(&w, "pane.tab.external_data") && drawn(&w, "pane.tab.shape_data"), "tabs along the bottom");
    assert_eq!(lines(&w), 3);
    click_on(&mut w, "pane.tab.shape_data");
    assert!(!drawn(&w, "externaldata"), "behind another tab of the space");
    assert_eq!(state(&w)["shown"], true, "but still open");
    run_command(&mut w, "window.pane", json!({"pane": "external_data", "shown": false}));
    assert_eq!(w.state().pane_layout(), [["shape_data"]]);
    assert_eq!(state(&w)["shown"], false);
}

#[test]
fn the_bottom_dock_opens_eight_lines_high_and_is_dragged_between_three_lines_and_half_the_band() {
    let mut w = window_on(drawing(vec![parts()]), [1280.0, 900.0]);
    show(&mut w);
    let window = rect_of(&w, "externaldata");
    // Eight lines of 22 points, under the headings and over the tabs.
    assert!((window.height() - 224.0).abs() < 1.5, "eight lines at first: {}", window.height());
    let band = rect_of(&w, "shapes.pane").height();

    let edge = pos2(window.center().x, window.top());
    // Far past the top of the window.
    drag(&mut w, edge, vec2(0.0, 20.0 - edge.y));
    w.rest();
    let tall = rect_of(&w, "externaldata").height();
    assert!(tall > window.height() && tall <= band * 0.5 + 1.0, "at most half the middle band: {tall} of {band}");

    let window = rect_of(&w, "externaldata");
    let edge = pos2(window.center().x, window.top());
    // Far past the bottom of it.
    drag(&mut w, edge, vec2(0.0, 890.0 - edge.y));
    w.rest();
    let short = rect_of(&w, "externaldata").height();
    assert!((short - 114.0).abs() < 1.5, "at least three lines: {short}");
}

#[test]
fn a_shapesheet_docked_below_sits_over_the_window_and_one_beside_does_not_cover_it() {
    let mut w = window_on(drawing(vec![parts()]), [1280.0, 900.0]);
    show(&mut w);
    run_command(&mut w, "window.shapesheet", json!({}));
    let sheet = rect_of(&w, "sheet.area");
    let window = rect_of(&w, "externaldata");
    assert!(sheet.bottom() <= window.top() + 0.5, "the sheet below is over it: {sheet:?} {window:?}");
    assert!(window.bottom() <= status_bar_top(&w) + 0.5);

    run_command(&mut w, "window.sheetDock", json!({"at": "beside"}));
    let sheet = rect_of(&w, "sheet.area");
    let window = rect_of(&w, "externaldata");
    assert!(window.right() <= sheet.left() + 0.5, "across the drawing area only: {window:?} {sheet:?}");

    run_command(&mut w, "window.sheetDock", json!({"at": "fill"}));
    assert!(drawn(&w, "externaldata"), "a sheet filling the band does not hide it");
    assert!(rect_of(&w, "sheet.area").bottom() <= rect_of(&w, "externaldata").top() + 0.5);
}

fn window_with_settings(host: &Arc<MemoryHost>) -> Window {
    let profile = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None)).0;
    let app = DiacraftApp::new(drawing(vec![parts()]), None).with_inline_pictures(bundled_drawer()).with_prefs(profile);
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    w
}

#[test]
fn a_new_window_uses_the_last_place_chosen() {
    let host = Arc::new(MemoryHost::default());
    let mut first = window_with_settings(&host);
    run_command(&mut first, "window.externalData", json!({"dock": "right"}));
    assert_eq!(state(&first)["shown"], false, "choosing a place does not show it");
    first.state_mut().prefs_mut().expect("the window has its settings").flush().unwrap();
    assert!(host.config_text().unwrap().contains("external_data_dock = \"right\""));

    let mut next = window_with_settings(&host);
    assert_eq!(state(&next)["shown"], false);
    show(&mut next);
    assert_eq!(state(&next)["dock"], "right");
    assert!(drawn(&next, "pane.external_data"));
}

#[test]
fn a_place_the_settings_do_not_know_is_the_bottom() {
    let host = Arc::new(MemoryHost::default());
    host.set_config("[interface]\nexternal_data_dock = \"left\"\n");
    let mut w = window_with_settings(&host);
    show(&mut w);
    assert_eq!(state(&w)["dock"], "bottom");
}

// ---- help -------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn f1_over_the_window_opens_its_help_in_either_place() {
    let mut w = window_on(drawing(vec![parts()]), [1280.0, 900.0]);
    show(&mut w);
    for place in ["bottom", "right"] {
        run_command(&mut w, "window.externalData", json!({"dock": place}));
        let at = rect_of(&w, "externaldata").center();
        move_to(&mut w, at);
        w.rest();
        let help = w.state_mut().execute("window.contextHelp", &json!({})).unwrap();
        assert_eq!((help["context"].as_str(), help["topic"].as_str()), (Some("pane:external_data"), Some("external-data-window")), "{place}: {help}");
        run_command(&mut w, "window.help", json!({"close": true}));
    }
}

/// Pictures of the External Data window in both places, light and dark, wide and narrow, written to the folder `EXTDATA_DUMP` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the External Data window to EXTDATA_DUMP, for a person to look at"]
fn a_look_at_the_external_data_window() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("EXTDATA_DUMP").expect("EXTDATA_DUMP names the folder to write to"));
    for (theme, width, height) in [("light", 1280.0_f32, 900.0_f32), ("dark", 1280.0, 900.0), ("light", 900.0, 650.0)] {
        let textures = Textures::default();
        let app = DiacraftApp::new(drawing(vec![parts(), bins()]), None).with_inline_pictures(bundled_drawer());
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([width, height])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "window.tab", json!({"tab": "Data"}));
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{width}-{name}.png")), paint(w, &textures));
        show(&mut w);
        shot(&w, "bottom");
        click_on(&mut w, "externaldata.menu");
        shot(&w, "bottom-menu");
        click_on(&mut w, "externaldata.menu.right");
        shot(&w, "right");
        click_on(&mut w, "pane.external_data.menu");
        shot(&w, "right-menu");
        run_command(&mut w, "window.externalData", json!({"dock": "bottom"}));
        click_on(&mut w, "externaldata.tab.2");
        run_command(&mut w, "window.shapesheet", json!({}));
        shot(&w, "bottom-under-sheet");
    }
    // The empty window (census): one button, in both places, and at a height as short as the window goes with the strip's Close, menu and title.
    for (name, sets, height) in [("empty", Vec::new(), 900.0_f32), ("empty-short", Vec::new(), 330.0), ("data-short", vec![parts()], 330.0)] {
        let textures = Textures::default();
        let app = DiacraftApp::new(drawing(sets), None).with_inline_pictures(bundled_drawer());
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([1280.0, height])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
        w.rest();
        show(&mut w);
        save_png(&dir.join(format!("light-{name}.png")), paint(&w, &textures));
        if name == "empty" {
            run_command(&mut w, "window.externalData", json!({"dock": "right"}));
            save_png(&dir.join("light-empty-right.png"), paint(&w, &textures));
        }
    }
}
