//! Each data set of the drawing is a node of Data Graphic Fields, and a
//! field is named in any letter case, as a data graphic reads it.

use std::sync::Arc;

use diacraft_doc::data_sets::{Column, ColumnType, Key, NewDataSet, OPTION_NOT_IN_WINDOW};
use diacraft_doc::{CellAddr, CellEdit, SheetRef, Value, WriteOrigin};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::edit::drop_shape;
use crate::{blank_session, run, snapshot};

fn undo_steps(s: &Session) -> usize {
    snapshot(s).undo_steps
}

/// A drawing whose links give no shape a data graphic of their own, so that what a tick does is all there is.
fn quiet_session() -> Session {
    let mut s = blank_session();
    s.edit("test: no graphics", |d| {
        let addr = CellAddr::direct("DataGraphicAfterLink");
        d.write_cell(&SheetRef::Document, &addr, CellEdit::Value(Value::from_text("0")), WriteOrigin::Drawing).unwrap();
        Ok(())
    })
    .unwrap();
    s
}

/// A data set of the columns given, each linked to shapes by the field `_VisDM_<heading>`, with one row of the values given, added as an import does; its id.
fn import(s: &mut Session, name: &str, columns: &[(&str, ColumnType)], row: &[&str]) -> u32 {
    let new = NewDataSet {
        name: name.to_owned(),
        source: None,
        columns: columns.iter().map(|(n, kind)| Column::new(*n, format!("_VisDM_{n}")).of_type(*kind)).collect(),
        rows: vec![row.iter().map(|t| Some(Box::from(*t))).collect()],
        key: Key::RowOrder,
        time_refreshed: None,
    };
    s.edit("Import Data", |d| Ok(Arc::make_mut(&mut d.data_sets).add(new).unwrap())).unwrap()
}

/// `Parts`: the text column Part and the number column Qty.
fn parts(s: &mut Session) -> u32 {
    import(s, "Parts", &[("Part", ColumnType::String), ("Qty", ColumnType::Number)], &["Bolt", "12"])
}

fn bins(s: &mut Session) -> u32 {
    import(s, "Bins", &[("Bin", ColumnType::String)], &["North"])
}

fn rect(s: &mut Session, x: f64) -> u32 {
    drop_shape(s, "rectangle", x, 4.0)
}

/// A rectangle at `x` with one typed field.
fn typed(s: &mut Session, x: f64, label: &str, kind: &str, value: &str) -> u32 {
    let id = rect(s, x);
    run(s, "shapedata.define", json!({"id": id, "fields": [{"label": label, "name": label, "type": kind, "value": value}]}));
    id
}

fn link(s: &mut Session, set: u32, shapes: &[u32]) {
    run(s, "data.link", json!({"set": set, "row": 1, "shapes": shapes}));
}

fn nodes(s: &mut Session) -> Vec<Json> {
    run(s, "data_graphic.fields", json!({}))["nodes"].as_array().unwrap().clone()
}

fn titles(s: &mut Session) -> Vec<String> {
    nodes(s).iter().map(|n| n["title"].as_str().unwrap().to_owned()).collect()
}

/// The names of the fields of the node titled `title`.
fn names(s: &mut Session, title: &str) -> Vec<String> {
    let found = nodes(s).into_iter().find(|n| n["title"] == title).unwrap_or_else(|| panic!("there is a node {title}"));
    found["fields"].as_array().unwrap().iter().map(|f| f["field"].as_str().unwrap().to_owned()).collect()
}

/// The first field called `name` of any node, asked about the shapes `ids` or, with none, about those that hold it.
fn field(s: &mut Session, name: &str, ids: &[u32]) -> Json {
    let params = if ids.is_empty() { json!({}) } else { json!({"ids": ids}) };
    let answer = run(s, "data_graphic.fields", params);
    let all = answer["nodes"].as_array().unwrap().iter().flat_map(|n| n["fields"].as_array().unwrap().clone());
    all.into_iter().find(|f| f["field"] == name).unwrap_or_else(|| panic!("{name} is listed"))
}

/// The items of the data graphic of `shape`, as `type:field`.
fn items(s: &mut Session, shape: u32) -> Vec<String> {
    let listed = run(s, "data_graphic.list", json!({"page": 1}));
    let host = listed["shapes"].as_array().unwrap().iter().find(|h| h["shape"] == shape);
    host.map_or_else(Vec::new, |h| {
        h["items"].as_array().unwrap().iter().map(|i| format!("{}:{}", i["type"].as_str().unwrap(), i["field"].as_str().unwrap())).collect()
    })
}

fn tick(s: &mut Session, name: &str, on: bool, ids: &[u32]) -> Json {
    let mut params = json!({"field": name, "on": on});
    if !ids.is_empty() {
        params["ids"] = json!(ids);
    }
    run(s, "data_graphic.field", params)
}

#[test]
fn a_drawing_with_one_data_set_answers_a_node_with_its_columns() {
    let mut s = quiet_session();
    let set = parts(&mut s);
    let shape = rect(&mut s, 2.0);
    link(&mut s, set, &[shape]);
    let steps = undo_steps(&s);
    assert_eq!(
        nodes(&mut s),
        [json!({"kind": "data_set", "set": set, "title": "Parts", "fields": [
            {"field": "Part", "number": false, "shapes": 1, "on": "none", "item": null},
            {"field": "Qty", "number": true, "shapes": 1, "on": "none", "item": null},
        ]})],
        "the linked fields are the data set's, so there is no Shape Data node"
    );
    assert_eq!(undo_steps(&s), steps, "a query makes no step");
}

#[test]
fn two_data_sets_give_two_nodes_in_the_order_of_the_tabs_and_shape_data_comes_after_them() {
    let mut s = quiet_session();
    let first = parts(&mut s);
    let second = bins(&mut s);
    let linked = rect(&mut s, 2.0);
    link(&mut s, first, &[linked]);
    typed(&mut s, 5.0, "Owner", "string", "Ann");
    assert_eq!(titles(&mut s), ["Parts", "Bins", "Shape Data"]);
    assert_eq!(names(&mut s, "Parts"), ["Part", "Qty"]);
    assert_eq!(names(&mut s, "Bins"), ["Bin"], "a data set with no linked shape is listed");
    assert_eq!(names(&mut s, "Shape Data"), ["Owner"], "only what no data set names");
    // The tabs of the External Data window give the order.
    run(&mut s, "data.view", json!({"order": [second, first]}));
    assert_eq!(titles(&mut s), ["Bins", "Parts", "Shape Data"]);
}

#[test]
fn a_tick_on_a_column_applies_as_a_shape_data_field_does_in_one_undo_step_each() {
    let mut s = quiet_session();
    let set = parts(&mut s);
    let [a, b] = [2.0, 5.0].map(|x| rect(&mut s, x));
    link(&mut s, set, &[a, b]);
    let steps = undo_steps(&s);
    let answer = tick(&mut s, "Qty", true, &[]);
    assert_eq!((answer["changed"].clone(), answer["shapes"].clone()), (json!(true), json!([a, b])));
    assert_eq!(undo_steps(&s), steps + 1);
    for shape in [a, b] {
        assert_eq!(items(&mut s, shape), ["data_bar:{Qty}"], "a number column gets a data bar");
    }
    let qty = field(&mut s, "Qty", &[]);
    assert_eq!((qty["on"].clone(), qty["item"]["shape"].clone(), qty["item"]["index"].clone()), (json!("all"), json!(a), json!(1)));
    tick(&mut s, "Part", true, &[a]);
    assert_eq!(items(&mut s, a), ["data_bar:{Qty}", "text:{Part}"]);
    assert_eq!(undo_steps(&s), steps + 2);
    tick(&mut s, "Qty", false, &[]);
    assert_eq!(undo_steps(&s), steps + 3);
    assert_eq!(items(&mut s, a), ["text:{Part}"]);
    assert!(items(&mut s, b).is_empty());
}

#[test]
fn a_column_no_shape_holds_takes_its_type_from_the_data_set() {
    let mut s = quiet_session();
    parts(&mut s);
    let shape = rect(&mut s, 2.0);
    assert_eq!(field(&mut s, "Qty", &[]), json!({"field": "Qty", "number": true, "shapes": 0, "on": "none", "item": null}));
    assert_eq!(field(&mut s, "Part", &[])["number"], json!(false));
    let steps = undo_steps(&s);
    let why = s.execute("data_graphic.field", &json!({"field": "Qty", "on": true})).expect_err("no shape holds it").to_string();
    assert!(why.contains("no shape of the page has a field called"), "{why}");
    assert_eq!(undo_steps(&s), steps);
    // A shape that is named takes an item, of the kind the column's type asks for.
    tick(&mut s, "Qty", true, &[shape]);
    assert_eq!(items(&mut s, shape), ["data_bar:{Qty}"]);
    assert_eq!(field(&mut s, "Qty", &[shape])["on"], json!("all"));
}

#[test]
fn a_hidden_column_is_not_listed_and_a_typed_field_of_its_name_is_listed_under_shape_data() {
    let mut s = quiet_session();
    let set = parts(&mut s);
    typed(&mut s, 2.0, "Qty", "number", "4");
    assert_eq!(titles(&mut s), ["Parts"]);
    run(&mut s, "data.columns", json!({"set": set, "column": "Part", "visible": false}));
    assert_eq!(names(&mut s, "Parts"), ["Qty"]);
    run(&mut s, "data.columns", json!({"set": set, "column": "Qty", "visible": false}));
    assert_eq!(titles(&mut s), ["Parts", "Shape Data"]);
    assert!(names(&mut s, "Parts").is_empty());
    assert_eq!(names(&mut s, "Shape Data"), ["Qty"], "the shape still holds it");
}

#[test]
fn a_column_is_listed_by_the_name_it_shows_and_a_data_set_kept_out_of_the_window_has_no_node() {
    let mut s = quiet_session();
    let set = parts(&mut s);
    run(&mut s, "data.columns", json!({"set": set, "column": "Qty", "display_name": "Count"}));
    run(&mut s, "data.columns", json!({"set": set, "column": "Qty", "order": 0}));
    assert_eq!(names(&mut s, "Parts"), ["Count", "Part"], "by display name, in display order");
    s.edit("test: not in the window", |d| {
        Arc::make_mut(&mut d.data_sets).get_mut(set).unwrap().settings_mut().options = OPTION_NOT_IN_WINDOW;
        Ok(())
    })
    .unwrap();
    assert!(nodes(&mut s).is_empty());
}

#[test]
fn a_field_named_in_another_letter_case_is_the_same_field() {
    let mut s = quiet_session();
    let shape = typed(&mut s, 2.0, "Progress", "number", "40");
    // A data graphic reads a field in any letter case, so the pane says the shape shows it.
    run(&mut s, "data_graphic.define", json!({"name": "Low", "items": [{"type": "data_bar", "field": "{progress}"}]}));
    run(&mut s, "data_graphic.apply", json!({"graphic": "Low", "ids": [shape]}));
    assert_eq!(
        field(&mut s, "Progress", &[]),
        json!({"field": "Progress", "number": true, "shapes": 1, "on": "all", "item": {"shape": shape, "name": "Low", "index": 1}})
    );
    let steps = undo_steps(&s);
    assert_eq!(tick(&mut s, "PROGRESS", true, &[shape])["changed"], json!(false), "it shows already");
    assert_eq!(undo_steps(&s), steps);
    let moved = run(&mut s, "data_graphic.position", json!({"field": "Progress", "horizontal": "far_left"}));
    assert_eq!(moved["shapes"], json!([shape]));
    assert_eq!(undo_steps(&s), steps + 1);
    assert_eq!(tick(&mut s, "Progress", false, &[])["shapes"], json!([shape]));
    assert!(items(&mut s, shape).is_empty());
    assert_eq!(undo_steps(&s), steps + 2);
}

#[test]
fn two_spellings_of_one_name_are_one_field_and_a_column_takes_a_typed_field_of_its_name() {
    let mut s = quiet_session();
    let [a, b] = [(2.0, "Cost"), (5.0, "cost")].map(|(x, label)| typed(&mut s, x, label, "number", "1"));
    assert_eq!(names(&mut s, "Shape Data"), ["Cost"], "one field, spelt as it is met first");
    assert_eq!(field(&mut s, "Cost", &[])["shapes"], json!(2));
    assert_eq!(tick(&mut s, "COST", true, &[])["shapes"], json!([a, b]));
    assert_eq!(items(&mut s, a).len(), 1);
    assert_eq!(items(&mut s, b).len(), 1);
    // A data set whose column is spelt another way names them.
    import(&mut s, "Prices", &[("COST", ColumnType::Currency)], &["3"]);
    assert_eq!(titles(&mut s), ["Prices"]);
    assert_eq!(field(&mut s, "COST", &[])["shapes"], json!(2));
    assert_eq!(field(&mut s, "COST", &[])["on"], json!("all"));
}
