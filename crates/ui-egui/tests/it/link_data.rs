//! In the window: the Automatic Link wizard (Data, Advanced Data Linking, Link Data; `link-data.md`), the question before
//! a link takes another's place and Unlink from Row on a shape's menu. The pointer and the keyboard are given to egui as a person's would be, and what
//! is checked is the document the commands changed and what the window drew. The tests add their data sets to the model, as an import does.

use std::sync::Arc;

use diacraft_doc::data_sets::{Column, Key as RowsBy, NewDataSet, OPTION_NOT_IN_WINDOW};
use diacraft_doc::{Owner, RowKey, SectionKey};
use diacraft_engine::Session;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{DiacraftApp, Element};
use egui::accesskit::Role;
use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::editing::{at, key, shape_ids};
use crate::support::{Rest, Window, click, fast_window, move_to, run_command};

const SIZE: [f32; 2] = [1280.0, 900.0];

/// A data set of text columns, added to the model in one step.
fn add_set(s: &mut Session, name: &str, columns: &[&str], rows: &[&[&str]]) -> u32 {
    let new = NewDataSet {
        name: name.to_owned(),
        source: None,
        columns: columns.iter().map(|c| Column::new(*c, format!("_VisDM_{c}"))).collect(),
        rows: rows.iter().map(|r| r.iter().map(|t| (!t.is_empty()).then(|| Box::<str>::from(*t))).collect()).collect(),
        key: RowsBy::RowOrder,
        time_refreshed: None,
    };
    s.edit("Import Data", |d| Ok(Arc::make_mut(&mut d.data_sets).add(new).unwrap())).unwrap()
}

/// Marks a data set as one a file keeps out of the External Data window.
fn keep_out_of_the_window(s: &mut Session, set: u32) {
    s.edit("test: a set a file keeps out of the window", |d| {
        Arc::make_mut(&mut d.data_sets).get_mut(set).unwrap().settings_mut().options = OPTION_NOT_IN_WINDOW;
        Ok(())
    })
    .unwrap();
}

/// A drawing with the data set `keys`: `Key,Owner` with the rows `A-1,Ann`, `A-2,Bo` and `A-3,Cy`.
fn keys_session() -> (Session, u32) {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let set = add_set(&mut s, "keys", &["Key", "Owner"], &[&["A-1", "Ann"], &["A-2", "Bo"], &["A-3", "Cy"]]);
    (s, set)
}

fn window_of(session: Session, size: [f32; 2]) -> Window {
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), size);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w
}

fn keys_window() -> (Window, u32) {
    let (s, set) = keys_session();
    (window_of(s, SIZE), set)
}

/// A rectangle at (`x`, 5) with the text `text`, and its `ID`.
fn rect(w: &mut Window, x: f64, text: &str) -> u32 {
    let before = shape_ids(w);
    run_command(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 5.0}));
    let id = *shape_ids(w).iter().find(|id| !before.contains(id)).unwrap();
    run_command(w, "shape.set_text", json!({"id": id, "text": text}));
    id
}

/// The shapes with the texts `A-1`, `A-2` and `C`.
fn three(w: &mut Window) -> (u32, u32, u32) {
    (rect(w, 2.0, "A-1"), rect(w, 4.0, "A-2"), rect(w, 6.0, "C"))
}

fn select(w: &mut Window, ids: &[u32]) {
    run_command(w, "edit.select", json!({ "ids": ids }));
}

fn link(w: &mut Window, set: u32, row: u32, shapes: &[u32]) {
    run_command(w, "data.link", json!({"set": set, "row": row, "shapes": shapes}));
}

/// The shapes linked to row `row` of the set, as `data.rows` lists them.
fn linked_to(w: &mut Window, set: u32, row: u32) -> Vec<u32> {
    let rows = w.state_mut().execute("data.rows", &json!({"set": set})).unwrap();
    let found = rows["rows"].as_array().unwrap().iter().find(|r| r["id"] == row).unwrap().clone();
    found["shapes"].as_array().unwrap().iter().map(|x| u32::try_from(x["shape"].as_u64().unwrap()).unwrap()).collect()
}

/// A cell of the row `row` of shape `id`'s `Property` section.
fn cell(w: &Window, id: u32, row: &str, name: &str) -> Option<String> {
    let doc = w.state().session().document()?;
    let found = doc.find_shape(Owner::Page(1), id)?;
    let shape = doc.shape(&found)?;
    let row = shape.sheet.section(&SectionKey::new("Property", None))?.row(&RowKey::name(row))?;
    row.cells.get(name)?.value.as_ref().map(|v| v.text().to_owned())
}

fn wizard(w: &Window) -> Value {
    w.state().window_state()["linkData"]["wizard"].clone()
}

fn question(w: &Window) -> Value {
    w.state().window_state()["linkData"]["question"].clone()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

fn drawn<'a>(w: &'a Window, name: &str) -> &'a Element {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn"))
}

fn enabled(w: &Window, name: &str) -> bool {
    drawn(w, name).enabled
}

fn click_on(w: &mut Window, name: &str) {
    let to = drawn(w, name).rect.center();
    click(w, to);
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

/// The shape's right-click menu at (`x`, 5), with its Data submenu open.
fn data_menu_at(w: &mut Window, x: f64) {
    let pos = at(w, x, 5.0);
    right_click(w, pos);
    click_on(w, "menu.CanvasData");
}

fn open_from_the_ribbon(w: &mut Window) {
    run_command(w, "window.tab", json!({"tab": "Data"}));
    click_on(w, "ribbon.Data.DataAutomaticallyLink");
}

/// The wizard open over a drawing with a data set: what F1 and the dialog's help button are asked on (`help_map.rs`).
pub fn wizard_open() -> Window {
    let (mut w, _) = keys_window();
    run_command(&mut w, "window.linkData", json!({}));
    w
}

/// The question open over a drawing with a data set and a linked shape (`help_map.rs`).
pub fn question_open() -> Window {
    let (mut w, set) = keys_window();
    let a = rect(&mut w, 4.0, "A-1");
    link(&mut w, set, 1, &[a]);
    run_command(&mut w, "window.linkRow", json!({"set": set, "row": 2, "shapes": [a]}));
    w
}

// ---------------------------------------------------------------------------------------------------------------------------- Link Data

/// Data, Advanced Data Linking, Link Data is greyed until the drawing holds a data set, and opens the wizard titled with the set's name.
#[test]
fn link_data_is_greyed_with_no_data_set_and_opens_the_wizard_with_one() {
    let mut w = window_of(diacraft_testkit::fixtures::landscape_session(), SIZE);
    run_command(&mut w, "window.tab", json!({"tab": "Data"}));
    assert!(!enabled(&w, "ribbon.Data.DataAutomaticallyLink"), "no data set: greyed");
    let why = w.state().command_enabled("window.linkData").unwrap_err();
    assert!(why.contains("data set"), "{why}");
    let said = w.state_mut().execute("window.linkData", &json!({})).unwrap_err().to_string();
    assert!(said.contains("data set"), "{said}");
    assert!(wizard(&w).is_null());

    let (mut w, set) = keys_window();
    open_from_the_ribbon(&mut w);
    assert_eq!(wizard(&w)["set"], set);
    w.get_by_label("Automatic Link - keys");
    assert_eq!(w.state().ui_panics(), 0);
}

/// With no `set` named, Link Data works on the data set whose tab the External Data window has in front. A data set a file keeps out of that window has no tab, so it is
/// passed over, whether it comes first or the drawing says it is the one in front. With no tab at all the first data set is taken: Link Data is greyed only with no data set.
#[test]
fn link_data_takes_the_tab_in_front_and_passes_over_a_data_set_that_has_none() {
    let (mut s, keys) = keys_session();
    let bins = add_set(&mut s, "bins", &["Key"], &[&["B-1"]]);
    keep_out_of_the_window(&mut s, keys);
    let mut w = window_of(s, SIZE);

    run_command(&mut w, "window.linkData", json!({}));
    assert_eq!(wizard(&w)["set"], bins, "the first data set has no tab");
    run_command(&mut w, "window.linkData", json!({"close": true}));

    run_command(&mut w, "data.view", json!({ "active": keys }));
    run_command(&mut w, "window.linkData", json!({}));
    assert_eq!(wizard(&w)["set"], bins, "the drawing names a data set that has no tab");

    let (mut s, keys) = keys_session();
    keep_out_of_the_window(&mut s, keys);
    let mut w = window_of(s, SIZE);
    run_command(&mut w, "window.linkData", json!({}));
    assert_eq!(wizard(&w)["set"], keys, "no data set has a tab");
}

/// Key equals the shape text over three shapes links the two whose text a row holds and leaves the third, in one step, and says how many.
#[test]
fn a_run_by_shape_text_links_two_of_three_shapes() {
    let (mut w, set) = keys_window();
    let (a, b, _) = three(&mut w);
    select(&mut w, &[]);
    open_from_the_ribbon(&mut w);
    assert_eq!(wizard(&w)["scope"], "all", "nothing is selected: the whole page");
    click_on(&mut w, "linkdata.next");
    assert_eq!(wizard(&w)["pairs"], json!([{"column": "Key", "to": "text"}]), "the first column against the shape's text");
    let steps = undo_steps(&w);
    click_on(&mut w, "linkdata.finish");
    assert!(wizard(&w).is_null(), "the wizard closed");
    assert_eq!(linked_to(&mut w, set, 1), [a]);
    assert_eq!(linked_to(&mut w, set, 2), [b]);
    assert!(linked_to(&mut w, set, 3).is_empty(), "no shape says A-3");
    assert_eq!(undo_steps(&w), steps + 1, "one step");
    assert_eq!(w.state().notice(), Some("Linked 2 shapes to rows of keys."));
    assert_eq!(cell(&w, a, "_VisDM_Owner", "Value").as_deref(), Some("Ann"));
}

/// Its second half: with Replace existing links off, a shape linked to row 3 stays on it.
#[test]
fn with_replace_existing_links_off_a_linked_shape_keeps_its_row() {
    let (mut w, set) = keys_window();
    let (a, b, _) = three(&mut w);
    link(&mut w, set, 3, &[a]);
    select(&mut w, &[]);
    run_command(&mut w, "window.linkData", json!({}));
    click_on(&mut w, "linkdata.next");
    assert_eq!(wizard(&w)["replace"], true, "Prompt on existing link starts ticked");
    click_on(&mut w, "linkdata.replace");
    assert_eq!(wizard(&w)["replace"], false);
    click_on(&mut w, "linkdata.finish");
    assert_eq!(linked_to(&mut w, set, 3), [a], "A keeps row 3");
    assert!(linked_to(&mut w, set, 1).is_empty());
    assert_eq!(linked_to(&mut w, set, 2), [b]);
    assert_eq!(w.state().notice(), Some("Linked 1 shape to rows of keys. 1 shape kept the link it had."));
}

/// The box starts as the data set's link replace rule says: ticked for Always and Prompt, cleared for Never.
#[test]
fn the_replace_box_starts_as_the_data_sets_rule_says() {
    let (mut w, set) = keys_window();
    for (rule, ticked) in [("never", false), ("always", true), ("prompt", true)] {
        run_command(&mut w, "data.set", json!({"set": set, "replace_links": rule}));
        run_command(&mut w, "window.linkData", json!({}));
        assert_eq!(wizard(&w)["replace"], ticked, "{rule}");
        run_command(&mut w, "window.linkData", json!({"close": true}));
        assert!(wizard(&w).is_null());
    }
}

/// The shapes looked at are the selected ones or the whole page: with some selected the wizard starts with them, and only they are linked; with none it starts with the
/// page, and Selected shapes is greyed.
#[test]
fn the_wizard_starts_with_the_shapes_selected_when_there_are_any() {
    let (mut w, set) = keys_window();
    let (a, b, _) = three(&mut w);
    select(&mut w, &[b]);
    run_command(&mut w, "window.linkData", json!({}));
    assert_eq!(wizard(&w)["scope"], "selected");
    assert!(enabled(&w, "linkdata.scope.selected") && enabled(&w, "linkdata.scope.all"));
    click_on(&mut w, "linkdata.next");
    click_on(&mut w, "linkdata.finish");
    assert_eq!(linked_to(&mut w, set, 2), [b]);
    assert!(linked_to(&mut w, set, 1).is_empty(), "A was not selected");

    select(&mut w, &[b]);
    run_command(&mut w, "window.linkData", json!({}));
    click_on(&mut w, "linkdata.scope.all");
    click_on(&mut w, "linkdata.next");
    click_on(&mut w, "linkdata.finish");
    assert_eq!(linked_to(&mut w, set, 1), [a], "all shapes of the page");

    select(&mut w, &[]);
    run_command(&mut w, "window.linkData", json!({}));
    assert_eq!(wizard(&w)["scope"], "all");
    assert!(!enabled(&w, "linkdata.scope.selected"), "nothing is selected");
}

/// Whether Back, Next and Finish can be pressed.
fn buttons(w: &Window) -> [bool; 3] {
    ["linkdata.back", "linkdata.next", "linkdata.finish"].map(|name| enabled(w, name))
}

/// The buttons Back and Next walk the two pages, and only the last page finishes.
#[test]
fn back_and_next_walk_the_pages_and_only_the_last_finishes() {
    let (mut w, _) = keys_window();
    run_command(&mut w, "window.linkData", json!({}));
    assert_eq!(wizard(&w)["step"], "shapes");
    assert_eq!(buttons(&w), [false, true, false]);
    click_on(&mut w, "linkdata.next");
    assert_eq!(wizard(&w)["step"], "pairs");
    w.get_by_label("Automatically link row to shape if:");
    assert_eq!(buttons(&w), [true, false, true]);
    click_on(&mut w, "linkdata.back");
    assert_eq!(wizard(&w)["step"], "shapes");
}

/// Escape and Cancel close the wizard, and nothing is changed.
#[test]
fn escape_and_cancel_change_nothing() {
    let (mut w, set) = keys_window();
    three(&mut w);
    select(&mut w, &[]);
    let steps = undo_steps(&w);
    run_command(&mut w, "window.linkData", json!({}));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(wizard(&w).is_null(), "Escape is Cancel");
    run_command(&mut w, "window.linkData", json!({}));
    click_on(&mut w, "linkdata.next");
    click_on(&mut w, "linkdata.cancel");
    assert!(wizard(&w).is_null());
    assert_eq!(undo_steps(&w), steps);
    assert!(linked_to(&mut w, set, 1).is_empty());
}

/// **And** adds a second pair, every pair must match, and **Delete** takes one away, greyed while there is only one.
#[test]
fn and_adds_a_pair_delete_takes_one_away_and_every_pair_must_match() {
    let (mut w, set) = keys_window();
    let (a, b, _) = three(&mut w);
    for (id, owner) in [(a, "Ann"), (b, "Zed")] {
        run_command(&mut w, "shapedata.define", json!({"id": id, "fields": [{"label": "Owner", "name": "Owner", "value": owner}]}));
    }
    select(&mut w, &[]);
    run_command(&mut w, "window.linkData", json!({}));
    click_on(&mut w, "linkdata.next");
    assert!(!enabled(&w, "linkdata.delete.0"), "one pair stays");
    assert_eq!(wizard(&w)["fields"], json!(["Owner"]), "the fields the shapes have");
    click_on(&mut w, "linkdata.and");
    assert_eq!(wizard(&w)["pairs"].as_array().unwrap().len(), 2);
    assert!(enabled(&w, "linkdata.delete.0") && enabled(&w, "linkdata.delete.1"));
    click_on(&mut w, "linkdata.delete.1");
    assert_eq!(wizard(&w)["pairs"].as_array().unwrap().len(), 1);
    click_on(&mut w, "linkdata.and");
    // The second pair: the Owner column against the shapes' Owner field.
    click_on(&mut w, "linkdata.column.1");
    click_on(&mut w, "linkdata.column.1.1");
    click_on(&mut w, "linkdata.field.1");
    click_on(&mut w, "linkdata.field.1.2");
    assert_eq!(wizard(&w)["pairs"], json!([{"column": "Key", "to": "text"}, {"column": "Owner", "to": "field", "label": "Owner"}]));
    click_on(&mut w, "linkdata.finish");
    assert_eq!(linked_to(&mut w, set, 1), [a], "A matches both");
    assert!(linked_to(&mut w, set, 2).is_empty(), "B's text matches row 2 and its owner does not");

    // The next run starts with the pairs the data set kept.
    run_command(&mut w, "window.linkData", json!({}));
    assert_eq!(wizard(&w)["pairs"], json!([{"column": "Key", "to": "text"}, {"column": "Owner", "to": "field", "label": "Owner"}]));
}

/// Eight pairs are the most a run takes: **and** is greyed then, and every button of the wizard stays on a small window.
#[test]
fn eight_pairs_are_the_most_and_the_buttons_stay_on_a_small_window() {
    let (s, _) = keys_session();
    let mut w = window_of(s, [640.0, 420.0]);
    run_command(&mut w, "window.linkData", json!({}));
    click_on(&mut w, "linkdata.next");
    for n in 2..=8 {
        click_on(&mut w, "linkdata.and");
        assert_eq!(wizard(&w)["pairs"].as_array().unwrap().len(), n);
    }
    assert!(!enabled(&w, "linkdata.and"), "eight is the most");
    let screen = w.ctx.content_rect();
    for name in ["linkdata.cancel", "linkdata.back", "linkdata.next", "linkdata.finish"] {
        let r = drawn(&w, name).rect;
        assert!(screen.contains_rect(r), "{name} at {r:?} is off {screen:?}");
    }
}

/// A drawing that takes another's place closes the wizard and the question: they were about the one that is gone.
#[test]
fn a_new_drawing_closes_the_wizard_and_the_question() {
    let mut w = wizard_open();
    run_command(&mut w, "file.new", json!({}));
    assert!(wizard(&w).is_null());
    let mut w = question_open();
    run_command(&mut w, "file.new", json!({}));
    assert!(question(&w).is_null());
}

// ---------------------------------------------------------------------------------------------------------------------------- Unlink from Row

/// A shape's right-click menu, Data, Unlink from Row takes the link away, in one step, and the shape keeps its fields and their values.
#[test]
fn unlink_from_row_on_the_shape_menu_keeps_the_fields() {
    let (mut w, set) = keys_window();
    let a = rect(&mut w, 4.0, "A-1");
    link(&mut w, set, 1, &[a]);
    assert_eq!(cell(&w, a, "_VisDM_Owner", "DataLinked").as_deref(), Some("1"));
    select(&mut w, &[]);
    data_menu_at(&mut w, 4.0);
    assert!(enabled(&w, "menu.CanvasUnlinkRow"));
    let steps = undo_steps(&w);
    click_on(&mut w, "menu.CanvasUnlinkRow");
    assert!(linked_to(&mut w, set, 1).is_empty(), "the link is gone");
    assert_eq!(cell(&w, a, "_VisDM_Owner", "Value").as_deref(), Some("Ann"), "the field keeps its value");
    assert_eq!(cell(&w, a, "_VisDM_Owner", "DataLinked").as_deref(), Some("0"), "and no longer follows the data");
    assert_eq!(undo_steps(&w), steps + 1, "one step");
}

/// Unlink from Row is greyed for a shape linked to no row, with data sets or with none, and the command says why.
#[test]
fn unlink_from_row_is_greyed_for_a_shape_with_no_link() {
    for with_data in [true, false] {
        let session = if with_data { keys_session().0 } else { diacraft_testkit::fixtures::landscape_session() };
        let mut w = window_of(session, SIZE);
        let a = rect(&mut w, 4.0, "A-1");
        select(&mut w, &[a]);
        data_menu_at(&mut w, 4.0);
        assert!(!enabled(&w, "menu.CanvasUnlinkRow"), "with data {with_data}");
        key(&mut w, Key::Escape, Modifiers::NONE);
        key(&mut w, Key::Escape, Modifiers::NONE);
        select(&mut w, &[a]);
        let why = w.state_mut().execute("window.unlinkFromRow", &json!({})).unwrap_err().to_string();
        assert!(why.contains(if with_data { "not linked" } else { "data set" }), "{why}");
    }
}

/// With several shapes selected, one right-clicked, every linked one is unlinked.
#[test]
fn unlink_from_row_unlinks_every_linked_shape_selected() {
    let (mut w, set) = keys_window();
    let (a, b, c) = three(&mut w);
    link(&mut w, set, 1, &[a]);
    link(&mut w, set, 2, &[b]);
    select(&mut w, &[a, b, c]);
    let steps = undo_steps(&w);
    run_command(&mut w, "window.unlinkFromRow", json!({}));
    assert!(linked_to(&mut w, set, 1).is_empty() && linked_to(&mut w, set, 2).is_empty());
    assert_eq!(undo_steps(&w), steps + 1);
}

// ---------------------------------------------------------------------------------------------------------------------------- the question

/// A drawing with a shape linked to row 1, and the question open about linking it to row 2.
fn asked() -> (Window, u32, u32, usize) {
    let (mut w, set) = keys_window();
    let a = rect(&mut w, 4.0, "A-1");
    link(&mut w, set, 1, &[a]);
    let steps = undo_steps(&w);
    run_command(&mut w, "window.linkRow", json!({"set": set, "row": 2, "shapes": [a]}));
    (w, set, a, steps)
}

/// With the rule Prompt on existing link, linking a row to a shape that holds another of the set's rows asks first, and No or Escape changes nothing.
#[test]
fn the_question_asks_before_a_link_takes_anothers_place() {
    let (mut w, set, a, steps) = asked();
    assert_eq!(question(&w)["row"], 2);
    w.get_by_label("This shape is already linked to a row of keys.");
    w.get_by_label("Replace the link?");
    // Yes and then No, as the census read them.
    let (yes, no) = (w.get_by_role_and_label(Role::Button, "Yes").rect(), w.get_by_role_and_label(Role::Button, "No").rect());
    assert!(yes.right() < no.left(), "Yes comes first");
    assert_eq!((drawn(&w, "link_replace.replace").rect, drawn(&w, "link_replace.cancel").rect), (yes, no));
    assert_eq!(linked_to(&mut w, set, 1), [a], "nothing is changed while it is asked");
    click_on(&mut w, "link_replace.cancel");
    assert!(question(&w).is_null());
    assert_eq!(linked_to(&mut w, set, 1), [a]);
    assert_eq!(undo_steps(&w), steps);
    run_command(&mut w, "window.linkRow", json!({"set": set, "row": 2, "shapes": [a]}));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(question(&w).is_null(), "Escape is No");
}

/// Yes makes the link, in one step.
#[test]
fn replace_takes_the_old_links_place_in_one_step() {
    let (mut w, set, a, steps) = asked();
    click_on(&mut w, "link_replace.replace");
    assert!(question(&w).is_null());
    assert_eq!(linked_to(&mut w, set, 2), [a]);
    assert!(linked_to(&mut w, set, 1).is_empty());
    assert_eq!(undo_steps(&w), steps + 1, "one step");
}

/// With several shapes the question says how many hold another row, and Yes links them all.
#[test]
fn the_question_says_how_many_shapes_hold_another_row() {
    let (mut w, set) = keys_window();
    let (a, b, c) = three(&mut w);
    link(&mut w, set, 1, &[a]);
    run_command(&mut w, "window.linkRow", json!({"set": set, "row": 3, "shapes": [a, b, c]}));
    w.get_by_label("One of these shapes is already linked to a row of keys.");
    click_on(&mut w, "link_replace.cancel");
    link(&mut w, set, 2, &[b]);
    run_command(&mut w, "window.linkRow", json!({"set": set, "row": 3, "shapes": [a, b, c]}));
    w.get_by_label("2 of these shapes are already linked to rows of keys.");
    w.get_by_label("Replace the links?");
    click_on(&mut w, "link_replace.replace");
    assert_eq!(linked_to(&mut w, set, 3), [a, b, c]);
}

/// The shapes are the selected ones when none are named, and a shape with no other row is linked at once.
#[test]
fn a_shape_with_no_other_row_is_linked_at_once_and_the_selection_is_the_default() {
    let (mut w, set) = keys_window();
    let (_, b, _) = three(&mut w);
    select(&mut w, &[b]);
    run_command(&mut w, "window.linkRow", json!({"set": set, "row": 2}));
    assert!(question(&w).is_null(), "the shape had no row");
    assert_eq!(linked_to(&mut w, set, 2), [b]);
}

/// The rule Never refuses in words and Always replaces, and neither asks; `replace` given asks nothing either.
#[test]
fn only_the_prompt_rule_asks() {
    let (mut w, set) = keys_window();
    let a = rect(&mut w, 4.0, "A-1");
    link(&mut w, set, 1, &[a]);
    run_command(&mut w, "data.set", json!({"set": set, "replace_links": "never"}));
    let why = w.state_mut().execute("window.linkRow", &json!({"set": set, "row": 3, "shapes": [a]})).unwrap_err().to_string();
    assert!(why.contains("never replaces"), "{why}");
    assert!(question(&w).is_null());
    assert_eq!(linked_to(&mut w, set, 1), [a]);

    run_command(&mut w, "data.set", json!({"set": set, "replace_links": "always"}));
    run_command(&mut w, "window.linkRow", json!({"set": set, "row": 3, "shapes": [a]}));
    assert!(question(&w).is_null());
    assert_eq!(linked_to(&mut w, set, 3), [a]);

    run_command(&mut w, "data.set", json!({"set": set, "replace_links": "prompt"}));
    run_command(&mut w, "window.linkRow", json!({"set": set, "row": 1, "shapes": [a], "replace": true}));
    assert!(question(&w).is_null());
    assert_eq!(linked_to(&mut w, set, 1), [a]);
}

/// A call that names a row or a data set that is not there is refused in words and asks nothing.
#[test]
fn a_row_or_a_set_that_is_not_there_is_refused() {
    let (mut w, set) = keys_window();
    let a = rect(&mut w, 4.0, "A-1");
    link(&mut w, set, 1, &[a]);
    for (params, words) in [
        (json!({"set": set, "row": 9, "shapes": [a]}), "no row 9"),
        (json!({"set": 7, "row": 1, "shapes": [a]}), "no data set has id 7"),
        (json!({"set": set, "row": 1, "shapes": "x"}), "shapes"),
    ] {
        let why = w.state_mut().execute("window.linkRow", &params).unwrap_err().to_string();
        assert!(why.contains(words), "{params}: {why}");
        assert!(question(&w).is_null());
    }
    let why = w.state_mut().execute("window.linkData", &json!({"set": 7})).unwrap_err().to_string();
    assert!(why.contains("no data set has id 7"), "{why}");
    assert!(wizard(&w).is_null());
}

// ---------------------------------------------------------------------------------------------------------------------------- pictures

/// Pictures of the wizard, the question and the shape's menu, written to the folder `LINKDATA_DUMP` names, light and dark, wide and small. Not a test of anything.
#[test]
#[ignore = "writes pictures of Link Data to LINKDATA_DUMP, for a person to look at"]
fn a_look_at_link_data() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("LINKDATA_DUMP").expect("LINKDATA_DUMP names the folder to write to"));
    for (theme, width, height) in [("light", 1280.0_f32, 900.0_f32), ("dark", 1280.0, 900.0), ("light", 640.0, 420.0)] {
        let (s, set) = keys_session();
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
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        let (a, b, _) = three(&mut w);
        run_command(&mut w, "shapedata.define", json!({"id": a, "fields": [{"label": "Owner", "name": "Owner", "value": "Ann"}]}));
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{width}-{name}.png")), paint(w, &textures));
        select(&mut w, &[a, b]);
        shot(&w, "ribbon-data-tab");
        run_command(&mut w, "window.linkData", json!({}));
        shot(&w, "wizard-shapes");
        click_on(&mut w, "linkdata.next");
        click_on(&mut w, "linkdata.and");
        shot(&w, "wizard-pairs");
        click_on(&mut w, "linkdata.field.0");
        shot(&w, "wizard-field-list");
        key(&mut w, Key::Escape, Modifiers::NONE);
        for _ in 0..6 {
            click_on(&mut w, "linkdata.and");
        }
        shot(&w, "wizard-eight-pairs");
        click_on(&mut w, "linkdata.cancel");
        link(&mut w, set, 1, &[a]);
        run_command(&mut w, "window.linkRow", json!({"set": set, "row": 2, "shapes": [a]}));
        shot(&w, "replace-question");
        click_on(&mut w, "link_replace.cancel");
        select(&mut w, &[]);
        run_command(&mut w, "view.fitPage", json!({}));
        data_menu_at(&mut w, 2.0);
        shot(&w, "shape-data-menu");
    }
}
