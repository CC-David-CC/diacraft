//! Edit Data Graphic and New Data Graphic, the Advanced Data Graphics menu and a shape's right-click row.
//! The pointer and the keys are given to egui as a person's would be; what is checked is the drawing the commands changed, what the dialog holds and what
//! the window drew.

use std::time::Duration;

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::ribbon::spec;
use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::editing::key;
use crate::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, click, elements_named, fast_window_with, press, run_command};

/// Tall and wide enough for the whole dialog, and for the Data tab with its last group in the open.
const SIZE: [f32; 2] = [2400.0, 1100.0];

fn run(w: &mut Window, id: &str, params: Value) -> Value {
    w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("{id}: {e}"))
}

/// Writes the window's frame as `<name>.png` into the folder `DGEDIT_FRAMES` names, when it names one. Nothing is asserted on it.
fn look(w: &mut Window, textures: &Textures, name: &str) {
    let Some(dir) = std::env::var_os("DGEDIT_FRAMES") else { return };
    w.advance(Duration::from_secs(1));
    w.rest();
    let frame = paint(w, textures);
    save_png(&std::path::PathBuf::from(dir).join(format!("{name}.png")), frame);
}

/// A rectangle at `x` whose Status and Value fields hold what is given.
fn with_fields(w: &mut Window, x: f64, status: &str, value: &str) -> u32 {
    let id = run(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 6.0}))["id"].as_u64().unwrap() as u32;
    run(
        w,
        "shapedata.define",
        json!({"id": id, "fields": [
            {"label": "Status", "name": "Status", "type": "string", "value": status, "sort_key": "1"},
            {"label": "Value", "name": "Value", "type": "number", "value": value, "sort_key": "2"}
        ]}),
    );
    id
}

/// The drawing: a data graphic called Graphic of two items (Status as a text, Value as a data bar) on three shapes, the first selected, and a fourth shape that has none.
fn window_with_graphic() -> (Window, Textures, [u32; 3], u32) {
    let textures = Textures::default();
    let session = diacraft_testkit::fixtures::landscape_session();
    let mut w = fast_window_with(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), SIZE, textures.clone());
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    let ids = [("On", "21", 2.0), ("Off", "42", 4.5), ("On", "63", 7.0)].map(|(status, value, x)| with_fields(&mut w, x, status, value));
    let plain = with_fields(&mut w, 9.5, "Idle", "5");
    run(
        &mut w,
        "data_graphic.define",
        json!({"name": "Graphic", "items": [{"type": "text", "field": "{Status}"}, {"type": "data_bar", "field": "{Value}"}]}),
    );
    run(&mut w, "data_graphic.apply", json!({"graphic": "Graphic", "ids": ids}));
    run_command(&mut w, "window.tab", json!({"tab": "Data"}));
    w.state_mut().select(&[ids[0]]);
    w.rest();
    (w, textures, ids, plain)
}

/// What Edit Data Graphic or New Data Graphic holds, or null when it is closed.
fn dialog(w: &Window) -> Value {
    w.state().window_state()["dataGraphicEdit"].clone()
}

fn item_dialog(w: &Window) -> Value {
    w.state().window_state()["dataGraphicItem"].clone()
}

fn open_edit(w: &mut Window) {
    run_command(w, "window.editDataGraphic", json!({}));
    assert!(!dialog(w).is_null(), "Edit Data Graphic opens");
}

fn click_on(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// Opens the list `list` and presses its entry `entry`.
fn choose(w: &mut Window, list: &str, entry: &str) {
    click_on(w, list);
    click_on(w, entry);
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn next_undo(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

fn definitions(w: &mut Window) -> Vec<Value> {
    run(w, "data_graphic.list", json!({"page": 1}))["definitions"].as_array().unwrap().clone()
}

/// The definition of the drawing called `name`.
fn definition(w: &mut Window, name: &str) -> Value {
    definitions(w).into_iter().find(|d| d["name"] == json!(name)).unwrap_or_else(|| panic!("the drawing has no data graphic called {name}"))
}

/// The data graphic each shape names, by shape.
fn named_by(w: &mut Window, shape: u32) -> Value {
    let listed = run(w, "data_graphic.list", json!({"page": 1}));
    listed["shapes"].as_array().unwrap().iter().find(|h| h["shape"] == json!(shape)).map_or(Value::Null, |h| h["definition"].clone())
}

fn fields_of(definition: &Value) -> Vec<String> {
    definition["items"].as_array().unwrap().iter().map(|i| i["field"].as_str().unwrap().to_owned()).collect()
}

/// Whether the text of the shape is hidden by its data graphic.
fn text_hidden(w: &mut Window, id: u32) -> bool {
    let said = run(w, "sheet.cell", json!({"id": id, "page": 1, "cell": "HideText"}));
    // A truth cell answers as a truth, a number or its words, by what it is read as.
    let value = &said["value"];
    value == &json!(true) || value.as_f64() == Some(1.0) || matches!(value.as_str(), Some("1" | "TRUE" | "True" | "true"))
}

/// Whether the drawing gives a shape a data graphic when it is linked: the document sheet's cell, on when the drawing has none.
fn after_link_on(w: &Window) -> bool {
    let doc = w.state().session().document().unwrap();
    doc.sheet.cell("DataGraphicAfterLink").and_then(|c| c.value.as_ref()).and_then(|v| v.number()).is_none_or(|n| n != 0.0)
}

fn rows(w: &Window) -> Vec<String> {
    dialog(w)["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| format!("{}:{}", i["displayedAs"].as_str().unwrap(), i["field"].as_str().unwrap()))
        .collect()
}

#[test]
fn hide_shape_text_with_all_shapes_chosen_hides_the_text_of_the_three_shapes_in_one_undo_step() {
    let (mut w, textures, ids, _) = window_with_graphic();
    open_edit(&mut w);
    look(&mut w, &textures, "edit-data-graphic");
    let held = dialog(&w);
    assert_eq!(held["title"], json!("Edit Data Graphic: Graphic"));
    assert_eq!(held["scope"], json!("all"), "All shapes with this data graphic is the one chosen");
    assert_eq!(held["defaultPosition"], json!({"horizontal": "Far Right", "vertical": "Middle"}));
    assert_eq!((held["showBorder"].clone(), held["hidesText"].clone()), (json!(false), json!(false)), "both options are clear");
    assert_eq!(rows(&w), ["Text:Status", "Data Bar:Value"]);
    assert!(ids.iter().all(|id| !text_hidden(&mut w, *id)));

    click_on(&mut w, "dgedit.hide_text");
    assert_eq!(dialog(&w)["hidesText"], json!(true));
    let steps = undo_steps(&w);
    click_on(&mut w, "dgedit.ok");
    assert!(dialog(&w).is_null(), "OK closes the dialog");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert!(ids.iter().all(|id| text_hidden(&mut w, *id)), "the three shapes' texts are hidden");
    assert_eq!(definitions(&mut w).len(), 1);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn with_only_selected_shapes_the_one_shape_selected_gets_a_copy_and_the_others_stay_as_they_were() {
    let (mut w, textures, ids, _) = window_with_graphic();
    open_edit(&mut w);
    assert!(is_enabled(&w, "dgedit.scope.selected"), "a shape is selected");
    click_on(&mut w, "dgedit.hide_text");
    click_on(&mut w, "dgedit.scope.selected");
    assert_eq!(dialog(&w)["scope"], json!("selected"));
    look(&mut w, &textures, "edit-data-graphic-selected");
    let steps = undo_steps(&w);
    click_on(&mut w, "dgedit.ok");
    assert!(dialog(&w).is_null());
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert!(text_hidden(&mut w, ids[0]), "the shape selected has its text hidden");
    assert!(!text_hidden(&mut w, ids[1]) && !text_hidden(&mut w, ids[2]), "the other two are unchanged");
    assert_eq!(definitions(&mut w).len(), 2, "two data graphics in Available Data Graphics");
    assert_eq!(named_by(&mut w, ids[1]), json!("Graphic"));
    assert_ne!(named_by(&mut w, ids[0]), json!("Graphic"), "the shape selected has a copy");
}

#[test]
fn only_selected_shapes_waits_for_a_shape() {
    let (mut w, _, ids, _) = window_with_graphic();
    w.state_mut().select(&[]);
    w.rest();
    // With nothing selected, the dialog is greyed as a command: the person selects a shape first.
    assert!(w.state().command_enabled("window.editDataGraphic").is_err());
    w.state_mut().select(&[ids[1]]);
    w.rest();
    open_edit(&mut w);
    assert!(is_enabled(&w, "dgedit.scope.selected"));
    assert_eq!(dialog(&w)["shapes"], json!([ids[1]]));
}

#[test]
fn cancel_and_escape_change_nothing() {
    let (mut w, _, ids, _) = window_with_graphic();
    let steps = undo_steps(&w);
    open_edit(&mut w);
    click_on(&mut w, "dgedit.hide_text");
    click_on(&mut w, "dgedit.cancel");
    assert!(dialog(&w).is_null());
    assert_eq!(undo_steps(&w), steps, "Cancel makes no undo step");
    assert!(!text_hidden(&mut w, ids[0]));

    open_edit(&mut w);
    click_on(&mut w, "dgedit.delete");
    assert_eq!(definition(&mut w, "Graphic")["items"].as_array().unwrap().len(), 2, "no row was chosen to delete");
    click_on(&mut w, "dgedit.row.0");
    click_on(&mut w, "dgedit.delete");
    assert_eq!(rows(&w).len(), 1);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(dialog(&w).is_null(), "Escape closes the dialog");
    assert_eq!(undo_steps(&w), steps, "Escape makes no undo step");
    assert_eq!(definition(&mut w, "Graphic")["items"].as_array().unwrap().len(), 2);
}

// ------------------------------------------------------------------------------------------------------------------ what the census saw

/// The toolbar's captions, the Horizontal list's order and the buttons' states of the reference's dialog (`data-graphics.md`, census part 22 ask 3).
#[test]
fn the_toolbar_reads_the_horizontal_list_goes_and_apply_greys_as_the_census_saw_them() {
    let (mut w, _, _, _) = window_with_graphic();
    open_edit(&mut w);
    for caption in ["New Item...", "Edit Item...", "Delete", "Move Up", "Move Down"] {
        assert!(w.query_all_by_label(caption).count() >= 1, "{caption} is a caption of the toolbar");
    }
    click_on(&mut w, "dgedit.row.0");
    assert!(!is_enabled(&w, "dgedit.up") && is_enabled(&w, "dgedit.down"), "on the first row only Move Up is greyed");
    click_on(&mut w, "dgedit.row.1");
    assert!(is_enabled(&w, "dgedit.up") && !is_enabled(&w, "dgedit.down"), "on the last row Move Down is greyed and Move Up is live");

    click_on(&mut w, "dgedit.horizontal");
    let order: Vec<String> = elements_named(&w, "dgedit.horizontal.").into_iter().map(|(name, ..)| name).collect();
    let want = ["far_left", "left_edge", "left", "center", "right", "right_edge", "far_right"];
    assert_eq!(order, want.map(|word| format!("dgedit.horizontal.{word}")), "Far Left to Far Right");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!dialog(&w).is_null(), "Escape closed the list and not the dialog");

    // Apply waits for a change; Help, OK and Cancel are live.
    assert!(!is_enabled(&w, "dgedit.apply"), "nothing has changed");
    assert!(is_enabled(&w, "dgedit.ok") && is_enabled(&w, "dgedit.cancel"));
    click_on(&mut w, "dgedit.hide_text");
    assert!(is_enabled(&w, "dgedit.apply"), "a change wakes Apply");
    click_on(&mut w, "dgedit.hide_text");
    assert!(!is_enabled(&w, "dgedit.apply"), "a change put back is no change");
    let steps = undo_steps(&w);
    click_on(&mut w, "dgedit.ok");
    assert!(dialog(&w).is_null(), "OK is live with nothing changed, and closes the dialog");
    assert_eq!(undo_steps(&w), steps, "it makes no step");
}

// ------------------------------------------------------------------------------------------------------------------ the item toolbar

#[test]
fn new_item_adds_to_the_draft_and_the_drawing_changes_with_ok_alone() {
    let (mut w, _, _, _) = window_with_graphic();
    open_edit(&mut w);
    let steps = undo_steps(&w);
    click_on(&mut w, "dgedit.new_item");
    let item = item_dialog(&w);
    assert_eq!((item["title"].clone(), item["draft"].clone()), (json!("New Item"), json!(true)), "Edit Item opens for a new item, over this dialog");
    choose(&mut w, "dgitem.field", "dgitem.field.1");
    choose(&mut w, "dgitem.type", "dgitem.type.color_by_value");
    click_on(&mut w, "dgitem.ok");
    assert!(item_dialog(&w).is_null(), "its OK closes it");
    assert!(!dialog(&w).is_null(), "and leaves Edit Data Graphic open");
    assert_eq!(rows(&w), ["Text:Status", "Data Bar:Value", "Color by Value:Value"], "a new item stands last in the draft, Color by Value included");
    let positions: Vec<Value> = dialog(&w)["items"].as_array().unwrap().iter().map(|i| i["position"].clone()).collect();
    assert_eq!(positions, [json!("Default"), json!("Default"), json!("")], "a Color by Value item has no position: its cell is blank (census)");
    assert_eq!(undo_steps(&w), steps, "the item went to the draft and the drawing is as it was");
    assert_eq!(definition(&mut w, "Graphic")["items"].as_array().unwrap().len(), 2);

    click_on(&mut w, "dgedit.ok");
    assert_eq!(undo_steps(&w), steps + 1, "OK sends one command");
    let made = definition(&mut w, "Graphic");
    let kinds: Vec<&str> = made["items"].as_array().unwrap().iter().map(|i| i["type"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["color_by_value", "text", "data_bar"], "once the definition is written the Color by Value item stands first");
    assert_eq!(fields_of(&made), ["{Value}", "{Status}", "{Value}"]);
}

/// Edit Data Graphic opened on a graphic with a Color by Value item lists it first, and Move Up is greyed on the first row.
#[test]
fn a_color_by_value_item_stands_first_when_the_dialog_opens_on_the_written_graphic_and_move_up_is_greyed_on_it() {
    let (mut w, _, _, _) = window_with_graphic();
    run(&mut w, "data_graphic.item", json!({"name": "Graphic", "item": {"type": "color_by_value", "field": "{Value}"}}));
    open_edit(&mut w);
    assert_eq!(rows(&w), ["Color by Value:Value", "Text:Status", "Data Bar:Value"]);
    click_on(&mut w, "dgedit.row.0");
    assert!(!is_enabled(&w, "dgedit.up"), "Move Up is greyed on the first row");
    click_on(&mut w, "dgedit.row.1");
    assert!(
        !is_enabled(&w, "dgedit.up") && is_enabled(&w, "dgedit.down"),
        "the first item that draws has the Color by Value item above it, which it does not move past"
    );
    click_on(&mut w, "dgedit.row.2");
    assert!(is_enabled(&w, "dgedit.up") && !is_enabled(&w, "dgedit.down"), "the last row: Move Up is live and Move Down greyed");
    let steps = undo_steps(&w);
    click_on(&mut w, "dgedit.ok");
    assert_eq!(undo_steps(&w), steps, "OK with nothing changed is no step");
}

#[test]
fn the_arrows_move_the_row_chosen_and_ok_keeps_the_order_in_one_undo_step() {
    let (mut w, _, ids, _) = window_with_graphic();
    open_edit(&mut w);
    assert!(!is_enabled(&w, "dgedit.up") && !is_enabled(&w, "dgedit.down"), "no row is chosen");
    assert!(!is_enabled(&w, "dgedit.edit_item") && !is_enabled(&w, "dgedit.delete"));
    click_on(&mut w, "dgedit.row.1");
    assert_eq!(dialog(&w)["selectedRow"], json!(1));
    assert!(is_enabled(&w, "dgedit.up") && !is_enabled(&w, "dgedit.down"), "the last row goes up and no further down");
    click_on(&mut w, "dgedit.up");
    assert_eq!(rows(&w), ["Data Bar:Value", "Text:Status"]);
    assert_eq!(dialog(&w)["selectedRow"], json!(0), "the row chosen goes with the item");
    assert!(!is_enabled(&w, "dgedit.up") && is_enabled(&w, "dgedit.down"));
    assert_eq!(fields_of(&definition(&mut w, "Graphic")), ["{Status}", "{Value}"], "the drawing is as it was");

    let steps = undo_steps(&w);
    click_on(&mut w, "dgedit.ok");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert_eq!(fields_of(&definition(&mut w, "Graphic")), ["{Value}", "{Status}"]);
    assert_eq!(named_by(&mut w, ids[0]), json!("Graphic"), "the shapes keep their data graphic");
}

#[test]
fn delete_takes_the_row_out_and_edit_item_opens_the_item_of_the_row() {
    let (mut w, _, _, _) = window_with_graphic();
    open_edit(&mut w);
    click_on(&mut w, "dgedit.row.1");
    click_on(&mut w, "dgedit.edit_item");
    let item = item_dialog(&w);
    assert_eq!((item["title"].clone(), item["index"].clone(), item["draft"].clone()), (json!("Edit Item"), json!(2), json!(true)));
    assert_eq!(item["fieldEnabled"], json!(false), "the Data field is greyed for an item that exists");
    assert_eq!(item["item"]["field"], json!("{Value}"));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(item_dialog(&w).is_null(), "Escape closes Edit Item first");
    assert!(!dialog(&w).is_null(), "and not the dialog under it");

    click_on(&mut w, "dgedit.row.0");
    click_on(&mut w, "dgedit.delete");
    assert_eq!(rows(&w), ["Data Bar:Value"]);
    assert_eq!(dialog(&w)["selectedRow"], json!(0), "the next row is chosen");
    click_on(&mut w, "dgedit.ok");
    assert_eq!(fields_of(&definition(&mut w, "Graphic")), ["{Value}"]);
}

#[test]
fn the_default_position_and_the_border_are_sent_with_the_items() {
    let (mut w, _, _, _) = window_with_graphic();
    open_edit(&mut w);
    choose(&mut w, "dgedit.horizontal", "dgedit.horizontal.far_left");
    choose(&mut w, "dgedit.vertical", "dgedit.vertical.above");
    click_on(&mut w, "dgedit.border");
    assert_eq!(dialog(&w)["defaultPosition"], json!({"horizontal": "Far Left", "vertical": "Above Shape"}));
    click_on(&mut w, "dgedit.ok");
    let made = definition(&mut w, "Graphic");
    assert_eq!(made["default_position"], json!({"horizontal": 0, "vertical": 6}));
    assert_eq!(made["show_border"], json!(true));
    assert_eq!(made["items"][0]["use_default_position"], json!(true), "the items that use the default follow it");
}

// ------------------------------------------------------------------------------------------------------------------ New Data Graphic

#[test]
fn new_data_graphic_waits_for_an_item_makes_one_data_graphic_and_gives_it_to_the_shape_selected() {
    let (mut w, textures, ids, plain) = window_with_graphic();
    w.state_mut().select(&[plain]);
    w.rest();
    run_command(&mut w, "window.newDataGraphic", json!({}));
    look(&mut w, &textures, "new-data-graphic");
    let held = dialog(&w);
    assert_eq!(held["title"], json!("New Data Graphic"));
    assert!(held["items"].as_array().unwrap().is_empty());
    assert_eq!(held["defaultPosition"], json!({"horizontal": "Far Right", "vertical": "Middle"}));
    assert!(held["why"].is_string(), "{held}");
    assert!(!is_enabled(&w, "dgedit.ok") && !is_enabled(&w, "dgedit.apply"), "OK and Apply wait for an item");
    assert!(w.state().element("dgedit.scope.all").is_none(), "no shape has this data graphic yet, so there is no Apply changes to");

    click_on(&mut w, "dgedit.new_item");
    assert_eq!(item_dialog(&w)["item"]["field"], json!("{Status}"), "a new item starts on a field of the shape selected");
    click_on(&mut w, "dgitem.ok");
    assert!(is_enabled(&w, "dgedit.ok"));
    let steps = undo_steps(&w);
    // With shapes selected, OK asks whether the new data graphic goes to them (census).
    click_on(&mut w, "dgedit.ok");
    assert_eq!(dialog(&w)["asking"], json!(true), "OK asks first");
    assert_eq!(undo_steps(&w), steps, "nothing is made before the answer");
    look(&mut w, &textures, "new-data-graphic-question");
    click_on(&mut w, "apply_new.yes");
    assert!(dialog(&w).is_null());
    assert_eq!(undo_steps(&w), steps + 1, "one undo step makes the data graphic and gives it to the shape");
    assert_eq!(next_undo(&w).as_deref(), Some("New Data Graphic"), "the step is named as the census read it");
    let names: Vec<Value> = definitions(&mut w).iter().map(|d| d["name"].clone()).collect();
    assert_eq!(names, [json!("Graphic"), json!("Data Graphic")]);
    assert_eq!(named_by(&mut w, plain), json!("Data Graphic"));
    assert_eq!(named_by(&mut w, ids[0]), json!("Graphic"), "the other shapes are as they were");
}

#[test]
fn answering_no_makes_the_data_graphic_and_gives_it_to_no_shape_and_escape_goes_back_to_the_dialog() {
    let (mut w, _, ids, plain) = window_with_graphic();
    w.state_mut().select(&[plain]);
    w.rest();
    run_command(&mut w, "window.newDataGraphic", json!({}));
    click_on(&mut w, "dgedit.new_item");
    click_on(&mut w, "dgitem.ok");
    let steps = undo_steps(&w);
    click_on(&mut w, "dgedit.ok");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(dialog(&w)["asking"], json!(false), "Escape closes the question");
    assert!(!dialog(&w).is_null(), "and leaves the dialog open");
    assert_eq!((undo_steps(&w), definitions(&mut w).len()), (steps, 1), "nothing was made");

    click_on(&mut w, "dgedit.ok");
    click_on(&mut w, "apply_new.no");
    assert!(dialog(&w).is_null());
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(next_undo(&w).as_deref(), Some("New Data Graphic"));
    assert_eq!(definitions(&mut w).len(), 2, "the data graphic is made");
    assert_eq!(named_by(&mut w, plain), Value::Null, "and no shape has it");
    assert_eq!(named_by(&mut w, ids[0]), json!("Graphic"));
}

#[test]
fn applying_the_new_data_graphic_takes_the_place_of_the_one_a_shape_had() {
    let (mut w, _, ids, _) = window_with_graphic();
    run_command(&mut w, "window.newDataGraphic", json!({}));
    click_on(&mut w, "dgedit.new_item");
    click_on(&mut w, "dgitem.ok");
    click_on(&mut w, "dgedit.ok");
    click_on(&mut w, "apply_new.yes");
    assert_eq!(named_by(&mut w, ids[0]), json!("Data Graphic"), "the shape selected has the new one in place of its own");
    assert_eq!((named_by(&mut w, ids[1]), named_by(&mut w, ids[2])), (json!("Graphic"), json!("Graphic")), "the other shapes keep theirs");
    // One Undo takes back the making and the giving together (census): the shape has its own again and the new data graphic is gone.
    run(&mut w, "edit.undo", json!({}));
    assert_eq!(named_by(&mut w, ids[0]), json!("Graphic"), "the shape has its old data graphic back");
    assert_eq!(definitions(&mut w).len(), 1, "the new data graphic is gone");
}

#[test]
fn apply_keeps_the_dialog_open_as_the_edit_data_graphic_of_what_it_made() {
    let (mut w, _, _, plain) = window_with_graphic();
    w.state_mut().select(&[plain]);
    w.rest();
    run_command(&mut w, "window.newDataGraphic", json!({}));
    click_on(&mut w, "dgedit.new_item");
    click_on(&mut w, "dgitem.ok");
    let steps = undo_steps(&w);
    click_on(&mut w, "dgedit.apply");
    click_on(&mut w, "apply_new.yes");
    assert_eq!(undo_steps(&w), steps + 1);
    let held = dialog(&w);
    assert_eq!(held["title"], json!("Edit Data Graphic: Data Graphic"));
    assert_eq!(held["scope"], json!("all"));
    assert!(is_enabled(&w, "dgedit.scope.all"), "it has Apply changes to now");
    assert!(!is_enabled(&w, "dgedit.apply"), "Apply is greyed again, as nothing has changed since");
    assert_eq!(undo_steps(&w), steps + 1);
    click_on(&mut w, "dgedit.cancel");
    assert!(dialog(&w).is_null());
    assert_eq!(definitions(&mut w).len(), 2, "Cancel leaves what Apply made");
}

#[test]
fn a_new_data_graphic_with_no_shape_selected_is_made_and_given_to_none() {
    let (mut w, _, ids, _) = window_with_graphic();
    w.state_mut().select(&[]);
    w.rest();
    run_command(&mut w, "window.newDataGraphic", json!({}));
    click_on(&mut w, "dgedit.new_item");
    click_on(&mut w, "dgitem.ok");
    let steps = undo_steps(&w);
    click_on(&mut w, "dgedit.ok");
    assert!(dialog(&w).is_null(), "with nothing selected no question is asked");
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(next_undo(&w).as_deref(), Some("New Data Graphic"));
    assert_eq!(definitions(&mut w).len(), 2);
    assert_eq!(named_by(&mut w, ids[0]), json!("Graphic"));
}

// ------------------------------------------------------------------------------------------------------------------ the commands

#[test]
fn edit_data_graphic_waits_for_a_selected_shape_that_has_a_data_graphic() {
    let (mut w, _, ids, plain) = window_with_graphic();
    assert!(w.state().command_enabled("window.editDataGraphic").is_ok(), "the first shape is selected and has one");
    w.state_mut().select(&[plain]);
    w.rest();
    let said = w.state().command_enabled("window.editDataGraphic").unwrap_err();
    assert!(said.contains("data graphic"), "{said}");
    w.state_mut().select(&[plain, ids[2]]);
    w.rest();
    assert!(w.state().command_enabled("window.editDataGraphic").is_ok(), "one of the shapes selected has one");
    open_edit(&mut w);
    assert_eq!(dialog(&w)["name"], json!("Graphic"));
    run_command(&mut w, "window.editDataGraphic", json!({"close": true}));
    assert!(dialog(&w).is_null());
    assert!(w.state().command_enabled("window.newDataGraphic").is_ok(), "New Data Graphic needs only a drawing");
}

#[test]
fn the_commands_refuse_in_words() {
    let (mut w, _, _, plain) = window_with_graphic();
    w.state_mut().select(&[plain]);
    w.rest();
    let said = w.state_mut().execute("window.editDataGraphic", &json!({})).unwrap_err().to_string();
    assert!(said.contains("has a data graphic"), "{said}");
    assert!(dialog(&w).is_null(), "a refused call opens nothing");
    let said = w.state_mut().execute("window.newDataGraphic", &json!({"name": "x"})).unwrap_err().to_string();
    assert!(said.contains("unknown parameter"), "{said}");
    assert_eq!(w.state().ui_panics(), 0);
}

// ------------------------------------------------------------------------------------------------------------------ the Advanced Data Graphics menu

fn open_advanced(w: &mut Window) {
    press(w, "ribbon.Data.DataGraphicsGallery");
    w.rest();
}

/// The three rows under the gallery's tiles, as the specification names them.
#[test]
fn the_advanced_menu_rows_read_as_the_census_names_them_and_run_the_commands() {
    let mut found = Vec::new();
    for tab in spec::all_tabs() {
        for group in tab.groups {
            group.walk(&mut |c| {
                if ["DataGraphicCreateNew", "DataGraphicEdit", "DataGraphicApplyAfterLinkingData"].contains(&c.id) {
                    found.push((c.id, c.label, c.command, c.kind == spec::Kind::Check));
                }
            });
        }
    }
    assert_eq!(
        found,
        [
            ("DataGraphicCreateNew", "Create New Data Graphic...", Some("window.newDataGraphic"), false),
            ("DataGraphicEdit", "Edit Data Graphic...", Some("window.editDataGraphic"), false),
            ("DataGraphicApplyAfterLinkingData", "Apply after Linking Data to Shapes", Some("data_graphic.after_link"), true),
        ]
    );
}

#[test]
fn the_advanced_menu_opens_the_dialogs_and_the_check_mark_item_switches_the_setting() {
    let (mut w, textures, _, plain) = window_with_graphic();
    // With a shape that has a data graphic selected, Edit is live, and with one that has none it is not.
    open_advanced(&mut w);
    look(&mut w, &textures, "advanced-menu");
    assert!(
        is_enabled(&w, "menu.DataGraphicCreateNew")
            && is_enabled(&w, "menu.DataGraphicEdit")
            && is_enabled(&w, "menu.DataGraphicApplyAfterLinkingData")
    );
    let row = w.get_by_label("Apply after Linking Data to Shapes");
    assert_eq!(format!("{:?}", row.accesskit_node().toggled()), "Some(True)", "the setting is on in a drawing that says nothing");
    let steps = undo_steps(&w);
    click_on(&mut w, "menu.DataGraphicApplyAfterLinkingData");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert!(!after_link_on(&w), "the drawing says no now");
    open_advanced(&mut w);
    let row = w.get_by_label("Apply after Linking Data to Shapes");
    assert_eq!(format!("{:?}", row.accesskit_node().toggled()), "Some(False)", "the check mark follows the drawing");
    click_on(&mut w, "menu.DataGraphicApplyAfterLinkingData");
    assert!(after_link_on(&w));

    open_advanced(&mut w);
    click_on(&mut w, "menu.DataGraphicEdit");
    assert_eq!(dialog(&w)["title"], json!("Edit Data Graphic: Graphic"));
    run_command(&mut w, "window.editDataGraphic", json!({"close": true}));
    w.state_mut().select(&[plain]);
    w.rest();
    open_advanced(&mut w);
    assert!(!is_enabled(&w, "menu.DataGraphicEdit"), "the shape selected has no data graphic");
    click_on(&mut w, "menu.DataGraphicCreateNew");
    assert_eq!(dialog(&w)["title"], json!("New Data Graphic"));
}

/// A shape's right-click menu has Data, Edit Data Graphic....
#[test]
fn the_shapes_right_click_menu_has_edit_data_graphic_under_data() {
    let mut found = false;
    for ctl in spec::CANVAS_MENU {
        ctl.walk(&mut |c| {
            found |= c.id == "CanvasEditDataGraphic" && c.command == Some("window.editDataGraphic") && c.label == "Edit Data Graphic..."
        });
    }
    assert!(found, "the Data submenu of a shape's menu holds the row");
}
