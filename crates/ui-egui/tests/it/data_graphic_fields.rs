//! The Data Graphic Fields pane, Position and Configure in the window.
//! A node of the pane for each data set of the drawing, and field names in any letter case.
//! The person's pointer is given to egui, and what is checked is the drawing the commands changed and what the window drew.

use std::sync::Arc;
use std::time::Duration;

use diacraft_engine::Session;
use diacraft_engine::doc::data_sets::{Column, ColumnType, Key as RowKey, NewDataSet};
use diacraft_engine::doc::{CellAddr, CellEdit, SheetRef, Value, WriteOrigin};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::ribbon::spec::{Kind, Mark, all_tabs};
use egui_kittest::kittest::Queryable;
use serde_json::{Value as Json, json};

use crate::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, fast_window_with, press, run_command};

const GALLERY: &str = "ribbon.Data.DataGraphicCalloutsGallery";
const POSITION: &str = "ribbon.Data.DataGraphicPosition";
const CONFIGURE: &str = "ribbon.Data.DataGraphicsConfigure";
const FIELDS_BOX: &str = "ribbon.Data.DataOptionsPane";

/// A window on the Data tab on a blank drawing, with a renderer that keeps its textures, so that a frame can be written out for a person to look at.
fn data_window(size: [f32; 2]) -> (Window, Textures) {
    data_window_on(size, diacraft_testkit::fixtures::landscape_session())
}

/// [`data_window`] on the drawing of `session`.
fn data_window_on(size: [f32; 2], session: Session) -> (Window, Textures) {
    let textures = Textures::default();
    let mut w = fast_window_with(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), size, textures.clone());
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    run_command(&mut w, "window.tab", json!({"tab": "Data"}));
    (w, textures)
}

/// Writes the window's frame as `<name>.png` into the folder `DGFIELDS_FRAMES` names, when it names one. Nothing is asserted on it.
fn look(w: &mut Window, textures: &Textures, name: &str) {
    let Some(dir) = std::env::var_os("DGFIELDS_FRAMES") else { return };
    w.advance(Duration::from_secs(1));
    w.rest();
    let frame = paint(w, textures);
    save_png(&std::path::PathBuf::from(dir).join(format!("{name}.png")), frame);
}

/// A drawing whose links give no shape a data graphic of their own, so that what a tick does is all there is.
fn drawing() -> Session {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    s.edit("test: no graphics", |d| {
        let addr = CellAddr::direct("DataGraphicAfterLink");
        d.write_cell(&SheetRef::Document, &addr, CellEdit::Value(Value::from_text("0")), WriteOrigin::Drawing).unwrap();
        Ok(())
    })
    .unwrap();
    s
}

/// A data set of the columns given with one row of the values given, added as an import does; its id.
fn import(s: &mut Session, name: &str, columns: &[(&str, ColumnType)], row: &[&str]) -> u32 {
    let new = NewDataSet {
        name: name.to_owned(),
        source: None,
        columns: columns.iter().map(|(n, kind)| Column::new(*n, format!("_VisDM_{n}")).of_type(*kind)).collect(),
        rows: vec![row.iter().map(|t| Some(Box::from(*t))).collect()],
        key: RowKey::RowOrder,
        time_refreshed: None,
    };
    s.edit("Import Data", |d| Ok(Arc::make_mut(&mut d.data_sets).add(new).unwrap())).unwrap()
}

/// `Parts`: the text column Part and the number column Qty.
fn parts(s: &mut Session) -> u32 {
    import(s, "Parts", &[("Part", ColumnType::String), ("Qty", ColumnType::Number)], &["Bolt", "12"])
}

fn run(w: &mut Window, id: &str, params: Json) -> Json {
    let answer = w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("{id}: {e}"));
    w.rest();
    answer
}

/// A rectangle at `x` with the fields given: `(label, type, value)`.
fn with_fields(w: &mut Window, x: f64, fields: &[(&str, &str, &str)]) -> u32 {
    let id = run(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 5.0}))["id"].as_u64().unwrap() as u32;
    let rows: Vec<Json> = fields
        .iter()
        .enumerate()
        // No `name`: the engine makes one a formula can use from the label, which may hold spaces.
        .map(|(n, (label, kind, value))| json!({"label": label, "type": kind, "value": value, "sort_key": format!("{n}")}))
        .collect();
    run(w, "shapedata.define", json!({"id": id, "fields": rows}));
    id
}

fn select(w: &mut Window, ids: &[u32]) {
    w.state_mut().select(ids);
    w.rest();
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn hit(w: &mut Window, name: &str) {
    press(w, name);
    w.rest();
}

fn tick(label: &str) -> String {
    format!("pane.data_graphic_fields.tick.{label}")
}

fn name_of(label: &str) -> String {
    format!("pane.data_graphic_fields.field.{label}")
}

/// The heading of the node of data set `set`.
fn node(set: u32) -> String {
    format!("pane.data_graphic_fields.set.{set}")
}

fn set_tick(set: u32, column: &str) -> String {
    format!("{}.tick.{column}", node(set))
}

fn set_name(set: u32, column: &str) -> String {
    format!("{}.field.{column}", node(set))
}

fn top(w: &Window, name: &str) -> f32 {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.top()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// The items of the data graphic of `shape`, as `type:field`.
fn items(w: &mut Window, shape: u32) -> Vec<String> {
    let listed = run(w, "data_graphic.list", json!({"page": 1}));
    let host = listed["shapes"].as_array().unwrap().iter().find(|h| h["shape"] == shape);
    host.map_or_else(Vec::new, |h| {
        h["items"].as_array().unwrap().iter().map(|i| format!("{}:{}", i["type"].as_str().unwrap(), i["field"].as_str().unwrap())).collect()
    })
}

/// The definition `shape` names.
fn definition_of(w: &mut Window, shape: u32) -> Json {
    let listed = run(w, "data_graphic.list", json!({"page": 1}));
    let name = listed["shapes"].as_array().unwrap().iter().find(|h| h["shape"] == shape).unwrap()["definition"].clone();
    listed["definitions"].as_array().unwrap().iter().find(|d| d["name"] == name).unwrap().clone()
}

/// A blank drawing greys the gallery, Position and Configure; a shape with a typed number field Progress, nothing linked, is listed under Shape Data and wakes the gallery once
/// the field is highlighted.
#[test]
fn a_blank_drawing_is_quiet_and_a_typed_progress_field_is_listed_under_shape_data() {
    let (mut w, textures) = data_window([1400.0, 900.0]);
    for control in [GALLERY, POSITION, CONFIGURE] {
        assert!(!enabled(&w, control), "{control} is quiet on a blank drawing");
    }
    assert!(enabled(&w, FIELDS_BOX), "the pane opens on a drawing");
    hit(&mut w, FIELDS_BOX);
    let no_data = "This page has no data. Import external data (Data > Quick Import or Custom Import) or add Shape Data to a shape, and its fields are listed here.";
    assert!(w.query_all_by_label(no_data).next().is_some(), "with no field the pane names both places one comes from");
    for named in ["ribbon.Data.QuickDataLinkDataToShapes", "ribbon.Data.DataLinkDataToShapes"] {
        assert!(enabled(&w, named), "{named}: the line names buttons a person can press");
    }
    look(&mut w, &textures, "pane-empty");

    let shape = with_fields(&mut w, 3.0, &[("Progress", "number", "40")]);
    select(&mut w, &[]);
    assert!(w.query_all_by_label(no_data).next().is_none(), "the line goes once a shape has a field");
    assert!(w.query_all_by_label("Choose column fields to apply data graphics").next().is_some(), "the heading");
    assert!(w.query_all_by_label("Shape Data").next().is_some(), "the node");
    assert!(w.state().element(&name_of("Progress")).is_some(), "Progress is listed");
    assert!(!enabled(&w, POSITION), "no field is highlighted yet");
    assert!(!enabled(&w, CONFIGURE));

    hit(&mut w, &name_of("Progress"));
    assert!(enabled(&w, GALLERY), "the gallery is live once the field is highlighted");
    assert!(!enabled(&w, POSITION), "nothing is selected");
    select(&mut w, &[shape]);
    assert!(enabled(&w, POSITION));
    assert!(!enabled(&w, CONFIGURE), "no shape shows Progress, so there is no item to configure");
    assert!(items(&mut w, shape).is_empty(), "highlighting changes nothing");
    look(&mut w, &textures, "pane-highlighted");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The enabling half: three squares with Progress, the pane open and Progress highlighted. A tick with nothing selected gives each square one item in one step, and then
/// Configure is live for a square selected, and stays so when the pane is closed.
#[test]
fn with_progress_highlighted_a_tick_gives_the_three_squares_an_item_and_configure_wakes() {
    let (mut w, textures) = data_window([1400.0, 900.0]);
    let squares: Vec<u32> = [2.0, 4.5, 7.0].iter().map(|x| with_fields(&mut w, *x, &[("Progress", "number", "40")])).collect();
    select(&mut w, &[]);
    hit(&mut w, FIELDS_BOX);
    hit(&mut w, &name_of("Progress"));
    assert!(enabled(&w, GALLERY));
    assert!(!enabled(&w, POSITION), "nothing is selected");
    assert!(!enabled(&w, CONFIGURE));

    let steps = undo_steps(&w);
    hit(&mut w, &tick("Progress"));
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    for square in &squares {
        assert_eq!(items(&mut w, *square), ["data_bar:{Progress}"], "one item each");
    }
    assert!(!enabled(&w, CONFIGURE), "the squares have items, and nothing is selected");
    select(&mut w, &[squares[0]]);
    assert!(enabled(&w, POSITION), "for the left square selected");
    assert!(enabled(&w, CONFIGURE), "for the left square selected");
    look(&mut w, &textures, "pane-ticked");

    hit(&mut w, "pane.data_graphic_fields.close");
    assert!(w.state().element(&name_of("Progress")).is_none(), "the pane is closed");
    assert!(enabled(&w, CONFIGURE), "the field stays highlighted");
    assert!(enabled(&w, POSITION));
}

/// With typed fields in place of a linked row: unticking Name leaves one item and Configure greyed while Name is highlighted, and unticking Value leaves none, the shape and its
/// data kept.
#[test]
fn unticking_name_leaves_one_item_with_configure_greyed_and_unticking_value_leaves_none() {
    let (mut w, textures) = data_window([1400.0, 900.0]);
    let shape = with_fields(&mut w, 3.0, &[("Name", "string", "Pump"), ("Value", "number", "7")]);
    select(&mut w, &[shape]);
    hit(&mut w, FIELDS_BOX);
    hit(&mut w, &tick("Name"));
    hit(&mut w, &tick("Value"));
    assert_eq!(items(&mut w, shape), ["text:{Name}", "data_bar:{Value}"]);
    hit(&mut w, &name_of("Name"));
    assert!(enabled(&w, CONFIGURE), "Name has an item");

    hit(&mut w, &tick("Name"));
    assert_eq!(items(&mut w, shape), ["data_bar:{Value}"]);
    assert!(!enabled(&w, CONFIGURE), "greyed while Name is highlighted");
    assert!(enabled(&w, POSITION), "a field is still highlighted");
    look(&mut w, &textures, "pane-name-unticked");

    hit(&mut w, &tick("Value"));
    assert!(items(&mut w, shape).is_empty());
    let data = run(&mut w, "shapedata.list", json!({"id": shape, "page": 1}));
    assert_eq!(data["fields"].as_array().unwrap().len(), 2, "the shape and its data are kept");
    assert_eq!(w.state().selection(), [shape]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A tick for two shapes of which one shows the field holds a dash, and pressing it shows the field on both.
#[test]
fn a_dash_shows_the_field_on_the_rest_of_the_shapes_selected() {
    let (mut w, textures) = data_window([1400.0, 900.0]);
    let [a, b] = [3.0, 6.0].map(|x| with_fields(&mut w, x, &[("Progress", "number", "40")]));
    run(&mut w, "data_graphic.field", json!({"field": "Progress", "on": true, "ids": [a]}));
    select(&mut w, &[a, b]);
    hit(&mut w, FIELDS_BOX);
    look(&mut w, &textures, "pane-dash");
    hit(&mut w, &tick("Progress"));
    assert_eq!(items(&mut w, a), ["data_bar:{Progress}"]);
    assert_eq!(items(&mut w, b), ["data_bar:{Progress}"]);
    hit(&mut w, &tick("Progress"));
    assert!(items(&mut w, a).is_empty() && items(&mut w, b).is_empty(), "and a second press hides it on both");
}

/// Configure opens Edit Item on the item of the highlighted field, of the first shape selected that has one. With nothing selected it is greyed, and the
/// command refuses in words.
#[test]
fn configure_opens_edit_item_on_the_item_of_the_highlighted_field() {
    let (mut w, textures) = data_window([1400.0, 900.0]);
    let [a, b] = [3.0, 6.0].map(|x| with_fields(&mut w, x, &[("Name", "string", "Pump"), ("Value", "number", "7")]));
    for field in ["Name", "Value"] {
        run(&mut w, "data_graphic.field", json!({"field": field, "on": true, "ids": [a]}));
    }
    run(&mut w, "data_graphic.field", json!({"field": "Value", "on": true, "ids": [b]}));
    let [of_a, of_b] = [a, b].map(|shape| definition_of(&mut w, shape)["name"].clone());
    assert_ne!(of_a, of_b, "each square has a data graphic of its own");

    // The field highlighted, the shapes selected, then the data graphic and the item's number in it, counted from 1.
    let cases = [("Value", vec![a], &of_a, 2), ("Value", vec![b], &of_b, 1), ("Value", vec![a, b], &of_a, 2), ("Name", vec![a], &of_a, 1)];
    for (n, (field, selected, graphic, index)) in cases.into_iter().enumerate() {
        run(&mut w, "window.dataField", json!({"field": field}));
        select(&mut w, &selected);
        hit(&mut w, CONFIGURE);
        let open = w.state().window_state()["dataGraphicItem"].clone();
        let case = format!("{field} highlighted with {selected:?} selected");
        assert_eq!(open["title"], "Edit Item", "{case}");
        assert_eq!((&open["name"], &open["index"]), (graphic, &json!(index)), "{case}");
        assert_eq!(open["item"]["field"], json!(format!("{{{field}}}")), "{case}");
        if n == 0 {
            look(&mut w, &textures, "configure-edit-item");
        }
        run(&mut w, "window.dataGraphicItem", json!({"close": true}));
        assert!(w.state().window_state()["dataGraphicItem"].is_null(), "{case}");
    }

    // Nothing selected: greyed, though the page's shapes have items of the field.
    run(&mut w, "window.dataField", json!({"field": "Value"}));
    select(&mut w, &[]);
    assert!(!enabled(&w, CONFIGURE), "nothing is selected");
    hit(&mut w, CONFIGURE);
    assert!(w.state().window_state()["dataGraphicItem"].is_null(), "a greyed Configure opens nothing");
    let why = w.state_mut().execute("window.dataGraphicConfigure", &json!({})).unwrap_err().to_string();
    assert!(why.contains("select a shape"), "{why}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Position, Horizontal, Far Left moves only the items of the highlighted field, in one step.
#[test]
fn position_far_left_moves_only_the_highlighted_fields_items() {
    let (mut w, textures) = data_window([1400.0, 900.0]);
    let shape = with_fields(&mut w, 3.0, &[("Name", "string", "Pump"), ("Value", "number", "7")]);
    for field in ["Name", "Value"] {
        run(&mut w, "data_graphic.field", json!({"field": field, "on": true, "ids": [shape]}));
    }
    select(&mut w, &[shape]);
    run(&mut w, "window.dataField", json!({"field": "Value"}));
    let steps = undo_steps(&w);
    hit(&mut w, POSITION);
    hit(&mut w, "menu.DataGraphicPositionHorizontal");
    look(&mut w, &textures, "position-menu");
    hit(&mut w, "menu.DataGraphicPositionFarLeft");
    assert_eq!(undo_steps(&w), steps + 1);
    let definition = definition_of(&mut w, shape);
    let [name, value] = [0, 1].map(|n| definition["items"][n].clone());
    assert_eq!((name["field"].as_str(), name["use_default_position"].as_bool()), (Some("{Name}"), Some(true)), "Name stays");
    assert_eq!((value["field"].as_str(), value["horizontal"].as_u64()), (Some("{Value}"), Some(0)), "Value goes far left");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A window with a square that shows Name and Value, Value highlighted in Data Graphic Fields and the square selected, as a person has it before choosing a place.
fn position_window() -> (Window, Textures, u32) {
    let (mut w, textures) = data_window([1400.0, 900.0]);
    let shape = with_fields(&mut w, 3.0, &[("Name", "string", "Pump"), ("Value", "number", "7")]);
    for field in ["Name", "Value"] {
        run(&mut w, "data_graphic.field", json!({"field": field, "on": true, "ids": [shape]}));
    }
    run(&mut w, "window.dataField", json!({"field": "Value"}));
    select(&mut w, &[shape]);
    (w, textures, shape)
}

/// The rows (id, caption) inside the ribbon control `id`.
fn rows_of(id: &str) -> Vec<(&'static str, &'static str)> {
    let mut found: Option<Vec<(&'static str, &'static str)>> = None;
    for tab in all_tabs() {
        for group in tab.groups {
            group.walk(&mut |c| {
                if c.id == id && found.is_none() {
                    found = Some(c.items.iter().map(|row| (row.id, row.label)).collect());
                }
            });
        }
    }
    found.unwrap_or_else(|| panic!("{id} is not on the ribbon"))
}

/// The six presets of Position, in the menu's order: row id, caption, and the item's own position they write as the numbers of horizontal, vertical.
const PRESETS: [(&str, &str, u64, u64); 6] = [
    ("DataGraphicPositionAboveLeft", "Above shape, left", 2, 6),
    ("DataGraphicPositionBelowLeft", "Below shape, left", 2, 0),
    ("DataGraphicPositionTopFarRight", "Top, far right", 6, 4),
    ("DataGraphicPositionBottomFarRight", "Bottom, far right", 6, 2),
    ("DataGraphicPositionTopLeft", "Top, left", 2, 4),
    ("DataGraphicPositionTopRight", "Top, right", 4, 4),
];

/// The ids of `rows` that the window drew as menu rows, from top to bottom.
fn drawn_rows(w: &Window, rows: &[&str]) -> Vec<String> {
    let mut found: Vec<(f32, &str)> = rows.iter().filter_map(|id| w.state().element(&format!("menu.{id}")).map(|e| (e.rect.top(), *id))).collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|(_, id)| id.to_owned()).collect()
}

/// Position and Configure are greyed with nothing selected (a click on empty paper) and live with a shape selected that shows the highlighted field's item.
#[test]
fn position_and_configure_are_greyed_with_nothing_selected_and_live_with_a_shape_that_shows_the_field() {
    let (mut w, textures, shape) = position_window();
    for control in [POSITION, CONFIGURE] {
        assert!(enabled(&w, control), "{control} is live with the shape selected");
    }
    look(&mut w, &textures, "position-live");

    select(&mut w, &[]);
    for control in [POSITION, CONFIGURE] {
        assert!(!enabled(&w, control), "{control} is greyed with nothing selected");
    }
    for command in ["window.dataGraphicPosition", "window.dataGraphicConfigure"] {
        let why = w.state().command_enabled(command).unwrap_err();
        assert!(why.contains("select a shape"), "{command}: {why}");
    }
    look(&mut w, &textures, "position-greyed");
    assert_eq!(items(&mut w, shape), ["text:{Name}", "data_bar:{Value}"], "greying changes nothing");

    // The same again from a click on empty paper after a click on the shape.
    select(&mut w, &[shape]);
    assert!(enabled(&w, POSITION) && enabled(&w, CONFIGURE));
    select(&mut w, &[]);
    assert!(!enabled(&w, POSITION) && !enabled(&w, CONFIGURE));
    assert_eq!(w.state().ui_panics(), 0);
}

/// The menu's rows are the six presets, then Horizontal and Vertical, which hold seven places each. There is no Use default position row, and no row is ticked.
#[test]
fn the_position_menu_lists_six_presets_then_horizontal_and_vertical_of_seven_places() {
    let position = rows_of("DataGraphicPosition");
    let presets: Vec<(&str, &str)> = PRESETS.iter().map(|(id, caption, ..)| (*id, *caption)).collect();
    assert_eq!(position[..6], presets[..], "the six presets, in order");
    assert_eq!(
        position[6..],
        [("DataGraphicPositionHorizontal", "Horizontal"), ("DataGraphicPositionVertical", "Vertical")],
        "then the two submenus"
    );

    let horizontal: Vec<&str> = rows_of("DataGraphicPositionHorizontal").iter().map(|(_, caption)| *caption).collect();
    assert_eq!(horizontal, ["Far Left", "Left Edge", "Left", "Center", "Right", "Right Edge", "Far Right"]);
    let vertical: Vec<&str> = rows_of("DataGraphicPositionVertical").iter().map(|(_, caption)| *caption).collect();
    assert_eq!(vertical, ["Above Shape", "Top Edge", "Top", "Middle", "Bottom", "Bottom Edge", "Below Shape"]);

    for tab in all_tabs() {
        for group in tab.groups {
            group.walk(&mut |c| {
                if c.id.starts_with("DataGraphicPosition") {
                    assert!(!c.label.to_lowercase().contains("default"), "{}: no Use default position row", c.id);
                    assert_eq!(c.mark, Mark::None, "{}: no row is ticked as the current choice", c.id);
                    assert!(c.kind != Kind::Check, "{}: not a check row", c.id);
                }
            });
        }
    }
}

/// The window draws the rows in the order the control lists them: the presets above Horizontal and Vertical, then each submenu's seven places from top to bottom.
#[test]
fn the_position_menu_draws_its_rows_in_order() {
    let top: Vec<&str> = rows_of("DataGraphicPosition").iter().map(|(id, _)| *id).collect();
    for (submenu, ids) in [
        ("DataGraphicPositionHorizontal", rows_of("DataGraphicPositionHorizontal")),
        ("DataGraphicPositionVertical", rows_of("DataGraphicPositionVertical")),
    ] {
        let (mut w, textures, _) = position_window();
        hit(&mut w, POSITION);
        assert_eq!(drawn_rows(&w, &top), top, "the menu's rows");
        for preset in PRESETS {
            assert!(enabled(&w, &format!("menu.{}", preset.0)), "{} is live", preset.0);
        }
        hit(&mut w, &format!("menu.{submenu}"));
        let places: Vec<&str> = ids.iter().map(|(id, _)| *id).collect();
        assert_eq!(drawn_rows(&w, &places), places, "{submenu}'s seven places");
        look(&mut w, &textures, &format!("position-{}", submenu.trim_start_matches("DataGraphicPosition").to_lowercase()));
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// Each preset writes the item's own position, as a place of the submenus does, and clears Use default position, in one undo step that one Undo takes back. Only the items of
/// the highlighted field move.
#[test]
fn each_preset_writes_its_pair_and_clears_use_default_position_in_one_undo_step() {
    let (mut w, _, shape) = position_window();
    let before = definition_of(&mut w, shape);
    let own = |definition: &Json, n: usize| {
        let item = &definition["items"][n];
        (item["horizontal"].as_u64(), item["vertical"].as_u64(), item["use_default_position"].as_bool())
    };
    let [name_before, value_before] = [0, 1].map(|n| own(&before, n));
    assert_eq!(value_before.2, Some(true), "a new item follows the default position");

    for (id, caption, across, up) in PRESETS {
        let steps = undo_steps(&w);
        hit(&mut w, POSITION);
        hit(&mut w, &format!("menu.{id}"));
        assert_eq!(undo_steps(&w), steps + 1, "{caption}: one undo step");
        let moved = definition_of(&mut w, shape);
        assert_eq!(own(&moved, 1), (Some(across), Some(up), Some(false)), "{caption}: the pair is written and Use default position cleared");
        assert_eq!(own(&moved, 0), name_before, "{caption}: the other field's item stays");

        run(&mut w, "edit.undo", json!({}));
        assert_eq!(undo_steps(&w), steps, "{caption}: one Undo takes it back");
        assert_eq!(own(&definition_of(&mut w, shape), 1), value_before, "{caption}: back as it was");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// The commands behind the pane refuse in words, and a highlight is for a field the page has.
#[test]
fn the_window_commands_say_why_they_cannot_run() {
    let (mut w, _) = data_window([1400.0, 900.0]);
    assert!(w.state().command_enabled("window.dataGraphicPosition").unwrap_err().contains("Data Graphic Fields"));
    assert!(w.state().command_enabled("window.dataGraphicConfigure").unwrap_err().contains("Data Graphic Fields"));
    let why = w.state_mut().execute("window.dataField", &json!({"field": "Missing"})).unwrap_err().to_string();
    assert!(why.contains("no data field called"), "{why}");
    let shape = with_fields(&mut w, 3.0, &[("Progress", "number", "40")]);
    select(&mut w, &[shape]);
    run(&mut w, "window.dataField", json!({"field": "Progress"}));
    assert!(w.state().command_enabled("window.dataGraphicPosition").is_ok());
    assert!(w.state().command_enabled("window.dataGraphicConfigure").unwrap_err().contains("no shape shows Progress"));
    select(&mut w, &[]);
    for command in ["window.dataGraphicPosition", "window.dataGraphicConfigure"] {
        let why = w.state().command_enabled(command).unwrap_err();
        assert!(why.contains("select a shape"), "{command}: {why}");
    }
    run(&mut w, "window.dataField", json!({}));
    assert!(w.state().command_enabled("window.dataGraphicPosition").is_err(), "no field is highlighted");
}

/// The pane at the narrow width of a small window and of a wide one holds its rows and its words.
#[test]
fn the_pane_fits_a_narrow_window_and_a_long_field_name() {
    let long = "The date the contractor says the work on the north pump room will be finished";
    for size in [[1400.0, 900.0], [720.0, 520.0]] {
        let (mut w, textures) = data_window(size);
        with_fields(&mut w, 3.0, &[(long, "string", "x"), ("Owner", "string", "Ann")]);
        select(&mut w, &[]);
        run_command(&mut w, "window.pane", json!({"pane": "data_graphic_fields", "shown": true}));
        let pane = w.state().element("pane.data_graphic_fields").expect("the pane is drawn").rect;
        for part in [tick(long), name_of(long), tick("Owner"), name_of("Owner")] {
            let rect = w.state().element(&part).unwrap_or_else(|| panic!("{part} is drawn at {size:?}")).rect;
            assert!(pane.expand(0.5).contains_rect(rect), "{size:?}: {part} {rect:?} stays in the pane {pane:?}");
        }
        look(&mut w, &textures, &format!("pane-long-{}", size[0] as u32));
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// With a linked row: a drawing with one data set shows its node with the set's columns, a tick applies as a Shape Data field's does, one step each, and unticking
/// takes the item off and keeps the shape and its link.
#[test]
fn a_data_sets_node_lists_its_columns_and_a_tick_applies_as_a_shape_data_field_does() {
    let mut session = drawing();
    let set = parts(&mut session);
    let made = session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 5.0})).unwrap();
    let shape = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    session.execute("data.link", &json!({"set": set, "row": 1, "shapes": [shape]})).unwrap();
    let (mut w, textures) = data_window_on([1400.0, 900.0], session);
    select(&mut w, &[shape]);
    hit(&mut w, FIELDS_BOX);
    assert!(w.state().element(&node(set)).is_some(), "a node for the data set");
    assert!(w.query_all_by_label("Parts").next().is_some(), "named after it");
    assert!(w.query_all_by_label("Shape Data").next().is_none(), "the linked fields are the data set's");
    assert!(top(&w, &set_name(set, "Part")) < top(&w, &set_name(set, "Qty")), "its columns, in their order");
    look(&mut w, &textures, "pane-one-set");

    let steps = undo_steps(&w);
    hit(&mut w, &set_tick(set, "Part"));
    assert_eq!(undo_steps(&w), steps + 1);
    hit(&mut w, &set_tick(set, "Qty"));
    assert_eq!(undo_steps(&w), steps + 2);
    assert_eq!(items(&mut w, shape), ["text:{Part}", "data_bar:{Qty}"]);
    hit(&mut w, &set_name(set, "Part"));
    assert!(enabled(&w, CONFIGURE), "Part has an item");
    assert!(enabled(&w, POSITION));
    look(&mut w, &textures, "pane-one-set-ticked");

    hit(&mut w, &set_tick(set, "Part"));
    assert_eq!(undo_steps(&w), steps + 3);
    assert_eq!(items(&mut w, shape), ["data_bar:{Qty}"]);
    assert!(!enabled(&w, CONFIGURE), "greyed while Part is highlighted");
    hit(&mut w, &set_tick(set, "Qty"));
    assert_eq!(undo_steps(&w), steps + 4);
    assert!(items(&mut w, shape).is_empty());
    let rows = run(&mut w, "data.rows", json!({"set": set}));
    assert_eq!(rows["rows"][0]["shapes"][0]["shape"], json!(shape), "the link is kept");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn two_data_sets_give_two_nodes_in_the_order_of_their_tabs_with_shape_data_after_them() {
    let mut session = drawing();
    let first = parts(&mut session);
    let second = import(&mut session, "Bins", &[("Bin", ColumnType::String)], &["North"]);
    let (mut w, textures) = data_window_on([1400.0, 900.0], session);
    with_fields(&mut w, 3.0, &[("Owner", "string", "Ann")]);
    select(&mut w, &[]);
    hit(&mut w, FIELDS_BOX);
    let shape_data = "pane.data_graphic_fields.shape_data";
    assert!(top(&w, &node(first)) < top(&w, &set_name(first, "Qty")));
    assert!(top(&w, &set_name(first, "Qty")) < top(&w, &node(second)), "each node's columns are under it");
    assert!(top(&w, &set_name(second, "Bin")) < top(&w, shape_data));
    assert!(top(&w, shape_data) < top(&w, &name_of("Owner")), "typed fields stay under Shape Data");
    look(&mut w, &textures, "pane-two-sets");

    // Moving a tab changes no cell and no revision of the drawing, and moves the node all the same.
    run(&mut w, "data.view", json!({"order": [second, first]}));
    assert!(top(&w, &node(second)) < top(&w, &node(first)));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A data graphic reads a field in any letter case, so the pane ticks the box of a field one names in other capitals, and a press hides it.
#[test]
fn a_field_named_in_another_letter_case_is_ticked_as_the_same_field() {
    let (mut w, textures) = data_window([1400.0, 900.0]);
    let shape = with_fields(&mut w, 3.0, &[("Progress", "number", "40")]);
    run(&mut w, "data_graphic.define", json!({"name": "Low", "items": [{"type": "data_bar", "field": "{progress}"}]}));
    run(&mut w, "data_graphic.apply", json!({"graphic": "Low", "ids": [shape]}));
    select(&mut w, &[shape]);
    hit(&mut w, FIELDS_BOX);
    run(&mut w, "window.dataField", json!({"field": "PROGRESS"}));
    assert!(enabled(&w, CONFIGURE), "its item is found");
    look(&mut w, &textures, "pane-other-case");
    let steps = undo_steps(&w);
    hit(&mut w, &tick("Progress"));
    assert!(items(&mut w, shape).is_empty(), "the box was ticked, so a press hides the field");
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(w.state().ui_panics(), 0);
}

/// The pane at the narrow width of a small window and of a wide one holds a data set whose name and column are long.
#[test]
fn a_data_set_with_a_long_name_and_a_long_column_stays_inside_the_pane() {
    let set_title = "The inventory of every valve in the north and the south pump rooms, spring survey";
    let long = "The date the contractor says the work on the north pump room will be finished";
    for size in [[1400.0, 900.0], [720.0, 520.0]] {
        let mut session = drawing();
        let set = import(&mut session, set_title, &[(long, ColumnType::String), ("Owner", ColumnType::String)], &["x", "Ann"]);
        let (mut w, textures) = data_window_on(size, session);
        run_command(&mut w, "window.pane", json!({"pane": "data_graphic_fields", "shown": true}));
        let pane = w.state().element("pane.data_graphic_fields").expect("the pane is drawn").rect;
        for part in [node(set), set_tick(set, long), set_name(set, long), set_tick(set, "Owner"), set_name(set, "Owner")] {
            let rect = w.state().element(&part).unwrap_or_else(|| panic!("{part} is drawn at {size:?}")).rect;
            assert!(pane.expand(0.5).contains_rect(rect), "{size:?}: {part} {rect:?} stays in the pane {pane:?}");
        }
        look(&mut w, &textures, &format!("pane-long-set-{}", size[0] as u32));
        assert_eq!(w.state().ui_panics(), 0);
    }
}
