//! In the window: the Shape Data Sets window (a task pane the Shape Data window's right-click menu opens), the Add Shape Data Set dialog, the question before a set is
//! deleted and the Define Shape Data dialog opened on a set. The pointer and the keyboard are given to egui as a person's would be, and what is checked is
//! the document the commands changed and what the window drew.

use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;

use crate::editing::{edit_window, key, shape_ids, type_text};
use crate::saving::ctrl;
use crate::support::{Rest, Window, click, move_to, run_command};

fn rect_of(w: &Window, name: &str) -> egui::Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

/// Whether the control `name`, which must be drawn, is live and not greyed.
fn live(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn click_on(w: &mut Window, name: &str) {
    let to = rect_of(w, name).center();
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

/// Types `text` over what the box `name` holds.
fn type_over(w: &mut Window, name: &str, text: &str) {
    click_on(w, name);
    key(w, Key::A, ctrl());
    type_text(w, text);
}

fn panes(w: &Window) -> Value {
    w.state().window_state()["panes"].clone()
}

fn open_sets_pane(w: &mut Window) {
    run_command(w, "window.pane", json!({"pane": "shape_data_sets", "shown": true}));
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

fn undo_label(w: &Window) -> String {
    w.state().session().history().unwrap().next_undo_label().unwrap_or_default().to_owned()
}

fn select(w: &mut Window, ids: &[u32]) {
    run_command(w, "edit.select", json!({"ids": ids}));
}

/// The names of the drawing's sets, in the order the drawing lists them.
fn set_names(w: &mut Window) -> Vec<String> {
    let answer = w.state_mut().execute("shapedata.sets", &json!({})).unwrap();
    answer["sets"].as_array().unwrap().iter().map(|s| s["name"].as_str().unwrap().to_owned()).collect()
}

fn set_fields(w: &mut Window, name: &str) -> Vec<Value> {
    let answer = w.state_mut().execute("shapedata.sets", &json!({})).unwrap();
    answer["sets"].as_array().unwrap().iter().find(|s| s["name"] == name).unwrap()["fields"].as_array().unwrap().clone()
}

/// The row names of the shape data of the shape `id`.
fn rows(w: &mut Window, id: u32) -> Vec<String> {
    let answer = w.state_mut().execute("shapedata.list", &json!({"id": id, "hidden": true})).unwrap();
    answer["fields"].as_array().unwrap().iter().map(|f| f["row"].as_str().unwrap().to_owned()).collect()
}

fn add_state(w: &Window) -> Value {
    w.state().window_state()["shapeData"]["addSet"].clone()
}

/// Two rectangles: A with a String field `Owner`, B with no fields. A is selected.
fn two_shapes() -> (Window, u32, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 5.0}));
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 5.0}));
    let ids = shape_ids(&w);
    let (a, b) = (ids[0], ids[1]);
    run_command(&mut w, "shapedata.define", json!({"id": a, "fields": [{"label": "Owner", "name": "Owner", "type": "string", "value": "Ann"}]}));
    select(&mut w, &[a]);
    (w, a, b)
}

/// The Add dialog's own route: Add..., the name typed, OK.
fn add_through_the_dialog(w: &mut Window, name: &str) {
    click_on(w, "pane.sets.add");
    type_over(w, "setadd.name", name);
    click_on(w, "setadd.ok");
}

// ---- where it opens ------------------------------------------------------------------------------------------------------------------------

/// The Shape Data window's right-click menu offers Shape Data Sets..., which opens the pane titled Shape Data Sets.
#[test]
fn the_shape_data_windows_menu_opens_the_shape_data_sets_pane() {
    let (mut w, a, _) = two_shapes();
    run_command(&mut w, "window.pane", json!({"pane": "shape_data", "shown": true}));
    select(&mut w, &[a]);
    let below = rect_of(&w, "pane.shape_data.define");
    right_click(&mut w, below.center_bottom() + egui::vec2(0.0, 30.0));
    assert!(drawn(&w, "pane.shape_data.menu.sets"), "Shape Data Sets... is in the pane's menu");
    assert!(w.query_by_label("Shape Data Sets...").is_some());
    click_on(&mut w, "pane.shape_data.menu.sets");
    assert_eq!(panes(&w), json!([["shape_data"], ["shape_data_sets"]]));
    assert!(w.query_by_label("Shape Data Sets").is_some(), "the pane's title");
    assert!(w.query_by_label_contains("Shape data sets in document").is_some());
}

// ----: what is greyed until a set is ticked -------------------------------------------------------------------------------------------

/// With a set not ticked, Add..., Delete, Rename and Define... are live and Apply, both Apply to options and Remove existing data sets are greyed. Ticking the set makes
/// Apply, Shapes selected in drawing and Remove existing data sets live. Shapes selected in stencil stays greyed.
#[test]
fn apply_and_its_options_are_greyed_until_a_set_is_ticked() {
    let (mut w, a, _) = two_shapes();
    run_command(&mut w, "shapedata.set_add", json!({"name": "Asset", "source": "shape", "shape": a}));
    open_sets_pane(&mut w);
    for name in ["pane.sets.add", "pane.sets.delete", "pane.sets.rename", "pane.sets.define"] {
        assert!(live(&w, name), "{name} is live");
    }
    for name in ["pane.sets.apply", "pane.sets.to_drawing", "pane.sets.to_stencil", "pane.sets.remove_existing"] {
        assert!(!live(&w, name), "{name} is greyed with no set ticked");
    }
    click_on(&mut w, "pane.sets.tick.0");
    for name in ["pane.sets.apply", "pane.sets.to_drawing", "pane.sets.remove_existing"] {
        assert!(live(&w, name), "{name} is live with a set ticked");
    }
    assert!(!live(&w, "pane.sets.to_stencil"), "a stencil of the person's own cannot be edited yet");
    // With nothing to apply to, Apply is greyed and the options stay live.
    select(&mut w, &[]);
    assert!(!live(&w, "pane.sets.apply"), "no shape selected");
    assert!(live(&w, "pane.sets.remove_existing"));
    // Unticking greys them again.
    select(&mut w, &[a]);
    click_on(&mut w, "pane.sets.tick.0");
    assert!(!live(&w, "pane.sets.apply") && !live(&w, "pane.sets.to_drawing") && !live(&w, "pane.sets.remove_existing"));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A drawing with no sets lists none and offers only Add....
#[test]
fn a_drawing_with_no_sets_says_so_and_offers_add() {
    let (mut w, _, _) = two_shapes();
    open_sets_pane(&mut w);
    assert!(live(&w, "pane.sets.add"));
    for name in ["pane.sets.delete", "pane.sets.rename", "pane.sets.define", "pane.sets.apply"] {
        assert!(!live(&w, name), "{name}");
    }
    assert!(!drawn(&w, "pane.sets.row.0"));
    assert!(w.query_by_label_contains("no shape data sets").is_some(), "the pane says there is none");
}

// ----: the Add Shape Data Set dialog ---------------------------------------------------------------------------------------------------

/// OK with the name blank says a name is required and keeps the dialog open; with `Asset` typed the list holds a row Asset.
#[test]
fn a_blank_name_is_asked_for_and_a_named_set_joins_the_list() {
    let (mut w, _, _) = two_shapes();
    open_sets_pane(&mut w);
    click_on(&mut w, "pane.sets.add");
    assert!(!add_state(&w).is_null(), "the dialog is open");
    assert!(w.query_by_label("Add Shape Data Set").is_some(), "its title");
    for words in ["Create a new set", "Create a new set from the selected shape", "Create a new set from an existing set"] {
        assert!(w.query_by_label(words).is_some(), "{words}");
    }
    assert_eq!(add_state(&w)["source"], "shape", "from the selected shape is chosen when a shape is selected");
    click_on(&mut w, "setadd.ok");
    assert!(w.query_by_label_contains("name is required").is_some(), "a message says a name is required");
    assert!(drawn(&w, "setname.ok"), "the message has its OK");
    assert!(!add_state(&w).is_null(), "the dialog stays open");
    assert!(set_names(&mut w).is_empty(), "nothing was made");
    click_on(&mut w, "setname.ok");
    assert!(!drawn(&w, "setname.ok"), "the message is gone");
    assert!(!add_state(&w).is_null(), "and the dialog is still there");
    let steps = undo_steps(&w);
    type_over(&mut w, "setadd.name", "Asset");
    click_on(&mut w, "setadd.ok");
    assert!(add_state(&w).is_null(), "the dialog closed");
    assert_eq!(set_names(&mut w), ["Asset"]);
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert!(drawn(&w, "pane.sets.row.0"));
    assert!(w.query_all_by_label("Asset").next().is_some(), "the row is listed");
    assert_eq!(set_fields(&mut w, "Asset").iter().map(|f| f["row"].as_str().unwrap().to_owned()).collect::<Vec<_>>(), ["Owner"]);
}

/// A name that is already used is refused in the dialog's words and the dialog stays.
#[test]
fn a_name_already_used_is_refused_in_words() {
    let (mut w, _, _) = two_shapes();
    run_command(&mut w, "shapedata.set_add", json!({"name": "Asset"}));
    open_sets_pane(&mut w);
    add_through_the_dialog(&mut w, "asset");
    assert!(!add_state(&w).is_null(), "the dialog stays");
    let error = add_state(&w)["error"].as_str().unwrap_or_default().to_owned();
    assert!(error.contains("already has a shape data set named"), "{error}");
    assert!(drawn(&w, "setadd.error"), "the refusal is said in the dialog");
    assert_eq!(set_names(&mut w), ["Asset"]);
}

/// With no shape selected, Create from the selected shape is greyed and Create a new set is chosen; a new set holds one String field Property1.
#[test]
fn with_no_shape_selected_a_new_set_is_chosen_and_it_holds_property1() {
    let (mut w, _, _) = two_shapes();
    select(&mut w, &[]);
    open_sets_pane(&mut w);
    click_on(&mut w, "pane.sets.add");
    assert!(!live(&w, "setadd.source.shape"), "there is no shape to copy");
    assert!(!live(&w, "setadd.source.set"), "there is no set to copy");
    assert!(!live(&w, "setadd.existing"), "the Existing set list is greyed");
    assert_eq!(add_state(&w)["source"], "new");
    type_over(&mut w, "setadd.name", "Blank");
    click_on(&mut w, "setadd.ok");
    let fields = set_fields(&mut w, "Blank");
    assert_eq!(fields.len(), 1);
    assert_eq!((fields[0]["row"].as_str(), fields[0]["type"].as_str()), (Some("Property1"), Some("string")));
}

/// Create from an existing set makes the Existing set list live, and the new set is a copy of the one chosen in it.
#[test]
fn a_set_made_from_an_existing_set_copies_its_fields() {
    let (mut w, a, _) = two_shapes();
    run_command(&mut w, "shapedata.set_add", json!({"name": "Blank"}));
    run_command(&mut w, "shapedata.set_add", json!({"name": "Owned", "source": "shape", "shape": a}));
    open_sets_pane(&mut w);
    click_on(&mut w, "pane.sets.add");
    assert!(!live(&w, "setadd.existing"), "greyed until the third option is chosen");
    click_on(&mut w, "setadd.source.set");
    assert!(live(&w, "setadd.existing"));
    click_on(&mut w, "setadd.existing");
    click_on(&mut w, "setadd.existing.1");
    type_over(&mut w, "setadd.name", "Copy");
    click_on(&mut w, "setadd.ok");
    assert_eq!(set_names(&mut w), ["Blank", "Owned", "Copy"]);
    assert_eq!(set_fields(&mut w, "Copy")[0]["row"], "Owner");
}

/// Cancel and Escape send nothing.
#[test]
fn cancel_and_escape_close_the_add_dialog_and_send_nothing() {
    let (mut w, _, _) = two_shapes();
    open_sets_pane(&mut w);
    let steps = undo_steps(&w);
    click_on(&mut w, "pane.sets.add");
    type_over(&mut w, "setadd.name", "Never");
    click_on(&mut w, "setadd.cancel");
    assert!(add_state(&w).is_null());
    click_on(&mut w, "pane.sets.add");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(add_state(&w).is_null(), "Escape closes it");
    assert_eq!(undo_steps(&w), steps);
    assert!(set_names(&mut w).is_empty());
}

/// Enter in the Name box is OK.
#[test]
fn enter_in_the_name_box_adds_the_set() {
    let (mut w, _, _) = two_shapes();
    open_sets_pane(&mut w);
    click_on(&mut w, "pane.sets.add");
    type_over(&mut w, "setadd.name", "Asset");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(add_state(&w).is_null(), "the dialog closed");
    assert_eq!(set_names(&mut w), ["Asset"]);
}

/// The Add dialog's Help button opens the help of shape data sets, and the dialog stays.
#[test]
fn the_add_dialogs_help_button_opens_its_topic() {
    let (mut w, _, _) = two_shapes();
    open_sets_pane(&mut w);
    click_on(&mut w, "pane.sets.add");
    click_on(&mut w, "dialog.help.add_shape_data_set");
    let help = w.state().window_state()["help"].clone();
    assert_eq!((help["open"].as_bool(), help["topic"].as_str()), (Some(true), Some("shape-data-sets")), "{help}");
    assert!(!add_state(&w).is_null(), "the dialog stays open");
}

// ----: apply and delete ----------------------------------------------------------------------------------------------------------------

/// Make Asset from A, select B, tick Asset, Apply: B holds Owner and the undo list holds one step Apply set. Delete, No, changes nothing; Delete, Yes, takes the fields from B and not from A.
#[test]
fn apply_gives_the_other_shape_the_fields_and_delete_takes_them_back() {
    let (mut w, a, b) = two_shapes();
    run_command(&mut w, "window.pane", json!({"pane": "shape_data", "shown": true}));
    open_sets_pane(&mut w);
    add_through_the_dialog(&mut w, "Asset");
    select(&mut w, &[b]);
    assert!(rows(&mut w, b).is_empty());
    click_on(&mut w, "pane.sets.tick.0");
    let steps = undo_steps(&w);
    click_on(&mut w, "pane.sets.apply");
    assert_eq!(rows(&mut w, b), ["Owner"]);
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert_eq!(undo_label(&w), "Apply set");
    assert!(drawn(&w, "pane.data.Owner"), "the Shape Data window shows it");
    run_command(&mut w, "edit.undo", json!({}));
    assert!(rows(&mut w, b).is_empty(), "one step puts B back");
    run_command(&mut w, "edit.redo", json!({}));
    // Delete asks first.
    click_on(&mut w, "pane.sets.delete");
    assert!(drawn(&w, "setdelete.yes") && drawn(&w, "setdelete.no"), "a Yes/No question");
    assert!(w.query_by_label_contains("Delete the shape data set \"Asset\"").is_some(), "it names the set");
    let steps = undo_steps(&w);
    click_on(&mut w, "setdelete.no");
    assert!(!drawn(&w, "setdelete.no"));
    assert_eq!(
        (set_names(&mut w), rows(&mut w, b), undo_steps(&w)),
        (vec!["Asset".to_owned()], vec!["Owner".to_owned()], steps),
        "No changes nothing"
    );
    click_on(&mut w, "pane.sets.delete");
    click_on(&mut w, "setdelete.yes");
    assert!(set_names(&mut w).is_empty());
    assert!(rows(&mut w, b).is_empty(), "B loses the field the set gave it");
    assert_eq!(rows(&mut w, a), ["Owner"], "A keeps its own");
    assert!(!drawn(&w, "pane.sets.row.0"));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Remove existing data sets sends `remove_existing`, which takes away the fields of the sets the shape had.
#[test]
fn remove_existing_data_sets_replaces_the_sets_a_shape_had() {
    let (mut w, a, b) = two_shapes();
    run_command(&mut w, "shapedata.set_add", json!({"name": "Asset", "source": "shape", "shape": a}));
    run_command(&mut w, "shapedata.set_add", json!({"name": "Other"}));
    select(&mut w, &[b]);
    run_command(&mut w, "shapedata.set_apply", json!({"sets": ["Asset"], "ids": [b]}));
    open_sets_pane(&mut w);
    click_on(&mut w, "pane.sets.tick.1");
    click_on(&mut w, "pane.sets.remove_existing");
    click_on(&mut w, "pane.sets.apply");
    assert_eq!(rows(&mut w, b), ["Property1"]);
}

/// Several sets ticked are applied together, in one undo step.
#[test]
fn every_ticked_set_is_applied_in_one_step() {
    let (mut w, a, b) = two_shapes();
    run_command(&mut w, "shapedata.set_add", json!({"name": "Asset", "source": "shape", "shape": a}));
    run_command(&mut w, "shapedata.set_add", json!({"name": "Other"}));
    select(&mut w, &[b]);
    open_sets_pane(&mut w);
    click_on(&mut w, "pane.sets.tick.0");
    click_on(&mut w, "pane.sets.tick.1");
    let steps = undo_steps(&w);
    click_on(&mut w, "pane.sets.apply");
    let mut got = rows(&mut w, b);
    got.sort();
    assert_eq!(got, ["Owner", "Property1"]);
    assert_eq!(undo_steps(&w), steps + 1);
}

/// Whether the message of a protected shape is up: its OK is drawn, and the Yes/No question of Delete is not.
fn protected_message_is_up(w: &Window) -> bool {
    drawn(w, "setprotected.ok")
        && !drawn(w, "setdelete.yes")
        && !drawn(w, "setdelete.no")
        && w.state().window_state()["shapeData"]["setProtected"] == true
}

/// Turns `LockCustProp` on for the shape `id`.
fn protect(w: &mut Window, id: u32) {
    run_command(w, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "LockCustProp", "formula": "1"}));
}

/// Census part 34 (Apply to a shape protected against changes to its Shape Data definitions): Apply shows a message with only an OK button, the shape is left as it was and no undo step is added. OK
/// closes the message and the ticks and the selection stay.
#[test]
fn apply_to_a_protected_shape_shows_the_message_and_changes_nothing() {
    let (mut w, a, b) = two_shapes();
    run_command(&mut w, "shapedata.set_add", json!({"name": "Asset", "source": "shape", "shape": a}));
    protect(&mut w, b);
    select(&mut w, &[b]);
    open_sets_pane(&mut w);
    click_on(&mut w, "pane.sets.tick.0");
    let steps = undo_steps(&w);
    click_on(&mut w, "pane.sets.apply");
    assert!(protected_message_is_up(&w), "a message with only an OK");
    assert!(w.query_by_label_contains("Shape Data definitions are protected").is_some(), "it names the protection");
    assert!(rows(&mut w, b).is_empty(), "the shape has no Shape Data still");
    assert_eq!(undo_steps(&w), steps, "no undo step");
    assert!(!drawn(&w, "pane.sets.error"), "the message is the refusal, not a line under the buttons");
    click_on(&mut w, "setprotected.ok");
    assert!(!drawn(&w, "setprotected.ok") && w.state().window_state()["shapeData"]["setProtected"] == false, "OK closes it");
    assert_eq!(w.state().selection(), [b], "the shape stays selected");
    assert_eq!((set_names(&mut w), undo_steps(&w)), (vec!["Asset".to_owned()], steps));
    assert!(drawn(&w, "pane.sets.apply"), "the window is as it was");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Apply to a selection of a free and a protected shape is refused whole (ours, the message says one or more shapes): the free shape is given nothing.
#[test]
fn apply_to_a_free_and_a_protected_shape_gives_neither_the_fields() {
    let (mut w, a, b) = two_shapes();
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 9.0, "y": 5.0}));
    let c = shape_ids(&w)[2];
    run_command(&mut w, "shapedata.set_add", json!({"name": "Asset", "source": "shape", "shape": a}));
    protect(&mut w, c);
    select(&mut w, &[b, c]);
    open_sets_pane(&mut w);
    click_on(&mut w, "pane.sets.tick.0");
    let steps = undo_steps(&w);
    click_on(&mut w, "pane.sets.apply");
    assert!(protected_message_is_up(&w));
    click_on(&mut w, "setprotected.ok");
    assert_eq!((rows(&mut w, b), rows(&mut w, c), undo_steps(&w)), (Vec::<String>::new(), Vec::<String>::new(), steps));
}

/// Census part 34 (Delete with a shape the set was applied to protected): the message with only an OK comes in place of the Yes/No question; after OK the set is still listed, the field is on all three
/// shapes and the records are as they were, with no undo step.
#[test]
fn delete_with_a_protected_holder_shows_the_message_and_no_question() {
    let (mut w, a, b) = two_shapes();
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 9.0, "y": 5.0}));
    let c = shape_ids(&w)[2];
    run_command(&mut w, "shapedata.set_add", json!({"name": "Asset", "source": "shape", "shape": a}));
    run_command(&mut w, "shapedata.set_apply", json!({"sets": ["Asset"], "ids": [b, c]}));
    protect(&mut w, c);
    open_sets_pane(&mut w);
    let steps = undo_steps(&w);
    click_on(&mut w, "pane.sets.delete");
    assert!(protected_message_is_up(&w), "a message with only an OK, and no Yes/No question");
    assert!(w.query_by_label_contains("Shape Data definitions are protected").is_some());
    assert!(w.query_by_label_contains("Delete the shape data set").is_none(), "the question is not asked");
    click_on(&mut w, "setprotected.ok");
    assert!(!drawn(&w, "setprotected.ok"));
    assert_eq!(set_names(&mut w), ["Asset"], "the set is still listed");
    assert!(drawn(&w, "pane.sets.row.0"));
    for id in [a, b, c] {
        assert_eq!(rows(&mut w, id), ["Owner"], "the field is on all three");
    }
    assert_eq!(undo_steps(&w), steps, "no undo step");
    // With the lock off the question is asked again.
    run_command(&mut w, "sheet.set_cell", json!({"id": c, "page": 1, "cell": "LockCustProp", "formula": "0"}));
    click_on(&mut w, "pane.sets.delete");
    assert!(drawn(&w, "setdelete.yes") && drawn(&w, "setdelete.no") && !drawn(&w, "setprotected.ok"));
    assert_eq!(w.state().ui_panics(), 0);
}

/// The window's command opens the message in place of the question, and `close` closes it, sending nothing.
#[test]
fn the_window_command_for_delete_opens_the_message_and_close_closes_it() {
    let (mut w, a, b) = two_shapes();
    run_command(&mut w, "shapedata.set_add", json!({"name": "Asset", "source": "shape", "shape": a}));
    run_command(&mut w, "shapedata.set_apply", json!({"sets": ["Asset"], "ids": [b]}));
    protect(&mut w, b);
    let steps = undo_steps(&w);
    run_command(&mut w, "window.deleteShapeDataSet", json!({"name": "Asset"}));
    let shape_data = w.state().window_state()["shapeData"].clone();
    assert_eq!((shape_data["setProtected"].as_bool(), shape_data["deleteSet"].is_null()), (Some(true), true), "{shape_data}");
    assert!(w.state().is_modal_open(), "the message is a card");
    run_command(&mut w, "window.deleteShapeDataSet", json!({"close": true}));
    assert!(w.state().window_state()["shapeData"]["setProtected"] == false && !w.state().is_modal_open());
    assert_eq!((set_names(&mut w), undo_steps(&w)), (vec!["Asset".to_owned()], steps));
}

// ---- Rename --------------------------------------------------------------------------------------------------------------------------------

/// Rename puts the name into a box in its row; Enter commits it, Escape leaves it, and a blank name or one another set has is refused in words.
#[test]
fn rename_edits_the_name_in_its_row() {
    let (mut w, a, _) = two_shapes();
    run_command(&mut w, "shapedata.set_add", json!({"name": "Asset"}));
    run_command(&mut w, "shapedata.set_add", json!({"name": "Other"}));
    open_sets_pane(&mut w);
    click_on(&mut w, "pane.sets.row.1");
    click_on(&mut w, "pane.sets.rename");
    assert!(drawn(&w, "pane.sets.rename_box"), "an editor in the row");
    type_text(&mut w, "Equipment");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(!drawn(&w, "pane.sets.rename_box"));
    assert_eq!(set_names(&mut w), ["Asset", "Equipment"]);
    // Escape leaves it.
    click_on(&mut w, "pane.sets.rename");
    type_text(&mut w, "Zzz");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!drawn(&w, "pane.sets.rename_box"));
    assert_eq!(set_names(&mut w), ["Asset", "Equipment"]);
    assert_eq!(w.state().selection(), [a], "the Escape was the box's: the shape stays selected");
    // A name another set has is refused in words, and the box stays to be put right.
    click_on(&mut w, "pane.sets.rename");
    type_text(&mut w, "Asset");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(drawn(&w, "pane.sets.error"), "refused in words");
    assert!(drawn(&w, "pane.sets.rename_box"), "the box stays");
    assert_eq!(set_names(&mut w), ["Asset", "Equipment"]);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!drawn(&w, "pane.sets.error"), "Escape clears the refusal");
    // A blank name is refused too.
    click_on(&mut w, "pane.sets.rename");
    key(&mut w, Key::A, ctrl());
    key(&mut w, Key::Backspace, Modifiers::NONE);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(drawn(&w, "pane.sets.error"));
    assert_eq!(set_names(&mut w), ["Asset", "Equipment"]);
}

// ---- Define... ------------------------------------------------------------------------------------------------------------------------------

/// Define... opens the Define Shape Data dialog on the chosen set's fields; OK changes the set, in one step, and not the shapes it was applied to.
#[test]
fn define_opens_the_dialog_on_the_sets_fields_and_ok_changes_only_the_set() {
    let (mut w, a, b) = two_shapes();
    run_command(&mut w, "shapedata.set_add", json!({"name": "Asset", "source": "shape", "shape": a}));
    run_command(&mut w, "shapedata.set_apply", json!({"sets": ["Asset"], "ids": [b]}));
    select(&mut w, &[]);
    open_sets_pane(&mut w);
    click_on(&mut w, "pane.sets.define");
    let state = w.state().window_state()["shapeData"]["define"].clone();
    assert_eq!(state["set"], "Asset", "the dialog is on the set, with no shape selected");
    assert_eq!(state["fields"][0]["row"], "Owner");
    assert!(w.query_by_label("Define Shape Data - Asset").is_some(), "its title names the set");
    type_over(&mut w, "data.label", "Keeper");
    let steps = undo_steps(&w);
    click_on(&mut w, "data.ok");
    assert!(w.state().window_state()["shapeData"]["define"].is_null(), "the dialog closed");
    assert_eq!(undo_steps(&w), steps + 1, "one step");
    assert_eq!(set_fields(&mut w, "Asset")[0]["label"], "Keeper");
    let shape = w.state_mut().execute("shapedata.list", &json!({"id": b})).unwrap();
    assert_eq!(shape["fields"][0]["label"], "Owner", "the shape keeps what it was given");
}

/// Cancel in the Define dialog of a set sends nothing, and New adds a field to the set on OK.
#[test]
fn define_on_a_set_adds_a_field_and_cancel_sends_nothing() {
    let (mut w, _, _) = two_shapes();
    run_command(&mut w, "shapedata.set_add", json!({"name": "Asset"}));
    open_sets_pane(&mut w);
    click_on(&mut w, "pane.sets.define");
    let steps = undo_steps(&w);
    click_on(&mut w, "data.new");
    type_over(&mut w, "data.label", "Cost");
    click_on(&mut w, "data.cancel");
    assert_eq!((undo_steps(&w), set_fields(&mut w, "Asset").len()), (steps, 1));
    click_on(&mut w, "pane.sets.define");
    click_on(&mut w, "data.new");
    type_over(&mut w, "data.label", "Cost");
    click_on(&mut w, "data.ok");
    let rows: Vec<String> = set_fields(&mut w, "Asset").iter().map(|f| f["row"].as_str().unwrap().to_owned()).collect();
    assert_eq!(rows, ["Property1", "Cost"]);
}

// ---- the window's commands -------------------------------------------------------------------------------------------------------------------

/// A program opens the dialogs with the window's commands and closes them; each refuses in words what it cannot do.
#[test]
fn the_window_commands_open_and_close_the_dialogs() {
    let (mut w, _, _) = two_shapes();
    run_command(&mut w, "window.addShapeDataSet", json!({}));
    assert!(!add_state(&w).is_null());
    run_command(&mut w, "window.addShapeDataSet", json!({"close": true}));
    assert!(add_state(&w).is_null());
    assert!(w.state_mut().execute("window.deleteShapeDataSet", &json!({"name": "Nowhere"})).is_err(), "no such set");
    run_command(&mut w, "shapedata.set_add", json!({"name": "Asset"}));
    run_command(&mut w, "window.deleteShapeDataSet", json!({"name": "Asset"}));
    assert_eq!(w.state().window_state()["shapeData"]["deleteSet"], "Asset");
    run_command(&mut w, "window.deleteShapeDataSet", json!({"close": true}));
    assert!(w.state().window_state()["shapeData"]["deleteSet"].is_null());
    assert_eq!(set_names(&mut w), ["Asset"], "closing the question deletes nothing");
    assert!(w.state_mut().execute("window.defineShapeData", &json!({"set": "Nowhere"})).is_err(), "no such set");
    run_command(&mut w, "window.defineShapeData", json!({"set": "Asset"}));
    assert_eq!(w.state().window_state()["shapeData"]["define"]["set"], "Asset");
}

/// A new drawing forgets the ticks and closes the dialogs.
#[test]
fn another_drawing_closes_the_dialogs_of_sets() {
    let (mut w, _, _) = two_shapes();
    run_command(&mut w, "shapedata.set_add", json!({"name": "Asset"}));
    open_sets_pane(&mut w);
    click_on(&mut w, "pane.sets.tick.0");
    run_command(&mut w, "window.addShapeDataSet", json!({}));
    run_command(&mut w, "file.new", json!({}));
    assert!(add_state(&w).is_null());
    assert!(!drawn(&w, "pane.sets.row.0"), "the new drawing has no sets");
}

// ---- a look --------------------------------------------------------------------------------------------------------------------------------

/// Writes the window's frame as `<name>.png` into the folder `SHAPEDATA_SETS_FRAMES` names, when it names one. Nothing is asserted on it.
fn look(w: &mut Window, textures: &crate::stencils::Textures, name: &str) {
    let Some(dir) = std::env::var_os("SHAPEDATA_SETS_FRAMES") else { return };
    w.advance(std::time::Duration::from_secs(1));
    w.rest();
    let frame = crate::stencils::paint(w, textures);
    crate::stencils::save_png(&std::path::PathBuf::from(dir).join(format!("{name}.png")), frame);
}

/// The pane and its dialogs in a wide and a narrow window.
#[test]
fn the_pane_and_its_dialogs_draw_in_a_wide_and_a_narrow_window() {
    for (width, height, name) in [(1280.0, 900.0, "wide"), (800.0, 600.0, "narrow")] {
        let textures = crate::stencils::Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
        let mut w = crate::support::fast_window_with(app, [width, height], textures.clone());
        w.rest();
        run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 5.0, "y": 5.0}));
        let id = shape_ids(&w)[0];
        select(&mut w, &[id]);
        open_sets_pane(&mut w);
        look(&mut w, &textures, &format!("{name}-1-no-sets"));
        run_command(&mut w, "shapedata.define", json!({"id": id, "fields": [{"label": "Owner", "name": "Owner", "type": "string"}]}));
        for set in ["Asset", "A very long shape data set name that does not fit the pane at all", "Network"] {
            run_command(&mut w, "shapedata.set_add", json!({"name": set, "source": "shape", "shape": id}));
        }
        look(&mut w, &textures, &format!("{name}-2-sets-none-ticked"));
        click_on(&mut w, "pane.sets.tick.0");
        look(&mut w, &textures, &format!("{name}-3-one-ticked"));
        click_on(&mut w, "pane.sets.rename");
        look(&mut w, &textures, &format!("{name}-4-rename"));
        key(&mut w, Key::Escape, Modifiers::NONE);
        click_on(&mut w, "pane.sets.add");
        look(&mut w, &textures, &format!("{name}-5-add"));
        click_on(&mut w, "setadd.ok");
        look(&mut w, &textures, &format!("{name}-6-name-required"));
        click_on(&mut w, "setname.ok");
        click_on(&mut w, "setadd.source.set");
        click_on(&mut w, "setadd.existing");
        look(&mut w, &textures, &format!("{name}-7-existing-list"));
        key(&mut w, Key::Escape, Modifiers::NONE);
        click_on(&mut w, "setadd.cancel");
        click_on(&mut w, "pane.sets.delete");
        look(&mut w, &textures, &format!("{name}-8-delete-question"));
        click_on(&mut w, "setdelete.no");
        click_on(&mut w, "pane.sets.define");
        look(&mut w, &textures, &format!("{name}-9-define-on-a-set"));
        click_on(&mut w, "data.cancel");
        // A set given to a shape that is then protected: Delete shows the message with only an OK.
        run_command(&mut w, "shapedata.set_apply", json!({"sets": ["Asset"], "ids": [id]}));
        protect(&mut w, id);
        click_on(&mut w, "pane.sets.delete");
        look(&mut w, &textures, &format!("{name}-10-protected-message"));
        click_on(&mut w, "setprotected.ok");
        assert_eq!(w.state().ui_panics(), 0);
    }
}
