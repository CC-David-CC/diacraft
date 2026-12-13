//! Linking rows to shapes (`data.link`, `data.unlink`, `data.autolink`, `data.create_shapes`), parts C and D, as the control channel,
//! the CLI and MCP call them. The tests add their data sets to the model, as an import does; the last one imports a file.

use std::sync::Arc;

use diacraft_doc::data_sets::{
    Column, ColumnType, DataSet, DataSetParts, DataSets, Key, Link, NewDataSet, OPTION_NO_COPIED_LINKS, ReadOnly, Row, WindowState,
};
use diacraft_doc::{CellAddr, CellEdit, Owner, Resolver, SheetRef, Value, WriteOrigin};
use diacraft_engine::{Session, data_cell_number, data_cell_shown};
use serde_json::{Value as Json, json};

use crate::edit::{doc, drop_shape};
use crate::hyperlinks::edit_shape;
use crate::shapedata::{cell, define, refused, set as type_value, value_of};
use crate::{blank_session, run, snapshot};

mod donor_graphic;
mod dropped_graphic;

fn row_cells(texts: &[&str]) -> Vec<Option<Box<str>>> {
    texts.iter().map(|t| (!t.is_empty()).then(|| Box::from(*t))).collect()
}

/// A data set of the columns and rows given, each column a field called `_VisDM_<heading>`, added as an import will in one undo step; its id.
fn import(s: &mut Session, name: &str, columns: &[(&str, ColumnType)], rows: &[&[&str]]) -> u32 {
    let new = NewDataSet {
        name: name.to_owned(),
        source: None,
        columns: columns.iter().map(|(name, kind)| Column::new(*name, format!("_VisDM_{name}")).of_type(*kind)).collect(),
        rows: rows.iter().map(|r| row_cells(r)).collect(),
        key: Key::RowOrder,
        time_refreshed: None,
    };
    s.edit("Import Data", |d| Ok(Arc::make_mut(&mut d.data_sets).add(new).unwrap())).unwrap()
}

/// `ID,Name,Cost` with the rows `1,Ann,12`, `2,Bo,20` and `3,Cy,7`.
fn costs(s: &mut Session) -> u32 {
    import(
        s,
        "costs",
        &[("ID", ColumnType::Number), ("Name", ColumnType::String), ("Cost", ColumnType::Number)],
        &[&["1", "Ann", "12"], &["2", "Bo", "20"], &["3", "Cy", "7"]],
    )
}

fn rect(s: &mut Session, x: f64) -> u32 {
    drop_shape(s, "rectangle", x, 4.0)
}

fn link_row(s: &mut Session, set: u32, row: u32, shapes: &[u32]) -> Json {
    run(s, "data.link", json!({"set": set, "row": row, "shapes": shapes}))
}

/// The shapes linked to row `row` of the set, on any page, as `data.rows` lists them.
fn linked_to(s: &mut Session, set: u32, row: u32) -> Vec<u32> {
    let rows = run(s, "data.rows", json!({"set": set}));
    let rows = rows["rows"].as_array().unwrap();
    let Some(found) = rows.iter().find(|r| r["id"] == json!(row)) else { return Vec::new() };
    found["shapes"].as_array().unwrap().iter().map(|x| u32::try_from(x["shape"].as_u64().unwrap()).unwrap()).collect()
}

fn steps(s: &Session) -> usize {
    snapshot(s).undo_steps
}

fn undo_name(s: &Session) -> Option<String> {
    snapshot(s).next_undo
}

fn graphics(s: &mut Session) -> Vec<Json> {
    run(s, "data_graphic.list", json!({"page": 1}))["graphics"].as_array().unwrap().clone()
}

/// Turns the drawing's Apply after Linking Data off, as the menu's command will (`DataGraphicAfterLink` of the document sheet).
fn no_graphics(s: &mut Session) {
    s.edit("test: no graphics", |d| {
        let addr = CellAddr::direct("DataGraphicAfterLink");
        d.write_cell(&SheetRef::Document, &addr, CellEdit::Value(Value::from_text("0")), WriteOrigin::Drawing).unwrap();
        Ok(())
    })
    .unwrap();
}

fn value(s: &Session, id: u32, row: &str) -> Option<String> {
    value_of(s, id, row, "Value")
}

fn linked_flag(s: &Session, id: u32, row: &str) -> Option<String> {
    value_of(s, id, row, "DataLinked")
}

/// A number cell of shape `id` of page 1, its own or its master's.
fn number(s: &Session, id: u32, name: &str) -> f64 {
    let d = doc(s);
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
    let found = Resolver::new(d).resolve(&sheet, &CellAddr::direct(name));
    found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).unwrap()
}

/// The shapes `ids` are centred in a line that goes down and right from `first` by `step` inches each way.
fn assert_places(s: &Session, ids: &[u32], first: (f64, f64), step: f64) {
    for (n, &id) in ids.iter().enumerate() {
        let along = n as f64 * step;
        let (x, y) = (number(s, id, "PinX"), number(s, id, "PinY"));
        assert!((x - first.0 - along).abs() < 1e-9 && (first.1 - y - along).abs() < 1e-9, "shape {n} is at {x}, {y}");
    }
}

fn ids_of(answer: &Json) -> Vec<u32> {
    answer["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

// ------------------------------------------------------------------------------------------------------------ data.link

#[test]
fn a_linked_row_gives_a_shape_a_field_for_each_column() {
    // And the cells of a field linking makes.
    let mut s = blank_session();
    let set = costs(&mut s);
    let id = rect(&mut s, 2.0);
    let before = steps(&s);
    let answer = link_row(&mut s, set, 1, &[id]);
    assert_eq!(answer["linked"], json!([id]));
    assert_eq!(steps(&s), before + 1, "one step");
    assert_eq!(undo_name(&s).as_deref(), Some("Link Row to Shape"));
    for (row, label, text, kind) in [("_VisDM_ID", "ID", "1", "2"), ("_VisDM_Name", "Name", "Ann", "0"), ("_VisDM_Cost", "Cost", "12", "2")] {
        assert_eq!(value_of(&s, id, row, "Label").as_deref(), Some(label), "{row}");
        assert_eq!(value(&s, id, row).as_deref(), Some(text), "{row}");
        assert_eq!(value_of(&s, id, row, "Type").as_deref(), Some(kind), "{row}");
        assert_eq!(linked_flag(&s, id, row).as_deref(), Some("1"), "{row}");
        assert_eq!(value_of(&s, id, row, "LangID").as_deref(), Some("en-US"), "{row}");
        for name in ["Prompt", "Format", "SortKey", "Invisible", "Verify", "Calendar"] {
            assert_eq!(cell(&s, id, row, name).and_then(|c| c.0).as_deref(), Some("No Formula"), "{row} {name}");
        }
    }
    assert_eq!(linked_to(&mut s, set, 1), [id]);
    run(&mut s, "edit.undo", json!({}));
    assert!(linked_to(&mut s, set, 1).is_empty(), "the link is gone");
    assert_eq!(cell(&s, id, "_VisDM_ID", "Value"), None, "and the fields");
}

#[test]
fn a_field_labelled_as_a_column_takes_its_value_and_no_new_field_is_made() {
    // The shape that has a field labelled `Cost` named `Price`.
    let mut s = blank_session();
    let set = costs(&mut s);
    let id = rect(&mut s, 2.0);
    define(
        &mut s,
        id,
        json!([
            {"label": "Cost", "name": "Price", "type": "number", "value": "0"},
            {"label": "cost", "name": "Other", "type": "number", "value": "5"},
        ]),
    );
    link_row(&mut s, set, 1, &[id]);
    assert_eq!(value(&s, id, "Price").as_deref(), Some("12"));
    assert_eq!(linked_flag(&s, id, "Price").as_deref(), Some("1"));
    assert_eq!(value_of(&s, id, "Price", "Label").as_deref(), Some("Cost"), "its own heading");
    assert_eq!(cell(&s, id, "_VisDM_Cost", "Value"), None, "no new field for Cost");
    assert_eq!(value(&s, id, "Other").as_deref(), Some("5"), "a label in another case is another label");
    assert_eq!(value(&s, id, "_VisDM_Name").as_deref(), Some("Ann"));
}

#[test]
fn a_shape_linked_to_another_row_keeps_it_unless_the_rule_lets_it_go() {
    let mut s = blank_session();
    let set = costs(&mut s);
    let (a, b) = (rect(&mut s, 2.0), rect(&mut s, 5.0));
    link_row(&mut s, set, 1, &[a, b]);
    assert_eq!(linked_to(&mut s, set, 1), [a, b]);
    run(&mut s, "data.set", json!({"set": set, "replace_links": "never"}));
    for replace in [None, Some(true)] {
        let mut params = json!({"set": set, "row": 2, "shapes": [a]});
        if let Some(replace) = replace {
            params["replace"] = json!(replace);
        }
        let why = refused(&mut s, "data.link", params);
        assert!(why.contains("never replaces"), "{why}");
    }
    assert_eq!(linked_to(&mut s, set, 1), [a, b]);
    run(&mut s, "data.set", json!({"set": set, "replace_links": "prompt"}));
    let why = refused(&mut s, "data.link", json!({"set": set, "row": 2, "shapes": [a]}));
    assert!(why.contains("replace true"), "{why}");
    run(&mut s, "data.set", json!({"set": set, "replace_links": "always"}));
    link_row(&mut s, set, 2, &[a]);
    assert_eq!(linked_to(&mut s, set, 1), [b], "row 1 lists only B");
    assert_eq!(linked_to(&mut s, set, 2), [a]);
    assert_eq!(value(&s, a, "_VisDM_Name").as_deref(), Some("Bo"));
    run(&mut s, "data.set", json!({"set": set, "replace_links": "prompt"}));
    run(&mut s, "data.link", json!({"set": set, "row": 1, "shapes": [a], "replace": true}));
    assert_eq!(linked_to(&mut s, set, 1), [a, b]);
}

#[test]
fn linking_the_same_row_again_is_no_step_and_a_call_that_cannot_be_done_changes_nothing() {
    let mut s = blank_session();
    let set = costs(&mut s);
    let id = rect(&mut s, 2.0);
    link_row(&mut s, set, 1, &[id]);
    let before = steps(&s);
    assert_eq!(link_row(&mut s, set, 1, &[id])["changed"], json!(false));
    assert_eq!(steps(&s), before);
    for (params, words) in [
        (json!({"set": set, "row": 9, "shapes": [id]}), "no row 9"),
        (json!({"set": 7, "row": 1, "shapes": [id]}), "no data set has id 7"),
        (json!({"set": set, "row": 1, "shapes": [999]}), "no shape 999"),
        (json!({"set": set, "row": 1}), "missing `shapes`"),
        (json!({"set": set, "row": 1, "shapes": vec![1; 4097]}), "between 1 and 4096"),
    ] {
        let why = refused(&mut s, "data.link", params.clone());
        assert!(why.contains(words), "{params}: {why}");
    }
}

#[test]
fn a_shape_on_a_locked_layer_is_not_linked_or_unlinked() {
    let mut s = blank_session();
    let set = costs(&mut s);
    let id = rect(&mut s, 2.0);
    link_row(&mut s, set, 1, &[id]);
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [id], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    for (command, params) in [
        ("data.link", json!({"set": set, "row": 2, "shapes": [id], "replace": true})),
        ("data.unlink", json!({"shapes": [id]})),
        ("data.unlink", json!({"set": set, "rows": [1]})),
    ] {
        let why = refused(&mut s, command, params);
        assert!(why.contains("Frozen"), "{command}: {why}");
    }
}

#[test]
fn a_value_that_reads_as_no_value_of_its_type_is_kept_as_text_and_a_blank_is_empty() {
    let mut s = blank_session();
    let set = import(
        &mut s,
        "typed",
        &[("When", ColumnType::Date), ("Ok", ColumnType::Boolean), ("N", ColumnType::Number), ("Empty", ColumnType::String)],
        &[&["2026-03-04", "yes", "about ten", ""]],
    );
    let id = rect(&mut s, 2.0);
    link_row(&mut s, set, 1, &[id]);
    let unit = |s: &Session, row: &str| cell(s, id, row, "Value").and_then(|c| c.2);
    assert_eq!(value(&s, id, "_VisDM_When").as_deref(), Some("2026-03-04T00:00:00"));
    assert_eq!(unit(&s, "_VisDM_When").as_deref(), Some("DATE"));
    assert_eq!(value(&s, id, "_VisDM_Ok").as_deref(), Some("1"));
    assert_eq!(unit(&s, "_VisDM_Ok").as_deref(), Some("BOOL"));
    assert_eq!(value(&s, id, "_VisDM_N").as_deref(), Some("about ten"), "kept as text");
    assert_eq!(unit(&s, "_VisDM_N").as_deref(), Some("STR"));
    assert_eq!(value_of(&s, id, "_VisDM_N", "Type").as_deref(), Some("2"), "the type stays");
    assert_eq!(value(&s, id, "_VisDM_Empty").as_deref(), Some(""));
}

#[test]
fn a_second_data_set_with_the_same_headings_gets_fields_of_its_own() {
    let mut s = blank_session();
    let first = costs(&mut s);
    let second = costs(&mut s);
    no_graphics(&mut s);
    let id = rect(&mut s, 2.0);
    link_row(&mut s, first, 1, &[id]);
    link_row(&mut s, second, 2, &[id]);
    assert_eq!(value(&s, id, "_VisDM_Cost").as_deref(), Some("12"), "the first set's");
    assert_eq!(value(&s, id, "_VisDM_Cost_2").as_deref(), Some("20"), "the second's");
    let listed = run(&mut s, "data.sets", json!({}));
    let names: Vec<&str> = listed["sets"][1]["columns"].as_array().unwrap().iter().map(|c| c["field_name"].as_str().unwrap()).collect();
    assert_eq!(names, ["_VisDM_ID_2", "_VisDM_Name_2", "_VisDM_Cost_2"], "recorded in the second set's columns");
    run(&mut s, "data.unlink", json!({"shapes": [id], "set": second}));
    assert_eq!(linked_flag(&s, id, "_VisDM_Cost_2").as_deref(), Some("0"));
    assert_eq!(linked_flag(&s, id, "_VisDM_Cost").as_deref(), Some("1"), "the first set's stays linked");
}

#[test]
fn a_read_only_data_set_takes_no_new_link_and_its_links_can_be_removed() {
    // A data set a file's reader could not read in full. The model refuses the link, and the commands say so by the set's name.
    let mut s = blank_session();
    let (linked, other) = (rect(&mut s, 2.0), rect(&mut s, 5.0));
    let kept = DataSet::new(DataSetParts {
        id: 1,
        name: Arc::from("kept"),
        columns: vec![Column::new("Key", "_VisDM_Key")],
        rows: vec![Row { id: 1, values: row_cells(&["A-1"]).into_boxed_slice() }],
        next_row_id: 2,
        links: vec![Link { row: 1, page: 1, shape: linked }],
        read_only: Some(ReadOnly::Query),
        ..DataSetParts::default()
    })
    .unwrap();
    let sets = DataSets::from_parts(vec![kept], 2, WindowState::default()).unwrap();
    s.edit("test: a read-only data set", |d| {
        d.data_sets = Arc::new(sets);
        Ok(())
    })
    .unwrap();
    for (command, params) in [
        ("data.link", json!({"set": 1, "row": 1, "shapes": [other]})),
        ("data.autolink", json!({"set": 1, "rules": [{"column": "Key", "to": "text"}]})),
        ("data.create_shapes", json!({"set": 1, "rows": [1]})),
    ] {
        let why = refused(&mut s, command, params);
        assert!(why.contains("the data set \"kept\" is read only"), "{command}: {why}");
    }
    let copy = ids_of(&run(&mut s, "shape.duplicate", json!({"ids": [linked]})))[0];
    assert_eq!(linked_to(&mut s, 1, 1), [linked], "the copy {copy} is not linked");
    run(&mut s, "data.unlink", json!({"shapes": [linked]}));
    assert!(linked_to(&mut s, 1, 1).is_empty());
}

// ------------------------------------------------------------------------------------------------------------ typing

#[test]
fn a_value_typed_into_a_linked_field_takes_it_out_of_the_link() {
    // The rule.
    let mut s = blank_session();
    let set = costs(&mut s);
    let id = rect(&mut s, 2.0);
    link_row(&mut s, set, 1, &[id]);
    type_value(&mut s, id, "_VisDM_Cost", "12");
    assert_eq!(linked_flag(&s, id, "_VisDM_Cost").as_deref(), Some("1"), "the same value is nothing typed");
    let before = steps(&s);
    type_value(&mut s, id, "_VisDM_Cost", "99");
    assert_eq!(value(&s, id, "_VisDM_Cost").as_deref(), Some("99"));
    assert_eq!(linked_flag(&s, id, "_VisDM_Cost").as_deref(), Some("0"));
    assert_eq!(linked_flag(&s, id, "_VisDM_Name").as_deref(), Some("1"), "only the field typed into");
    assert_eq!(steps(&s), before + 1, "in the step of the typing");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(linked_flag(&s, id, "_VisDM_Cost").as_deref(), Some("1"));
    assert_eq!(value(&s, id, "_VisDM_Cost").as_deref(), Some("12"));
}

// ------------------------------------------------------------------------------------------------------------ data.unlink

#[test]
fn unlink_keeps_the_fields_and_their_values_and_marks_them_no_longer_linked() {
    let mut s = blank_session();
    let set = costs(&mut s);
    let (a, b, c) = (rect(&mut s, 2.0), rect(&mut s, 5.0), rect(&mut s, 8.0));
    link_row(&mut s, set, 1, &[a]);
    link_row(&mut s, set, 2, &[b]);
    link_row(&mut s, set, 3, &[c]);
    let before = steps(&s);
    let answer = run(&mut s, "data.unlink", json!({"shapes": [b]}));
    assert_eq!(answer["unlinked"], json!([{"set": set, "page": 1, "shape": b, "row": 2}]));
    assert_eq!(steps(&s), before + 1);
    assert_eq!(undo_name(&s).as_deref(), Some("Unlink"));
    assert_eq!(value(&s, b, "_VisDM_Name").as_deref(), Some("Bo"), "the value stays");
    assert_eq!(linked_flag(&s, b, "_VisDM_Name").as_deref(), Some("0"));
    assert!(linked_to(&mut s, set, 2).is_empty());
    assert_eq!(linked_to(&mut s, set, 1), [a]);
    let quiet = steps(&s);
    assert_eq!(run(&mut s, "data.unlink", json!({"shapes": [b]}))["changed"], json!(false));
    assert_eq!(steps(&s), quiet, "unlinking nothing is no step");
    run(&mut s, "data.set", json!({"set": set, "remove": true}));
    assert_eq!(linked_flag(&s, a, "_VisDM_ID").as_deref(), Some("0"));
    assert_eq!(linked_flag(&s, c, "_VisDM_ID").as_deref(), Some("0"));
    assert_eq!(value(&s, c, "_VisDM_Name").as_deref(), Some("Cy"));
}

#[test]
fn unlink_by_rows_takes_every_link_of_the_rows() {
    let mut s = blank_session();
    let set = costs(&mut s);
    let (a, b, c) = (rect(&mut s, 2.0), rect(&mut s, 5.0), rect(&mut s, 8.0));
    link_row(&mut s, set, 1, &[a, b]);
    link_row(&mut s, set, 3, &[c]);
    let answer = run(&mut s, "data.unlink", json!({"set": set, "rows": [1]}));
    assert_eq!(answer["unlinked"].as_array().unwrap().len(), 2);
    assert!(linked_to(&mut s, set, 1).is_empty());
    assert_eq!(linked_to(&mut s, set, 3), [c]);
    for (params, words) in [
        (json!({}), "give `shapes` or `rows`"),
        (json!({"rows": [1]}), "give `set`"),
        (json!({"shapes": [a], "rows": [1]}), "not both"),
        (json!({"set": set, "rows": [9]}), "no row 9"),
    ] {
        let why = refused(&mut s, "data.unlink", params.clone());
        assert!(why.contains(words), "{params}: {why}");
    }
}

// ------------------------------------------------------------------------------------------------------------ delete, copy, duplicate

#[test]
fn a_deleted_shape_loses_its_link_and_undo_brings_it_back() {
    // The other shape linked to the row keeps its link.
    let mut s = blank_session();
    let set = costs(&mut s);
    no_graphics(&mut s);
    let (a, b) = (rect(&mut s, 2.0), rect(&mut s, 5.0));
    link_row(&mut s, set, 1, &[a, b]);
    run(&mut s, "shape.delete", json!({"ids": [a]}));
    assert_eq!(linked_to(&mut s, set, 1), [b]);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(linked_to(&mut s, set, 1), [a, b]);
    run(&mut s, "edit.cut", json!({"ids": [a]}));
    assert_eq!(linked_to(&mut s, set, 1), [b]);
    let pasted = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    assert_eq!(linked_to(&mut s, set, 1), [b, pasted], "a cut shape pasted is linked again");
}

#[test]
fn a_copy_of_a_linked_shape_is_linked_to_the_same_row_unless_the_set_says_not() {
    // Paste and duplicate keep links, unless option 16 of the set.
    let mut s = blank_session();
    let set = costs(&mut s);
    no_graphics(&mut s);
    let a = rect(&mut s, 2.0);
    link_row(&mut s, set, 2, &[a]);
    let copy = ids_of(&run(&mut s, "shape.duplicate", json!({"ids": [a]})))[0];
    assert_eq!(linked_to(&mut s, set, 2), [a, copy]);
    assert_eq!(value(&s, copy, "_VisDM_Name").as_deref(), Some("Bo"));
    run(&mut s, "edit.copy", json!({"ids": [a]}));
    let pasted = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    assert_eq!(linked_to(&mut s, set, 2), [a, copy, pasted]);
    s.edit("test: no copied links", |d| {
        Arc::make_mut(&mut d.data_sets).get_mut(set).unwrap().settings_mut().options |= OPTION_NO_COPIED_LINKS;
        Ok(())
    })
    .unwrap();
    let apart = ids_of(&run(&mut s, "shape.duplicate", json!({"ids": [a]})))[0];
    assert_eq!(linked_to(&mut s, set, 2), [a, copy, pasted], "{apart} is not linked");
}

#[test]
fn a_member_of_a_group_links_and_the_link_goes_with_the_group() {
    // A member links like any shape, by its own id; an ungroup keeps it.
    let mut s = blank_session();
    let set = costs(&mut s);
    no_graphics(&mut s);
    let (a, b) = (rect(&mut s, 2.0), rect(&mut s, 5.0));
    let group = u32::try_from(run(&mut s, "shape.group", json!({"ids": [a, b]}))["id"].as_u64().unwrap()).unwrap();
    link_row(&mut s, set, 1, &[a]);
    assert_eq!(linked_to(&mut s, set, 1), [a]);
    run(&mut s, "shape.delete", json!({"ids": [group]}));
    assert!(linked_to(&mut s, set, 1).is_empty(), "the member went with its group");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "shape.ungroup", json!({"ids": [group]}));
    assert_eq!(linked_to(&mut s, set, 1), [a], "the member carried out keeps its link");
}

#[test]
fn a_copy_of_a_page_is_linked_and_a_deleted_page_takes_its_links() {
    let mut s = blank_session();
    let set = costs(&mut s);
    no_graphics(&mut s);
    let a = rect(&mut s, 2.0);
    link_row(&mut s, set, 1, &[a]);
    let copy = run(&mut s, "page.duplicate", json!({"id": 1}))["id"].as_u64().unwrap();
    let rows = run(&mut s, "data.rows", json!({"set": set}));
    assert_eq!(rows["rows"][0]["shapes"], json!([{"page": 1, "shape": a}, {"page": copy, "shape": a}]));
    run(&mut s, "page.delete", json!({"id": copy}));
    let rows = run(&mut s, "data.rows", json!({"set": set}));
    assert_eq!(rows["rows"][0]["shapes"], json!([{"page": 1, "shape": a}]));
}

#[test]
fn change_shape_keeps_the_link_under_the_new_id() {
    // Change Shape swaps the master and keeps the link.
    let mut s = blank_session();
    let set = costs(&mut s);
    no_graphics(&mut s);
    let a = rect(&mut s, 2.0);
    link_row(&mut s, set, 1, &[a]);
    run(&mut s, "shape.change", json!({"ids": [a], "master": "ellipse"}));
    let now = linked_to(&mut s, set, 1);
    assert_eq!(now.len(), 1);
    assert_ne!(now[0], a, "a new ID");
    assert_eq!(value(&s, now[0], "_VisDM_Name").as_deref(), Some("Ann"));
}

// ------------------------------------------------------------------------------------------------------------ column settings

#[test]
fn a_column_setting_reaches_the_linked_shapes() {
    let mut s = blank_session();
    let set = costs(&mut s);
    no_graphics(&mut s);
    let had = rect(&mut s, 2.0);
    define(&mut s, had, json!([{"label": "Cost", "name": "Price", "type": "number", "value": "0"}]));
    let made = rect(&mut s, 5.0);
    link_row(&mut s, set, 1, &[had, made]);
    let before = steps(&s);
    run(&mut s, "data.columns", json!({"set": set, "column": "Cost", "display_name": "Amount"}));
    assert_eq!(steps(&s), before + 1);
    assert_eq!(value_of(&s, had, "Price", "Label").as_deref(), Some("Amount"));
    assert_eq!(value_of(&s, made, "_VisDM_Cost", "Label").as_deref(), Some("Amount"));

    run(&mut s, "data.columns", json!({"set": set, "column": "Cost", "visible": false}));
    assert_eq!(cell(&s, made, "_VisDM_Cost", "Value"), None, "the field linking made goes");
    assert_eq!(value(&s, had, "Price").as_deref(), Some("12"), "one the shape had stays");
    let third = rect(&mut s, 8.0);
    link_row(&mut s, set, 2, &[third]);
    assert_eq!(cell(&s, third, "_VisDM_Cost", "Value"), None, "a hidden column makes no field");

    run(&mut s, "data.columns", json!({"set": set, "column": "Cost", "visible": true}));
    assert_eq!(value(&s, made, "_VisDM_Cost").as_deref(), Some("12"));
    assert_eq!(value(&s, third, "_VisDM_Cost").as_deref(), Some("20"));
    assert_eq!(value_of(&s, made, "_VisDM_Cost", "Label").as_deref(), Some("Amount"));
    assert_eq!(linked_flag(&s, made, "_VisDM_Cost").as_deref(), Some("1"));

    run(&mut s, "data.columns", json!({"set": set, "column": "ID", "type": "string"}));
    assert_eq!(value_of(&s, made, "_VisDM_ID", "Type").as_deref(), Some("0"));
    assert_eq!(cell(&s, made, "_VisDM_ID", "Value").and_then(|c| c.2).as_deref(), Some("STR"));
}

// ------------------------------------------------------------------------------------------------------------ data.autolink

#[test]
fn link_data_links_each_shape_whose_text_is_a_rows_value() {
    let mut s = blank_session();
    let set = import(&mut s, "keys", &[("Key", ColumnType::String)], &[&["A-1"], &["A-2"], &["A-3"]]);
    let (a, b, c) = (rect(&mut s, 2.0), rect(&mut s, 5.0), rect(&mut s, 8.0));
    for (id, text) in [(a, "A-1"), (b, "A-2"), (c, "B-9")] {
        run(&mut s, "shape.set_text", json!({"id": id, "text": text}));
    }
    let before = steps(&s);
    let rules = json!([{"column": "Key", "to": "text"}]);
    let answer = run(&mut s, "data.autolink", json!({"set": set, "rules": rules}));
    assert_eq!(answer["linked"], json!([{"shape": a, "row": 1}, {"shape": b, "row": 2}]));
    assert_eq!(answer["unmatched"], json!(1));
    assert_eq!(steps(&s), before + 1);
    assert_eq!(undo_name(&s).as_deref(), Some("Link Rows to Shapes"));
    assert!(linked_to(&mut s, set, 3).is_empty(), "C is not linked");

    run(&mut s, "data.link", json!({"set": set, "row": 3, "shapes": [a], "replace": true}));
    let quiet = steps(&s);
    let kept = run(&mut s, "data.autolink", json!({"set": set, "rules": rules, "replace": false}));
    assert_eq!(kept["kept"], json!([a]));
    assert_eq!(linked_to(&mut s, set, 3), [a], "A is still on row 3");
    assert_eq!(steps(&s), quiet, "nothing changed");
    run(&mut s, "data.autolink", json!({"set": set, "rules": rules, "replace": true}));
    assert_eq!(linked_to(&mut s, set, 1), [a]);
}

#[test]
fn link_data_says_it_changed_the_drawing_when_it_keeps_new_pairs() {
    let mut s = blank_session();
    let set = costs(&mut s);
    rect(&mut s, 2.0);
    let rules = json!([{"column": "Name", "to": "text"}]);
    let before = steps(&s);
    let first = run(&mut s, "data.autolink", json!({"set": set, "rules": rules}));
    assert_eq!((first["changed"].clone(), first["linked"].clone()), (json!(true), json!([])), "no shape matches, the pairs are kept");
    let again = run(&mut s, "data.autolink", json!({"set": set, "rules": rules}));
    assert_eq!(again["changed"], json!(false));
    assert_eq!(steps(&s), before + 1, "one step: the pairs are kept once");
}

#[test]
fn link_data_matches_the_name_and_a_field_by_label_and_takes_the_lowest_row() {
    // All pairs must match, a hidden field is skipped, two rows that match give the lowest id.
    let mut s = blank_session();
    let set =
        import(&mut s, "parts", &[("Key", ColumnType::String), ("Zone", ColumnType::Number)], &[&["Pump", "7"], &["Valve", "8"], &["Pump", "9"]]);
    no_graphics(&mut s);
    let by_name = rect(&mut s, 2.0);
    edit_shape(&mut s, by_name, |shape| shape.name = Some(Arc::from("Pump")));
    run(&mut s, "data.autolink", json!({"set": set, "rules": [{"column": "Key", "to": "name"}], "shapes": [by_name]}));
    assert_eq!(linked_to(&mut s, set, 1), [by_name]);

    let by_field = rect(&mut s, 5.0);
    define(&mut s, by_field, json!([{"label": "Zone", "name": "Z", "type": "number", "value": "8"}]));
    run(&mut s, "data.autolink", json!({"set": set, "rules": [{"column": "Zone", "to": "field", "label": "Zone"}], "shapes": [by_field]}));
    assert_eq!(linked_to(&mut s, set, 2), [by_field]);

    let hidden = rect(&mut s, 8.0);
    define(&mut s, hidden, json!([{"label": "Zone", "name": "Z", "type": "number", "value": "7", "invisible": true}]));
    let answer = run(&mut s, "data.autolink", json!({"set": set, "rules": [{"column": "Zone", "to": "field", "label": "Zone"}], "shapes": [hidden]}));
    assert_eq!((answer["linked"].clone(), answer["unmatched"].clone()), (json!([]), json!(1)));

    let both = rect(&mut s, 9.0);
    edit_shape(&mut s, both, |shape| shape.name = Some(Arc::from("Pump")));
    define(&mut s, both, json!([{"label": "Zone", "name": "Z", "type": "number", "value": "9"}]));
    let rules = json!([{"column": "Key", "to": "name"}, {"column": "Zone", "to": "field", "label": "Zone"}]);
    run(&mut s, "data.autolink", json!({"set": set, "rules": rules, "shapes": [both]}));
    assert_eq!(linked_to(&mut s, set, 3), [both]);
}

#[test]
fn link_data_refuses_rules_that_say_nothing() {
    let mut s = blank_session();
    let set = costs(&mut s);
    rect(&mut s, 2.0);
    for (rules, words) in [
        (json!([]), "1 to 8"),
        (json!([{"column": "Cost", "to": "colour"}]), "text, name or field"),
        (json!([{"column": "Cost", "to": "field"}]), "needs `label`"),
        (json!([{"column": "Total", "to": "text"}]), "no column"),
        (json!([{"column": "Cost", "to": "text", "case": true}]), "not `case`"),
    ] {
        let why = refused(&mut s, "data.autolink", json!({"set": set, "rules": rules}));
        assert!(why.contains(words), "{rules}: {why}");
    }
}

// ------------------------------------------------------------------------------------------------------------ data.create_shapes

#[test]
fn rows_dropped_on_the_page_become_linked_rectangles_each_down_and_right_of_the_one_before_as_one_step() {
    // And the name of the step as the census read them.
    let mut s = blank_session();
    let set = costs(&mut s);
    let before = steps(&s);
    let answer = run(&mut s, "data.create_shapes", json!({"set": set, "rows": [1, 2, 3], "at": {"x": 2.0, "y": 6.0}}));
    let ids = ids_of(&answer);
    assert_eq!(ids.len(), 3);
    assert_eq!(steps(&s), before + 1, "one step for all");
    assert_eq!(undo_name(&s).as_deref(), Some("Drop Many Linked Shapes"));
    for (id, row) in ids.iter().zip([1, 2, 3]) {
        assert_eq!(linked_to(&mut s, set, row), [*id]);
        assert_eq!(linked_flag(&s, *id, "_VisDM_ID").as_deref(), Some("1"));
    }
    assert_places(&s, &ids, (2.0, 6.0), 0.25);
    run(&mut s, "edit.undo", json!({}));
    for id in &ids {
        assert!(doc(&s).find_shape(Owner::Page(1), *id).is_none(), "shape {id} is gone");
    }
    assert!(linked_to(&mut s, set, 1).is_empty() && linked_to(&mut s, set, 3).is_empty());
}

#[test]
fn in_a_metric_drawing_each_dropped_shape_is_six_millimetres_down_and_right_of_the_one_before() {
    // 28 and 29 pixels, then 56 and 57, at 120 DPI. The line does not turn after eight shapes.
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let rows: Vec<[&str; 1]> = vec![["a"]; 9];
    let rows: Vec<&[&str]> = rows.iter().map(|r| &r[..]).collect();
    let set = import(&mut s, "many", &[("Key", ColumnType::String)], &rows);
    let answer = run(&mut s, "data.create_shapes", json!({"set": set, "rows": [3, 1, 2, 4, 5, 6, 7, 8, 9], "at": {"x": 1.0, "y": 7.0}}));
    let ids = ids_of(&answer);
    assert_places(&s, &ids, (1.0, 7.0), 6.0 / 25.4);
    assert_eq!(linked_to(&mut s, set, 3), [ids[0]], "in the order the rows are given");
}

#[test]
fn one_row_dropped_on_the_page_is_a_step_of_its_own_name() {
    // One row dropped read Drop On Page, several read Drop Many Linked Shapes.
    let mut s = blank_session();
    let set = costs(&mut s);
    let before = steps(&s);
    let ids = ids_of(&run(&mut s, "data.create_shapes", json!({"set": set, "rows": [2, 2], "at": {"x": 3.0, "y": 5.0}})));
    assert_eq!((ids.len(), steps(&s)), (1, before + 1));
    assert_eq!(undo_name(&s).as_deref(), Some("Drop On Page"));
    assert_places(&s, &ids, (3.0, 5.0), 0.25);
    run(&mut s, "edit.undo", json!({}));
    assert!(linked_to(&mut s, set, 2).is_empty() && doc(&s).find_shape(Owner::Page(1), ids[0]).is_none(), "one Undo empties the page");
}

#[test]
fn create_shapes_uses_the_master_named_and_refuses_what_it_cannot_do() {
    let mut s = blank_session();
    let set = costs(&mut s);
    let ids = ids_of(&run(&mut s, "data.create_shapes", json!({"set": set, "rows": [1, 1], "master": "ellipse"})));
    assert_eq!(ids.len(), 1, "a row named twice is one shape");
    assert_eq!(linked_to(&mut s, set, 1), ids);
    for (params, words) in [
        (json!({"set": set, "rows": []}), "1 to 4096"),
        (json!({"set": set, "rows": [9]}), "no row 9"),
        (json!({"set": set, "rows": [2], "master": "no such master"}), "no master"),
        (json!({"set": set, "rows": [2], "at": {"x": 1.0}}), "both x and y"),
        (json!({"set": set, "rows": [2], "page": 9}), "no page 9"),
    ] {
        let why = refused(&mut s, "data.create_shapes", params.clone());
        assert!(why.contains(words), "{params}: {why}");
    }
}

// ------------------------------------------------------------------------------------------------------------ the data graphic after a link

#[test]
fn a_linked_shape_with_no_data_graphic_gets_one_while_the_drawing_says_so() {
    // A progress bar of the first number column when the page has none, in the link's own step.
    let mut s = blank_session();
    let set = costs(&mut s);
    let (a, b, c) = (rect(&mut s, 2.0), rect(&mut s, 5.0), rect(&mut s, 8.0));
    let before = steps(&s);
    let answer = link_row(&mut s, set, 1, &[a]);
    assert_eq!(answer["graphics"], json!([a]));
    assert_eq!(steps(&s), before + 1, "one step");
    let made = graphics(&mut s);
    assert_eq!(made.len(), 1);
    assert_eq!(
        (made[0]["shape"].clone(), made[0]["design"].clone(), made[0]["field"].clone()),
        (json!(a), json!("estuary-gauge"), json!("_VisDM_ID"))
    );
    run(&mut s, "edit.undo", json!({}));
    assert!(graphics(&mut s).is_empty() && linked_to(&mut s, set, 1).is_empty(), "undo takes the link and the graphic");
    run(&mut s, "edit.redo", json!({}));

    run(&mut s, "data_graphic.apply", json!({"design": "reef-beads", "ids": [b]}));
    link_row(&mut s, set, 2, &[b, c]);
    let now = graphics(&mut s);
    assert_eq!(now.len(), 3);
    let of = |shape: u32| now.iter().find(|g| g["shape"] == json!(shape)).map(|g| g["design"].clone()).unwrap();
    assert_eq!(of(b), json!("reef-beads"), "a shape that has a graphic keeps it");
    assert_eq!(of(c), json!("reef-beads"), "the design the page used last");
}

#[test]
fn a_table_of_text_shows_text_and_a_drawing_that_says_no_gets_no_graphic() {
    let mut s = blank_session();
    let set = import(&mut s, "names", &[("Name", ColumnType::String)], &[&["Ann"], &["Bo"]]);
    let (a, b) = (rect(&mut s, 2.0), rect(&mut s, 5.0));
    link_row(&mut s, set, 1, &[a]);
    assert_eq!(graphics(&mut s)[0]["design"], json!("sail-tag"));
    no_graphics(&mut s);
    link_row(&mut s, set, 2, &[b]);
    assert_eq!(graphics(&mut s).len(), 1);
}

#[test]
fn a_shape_with_a_data_graphic_of_the_drawings_own_keeps_it_when_it_is_linked() {
    // Only a shape with no data graphic gets one. A definition's graphic is one, and a design applied over it would take it off.
    let mut s = blank_session();
    let set = costs(&mut s);
    let (a, b) = (rect(&mut s, 2.0), rect(&mut s, 5.0));
    define(&mut s, a, json!([{"label": "Cost", "type": "number", "value": "1"}]));
    run(&mut s, "data_graphic.define", json!({"name": "Gauge", "items": [{"type": "data_bar", "style": "Estuary Gauge", "field": "{Cost}"}]}));
    run(&mut s, "data_graphic.apply", json!({"graphic": "Gauge", "ids": [a]}));
    let answer = link_row(&mut s, set, 1, &[a, b]);
    assert_eq!(answer["graphics"], json!([b]), "only the shape that had none");
    let listed = run(&mut s, "data_graphic.list", json!({"page": 1}));
    // The other shape is linked to the same row, so it gets the same data graphic of the drawing, and no design takes the first one off.
    let own = listed["shapes"].as_array().unwrap();
    let named: Vec<(Json, Json)> = own.iter().map(|h| (h["shape"].clone(), h["definition"].clone())).collect();
    assert_eq!(named, [(json!(a), json!("Gauge")), (json!(b), json!("Gauge"))], "{listed}");
    assert!(listed["graphics"].as_array().unwrap().is_empty(), "{listed}");
}

// ------------------------------------------------------------------------------------------------------------ the registry

#[test]
fn the_linking_commands_are_greyed_until_the_drawing_holds_a_data_set() {
    let mut s = blank_session();
    let calls = [
        ("data.link", json!({"set": 1, "row": 1, "shapes": [1]})),
        ("data.unlink", json!({"shapes": [1]})),
        ("data.autolink", json!({"set": 1, "rules": [{"column": "A", "to": "text"}]})),
        ("data.create_shapes", json!({"set": 1, "rows": [1]})),
    ];
    for (command, params) in calls {
        let said = s.execute(command, &params).expect_err("greyed").to_string();
        assert!(said.contains("not available right now") && said.contains("no data set"), "{command}: {said}");
    }
}

#[test]
fn a_batch_may_create_shapes_from_data() {
    let mut s = blank_session();
    let set = costs(&mut s);
    let before = steps(&s);
    run(&mut s, "command.batch", json!({"commands": [{"command": "data.create_shapes", "params": {"set": set, "rows": [1, 2]}}]}));
    assert_eq!(steps(&s), before + 1);
    assert_eq!(linked_to(&mut s, set, 2).len(), 1);
}

// ------------------------------------------------------------------------------------------------------------ what a cell shows and sorts by

/// A column of `kind` with the unit and the currency given.
fn column_of(kind: ColumnType, unit: Option<&str>, currency: Option<&str>) -> Column {
    let mut column = Column::new("A", "_VisDM_A").of_type(kind);
    column.unit = unit.map(Arc::from);
    column.currency = currency.map(Arc::from);
    column
}

#[test]
fn a_data_cell_shows_by_its_columns_type_and_unit() {
    let shows = |kind, unit, currency, value: &str| data_cell_shown(&column_of(kind, unit, currency), Some(value));
    assert_eq!(shows(ColumnType::String, None, None, "Bolt"), "Bolt");
    assert_eq!(shows(ColumnType::Number, None, None, "12"), "12");
    assert_eq!(shows(ColumnType::Number, Some("CM"), None, "12"), "12 cm");
    assert_eq!(shows(ColumnType::Boolean, None, None, "yes"), "TRUE");
    assert_eq!(shows(ColumnType::Boolean, None, None, "0"), "FALSE");
    assert_eq!(shows(ColumnType::Date, None, None, "2026-03-04"), "3/4/2026");
    assert_eq!(shows(ColumnType::Currency, None, Some("EUR"), "12.5"), "12.50 EUR");
    assert_eq!(shows(ColumnType::Currency, None, Some("USD"), "1234.5"), "$1,234.50");
    // What is no value of the type shows as it is, and a blank cell as nothing.
    assert_eq!(shows(ColumnType::Number, None, None, "n/a"), "n/a");
    assert_eq!(shows(ColumnType::Date, None, None, "soon"), "soon");
    for kind in ColumnType::ALL {
        assert_eq!(data_cell_shown(&column_of(kind, None, None), None), "", "{kind:?}");
        assert_eq!(data_cell_shown(&column_of(kind, None, None), Some("")), "", "{kind:?}");
    }
}

#[test]
fn a_data_cell_has_a_number_by_its_columns_type() {
    let number = |kind, unit, value: &str| data_cell_number(&column_of(kind, unit, None), Some(value));
    assert_eq!(number(ColumnType::Number, None, "12"), Some(12.0));
    assert_eq!(number(ColumnType::Number, None, "-3.5"), Some(-3.5));
    // A length counts in one unit, whatever was typed: a centimetre is less than an inch.
    let centimetre = number(ColumnType::Number, Some("CM"), "1").unwrap();
    let inch = number(ColumnType::Number, Some("IN"), "1").unwrap();
    assert!(centimetre < inch, "{centimetre} {inch}");
    assert_eq!(number(ColumnType::Boolean, None, "false"), Some(0.0));
    assert_eq!(number(ColumnType::Boolean, None, "true"), Some(1.0));
    assert!(number(ColumnType::Date, None, "2026-03-04") < number(ColumnType::Date, None, "2026-03-05"));
    assert!(number(ColumnType::Duration, None, "36 hours") < number(ColumnType::Duration, None, "2 d"));
    assert_eq!(number(ColumnType::Currency, None, "$1,234.50"), Some(1234.5));
    // A text, a blank cell and a value that is no value of the type have none.
    assert_eq!(number(ColumnType::String, None, "12"), None);
    assert_eq!(number(ColumnType::Number, None, "n/a"), None);
    assert_eq!(number(ColumnType::Date, None, "soon"), None);
    for kind in ColumnType::ALL {
        assert_eq!(data_cell_number(&column_of(kind, None, None), None), None, "{kind:?}");
    }
}

// ------------------------------------------------------------------------------------------------------------ end to end with the import

#[test]
fn an_imported_csv_links_to_shapes_by_their_text() {
    let folder = std::env::temp_dir().join(format!("diacraft-linkdata-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("keys.csv");
    std::fs::write(&path, "Key,Cost\nA-1,12\nA-2,20\nA-3,7\n").unwrap();
    let mut s = blank_session();
    let id = rect(&mut s, 2.0);
    run(&mut s, "shape.set_text", json!({"id": id, "text": "A-2"}));
    let made = run(&mut s, "data.import", json!({"kind": "csv", "path": path.to_str().unwrap()}));
    let set = made["sets"][0]["id"].as_u64().unwrap();
    let answer = run(&mut s, "data.autolink", json!({"set": set, "rules": [{"column": "Key", "to": "text"}]}));
    assert_eq!(answer["linked"], json!([{"shape": id, "row": 2}]));
    assert_eq!(value(&s, id, "_VisDM_Cost").as_deref(), Some("20"));
    std::fs::remove_dir_all(&folder).unwrap();
}

// ----: a column's unit and currency reach the linked fields ----------------------------------------------

#[test]
fn a_new_unit_or_currency_of_a_column_rewrites_the_linked_values() {
    let mut s = blank_session();
    let set = import(&mut s, "beams", &[("Length", ColumnType::Number), ("Price", ColumnType::Currency)], &[&["12", "5"]]);
    let id = rect(&mut s, 2.0);
    link_row(&mut s, set, 1, &[id]);
    let shown = |s: &mut Session, label: &str| -> String {
        let listed = run(s, "shapedata.list", json!({"id": id}));
        let field = listed["fields"].as_array().unwrap().iter().find(|f| f["label"] == json!(label)).unwrap().clone();
        field["shown"].as_str().unwrap().to_owned()
    };
    assert_eq!(shown(&mut s, "Length"), "12");
    let before = steps(&s);
    run(&mut s, "data.columns", json!({"set": set, "column": "Length", "unit": "CM"}));
    assert_eq!(shown(&mut s, "Length"), "12 cm");
    run(&mut s, "data.columns", json!({"set": set, "column": "Price", "currency": "EUR"}));
    assert!(shown(&mut s, "Price").ends_with("EUR"), "{}", shown(&mut s, "Price"));
    assert_eq!(steps(&s), before + 2);
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shown(&mut s, "Length"), "12");
}

#[test]
fn the_command_of_the_menu_item_turns_the_graphic_after_a_link_off_and_on() {
    // `data_graphic.after_link` is the setting `no_graphics` writes by hand.
    let mut s = blank_session();
    let set = costs(&mut s);
    let (a, b, c) = (rect(&mut s, 2.0), rect(&mut s, 5.0), rect(&mut s, 8.0));
    run(&mut s, "data_graphic.after_link", json!({"on": false}));
    let answer = link_row(&mut s, set, 1, &[a]);
    assert!(answer["graphics"].as_array().is_none_or(Vec::is_empty), "the drawing says no: {answer}");
    assert!(graphics(&mut s).is_empty());
    run(&mut s, "data_graphic.after_link", json!({"on": true}));
    let answer = link_row(&mut s, set, 2, &[b]);
    assert_eq!(answer["graphics"], json!([b]), "and now it says yes");
    run(&mut s, "data_graphic.after_link", json!({}));
    link_row(&mut s, set, 3, &[c]);
    assert_eq!(graphics(&mut s).len(), 1, "switched off again, the third shape has none");
}
