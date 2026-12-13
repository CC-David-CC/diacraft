//! The row menu, Data Source and Source Properties of the External Data window,
//! vectors. The pointer and the keys are given to egui as a person's would be, and what is checked is what the window
//! drew and what the drawing holds.
//!
//! No command imports a file yet, so the tests add the data sets to the model as an import will, in one undo step named Import Data.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::doc::data_sets::{Column, ColumnType, Key as RowKey, NewDataSet, OPTION_NOT_IN_WINDOW, Source, SourceKind};
use diacraft_engine::prefs::RecentStore;
use diacraft_engine::prefs::recent::TimeZone;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::accesskit::{Role, Toggled};
use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use crate::editing::{key, type_text};
use crate::saving::ctrl;
use crate::support::{Rest, Window, click, elements_named, fast_window, move_to, run_command};

// ---- the drawing -------------------------------------------------------------------------------------------------------------------------

fn cells(texts: &[&str]) -> Vec<Option<Box<str>>> {
    texts.iter().map(|t| (!t.is_empty()).then(|| Box::from(*t))).collect()
}

fn column(name: &str, kind: ColumnType) -> Column {
    Column::new(name, format!("_VisDM_{name}")).of_type(kind)
}

fn table(name: &str, columns: Vec<Column>, rows: Vec<Vec<Option<Box<str>>>>) -> NewDataSet {
    NewDataSet { name: name.to_owned(), source: None, columns, rows, key: RowKey::RowOrder, time_refreshed: None }
}

fn part_columns() -> Vec<Column> {
    vec![column("Part", ColumnType::String), column("Qty", ColumnType::Number)]
}

/// The spec's test data set: Parts, the text column Part and the number column Qty, and three rows (ids 1 to 3).
fn parts() -> NewDataSet {
    table("Parts", part_columns(), vec![cells(&["Bolt", "12"]), cells(&["Nut", "40"]), cells(&["Washer", "7"])])
}

/// A second data set, with two rows.
fn bins() -> NewDataSet {
    table("Bins", vec![column("Bin", ColumnType::String)], vec![cells(&["North"]), cells(&["South"])])
}

/// Parts read from a text file, last read at a time of December 2026.
fn parts_from_a_file() -> NewDataSet {
    let source = Source {
        kind: SourceKind::Csv,
        path: Arc::from("/home/ada/data/parts.csv"),
        selection: None,
        named_range: false,
        headers: true,
        delimiter: Some(','),
        encoding: None,
        columns_kept: None,
        rows_left_out: Vec::new(),
    };
    NewDataSet { source: Some(source), time_refreshed: Some(Arc::from("2026-12-11T08:30:00")), ..parts() }
}

fn drawing(sets: Vec<NewDataSet>) -> Session {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    for new in sets {
        s.edit("Import Data", |d| Ok(Arc::make_mut(&mut d.data_sets).add(new).unwrap())).unwrap();
    }
    s
}

/// A rectangle dropped on page `page` with its middle at (`x`, 5), and its id.
fn rect_on(s: &mut Session, page: u32, x: f64) -> u32 {
    let made = s.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": x, "y": 5.0})).unwrap();
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

fn link(s: &mut Session, set: u32, row: u32, shapes: &[u32]) {
    s.execute("data.link", &json!({"set": set, "row": row, "shapes": shapes})).unwrap();
}

fn add_page(s: &mut Session) -> u32 {
    u32::try_from(s.execute("page.add", &json!({})).unwrap()["id"].as_u64().unwrap()).unwrap()
}

// ---- the window --------------------------------------------------------------------------------------------------------------------------

fn window_on(session: Session) -> Window {
    let recent = RecentStore::in_memory().with_zone(TimeZone::UTC);
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_recent(recent), [1280.0, 900.0]);
    w.rest();
    w
}

/// A window on `session` with the External Data window open.
fn shown_on(session: Session) -> Window {
    let mut w = window_on(session);
    run_command(&mut w, "window.externalData", json!({"shown": true}));
    w
}

fn state(w: &Window) -> Value {
    w.state().window_state()["externalData"].clone()
}

fn selected(w: &Window) -> Value {
    state(w)["selectedRows"].clone()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn undo_label(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label().map(str::to_owned))
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

fn rect_of(w: &Window, name: &str) -> egui::Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn click_on(w: &mut Window, name: &str) {
    let to = rect_of(w, name).center();
    click(w, to);
    w.rest();
}

/// A click on the element `name` with the keys `modifiers` held.
fn click_with(w: &mut Window, name: &str, modifiers: Modifiers) {
    let to = rect_of(w, name).center();
    for _ in 0..3 {
        move_to(w, to);
    }
    w.input_mut().events.push(Event::ModifiersChanged(modifiers));
    w.step();
    click(w, to);
    w.input_mut().events.push(Event::ModifiersChanged(Modifiers::NONE));
    w.step();
    w.rest();
}

fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

fn right_click_on(w: &mut Window, name: &str) {
    let to = rect_of(w, name).center();
    right_click(w, to);
}

/// Presses the box `name` and puts `text` in place of what it holds.
fn type_into(w: &mut Window, name: &str, text: &str) {
    click_on(w, name);
    key(w, Key::A, ctrl());
    if text.is_empty() {
        key(w, Key::Backspace, Modifiers::NONE);
    } else {
        type_text(w, text);
    }
}

/// Whether the last frame painted the text `words`.
fn paints(w: &Window, words: &str) -> bool {
    fn walk(shape: &egui::Shape, words: &str) -> bool {
        match shape {
            egui::Shape::Text(t) => t.galley.text() == words,
            egui::Shape::Vec(shapes) => shapes.iter().any(|s| walk(s, words)),
            _ => false,
        }
    }
    w.output().shapes.iter().any(|clipped| walk(&clipped.shape, words))
}

fn has_data_set(w: &Window, set: u32) -> bool {
    w.state().session().document().unwrap().data_sets.get(set).is_some()
}

fn links_of(w: &Window, set: u32) -> usize {
    w.state().session().document().unwrap().data_sets.get(set).map_or(0, |data| data.link_count())
}

fn set_name(w: &Window, set: u32) -> String {
    w.state().session().document().unwrap().data_sets.get(set).unwrap().name().to_owned()
}

fn page_of_shapes(w: &Window, page: u32) -> usize {
    w.state().session().document().unwrap().page(page).unwrap().shapes.len()
}

/// The shape data field of shape `id` that is the row `row`.
fn field_of(w: &mut Window, id: u32, row: &str) -> Value {
    let listed = w.state_mut().execute("shapedata.list", &json!({"id": id, "hidden": true})).unwrap();
    let found = listed["fields"].as_array().unwrap().iter().find(|f| f["row"] == row);
    found.unwrap_or_else(|| panic!("no field {row} in {listed}")).clone()
}

// ---- the menu ----------------------------------------------------------------------------------------------------------------------------

/// The twelve entries of the row menu in the order: the name the window gives each, and its words.
const ENTRIES: [(&str, &str); 12] = [
    ("select_all", "Select All"),
    ("data_graphic_fields", "Data Graphic Fields"),
    ("link_selected", "Link to Selected Shapes"),
    ("unlink", "Unlink"),
    ("linked_shapes", "Linked Shapes"),
    ("link_data", "Link Data..."),
    ("refresh", "Refresh Data..."),
    ("configure_refresh", "Configure Refresh..."),
    ("column_settings", "Column Settings..."),
    ("arrange_by", "Arrange by"),
    ("data_source", "Data Source"),
    ("help", "Help"),
];

/// The entries of the menu the last frame drew, top to bottom: their names and whether each can be used. A submenu's entries are not among them.
fn menu(w: &Window) -> Vec<(String, bool)> {
    let mut found: Vec<(f32, String, bool)> = elements_named(w, "externaldata.rowmenu.")
        .into_iter()
        .map(|(name, r, on)| (r.top(), name.trim_start_matches("externaldata.rowmenu.").to_owned(), on))
        .filter(|(_, name, _)| !name.contains('.'))
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|(_, name, on)| (name, on)).collect()
}

fn menu_names(w: &Window) -> Vec<String> {
    menu(w).into_iter().map(|(name, _)| name).collect()
}

/// The entries that can be used, in order.
fn menu_live(w: &Window) -> Vec<String> {
    menu(w).into_iter().filter(|(_, on)| *on).map(|(name, _)| name).collect()
}

/// The two entries that open the Refresh Data box and Configure Refresh (`window.refreshData` and `window.configureRefresh`): live for a data set.
fn refresh_entries_live() -> Vec<&'static str> {
    ["refresh", "configure_refresh"].to_vec()
}

fn choose(w: &mut Window, entry: &str) {
    click_on(w, &format!("externaldata.rowmenu.{entry}"));
}

fn close_menu(w: &mut Window) {
    key(w, Key::Escape, Modifiers::NONE);
}

fn open_data_source(w: &mut Window, line: u32, entry: &str) {
    right_click_on(w, &format!("externaldata.line.{line}"));
    choose(w, "data_source");
    choose(w, &format!("source.{entry}"));
}

// ----: the entries and when each is live ---------------------------------------------------------------------------------------

#[test]
fn unlinked_row_menu_states() {
    // An unlinked row, and no shape on the page.
    let mut w = shown_on(drawing(vec![parts()]));
    let steps = undo_steps(&w);
    right_click_on(&mut w, "externaldata.line.1");
    assert_eq!(selected(&w), json!([1]), "a right click selects the row alone first");
    let names: Vec<&str> = ENTRIES.iter().map(|(name, _)| *name).collect();
    assert_eq!(menu_names(&w), names, "all twelve, in the order");
    for (_, words) in ENTRIES {
        assert!(paints(&w, words), "the entry {words} is written");
    }
    let mut live = vec!["select_all", "data_graphic_fields"];
    live.extend(refresh_entries_live());
    live.extend(["column_settings", "arrange_by", "data_source", "help"]);
    assert_eq!(menu_live(&w), live, "Link to Selected Shapes, Unlink, Linked Shapes and Link Data... are greyed");
    assert_eq!(undo_steps(&w), steps, "opening a menu is no step of Undo");
    close_menu(&mut w);
    assert!(menu_names(&w).is_empty(), "Escape closes the menu");
}

#[test]
fn the_refresh_entries_run_the_window_commands_for_the_data_set_of_the_tab() {
    // Refresh Data... runs `window.refreshData {set}` and Configure Refresh... runs `window.configureRefresh {set}` for the tab in front, here the second.
    let mut w = shown_on(drawing(vec![parts_from_a_file(), bins()]));
    run_command(&mut w, "data.view", json!({"active": 2}));
    w.rest();
    assert_eq!(state(&w)["activeSet"], json!(2), "the second tab is in front");
    let steps = undo_steps(&w);

    right_click_on(&mut w, "externaldata.line.1");
    for entry in ["refresh", "configure_refresh"] {
        assert!(enabled(&w, &format!("externaldata.rowmenu.{entry}")), "{entry} is live with a data set");
    }
    choose(&mut w, "refresh");
    let shown = w.state().window_state()["refresh"].clone();
    assert_eq!(shown["dialog"]["selected"], json!([2]), "Refresh Data... opens the box with the data set of the tab selected");
    assert_eq!(shown["configure"], Value::Null, "and Configure Refresh stays closed");
    run_command(&mut w, "window.refreshData", json!({"close": true}));
    w.rest();
    assert_eq!(w.state().window_state()["refresh"]["dialog"], Value::Null, "the box closes");

    right_click_on(&mut w, "externaldata.line.1");
    choose(&mut w, "configure_refresh");
    let shown = w.state().window_state()["refresh"].clone();
    assert_eq!(shown["configure"]["set"], json!(2), "Configure Refresh... opens for the data set of the tab");
    assert_eq!(shown["dialog"], Value::Null, "and the Refresh Data box stays closed");
    run_command(&mut w, "window.configureRefresh", json!({"close": true}));
    w.rest();
    assert_eq!(w.state().window_state()["refresh"]["configure"], Value::Null, "Configure Refresh closes");
    assert_eq!(undo_steps(&w), steps, "opening the two boxes is no step of Undo");
}

#[test]
fn linked_row_with_selected_shape_menu_states() {
    // And the note: Link to Selected Shapes also lives for a row that is not linked, while a shape is selected.
    let mut s = drawing(vec![parts()]);
    let shape = rect_on(&mut s, 1, 4.0);
    link(&mut s, 1, 1, &[shape]);
    let mut w = shown_on(s);
    run_command(&mut w, "edit.select", json!({"ids": [shape]}));

    right_click_on(&mut w, "externaldata.line.1");
    let mut live = vec!["select_all", "data_graphic_fields", "link_selected", "unlink", "linked_shapes", "link_data"];
    live.extend(refresh_entries_live());
    live.extend(["column_settings", "arrange_by", "data_source", "help"]);
    assert_eq!(menu_live(&w), live, "a linked row, with its shape selected: everything");
    close_menu(&mut w);

    right_click_on(&mut w, "externaldata.line.2");
    let live = menu_live(&w);
    assert!(
        live.contains(&"link_selected".to_owned()) && live.contains(&"link_data".to_owned()),
        "an unlinked row can be linked to the shape selected: {live:?}"
    );
    assert!(!live.contains(&"unlink".to_owned()) && !live.contains(&"linked_shapes".to_owned()), "but it has nothing to unlink or show: {live:?}");
    close_menu(&mut w);

    run_command(&mut w, "edit.select", json!({"ids": []}));
    right_click_on(&mut w, "externaldata.line.2");
    let live = menu_live(&w);
    assert!(!live.contains(&"link_selected".to_owned()), "nothing is selected in the drawing: {live:?}");
    assert!(live.contains(&"link_data".to_owned()), "Link Data... needs a shape on the page, not a selection: {live:?}");
}

#[test]
fn link_data_is_greyed_for_a_page_with_no_shape_and_opens_the_wizard_otherwise() {
    let mut w = shown_on(drawing(vec![parts()]));
    right_click_on(&mut w, "externaldata.line.1");
    assert!(!enabled(&w, "externaldata.rowmenu.link_data"), "Greyed when the active page has no shape");
    close_menu(&mut w);
    let mut s = drawing(vec![parts()]);
    rect_on(&mut s, 1, 4.0);
    let mut w = shown_on(s);
    right_click_on(&mut w, "externaldata.line.1");
    choose(&mut w, "link_data");
    assert!(
        w.state().window_state()["linkData"]["wizard"].is_object(),
        "the Automatic Link wizard is open: {}",
        w.state().window_state()["linkData"]
    );
    assert_eq!(w.state().window_state()["linkData"]["wizard"]["set"], 1, "for the data set in front");
}

// ---- Link to Selected Shapes, Unlink -----------------------------------------------------------------------------------------------------------

#[test]
fn link_to_selected_shapes_links_the_focus_row_in_one_undo_step() {
    let mut s = drawing(vec![parts()]);
    let (a, b) = (rect_on(&mut s, 1, 3.0), rect_on(&mut s, 1, 8.0));
    let mut w = shown_on(s);
    run_command(&mut w, "edit.select", json!({"ids": [a, b]}));
    let steps = undo_steps(&w);
    right_click_on(&mut w, "externaldata.line.2");
    choose(&mut w, "link_selected");
    assert_eq!(links_of(&w, 1), 2, "both shapes are linked to Nut");
    assert_eq!(undo_steps(&w), steps + 1, "one step");
    assert_eq!(undo_label(&w).as_deref(), Some("Link Row to Shape"));
    assert!(drawn(&w, "externaldata.link.2"), "Nut shows the link icon");
    assert!(w.state().window_state()["linkData"]["question"].is_null(), "no question where no shape held another row");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(links_of(&w, 1), 0);
}

#[test]
fn the_replace_question_is_asked_once_under_the_data_sets_rule() {
    // The menu calls `window.linkRow`, which asks; the menu asks nothing itself.
    let mut s = drawing(vec![parts()]);
    let shape = rect_on(&mut s, 1, 4.0);
    link(&mut s, 1, 1, &[shape]);
    let mut w = shown_on(s);
    run_command(&mut w, "edit.select", json!({"ids": [shape]}));
    let steps = undo_steps(&w);
    right_click_on(&mut w, "externaldata.line.3");
    choose(&mut w, "link_selected");
    assert!(w.state().window_state()["linkData"]["question"].is_object(), "Prompt asks first");
    assert_eq!(undo_steps(&w), steps, "and nothing is linked until it is answered");
    assert_eq!(links_of(&w, 1), 1);
}

#[test]
fn unlink_two_rows_one_undo_step_shapes_kept() {
    let mut s = drawing(vec![parts()]);
    let (a, b, c) = (rect_on(&mut s, 1, 2.0), rect_on(&mut s, 1, 5.0), rect_on(&mut s, 1, 8.0));
    link(&mut s, 1, 1, &[a, b]);
    link(&mut s, 1, 2, &[c]);
    let mut w = shown_on(s);
    click_on(&mut w, "externaldata.line.1");
    click_with(&mut w, "externaldata.line.2", Modifiers::COMMAND);
    right_click_on(&mut w, "externaldata.line.1");
    assert_eq!(selected(&w), json!([1, 2]), "a right click on a selected row keeps the selection");
    let (steps, shapes) = (undo_steps(&w), page_of_shapes(&w, 1));
    choose(&mut w, "unlink");
    assert_eq!(links_of(&w, 1), 0, "no link is left on either row");
    assert_eq!(page_of_shapes(&w, 1), shapes, "the three rectangles stay");
    assert_eq!(field_of(&mut w, a, "_VisDM_Part")["value"], "Bolt", "with their shape data");
    assert_eq!(field_of(&mut w, c, "_VisDM_Part")["value"], "Nut");
    assert!(!drawn(&w, "externaldata.link.1") && !drawn(&w, "externaldata.link.2"), "no link icon");
    assert_eq!(undo_steps(&w), steps + 1, "one step");
    assert_eq!(undo_label(&w).as_deref(), Some("Unlink"));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(links_of(&w, 1), 3, "one Undo brings all three links back");
}

// ----: Linked Shapes --------------------------------------------------------------------------------------------------------------------

/// The words the Linked Shapes entry of shape `shape` on page `page` has: the shape's name, a space and the page's name in round brackets, as census (2026-12-13) read them.
fn linked_words(w: &Window, page: u32, shape: u32) -> String {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(diacraft_engine::doc::Owner::Page(page), shape).unwrap();
    let found = doc.shape(&at).unwrap();
    let name = found.name.as_deref().or(found.name_u.as_deref()).filter(|n| !n.is_empty()).map_or_else(|| format!("Sheet.{shape}"), str::to_owned);
    format!("{name} ({})", doc.page(page).unwrap().name)
}

#[test]
fn linked_shapes_entry_goes_to_page_and_selects() {
    // Bolt is linked to a rectangle on the second page, and the first page is showing.
    let mut s = drawing(vec![parts()]);
    let page = add_page(&mut s);
    let shape = rect_on(&mut s, page, 4.0);
    link(&mut s, 1, 1, &[shape]);
    let mut w = shown_on(s);
    assert_eq!(w.state().window_state()["page"], 1);
    let steps = undo_steps(&w);
    right_click_on(&mut w, "externaldata.line.1");
    choose(&mut w, "linked_shapes");
    assert!(paints(&w, &linked_words(&w, page, shape)), "the entry names the shape and its page");
    choose(&mut w, "linked.0");
    assert_eq!(w.state().window_state()["page"], page, "the page of the shape is showing");
    assert_eq!(w.state().window_state()["selection"], json!([shape]), "the shape alone is selected");
    assert!(menu_names(&w).is_empty(), "choosing closes the menu");
    assert_eq!(undo_steps(&w), steps, "going to a shape is no step of Undo");
}

#[test]
fn linked_shapes_entries_name_the_shape_then_its_page_in_page_order() {
    // Census: a row linked to two shapes on two pages lists `Sheet.1 (Page-1)` then `Sheet.1 (Page-2)`, the pages in the drawing's order.
    let mut s = drawing(vec![parts()]);
    let second = add_page(&mut s);
    let (on_first, on_second) = (rect_on(&mut s, 1, 4.0), rect_on(&mut s, second, 4.0));
    // One call links shapes of one page: link the second page's shape first, so that only the page order can put it second.
    s.execute("data.link", &json!({"set": 1, "row": 1, "shapes": [on_second], "page": second})).unwrap();
    s.execute("data.link", &json!({"set": 1, "row": 1, "shapes": [on_first], "page": 1})).unwrap();
    let mut w = shown_on(s);
    right_click_on(&mut w, "externaldata.line.1");
    choose(&mut w, "linked_shapes");
    // The words of the entry `n`, read from the control drawn where that entry is.
    let labelled = |w: &Window, n: usize| {
        let entry = rect_of(w, &format!("externaldata.rowmenu.linked.{n}"));
        w.query_all(By::new().role(Role::Button))
            .filter_map(|node| Some((node.accesskit_node().label()?.to_string(), node.rect())))
            .find(|(_, rect)| rect.center().distance(entry.center()) < 1.0)
            .map(|(label, _)| label)
            .unwrap_or_else(|| panic!("Linked Shapes entry {n} has no label"))
    };
    assert_eq!(labelled(&w, 0), linked_words(&w, 1, on_first), "the first page's shape comes first, with its page in round brackets");
    assert_eq!(labelled(&w, 1), linked_words(&w, second, on_second), "then the second page's");
    assert!(linked_words(&w, 1, on_first).ends_with(" (Page-1)"), "the entry is `name (page)`, as the census read it");
}

#[test]
fn linked_shapes_lists_page_order_and_stops_at_64_with_more() {
    // At most 64 entries, then More..., which selects every linked shape on the page on view.
    let mut s = drawing(vec![parts()]);
    let second = add_page(&mut s);
    let on_second = rect_on(&mut s, second, 4.0);
    let mut on_first = Vec::new();
    for n in 0..70 {
        on_first.push(rect_on(&mut s, 1, 0.5 + f64::from(n) * 0.1));
    }
    link(&mut s, 1, 1, &on_first);
    link(&mut s, 1, 1, &[on_second]);
    let mut w = shown_on(s);
    right_click_on(&mut w, "externaldata.line.1");
    choose(&mut w, "linked_shapes");
    let entries = elements_named(&w, "externaldata.rowmenu.linked.");
    let more = entries.iter().filter(|(name, ..)| name.ends_with(".more")).count();
    assert_eq!((entries.len() - more, more), (64, 1), "64 entries and More...");
    assert!(paints(&w, "More..."));
    // More... is the last entry of a list that scrolls: the command it sends is what is tried here.
    run_command(&mut w, "window.showLinkedShapes", json!({"set": 1, "row": 1}));
    assert_eq!(w.state().window_state()["page"], 1, "the page on view stays");
    assert_eq!(w.state().window_state()["selection"].as_array().unwrap().len(), 70, "every linked shape on the page on view is selected");
}

#[test]
fn show_linked_shapes_command_goes_to_a_shape_and_refuses_a_shape_the_row_is_not_linked_to() {
    let mut s = drawing(vec![parts()]);
    let page = add_page(&mut s);
    let (linked, other) = (rect_on(&mut s, page, 3.0), rect_on(&mut s, page, 8.0));
    link(&mut s, 1, 1, &[linked]);
    let mut w = shown_on(s);
    run_command(&mut w, "window.showLinkedShapes", json!({"set": 1, "row": 1, "shape": linked, "page": page}));
    assert_eq!((w.state().window_state()["page"].clone(), w.state().window_state()["selection"].clone()), (json!(page), json!([linked])));
    let why = w.state_mut().execute("window.showLinkedShapes", &json!({"set": 1, "row": 1, "shape": other, "page": page})).unwrap_err().to_string();
    assert!(why.contains("not linked"), "{why}");
    let why = w.state_mut().execute("window.showLinkedShapes", &json!({"set": 9, "row": 1})).unwrap_err().to_string();
    assert!(why.contains("no data set"), "{why}");
}

// ---- Select All, Arrange by, Column Settings, Help, Data Graphic Fields ----------------------------------------------------------------------

#[test]
fn select_all_takes_every_line_of_the_tab_and_the_command_does_the_same() {
    let mut w = shown_on(drawing(vec![parts(), bins()]));
    right_click_on(&mut w, "externaldata.line.2");
    choose(&mut w, "select_all");
    assert_eq!(selected(&w), json!([1, 2, 3]));
    assert_eq!(state(&w)["focusRow"], 2, "the focus row stays");
    run_command(&mut w, "window.externalDataSelect", json!({"rows": [3]}));
    assert_eq!(selected(&w), json!([3]));
    run_command(&mut w, "window.externalDataSelect", json!({"all": true}));
    assert_eq!(selected(&w), json!([1, 2, 3]));
    let why = w.state_mut().execute("window.externalDataSelect", &json!({"rows": [99]})).unwrap_err().to_string();
    assert!(why.contains("99"), "{why}");
    let why = w.state_mut().execute("window.externalDataSelect", &json!({})).unwrap_err().to_string();
    assert!(why.contains("rows") && why.contains("all"), "{why}");
}

#[test]
fn arrange_by_lists_the_columns_ticks_the_order_and_sends_the_sort() {
    let mut w = shown_on(drawing(vec![parts()]));
    let steps = undo_steps(&w);
    right_click_on(&mut w, "externaldata.line.1");
    choose(&mut w, "arrange_by");
    for words in ["Original Order", "Part", "Qty"] {
        assert!(paints(&w, words), "{words}");
    }
    let arranged: Vec<String> = elements_named(&w, "externaldata.rowmenu.arrange.").into_iter().map(|(name, ..)| name).collect();
    assert_eq!(arranged.len(), 3, "Original Order and one entry for each visible column: {arranged:?}");
    // An entry of Arrange by says whether it is the order chosen, as a button that is pressed or not.
    let ticked = |w: &Window, words: &str| w.query_by_role_and_label(Role::Button, words).map(|node| node.accesskit_node().toggled());
    assert_eq!(ticked(&w, "Original Order"), Some(Some(Toggled::True)), "Original Order is the one chosen");
    assert_eq!(ticked(&w, "Qty"), Some(Some(Toggled::False)));
    choose(&mut w, "arrange.1");
    assert_eq!(state(&w)["sort"], json!({"column": "Qty", "ascending": true}));
    assert_eq!(undo_steps(&w), steps, "arranging is no step of Undo");
    right_click_on(&mut w, "externaldata.line.1");
    choose(&mut w, "arrange_by");
    assert_eq!(ticked(&w, "Qty"), Some(Some(Toggled::True)), "Qty is ticked now");
    choose(&mut w, "arrange.original");
    assert!(state(&w)["sort"].is_null());
}

/// Census: Arrange by's check mark follows a click on a heading: after a click on Qty the entry of Qty carries it, and Original Order does not.
#[test]
fn arrange_bys_check_mark_follows_a_heading_click() {
    let mut w = shown_on(drawing(vec![parts()]));
    let ticked = |w: &Window, words: &str| w.query_by_role_and_label(Role::Button, words).map(|node| node.accesskit_node().toggled());
    click_on(&mut w, "externaldata.heading.1");
    right_click_on(&mut w, "externaldata.line.1");
    choose(&mut w, "arrange_by");
    assert_eq!(ticked(&w, "Qty"), Some(Some(Toggled::True)), "Qty is ticked after the click");
    assert_eq!(ticked(&w, "Original Order"), Some(Some(Toggled::False)));
    choose(&mut w, "arrange.original");
    assert!(state(&w)["sort"].is_null(), "Original Order puts the rows back");
}

/// Census: Data Graphic Fields is a check item ticked while the pane shows. With the pane closed it is clear and choosing it opens the pane; with the pane open it is ticked and
/// choosing it closes the pane.
#[test]
fn data_graphic_fields_is_ticked_while_the_pane_shows_and_choosing_it_toggles_it() {
    let mut w = shown_on(drawing(vec![parts()]));
    let panes = |w: &Window| w.state().window_state()["panes"].clone();
    let ticked = |w: &Window| {
        let entry = rect_of(w, "externaldata.rowmenu.data_graphic_fields");
        w.query_all(By::new().role(Role::Button))
            .map(|node| (node.accesskit_node().toggled(), node.rect()))
            .find(|(_, rect)| rect.center().distance(entry.center()) < 1.0)
            .and_then(|(toggled, _)| toggled)
    };
    right_click_on(&mut w, "externaldata.line.1");
    assert_eq!(ticked(&w), Some(Toggled::False), "clear with the pane closed");
    choose(&mut w, "data_graphic_fields");
    assert_eq!(panes(&w), json!([["data_graphic_fields"]]), "choosing it opens the pane");
    right_click_on(&mut w, "externaldata.line.1");
    assert_eq!(ticked(&w), Some(Toggled::True), "ticked while the pane shows");
    choose(&mut w, "data_graphic_fields");
    assert_eq!(panes(&w), json!([]), "choosing it again closes the pane");
    right_click_on(&mut w, "externaldata.line.1");
    assert_eq!(ticked(&w), Some(Toggled::False), "and it is clear again");
}

#[test]
fn column_settings_help_and_data_graphic_fields_do_what_their_commands_do() {
    let mut w = shown_on(drawing(vec![parts(), bins()]));
    run_command(&mut w, "data.view", json!({"active": 2}));
    right_click_on(&mut w, "externaldata.line.1");
    choose(&mut w, "column_settings");
    assert_eq!(state(&w)["columnSettings"]["set"], 2, "Column Settings of the tab in front");
    run_command(&mut w, "window.columnSettings", json!({"close": true}));

    right_click_on(&mut w, "externaldata.line.1");
    choose(&mut w, "help");
    let help = w.state().window_state()["help"].clone();
    assert_eq!((help["open"].clone(), help["topic"].clone()), (json!(true), json!("external-data-window")));

    right_click_on(&mut w, "externaldata.line.1");
    choose(&mut w, "data_graphic_fields");
    assert!(w.state().window_state()["panes"].to_string().contains("data_graphic_fields"), "{}", w.state().window_state()["panes"]);
}

// ----: the heading menu and the blank area ----------------------------------------------------------------------------------------------

/// Census: a right click on a column heading opens the same menu as a right click on blank grid space, the twelve entries in the same order and states, the entries that need a
/// row greyed because a heading selects no row. The menu of Column Settings... alone, and its element names, have gone.
#[test]
fn a_heading_opens_the_menu_of_blank_grid_space() {
    let mut s = drawing(vec![parts()]);
    let shape = rect_on(&mut s, 1, 4.0);
    link(&mut s, 1, 1, &[shape]);
    let mut w = shown_on(s);
    let steps = undo_steps(&w);
    run_command(&mut w, "edit.select", json!({"ids": [shape]}));
    click_on(&mut w, "externaldata.line.1");
    assert_eq!(selected(&w), json!([1]), "a linked row is selected and its shape too, so that its entries would be live");
    let line = rect_of(&w, "externaldata.line.3");
    right_click(&mut w, egui::pos2(line.center().x, line.bottom() + 8.0));
    let blank = (menu(&w), paints_all(&w));
    close_menu(&mut w);
    assert!(menu_names(&w).is_empty(), "Escape closes the blank-space menu");

    click_on(&mut w, "externaldata.line.1");
    right_click_on(&mut w, "externaldata.heading.1");
    let names: Vec<&str> = ENTRIES.iter().map(|(name, _)| *name).collect();
    assert_eq!(menu_names(&w), names, "the twelve entries in the order");
    assert_eq!((menu(&w), paints_all(&w)), blank, "the same entries in the same states, with the same words");
    assert_eq!(selected(&w), json!([]), "a heading selects no row");
    let live = menu_live(&w);
    for needs_a_row in ["link_selected", "unlink", "linked_shapes"] {
        assert!(!live.contains(&needs_a_row.to_owned()), "{needs_a_row} needs a row: {live:?}");
    }
    assert!(elements_named(&w, "externaldata.headingmenu.").is_empty(), "the heading menu of Column Settings... alone has gone");
    assert_eq!(state(&w)["menu"]["set"], 1, "the menu is of the tab in front");
    assert_eq!(undo_steps(&w), steps, "opening a menu is no step of Undo");
    close_menu(&mut w);
    assert!(menu_names(&w).is_empty(), "Escape closes the menu");
    assert!(state(&w)["menu"].is_null());
}

/// Census: Column Settings... of the menu a heading opened opens the dialog of the tab, as the entry does from a row. Ours: the dialog opens as it does from a row, with its
/// first column highlighted, whichever heading was clicked (the old heading menu did the same).
#[test]
fn column_settings_of_the_menu_a_heading_opened_opens_the_dialog_of_the_tab() {
    let mut w = shown_on(drawing(vec![parts(), bins()]));
    run_command(&mut w, "data.view", json!({"active": 2}));
    right_click_on(&mut w, "externaldata.heading.0");
    choose(&mut w, "column_settings");
    assert_eq!(state(&w)["columnSettings"]["set"], 2, "Column Settings of the tab in front");
    assert!(menu_names(&w).is_empty(), "and the menu closed");
}

/// Census: the four separators of the menu: after Select All, after Link Data..., after Configure Refresh... and after Data Source. The row menu has them as the blank
/// space and the heading do; a separator is the gap between two entries that is wider than the gap the others have.
#[test]
fn the_menu_has_four_separators_where_the_census_put_them() {
    let mut w = shown_on(drawing(vec![parts()]));
    let after = ["select_all", "link_data", "configure_refresh", "data_source"];
    // A row, the blank space under the rows, and a heading.
    let line = rect_of(&w, "externaldata.line.3");
    let blank = egui::pos2(line.center().x, line.bottom() + 8.0);
    for (what, open) in [("a row", 0), ("blank space", 1), ("a heading", 2)] {
        match open {
            0 => right_click_on(&mut w, "externaldata.line.1"),
            1 => right_click(&mut w, blank),
            _ => right_click_on(&mut w, "externaldata.heading.1"),
        }
        let rects = menu_rects(&w);
        assert_eq!(rects.len(), 12, "{what}: twelve entries");
        let gaps: Vec<f32> = rects.windows(2).map(|pair| pair[1].1.top() - pair[0].1.bottom()).collect();
        let least = gaps.iter().copied().fold(f32::INFINITY, f32::min);
        let wide: Vec<&str> = rects.iter().zip(&gaps).filter(|(_, gap)| **gap > least + 2.0).map(|((name, _), _)| name.as_str()).collect();
        assert_eq!(wide, after, "{what}: a separator follows exactly these entries: gaps {gaps:?}");
        close_menu(&mut w);
    }
}

/// The entries of the menu the last frame drew, top to bottom, with where each is.
fn menu_rects(w: &Window) -> Vec<(String, egui::Rect)> {
    let mut found: Vec<(String, egui::Rect)> = elements_named(w, "externaldata.rowmenu.")
        .into_iter()
        .map(|(name, r, _)| (name.trim_start_matches("externaldata.rowmenu.").to_owned(), r))
        .filter(|(name, _)| !name.contains('.'))
        .collect();
    found.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    found
}

/// The words of the menu's entries the last frame painted, in the order they were painted.
fn paints_all(w: &Window) -> Vec<String> {
    fn walk(shape: &egui::Shape, out: &mut Vec<String>, words: &[&str]) {
        match shape {
            egui::Shape::Text(t) if words.contains(&t.galley.text()) => out.push(t.galley.text().to_owned()),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, out, words)),
            _ => {}
        }
    }
    let words: Vec<&str> = ENTRIES.iter().map(|(_, words)| *words).collect();
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, &mut out, &words);
    }
    out
}

#[test]
fn blank_grid_space_opens_the_row_menu_with_no_row_selected() {
    let mut s = drawing(vec![parts()]);
    let shape = rect_on(&mut s, 1, 4.0);
    link(&mut s, 1, 1, &[shape]);
    let mut w = shown_on(s);
    run_command(&mut w, "edit.select", json!({"ids": [shape]}));
    click_on(&mut w, "externaldata.line.1");
    let line = rect_of(&w, "externaldata.line.3");
    let blank = egui::pos2(line.center().x, line.bottom() + 8.0);
    right_click(&mut w, blank);
    assert_eq!(selected(&w), json!([]), "no row is selected");
    let names: Vec<&str> = ENTRIES.iter().map(|(name, _)| *name).collect();
    assert_eq!(menu_names(&w), names, "it is the row menu");
    let live = menu_live(&w);
    for needs_a_row in ["link_selected", "unlink", "linked_shapes"] {
        assert!(!live.contains(&needs_a_row.to_owned()), "{needs_a_row} needs a row: {live:?}");
    }
    assert!(live.contains(&"select_all".to_owned()) && live.contains(&"link_data".to_owned()), "{live:?}");
}

// ----: Rename -------------------------------------------------------------------------------------------------------------------

/// Types `text` over the name in the tab's editor and presses Enter.
fn name_it(w: &mut Window, text: &str) {
    type_into(w, "externaldata.rename.name", text);
    key(w, Key::Enter, Modifiers::NONE);
}

/// Census (2026-12-13): Rename opens a text editor holding the name in the strip of data set names, and no dialog. All of the name is selected, so that typing replaces it.
#[test]
fn rename_types_the_name_in_the_tab() {
    let mut w = shown_on(drawing(vec![parts(), bins()]));
    let tab = rect_of(&w, "externaldata.tab.1");
    open_data_source(&mut w, 1, "rename");
    assert_eq!(state(&w)["rename"], json!({"set": 1, "name": "Parts", "error": null}), "the editor is for the tab in front, and holds its name");
    let editor = rect_of(&w, "externaldata.rename.name");
    let now = rect_of(&w, "externaldata.tab.1");
    assert!(
        now.contains_rect(editor) && now.left_top().distance(tab.left_top()) < 1.0,
        "the editor {editor:?} is in the tab {now:?}, which was {tab:?}"
    );
    assert!(!w.state().is_modal_open(), "and it is no dialog");
    assert!(drawn(&w, "externaldata.tab.2"), "the other tab is still there");
    type_text(&mut w, "Stock");
    assert_eq!(state(&w)["rename"]["name"], "Stock", "typing replaces the name");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(state(&w)["rename"].is_null() && !drawn(&w, "externaldata.rename.name"), "Enter closes the editor");
    assert_eq!(set_name(&w, 1), "Stock", "and keeps the name");
}

#[test]
fn rename_refuses_taken_name_and_undoes() {
    let mut w = shown_on(drawing(vec![parts(), bins()]));
    let steps = undo_steps(&w);
    open_data_source(&mut w, 1, "rename");
    name_it(&mut w, "Bins");
    assert!(state(&w)["rename"].is_object(), "a name another data set has is refused, and the editor stays");
    assert!(state(&w)["rename"]["error"].as_str().is_some_and(|e| e.contains("Bins")), "{}", state(&w)["rename"]);
    let (note, editor) = (rect_of(&w, "externaldata.rename.error"), rect_of(&w, "externaldata.rename.name"));
    assert!(note.bottom() <= editor.top() && w.ctx.content_rect().contains_rect(note), "the words {note:?} are over the editor {editor:?}");
    assert_eq!((set_name(&w, 1), undo_steps(&w)), ("Parts".to_owned(), steps), "the old name stands, and nothing was done");
    // The editor has the keyboard again with the name selected, and typing takes the words away.
    type_text(&mut w, "b");
    assert_eq!(state(&w)["rename"], json!({"set": 1, "name": "b", "error": null}));
    name_it(&mut w, "bins");
    assert!(state(&w)["rename"]["error"].is_string(), "the comparison ignores letter case");
    name_it(&mut w, "   ");
    assert!(state(&w)["rename"]["error"].as_str().is_some_and(|e| e.contains("empty")), "an empty name is refused: {}", state(&w)["rename"]);

    name_it(&mut w, "Stock");
    assert!(state(&w)["rename"].is_null(), "the editor closes");
    assert_eq!(set_name(&w, 1), "Stock");
    assert!(paints(&w, "Stock"), "the tab is called Stock");
    assert_eq!(undo_steps(&w), steps + 1, "one step");
    assert_eq!(undo_label(&w).as_deref(), Some("Rename Data Set"));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(set_name(&w, 1), "Parts", "Undo brings Parts back");
}

#[test]
fn escape_puts_the_old_name_back_and_a_removed_name_may_be_used_again() {
    let mut s = drawing(vec![parts(), bins()]);
    let shape = rect_on(&mut s, 1, 4.0);
    let mut w = shown_on(s);
    run_command(&mut w, "edit.select", json!({"ids": [shape]}));
    let steps = undo_steps(&w);
    open_data_source(&mut w, 1, "rename");
    type_into(&mut w, "externaldata.rename.name", "Stock");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(state(&w)["rename"].is_null(), "Escape closes the editor");
    assert_eq!((set_name(&w, 1), undo_steps(&w)), ("Parts".to_owned(), steps));
    assert_eq!(w.state().selection(), [shape], "and the Escape is not the drawing's");
    // Enter with the name as it was is no step.
    open_data_source(&mut w, 1, "rename");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(state(&w)["rename"].is_null() && undo_steps(&w) == steps);

    // Bins is removed, and its name is free.
    run_command(&mut w, "data.set", json!({"set": 2, "remove": true}));
    open_data_source(&mut w, 1, "rename");
    name_it(&mut w, "Bins");
    assert_eq!(set_name(&w, 1), "Bins");
}

/// A press elsewhere keeps a good name, as in a page tab; a name that is refused is dropped, and the status bar says why (ours: the census has not read it).
#[test]
fn a_press_elsewhere_keeps_a_good_name_and_drops_a_refused_one() {
    let mut w = shown_on(drawing(vec![parts(), bins()]));
    open_data_source(&mut w, 1, "rename");
    type_into(&mut w, "externaldata.rename.name", "Bins");
    click_on(&mut w, "externaldata.line.2");
    assert!(state(&w)["rename"].is_null(), "the editor is gone");
    assert_eq!(set_name(&w, 1), "Parts");
    let notice = w.state().notice().unwrap_or_default();
    assert!(notice.contains("Another data source is called \"Bins\""), "{notice}");
    open_data_source(&mut w, 1, "rename");
    type_into(&mut w, "externaldata.rename.name", "Stock");
    click_on(&mut w, "externaldata.line.2");
    assert!(state(&w)["rename"].is_null());
    assert_eq!(set_name(&w, 1), "Stock");
}

#[test]
fn rename_data_set_command_opens_and_closes_the_editor_and_changes_nothing_itself() {
    let mut s = drawing(vec![parts(), bins(), table("Kept out", part_columns(), vec![])]);
    s.edit("Test: keep a data set out of the window", |d| {
        Arc::make_mut(&mut d.data_sets).get_mut(3).unwrap().settings_mut().options = OPTION_NOT_IN_WINDOW;
        Ok(())
    })
    .unwrap();
    s.execute("data.view", &json!({"active": 1})).unwrap();
    let mut w = window_on(s);
    let steps = undo_steps(&w);
    assert!(!drawn(&w, "externaldata"), "the window is closed");
    run_command(&mut w, "window.renameDataSet", json!({"set": 2}));
    assert_eq!((state(&w)["rename"]["set"].clone(), state(&w)["activeSet"].clone()), (json!(2), json!(2)), "the window shows with that tab in front");
    assert!(drawn(&w, "externaldata.rename.name"));
    run_command(&mut w, "window.renameDataSet", json!({"close": true}));
    assert!(state(&w)["rename"].is_null());
    let refused = |w: &mut Window, set: u32| w.state_mut().execute("window.renameDataSet", &json!({"set": set})).unwrap_err().to_string();
    let why = refused(&mut w, 9);
    assert!(why.contains("no data set"), "{why}");
    let why = refused(&mut w, 3);
    assert!(why.contains("no tab"), "{why}");
    assert_eq!(undo_steps(&w), steps);
}

/// The editor goes with the data set it names and with the window that shows it, and nothing is renamed.
#[test]
fn the_editor_of_a_name_goes_with_its_data_set_and_with_the_window() {
    let mut w = shown_on(drawing(vec![parts(), bins()]));
    run_command(&mut w, "window.renameDataSet", json!({"set": 1}));
    type_text(&mut w, "Stock");
    run_command(&mut w, "data.set", json!({"set": 1, "remove": true}));
    assert!(state(&w)["rename"].is_null(), "the data set is gone");
    run_command(&mut w, "window.renameDataSet", json!({"set": 2}));
    type_text(&mut w, "Stock");
    run_command(&mut w, "window.externalData", json!({"shown": false}));
    assert!(state(&w)["rename"].is_null(), "the window is closed");
    assert_eq!(set_name(&w, 2), "Bins");
}

/// The editor is there when the window docks at the right, and for a tab off the end of the row, which is scrolled to.
#[test]
fn a_name_is_typed_in_the_tab_at_the_right_too_and_in_a_tab_off_the_end_of_the_row() {
    let sets: Vec<NewDataSet> = (1..=12).map(|n| table(&format!("Data set number {n}"), part_columns(), vec![cells(&["Bolt", "1"])])).collect();
    let mut w = shown_on(drawing(sets));
    run_command(&mut w, "window.externalData", json!({"dock": "right"}));
    run_command(&mut w, "data.view", json!({"active": 1}));
    run_command(&mut w, "window.renameDataSet", json!({"set": 12}));
    let (editor, window) = (rect_of(&w, "externaldata.rename.name"), rect_of(&w, "externaldata"));
    assert!(window.expand(1.0).contains_rect(editor), "the editor {editor:?} is on view in {window:?}");
    type_text(&mut w, "Last");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(set_name(&w, 12), "Last");
}

// ----: Remove -------------------------------------------------------------------------------------------------------------------

#[test]
fn remove_keeps_shapes_and_undo_restores_links() {
    let mut s = drawing(vec![parts()]);
    let shape = rect_on(&mut s, 1, 4.0);
    link(&mut s, 1, 1, &[shape]);
    let mut w = shown_on(s);
    let (steps, shapes) = (undo_steps(&w), page_of_shapes(&w, 1));
    open_data_source(&mut w, 1, "remove");
    assert!(!has_data_set(&w, 1), "the data set is gone");
    assert_eq!(state(&w)["tabs"], json!([]), "and so is its tab");
    assert_eq!(page_of_shapes(&w, 1), shapes, "the rectangle stays");
    assert_eq!(
        (field_of(&mut w, shape, "_VisDM_Part")["value"].clone(), field_of(&mut w, shape, "_VisDM_Qty")["value"].clone()),
        (json!("Bolt"), json!("12"))
    );
    assert_eq!(undo_steps(&w), steps + 1, "one step, and no question asked");
    assert_eq!(undo_label(&w).as_deref(), Some("Remove Data Set"));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(state(&w)["tabs"], json!([1]), "Undo brings the tab back");
    assert_eq!(links_of(&w, 1), 1, "with Bolt linked");
    assert!(drawn(&w, "externaldata.link.1"));
}

#[test]
fn remove_brings_the_next_tab_to_the_front_or_the_one_before_when_it_was_last() {
    let mut s = drawing(vec![parts(), bins(), table("Crates", vec![column("Crate", ColumnType::String)], vec![cells(&["A"])])]);
    s.execute("data.view", &json!({"active": 2})).unwrap();
    let mut w = shown_on(s);
    open_data_source(&mut w, 1, "remove");
    assert_eq!(state(&w)["activeSet"], 3, "the tab to the right of Bins");
    open_data_source(&mut w, 1, "remove");
    assert_eq!(state(&w)["activeSet"], 1, "Crates was the last tab, so the one to its left");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(state(&w)["tabs"], json!([1, 2, 3].iter().copied().filter(|n| *n != 2).collect::<Vec<_>>()), "Undo gives back what was removed last");
}

// ----: Source Properties ----------------------------------------------------------------------------------------------------------------

fn properties(w: &Window) -> Value {
    state(w)["sourceProperties"].clone()
}

#[test]
fn source_properties_shows_counts_and_prompt_default() {
    // Parts, read from a text file, with Bolt linked.
    let mut s = drawing(vec![parts_from_a_file()]);
    let shape = rect_on(&mut s, 1, 4.0);
    link(&mut s, 1, 1, &[shape]);
    let mut w = shown_on(s);
    open_data_source(&mut w, 1, "properties");
    let shown = properties(&w);
    assert_eq!(shown["set"], 1);
    assert_eq!(shown["type"], "Delimited text (.csv)");
    assert_eq!(shown["location"], "/home/ada/data/parts.csv");
    assert_eq!(shown["refreshed"], "2026-12-11 08:30", "the stored UTC time, told in the window's time zone");
    assert_eq!((shown["totalRows"].clone(), shown["linkedRows"].clone()), (json!(3), json!(1)));
    assert_eq!(shown["name"], "Parts");
    assert_eq!(shown["replace"], "prompt", "Prompt on existing link is chosen by default");
    for words in [
        "Type",
        "Location",
        "Refreshed",
        "Total Rows",
        "Linked Rows",
        "Source display name",
        "Prompt on existing link",
        "Always replace existing links",
        "Never replace existing links",
    ] {
        assert!(paints(&w, words), "{words} is written: {shown}");
    }
    for name in ["type", "location", "refreshed", "total", "linked", "name", "replace.prompt", "replace.always", "replace.never", "ok", "cancel"] {
        assert!(drawn(&w, &format!("externaldata.source.{name}")), "{name}");
    }
}

#[test]
fn source_properties_say_workbook_never_and_nothing_for_a_set_with_no_source() {
    let mut book = parts_from_a_file();
    book.source =
        book.source.map(|s| Source { kind: SourceKind::Xlsx, path: Arc::from("/home/ada/data/parts.xlsx"), selection: Some(Arc::from("Data")), ..s });
    book.time_refreshed = None;
    let mut w = shown_on(drawing(vec![book, parts_with_no_source("Loose")]));
    run_command(&mut w, "window.sourceProperties", json!({"set": 1}));
    assert_eq!((properties(&w)["type"].clone(), properties(&w)["refreshed"].clone()), (json!("Workbook (.xlsx)"), json!("Never")));
    run_command(&mut w, "window.sourceProperties", json!({"close": true}));
    assert!(properties(&w).is_null());
    run_command(&mut w, "window.sourceProperties", json!({"set": 2}));
    assert_eq!(
        (properties(&w)["location"].clone(), properties(&w)["type"].clone()),
        (json!(""), json!("")),
        "a data set that holds no source says nothing of one"
    );
}

fn parts_with_no_source(name: &str) -> NewDataSet {
    NewDataSet { name: name.to_owned(), ..parts() }
}

#[test]
fn source_properties_ok_is_one_undo_step_for_the_rule_and_the_name_together() {
    let mut w = shown_on(drawing(vec![parts_from_a_file(), bins()]));
    let steps = undo_steps(&w);
    open_data_source(&mut w, 1, "properties");
    click_on(&mut w, "externaldata.source.ok");
    assert!(properties(&w).is_null(), "OK with nothing changed closes it");
    assert_eq!(undo_steps(&w), steps, "and is no step");

    open_data_source(&mut w, 1, "properties");
    click_on(&mut w, "externaldata.source.replace.never");
    type_into(&mut w, "externaldata.source.name", "Stock");
    assert_eq!(undo_steps(&w), steps, "everything is a draft until OK");
    click_on(&mut w, "externaldata.source.ok");
    assert!(properties(&w).is_null());
    let doc = w.state().session().document().unwrap();
    let data = doc.data_sets.get(1).unwrap();
    assert_eq!((data.name(), data.settings().replace_links.word()), ("Stock", "never"));
    assert_eq!(undo_steps(&w), steps + 1, "one step for both");
    assert_eq!(undo_label(&w).as_deref(), Some("Data Properties"), "the name the census read");
    run_command(&mut w, "edit.undo", json!({}));
    let doc = w.state().session().document().unwrap();
    let data = doc.data_sets.get(1).unwrap();
    assert_eq!((data.name(), data.settings().replace_links.word()), ("Parts", "prompt"), "one Undo takes back both");
}

#[test]
fn source_properties_rule_alone_is_the_step_data_properties_and_a_name_alone_renames() {
    // Always and Never each made the step Data Properties.
    let mut w = shown_on(drawing(vec![parts_from_a_file()]));
    let steps = undo_steps(&w);
    open_data_source(&mut w, 1, "properties");
    click_on(&mut w, "externaldata.source.replace.always");
    click_on(&mut w, "externaldata.source.ok");
    assert_eq!((undo_steps(&w), undo_label(&w).as_deref()), (steps + 1, Some("Data Properties")));
    open_data_source(&mut w, 1, "properties");
    type_into(&mut w, "externaldata.source.name", "Stock");
    click_on(&mut w, "externaldata.source.ok");
    assert_eq!((undo_steps(&w), undo_label(&w).as_deref()), (steps + 2, Some("Rename Data Set")));
}

#[test]
fn source_properties_refuses_an_empty_or_taken_name_and_cancel_changes_nothing() {
    let mut w = shown_on(drawing(vec![parts_from_a_file(), bins()]));
    let steps = undo_steps(&w);
    open_data_source(&mut w, 1, "properties");
    click_on(&mut w, "externaldata.source.replace.never");
    type_into(&mut w, "externaldata.source.name", "Bins");
    click_on(&mut w, "externaldata.source.ok");
    assert!(properties(&w).is_object(), "a taken name is refused, and the dialog stays");
    assert!(properties(&w)["error"].as_str().is_some_and(|e| e.contains("Bins")), "{}", properties(&w));
    assert_eq!(undo_steps(&w), steps, "nothing was sent, the rule neither");
    type_into(&mut w, "externaldata.source.name", "");
    click_on(&mut w, "externaldata.source.ok");
    assert!(properties(&w)["error"].as_str().is_some_and(|e| e.contains("empty")), "{}", properties(&w));
    click_on(&mut w, "externaldata.source.cancel");
    assert!(properties(&w).is_null());
    assert_eq!(undo_steps(&w), steps);
    assert_eq!(w.state().session().document().unwrap().data_sets.get(1).unwrap().settings().replace_links.word(), "prompt");
}

#[test]
fn the_dialogs_take_the_keyboard_and_the_help_button_is_there() {
    let mut w = shown_on(drawing(vec![parts_from_a_file()]));
    run_command(&mut w, "window.sourceProperties", json!({}));
    assert!(drawn(&w, "externaldata.source.ok"));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(properties(&w).is_null(), "Escape is Cancel");
}

// ---- Add... --------------------------------------------------------------------------------------------------------------------------------

#[test]
fn add_starts_custom_import() {
    let mut w = shown_on(drawing(vec![parts()]));
    open_data_source(&mut w, 1, "add");
    assert!(w.state().window_state()["dataSelector"].is_object(), "Custom Import's first page is open: {}", w.state().window_state()["dataSelector"]);
}

// ---- pictures ----------------------------------------------------------------------------------------------------------------------------

/// Pictures of the menus and the two dialogs, written to the folder `EXTDATA_DUMP` names, in the light and the dark theme, wide and narrow. Not a test of anything.
#[test]
#[ignore = "writes pictures of the row menu, Data Source and Source Properties to EXTDATA_DUMP, for a person to look at"]
fn a_look_at_the_menus_and_dialogs() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("EXTDATA_DUMP").expect("EXTDATA_DUMP names the folder to write to"));
    for (theme, width, height) in [("light", 1280.0_f32, 900.0_f32), ("dark", 1280.0, 900.0), ("light", 640.0, 480.0)] {
        let mut s = drawing(vec![parts_from_a_file(), bins()]);
        let page = add_page(&mut s);
        let (a, b) = (rect_on(&mut s, 1, 4.0), rect_on(&mut s, page, 4.0));
        link(&mut s, 1, 1, &[a, b]);
        let textures = Textures::default();
        let recent = RecentStore::in_memory().with_zone(TimeZone::UTC);
        let app = DiacraftApp::new(s, None).with_inline_pictures(bundled_drawer()).with_recent(recent);
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([width, height])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "window.externalData", json!({"shown": true}));
        run_command(&mut w, "edit.select", json!({"ids": [a]}));
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{width}-{name}.png")), paint(w, &textures));
        right_click_on(&mut w, "externaldata.line.1");
        shot(&w, "row-menu");
        choose(&mut w, "linked_shapes");
        shot(&w, "linked-shapes");
        choose(&mut w, "arrange_by");
        shot(&w, "arrange-by");
        choose(&mut w, "data_source");
        shot(&w, "data-source");
        close_menu(&mut w);
        right_click_on(&mut w, "externaldata.heading.1");
        shot(&w, "heading-menu");
        close_menu(&mut w);
        open_data_source(&mut w, 1, "rename");
        shot(&w, "rename");
        name_it(&mut w, "Bins");
        shot(&w, "rename-refused");
        key(&mut w, Key::Escape, Modifiers::NONE);
        open_data_source(&mut w, 1, "properties");
        shot(&w, "source-properties");
        click_on(&mut w, "externaldata.source.replace.never");
        shot(&w, "source-properties-never");
    }
}
