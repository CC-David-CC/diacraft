//! The grid of the External Data window: its columns and values, the link icons, selecting rows, Arrange by and Show Linked Row
//! (vectors, and the selection). The pointer and the keys are
//! given to egui as a person's would be, and what is checked is what the window drew and what the drawing holds.
//!
//! No command imports a file yet, so the tests add the data sets to the model as an import will, in one undo step named Import Data.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::doc::data_sets::{Column, ColumnType, Key as RowKey, NewDataSet};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::accesskit::Role;
use egui::{Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2, TouchPhase, pos2, vec2};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::editing::{at, click_at, hold, key};
use crate::support::{Rest, Window, click, elements_named, fast_window, input, move_to, run_command};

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

/// Parts with `count` rows, ids 1 to `count`.
fn many_parts(count: usize) -> NewDataSet {
    let rows = (1..=count).map(|n| cells(&[&format!("Part {n}"), "1"])).collect();
    table("Parts", part_columns(), rows)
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

// ---- the window --------------------------------------------------------------------------------------------------------------------------

fn window_on(session: Session) -> Window {
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    w
}

fn show(w: &mut Window) {
    run_command(w, "window.externalData", json!({"shown": true}));
}

/// A window on `session` with the External Data window open.
fn shown_on(session: Session) -> Window {
    let mut w = window_on(session);
    show(&mut w);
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

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

fn rect_of(w: &Window, name: &str) -> egui::Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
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
    hold(w, modifiers);
    click(w, to);
    hold(w, Modifiers::NONE);
    w.rest();
}

fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        input(w, Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
    }
    w.rest();
}

fn right_click_on(w: &mut Window, name: &str) {
    let to = rect_of(w, name).center();
    right_click(w, to);
}

/// The pointer comes to rest on `at`, long enough for a tooltip (about two seconds of the test's frames).
fn rest_at(w: &mut Window, to: Pos2) {
    move_to(w, pos2(640.0, 300.0));
    for _ in 0..3 {
        w.step();
    }
    move_to(w, to);
    for _ in 0..120 {
        w.step();
    }
}

/// The numbers after `prefix` in the names of the elements drawn, in the order of their places: top to bottom, then left to right.
fn numbers(w: &Window, prefix: &str) -> Vec<u32> {
    let mut found: Vec<(f32, f32, u32)> =
        elements_named(w, prefix).into_iter().map(|(name, r, _)| (r.top(), r.left(), name.trim_start_matches(prefix).parse().unwrap())).collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    found.into_iter().map(|(_, _, n)| n).collect()
}

/// The ids of the rows whose lines the grid drew, top to bottom.
fn lines(w: &Window) -> Vec<u32> {
    numbers(w, "externaldata.line.")
}

/// The ids of the rows whose lines show the link icon.
fn linked_lines(w: &Window) -> Vec<u32> {
    numbers(w, "externaldata.link.")
}

/// The columns the grid drew a heading for, left to right, by their place among a row's values.
fn headings(w: &Window) -> Vec<u32> {
    numbers(w, "externaldata.heading.")
}

/// Every text the last frame painted inside the External Data window.
fn painted(w: &Window) -> Vec<String> {
    fn walk(shape: &egui::Shape, inside: egui::Rect, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(t) if inside.contains(t.pos) => out.push(t.galley.text().to_owned()),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, inside, out)),
            _ => {}
        }
    }
    let inside = rect_of(w, "externaldata");
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, inside, &mut out);
    }
    out
}

fn paints(w: &Window, words: &str) -> bool {
    painted(w).iter().any(|t| t == words)
}

/// Whether the last frame painted `words` whole, anywhere (a tooltip is drawn over the window). A text cut with an ellipsis does not count: its galley still holds all of
/// its words.
fn paints_whole(w: &Window, words: &str) -> bool {
    fn walk(shape: &egui::Shape, words: &str) -> bool {
        match shape {
            egui::Shape::Text(t) => t.galley.text() == words && !t.galley.elided,
            egui::Shape::Vec(shapes) => shapes.iter().any(|s| walk(s, words)),
            _ => false,
        }
    }
    w.output().shapes.iter().any(|clipped| walk(&clipped.shape, words))
}

/// Whether the line of row `row` is whole between the headings and the tabs.
fn in_view(w: &Window, row: u32) -> bool {
    let Some(line) = w.state().element(&format!("externaldata.line.{row}")).map(|e| e.rect) else { return false };
    let heading = rect_of(w, "externaldata.heading.0");
    let tab = rect_of(w, "externaldata.tab.1");
    line.top() >= heading.bottom() - 1.0 && line.bottom() <= tab.top() + 1.0
}

fn editing_text(w: &Window) -> bool {
    w.state().window_state()["editingText"] == true
}

fn has_shape(w: &Window, id: u32) -> bool {
    w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().any(|s| s.id == id)
}

// ----: the grid --------------------------------------------------------------------------------------------------------------------------

#[test]
fn hidden_column_not_in_grid() {
    let mut s = drawing(vec![parts()]);
    s.execute("data.columns", &json!({"set": 1, "column": "Qty", "visible": false})).unwrap();
    let mut w = shown_on(s);
    assert_eq!(headings(&w), [0], "one grid column, Part");
    assert!(paints(&w, "Part") && paints(&w, "Bolt"), "{:?}", painted(&w));
    assert!(!paints(&w, "Qty") && !paints(&w, "40"), "{:?}", painted(&w));
    run_command(&mut w, "data.columns", json!({"set": 1, "column": "Qty", "visible": true}));
    assert_eq!(headings(&w), [0, 1], "shown again, it is back");
    assert!(paints(&w, "Qty") && paints(&w, "40"));
}

#[test]
fn the_columns_stand_in_their_order_and_are_as_wide_as_the_drawing_says() {
    let mut w = shown_on(drawing(vec![parts()]));
    assert_eq!(headings(&w), [0, 1]);
    run_command(&mut w, "data.columns", json!({"set": 1, "column": "Qty", "order": 0, "width": 160}));
    assert_eq!(headings(&w), [1, 0], "Qty is first now");
    assert!((rect_of(&w, "externaldata.heading.1").width() - 160.0).abs() < 0.5);
    assert!((rect_of(&w, "externaldata.heading.0").width() - 100.0).abs() < 0.5);
}

#[test]
fn a_cell_is_written_by_its_columns_type_and_unit() {
    let mut length = column("Length", ColumnType::Number);
    length.unit = Some(Arc::from("CM"));
    let columns = vec![column("Name", ColumnType::String), length, column("Done", ColumnType::Boolean), column("Due", ColumnType::Date)];
    let w = shown_on(drawing(vec![table("Beams", columns, vec![cells(&["Beam", "12", "yes", "2026-03-04"])])]));
    for words in ["Beam", "12 cm", "TRUE", "3/4/2026"] {
        assert!(paints(&w, words), "{words}: {:?}", painted(&w));
    }
}

#[test]
fn a_data_set_with_no_rows_shows_its_headings_and_a_data_set_with_no_column_that_shows_no_line() {
    let w = shown_on(drawing(vec![table("Empty", part_columns(), Vec::new())]));
    assert_eq!(headings(&w), [0, 1]);
    assert!(lines(&w).is_empty());
    assert!(drawn(&w, "externaldata.tab.1"));

    let mut s = drawing(vec![parts()]);
    for column in ["Part", "Qty"] {
        s.execute("data.columns", &json!({"set": 1, "column": column, "visible": false})).unwrap();
    }
    let w = shown_on(s);
    assert!(headings(&w).is_empty() && lines(&w).is_empty(), "an empty grid under its tab");
    assert!(drawn(&w, "externaldata.tab.1"));
}

#[test]
fn only_the_lines_in_view_are_drawn() {
    let w = shown_on(drawing(vec![many_parts(16_384)]));
    let drawn_lines = lines(&w);
    assert!(!drawn_lines.is_empty() && drawn_lines.len() < 20, "{} of the 16,384 rows", drawn_lines.len());
}

#[test]
fn a_value_cut_short_is_whole_in_its_tooltip() {
    let long = "A part with a name far too long for a narrow column to hold";
    let mut s = drawing(vec![table("Parts", part_columns(), vec![cells(&[long, "1"])])]);
    s.execute("data.columns", &json!({"set": 1, "column": "Part", "width": 60})).unwrap();
    let mut w = shown_on(s);
    assert!(!paints_whole(&w, long), "cut in the grid");
    let line = rect_of(&w, "externaldata.line.1");
    rest_at(&mut w, pos2(line.left() + 50.0, line.center().y));
    assert!(paints_whole(&w, long), "whole in the tooltip");
}

#[test]
fn the_grid_scrolls_sideways_in_the_right_dock() {
    let columns: Vec<Column> = ["A", "B", "C", "D", "E"].iter().map(|n| column(n, ColumnType::String)).collect();
    let mut s = drawing(vec![table("Wide", columns, vec![cells(&["1", "2", "3", "4", "5"])])]);
    for name in ["A", "B", "C", "D", "E"] {
        s.execute("data.columns", &json!({"set": 1, "column": name, "width": 200})).unwrap();
    }
    let mut w = shown_on(s);
    run_command(&mut w, "window.externalData", json!({"dock": "right"}));
    assert!(!headings(&w).contains(&4), "the last column is off the side: {:?}", headings(&w));
    let first = rect_of(&w, "externaldata.heading.0").left();
    let over = rect_of(&w, "externaldata.line.1").left_center() + vec2(60.0, 0.0);
    for _ in 0..3 {
        move_to(&mut w, over);
    }
    for _ in 0..6 {
        input(
            &mut w,
            Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: vec2(-400.0, 0.0),
                phase: TouchPhase::Move,
                modifiers: Modifiers::NONE,
                source: MouseWheelSource::Unknown,
            },
        );
        for _ in 0..12 {
            w.step();
        }
    }
    w.rest();
    assert!(headings(&w).contains(&4), "scrolled to the last column: {:?}", headings(&w));
    assert!(w.state().element("externaldata.heading.0").is_none_or(|e| e.rect.left() < first), "and the headings moved with the lines");
}

// ----: read only ----------------------------------------------------------------------------------------------------------------------

/// A window with a rectangle selected on the page and the External Data window open.
fn with_a_shape_selected() -> (Window, u32) {
    let mut s = drawing(vec![parts()]);
    let shape = rect_on(&mut s, 1, 4.0);
    let mut w = shown_on(s);
    // The page fits in what the window leaves of the drawing area, so that a press can land on the shape.
    run_command(&mut w, "view.fitPage", json!({}));
    run_command(&mut w, "edit.select", json!({"ids": [shape]}));
    (w, shape)
}

#[test]
fn grid_is_read_only() {
    let (mut w, shape) = with_a_shape_selected();
    let before = w.state().session().document().unwrap().data_sets.clone();
    let steps = undo_steps(&w);
    click_on(&mut w, "externaldata.line.2");
    input(&mut w, Event::Text("99".to_owned()));
    w.rest();
    assert!(!editing_text(&w), "typing into the grid starts no text in the shape selected");
    key(&mut w, Key::F2, Modifiers::NONE);
    assert!(!editing_text(&w), "nor does F2");
    key(&mut w, Key::Delete, Modifiers::NONE);
    input(&mut w, Event::Cut);
    w.rest();
    assert!(has_shape(&w, shape), "Delete and Cut in the grid leave the shape");
    assert!(w.state().session().document().unwrap().data_sets == before, "the data set is as it was");
    assert_eq!(undo_steps(&w), steps, "and nothing is a step of Undo");
}

#[test]
fn escape_or_a_press_in_the_drawing_gives_the_keyboard_back() {
    let (mut w, _) = with_a_shape_selected();
    click_on(&mut w, "externaldata.line.2");
    key(&mut w, Key::Escape, Modifiers::NONE);
    input(&mut w, Event::Text("a".to_owned()));
    w.rest();
    assert!(editing_text(&w), "after Escape, typing is the shape's again");

    let (mut w, shape) = with_a_shape_selected();
    click_on(&mut w, "externaldata.line.2");
    click_at(&mut w, 4.0, 5.0);
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(!has_shape(&w, shape), "a press in the drawing, and Delete deletes the shape");
}

// ----: the link icon -------------------------------------------------------------------------------------------------------------

#[test]
fn link_icon_follows_link_and_undo() {
    let mut s = drawing(vec![parts()]);
    let shape = rect_on(&mut s, 1, 4.0);
    let mut w = shown_on(s);
    assert!(linked_lines(&w).is_empty());
    run_command(&mut w, "data.link", json!({"set": 1, "row": 2, "shapes": [shape]}));
    assert_eq!(linked_lines(&w), [2], "Nut's line shows the icon and the others none");
    let (icon, line) = (rect_of(&w, "externaldata.link.2"), rect_of(&w, "externaldata.line.2"));
    assert!(icon.left() <= line.left() + 0.5 && icon.width() < 40.0, "in a narrow column at the left: {icon:?} {line:?}");
    assert!(rect_of(&w, "externaldata.heading.0").left() >= icon.right() - 0.5, "before the data columns, with no heading");

    run_command(&mut w, "edit.undo", json!({}));
    assert!(linked_lines(&w).is_empty());
    run_command(&mut w, "edit.redo", json!({}));
    assert_eq!(linked_lines(&w), [2]);
    run_command(&mut w, "data.unlink", json!({"shapes": [shape]}));
    assert!(linked_lines(&w).is_empty(), "unlinking takes it away");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(linked_lines(&w), [2]);
    // Deleting the linked shape takes the icon away, and Undo brings it back.
    run_command(&mut w, "shape.delete", json!({"ids": [shape], "page": 1}));
    assert!(linked_lines(&w).is_empty());
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(linked_lines(&w), [2]);
}

#[test]
fn a_drawing_that_holds_links_shows_their_icons_and_says_how_many_shapes() {
    let mut s = drawing(vec![parts()]);
    let (a, b) = (rect_on(&mut s, 1, 3.0), rect_on(&mut s, 1, 7.0));
    link(&mut s, 1, 2, &[a, b]);
    link_one_more(&mut s);
    let mut w = shown_on(s);
    assert_eq!(linked_lines(&w), [1, 2]);
    let icon = rect_of(&w, "externaldata.link.2").center();
    rest_at(&mut w, icon);
    assert!(paints_whole(&w, "Linked to 2 shapes"), "{:?}", painted(&w));
    let icon = rect_of(&w, "externaldata.link.1").center();
    rest_at(&mut w, icon);
    assert!(paints_whole(&w, "Linked to 1 shape"));
}

/// A third rectangle, linked to row 1.
fn link_one_more(s: &mut Session) {
    let c = rect_on(s, 1, 9.0);
    link(s, 1, 1, &[c]);
}

// ----: selecting rows ---------------------------------------------------------------------------------------------------------------------

#[test]
fn right_click_keeps_multi_selection() {
    let mut w = shown_on(drawing(vec![parts()]));
    click_on(&mut w, "externaldata.line.1");
    assert_eq!(selected(&w), json!([1]));
    click_with(&mut w, "externaldata.line.3", Modifiers::COMMAND);
    assert_eq!(selected(&w), json!([1, 3]), "Ctrl+click adds a row");
    right_click_on(&mut w, "externaldata.line.3");
    assert_eq!(selected(&w), json!([1, 3]), "a right click on a selected row keeps the selection");
    assert_eq!(state(&w)["focusRow"], 3, "and that row is the focus row");
    // The menu a right click opens is closed first: the next right click is on the row, not on the menu.
    key(&mut w, Key::Escape, Modifiers::NONE);
    right_click_on(&mut w, "externaldata.line.2");
    assert_eq!(selected(&w), json!([2]), "on a row that is not selected, it selects it alone");
    key(&mut w, Key::Escape, Modifiers::NONE);
    click_with(&mut w, "externaldata.line.2", Modifiers::COMMAND);
    assert_eq!(selected(&w), json!([]), "Ctrl+click takes a row out");
}

#[test]
fn a_selection_is_each_tabs_own_and_shift_click_takes_a_run() {
    let mut w = shown_on(drawing(vec![parts(), bins()]));
    let steps = undo_steps(&w);
    click_on(&mut w, "externaldata.line.1");
    click_with(&mut w, "externaldata.line.3", Modifiers::SHIFT);
    assert_eq!(selected(&w), json!([1, 2, 3]), "Shift+click takes the run from the focus row");
    assert_eq!(state(&w)["focusRow"], 1);
    click_with(&mut w, "externaldata.line.2", Modifiers::COMMAND);
    assert_eq!(selected(&w), json!([1, 3]));

    click_on(&mut w, "externaldata.tab.2");
    assert_eq!(selected(&w), json!([]), "the other tab has its own");
    click_on(&mut w, "externaldata.line.2");
    assert_eq!(selected(&w), json!([2]));
    click_on(&mut w, "externaldata.tab.1");
    assert_eq!(selected(&w), json!([1, 3]), "and the first kept its own");
    assert_eq!(undo_steps(&w), steps, "selecting is no step of Undo");
}

#[test]
fn moving_the_window_keeps_the_selection_and_where_the_grid_is_scrolled_to() {
    let mut s = drawing(vec![many_parts(300)]);
    let shape = rect_on(&mut s, 1, 4.0);
    link(&mut s, 1, 150, &[shape]);
    let mut w = window_on(s);
    run_command(&mut w, "window.showLinkedRow", json!({"id": shape}));
    assert!(in_view(&w, 150));
    for place in ["right", "bottom"] {
        run_command(&mut w, "window.externalData", json!({"dock": place}));
        assert_eq!(selected(&w), json!([150]), "{place}");
        assert!(in_view(&w, 150), "{place}: still scrolled to row 150, {:?}", lines(&w));
    }
}

// ----: Show Linked Row ------------------------------------------------------------------------------------------------------------------

#[test]
fn show_linked_row_activates_tab_and_selects_row() {
    // Nut is the sixty-second row, far down the grid.
    let spares: Vec<String> = (1..=60).map(|n| format!("Spare {n}")).collect();
    let mut rows = vec![cells(&["Bolt", "12"])];
    rows.extend(spares.iter().map(|name| cells(&[name, "1"])));
    rows.extend([cells(&["Nut", "40"]), cells(&["Washer", "7"])]);
    let mut s = drawing(vec![table("Parts", part_columns(), rows), bins()]);
    let page = u32::try_from(s.execute("page.add", &json!({})).unwrap()["id"].as_u64().unwrap()).unwrap();
    let shape = rect_on(&mut s, page, 4.0);
    link(&mut s, 1, 62, &[shape]);
    s.execute("data.view", &json!({"active": 2})).unwrap();
    let mut w = window_on(s);
    run_command(&mut w, "page.select", json!({"id": page}));
    assert!(!drawn(&w, "externaldata"), "the window is hidden");
    let steps = undo_steps(&w);

    run_command(&mut w, "window.showLinkedRow", json!({"id": shape}));
    assert!(drawn(&w, "externaldata"), "it shows");
    assert_eq!(state(&w)["activeSet"], 1, "Parts is in front");
    assert_eq!(selected(&w), json!([62]), "Nut alone is selected");
    assert_eq!(state(&w)["focusRow"], 62);
    assert!(in_view(&w, 62), "and scrolled into view: {:?}", lines(&w));
    assert_eq!(undo_steps(&w), steps, "showing a row is no step of Undo");
}

#[test]
fn show_linked_row_goes_to_the_first_data_set_in_the_order_of_the_tabs() {
    let mut s = drawing(vec![parts(), bins()]);
    let shape = rect_on(&mut s, 1, 4.0);
    link(&mut s, 1, 3, &[shape]);
    link(&mut s, 2, 2, &[shape]);
    let mut w = window_on(s);
    run_command(&mut w, "window.showLinkedRow", json!({"id": shape}));
    assert_eq!((state(&w)["activeSet"].clone(), selected(&w)), (json!(1), json!([3])));
    run_command(&mut w, "data.view", json!({"order": [2, 1]}));
    run_command(&mut w, "window.showLinkedRow", json!({"id": shape}));
    assert_eq!((state(&w)["activeSet"].clone(), selected(&w)), (json!(2), json!([2])));
}

/// Census (2026-12-13): for a shape linked to a row of Parts and to one of Bins, Show Linked Row opens a list of the two data sets in the order of the tabs, both live, and choosing
/// Bins leaves Bins in front with its row alone selected.
#[test]
fn show_linked_row_lists_the_data_sets_of_a_shape_linked_to_rows_of_several() {
    let mut s = drawing(vec![parts(), bins()]);
    let (both, one) = (rect_on(&mut s, 1, 3.0), rect_on(&mut s, 1, 8.0));
    link(&mut s, 1, 2, &[both]);
    link(&mut s, 2, 1, &[both, one]);
    let mut w = window_on(s);
    run_command(&mut w, "view.fitPage", json!({}));
    // The two shapes are selected: the menu is about the one right-clicked.
    run_command(&mut w, "edit.select", json!({"ids": [both, one]}));
    let listed = |w: &Window| elements_named(w, "menu.CanvasShowLinkedRow.");
    let open = |w: &mut Window, x: f64| {
        let on_shape = at(w, x, 5.0);
        right_click(w, on_shape);
        click_on(w, "menu.CanvasData");
        click_on(w, "menu.CanvasShowLinkedRow");
    };
    open(&mut w, 3.0);
    let rows = listed(&w);
    assert_eq!(
        rows.iter().map(|(name, _, live)| (name.as_str(), *live)).collect::<Vec<_>>(),
        [("menu.CanvasShowLinkedRow.1", true), ("menu.CanvasShowLinkedRow.2", true)]
    );
    assert!(rows[0].1.top() < rows[1].1.top(), "Parts and then Bins");
    let named: Vec<f32> = ["Parts", "Bins"].iter().map(|name| w.get_by_role_and_label(Role::Button, name).rect().top()).collect();
    assert_eq!(named, [rows[0].1.top(), rows[1].1.top()], "each by its name");
    assert!(!drawn(&w, "externaldata"), "opening the list goes nowhere");
    click_on(&mut w, "menu.CanvasShowLinkedRow.2");
    assert!(!drawn(&w, "menu.CanvasData"), "the menu closes");
    assert_eq!((state(&w)["activeSet"].clone(), selected(&w)), (json!(2), json!([1])), "Bins is in front and its first row alone is selected");

    // The tabs the other way round: so is the list.
    run_command(&mut w, "data.view", json!({"order": [2, 1]}));
    open(&mut w, 3.0);
    let rows = listed(&w);
    assert!(rows[0].0.ends_with(".2") && rows[0].1.top() < rows[1].1.top(), "{rows:?}");
    key(&mut w, Key::Escape, Modifiers::NONE);
    key(&mut w, Key::Escape, Modifiers::NONE);
    key(&mut w, Key::Escape, Modifiers::NONE);

    // A shape linked to a row of one data set has the plain entry (not read in the reference).
    run_command(&mut w, "window.externalData", json!({"shown": false}));
    open(&mut w, 8.0);
    assert!(listed(&w).is_empty());
    assert!(drawn(&w, "externaldata"), "it goes there at once");
}

#[test]
fn show_linked_row_takes_the_data_set_it_is_given() {
    let mut s = drawing(vec![parts(), bins()]);
    let shape = rect_on(&mut s, 1, 4.0);
    link(&mut s, 1, 3, &[shape]);
    link(&mut s, 2, 2, &[shape]);
    let mut w = window_on(s);
    run_command(&mut w, "window.showLinkedRow", json!({"id": shape, "set": 2}));
    assert_eq!((state(&w)["activeSet"].clone(), selected(&w)), (json!(2), json!([2])));
    let why = w.state_mut().execute("window.showLinkedRow", &json!({"id": shape, "set": 9})).unwrap_err().to_string();
    assert!(why.contains("not linked to a row of data set 9"), "{why}");
}

#[test]
fn show_linked_row_is_on_the_shapes_data_menu_and_greyed_for_a_shape_that_is_not_linked() {
    let mut s = drawing(vec![parts()]);
    let linked = rect_on(&mut s, 1, 3.0);
    rect_on(&mut s, 1, 8.0);
    link(&mut s, 1, 2, &[linked]);
    let mut w = window_on(s);
    run_command(&mut w, "view.fitPage", json!({}));
    let enabled = |w: &Window| w.state().element("menu.CanvasShowLinkedRow").map(|e| e.enabled);

    let plain = at(&w, 8.0, 5.0);
    right_click(&mut w, plain);
    click_on(&mut w, "menu.CanvasData");
    assert_eq!(enabled(&w), Some(false), "a shape linked to no row");
    key(&mut w, Key::Escape, Modifiers::NONE);
    key(&mut w, Key::Escape, Modifiers::NONE);

    let on_shape = at(&w, 3.0, 5.0);
    right_click(&mut w, on_shape);
    click_on(&mut w, "menu.CanvasData");
    assert_eq!(enabled(&w), Some(true));
    click_on(&mut w, "menu.CanvasShowLinkedRow");
    assert!(drawn(&w, "externaldata"));
    assert_eq!(selected(&w), json!([2]), "Nut");
}

#[test]
fn show_linked_row_and_arrange_by_refuse_what_they_cannot_do() {
    let mut s = drawing(vec![parts()]);
    let (shape, other) = (rect_on(&mut s, 1, 3.0), rect_on(&mut s, 1, 8.0));
    let mut w = window_on(s);
    let refused = |w: &mut Window, id: &str, params: Value| w.state_mut().execute(id, &params).unwrap_err().to_string();
    let why = refused(&mut w, "window.showLinkedRow", json!({}));
    assert!(why.contains("nothing is selected"), "{why}");
    run_command(&mut w, "edit.select", json!({"ids": [shape]}));
    let why = refused(&mut w, "window.showLinkedRow", json!({}));
    assert!(why.contains("not linked"), "{why}");
    assert!(refused(&mut w, "window.showLinkedRow", json!({"id": shape})).contains("not linked"));
    assert!(!drawn(&w, "externaldata"), "a refusal shows nothing");

    run_command(&mut w, "data.link", json!({"set": 1, "row": 1, "shapes": [shape]}));
    assert_eq!(w.state().command_enabled("window.showLinkedRow"), Ok(()));
    run_command(&mut w, "edit.select", json!({"ids": [shape, other]}));
    assert!(w.state().command_enabled("window.showLinkedRow").is_err(), "two shapes selected");

    let why = refused(&mut w, "window.externalDataArrange", json!({"column": "Nope"}));
    assert!(why.contains("column"), "{why}");
    run_command(&mut w, "file.new", json!({}));
    assert!(w.state().command_enabled("window.externalDataArrange").is_err(), "a drawing with no data set");
}

// ----: Arrange by ---------------------------------------------------------------------------------------------------------------------

#[test]
fn arrange_by_qty_then_original_order_no_undo_step() {
    let mut w = shown_on(drawing(vec![parts()]));
    assert_eq!(lines(&w), [1, 2, 3]);
    assert_eq!(state(&w)["sort"], Value::Null, "Original Order to start with");
    let steps = undo_steps(&w);

    run_command(&mut w, "window.externalDataArrange", json!({"column": "Qty"}));
    assert_eq!(lines(&w), [3, 1, 2], "Washer 7, Bolt 12, Nut 40");
    assert_eq!(state(&w)["sort"], json!({"column": "Qty", "ascending": true}), "the check mark is on Qty");
    let doc = w.state().session().document().unwrap();
    assert_eq!(doc.data_sets.sort_of(1).map(|s| (&*s.column, s.ascending)), Some(("Qty", true)), "the drawing keeps it");

    run_command(&mut w, "window.externalDataArrange", json!({"column": "Qty"}));
    assert_eq!(lines(&w), [2, 1, 3], "chosen again, it turns the other way");
    run_command(&mut w, "window.externalDataArrange", json!({"column": "Part"}));
    assert_eq!(lines(&w), [1, 2, 3], "Bolt, Nut, Washer, from the start of the new column");
    run_command(&mut w, "window.externalDataArrange", json!({"column": "Qty"}));
    run_command(&mut w, "window.externalDataArrange", json!({}));
    assert_eq!(lines(&w), [1, 2, 3], "Original Order");
    assert_eq!(state(&w)["sort"], Value::Null);
    assert_eq!(undo_steps(&w), steps, "no choice is a step of Undo");
}

/// Census read 2026-12-13: a left click on a column heading arranges the rows by that column, ascending at the first click; a click on the heading of the column the rows are
/// arranged by, ascending, turns them descending, and one more turns them ascending again (ours: the reading went no further than two clicks). It is the sort Arrange by sends (`data.view`),
/// and no step of Undo.
#[test]
fn a_click_on_a_column_heading_arranges_the_rows_by_it_and_a_second_click_turns_them_round() {
    let mut w = shown_on(drawing(vec![parts()]));
    let steps = undo_steps(&w);
    assert_eq!(state(&w)["sort"], Value::Null, "Original Order to start with");
    // Part is the heading 0, Qty the heading 1.
    click_on(&mut w, "externaldata.heading.1");
    assert_eq!(lines(&w), [3, 1, 2], "Washer 7, Bolt 12, Nut 40");
    assert_eq!(state(&w)["sort"], json!({"column": "Qty", "ascending": true}));
    click_on(&mut w, "externaldata.heading.1");
    assert_eq!(lines(&w), [2, 1, 3], "a second click turns them round");
    assert_eq!(state(&w)["sort"], json!({"column": "Qty", "ascending": false}));
    click_on(&mut w, "externaldata.heading.1");
    assert_eq!(lines(&w), [3, 1, 2], "and a third turns them ascending again");
    assert_eq!(state(&w)["sort"], json!({"column": "Qty", "ascending": true}));
    click_on(&mut w, "externaldata.heading.0");
    assert_eq!(lines(&w), [1, 2, 3], "another heading arranges by its own column, ascending: Bolt, Nut, Washer");
    assert_eq!(state(&w)["sort"], json!({"column": "Part", "ascending": true}));
    let doc = w.state().session().document().unwrap();
    assert_eq!(doc.data_sets.sort_of(1).map(|s| (&*s.column, s.ascending)), Some(("Part", true)), "the drawing keeps it, as it keeps Arrange by");
    assert_eq!(undo_steps(&w), steps, "no click is a step of Undo");
}

/// Census: a heading click and Arrange by are one sort: the order a click gave is the order the command gives for the column, and the other way round.
#[test]
fn a_heading_click_and_the_arrange_command_turn_the_same_sort() {
    let mut w = shown_on(drawing(vec![parts()]));
    run_command(&mut w, "window.externalDataArrange", json!({"column": "Qty"}));
    click_on(&mut w, "externaldata.heading.1");
    assert_eq!(state(&w)["sort"], json!({"column": "Qty", "ascending": false}), "the click turned the order Arrange by gave");
    run_command(&mut w, "window.externalDataArrange", json!({"column": "Qty"}));
    assert_eq!(state(&w)["sort"], json!({"column": "Qty", "ascending": true}), "and Arrange by turns the click's order");
}

/// Census: no click fires at the end of a drag on the heading's right edge, which sets the width as it always did, and a click on the edge does not sort either.
#[test]
fn a_drag_on_a_headings_edge_sorts_nothing() {
    let mut w = shown_on(drawing(vec![parts()]));
    let edge = rect_of(&w, "externaldata.edge.0").center();
    crate::support::drag(&mut w, edge, vec2(60.0, 0.0));
    w.rest();
    assert_eq!(state(&w)["sort"], Value::Null, "a width was dragged and no sort was made");
    assert!((rect_of(&w, "externaldata.heading.0").width() - 160.0).abs() < 0.5, "the column is as wide as it was dragged");
    let edge = rect_of(&w, "externaldata.edge.0").center();
    click(&mut w, edge);
    w.rest();
    assert_eq!(state(&w)["sort"], Value::Null, "a click on the edge sorts nothing");
    // Dragged back the other way, to a narrower column.
    let edge = rect_of(&w, "externaldata.edge.0").center();
    crate::support::drag(&mut w, edge, vec2(-40.0, 0.0));
    w.rest();
    assert_eq!(state(&w)["sort"], Value::Null, "nor does a drag the other way");
}

#[test]
fn the_grid_follows_a_sort_a_script_sets_and_shift_click_runs_down_the_lines_as_they_stand() {
    let mut w = shown_on(drawing(vec![parts()]));
    run_command(&mut w, "data.view", json!({"sort": {"set": 1, "column": "Qty", "ascending": true}}));
    assert_eq!(lines(&w), [3, 1, 2]);
    // Washer, Bolt, Nut: the run from the first line to the second holds rows 3 and 1.
    click_on(&mut w, "externaldata.line.3");
    click_with(&mut w, "externaldata.line.1", Modifiers::SHIFT);
    assert_eq!(selected(&w), json!([1, 3]));
}

// ---- pictures ----------------------------------------------------------------------------------------------------------------------------------

/// Pictures of the grid, written to the folder `EXTDATA_DUMP` names: linked rows and a selection, the rows arranged, the shape's menu, the right dock, light and dark,
/// wide and narrow. Not a test of anything.
#[test]
#[ignore = "writes pictures of the External Data window's grid to EXTDATA_DUMP, for a person to look at"]
fn a_look_at_the_grid() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("EXTDATA_DUMP").expect("EXTDATA_DUMP names the folder to write to"));
    for (theme, width, height) in [("light", 1280.0_f32, 900.0_f32), ("dark", 1280.0, 900.0), ("light", 900.0, 650.0)] {
        let mut length = column("Length", ColumnType::Number);
        length.unit = Some(Arc::from("CM"));
        let mut price = column("Price", ColumnType::Currency);
        price.currency = Some(Arc::from("EUR"));
        let columns = vec![
            column("Part", ColumnType::String),
            column("Qty", ColumnType::Number),
            length,
            price,
            column("In stock", ColumnType::Boolean),
            column("Ordered", ColumnType::Date),
            column("Notes", ColumnType::String),
        ];
        let names = ["Bolt", "Nut", "Washer", "Bracket", "Hinge", "Rail", "Bearing", "Spring", "Clip", "Gasket"];
        let rows = names
            .iter()
            .enumerate()
            .map(|(n, name)| {
                let (qty, long, price) = ((n * 7 + 3).to_string(), (n * 3 + 2).to_string(), format!("{}.5", n + 1));
                let note = if n == 1 { "A very long note that does not fit in its column at all" } else { "" };
                cells(&[name, &qty, &long, &price, if n % 2 == 0 { "yes" } else { "no" }, "2026-03-04", note])
            })
            .collect();
        let mut s = drawing(vec![table("Parts", columns, rows), bins()]);
        let (a, b) = (rect_on(&mut s, 1, 3.0), rect_on(&mut s, 1, 8.0));
        link(&mut s, 1, 2, &[a]);
        link(&mut s, 1, 4, &[b]);
        let textures = Textures::default();
        let app = DiacraftApp::new(s, None).with_inline_pictures(bundled_drawer());
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([width, height])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "window.tab", json!({"tab": "Data"}));
        show(&mut w);
        run_command(&mut w, "view.fitPage", json!({}));
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{width}-{name}.png")), paint(w, &textures));
        click_on(&mut w, "externaldata.line.2");
        click_with(&mut w, "externaldata.line.4", Modifiers::SHIFT);
        shot(&w, "grid-linked-and-selected");
        let icon = rect_of(&w, "externaldata.link.2").center();
        rest_at(&mut w, icon);
        shot(&w, "grid-link-tip");
        // A click on the heading of Qty arranges the rows by it, and a second turns them round (census).
        click_on(&mut w, "externaldata.heading.1");
        shot(&w, "grid-arranged-ascending");
        click_on(&mut w, "externaldata.heading.1");
        shot(&w, "grid-arranged-descending");
        let on_shape = at(&w, 3.0, 5.0);
        right_click(&mut w, on_shape);
        click_on(&mut w, "menu.CanvasData");
        shot(&w, "shape-data-menu");
        key(&mut w, Key::Escape, Modifiers::NONE);
        key(&mut w, Key::Escape, Modifiers::NONE);
        // The shape linked to a row of Bins too lists both data sets (census).
        run_command(&mut w, "data.link", json!({"set": 2, "row": 1, "shapes": [a]}));
        right_click(&mut w, on_shape);
        click_on(&mut w, "menu.CanvasData");
        click_on(&mut w, "menu.CanvasShowLinkedRow");
        shot(&w, "shape-linked-row-list");
        key(&mut w, Key::Escape, Modifiers::NONE);
        key(&mut w, Key::Escape, Modifiers::NONE);
        run_command(&mut w, "window.externalData", json!({"dock": "right"}));
        run_command(&mut w, "window.showLinkedRow", json!({"id": b}));
        shot(&w, "right-show-linked-row");
    }
}
