//! Column Settings and Types and Units of the External Data window, vectors
//! And the drag of a heading's edge. The pointer and the keys are given to egui as a person's would be, and what is checked is what the window drew and
//! what the drawing holds.
//!
//! No command imports a file yet, so the tests add the data sets to the model as an import will, in one undo step named Import Data.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::doc::data_sets::{Column, ColumnType, Key as RowKey, NewDataSet};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::accesskit::Role;
use egui::{Key, Modifiers, Rect, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::editing::{key, type_text};
use crate::saving::ctrl;
use crate::support::{Rest, Window, click, drag, elements_named, fast_window, run_command};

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

/// The spec's data set Parts, with `Qty` of the type given: the text column Part and three rows (ids 1 to 3).
fn parts_with(qty: ColumnType) -> NewDataSet {
    let columns = vec![column("Part", ColumnType::String), column("Qty", qty)];
    table("Parts", columns, vec![cells(&["Bolt", "12"]), cells(&["Nut", "40"]), cells(&["Washer", "7"])])
}

fn parts() -> NewDataSet {
    parts_with(ColumnType::Number)
}

fn bins() -> NewDataSet {
    table("Bins", vec![column("Bin", ColumnType::String)], vec![cells(&["North"])])
}

fn drawing(sets: Vec<NewDataSet>) -> Session {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    for new in sets {
        s.edit("Import Data", |d| Ok(Arc::make_mut(&mut d.data_sets).add(new).unwrap())).unwrap();
    }
    s
}

/// A rectangle dropped on page 1 with its middle at (`x`, 5), and its id.
fn rect_on(s: &mut Session, x: f64) -> u32 {
    let made = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 5.0})).unwrap();
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

// ---- the window --------------------------------------------------------------------------------------------------------------------------

fn window_on(session: Session) -> Window {
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    w
}

/// A window on `session` with the External Data window open.
fn shown_on(session: Session) -> Window {
    let mut w = window_on(session);
    run_command(&mut w, "window.externalData", json!({"shown": true}));
    w
}

/// What the window state says of Column Settings: null while it is closed.
fn dialog(w: &Window) -> Value {
    w.state().window_state()["externalData"]["columnSettings"].clone()
}

/// What the window state says of Types and Units: null while it is closed.
fn types(w: &Window) -> Value {
    dialog(w)["typesAndUnits"].clone()
}

fn open_columns(w: &mut Window) {
    run_command(w, "window.columnSettings", json!({}));
    assert!(!dialog(w).is_null(), "Column Settings opens");
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn press_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    click(w, at);
    w.rest();
}

/// Presses the entry of an open list that says `words`.
fn press_entry(w: &mut Window, words: &str) {
    let at = w.get_by_role_and_label(Role::Button, words).rect().center();
    click(w, at);
    w.rest();
}

/// Presses the box `name` and puts `text` in place of what it holds.
fn type_into(w: &mut Window, name: &str, text: &str) {
    press_on(w, name);
    key(w, Key::A, ctrl());
    type_text(w, text);
}

/// Rename, the new name typed over the old and ended with Enter.
fn rename_to(w: &mut Window, name: &str) {
    press_on(w, "columns.rename");
    key(w, Key::A, ctrl());
    type_text(w, name);
    key(w, Key::Enter, Modifiers::NONE);
}

fn choose_type(w: &mut Window, word: &str) {
    press_on(w, "types.type");
    press_on(w, &format!("types.type.{word}"));
    assert_eq!(types(w)["type"], word);
}

/// The boxes of Types and Units under Type that are live, as the frame drew them.
fn live_boxes(w: &Window) -> Vec<&'static str> {
    ["types.units", "types.duration", "types.currency", "types.calendar", "types.language", "types.hyperlink"]
        .into_iter()
        .filter(|name| enabled(w, name))
        .collect()
}

fn columns(w: &mut Window) -> Vec<Value> {
    let sets = w.state_mut().execute("data.sets", &json!({})).unwrap();
    sets["sets"][0]["columns"].as_array().unwrap().clone()
}

fn display_names(w: &mut Window) -> Vec<String> {
    columns(w).iter().map(|c| c["display_name"].as_str().unwrap().to_owned()).collect()
}

/// The shape data field of shape `id` that is the row `row`.
fn field_of(w: &mut Window, id: u32, row: &str) -> Value {
    let listed = w.state_mut().execute("shapedata.list", &json!({"id": id, "hidden": true})).unwrap();
    let found = listed["fields"].as_array().unwrap().iter().find(|f| f["row"] == row);
    found.unwrap_or_else(|| panic!("no field {row} in {listed}")).clone()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn undo_label(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label().map(str::to_owned))
}

/// The columns the grid drew a heading for, left to right, by their place among a row's values.
fn headings(w: &Window) -> Vec<usize> {
    let mut found: Vec<(f32, usize)> = elements_named(w, "externaldata.heading.")
        .into_iter()
        .map(|(name, r, _)| (r.left(), name.trim_start_matches("externaldata.heading.").parse().unwrap()))
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|(_, n)| n).collect()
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

// ----: Column Settings -----------------------------------------------------------------------------------------------------

#[test]
fn move_up_and_width_one_undo_step() {
    let mut w = shown_on(drawing(vec![parts()]));
    open_columns(&mut w);
    assert_eq!(dialog(&w)["chosen"], 0, "the first column is highlighted");
    assert!(!enabled(&w, "columns.up") && enabled(&w, "columns.down"), "the first column cannot go up");
    let steps = undo_steps(&w);
    press_on(&mut w, "columns.line.1");
    assert!(enabled(&w, "columns.up") && !enabled(&w, "columns.down"), "the last column cannot go down");
    press_on(&mut w, "columns.up");
    type_into(&mut w, "columns.width", "80");
    assert_eq!(undo_steps(&w), steps, "everything is a draft until OK");
    press_on(&mut w, "columns.ok");
    assert!(dialog(&w).is_null(), "OK closes the dialog: {}", dialog(&w));
    assert_eq!(headings(&w), [1, 0], "Qty, then Part");
    assert!((rect_of(&w, "externaldata.heading.1").width() - 80.0).abs() < 0.5, "{:?}", rect_of(&w, "externaldata.heading.1"));
    assert_eq!((undo_steps(&w), undo_label(&w).as_deref()), (steps + 1, Some("Column Settings")));
    open_columns(&mut w);
    assert_eq!(dialog(&w)["columns"][0]["identity"], "Qty");
    assert!(!enabled(&w, "columns.up"), "Qty is first now");
}

#[test]
fn rename_refused_when_taken_then_reset_name() {
    let mut s = drawing(vec![parts()]);
    let shape = rect_on(&mut s, 3.0);
    s.execute("data.link", &json!({"set": 1, "row": 1, "shapes": [shape]})).unwrap();
    let mut w = shown_on(s);
    let steps = undo_steps(&w);
    open_columns(&mut w);
    rename_to(&mut w, "Qty");
    press_on(&mut w, "columns.ok");
    let said = dialog(&w)["error"].as_str().unwrap_or_default().to_owned();
    assert!(said.contains("Another column is called \"Qty\""), "{}", dialog(&w));
    assert!(drawn(&w, "columns.error"));
    assert_eq!(dialog(&w)["columns"][0]["name"], "Part", "the old name stays");
    assert_eq!(undo_steps(&w), steps);
    assert_eq!(display_names(&mut w), ["Part", "Qty"]);

    rename_to(&mut w, "Item");
    press_on(&mut w, "columns.ok");
    assert!(dialog(&w).is_null(), "{}", dialog(&w));
    assert!(paints(&w, "Item"), "the heading says Item");
    assert_eq!(field_of(&mut w, shape, "_VisDM_Part")["label"], "Item", "the linked shape's field is labelled Item");

    open_columns(&mut w);
    press_on(&mut w, "columns.reset");
    assert_eq!(dialog(&w)["columns"][0]["name"], "Part");
    press_on(&mut w, "columns.ok");
    assert_eq!(display_names(&mut w), ["Part", "Qty"]);
    assert_eq!(field_of(&mut w, shape, "_VisDM_Part")["label"], "Part");
    assert_eq!(undo_steps(&w), steps + 2);
}

#[test]
fn width_out_of_range_refused() {
    let mut w = shown_on(drawing(vec![parts()]));
    let steps = undo_steps(&w);
    open_columns(&mut w);
    type_into(&mut w, "columns.width", "5");
    press_on(&mut w, "columns.ok");
    let said = dialog(&w)["error"].as_str().unwrap_or_default().to_owned();
    assert!(said.contains("16 to 2,000"), "{}", dialog(&w));
    assert_eq!(undo_steps(&w), steps);
    assert_eq!(columns(&mut w)[0]["width"], 100);
    type_into(&mut w, "columns.width", "2000");
    press_on(&mut w, "columns.ok");
    assert!(dialog(&w).is_null(), "{}", dialog(&w));
    assert_eq!(columns(&mut w)[0]["width"], 2000);
}

#[test]
fn several_columns_changed_are_one_undo_step() {
    let mut w = shown_on(drawing(vec![parts()]));
    let steps = undo_steps(&w);
    open_columns(&mut w);
    press_on(&mut w, "columns.check.0");
    press_on(&mut w, "columns.line.1");
    rename_to(&mut w, "Count");
    press_on(&mut w, "columns.ok");
    assert!(dialog(&w).is_null(), "{}", dialog(&w));
    assert_eq!(headings(&w), [1], "Part is hidden");
    assert!(paints(&w, "Count"));
    assert_eq!((undo_steps(&w), undo_label(&w).as_deref()), (steps + 1, Some("Column Settings")));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(headings(&w), [0, 1]);
    assert_eq!(display_names(&mut w), ["Part", "Qty"]);
}

#[test]
fn two_columns_can_swap_their_names() {
    let mut w = shown_on(drawing(vec![parts()]));
    open_columns(&mut w);
    rename_to(&mut w, "Spare");
    press_on(&mut w, "columns.line.1");
    rename_to(&mut w, "Part");
    press_on(&mut w, "columns.line.0");
    rename_to(&mut w, "Qty");
    let steps = undo_steps(&w);
    press_on(&mut w, "columns.ok");
    assert!(dialog(&w).is_null(), "{}", dialog(&w));
    assert_eq!(display_names(&mut w), ["Qty", "Part"]);
    assert_eq!(undo_steps(&w), steps + 1);
}

#[test]
fn escape_ends_the_typing_of_a_name_and_the_name_stays() {
    let mut w = shown_on(drawing(vec![parts()]));
    open_columns(&mut w);
    press_on(&mut w, "columns.rename");
    key(&mut w, Key::A, ctrl());
    type_text(&mut w, "Zzz");
    assert_eq!(dialog(&w)["renaming"], true);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!dialog(&w).is_null(), "the dialog stays");
    assert_eq!((dialog(&w)["renaming"].clone(), dialog(&w)["columns"][0]["name"].clone()), (json!(false), json!("Part")));
}

#[test]
fn cancel_and_escape_change_nothing() {
    let mut w = shown_on(drawing(vec![parts()]));
    let steps = undo_steps(&w);
    for by_escape in [false, true] {
        open_columns(&mut w);
        press_on(&mut w, "columns.check.0");
        press_on(&mut w, "columns.down");
        type_into(&mut w, "columns.width", "300");
        press_on(&mut w, "columns.type");
        choose_type(&mut w, "boolean");
        press_on(&mut w, "types.ok");
        if by_escape {
            key(&mut w, Key::Escape, Modifiers::NONE);
        } else {
            press_on(&mut w, "columns.cancel");
        }
        assert!(dialog(&w).is_null(), "by_escape {by_escape}: {}", dialog(&w));
    }
    assert_eq!(undo_steps(&w), steps);
    assert_eq!(headings(&w), [0, 1]);
}

// ----: Types and Units ----------------------------------------------------------------------------------------------------

/// The entries of the open Type list, top to bottom.
fn type_entries(w: &Window) -> Vec<String> {
    let of_a_type = |label: &str| {
        let name = label.strip_suffix(" (default)").unwrap_or(label);
        ["Boolean", "Currency", "Date", "Duration", "Fixed list", "Number", "String", "Variable list"].contains(&name)
    };
    let mut seen: Vec<(f32, String)> = w
        .get_all_by_role(Role::Button)
        .filter_map(|node| Some((node.rect().top(), node.accesskit_node().label()?.to_string())))
        .filter(|(_, label)| of_a_type(label))
        .collect();
    seen.sort_by(|a, b| a.0.total_cmp(&b.0));
    seen.into_iter().map(|(_, label)| label).collect()
}

/// Census (2026-12-13): the Type list names the column's own type first, with "(default)", and then the others in alphabetical order: String (default), Boolean, Currency, Date,
/// Duration, Number for a text column, and Number (default), Boolean, Currency, Date, Duration, String for a number column. The list stays as it is when another type is chosen.
#[test]
fn the_type_list_starts_with_the_columns_own_type_and_goes_on_by_name() {
    for (line, want) in [
        ("columns.line.0", ["String (default)", "Boolean", "Currency", "Date", "Duration", "Number"]),
        ("columns.line.1", ["Number (default)", "Boolean", "Currency", "Date", "Duration", "String"]),
    ] {
        let mut w = shown_on(drawing(vec![parts()]));
        open_columns(&mut w);
        press_on(&mut w, line);
        press_on(&mut w, "columns.type");
        let shown = |w: &Window| w.get_by_role_and_label(Role::ComboBox, "Type").value().unwrap_or_default();
        assert_eq!(shown(&w), want[0], "its own type is the one chosen");
        press_on(&mut w, "types.type");
        assert_eq!(type_entries(&w), want, "{line}");
        press_on(&mut w, "types.type.date");
        assert_eq!(shown(&w), "Date", "another type is not the default");
        press_on(&mut w, "types.type");
        assert_eq!(type_entries(&w), want, "{line}: choosing a type moves nothing");
    }
}

/// A column may hold one of the two list types a file gives, which no other column is offered: the list names it first too, so that it can be chosen again (ours).
#[test]
fn a_list_type_a_file_gave_is_the_first_of_the_type_list() {
    let mut w = shown_on(drawing(vec![parts_with(ColumnType::FixedList)]));
    open_columns(&mut w);
    press_on(&mut w, "columns.line.1");
    press_on(&mut w, "columns.type");
    press_on(&mut w, "types.type");
    assert_eq!(type_entries(&w), ["Fixed list (default)", "Boolean", "Currency", "Date", "Duration", "Number", "String"]);
}

#[test]
fn type_switch_moves_live_fields() {
    let mut w = shown_on(drawing(vec![parts()]));
    open_columns(&mut w);
    press_on(&mut w, "columns.line.1");
    press_on(&mut w, "columns.type");
    assert_eq!(types(&w)["type"], "number", "Qty is a number");
    choose_type(&mut w, "number");
    assert_eq!(live_boxes(&w), ["types.units"]);
    assert_eq!(types(&w)["units"], "None");
    choose_type(&mut w, "currency");
    assert_eq!(live_boxes(&w), ["types.currency"]);
    assert_eq!(types(&w)["currency"], "Afghani", "the first entry of the list, by name");
    choose_type(&mut w, "boolean");
    assert!(live_boxes(&w).is_empty(), "{:?}", live_boxes(&w));
    assert_eq!(types(&w)["durationUnits"], "Days", "Duration units keeps saying Days while greyed");
    assert_eq!(types(&w)["units"], "None");

    choose_type(&mut w, "string");
    assert_eq!(live_boxes(&w), ["types.language", "types.hyperlink"]);
    assert_eq!((types(&w)["calendar"].clone(), types(&w)["hyperlink"].clone()), (json!(""), json!(false)));
    choose_type(&mut w, "date");
    assert_eq!(live_boxes(&w), ["types.calendar", "types.language"]);
    assert_eq!(types(&w)["calendar"], "Gregorian");
    choose_type(&mut w, "duration");
    assert_eq!(live_boxes(&w), ["types.duration"]);
    assert_eq!(types(&w)["durationUnits"], "Days");
}

#[test]
fn number_centimetres_reaches_linked_field_type_2() {
    let mut s = drawing(vec![parts_with(ColumnType::String)]);
    let shape = rect_on(&mut s, 3.0);
    let mut w = shown_on(s);
    let steps = undo_steps(&w);
    open_columns(&mut w);
    press_on(&mut w, "columns.line.1");
    press_on(&mut w, "columns.type");
    assert_eq!(types(&w)["type"], "string");
    choose_type(&mut w, "number");
    press_on(&mut w, "types.units");
    // Centimeters, found by its name, not by a place in the list.
    press_entry(&mut w, "Centimeters");
    assert_eq!(types(&w)["units"], "Centimeters");
    press_on(&mut w, "types.ok");
    assert!(types(&w).is_null(), "back in Column Settings");
    assert_eq!(dialog(&w)["columns"][1]["type"], "number", "the draft holds the type");
    assert_eq!(columns(&mut w)[1]["type"], "string", "and the drawing not yet");
    press_on(&mut w, "columns.ok");
    let qty = columns(&mut w)[1].clone();
    assert_eq!((qty["type"].clone(), qty["unit"].clone()), (json!("number"), json!("CM")));
    assert_eq!(undo_steps(&w), steps + 1);
    run_command(&mut w, "data.link", json!({"set": 1, "row": 1, "shapes": [shape]}));
    let field = field_of(&mut w, shape, "_VisDM_Qty");
    assert_eq!((field["type_code"].clone(), field["shown"].clone()), (json!(2), json!("12 cm")), "{field}");
}

#[test]
fn a_currency_and_a_calendar_are_written_when_chosen() {
    let mut w = shown_on(drawing(vec![parts()]));
    open_columns(&mut w);
    press_on(&mut w, "columns.line.1");
    press_on(&mut w, "columns.type");
    choose_type(&mut w, "currency");
    press_on(&mut w, "types.ok");
    press_on(&mut w, "columns.ok");
    let qty = columns(&mut w)[1].clone();
    assert_eq!((qty["type"].clone(), qty["currency"].clone()), (json!("currency"), json!("AFA")), "the first entry, which the dialog showed chosen");
    // Opening Types and Units again and pressing OK changes nothing.
    let steps = undo_steps(&w);
    open_columns(&mut w);
    press_on(&mut w, "columns.line.1");
    press_on(&mut w, "columns.type");
    press_on(&mut w, "types.ok");
    press_on(&mut w, "columns.ok");
    assert!(dialog(&w).is_null(), "{}", dialog(&w));
    assert_eq!(undo_steps(&w), steps, "nothing changed, so there is no step of Undo");
}

#[test]
fn the_angle_forms_with_no_code_are_listed_greyed() {
    let mut w = shown_on(drawing(vec![parts()]));
    open_columns(&mut w);
    press_on(&mut w, "columns.line.1");
    press_on(&mut w, "columns.type");
    press_on(&mut w, "types.units");
    assert_eq!(elements_named(&w, "types.units.").len(), 21);
    for name in ["Deg-Min-Sec", "Min-Sec", "Seconds"] {
        assert!(w.get_by_role_and_label(Role::Button, name).accesskit_node().is_disabled(), "{name} has no code yet");
    }
    for name in ["None", "Degrees", "Radians"] {
        assert!(!w.get_by_role_and_label(Role::Button, name).accesskit_node().is_disabled(), "{name}");
    }
}

#[test]
fn escape_closes_types_and_units_first_and_what_it_held_is_dropped() {
    let mut w = shown_on(drawing(vec![parts()]));
    open_columns(&mut w);
    press_on(&mut w, "columns.type");
    choose_type(&mut w, "boolean");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(types(&w).is_null(), "Types and Units closed");
    assert_eq!(dialog(&w)["columns"][0]["type"], "string", "Column Settings stays, without the choice");
}

// ---- the drag of a heading's edge --------------------------------------------------------------------------------------------------------

#[test]
fn a_heading_edge_is_dragged_to_a_width() {
    let mut w = shown_on(drawing(vec![parts()]));
    let steps = undo_steps(&w);
    let edge = rect_of(&w, "externaldata.edge.0").center();
    drag(&mut w, edge, vec2(60.0, 0.0));
    w.rest();
    assert_eq!(columns(&mut w)[0]["width"], 160);
    assert_eq!((undo_steps(&w), undo_label(&w).as_deref()), (steps + 1, Some("Column Settings")));
    assert!((rect_of(&w, "externaldata.heading.0").width() - 160.0).abs() < 0.5);
    // Dragged far past its left end it stops at 16 pixels.
    let edge = rect_of(&w, "externaldata.edge.0").center();
    drag(&mut w, edge, vec2(-600.0, 0.0));
    w.rest();
    assert_eq!(columns(&mut w)[0]["width"], 16);
    assert_eq!(undo_steps(&w), steps + 2);
}

// ---- the command -------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_command_opens_the_dialog_of_the_data_set_named_and_says_why_it_cannot() {
    let mut w = shown_on(drawing(vec![parts(), bins()]));
    run_command(&mut w, "window.columnSettings", json!({"set": 2}));
    assert_eq!((dialog(&w)["set"].clone(), dialog(&w)["columns"][0]["identity"].clone()), (json!(2), json!("Bin")));
    assert!(w.state().is_modal_open());
    run_command(&mut w, "window.columnSettings", json!({"close": true}));
    assert!(dialog(&w).is_null());
    let why = w.state_mut().execute("window.columnSettings", &json!({"set": 9})).unwrap_err().to_string();
    assert!(why.contains("no data set has id 9"), "{why}");
    // A data set taken away under the dialog closes it.
    run_command(&mut w, "window.columnSettings", json!({"set": 2}));
    run_command(&mut w, "data.set", json!({"set": 2, "remove": true}));
    assert!(dialog(&w).is_null());
    let w = window_on(drawing(Vec::new()));
    assert!(w.state().command_enabled("window.columnSettings").is_err(), "a drawing with no data set");
}

// ---- pictures ----------------------------------------------------------------------------------------------------------------------------

/// Pictures of the two dialogs, written to the folder `EXTDATA_DUMP` names, in the light and the dark theme, wide and narrow. Not a test of anything.
#[test]
#[ignore = "writes pictures of Column Settings and Types and Units to EXTDATA_DUMP, for a person to look at"]
fn a_look_at_the_column_dialogs() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("EXTDATA_DUMP").expect("EXTDATA_DUMP names the folder to write to"));
    for (theme, width, height) in [("light", 1280.0_f32, 900.0_f32), ("dark", 1280.0, 900.0), ("light", 640.0, 480.0)] {
        let names = ["Part", "Qty", "Length", "Price", "Ordered", "A column with a very long name that has to be cut short somewhere"];
        let set = table("Parts", names.iter().map(|n| column(n, ColumnType::String)).collect(), vec![cells(&["Bolt", "12", "4", "1.5", "", ""])]);
        let textures = Textures::default();
        let app = DiacraftApp::new(drawing(vec![set]), None).with_inline_pictures(bundled_drawer());
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([width, height])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "window.externalData", json!({"shown": true}));
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{width}-{name}.png")), paint(w, &textures));
        open_columns(&mut w);
        shot(&w, "columns");
        press_on(&mut w, "columns.line.1");
        press_on(&mut w, "columns.rename");
        shot(&w, "columns-renaming");
        key(&mut w, Key::Escape, Modifiers::NONE);
        type_into(&mut w, "columns.width", "5");
        press_on(&mut w, "columns.ok");
        shot(&w, "columns-refused");
        press_on(&mut w, "columns.type");
        shot(&w, "types-string");
        choose_type(&mut w, "number");
        press_on(&mut w, "types.units");
        shot(&w, "types-units-list");
        press_entry(&mut w, "Centimeters");
        shot(&w, "types-number");
        choose_type(&mut w, "currency");
        press_on(&mut w, "types.currency");
        shot(&w, "types-currency-list");
        key(&mut w, Key::Escape, Modifiers::NONE);
        choose_type(&mut w, "date");
        shot(&w, "types-date");
        choose_type(&mut w, "boolean");
        shot(&w, "types-boolean");
        press_on(&mut w, "types.type");
        shot(&w, "types-list");
    }
}
