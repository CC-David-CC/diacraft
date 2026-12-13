//! Edit Item, the dialog of one item of a data graphic (vectors). The pointer
//! and the keys are given to egui as a person's would be; what is checked is the drawing the commands changed, what the dialog holds and what the window drew.

use diacraft_engine::formatting::Rgb;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::editing::{edit_window, key, type_text};
use crate::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, click, elements_named, run_command};

/// Tall enough for the whole dialog.
const SIZE: [f32; 2] = [1200.0, 1100.0];

fn run(w: &mut Window, id: &str, params: Value) -> Value {
    w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("{id}: {e}"))
}

/// A window with three rectangles whose Status field holds On, Off and On and whose Value field holds 21, 42 and 63, the first selected, and a data graphic called Graphic with no item.
fn window_with_fields(size: [f32; 2]) -> Window {
    let mut w = edit_window(size);
    let ids = [("On", "21", 2.0), ("Off", "42", 4.5), ("On", "63", 7.0)].map(|(status, value, x)| {
        let id = run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 6.0}))["id"].as_u64().unwrap() as u32;
        run(
            &mut w,
            "shapedata.define",
            json!({"id": id, "fields": [
                {"label": "Status", "name": "Status", "type": "string", "value": status, "sort_key": "1"},
                {"label": "Value", "name": "Value", "type": "number", "value": value, "sort_key": "2"}
            ]}),
        );
        id
    });
    run(&mut w, "data_graphic.define", json!({"name": "Graphic", "items": []}));
    w.state_mut().select(&[ids[0]]);
    w.rest();
    w
}

/// What the dialog holds, or null when it is closed.
fn dialog(w: &Window) -> Value {
    w.state().window_state()["dataGraphicItem"].clone()
}

fn open_new(w: &mut Window) {
    run_command(w, "window.dataGraphicItem", json!({"name": "Graphic"}));
    assert!(!dialog(w).is_null(), "the dialog opens");
}

fn open_item(w: &mut Window, index: u32) {
    run_command(w, "window.dataGraphicItem", json!({"name": "Graphic", "index": index}));
    assert!(!dialog(w).is_null(), "the dialog opens");
}

fn click_on(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn is_drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

/// Opens the list `list` and presses its entry `entry`.
fn choose(w: &mut Window, list: &str, entry: &str) {
    click_on(w, list);
    click_on(w, entry);
}

/// Puts `text` in the place of what the box `name` holds.
fn retype(w: &mut Window, name: &str, text: &str) {
    click_on(w, name);
    key(w, Key::A, Modifiers::COMMAND);
    type_text(w, text);
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// The items of the data graphic as the drawing holds them.
fn items(w: &mut Window) -> Vec<Value> {
    run(w, "data_graphic.list", json!({"page": 1}))["definitions"][0]["items"].as_array().unwrap().clone()
}

/// The ranges of a Color by Value item, as (Value 1, Value 2).
fn ranges(item: &Value) -> Vec<(String, String)> {
    item["assignments"].as_array().unwrap().iter().map(|a| (a["from"].as_str().unwrap().to_owned(), a["to"].as_str().unwrap().to_owned())).collect()
}

/// The fills of the rows of a Color by Value item; a row with no colour has none.
fn fills(item: &Value) -> Vec<String> {
    item["assignments"].as_array().unwrap().iter().map(|a| a["fill"].as_str().unwrap_or_default().to_owned()).collect()
}

/// The colour the swatch of the Fill Color of row `n` shows, or none.
fn swatch(w: &Window, n: usize, part: &str) -> Option<Rgb> {
    dialog(w)["swatches"][n][part].as_str().and_then(Rgb::parse)
}

/// The colour `base` mixed with white by `third` thirds, each channel within 1 of this.
fn mixed(base: Rgb, third: f64) -> [u8; 3] {
    let mix = |c: u8| (f64::from(c) + (255.0 - f64::from(c)) * third / 3.0).round() as u8;
    [mix(base.0), mix(base.1), mix(base.2)]
}

fn within_one(got: Rgb, want: [u8; 3]) -> bool {
    [got.0, got.1, got.2].iter().zip(want).all(|(a, b)| a.abs_diff(b) <= 1)
}

fn pairs(of: &[(&str, &str)]) -> Vec<(String, String)> {
    of.iter().map(|(a, b)| ((*a).to_owned(), (*b).to_owned())).collect()
}

/// The four ranges of a field with no value above 0.
const FOUR: [(&str, &str); 4] = [("75", "100"), ("50", "75"), ("25", "50"), ("0", "25")];

/// The four ranges of a field whose values are 21, 42 and 63: four equal parts of 0 to 70, the highest first.
const SEVENTY: [(&str, &str); 4] = [("52.5", "70"), ("35", "52.5"), ("17.5", "35"), ("0", "17.5")];

#[test]
fn a_number_field_coloured_by_ranges_starts_with_four_ranges_and_keeps_a_reversed_one_without_a_message() {
    let mut w = window_with_fields(SIZE);
    open_new(&mut w);
    choose(&mut w, "dgitem.field", "dgitem.field.1");
    assert_eq!(dialog(&w)["item"]["field"], json!("{Value}"));
    choose(&mut w, "dgitem.type", "dgitem.type.color_by_value");
    assert_eq!(dialog(&w)["methods"], json!(["Each color represents a unique value", "Each color represents a range of values"]));
    choose(&mut w, "dgitem.method", "dgitem.method.range");
    // The values of the field are 21, 42 and 63: four equal parts of 0 to 70, the highest first, each with no fill.
    assert_eq!(ranges(&dialog(&w)["item"]), pairs(&SEVENTY));
    assert_eq!(fills(&dialog(&w)["item"]), ["", "", "", ""], "no row has a colour of its own");
    // Each swatch shows the drawing theme's fill colour mixed with white by none, a third, two thirds and all of it.
    let theme_fill = swatch(&w, 0, "fill").expect("the first row shows the theme's fill colour");
    for (n, third) in [0.0, 1.0, 2.0, 3.0].into_iter().enumerate() {
        let shown = swatch(&w, n, "fill").unwrap_or_else(|| panic!("row {n} has a swatch"));
        assert!(within_one(shown, mixed(theme_fill, third)), "row {n}: {shown:?}");
    }
    assert_eq!(swatch(&w, 3, "fill"), Some(Rgb(255, 255, 255)), "the lowest range is white");

    assert!(!is_enabled(&w, "dgitem.delete"), "Delete waits for a row");
    click_on(&mut w, "dgitem.insert");
    assert_eq!(ranges(&dialog(&w)["item"]).len(), 5);
    // With no row used, Insert goes after the first row (F1778) and the new row is the active one.
    let inserted = dialog(&w)["item"]["assignments"][1].clone();
    assert_eq!(
        (inserted["from"].as_str(), inserted["to"].as_str(), inserted["fill"].as_str()),
        (Some("0"), Some("0"), None),
        "Insert adds 0 to 0, no colour"
    );
    click_on(&mut w, "dgitem.assign.1.from");
    assert!(is_enabled(&w, "dgitem.delete"));
    click_on(&mut w, "dgitem.delete");
    assert_eq!(ranges(&dialog(&w)["item"]), pairs(&SEVENTY));

    retype(&mut w, "dgitem.assign.0.from", "101");
    retype(&mut w, "dgitem.assign.0.to", "100");
    let steps = undo_steps(&w);
    click_on(&mut w, "dgitem.ok");
    assert!(dialog(&w).is_null(), "OK closes the dialog");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    let reversed = pairs(&[("101", "100"), ("35", "52.5"), ("17.5", "35"), ("0", "17.5")]);
    assert_eq!(ranges(&items(&mut w)[0]), reversed);

    // Configure opens the same item again: the range is in the order typed, and nothing is said of it.
    open_item(&mut w, 1);
    assert_eq!(dialog(&w)["title"], json!("Edit Item"));
    assert_eq!(ranges(&dialog(&w)["item"]), reversed);
    assert!(dialog(&w)["error"].is_null() && dialog(&w)["why"].is_null());
    assert!(!is_drawn(&w, "dgitem.error"));
}

#[test]
fn a_text_field_is_coloured_by_unique_values_alone_with_a_row_for_each_value_the_shapes_hold() {
    let mut w = window_with_fields(SIZE);
    open_new(&mut w);
    assert_eq!(dialog(&w)["item"]["field"], json!("{Status}"), "the field of the shape selected");
    choose(&mut w, "dgitem.type", "dgitem.type.color_by_value");
    assert_eq!(dialog(&w)["methods"], json!(["Each color represents a unique value"]));
    let values: Vec<Value> = dialog(&w)["item"]["assignments"].as_array().unwrap().iter().map(|a| a["value"].clone()).collect();
    assert_eq!(values, [json!("Off"), json!("On")], "the rows stand in alphabetical order, not in the order the shapes are met");
    assert!(is_drawn(&w, "dgitem.assign.0.value") && is_drawn(&w, "dgitem.assign.1.value") && !is_drawn(&w, "dgitem.assign.2.value"));

    click_on(&mut w, "dgitem.method");
    let offered: Vec<String> = elements_named(&w, "dgitem.method.").into_iter().map(|e| e.0).collect();
    assert_eq!(offered, ["dgitem.method.unique"], "the list holds the one method");
    // Escape closes the list and not the dialog.
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!dialog(&w).is_null());
}

/// A window with one rectangle for each of `statuses`, in that order, each holding it in its Status field, the first selected, and a data graphic called Graphic with no item.
fn window_with_statuses(statuses: &[&str]) -> Window {
    let mut w = edit_window(SIZE);
    let ids: Vec<u32> = statuses
        .iter()
        .enumerate()
        .map(|(n, status)| {
            let id = run(
                &mut w,
                "shape.drop",
                json!({"master": "rectangle", "page": 1, "x": 1.0 + (n % 5) as f64 * 1.5, "y": 6.0 - (n / 5) as f64 * 1.5}),
            )["id"]
                .as_u64()
                .unwrap() as u32;
            let fields = json!([{"label": "Status", "name": "Status", "type": "string", "value": status, "sort_key": "1"}]);
            run(&mut w, "shapedata.define", json!({"id": id, "fields": fields}));
            id
        })
        .collect();
    run(&mut w, "data_graphic.define", json!({"name": "Graphic", "items": []}));
    w.state_mut().select(&ids[..1]);
    w.rest();
    w
}

/// The (value, fill) of each row of the Color by Value item the dialog holds.
fn rows(w: &Window) -> Vec<(String, String)> {
    let item = dialog(w)["item"].clone();
    let text = |row: &Value, key: &str| row[key].as_str().unwrap_or_default().to_owned();
    item["assignments"].as_array().map(|all| all.iter().map(|a| (text(a, "value"), text(a, "fill"))).collect()).unwrap_or_default()
}

#[test]
fn a_new_color_by_value_item_lists_its_rows_in_alphabetical_order_of_their_values_with_the_colours_the_reference_offers_in_turn() {
    let mut w = window_with_statuses(&["Juliet", "India", "Hotel", "Golf", "Foxtrot", "Echo", "Delta", "Charlie", "Bravo", "alpha"]);
    open_new(&mut w);
    choose(&mut w, "dgitem.type", "dgitem.type.color_by_value");
    // The bases of the generator's first ten rows: the hue steps 45 degrees for eight rows, then the half steps (22.5, 67.5 …), each at 50 % saturation and lightness.
    let ten = [
        "Theme(RGB(191, 64, 64))",
        "Theme(RGB(191, 159, 64))",
        "Theme(RGB(128, 191, 64))",
        "Theme(RGB(64, 191, 96))",
        "Theme(RGB(64, 191, 191))",
        "Theme(RGB(64, 96, 191))",
        "Theme(RGB(128, 64, 191))",
        "Theme(RGB(191, 64, 159))",
        "Theme(RGB(191, 112, 64))",
        "Theme(RGB(175, 191, 64))",
    ];
    let names = ["alpha", "Bravo", "Charlie", "Delta", "Echo", "Foxtrot", "Golf", "Hotel", "India", "Juliet"];
    let want: Vec<(String, String)> = names.iter().enumerate().map(|(n, v)| ((*v).to_owned(), ten[n].to_owned())).collect();
    assert_eq!(rows(&w), want, "alphabetical without regard to case, each row the next colour of the generator");

    // Insert puts a row after the one last used, which takes the colour its place in the table asks for (the eleventh: hue 112.5 degrees).
    click_on(&mut w, "dgitem.assign.1.value");
    click_on(&mut w, "dgitem.insert");
    let after = rows(&w);
    assert_eq!(after.len(), 11);
    assert_eq!(after[2], (String::new(), "Theme(RGB(80, 191, 64))".to_owned()), "a blank row after the second");

    // The swatch of a row of the reference's form shows the colour the reference showed for it.
    assert!(is_drawn(&w, "dgitem.assign.0.fill"));
    click_on(&mut w, "dgitem.assign.2.value");
    click_on(&mut w, "dgitem.delete");
    assert_eq!(rows(&w), want);

    // OK writes the rows as they stand, in that order.
    click_on(&mut w, "dgitem.ok");
    assert!(dialog(&w).is_null(), "OK closes the dialog");
    let held: Vec<Value> = items(&mut w)[0]["assignments"].as_array().unwrap().iter().map(|a| a["value"].clone()).collect();
    assert_eq!(held, names.map(|n| json!(n)));
}

/// A window with one rectangle for each of `values`, in that order, each holding it in its field `label` (a number field where `numeric`), the first selected, and a data graphic called Graphic
/// with no item.
fn window_with_labeled(label: &str, values: &[&str], numeric: bool) -> Window {
    let mut w = edit_window(SIZE);
    let ids: Vec<u32> = values
        .iter()
        .enumerate()
        .map(|(n, value)| {
            let id = run(
                &mut w,
                "shape.drop",
                json!({"master": "rectangle", "page": 1, "x": 1.0 + (n % 5) as f64 * 1.5, "y": 6.0 - (n / 5) as f64 * 1.5}),
            )["id"]
                .as_u64()
                .unwrap() as u32;
            let kind = if numeric { "number" } else { "string" };
            let fields = json!([{"label": label, "name": label, "type": kind, "value": value, "sort_key": "1"}]);
            run(&mut w, "shapedata.define", json!({"id": id, "fields": fields}));
            id
        })
        .collect();
    run(&mut w, "data_graphic.define", json!({"name": "Graphic", "items": []}));
    w.state_mut().select(&ids[..1]);
    w.rest();
    w
}

/// The colour a row's fill swatch shows, which the generator's colours are checked by.
fn shown_fills(w: &Window) -> Vec<Option<Rgb>> {
    let rows = dialog(w)["swatches"].as_array().unwrap().len();
    (0..rows).map(|n| swatch(w, n, "fill")).collect()
}

#[test]
fn names_are_listed_in_order_with_the_generators_colours_and_insert_follows_the_active_row() {
    let mut w = window_with_labeled("Name", &["Gamma", "Alpha", "Beta"], false);
    open_new(&mut w);
    choose(&mut w, "dgitem.type", "dgitem.type.color_by_value");
    let names: Vec<String> = rows(&w).into_iter().map(|(value, _)| value).collect();
    assert_eq!(names, ["Alpha", "Beta", "Gamma"]);
    assert_eq!(shown_fills(&w), [Some(Rgb(253, 0, 0)), Some(Rgb(253, 190, 0)), Some(Rgb(126, 253, 0))], "the swatches of the first three colours");
    let item = dialog(&w)["item"].clone();
    assert!(item["assignments"].as_array().unwrap().iter().all(|a| a["text_color"] == "default"), "Text Color is Default on every row");
    // Insert at once: an empty row after Alpha, which is the active row, with the fourth colour; again: a row after it with the fifth.
    click_on(&mut w, "dgitem.insert");
    assert_eq!(rows(&w).iter().map(|(v, _)| v.as_str()).collect::<Vec<_>>(), ["Alpha", "", "Beta", "Gamma"]);
    assert_eq!(swatch(&w, 1, "fill"), Some(Rgb(0, 253, 63)));
    assert_eq!(dialog(&w)["selectedRow"], json!(1));
    click_on(&mut w, "dgitem.insert");
    assert_eq!(rows(&w).iter().map(|(v, _)| v.as_str()).collect::<Vec<_>>(), ["Alpha", "", "", "Beta", "Gamma"]);
    assert_eq!(swatch(&w, 2, "fill"), Some(Rgb(0, 253, 253)));
}

#[test]
fn numbers_list_their_values_first_and_the_ranges_split_the_span_to_the_largest_value_with_no_fill() {
    let mut w = window_with_labeled("Progress", &["21", "42", "63"], true);
    open_new(&mut w);
    choose(&mut w, "dgitem.type", "dgitem.type.color_by_value");
    let unique = rows(&w);
    let values: Vec<&str> = unique.iter().map(|(v, _)| v.as_str()).collect();
    assert_eq!(values, ["21", "42", "63"], "unique values first");
    let first_three: Vec<String> = (1..=3).map(diacraft_engine::draw::data_graphic::offered_fill).collect();
    assert_eq!(unique.iter().map(|(_, f)| f.clone()).collect::<Vec<_>>(), first_three, "with the first three colours");

    choose(&mut w, "dgitem.method", "dgitem.method.range");
    assert_eq!(ranges(&dialog(&w)["item"]), pairs(&SEVENTY), "four equal parts of 0 to 70, the highest first");
    assert_eq!(fills(&dialog(&w)["item"]), ["", "", "", ""], "no fill on any row");
    let theme_fill = swatch(&w, 0, "fill").expect("the theme's fill colour");
    for (n, third) in [0.0, 1.0, 2.0, 3.0].into_iter().enumerate() {
        let shown = swatch(&w, n, "fill").unwrap();
        assert!(within_one(shown, mixed(theme_fill, third)), "row {n}: {shown:?}");
    }
    // With row 4 active, Insert adds a fifth row, 0 to 0, with no fill and a white swatch.
    click_on(&mut w, "dgitem.assign.3.from");
    click_on(&mut w, "dgitem.insert");
    let all = ranges(&dialog(&w)["item"]);
    assert_eq!((all.len(), all[4].clone()), (5, ("0".to_owned(), "0".to_owned())));
    assert_eq!(dialog(&w)["item"]["assignments"][4]["fill"], Value::Null, "no fill is sent");
    assert_eq!(swatch(&w, 4, "fill"), Some(Rgb(255, 255, 255)));
    click_on(&mut w, "dgitem.delete");
    assert_eq!(ranges(&dialog(&w)["item"]), pairs(&SEVENTY));

    // OK on the ranges, then Edit Item and the method changed back to unique values: the three rows of 21, 42 and 63 as before.
    click_on(&mut w, "dgitem.ok");
    assert!(dialog(&w).is_null());
    open_item(&mut w, 1);
    assert_eq!(ranges(&dialog(&w)["item"]), pairs(&SEVENTY), "the ranges as they were saved");
    choose(&mut w, "dgitem.method", "dgitem.method.unique");
    assert_eq!(rows(&w), unique, "the unique-value rows the draft made first");
}

#[test]
fn with_no_value_above_zero_the_ranges_are_75_to_100_in_four_parts() {
    let mut w = window_with_labeled("Progress", &["0", "0"], true);
    open_new(&mut w);
    choose(&mut w, "dgitem.type", "dgitem.type.color_by_value");
    choose(&mut w, "dgitem.method", "dgitem.method.range");
    assert_eq!(ranges(&dialog(&w)["item"]), pairs(&FOUR));
}

/// The ranges of the other table of a Color by Value item, as (Value 1, Value 2).
fn other_ranges(item: &Value) -> Vec<(String, String)> {
    item["other_assignments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| (a["from"].as_str().unwrap().to_owned(), a["to"].as_str().unwrap().to_owned()))
        .collect()
}

/// The ranges the dialog offers for the number field `Score` holding `values`, as "bottom to top", the highest first.
fn offered_for(values: &[&str]) -> Vec<String> {
    let mut w = window_with_labeled("Score", values, true);
    open_new(&mut w);
    choose(&mut w, "dgitem.type", "dgitem.type.color_by_value");
    choose(&mut w, "dgitem.method", "dgitem.method.range");
    ranges(&dialog(&w)["item"]).into_iter().map(|(from, to)| format!("{from} to {to}")).collect()
}

#[test]
fn the_ranges_offered_split_the_span_to_the_largest_value_rounded_up_to_its_first_digit_as_the_reference_reads_them() {
    // Three shapes with 5, 12 and 250 (the census's Score field): the span is 0 to 300, not 0 to 250.
    assert_eq!(offered_for(&["5", "12", "250"]), ["225 to 300", "150 to 225", "75 to 150", "0 to 75"]);
    assert_eq!(offered_for(&["0.2", "0.5", "0.9"]), ["0.675 to 0.9", "0.45 to 0.675", "0.225 to 0.45", "0 to 0.225"]);
    assert_eq!(offered_for(&["-30", "10", "40"]), ["22.5 to 40", "5 to 22.5", "-12.5 to 5", "-30 to -12.5"]);
    assert_eq!(offered_for(&["21", "42", "63"]), ["52.5 to 70", "35 to 52.5", "17.5 to 35", "0 to 17.5"]);
    // The second reading: a bottom below 0 is rounded away from 0, a field of values all below 0 has the top 0, and four digits and one value are as the rule says.
    assert_eq!(offered_for(&["-33", "10", "47"]), ["27.5 to 50", "5 to 27.5", "-17.5 to 5", "-40 to -17.5"]);
    assert_eq!(offered_for(&["-40", "-12", "-5"]), ["-10 to 0", "-20 to -10", "-30 to -20", "-40 to -30"]);
    assert_eq!(offered_for(&["5", "7", "1234"]), ["1500 to 2000", "1000 to 1500", "500 to 1000", "0 to 500"]);
    assert_eq!(offered_for(&["7", "7", "7"]), ["5.25 to 7", "3.5 to 5.25", "1.75 to 3.5", "0 to 1.75"]);
    // The rows of the unique-value method stand in ascending order of their numbers.
    let mut w = window_with_labeled("Score", &["250", "5", "12"], true);
    open_new(&mut w);
    choose(&mut w, "dgitem.type", "dgitem.type.color_by_value");
    let values: Vec<String> = rows(&w).into_iter().map(|(v, _)| v).collect();
    assert_eq!(values, ["5", "12", "250"], "numbers by value, not by their digits");
}

// ------------------------------------------------------------------------------------------------------------------, both tables from the start

#[test]
fn a_new_item_on_a_number_field_holds_both_tables_from_the_start_and_ok_at_once_saves_the_ranges_as_its_other_table() {
    let mut w = window_with_labeled("Progress", &["21", "42", "63"], true);
    open_new(&mut w);
    choose(&mut w, "dgitem.type", "dgitem.type.color_by_value");
    // The method is never changed: the draft already holds the four ranges as its other table.
    assert_eq!(dialog(&w)["item"]["coloring_method"], json!("unique"));
    assert_eq!(other_ranges(&dialog(&w)["item"]), pairs(&SEVENTY));
    click_on(&mut w, "dgitem.ok");
    assert!(dialog(&w).is_null(), "OK closes the dialog");
    let held = items(&mut w);
    assert_eq!(held[0]["coloring_method"], json!("unique"));
    let values: Vec<Value> = held[0]["assignments"].as_array().unwrap().iter().map(|a| a["value"].clone()).collect();
    assert_eq!(values, [json!("21"), json!("42"), json!("63")]);
    assert_eq!(other_ranges(&held[0]), pairs(&SEVENTY), "the four ranges offered are the item's other table");

    // Changing the method swaps them, and swapping back gives the rows as they were.
    open_item(&mut w, 1);
    choose(&mut w, "dgitem.method", "dgitem.method.range");
    assert_eq!(ranges(&dialog(&w)["item"]), pairs(&SEVENTY));
    choose(&mut w, "dgitem.method", "dgitem.method.unique");
    assert_eq!(rows(&w).iter().map(|(v, _)| v.as_str()).collect::<Vec<_>>(), ["21", "42", "63"]);
    assert_eq!(other_ranges(&dialog(&w)["item"]), pairs(&SEVENTY));
}

#[test]
fn a_text_field_has_no_ranges_and_a_field_changed_to_a_number_field_gets_both_tables() {
    let mut w = window_with_fields(SIZE);
    open_new(&mut w);
    assert_eq!(dialog(&w)["item"]["field"], json!("{Status}"));
    choose(&mut w, "dgitem.type", "dgitem.type.color_by_value");
    assert!(other_ranges(&dialog(&w)["item"]).is_empty(), "a text field has no ranges: its other table stays empty");
    choose(&mut w, "dgitem.field", "dgitem.field.1");
    assert_eq!(dialog(&w)["item"]["field"], json!("{Value}"));
    assert_eq!(other_ranges(&dialog(&w)["item"]), pairs(&SEVENTY), "the number field has both tables at once");
    choose(&mut w, "dgitem.field", "dgitem.field.0");
    assert!(other_ranges(&dialog(&w)["item"]).is_empty(), "and back on the text field its other table is empty again");
    click_on(&mut w, "dgitem.ok");
    assert!(other_ranges(&items(&mut w)[0]).is_empty());
}

// ------------------------------------------------------------------------------------------------------------------, a new Icon Set item

#[test]
fn a_new_icon_set_item_has_its_own_position_at_right_and_top_and_five_rules_each_equals_with_no_operand() {
    let mut w = window_with_fields(SIZE);
    open_new(&mut w);
    choose(&mut w, "dgitem.type", "dgitem.type.icon_set");
    assert_eq!(dialog(&w)["item"]["use_default_position"], json!(false), "the box is clear");
    assert_eq!(dialog(&w)["shownPosition"], json!({"horizontal": "Right", "vertical": "Top"}));
    assert!(is_enabled(&w, "dgitem.horizontal") && is_enabled(&w, "dgitem.vertical"));
    let rules = dialog(&w)["item"]["rules"].as_array().unwrap().clone();
    assert_eq!(rules.len(), 5);
    assert!(rules.iter().all(|r| r["operator"] == "equals" && r["operands"].as_array().is_some_and(|o| o.iter().all(Value::is_null))), "{rules:?}");
    // Ticking the box greys both lists and shows Far Right and Middle.
    click_on(&mut w, "dgitem.use_default");
    assert_eq!(dialog(&w)["shownPosition"], json!({"horizontal": "Far Right", "vertical": "Middle"}));
    click_on(&mut w, "dgitem.use_default");
    // OK with no rule defined says so and sends nothing; with one value the other rules, which have none, are saved as [Not Used].
    click_on(&mut w, "dgitem.ok");
    assert_eq!(dialog(&w)["error"], json!("At least one rule must be defined."));
    assert!(items(&mut w).is_empty());
    rule_value(&mut w, 0, "21");
    click_on(&mut w, "dgitem.ok");
    let held = items(&mut w);
    assert_eq!((held[0]["type"].as_str(), held[0]["use_default_position"].as_bool()), (Some("icon_set"), Some(false)));
    let operators: Vec<&str> = held[0]["rules"].as_array().unwrap().iter().filter_map(|r| r["operator"].as_str()).collect();
    assert_eq!(operators, ["equals", "not_used", "not_used", "not_used", "not_used"], "{:?}", held[0]["rules"]);
}

#[test]
fn use_default_position_greys_both_lists_and_shows_the_default_and_clearing_it_gives_the_own_place_back() {
    let mut w = window_with_fields(SIZE);
    run(
        &mut w,
        "data_graphic.item",
        json!({"name": "Graphic", "item": {"type": "icon_set", "field": "{Status}", "use_default_position": false, "horizontal": "right", "vertical": "top"}}),
    );
    w.rest();
    open_item(&mut w, 1);
    assert!(is_enabled(&w, "dgitem.horizontal") && is_enabled(&w, "dgitem.vertical"));
    assert_eq!(dialog(&w)["shownPosition"], json!({"horizontal": "Right", "vertical": "Top"}));

    click_on(&mut w, "dgitem.use_default");
    assert!(!is_enabled(&w, "dgitem.horizontal") && !is_enabled(&w, "dgitem.vertical"), "both lists are greyed");
    assert_eq!(dialog(&w)["shownPosition"], json!({"horizontal": "Far Right", "vertical": "Middle"}));

    click_on(&mut w, "dgitem.use_default");
    assert_eq!(dialog(&w)["shownPosition"], json!({"horizontal": "Right", "vertical": "Top"}), "the item keeps its own place");
}

#[test]
fn a_new_item_uses_the_default_position_and_color_by_value_has_none_of_its_own() {
    let mut w = window_with_fields(SIZE);
    open_new(&mut w);
    assert_eq!(dialog(&w)["title"], json!("New Item"));
    for kind in ["text", "data_bar", "color_by_value"] {
        choose(&mut w, "dgitem.type", &format!("dgitem.type.{kind}"));
        assert_eq!(dialog(&w)["shownPosition"], json!({"horizontal": "Far Right", "vertical": "Middle"}), "{kind}");
        assert!(!is_enabled(&w, "dgitem.horizontal") && !is_enabled(&w, "dgitem.vertical"), "{kind}: greyed");
        if kind != "color_by_value" {
            assert_eq!(dialog(&w)["item"]["use_default_position"], json!(true), "{kind}: ticked");
            assert!(is_enabled(&w, "dgitem.use_default"));
        }
    }
    assert!(!is_enabled(&w, "dgitem.use_default"), "Color by Value has no position: the box is greyed too");
}

#[test]
fn an_item_moved_to_the_default_place_with_the_box_clear_is_saved_as_using_the_default() {
    let mut w = window_with_fields(SIZE);
    run(
        &mut w,
        "data_graphic.item",
        json!({"name": "Graphic", "item": {"type": "text", "field": "{Status}", "use_default_position": false, "horizontal": "left", "vertical": "top"}}),
    );
    w.rest();
    open_item(&mut w, 1);
    choose(&mut w, "dgitem.horizontal", "dgitem.horizontal.far_right");
    choose(&mut w, "dgitem.vertical", "dgitem.vertical.middle");
    assert_eq!(dialog(&w)["item"]["use_default_position"], json!(false), "the box is still clear in the dialog");
    click_on(&mut w, "dgitem.ok");
    assert_eq!(items(&mut w)[0]["use_default_position"], json!(true));
}

// ------------------------------------------------------------------------------------------------------------------ Cancel, Escape, OK

#[test]
fn escape_and_cancel_leave_the_definition_unchanged_and_make_no_undo_step() {
    let mut w = window_with_fields(SIZE);
    run(&mut w, "data_graphic.item", json!({"name": "Graphic", "item": {"type": "data_bar", "field": "{Value}"}}));
    w.rest();
    let (before, steps) = (items(&mut w), undo_steps(&w));
    for way in ["escape", "cancel"] {
        open_item(&mut w, 1);
        choose(&mut w, "dgitem.style", "dgitem.style.harbor-dial");
        click_on(&mut w, "dgitem.use_default");
        if way == "escape" {
            key(&mut w, Key::Escape, Modifiers::NONE);
        } else {
            click_on(&mut w, "dgitem.cancel");
        }
        assert!(dialog(&w).is_null(), "{way} closes the dialog");
        assert_eq!(items(&mut w), before, "{way} leaves the definition");
        assert_eq!(undo_steps(&w), steps, "{way} makes no undo step");
    }
}

#[test]
fn ok_on_a_new_item_adds_it_in_one_undo_step_and_ok_with_nothing_changed_makes_none() {
    let mut w = window_with_fields(SIZE);
    open_new(&mut w);
    choose(&mut w, "dgitem.field", "dgitem.field.1");
    choose(&mut w, "dgitem.type", "dgitem.type.data_bar");
    let steps = undo_steps(&w);
    click_on(&mut w, "dgitem.ok");
    assert!(dialog(&w).is_null());
    assert_eq!(undo_steps(&w), steps + 1);
    let held = items(&mut w);
    assert_eq!(held.len(), 1);
    assert_eq!(held[0]["type"], json!("data_bar"));
    assert_eq!(held[0]["field"], json!("{Value}"));
    assert_eq!(held[0]["style"], json!("Progress bar"));
    assert_eq!(held[0]["details"]["Maximum Value"], json!("100"));

    open_item(&mut w, 1);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(dialog(&w).is_null(), "Enter is OK while no box has the keyboard");
    assert_eq!(undo_steps(&w), steps + 1, "nothing changed: no step");
}

#[test]
fn the_data_field_is_greyed_on_an_item_and_live_on_a_new_one() {
    let mut w = window_with_fields(SIZE);
    open_new(&mut w);
    assert!(is_enabled(&w, "dgitem.field"));
    click_on(&mut w, "dgitem.ok");
    open_item(&mut w, 1);
    assert!(!is_enabled(&w, "dgitem.field"), "greyed when the dialog edits an item");
    assert_eq!(dialog(&w)["fieldEnabled"], json!(false));
}

#[test]
fn the_data_field_list_holds_the_fields_of_the_page_and_more_fields_last() {
    let mut w = window_with_fields(SIZE);
    open_new(&mut w);
    click_on(&mut w, "dgitem.field");
    assert!(is_drawn(&w, "dgitem.field.0") && is_drawn(&w, "dgitem.field.1") && !is_drawn(&w, "dgitem.field.2"));
    let entries = ["dgitem.field.0", "dgitem.field.1", "dgitem.field.more"]
        .map(|name| w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.top());
    assert!(entries[0] < entries[1] && entries[1] < entries[2], "More Fields... is the last entry: {entries:?}");
}

#[test]
fn a_refusal_of_the_engine_stays_in_the_dialog() {
    let mut w = window_with_fields(SIZE);
    open_new(&mut w);
    choose(&mut w, "dgitem.field", "dgitem.field.1");
    // The data graphic fills up while the dialog is open, so the engine refuses OK.
    for _ in 0..32 {
        run(&mut w, "data_graphic.item", json!({"name": "Graphic", "item": {"type": "text", "field": "{Status}"}}));
    }
    w.rest();
    let steps = undo_steps(&w);
    click_on(&mut w, "dgitem.ok");
    assert!(!dialog(&w).is_null(), "the dialog stays");
    let said = dialog(&w)["error"].as_str().unwrap().to_owned();
    assert!(said.contains("at most 32 items"), "{said}");
    assert!(is_drawn(&w, "dgitem.error"));
    assert_eq!(undo_steps(&w), steps);
}

// ------------------------------------------------------------------------------------------------------------------ More Fields

/// A window with one rectangle that has the Number fields Progress and Cost, made in that order, selected, and a data graphic called Graphic with no item.
fn window_with_numbers() -> Window {
    let mut w = edit_window(SIZE);
    let id = run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0}))["id"].as_u64().unwrap() as u32;
    run(
        &mut w,
        "shapedata.define",
        json!({"id": id, "fields": [
            {"label": "Progress", "name": "Progress", "type": "number", "value": "50", "sort_key": "1"},
            {"label": "Cost", "name": "Cost", "type": "number", "value": "120", "sort_key": "2"}
        ]}),
    );
    run(&mut w, "data_graphic.define", json!({"name": "Graphic", "items": []}));
    w.state_mut().select(&[id]);
    w.rest();
    w
}

/// What the Field dialog holds, or null when it is closed.
fn field_card(w: &Window) -> Value {
    w.state().window_state()["field"].clone()
}

/// More Fields..., the last entry of the Data field list.
fn open_more_fields(w: &mut Window) {
    choose(w, "dgitem.field", "dgitem.field.more");
    assert!(!field_card(w).is_null(), "More Fields... opens the Field dialog");
}

fn names(w: &Window) -> Value {
    field_card(w)["names"].clone()
}

#[test]
fn more_fields_opens_field_with_nothing_chosen_and_a_shape_data_field_comes_back_in_braces() {
    let mut w = window_with_numbers();
    open_new(&mut w);
    choose(&mut w, "dgitem.type", "dgitem.type.text");
    choose(&mut w, "dgitem.field", "dgitem.field.1");
    assert_eq!(dialog(&w)["item"]["field"], json!("{Cost}"));
    let steps = undo_steps(&w);
    open_more_fields(&mut w);
    // No category yet, so no field name and no OK.
    assert_eq!(field_card(&w)["category"], Value::Null);
    assert_eq!(names(&w), json!([]));
    assert!(!is_enabled(&w, "field.ok"), "OK is greyed until a field is chosen");
    assert!(!is_enabled(&w, "field.formula"), "the Custom formula box waits for Custom Formula");
    let rows = ["shape_data", "date_time", "document", "page", "geometry", "user_cell", "custom"]
        .map(|id| w.state().element(&format!("field.category.{id}")).unwrap_or_else(|| panic!("{id} is not listed")).rect.top());
    assert!(rows.windows(2).all(|pair| pair[0] < pair[1]), "the seven categories in order: {rows:?}");
    assert!(!is_drawn(&w, "field.category.object"), "no Object Info");
    assert!(!is_drawn(&w, "field.format"), "no Data Format list");
    // Shape Data lists the shape's fields by label and makes OK live.
    click_on(&mut w, "field.category.shape_data");
    assert_eq!(names(&w), json!(["Progress", "Cost"]));
    assert!(is_enabled(&w, "field.ok"));
    assert!(!is_enabled(&w, "field.formula"));
    click_on(&mut w, "field.field.Progress");
    click_on(&mut w, "field.ok");
    assert!(field_card(&w).is_null(), "OK goes back to the item");
    assert_eq!(dialog(&w)["item"]["field"], json!("{Progress}"));
    assert_eq!(dialog(&w)["item"]["type"], json!("text"), "Displayed as stays as it was");
    assert_eq!(undo_steps(&w), steps, "the Field dialog sends nothing");
    click_on(&mut w, "dgitem.ok");
    assert_eq!(items(&mut w)[0]["field"], json!("{Progress}"));
    assert_eq!(undo_steps(&w), steps + 1);
}

#[test]
fn a_new_item_on_a_page_with_no_shape_data_is_completed_through_geometry_width_or_a_custom_formula() {
    let mut w = edit_window(SIZE);
    run(&mut w, "data_graphic.define", json!({"name": "Graphic", "items": []}));
    w.rest();
    open_new(&mut w);
    assert!(!is_enabled(&w, "dgitem.ok"), "no field yet");
    open_more_fields(&mut w);
    click_on(&mut w, "field.category.geometry");
    click_on(&mut w, "field.field.width");
    click_on(&mut w, "field.ok");
    assert_eq!(dialog(&w)["item"]["field"], json!("Width"), "the formula Insert, Field would put in the text");
    click_on(&mut w, "dgitem.ok");
    assert_eq!(items(&mut w)[0]["field"], json!("Width"));
    // A formula of the person's own, as typed.
    open_new(&mut w);
    open_more_fields(&mut w);
    click_on(&mut w, "field.category.custom");
    assert!(is_enabled(&w, "field.formula"), "the box is live for Custom Formula");
    assert!(!is_enabled(&w, "field.ok"), "OK waits for a formula");
    click_on(&mut w, "field.formula");
    type_text(&mut w, "Width+Height");
    assert!(is_enabled(&w, "field.ok"));
    click_on(&mut w, "field.ok");
    assert_eq!(dialog(&w)["item"]["field"], json!("Width+Height"));
    click_on(&mut w, "dgitem.ok");
    assert_eq!(items(&mut w)[1]["field"], json!("Width+Height"));
}

#[test]
fn cancel_and_escape_of_the_field_dialog_keep_the_field_and_leave_the_item_open() {
    let mut w = window_with_numbers();
    open_new(&mut w);
    let before = dialog(&w)["item"].clone();
    assert_eq!(before["field"], json!("{Progress}"));
    open_more_fields(&mut w);
    click_on(&mut w, "field.category.geometry");
    click_on(&mut w, "field.cancel");
    assert!(field_card(&w).is_null());
    assert_eq!(dialog(&w)["item"], before);
    open_more_fields(&mut w);
    click_on(&mut w, "field.category.page");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(field_card(&w).is_null(), "Escape closes the Field dialog");
    assert_eq!(dialog(&w)["item"], before, "and the item's dialog stays");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(dialog(&w).is_null(), "the next Escape closes the item");
}

#[test]
fn enter_is_ok_of_the_field_dialog_alone() {
    let mut w = window_with_numbers();
    open_new(&mut w);
    let steps = undo_steps(&w);
    open_more_fields(&mut w);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(!field_card(&w).is_null(), "Enter does nothing while no field is chosen");
    assert!(!dialog(&w).is_null());
    click_on(&mut w, "field.category.geometry");
    click_on(&mut w, "field.field.width");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(field_card(&w).is_null());
    assert_eq!(dialog(&w)["item"]["field"], json!("Width"));
    assert_eq!(undo_steps(&w), steps, "the item's dialog did not take the Enter");
}

#[test]
fn an_item_that_exists_greys_the_list_so_more_fields_cannot_be_chosen() {
    let mut w = window_with_numbers();
    open_new(&mut w);
    click_on(&mut w, "dgitem.field");
    assert!(is_drawn(&w, "dgitem.field.more"), "a new item offers it");
    key(&mut w, Key::Escape, Modifiers::NONE);
    click_on(&mut w, "dgitem.ok");
    open_item(&mut w, 1);
    assert!(!is_enabled(&w, "dgitem.field"));
    click_on(&mut w, "dgitem.field");
    assert!(!is_drawn(&w, "dgitem.field.more"), "the greyed list does not open");
    assert!(field_card(&w).is_null());
}

#[test]
fn a_shape_data_field_is_listed_by_label_and_with_no_shape_selected_nothing_is() {
    let mut w = window_with_numbers();
    let other = run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 6.0}))["id"].as_u64().unwrap() as u32;
    run(&mut w, "shapedata.define", json!({"id": other, "fields": [{"label": "Share done", "name": "Share", "type": "number", "value": "3"}]}));
    // The selected shape's fields, by label and not by row name.
    w.state_mut().select(&[other]);
    w.rest();
    open_new(&mut w);
    open_more_fields(&mut w);
    click_on(&mut w, "field.category.shape_data");
    assert_eq!(names(&w), json!(["Share done"]));
    click_on(&mut w, "field.ok");
    assert_eq!(dialog(&w)["item"]["field"], json!("{Share done}"));
    run_command(&mut w, "window.dataGraphicItem", json!({"close": true}));
    // With no shape selected, Shape Data lists nothing (the pages hold three fields), and OK waits for a choice. The list asks for no shape: it has no words.
    w.state_mut().select(&[]);
    w.rest();
    open_new(&mut w);
    open_more_fields(&mut w);
    click_on(&mut w, "field.category.shape_data");
    assert_eq!(names(&w), json!([]), "no shape is selected");
    assert!(!is_enabled(&w, "field.ok"), "nothing is chosen");
    for words in ["Select a shape", "select a shape", "No shape on this page", "This shape has none"] {
        assert_eq!(w.query_all_by_label_contains(words).count(), 0, "{words}");
    }
    // The cells of a shape are another list, which does ask for a shape.
    click_on(&mut w, "field.category.user_cell");
    assert_eq!(names(&w), json!([]));
    assert_eq!(w.query_all_by_label_contains("Select a shape to list its cells.").count(), 1);
    assert!(!is_enabled(&w, "field.ok"));
}

/// A page with no Shape Data at all and no shape selected: the list is empty, with no words either way, and OK waits.
#[test]
fn with_no_shape_selected_and_no_shape_data_on_the_page_shape_data_lists_nothing_and_says_nothing() {
    let mut w = edit_window(SIZE);
    run(&mut w, "data_graphic.define", json!({"name": "Graphic", "items": []}));
    w.state_mut().select(&[]);
    w.rest();
    open_new(&mut w);
    open_more_fields(&mut w);
    click_on(&mut w, "field.category.shape_data");
    assert_eq!(names(&w), json!([]));
    assert!(!is_enabled(&w, "field.ok"));
    for words in ["Select a shape", "No shape on this page", "This shape has none"] {
        assert_eq!(w.query_all_by_label_contains(words).count(), 0, "{words}");
    }
}

#[test]
fn closing_the_items_dialog_closes_the_field_dialog_over_it() {
    let mut w = window_with_numbers();
    open_new(&mut w);
    open_more_fields(&mut w);
    run_command(&mut w, "window.dataGraphicItem", json!({"close": true}));
    assert!(dialog(&w).is_null());
    assert!(field_card(&w).is_null());
}

#[test]
fn a_narrow_window_draws_every_part_of_the_field_dialog_inside_it() {
    let mut w = window_with_fields([420.0, 700.0]);
    open_new(&mut w);
    open_more_fields(&mut w);
    click_on(&mut w, "field.category.custom");
    for name in ["field.category.shape_data", "field.category.custom", "field.formula", "field.ok", "field.cancel", "dialog.help.data_graphic_field"]
    {
        let rect = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect;
        assert!(rect.left() >= 0.0 && rect.right() <= 420.0 && rect.top() >= 0.0 && rect.bottom() <= 700.0, "{name} at {rect:?}");
    }
}

// ------------------------------------------------------------------------------------------------------------------ Text and Data Bar

/// The thirteen data bar styles in the order offered, then DiaCraft's four.
const BAR_STYLES: [&str; 17] = [
    "Data bar 1",
    "Data bar 2",
    "Data bar 3",
    "Data bar 4",
    "Multi-bar graph",
    "People rating",
    "Progress bar",
    "Progress circle",
    "Speedometer",
    "Stacked bar 1",
    "Stacked bar 2",
    "Star rating",
    "Thermometer",
    "Estuary Gauge",
    "Ink Reservoir",
    "Tidal Orbit",
    "Harbor Dial",
];

/// The Text styles: the reference's 24 by name, and DiaCraft's Sail Tag.
const TEXT_STYLES: [&str; 25] = [
    "Bubble callout",
    "Circle callout",
    "Currency callout",
    "Date callout",
    "Dollar callout",
    "Email callout",
    "Euro callout",
    "Heading 1",
    "Heading 2",
    "Heading 3",
    "Icon callout 1",
    "Icon callout 2",
    "Icon callout 3",
    "Icon callout 4",
    "Location callout",
    "Mobile callout",
    "Oval callout",
    "Phone callout",
    "Text callout",
    "Text callout 2",
    "Text callout 3",
    "Time callout",
    "Triangle callout",
    "Value label",
    "Sail Tag",
];

#[test]
fn the_styles_offered_are_every_one_built() {
    let mut w = window_with_fields(SIZE);
    open_new(&mut w);
    assert_eq!(dialog(&w)["styles"], json!(TEXT_STYLES));
    choose(&mut w, "dgitem.type", "dgitem.type.data_bar");
    assert_eq!(dialog(&w)["styles"], json!(BAR_STYLES));
    choose(&mut w, "dgitem.type", "dgitem.type.icon_set");
    let sets = dialog(&w)["styles"].as_array().unwrap().clone();
    assert_eq!(sets.len(), 18);
    assert!((1..=4).all(|n| sets.contains(&json!(format!("Icon set {n}")))));
}

#[test]
fn a_text_callout_starts_with_its_details_and_a_value_is_chosen_or_typed_in_place() {
    let mut w = window_with_fields(SIZE);
    open_new(&mut w);
    let details = dialog(&w)["item"]["details"].clone();
    assert_eq!(details["Show Value"], json!("Yes"));
    assert_eq!(details["Label Position"], json!("Left of Value"));
    assert_eq!(details["Value Font Size"], json!("8 pt"));
    // Label Position is the fourth detail, and has the five choices the reference saves: Right of Value among them.
    for (choice, said) in ["Not Shown", "Left of Value", "Right of Value", "Above Value", "Below Value"].iter().enumerate() {
        choose(&mut w, "dgitem.detail.3", &format!("dgitem.detail.3.choice.{choice}"));
        assert_eq!(dialog(&w)["item"]["details"]["Label Position"], json!(said), "choice {choice}");
    }
    // Fill Type is the eighth, None or Filled.
    for (choice, said) in ["None", "Filled"].iter().enumerate() {
        choose(&mut w, "dgitem.detail.7", &format!("dgitem.detail.7.choice.{choice}"));
        assert_eq!(dialog(&w)["item"]["details"]["Fill Type"], json!(said), "choice {choice}");
    }
    choose(&mut w, "dgitem.detail.3", "dgitem.detail.3.choice.3");
    assert_eq!(dialog(&w)["item"]["details"]["Label Position"], json!("Above Value"));
    // The value font size, the third, has none: a click opens an edit box in place, and Escape puts the value back.
    click_on(&mut w, "dgitem.detail.2");
    assert!(is_drawn(&w, "dgitem.detail.2.edit"));
    retype(&mut w, "dgitem.detail.2.edit", "20 pt");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!dialog(&w).is_null(), "Escape closed the box and not the dialog");
    assert_eq!(dialog(&w)["item"]["details"]["Value Font Size"], json!("8 pt"));
    click_on(&mut w, "dgitem.detail.2");
    retype(&mut w, "dgitem.detail.2.edit", "12 pt");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(dialog(&w)["item"]["details"]["Value Font Size"], json!("12 pt"));
    click_on(&mut w, "dgitem.ok");
    let held = items(&mut w);
    assert_eq!(held[0]["details"]["Value Font Size"], json!("12 pt"));
    assert_eq!(held[0]["details"]["Label Position"], json!("Above Value"));
}

#[test]
fn the_details_list_of_a_text_style_is_the_one_read_for_it_with_a_default_label_in_brackets() {
    let mut w = window_with_fields(SIZE);
    run(&mut w, "data_graphic.item", json!({"name": "Graphic", "item": {"type": "text", "field": "{Status}"}}));
    let lists = [
        (
            "Text callout",
            json!([
                ["Show Value", "Yes"],
                ["Value Format", ""],
                ["Value Font Size", "8 pt"],
                ["Label Position", "Left of Value"],
                ["Label", "[Default]"],
                ["Label Font Size", "8 pt"],
                ["Border Type", "Bottom"],
                ["Fill Type", "None"],
                ["Callout Offset", "None"],
                ["Callout Width", "0"]
            ]),
        ),
        (
            "Mobile callout",
            json!([
                ["Show Value", "Yes"],
                ["Value Format", ""],
                ["Value Font Size", "8 pt"],
                ["Label", "[Default]"],
                ["Label Font Size", "6 pt"],
                ["Border Type", "Bottom"],
                ["Fill Type", "None"],
                ["Callout Offset", "None"],
                ["Callout Width", "0"],
                ["Label Position", "Not Shown"]
            ]),
        ),
        (
            "Triangle callout",
            json!([
                ["Value Format", ""],
                ["Value Font Size", "8 pt"],
                ["Callout Offset", "None"],
                ["Border Type", "None"],
                ["Fill Type", "Filled"],
                ["Value Length", "1"]
            ]),
        ),
        (
            "Heading 1",
            json!([
                ["Value Format", ""],
                ["Value Font Size", "8 pt"],
                ["Horizontal Offset", "Left"],
                ["Border Type", "None"],
                ["Fill Type", "Filled"],
                ["Callout Width", "0"],
                ["Vertical Offset", "Up"]
            ]),
        ),
        (
            "Text callout 2",
            json!([
                ["Show Value", "Yes"],
                ["Value Format", ""],
                ["Value Font Size", "8 pt"],
                ["Label", "[Default]"],
                ["Label Font Size", "8 pt"],
                ["Callout Offset", "None"],
                ["Callout Width", "0"],
                ["Label Position", "Left of Value"]
            ]),
        ),
    ];
    for (style, rows) in lists {
        run(&mut w, "data_graphic.item", json!({"name": "Graphic", "index": 1, "item": {"type": "text", "field": "{Status}", "style": style}}));
        w.rest();
        open_item(&mut w, 1);
        assert_eq!(dialog(&w)["item"]["style"], json!(style));
        assert_eq!(dialog(&w)["detailRows"], rows, "{style}");
        key(&mut w, Key::Escape, Modifiers::NONE);
        assert!(dialog(&w).is_null(), "{style}: the dialog closes");
    }
}

#[test]
fn a_text_style_chosen_starts_with_its_own_details_and_ok_gives_it_to_the_item_in_one_undo_step() {
    let mut w = window_with_fields(SIZE);
    open_new(&mut w);
    choose(&mut w, "dgitem.field", "dgitem.field.0");
    choose(&mut w, "dgitem.style", "dgitem.style.bubble-callout");
    let details = dialog(&w)["item"]["details"].clone();
    // The values Text callout started with give way to the bubble's own.
    assert_eq!((&details["Border Type"], &details["Fill Type"]), (&json!("None"), &json!("Filled")));
    choose(&mut w, "dgitem.style", "dgitem.style.heading-1");
    let details = dialog(&w)["item"]["details"].clone();
    assert_eq!((&details["Horizontal Offset"], &details["Vertical Offset"]), (&json!("Left"), &json!("Up")));
    // Horizontal Offset is the third detail and Vertical Offset the seventh, each a list.
    choose(&mut w, "dgitem.detail.2", "dgitem.detail.2.choice.2");
    choose(&mut w, "dgitem.detail.6", "dgitem.detail.6.choice.2");
    let details = dialog(&w)["item"]["details"].clone();
    assert_eq!((&details["Horizontal Offset"], &details["Vertical Offset"]), (&json!("Right"), &json!("Down")));
    let steps = undo_steps(&w);
    click_on(&mut w, "dgitem.ok");
    assert!(dialog(&w).is_null());
    assert_eq!(undo_steps(&w), steps + 1);
    let held = items(&mut w);
    assert_eq!(held[0]["style"], json!("Heading 1"));
    assert_eq!(held[0]["details"]["Vertical Offset"], json!("Down"));
}

#[test]
fn callout_offset_is_a_list_of_left_none_and_right_on_a_text_callout_and_a_progress_bar() {
    let mut w = window_with_fields(SIZE);
    open_new(&mut w);
    for other_type in [None, Some("dgitem.type.data_bar")] {
        if let Some(other_type) = other_type {
            choose(&mut w, "dgitem.type", other_type);
        }
        assert_eq!(dialog(&w)["item"]["details"]["Callout Offset"], json!("None"));
        choose(&mut w, "dgitem.detail.8", "dgitem.detail.8.choice.0");
        assert_eq!(dialog(&w)["item"]["details"]["Callout Offset"], json!("Left"));
        choose(&mut w, "dgitem.detail.8", "dgitem.detail.8.choice.2");
        assert_eq!(dialog(&w)["item"]["details"]["Callout Offset"], json!("Right"));
    }
}

#[test]
fn each_type_keeps_its_own_style_and_details_while_displayed_as_changes() {
    let mut w = window_with_fields(SIZE);
    open_new(&mut w);
    choose(&mut w, "dgitem.style", "dgitem.style.sail-tag");
    choose(&mut w, "dgitem.type", "dgitem.type.data_bar");
    assert_eq!(dialog(&w)["item"]["style"], json!("Progress bar"));
    choose(&mut w, "dgitem.style", "dgitem.style.ink-reservoir");
    choose(&mut w, "dgitem.type", "dgitem.type.text");
    assert_eq!(dialog(&w)["item"]["style"], json!("Sail Tag"));
    choose(&mut w, "dgitem.type", "dgitem.type.data_bar");
    assert_eq!(dialog(&w)["item"]["style"], json!("Ink Reservoir"));
}

/// The Details list of a data bar style as a measurement read it, caption and shown value (an empty text where the row shows none; `8 pt` where it read `8pt`).
fn as_read(style: &str) -> Vec<(&'static str, &'static str)> {
    let ends = [("Minimum Value", "0"), ("Maximum Value", "100")];
    let single = |rows: &[(&'static str, &'static str)]| ends.iter().chain(rows).copied().collect::<Vec<_>>();
    let several = [
        ("Label 1", "[Default]"),
        ("Field 2", "[Not used]"),
        ("Label 2", "[Default]"),
        ("Field 3", "[Not used]"),
        ("Label 3", "[Default]"),
        ("Field 4", "[Not used]"),
        ("Label 4", "[Default]"),
        ("Field 5", "[Not used]"),
        ("Label 5", "[Default]"),
    ];
    let head = [("Value Format", ""), ("Value Font Size", "8 pt"), ("Label Font Size", "8 pt")];
    let people = || {
        let mut rows = head.to_vec();
        rows.push(("Callout Offset", "None"));
        rows.extend(several);
        rows.extend([("Value Position", "Interior"), ("Label Position", "Not Shown"), ("Callout Width", "0")]);
        rows
    };
    match style {
        "Progress bar" => single(&[
            ("Value Position", "Interior"),
            ("Value Format", ""),
            ("Value Font Size", "8 pt"),
            ("Label Position", "Top"),
            ("Label", "[Default]"),
            ("Label Font Size", "8 pt"),
            ("Callout Offset", "None"),
            ("Callout Width", "0"),
        ]),
        "Data bar 1" | "Speedometer" => single(&[
            ("Value Format", ""),
            ("Value Font Size", "8 pt"),
            ("Label", "[Default]"),
            ("Label Font Size", "8 pt"),
            ("Callout Offset", "None"),
            ("Callout Width", "0"),
            ("Value Position", "Interior"),
            ("Label Position", "Top"),
        ]),
        "Data bar 2" => single(&[
            ("Value Format", ""),
            ("Value Font Size", "14 pt"),
            ("Label", "[Default]"),
            ("Label Font Size", "6 pt"),
            ("Value Position", "Left"),
            ("Label Position", "Left"),
            ("Callout Offset", "None"),
            ("Callout Width", "0"),
        ]),
        "Data bar 3" => single(&[
            ("Value Format", ""),
            ("Value Font Size", "6 pt"),
            ("Label", "[Default]"),
            ("Label Font Size", "6 pt"),
            ("Callout Offset", "None"),
            ("Callout Width", "0"),
            ("Value Position", "Interior"),
            ("Label Position", "Left"),
        ]),
        "Data bar 4" => single(&[
            ("Value Format", ""),
            ("Value Font Size", "8 pt"),
            ("Label", "[Default]"),
            ("Label Font Size", "8 pt"),
            ("Callout Offset", "None"),
            ("Callout Width", "0"),
            ("Label Position", "Top"),
            ("Value Position", "Not Shown"),
        ]),
        "Progress circle" => single(&[
            ("Value Format", ""),
            ("Value Font Size", "8 pt"),
            ("Label", "[Default]"),
            ("Label Font Size", "8 pt"),
            ("Label Position", "Bottom"),
            ("Value Position", "Right"),
            ("Callout Offset", "None"),
            ("Callout Height", "0"),
        ]),
        "Star rating" => single(&[
            ("Value Format", ""),
            ("Value Font Size", "8 pt"),
            ("Label", "[Default]"),
            ("Label Font Size", "8 pt"),
            ("Callout Offset", "None"),
            ("Callout Width", "0"),
            ("Value Position", "Not Shown"),
            ("Label Position", "Top"),
        ]),
        "Multi-bar graph" => {
            let mut rows = single(&[
                ("Value Format", ""),
                ("Value Font Size", "8 pt"),
                ("Label Font Size", "8 pt"),
                ("Callout Height", "0"),
                ("Value Position", "Interior"),
                ("Label Position", "Not Shown"),
                ("Callout Offset", "None"),
            ]);
            rows.extend(several);
            rows
        }
        "People rating" | "Stacked bar 1" => people(),
        "Thermometer" | "Stacked bar 2" => {
            let mut rows = head.to_vec();
            rows.extend(several);
            rows.extend([("Value Position", "Interior"), ("Label Position", "Not Shown"), ("Callout Offset", "None"), ("Callout Height", "0")]);
            rows
        }
        other => panic!("no reading of {other}"),
    }
}

#[test]
fn each_data_bar_style_lists_its_details_in_the_dialog_as_read() {
    let mut w = window_with_fields(SIZE);
    open_new(&mut w);
    choose(&mut w, "dgitem.field", "dgitem.field.1");
    choose(&mut w, "dgitem.type", "dgitem.type.data_bar");
    for style in BAR_STYLES.into_iter().take(13) {
        choose(&mut w, "dgitem.style", &format!("dgitem.style.{}", style.to_ascii_lowercase().replace(' ', "-")));
        let want = as_read(style);
        assert_eq!(dialog(&w)["detailRows"], json!(want), "{style}");
        // Each row is drawn where a person can press it, the last one too.
        let last = format!("dgitem.detail.{}", want.len() - 1);
        assert!(is_drawn(&w, &last), "{style}: {last}");
    }
}

#[test]
fn field_2_of_a_people_rating_is_a_list_of_the_pages_fields_and_not_used() {
    let mut w = window_with_fields(SIZE);
    open_new(&mut w);
    choose(&mut w, "dgitem.field", "dgitem.field.1");
    choose(&mut w, "dgitem.type", "dgitem.type.data_bar");
    choose(&mut w, "dgitem.style", "dgitem.style.people-rating");
    // Field 2 is the sixth row.
    click_on(&mut w, "dgitem.detail.5");
    let offered: Vec<String> = elements_named(&w, "dgitem.detail.5.choice.").into_iter().map(|e| e.0).collect();
    assert_eq!(offered.len(), 3, "[Not used], Status and Value: {offered:?}");
    click_on(&mut w, "dgitem.detail.5.choice.1");
    assert_eq!(dialog(&w)["item"]["details"]["Field 2"], json!("{Status}"));
    assert_eq!(dialog(&w)["detailRows"][5], json!(["Field 2", "Status"]));
    let steps = undo_steps(&w);
    click_on(&mut w, "dgitem.ok");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert_eq!(items(&mut w)[0]["details"]["Field 2"], json!("{Status}"));

    open_item(&mut w, 1);
    choose(&mut w, "dgitem.detail.5", "dgitem.detail.5.choice.0");
    click_on(&mut w, "dgitem.ok");
    assert_eq!(items(&mut w)[0]["details"]["Field 2"], json!("[Not used]"));
}

// ------------------------------------------------------------------------------------------------------------------ Icon Set

#[test]
fn a_flags_item_starts_with_five_rules_that_equal_an_empty_value() {
    let mut w = window_with_fields(SIZE);
    open_new(&mut w);
    choose(&mut w, "dgitem.field", "dgitem.field.1");
    choose(&mut w, "dgitem.type", "dgitem.type.icon_set");
    choose(&mut w, "dgitem.style", "dgitem.style.flags");
    for n in 0..5 {
        assert_eq!(dialog(&w)["item"]["rules"][n], json!({"operator": "equals", "operands": [null]}), "rule {n}");
        assert!(is_drawn(&w, &format!("dgitem.rule.{n}.value1")), "rule {n} has a Value list");
    }
    // Rules that were left as they came give way to those of another set, and a rule that was changed stays.
    choose(&mut w, "dgitem.style", "dgitem.style.icon-set-2");
    assert_eq!(dialog(&w)["item"]["rules"][2], json!({"operator": "not_used"}));
    choose(&mut w, "dgitem.style", "dgitem.style.flags");
    assert_eq!(dialog(&w)["item"]["rules"][2], json!({"operator": "equals", "operands": [null]}));
    choose(&mut w, "dgitem.rule.0.operator", "dgitem.rule.0.operator.greater_than");
    choose(&mut w, "dgitem.style", "dgitem.style.boxes");
    assert_eq!(dialog(&w)["item"]["rules"][0]["operator"], json!("greater_than"));
}

#[test]
fn lights_and_icon_sets_1_to_4_show_their_own_number_of_rules() {
    let mut w = window_with_fields(SIZE);
    open_new(&mut w);
    choose(&mut w, "dgitem.field", "dgitem.field.1");
    choose(&mut w, "dgitem.type", "dgitem.type.icon_set");
    for (style, rows) in [("lights", 4), ("icon-set-1", 3), ("icon-set-2", 2), ("icon-set-3", 5), ("icon-set-4", 2)] {
        choose(&mut w, "dgitem.style", &format!("dgitem.style.{style}"));
        for n in 0..5 {
            assert_eq!(is_drawn(&w, &format!("dgitem.rule.{n}.operator")), n < rows, "{style}, rule {n}");
            assert_eq!(is_drawn(&w, &format!("dgitem.rule.{n}.icon")), n < rows, "{style}, the icon of rule {n}");
        }
        for n in 0..rows {
            assert_eq!(dialog(&w)["item"]["rules"][n]["operator"], json!("equals"), "{style}, rule {n}");
        }
    }
    // OK needs one rule with a value.
    rule_value(&mut w, 0, "21");
    let steps = undo_steps(&w);
    click_on(&mut w, "dgitem.ok");
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(items(&mut w)[0]["style"], json!("Icon set 4"));
}

/// Gives rule `rule` of an icon set the value `text`, typed.
fn rule_value(w: &mut Window, rule: usize, text: &str) {
    click_on(w, &format!("dgitem.rule.{rule}.value1"));
    click_on(w, &format!("dgitem.rule.{rule}.value1.enter_value"));
    retype(w, &format!("dgitem.rule.{rule}.value1.edit"), text);
    key(w, Key::Enter, Modifiers::NONE);
}

#[test]
fn ok_refuses_an_icon_set_item_with_no_defined_rule_in_words_and_accepts_one_rule_with_a_value() {
    let mut w = window_with_fields(SIZE);
    open_new(&mut w);
    choose(&mut w, "dgitem.field", "dgitem.field.1");
    choose(&mut w, "dgitem.type", "dgitem.type.icon_set");
    let steps = undo_steps(&w);
    // Every rule equals nothing.
    click_on(&mut w, "dgitem.ok");
    assert!(!dialog(&w).is_null(), "the dialog stays open");
    assert_eq!(dialog(&w)["error"], json!("At least one rule must be defined."));
    assert!(is_drawn(&w, "dgitem.error"));
    assert_eq!(undo_steps(&w), steps, "nothing was sent");
    assert!(items(&mut w).is_empty());
    // Rules that are Not Used compare with nothing either.
    for n in 0..5 {
        choose(&mut w, &format!("dgitem.rule.{n}.operator"), &format!("dgitem.rule.{n}.operator.not_used"));
    }
    click_on(&mut w, "dgitem.ok");
    assert!(!dialog(&w).is_null() && dialog(&w)["error"] == json!("At least one rule must be defined."));
    // One rule with a value is enough: equals 21.
    choose(&mut w, "dgitem.rule.2.operator", "dgitem.rule.2.operator.equals");
    rule_value(&mut w, 2, "21");
    assert!(dialog(&w)["error"].is_null(), "the words go when a value is being given");
    click_on(&mut w, "dgitem.ok");
    assert!(dialog(&w).is_null(), "the dialog closes");
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(items(&mut w)[0]["rules"][2], json!({"operator": "equals", "operands": [{"kind": "value", "value": "21"}]}));
}

#[test]
fn a_rule_past_the_rules_of_its_set_is_not_a_defined_rule() {
    let mut w = window_with_fields(SIZE);
    let not_used = json!({"operator": "not_used"});
    let rules = json!([not_used, not_used, {"operator": "equals", "operands": ["5"]}, not_used, not_used]);
    run(
        &mut w,
        "data_graphic.item",
        json!({"name": "Graphic", "item": {"type": "icon_set", "field": "{Status}", "style": "Icon set 2", "rules": rules}}),
    );
    w.rest();
    open_item(&mut w, 1);
    let steps = undo_steps(&w);
    click_on(&mut w, "dgitem.ok");
    assert!(!dialog(&w).is_null(), "Icon set 2 has two rules and the third is none of them");
    assert_eq!(dialog(&w)["error"], json!("At least one rule must be defined."));
    assert_eq!(undo_steps(&w), steps);
}

#[test]
fn a_rule_has_one_value_or_two_for_between_and_takes_a_value_an_expression_another_field_or_a_date() {
    let mut w = window_with_fields(SIZE);
    open_new(&mut w);
    choose(&mut w, "dgitem.type", "dgitem.type.icon_set");
    for n in 0..5 {
        assert!(is_drawn(&w, &format!("dgitem.rule.{n}.icon")) && is_drawn(&w, &format!("dgitem.rule.{n}.operator")), "rule {n}");
        assert!(is_drawn(&w, &format!("dgitem.rule.{n}.value1")) && !is_drawn(&w, &format!("dgitem.rule.{n}.value2")), "equals takes one value");
    }
    choose(&mut w, "dgitem.rule.4.operator", "dgitem.rule.4.operator.not_used");
    assert!(!is_drawn(&w, "dgitem.rule.4.value1"), "[Not Used] compares with nothing");
    choose(&mut w, "dgitem.rule.0.operator", "dgitem.rule.0.operator.between");
    assert!(is_drawn(&w, "dgitem.rule.0.value1") && is_drawn(&w, "dgitem.rule.0.value2"));
    choose(&mut w, "dgitem.rule.1.operator", "dgitem.rule.1.operator.equals");
    assert!(is_drawn(&w, "dgitem.rule.1.value1") && !is_drawn(&w, "dgitem.rule.1.value2"));

    // A blank operand has no value of its own in the list: the four routes alone.
    click_on(&mut w, "dgitem.rule.1.value1");
    assert!(!is_drawn(&w, "dgitem.rule.1.value1.current"));
    click_on(&mut w, "dgitem.rule.1.value1.enter_value");
    retype(&mut w, "dgitem.rule.1.value1.edit", "On");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(dialog(&w)["item"]["rules"][1], json!({"operator": "equals", "operands": [{"kind": "value", "value": "On"}]}));
    // Now the value is in the list, first.
    click_on(&mut w, "dgitem.rule.1.value1");
    assert!(is_drawn(&w, "dgitem.rule.1.value1.current"));
    click_on(&mut w, "dgitem.rule.1.value1.enter_expression");
    retype(&mut w, "dgitem.rule.1.value1.edit", "Prop.Value");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(dialog(&w)["item"]["rules"][1]["operands"][0], json!({"kind": "expression", "value": "Prop.Value"}));

    choose(&mut w, "dgitem.rule.0.value1", "dgitem.rule.0.value1.more_fields");
    choose(&mut w, "dgitem.rule.0.value1", "dgitem.rule.0.value1.field.1");
    assert_eq!(dialog(&w)["item"]["rules"][0]["operands"][0], json!({"kind": "field", "value": "{Value}"}));

    choose(&mut w, "dgitem.rule.0.value2", "dgitem.rule.0.value2.enter_date");
    let month = dialog(&w)["calendarMonth"].as_str().expect("the calendar is open").to_owned();
    click_on(&mut w, "dgitem.calendar.day.15");
    assert!(dialog(&w)["calendarMonth"].is_null(), "a day closes the calendar");
    assert_eq!(dialog(&w)["item"]["rules"][0]["operands"][1], json!({"kind": "date", "value": format!("{month}-15")}));

    click_on(&mut w, "dgitem.ok");
    let held = items(&mut w);
    assert_eq!(held[0]["type"], json!("icon_set"));
    assert_eq!(held[0]["rules"][0]["operator"], json!("between"));
    assert_eq!(held[0]["rules"][0]["operands"][1], json!({"kind": "date", "value": format!("{month}-15")}));
    assert_eq!(held[0]["rules"][4], json!({"operator": "not_used"}));
}

#[test]
fn the_calendar_goes_a_month_back_and_on_and_escape_closes_it_alone() {
    let mut w = window_with_fields(SIZE);
    open_new(&mut w);
    choose(&mut w, "dgitem.type", "dgitem.type.icon_set");
    choose(&mut w, "dgitem.rule.0.operator", "dgitem.rule.0.operator.greater_than");
    choose(&mut w, "dgitem.rule.0.value1", "dgitem.rule.0.value1.enter_date");
    let first = dialog(&w)["calendarMonth"].as_str().unwrap().to_owned();
    click_on(&mut w, "dgitem.calendar.next");
    assert_ne!(dialog(&w)["calendarMonth"].as_str(), Some(first.as_str()));
    click_on(&mut w, "dgitem.calendar.prev");
    assert_eq!(dialog(&w)["calendarMonth"].as_str(), Some(first.as_str()));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!dialog(&w).is_null());
    assert!(dialog(&w)["calendarMonth"].is_null());
}

// ------------------------------------------------------------------------------------------------------------------ Color by Value

#[test]
fn a_row_takes_a_fill_from_the_palette_or_the_colors_dialog_and_a_text_colour_or_use_default() {
    let mut w = window_with_fields(SIZE);
    run_command(&mut w, "theme.apply", json!({"theme": "tidepool"}));
    open_new(&mut w);
    choose(&mut w, "dgitem.type", "dgitem.type.color_by_value");
    let fill = |w: &Window, n: usize| dialog(w)["item"]["assignments"][n]["fill"].as_str().unwrap().to_owned();
    let text = |w: &Window, n: usize| dialog(w)["item"]["assignments"][n]["text_color"].as_str().unwrap().to_owned();
    assert_ne!(fill(&w, 0), fill(&w, 1), "two rows start with two colours");
    assert_eq!(text(&w, 0), "default");

    click_on(&mut w, "dgitem.assign.0.fill");
    let (name, ..) = elements_named(&w, "palette.dgitem.0.fill.standard.").into_iter().next().expect("the standard colours are there");
    assert!(!is_drawn(&w, "palette.dgitem.0.fill.default"), "a fill has no Use Default");
    click_on(&mut w, &name);
    assert_eq!(fill(&w, 0), name.rsplit('.').next().unwrap());

    click_on(&mut w, "dgitem.assign.1.text");
    let (name, ..) = elements_named(&w, "palette.dgitem.1.text.standard.").into_iter().next().unwrap();
    click_on(&mut w, &name);
    assert_eq!(text(&w, 1), name.rsplit('.').next().unwrap());
    click_on(&mut w, "dgitem.assign.1.text");
    click_on(&mut w, "palette.dgitem.1.text.default");
    assert_eq!(text(&w, 1), "default");

    // A theme swatch is held as the RGB value of the colour it shows.
    click_on(&mut w, "dgitem.assign.1.fill");
    let (name, ..) = elements_named(&w, "palette.dgitem.1.fill.theme:accent2").into_iter().next().expect("the theme colours are there");
    click_on(&mut w, &name);
    assert!(Rgb::parse(&fill(&w, 1)).is_some(), "{}", fill(&w, 1));

    // More Colors opens the Colors dialog over this one, and its OK gives the row the colour.
    click_on(&mut w, "dgitem.assign.0.fill");
    click_on(&mut w, "palette.dgitem.0.fill.more");
    assert_eq!(w.state().window_state()["colorsDialog"]["target"], json!("data_graphic_fill"));
    click_on(&mut w, "colors.standard.#000000");
    click_on(&mut w, "colors.ok");
    assert!(w.state().window_state()["colorsDialog"].is_null());
    assert!(!dialog(&w).is_null());
    assert_eq!(fill(&w, 0), "#000000");

    click_on(&mut w, "dgitem.ok");
    let held = items(&mut w);
    assert_eq!(held[0]["assignments"][0]["fill"], json!("#000000"));
    assert!(Rgb::parse(held[0]["assignments"][1]["fill"].as_str().unwrap()).is_some(), "the theme colour is held as its RGB value");
}

// ------------------------------------------------------------------------------------------------------------------ the command

#[test]
fn the_command_refuses_in_words_what_it_cannot_open_and_close_closes() {
    let mut w = window_with_fields(SIZE);
    for (params, wants) in [
        (json!({}), "missing `name`"),
        (json!({"name": "Nothing"}), "no data graphic called"),
        (json!({"name": "Graphic", "index": 1}), "has 0 items"),
        (json!({"name": "Graphic", "index": "1"}), "whole number"),
    ] {
        let said = w.state_mut().execute("window.dataGraphicItem", &params).unwrap_err().to_string();
        assert!(said.contains(wants), "{params}: {said}");
        assert!(dialog(&w).is_null(), "{params}");
    }
    open_new(&mut w);
    run_command(&mut w, "window.dataGraphicItem", json!({"close": true}));
    assert!(dialog(&w).is_null());
}

#[test]
fn a_narrow_window_draws_every_part_inside_it() {
    let mut w = window_with_fields([420.0, 700.0]);
    open_new(&mut w);
    for kind in ["text", "data_bar", "icon_set", "color_by_value"] {
        choose(&mut w, "dgitem.type", &format!("dgitem.type.{kind}"));
        for name in ["dgitem.type", "dgitem.ok", "dgitem.cancel"] {
            let rect = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn in {kind}")).rect;
            assert!(rect.left() >= 0.0 && rect.right() <= 420.0 && rect.bottom() <= 700.0, "{kind}: {name} at {rect:?}");
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------ a look at the dialog

/// Pictures of the Field dialog of More Fields..., with a shape selected and with none, written to the folder `FIELD_LOOK` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Field dialog over Edit Item to FIELD_LOOK, for a person to look at"]
fn a_look_at_more_fields_with_and_without_a_shape() {
    use diacraft_engine::Session;

    let dir = std::path::PathBuf::from(std::env::var_os("FIELD_LOOK").expect("FIELD_LOOK names the folder to write to"));
    for (tag, selected) in [("shape", true), ("no-shape", false)] {
        let textures = Textures::default();
        let mut session = Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
        let mut w =
            egui_kittest::Harness::builder().with_size([900.0, 900.0]).with_step_dt(1.0 / 60.0).renderer(textures.clone()).build_eframe(|_| {
                app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
            });
        w.rest();
        let id = run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0}))["id"].as_u64().unwrap() as u32;
        run(
            &mut w,
            "shapedata.define",
            json!({"id": id, "fields": [
                {"label": "Progress", "name": "Progress", "type": "number", "value": "50", "sort_key": "1"},
                {"label": "Cost", "name": "Cost", "type": "number", "value": "120", "sort_key": "2"}
            ]}),
        );
        run(&mut w, "data_graphic.define", json!({"name": "Graphic", "items": []}));
        let chosen: Vec<u32> = if selected { vec![id] } else { Vec::new() };
        w.state_mut().select(&chosen);
        w.rest();
        open_new(&mut w);
        open_more_fields(&mut w);
        click_on(&mut w, "field.category.shape_data");
        w.rest();
        save_png(&dir.join(format!("{tag}-shape-data.png")), paint(&w, &textures));
    }
}

/// Pictures of the dialog, written to the folder `DGITEM_DUMP` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Edit Item dialog to DGITEM_DUMP, for a person to look at"]
fn a_look_at_edit_item() {
    use diacraft_engine::Session;
    use diacraft_ui_egui::DiacraftApp;
    use diacraft_ui_egui::render_worker::bundled_drawer;

    use crate::stencils::{Textures, paint, save_png};

    let dir = std::path::PathBuf::from(std::env::var_os("DGITEM_DUMP").expect("DGITEM_DUMP names the folder to write to"));
    for (theme, size) in [("light", [900.0_f32, 900.0_f32]), ("dark", [900.0, 900.0]), ("light", [420.0, 640.0])] {
        let textures = Textures::default();
        let mut session = Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
        let mut w = egui_kittest::Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).renderer(textures.clone()).build_eframe(|_| {
            app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
        });
        w.rest();
        run_command(&mut w, "window.theme", json!({ "theme": theme }));
        let id = run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0}))["id"].as_u64().unwrap() as u32;
        run(
            &mut w,
            "shapedata.define",
            json!({"id": id, "fields": [
                {"label": "Status", "name": "Status", "type": "string", "value": "On", "sort_key": "1"},
                {"label": "Value", "name": "Value", "type": "number", "value": "21", "sort_key": "2"}
            ]}),
        );
        run(&mut w, "data_graphic.define", json!({"name": "Graphic", "items": []}));
        w.state_mut().select(&[id]);
        w.rest();
        open_new(&mut w);
        let width = size[0] as u32;
        let shot = |w: &mut Window, name: &str| {
            w.rest();
            save_png(&dir.join(format!("{theme}-{width}-{name}.png")), paint(w, &textures));
        };
        shot(&mut w, "1-text");
        choose(&mut w, "dgitem.type", "dgitem.type.data_bar");
        shot(&mut w, "2-data-bar");
        click_on(&mut w, "dgitem.style");
        shot(&mut w, "2a-bar-styles");
        click_on(&mut w, "dgitem.style.people-rating");
        shot(&mut w, "2b-people-rating");
        // A short window scrolls the row out of sight, where a press does not reach it.
        if size[1] >= 900.0 {
            click_on(&mut w, "dgitem.detail.5");
            shot(&mut w, "2c-field-2-list");
            key(&mut w, Key::Escape, Modifiers::NONE);
        }
        choose(&mut w, "dgitem.style", "dgitem.style.thermometer");
        shot(&mut w, "2d-thermometer");
        choose(&mut w, "dgitem.type", "dgitem.type.icon_set");
        shot(&mut w, "2a-icon-set-new");
        choose(&mut w, "dgitem.style", "dgitem.style.faces");
        choose(&mut w, "dgitem.rule.0.operator", "dgitem.rule.0.operator.between");
        choose(&mut w, "dgitem.rule.1.operator", "dgitem.rule.1.operator.equals");
        shot(&mut w, "3-icon-set");
        choose(&mut w, "dgitem.style", "dgitem.style.icon-set-3");
        shot(&mut w, "3a-icon-set-3");
        choose(&mut w, "dgitem.style", "dgitem.style.faces");
        choose(&mut w, "dgitem.rule.0.value1", "dgitem.rule.0.value1.enter_date");
        shot(&mut w, "4-calendar");
        key(&mut w, Key::Escape, Modifiers::NONE);
        choose(&mut w, "dgitem.field", "dgitem.field.1");
        choose(&mut w, "dgitem.type", "dgitem.type.color_by_value");
        shot(&mut w, "4a-unique");
        choose(&mut w, "dgitem.method", "dgitem.method.range");
        shot(&mut w, "5-ranges");
        click_on(&mut w, "dgitem.assign.3.from");
        click_on(&mut w, "dgitem.insert");
        shot(&mut w, "5a-ranges-inserted");
        click_on(&mut w, "dgitem.delete");
        click_on(&mut w, "dgitem.assign.0.text");
        shot(&mut w, "6-palette");
        key(&mut w, Key::Escape, Modifiers::NONE);
        click_on(&mut w, "dgitem.field");
        shot(&mut w, "7-field-list");
        click_on(&mut w, "dgitem.field.more");
        shot(&mut w, "8-field-empty");
        click_on(&mut w, "field.category.shape_data");
        shot(&mut w, "9-field-shape-data");
        click_on(&mut w, "field.category.geometry");
        shot(&mut w, "10-field-geometry");
        click_on(&mut w, "field.category.custom");
        click_on(&mut w, "field.formula");
        type_text(&mut w, "Width+Height");
        shot(&mut w, "11-field-custom");
    }
}

/// Pictures of Edit Item on a number field, written to the folder `DGITEM_RANGES` names, for a person to look at: the unique values and the ranges offered for 5, 12 and 250, and for
/// 0.2, 0.5 and 0.9. Not a test of anything.
#[test]
#[ignore = "writes pictures of the ranges offered to DGITEM_RANGES, for a person to look at"]
fn a_look_at_the_ranges_offered() {
    let dir = std::path::PathBuf::from(std::env::var_os("DGITEM_RANGES").expect("DGITEM_RANGES names the folder to write to"));
    for (name, values) in [("5-12-250", ["5", "12", "250"]), ("0.2-0.5-0.9", ["0.2", "0.5", "0.9"])] {
        let textures = Textures::default();
        let mut session = diacraft_engine::Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
        let mut w =
            egui_kittest::Harness::builder().with_size([900.0, 900.0]).with_step_dt(1.0 / 60.0).renderer(textures.clone()).build_eframe(|_| {
                app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
            });
        w.rest();
        let ids: Vec<u32> = values
            .iter()
            .enumerate()
            .map(|(n, value)| {
                let id = run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 1.0 + n as f64 * 1.5, "y": 6.0}))["id"]
                    .as_u64()
                    .unwrap() as u32;
                run(
                    &mut w,
                    "shapedata.define",
                    json!({"id": id, "fields": [{"label": "Score", "name": "Score", "type": "number", "value": value, "sort_key": "1"}]}),
                );
                id
            })
            .collect();
        run(&mut w, "data_graphic.define", json!({"name": "Graphic", "items": []}));
        w.state_mut().select(&ids[..1]);
        w.rest();
        open_new(&mut w);
        choose(&mut w, "dgitem.type", "dgitem.type.color_by_value");
        w.rest();
        save_png(&dir.join(format!("{name}-1-unique.png")), paint(&w, &textures));
        choose(&mut w, "dgitem.method", "dgitem.method.range");
        w.rest();
        save_png(&dir.join(format!("{name}-2-ranges.png")), paint(&w, &textures));
    }
}

// ------------------------------------------------------------------------------------------------------------------ pictures

/// Pictures for a person to look at, written to the folder `DGITEM_SHOTS` names: a Text callout whose label is right of its value, filled and outlined, over a progress bar with its label
/// and its value on it, and Edit Item's Label Position and Fill Type lists. Not a test of anything.
#[test]
#[ignore = "writes pictures of the data graphic items to DGITEM_SHOTS, for a person to look at"]
fn a_look_at_the_items_and_the_details_lists() {
    let dir = std::path::PathBuf::from(std::env::var_os("DGITEM_SHOTS").expect("DGITEM_SHOTS names the folder to write to"));
    let textures = Textures::default();
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
    let mut w = egui_kittest::Harness::builder().with_size(SIZE).with_pixels_per_point(1.0).renderer(textures.clone()).build_eframe(|_| {
        app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
    });
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 200}));
    let id = run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0}))["id"].as_u64().unwrap() as u32;
    run(
        &mut w,
        "shapedata.define",
        json!({"id": id, "fields": [
            {"label": "Status", "name": "Status", "type": "string", "value": "On", "sort_key": "1"},
            {"label": "Value", "name": "Value", "type": "number", "value": "63", "sort_key": "2"}
        ]}),
    );
    run(
        &mut w,
        "data_graphic.define",
        json!({"name": "Graphic", "items": [
            {"type": "text", "field": "{Status}", "details": {"Label Position": "Right of Value", "Fill Type": "Filled", "Border Type": "Outline"}},
            {"type": "data_bar", "field": "{Value}", "details": {"Label Position": "Interior", "Value Position": "Interior"}}
        ]}),
    );
    run(&mut w, "data_graphic.apply", json!({"graphic": "Graphic", "ids": [id]}));
    w.rest();
    save_png(&dir.join("items.png"), paint(&w, &textures));
    open_item(&mut w, 1);
    click_on(&mut w, "dgitem.detail.3");
    save_png(&dir.join("label-position-list.png"), paint(&w, &textures));
    click_on(&mut w, "dgitem.detail.3.choice.2");
    click_on(&mut w, "dgitem.detail.7");
    save_png(&dir.join("fill-type-list.png"), paint(&w, &textures));
}
