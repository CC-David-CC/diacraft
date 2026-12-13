//! Dragging rows out of the External Data window, onto a shape and onto the page (the replace
//! choices; vectors). The pointer and the keys are given to
//! egui as a person's would be, and what is checked is what the drawing holds, what the window drew and what its state says.
//!
//! The data sets are added to the model as an import makes them, in one undo step named Import Data.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::doc::data_sets::{Column, ColumnType, Key as RowKey, NewDataSet};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers, Pos2};
use serde_json::{Value, json};

use crate::editing::{at, frame_of, hold, key, shape_ids};
use crate::support::{Rest, Window, button, click, fast_window, move_to, run_command};

const SIZE: [f32; 2] = [1400.0, 1000.0];

// ---- the drawing -------------------------------------------------------------------------------------------------------------------------

fn cells(texts: &[&str]) -> Vec<Option<Box<str>>> {
    texts.iter().map(|t| (!t.is_empty()).then(|| Box::from(*t))).collect()
}

/// The spec's test data set: Parts, the text column Part and the number column Qty, and three rows (ids 1 to 3): Bolt, Nut and Washer.
fn parts_session() -> (Session, u32) {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let new = NewDataSet {
        name: "Parts".to_owned(),
        source: None,
        columns: vec![Column::new("Part", "_VisDM_Part").of_type(ColumnType::String), Column::new("Qty", "_VisDM_Qty").of_type(ColumnType::Number)],
        rows: vec![cells(&["Bolt", "12"]), cells(&["Nut", "40"]), cells(&["Washer", "7"])],
        key: RowKey::RowOrder,
        time_refreshed: None,
    };
    let set = s.edit("Import Data", |d| Ok(Arc::make_mut(&mut d.data_sets).add(new).unwrap())).unwrap();
    (s, set)
}

/// A window on `session` at 100% with the External Data window open at the bottom.
fn window_of(session: Session) -> Window {
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), SIZE);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    run_command(&mut w, "window.externalData", json!({"shown": true}));
    w
}

fn parts_window() -> (Window, u32) {
    let (s, set) = parts_session();
    (window_of(s), set)
}

/// A rectangle with its middle at (`x`, `y`), and its `ID`.
fn shape_on(w: &mut Window, x: f64, y: f64) -> u32 {
    let before = shape_ids(w);
    run_command(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": y}));
    *shape_ids(w).iter().find(|id| !before.contains(id)).unwrap()
}

/// The Process master selected in the Shapes window.
fn select_process(w: &mut Window) {
    assert!(w.state_mut().show_stencil("flowchart"));
    w.rest();
    let tile = rect_of(w, "shapes.tile.Process").center();
    click(w, tile);
    w.rest();
}

fn link(w: &mut Window, set: u32, row: u32, shapes: &[u32]) {
    run_command(w, "data.link", json!({"set": set, "row": row, "shapes": shapes}));
}

fn rule(w: &mut Window, set: u32, replace_links: &str) {
    run_command(w, "data.set", json!({"set": set, "replace_links": replace_links}));
}

/// The shapes linked to row `row` of the set, as `data.rows` lists them.
fn linked_to(w: &mut Window, set: u32, row: u32) -> Vec<u32> {
    let rows = w.state_mut().execute("data.rows", &json!({"set": set})).unwrap();
    let found = rows["rows"].as_array().unwrap().iter().find(|r| r["id"] == row).unwrap().clone();
    found["shapes"].as_array().unwrap().iter().map(|x| u32::try_from(x["shape"].as_u64().unwrap()).unwrap()).collect()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn next_undo(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

/// The names of the masters of `ids`, as the drawing holds them.
fn master_names(w: &Window, ids: &[u32]) -> Vec<String> {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap();
    ids.iter()
        .map(|id| {
            let shape = page.shapes.iter().find(|s| s.id == *id).unwrap();
            shape.master.and_then(|m| doc.master(m)).and_then(|m| m.name.as_deref().map(str::to_owned)).unwrap_or_default()
        })
        .collect()
}

/// The shapes of the first page that show a data graphic of the drawing's own, and its name.
fn graphic_names(w: &mut Window) -> Vec<(u32, String)> {
    let listed = w.state_mut().execute("data_graphic.list", &json!({"page": 1})).unwrap();
    let shapes = listed["shapes"].as_array().unwrap();
    shapes.iter().map(|h| (u32::try_from(h["shape"].as_u64().unwrap()).unwrap(), h["definition"].as_str().unwrap().to_owned())).collect()
}

// ---- the window --------------------------------------------------------------------------------------------------------------------------

fn state(w: &Window) -> Value {
    w.state().window_state()["externalData"].clone()
}

/// What the state says of the drag in hand: `null` when none.
fn dragging(w: &Window) -> Value {
    state(w)["drag"].clone()
}

fn question(w: &Window) -> Value {
    w.state().window_state()["linkData"]["question"].clone()
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

fn rect_of(w: &Window, name: &str) -> egui::Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// The middle of the line of row `row`.
fn line(w: &Window, row: u32) -> Pos2 {
    rect_of(w, &format!("externaldata.line.{row}")).center()
}

fn click_on(w: &mut Window, name: &str) {
    let to = rect_of(w, name).center();
    click(w, to);
    w.rest();
}

/// A click on the line of row `row` with the keys `modifiers` held.
fn click_row(w: &mut Window, row: u32, modifiers: Modifiers) {
    let to = line(w, row);
    for _ in 0..3 {
        move_to(w, to);
    }
    hold(w, modifiers);
    click(w, to);
    hold(w, Modifiers::NONE);
    w.rest();
}

/// Rows 1 to 3 selected, the first by a click and the rest by Shift+click.
fn select_all_rows(w: &mut Window) {
    click_row(w, 1, Modifiers::NONE);
    click_row(w, 3, Modifiers::SHIFT);
    assert_eq!(state(w)["selectedRows"], json!([1, 2, 3]));
}

/// Presses on `from` and moves to `to` with the button held down: the drag is on, and not let go.
fn hold_to(w: &mut Window, from: Pos2, to: Pos2) {
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    for step in 1..=5 {
        move_to(w, from + (to - from) * (step as f32 / 5.0));
    }
    // Not `rest`: a window that is being dragged in is given frames, and the test looks at it while the button is down.
    w.step();
}

fn let_go(w: &mut Window, to: Pos2) {
    button(w, to, false);
    w.rest();
}

/// A drag of the line of row `row` to `to`, let go there.
fn drag_row(w: &mut Window, row: u32, to: Pos2) {
    let from = line(w, row);
    hold_to(w, from, to);
    let_go(w, to);
}

// ---- onto a shape ------------------------------------------------------------------------------------------------------------------------

/// A row dragged onto a shape is linked to it, in one undo step called Link Row to Shape. Its line shows the link icon and the other lines none, and
/// Undo takes the icon away.
#[test]
fn a_row_dragged_onto_a_shape_links_it_in_one_step() {
    let (mut w, set) = parts_window();
    let a = shape_on(&mut w, 4.0, 5.0);
    let steps = undo_steps(&w);
    assert!(!drawn(&w, "externaldata.link.2"), "no row is linked yet");
    let target = at(&w, 4.0, 5.0);
    drag_row(&mut w, 2, target);
    assert_eq!(linked_to(&mut w, set, 2), [a]);
    assert!(linked_to(&mut w, set, 1).is_empty() && linked_to(&mut w, set, 3).is_empty());
    assert_eq!(undo_steps(&w), steps + 1, "one step");
    assert_eq!(next_undo(&w).as_deref(), Some("Link Row to Shape"));
    assert_eq!(dragging(&w), Value::Null, "the drag is over");
    assert_eq!(state(&w)["selectedRows"], json!([2]), "a drag that began on a row that was not selected took that row alone");
    assert_eq!(w.state().ui_panics(), 0);
}

/// After a drop on a shape the dropped row's line shows the link icon and the others none; Undo leaves no icon on any line.
#[test]
fn link_icon_after_drop_on_shape() {
    let (mut w, _) = parts_window();
    shape_on(&mut w, 4.0, 5.0);
    let target = at(&w, 4.0, 5.0);
    drag_row(&mut w, 2, target);
    assert!(drawn(&w, "externaldata.link.2"), "Nut's line shows the link icon");
    assert!(!drawn(&w, "externaldata.link.1") && !drawn(&w, "externaldata.link.3"), "the others show none");
    run_command(&mut w, "edit.undo", json!({}));
    assert!((1..=3).all(|row| !drawn(&w, &format!("externaldata.link.{row}"))), "Undo: no icon on any line");
}

/// Deleting the shape a row was dragged onto takes the row's link icon away, and Undo of the delete brings it back.
#[test]
fn deleting_the_shape_a_row_was_dragged_onto_takes_the_icon_away_and_undo_brings_it_back() {
    let (mut w, _) = parts_window();
    let a = shape_on(&mut w, 4.0, 5.0);
    let target = at(&w, 4.0, 5.0);
    drag_row(&mut w, 2, target);
    assert!(drawn(&w, "externaldata.link.2"));
    run_command(&mut w, "shape.delete", json!({"ids": [a], "page": 1}));
    assert!(!drawn(&w, "externaldata.link.2"), "the shape is gone, and its link with it");
    run_command(&mut w, "edit.undo", json!({}));
    assert!(drawn(&w, "externaldata.link.2"), "Undo brings the shape and the icon back");
}

/// With Never replace existing links, a row dropped on a shape that holds another row leaves the old link, says so in the status bar and makes no step.
#[test]
fn never_replace_keeps_old_link_no_step() {
    let (mut w, set) = parts_window();
    let a = shape_on(&mut w, 4.0, 5.0);
    link(&mut w, set, 1, &[a]);
    rule(&mut w, set, "never");
    let steps = undo_steps(&w);
    let target = at(&w, 4.0, 5.0);
    drag_row(&mut w, 2, target);
    assert_eq!(linked_to(&mut w, set, 1), [a], "the rectangle is still linked to Bolt");
    assert!(linked_to(&mut w, set, 2).is_empty());
    assert_eq!(undo_steps(&w), steps, "no step");
    assert!(w.state().notice().is_some_and(|n| n.contains("never replaces")), "{:?}", w.state().notice());
    assert_eq!(question(&w), Value::Null, "Never asks nothing");
    assert!(drawn(&w, "externaldata.link.1") && !drawn(&w, "externaldata.link.2"));
}

/// With Always replace existing links, the dropped row takes the shape and the old row is unlinked, in one step, and nothing is asked.
#[test]
fn always_replace_links_new_row() {
    let (mut w, set) = parts_window();
    let a = shape_on(&mut w, 4.0, 5.0);
    link(&mut w, set, 1, &[a]);
    rule(&mut w, set, "always");
    let steps = undo_steps(&w);
    let target = at(&w, 4.0, 5.0);
    drag_row(&mut w, 2, target);
    assert_eq!(linked_to(&mut w, set, 2), [a], "the rectangle is linked to Nut");
    assert!(linked_to(&mut w, set, 1).is_empty(), "Bolt is unlinked");
    assert_eq!(undo_steps(&w), steps + 1, "one step");
    assert_eq!(next_undo(&w).as_deref(), Some("Link Row to Shape"));
    assert_eq!(question(&w), Value::Null, "Always asks nothing");
    assert!(!drawn(&w, "externaldata.link.1") && drawn(&w, "externaldata.link.2"), "Bolt's line has no icon any more");
}

/// With Prompt on existing link, the drop asks the one question of `window.linkRow`; No changes nothing and Yes links the dropped row in one step.
#[test]
fn prompt_asks_once_no_keeps_the_link_and_yes_takes_it() {
    let (mut w, set) = parts_window();
    let a = shape_on(&mut w, 4.0, 5.0);
    link(&mut w, set, 1, &[a]);
    let steps = undo_steps(&w);
    let target = at(&w, 4.0, 5.0);
    drag_row(&mut w, 2, target);
    assert_eq!(question(&w)["row"], 2, "the question names the dropped row");
    assert_eq!(question(&w)["shapes"], json!([a]));
    assert_eq!(undo_steps(&w), steps, "nothing is linked until it is answered");
    click_on(&mut w, "link_replace.cancel");
    assert_eq!(question(&w), Value::Null);
    assert_eq!(linked_to(&mut w, set, 1), [a], "No keeps the old link");
    assert_eq!(undo_steps(&w), steps, "and makes no step");

    let target = at(&w, 4.0, 5.0);
    drag_row(&mut w, 2, target);
    click_on(&mut w, "link_replace.replace");
    assert_eq!(question(&w), Value::Null, "no second question");
    assert_eq!(linked_to(&mut w, set, 2), [a]);
    assert!(linked_to(&mut w, set, 1).is_empty());
    assert_eq!(undo_steps(&w), steps + 1, "one step");
    assert_eq!(next_undo(&w).as_deref(), Some("Link Row to Shape"));
}

/// A shape that holds no other row of the set is linked at once, with no question, under any rule.
#[test]
fn a_shape_with_no_row_is_linked_at_once_under_every_rule() {
    for rule_name in ["never", "always", "prompt"] {
        let (mut w, set) = parts_window();
        let a = shape_on(&mut w, 4.0, 5.0);
        rule(&mut w, set, rule_name);
        let target = at(&w, 4.0, 5.0);
        drag_row(&mut w, 3, target);
        assert_eq!(question(&w), Value::Null, "{rule_name}");
        assert_eq!(linked_to(&mut w, set, 3), [a], "{rule_name}");
    }
}

/// Several rows dropped on one shape link the first of them, as the lines show them.
#[test]
fn several_rows_on_one_shape_link_the_first() {
    let (mut w, set) = parts_window();
    let a = shape_on(&mut w, 4.0, 5.0);
    select_all_rows(&mut w);
    let target = at(&w, 4.0, 5.0);
    drag_row(&mut w, 3, target);
    assert_eq!(linked_to(&mut w, set, 1), [a], "Bolt, the first line");
    assert!(linked_to(&mut w, set, 2).is_empty() && linked_to(&mut w, set, 3).is_empty());
}

// ---- onto the page -----------------------------------------------------------------------------------------------------------------------

/// Process selected in the Shapes window and Bolt, Nut and Washer dragged onto blank page space at (2 in, 6 in) make three Process shapes, the
/// first centred there and each of the next a quarter of an inch to the right of the one before and as far below it (the direction as census read it), each linked to
/// its row, all three lines showing the link icon, in one undo step called Drop Many Linked Shapes; the new shapes are selected.
#[test]
fn three_rows_on_blank_space_make_three_linked_shapes() {
    let (mut w, set) = parts_window();
    select_process(&mut w);
    select_all_rows(&mut w);
    let steps = undo_steps(&w);
    let target = at(&w, 2.0, 6.0);
    drag_row(&mut w, 2, target);
    let made = shape_ids(&w);
    assert_eq!(made.len(), 3, "three shapes");
    assert_eq!(master_names(&w, &made), ["Process", "Process", "Process"], "of the master selected in the Shapes window");
    for (row, shape) in (1..=3).zip(&made) {
        assert_eq!(linked_to(&mut w, set, row), [*shape], "row {row} is linked to its shape");
        assert!(drawn(&w, &format!("externaldata.link.{row}")), "row {row} shows the link icon");
    }
    let centre = |id: u32| {
        let (x, y, width, height) = frame_of(&w, id);
        (x + width / 2.0, y + height / 2.0)
    };
    let (x, y) = centre(made[0]);
    assert!((x - 2.0).abs() < 0.02 && (y - 6.0).abs() < 0.02, "the first is centred where the rows were let go: ({x}, {y})");
    for (n, id) in made.iter().enumerate().skip(1) {
        let (across, down) = centre(*id);
        let along = n as f64 * 0.25;
        assert!((across - x - along).abs() < 0.02 && (y - down - along).abs() < 0.02, "shape {n} is down and right of the first: ({across}, {down})");
    }
    assert_eq!(undo_steps(&w), steps + 1, "one step");
    assert_eq!(next_undo(&w).as_deref(), Some("Drop Many Linked Shapes"));
    assert_eq!(w.state().selection(), made.as_slice(), "the shapes made are selected");
    run_command(&mut w, "edit.undo", json!({}));
    assert!(shape_ids(&w).is_empty(), "Undo takes all three");
    assert!((1..=3).all(|row| !drawn(&w, &format!("externaldata.link.{row}"))));
}

/// With no master selected in the Shapes window the rows make rectangles.
#[test]
fn with_no_master_selected_rows_make_rectangles() {
    let (mut w, set) = parts_window();
    let target = at(&w, 2.0, 6.0);
    drag_row(&mut w, 1, target);
    let made = shape_ids(&w);
    assert_eq!(master_names(&w, &made), ["Rectangle"]);
    assert_eq!(linked_to(&mut w, set, 1), made);
    assert_eq!(next_undo(&w).as_deref(), Some("Drop On Page"), "the name the census read for one row");
    run_command(&mut w, "edit.undo", json!({}));
    assert!(shape_ids(&w).is_empty(), "one Undo empties the page");
}

/// As census read it and the owner ruled ((a)): one row dropped on blank page space makes one linked shape with the data graphic of its data set, and the drop is one
/// step of Undo with it.
#[test]
fn a_page_drop_shows_the_data_graphic_of_the_data_set() {
    let (mut w, set) = parts_window();
    select_process(&mut w);
    let target = at(&w, 2.0, 6.0);
    drag_row(&mut w, 1, target);
    let made = shape_ids(&w);
    assert_eq!(made.len(), 1);
    assert_eq!(master_names(&w, &made), ["Process"]);
    assert_eq!(linked_to(&mut w, set, 1), made);
    assert_eq!(graphic_names(&mut w), [(made[0], "Data - Parts".to_owned())]);
    run_command(&mut w, "edit.undo", json!({}));
    assert!(shape_ids(&w).is_empty() && graphic_names(&mut w).is_empty());

    // With Apply after Linking Data off the shape is made without one.
    run_command(&mut w, "data_graphic.after_link", json!({"on": false}));
    let target = at(&w, 2.0, 6.0);
    drag_row(&mut w, 1, target);
    assert_eq!((shape_ids(&w).len(), graphic_names(&mut w)), (1, vec![]));
}

/// A drag that starts on a selected row carries every selected row; one that starts on a row that is not selected takes that row alone.
#[test]
fn a_drag_carries_the_selected_rows_and_a_row_that_is_not_selected_goes_alone() {
    let (mut w, _) = parts_window();
    click_row(&mut w, 1, Modifiers::NONE);
    click_row(&mut w, 3, Modifiers::COMMAND);
    assert_eq!(state(&w)["selectedRows"], json!([1, 3]));
    let from = line(&w, 3);
    let away = at(&w, 2.0, 6.0);
    hold_to(&mut w, from, away);
    assert_eq!(dragging(&w)["rows"], json!([1, 3]), "both selected rows, as the lines show them");
    let_go(&mut w, away);
    assert_eq!(shape_ids(&w).len(), 2, "one shape for each row carried");

    let from = line(&w, 2);
    let away = at(&w, 8.0, 6.0);
    hold_to(&mut w, from, away);
    assert_eq!(dragging(&w)["rows"], json!([2]));
    assert_eq!(state(&w)["selectedRows"], json!([2]), "the row is selected alone");
    let_go(&mut w, away);
    assert_eq!(shape_ids(&w).len(), 3, "two shapes from the first drag and one from the second");
}

// ---- where it does nothing ---------------------------------------------------------------------------------------------------------------

/// A row dragged and let go over the window's own grid makes no shape, no link and no undo step.
#[test]
fn release_over_grid_does_nothing() {
    let (mut w, set) = parts_window();
    shape_on(&mut w, 4.0, 5.0);
    let steps = undo_steps(&w);
    let shapes = shape_ids(&w);
    let target = line(&w, 3);
    drag_row(&mut w, 1, target);
    assert_eq!(shape_ids(&w), shapes, "no shape made");
    assert!((1..=3).all(|row| !drawn(&w, &format!("externaldata.link.{row}"))), "no link");
    assert!(linked_to(&mut w, set, 1).is_empty());
    assert_eq!(undo_steps(&w), steps, "no step");
    assert_eq!(dragging(&w), Value::Null);
}

/// Let go over the ribbon, outside the drawing, the rows do nothing.
#[test]
fn release_over_the_ribbon_does_nothing() {
    let (mut w, set) = parts_window();
    shape_on(&mut w, 4.0, 5.0);
    let steps = undo_steps(&w);
    let shapes = shape_ids(&w);
    let from = line(&w, 2);
    let ribbon = Pos2::new(700.0, 60.0);
    hold_to(&mut w, from, ribbon);
    assert_eq!(dragging(&w)["over"], "none");
    let_go(&mut w, ribbon);
    assert_eq!(shape_ids(&w), shapes);
    assert!(linked_to(&mut w, set, 2).is_empty());
    assert_eq!(undo_steps(&w), steps);
}

/// Esc cancels the drag; letting go afterwards over a shape does nothing, and the drawing's selection is not cleared by the key.
#[test]
fn escape_cancels_the_drag() {
    let (mut w, set) = parts_window();
    let a = shape_on(&mut w, 4.0, 5.0);
    run_command(&mut w, "edit.select", json!({"ids": [a]}));
    let steps = undo_steps(&w);
    let target = at(&w, 4.0, 5.0);
    let from = line(&w, 2);
    hold_to(&mut w, from, target);
    assert_eq!(dragging(&w)["over"], "shape", "over the rectangle the drop would link");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(dragging(&w)["cancelled"], true);
    assert_eq!(w.state().selection(), [a], "Esc was the drag's, not the drawing's");
    let_go(&mut w, target);
    assert!(linked_to(&mut w, set, 2).is_empty(), "nothing linked");
    assert_eq!(undo_steps(&w), steps, "no step");
    assert_eq!(dragging(&w), Value::Null);
    assert_eq!(w.state().selection(), [a]);
}

// ---- what the pointer shows --------------------------------------------------------------------------------------------------------------

/// While the rows are held the state says what the pointer is over: a shape that takes the link, blank space of the page that makes shapes, or the window.
#[test]
fn the_state_says_what_the_pointer_is_over() {
    let (mut w, _) = parts_window();
    let a = shape_on(&mut w, 4.0, 5.0);
    let from = line(&w, 2);
    let (shape, blank, window) = (at(&w, 4.0, 5.0), at(&w, 8.0, 6.0), line(&w, 3));
    hold_to(&mut w, from, shape);
    assert_eq!(dragging(&w)["over"], "shape");
    assert_eq!(dragging(&w)["shape"], a);
    move_to(&mut w, blank);
    assert_eq!(dragging(&w)["over"], "page");
    assert_eq!(dragging(&w)["shape"], Value::Null);
    move_to(&mut w, window);
    assert_eq!(dragging(&w)["over"], "none");
    let_go(&mut w, window);
    assert_eq!(dragging(&w), Value::Null);
}

// ---- the right dock ----------------------------------------------------------------------------------------------------------------------

/// The window docked at the right drags rows as it does below the drawing.
#[test]
fn a_row_dragged_out_of_the_window_at_the_right_links_too() {
    let (mut w, set) = parts_window();
    run_command(&mut w, "window.externalData", json!({"dock": "right"}));
    let a = shape_on(&mut w, 4.0, 5.0);
    let target = at(&w, 4.0, 5.0);
    drag_row(&mut w, 2, target);
    assert_eq!(linked_to(&mut w, set, 2), [a]);
}

// ---- pictures ----------------------------------------------------------------------------------------------------------------------------

/// Pictures of rows held over a shape, over blank page space and over the window, written to the folder `EXTDATA_DUMP` names, light and dark, wide and small. Not a test of anything.
#[test]
#[ignore = "writes pictures of dragging rows to EXTDATA_DUMP, for a person to look at"]
fn a_look_at_dragging_rows() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("EXTDATA_DUMP").expect("EXTDATA_DUMP names the folder to write to"));
    for (theme, width, height) in [("light", 1400.0_f32, 1000.0_f32), ("dark", 1400.0, 1000.0), ("light", 800.0, 600.0)] {
        let (s, set) = parts_session();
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
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        run_command(&mut w, "window.externalData", json!({"shown": true}));
        let a = shape_on(&mut w, 4.0, 5.0);
        link(&mut w, set, 1, &[a]);
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{width}-{name}.png")), paint(w, &textures));
        select_all_rows(&mut w);
        shot(&w, "rows-selected");
        let from = line(&w, 2);
        let (shape, blank, window) = (at(&w, 4.0, 5.0), at(&w, 2.0, 6.0), line(&w, 3));
        hold_to(&mut w, from, shape);
        shot(&w, "over-a-shape");
        move_to(&mut w, blank);
        shot(&w, "over-blank-page");
        move_to(&mut w, window);
        shot(&w, "over-the-window");
        let_go(&mut w, window);
        let blank = at(&w, 2.0, 6.0);
        drag_row(&mut w, 2, blank);
        shot(&w, "after-the-drop");
        run_command(&mut w, "edit.undo", json!({}));
        // One row alone: of several, the first would be the shape's own, and nothing is asked.
        click_row(&mut w, 3, Modifiers::NONE);
        let on = at(&w, 4.0, 5.0);
        drag_row(&mut w, 3, on);
        shot(&w, "replace-question");
        // By the command: in the smallest window the shape is off the view, and nothing was asked.
        run_command(&mut w, "window.linkRow", json!({"close": true}));
        run_command(&mut w, "data.unlink", json!({"shapes": [a]}));
        run_command(&mut w, "edit.select", json!({"ids": []}));
        select_all_rows(&mut w);
        let blank = at(&w, 2.0, 6.0);
        drag_row(&mut w, 1, blank);
        run_command(&mut w, "edit.select", json!({"ids": []}));
        shot(&w, "shapes-made-from-rows");
    }
}
