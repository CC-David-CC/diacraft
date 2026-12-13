//! The data sets of a drawing and the commands that need no file (`data.sets`, `data.rows`, `data.set`, `data.columns`, `data.view`), part A, as
//! the control channel, the CLI and MCP call them. Nothing makes a data set from a file yet, so the tests add them to the model, as an import will.

use std::sync::Arc;

use diacraft_doc::data_sets::{Column, ColumnType, Key, MAX_DATA_SETS, NewDataSet, Source, SourceKind};
use diacraft_doc::{CellAddr, CellEdit, RawAttrs, RowKey, SheetRef, Value, WriteOrigin};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::edit::doc;
use crate::shapedata::{define, refused, shape, value_of};
use crate::{blank_session, run, snapshot};

fn cells(texts: &[&str]) -> Vec<Option<Box<str>>> {
    texts.iter().map(|t| (!t.is_empty()).then(|| Box::from(*t))).collect()
}

fn column(name: &str, kind: ColumnType) -> Column {
    Column::new(name, format!("_VisDM_{name}")).of_type(kind)
}

/// `ID,Name,Cost` with rows `1,Ann,12` and `2,Bo,20`, keyed by `ID` and read from `costs.csv`: what imports.
fn costs(name: &str) -> NewDataSet {
    NewDataSet {
        name: name.to_owned(),
        source: Some(Source {
            kind: SourceKind::Csv,
            path: Arc::from("/tables/costs.csv"),
            selection: None,
            named_range: false,
            headers: true,
            delimiter: Some(','),
            encoding: Some(Arc::from("utf-8")),
            columns_kept: None,
            rows_left_out: Vec::new(),
        }),
        columns: vec![column("ID", ColumnType::Number), column("Name", ColumnType::String), column("Cost", ColumnType::Number)],
        rows: vec![cells(&["1", "Ann", "12"]), cells(&["2", "Bo", "20"])],
        key: Key::Columns(vec![Arc::from("ID")]),
        time_refreshed: Some(Arc::from("2026-12-10T09:00:00")),
    }
}

/// Adds a data set to the drawing as an import will, in one undo step, and gives its id.
fn import(s: &mut Session, new: NewDataSet) -> u32 {
    s.edit("Import Data", |d| Ok(Arc::make_mut(&mut d.data_sets).add(new).unwrap())).unwrap()
}

fn sets(s: &mut Session) -> Vec<Json> {
    run(s, "data.sets", json!({}))["sets"].as_array().unwrap().clone()
}

fn names(s: &mut Session) -> Vec<(u64, String)> {
    sets(s).iter().map(|x| (x["id"].as_u64().unwrap(), x["name"].as_str().unwrap().to_owned())).collect()
}

fn undo_steps(s: &Session) -> usize {
    snapshot(s).undo_steps
}

/// Links the row to the shape in the model, as linking will.
fn link(s: &mut Session, set: u32, row: u32, shape: u32) {
    s.edit("Link Row to Shape", |d| {
        Arc::make_mut(&mut d.data_sets).get_mut(set).unwrap().link(row, 1, shape).unwrap();
        Ok(())
    })
    .unwrap();
}

/// Marks a field of the shape as one a refresh updates, as linking will.
fn mark_linked(s: &mut Session, shape: u32, row: &str) {
    s.edit("Link Row to Shape", |d| {
        let at = d.find_shape(diacraft_doc::Owner::Page(1), shape).unwrap();
        let addr = CellAddr::in_row("Property", None, RowKey::name(row), "DataLinked");
        d.write_cell(&SheetRef::Shape(at), &addr, CellEdit::Value(Value::from_text("1")), WriteOrigin::Drawing).unwrap();
        Ok(())
    })
    .unwrap();
}

#[test]
fn a_data_set_id_is_never_given_again_after_remove() {
    let mut s = blank_session();
    assert_eq!(import(&mut s, costs("costs")), 1);
    assert_eq!(import(&mut s, costs("costs")), 2);
    assert_eq!(names(&mut s), [(1, "costs".to_owned()), (2, "costs (2)".to_owned())]);
    run(&mut s, "data.set", json!({"set": 2, "remove": true}));
    assert_eq!(import(&mut s, costs("costs")), 3, "the removed set's id is not given again");
    assert_eq!(names(&mut s), [(1, "costs".to_owned()), (3, "costs (2)".to_owned())], "its name is free again");
}

#[test]
fn a_row_id_is_never_given_again() {
    // The ids: three rows, the third taken out, one added, it taken out and another added.
    let mut s = blank_session();
    let mut new = costs("costs");
    new.rows.push(cells(&["3", "Cy", "7"]));
    let set = import(&mut s, new);
    let change = |s: &mut Session, remove: u32, add: &[&str]| -> u32 {
        s.edit("Refresh Data", |d| {
            let data = Arc::make_mut(&mut d.data_sets).get_mut(set).unwrap();
            data.remove_row(remove).unwrap();
            Ok(data.add_row(cells(add)).unwrap())
        })
        .unwrap()
    };
    assert_eq!(change(&mut s, 3, &["5", "Di", "5"]), 4);
    assert_eq!(change(&mut s, 4, &["6", "Ed", "9"]), 5);
    let answer = run(&mut s, "data.rows", json!({"set": set}));
    let ids: Vec<u64> = answer["rows"].as_array().unwrap().iter().map(|r| r["id"].as_u64().unwrap()).collect();
    assert_eq!(ids, [1, 2, 5]);
}

#[test]
fn a_column_takes_no_name_another_column_has() {
    let mut s = blank_session();
    let set = import(&mut s, costs("costs"));
    let why = refused(&mut s, "data.columns", json!({"set": set, "column": "Cost", "display_name": "name"}));
    assert!(why.contains("another column"), "{why}");
    let steps = undo_steps(&s);
    let answer = run(&mut s, "data.columns", json!({"set": set, "column": "Cost", "display_name": "Price"}));
    assert_eq!(answer["changed"], json!(true));
    assert_eq!(answer["sets"][0]["columns"][2]["display_name"], json!("Price"));
    assert_eq!(answer["sets"][0]["columns"][2]["identity"], json!("Cost"), "the identity stays");
    assert_eq!(undo_steps(&s), steps + 1);
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Column Settings"));
    // Its own name in another case is no clash, and Reset Name gives the identity back.
    run(&mut s, "data.columns", json!({"set": set, "column": "Cost", "display_name": "PRICE"}));
    let reset = run(&mut s, "data.columns", json!({"set": set, "column": "Cost", "reset_name": true}));
    assert_eq!(reset["sets"][0]["columns"][2]["display_name"], json!("Cost"));
}

#[test]
fn a_column_setting_is_one_undo_step_and_the_same_setting_none() {
    let mut s = blank_session();
    let set = import(&mut s, costs("costs"));
    let shown = |s: &mut Session| -> Vec<String> {
        sets(s)[0]["columns"].as_array().unwrap().iter().map(|c| c["identity"].as_str().unwrap().to_owned()).collect()
    };
    for change in [json!({"visible": false}), json!({"width": 52}), json!({"order": 0}), json!({"type": "currency"})] {
        let mut params = change.clone();
        params["set"] = json!(set);
        params["column"] = json!("Cost");
        let steps = undo_steps(&s);
        assert_eq!(run(&mut s, "data.columns", params.clone())["changed"], json!(true), "{change}");
        assert_eq!(undo_steps(&s), steps + 1, "{change}");
        assert_eq!(run(&mut s, "data.columns", params)["changed"], json!(false), "{change} again");
        assert_eq!(undo_steps(&s), steps + 1, "{change} again");
    }
    assert_eq!(shown(&mut s), ["Cost", "ID", "Name"]);
    let cost = sets(&mut s)[0]["columns"][0].clone();
    assert_eq!((cost["visible"].clone(), cost["width"].clone(), cost["type"].clone()), (json!(false), json!(52), json!("currency")));
    // The values of a row follow the order of the columns in the window.
    let rows = run(&mut s, "data.rows", json!({"set": set}));
    assert_eq!(rows["columns"], json!(["Cost", "ID", "Name"]));
    assert_eq!(rows["rows"][0]["values"], json!(["12", "1", "Ann"]));
    for _ in 0..4 {
        run(&mut s, "edit.undo", json!({}));
    }
    assert_eq!(shown(&mut s), ["ID", "Name", "Cost"]);
}

#[test]
fn data_columns_refuses_what_it_cannot_do() {
    let mut s = blank_session();
    let set = import(&mut s, costs("costs"));
    for (params, words) in [
        (json!({"set": set, "column": "Cost"}), "give at least one of"),
        (json!({"set": set, "column": "Cost", "display_name": "Price", "reset_name": true}), "not both"),
        // Column Settings' range.
        (json!({"set": set, "column": "Cost", "width": 5}), "from 16 to 2000"),
        (json!({"set": set, "column": "Cost", "width": 2001, "visible": false}), "from 16 to 2000"),
        (json!({"set": set, "column": "Cost", "order": 3}), "from 0 to 2"),
        (json!({"set": set, "column": "Cost", "type": "money"}), "`type` must be"),
        (json!({"set": set, "column": "Cost", "display_name": " "}), "must not be empty"),
        (json!({"set": set, "column": "Total", "visible": false}), "no column called \"Total\""),
        (json!({"set": 9, "column": "Cost", "visible": false}), "no data set has id 9"),
    ] {
        let why = refused(&mut s, "data.columns", params.clone());
        assert!(why.contains(words), "{params}: {why}");
    }
}

#[test]
fn the_changes_of_one_call_are_one_undo_step() {
    let mut s = blank_session();
    let set = import(&mut s, costs("costs"));
    let steps = undo_steps(&s);
    let answer = run(&mut s, "data.columns", json!({"set": set, "column": "Cost", "display_name": "Price", "visible": false, "width": 80}));
    let cost = &answer["sets"][0]["columns"][2];
    assert_eq!((cost["display_name"].clone(), cost["visible"].clone(), cost["width"].clone()), (json!("Price"), json!(false), json!(80)));
    assert_eq!(undo_steps(&s), steps + 1);
    run(&mut s, "edit.undo", json!({}));
    let cost = sets(&mut s)[0]["columns"][2].clone();
    assert_eq!((cost["display_name"].clone(), cost["visible"].clone(), cost["width"].clone()), (json!("Cost"), json!(true), json!(100)));
}

#[test]
fn a_data_set_is_renamed_to_a_name_no_other_has() {
    // Names are unique, ignoring case.
    let mut s = blank_session();
    let first = import(&mut s, costs("costs"));
    let second = import(&mut s, costs("budget"));
    let why = refused(&mut s, "data.set", json!({"set": second, "rename": "COSTS"}));
    assert!(why.contains("another data set"), "{why}");
    let answer = run(&mut s, "data.set", json!({"set": first, "rename": "Costs"}));
    assert_eq!(answer["sets"][0]["name"], json!("Costs"), "its own name in another case");
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Rename Data Set"));
    let steps = undo_steps(&s);
    assert_eq!(run(&mut s, "data.set", json!({"set": first, "rename": "Costs"}))["changed"], json!(false));
    assert_eq!(undo_steps(&s), steps);
    let why = refused(&mut s, "data.set", json!({"set": first, "rename": "x", "remove": true}));
    assert!(why.contains("give one of"), "{why}");
    let why = refused(&mut s, "data.set", json!({"set": first}));
    assert!(why.contains("give one of"), "{why}");
}

#[test]
fn the_link_replace_rule_is_prompt_until_it_is_set() {
    let mut s = blank_session();
    let set = import(&mut s, costs("costs"));
    assert_eq!(
        sets(&mut s)[0]["settings"],
        json!({"interval": 0, "overwrite": false, "no_conflict_window": false, "replace_links": "prompt", "options": 0})
    );
    let answer = run(&mut s, "data.set", json!({"set": set, "replace_links": "never"}));
    assert_eq!(answer["sets"][0]["settings"]["replace_links"], json!("never"));
    // The name the census read after a change of the rule.
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Data Properties"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(sets(&mut s)[0]["settings"]["replace_links"], json!("prompt"));
    let why = refused(&mut s, "data.set", json!({"set": set, "replace_links": "sometimes"}));
    assert!(why.contains("never, always or prompt"), "{why}");
}

#[test]
fn remove_keeps_the_linked_fields_with_data_linked_0_and_one_undo_brings_them_back() {
    let mut s = blank_session();
    let id = shape(&mut s);
    define(
        &mut s,
        id,
        json!([
            {"label": "ID", "name": "_VisDM_ID", "type": "number", "value": "2"},
            {"label": "Cost", "name": "Price", "type": "number", "value": "20"},
            {"label": "Note", "name": "Note", "type": "string", "value": "typed"},
        ]),
    );
    let set = import(&mut s, costs("costs"));
    link(&mut s, set, 2, id);
    // The fields linking would write: its own, and one the shape had whose label is a heading. `Note` is no field of the set.
    for row in ["_VisDM_ID", "Price", "Note"] {
        mark_linked(&mut s, id, row);
    }
    let rows = run(&mut s, "data.rows", json!({"set": set}));
    assert_eq!(rows["rows"][1]["shapes"], json!([{"page": 1, "shape": id}]));
    assert_eq!(sets(&mut s)[0]["linked_rows"], json!(1));
    let steps = undo_steps(&s);
    let answer = run(&mut s, "data.set", json!({"set": set, "remove": true}));
    assert_eq!((answer["removed"].clone(), answer["sets"][0]["name"].clone()), (json!(set), json!("costs")));
    assert_eq!(undo_steps(&s), steps + 1, "one step");
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Remove Data Set"));
    assert!(sets(&mut s).is_empty());
    assert_eq!(value_of(&s, id, "_VisDM_ID", "DataLinked").as_deref(), Some("0"));
    assert_eq!(value_of(&s, id, "Price", "DataLinked").as_deref(), Some("0"));
    assert_eq!(value_of(&s, id, "Note", "DataLinked").as_deref(), Some("1"), "not the set's field");
    assert_eq!(value_of(&s, id, "_VisDM_ID", "Value").as_deref(), Some("2"), "the value stays");
    assert_eq!(value_of(&s, id, "Price", "Value").as_deref(), Some("20"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(sets(&mut s)[0]["linked_rows"], json!(1), "the set and its link are back");
    assert_eq!(value_of(&s, id, "_VisDM_ID", "DataLinked").as_deref(), Some("1"));
    assert_eq!(value_of(&s, id, "Price", "DataLinked").as_deref(), Some("1"));
}

#[test]
fn the_window_state_changes_without_an_undo_step_and_undo_leaves_it() {
    let mut s = blank_session();
    let first = import(&mut s, costs("costs"));
    let second = import(&mut s, costs("budget"));
    run(&mut s, "data.set", json!({"set": first, "rename": "Costs"}));
    let steps = undo_steps(&s);
    let answer =
        run(&mut s, "data.view", json!({"order": [second, first], "active": second, "sort": {"set": first, "column": "Cost", "ascending": false}}));
    assert_eq!(answer["changed"], json!(true));
    assert_eq!(undo_steps(&s), steps, "no undo step");
    let sorted = json!({"set": first, "column": "Cost", "ascending": false});
    assert_eq!(
        (answer["order"].clone(), answer["active"].clone(), answer["sorts"].clone()),
        (json!([second, first]), json!(second), json!([sorted]))
    );
    assert_eq!(run(&mut s, "data.view", json!({"active": second}))["changed"], json!(false));
    // Undo takes the rename back and leaves the window as it is.
    run(&mut s, "edit.undo", json!({}));
    let listed = run(&mut s, "data.sets", json!({}));
    assert_eq!(listed["sets"][0]["name"], json!("costs"));
    assert_eq!((listed["order"].clone(), listed["active"].clone()), (json!([second, first]), json!(second)));
    assert_eq!(listed["sets"][0]["sort"], sorted);
    // The original order takes the sort out.
    let cleared = run(&mut s, "data.view", json!({"sort": {"set": first, "column": null}, "active": null}));
    assert_eq!((cleared["sorts"].clone(), cleared["active"].clone()), (json!([]), json!(null)));
    for (params, words) in [
        (json!({}), "give `order`"),
        (json!({"order": [first, first]}), "twice"),
        (json!({"order": [7]}), "no data set has id 7"),
        (json!({"active": 7}), "no data set has id 7"),
        (json!({"sort": {"set": first, "column": "Total"}}), "no column"),
        (json!({"sort": {"set": first, "by": "Cost"}}), "set, column and ascending"),
    ] {
        let why = refused(&mut s, "data.view", params.clone());
        assert!(why.contains(words), "{params}: {why}");
    }
}

#[test]
fn removing_and_restoring_a_set_keeps_its_tab() {
    // The tab to the right of the one removed comes to the front.
    let mut s = blank_session();
    let first = import(&mut s, costs("costs"));
    let second = import(&mut s, costs("budget"));
    run(&mut s, "data.view", json!({"order": [second, first], "active": second}));
    run(&mut s, "data.set", json!({"set": second, "remove": true}));
    let listed = run(&mut s, "data.sets", json!({}));
    assert_eq!((listed["order"].clone(), listed["active"].clone()), (json!([first]), json!(first)));
    run(&mut s, "edit.undo", json!({}));
    let listed = run(&mut s, "data.sets", json!({}));
    assert_eq!((listed["order"].clone(), listed["active"].clone()), (json!([second, first]), json!(second)));
}

#[test]
fn the_queries_answer_the_sets_and_change_nothing() {
    // And the part of that needs no file: reading the data sets is no undo step. The preview of a file comes with the import.
    let mut s = blank_session();
    let set = import(&mut s, costs("costs"));
    let before = snapshot(&s);
    let listed = run(&mut s, "data.sets", json!({}));
    let first = &listed["sets"][0];
    assert_eq!(first["id"], json!(set));
    assert_eq!(first["name"], json!("costs"));
    assert_eq!((first["rows"].clone(), first["linked_rows"].clone(), first["conflicts"].clone()), (json!(2), json!(0), json!(0)));
    assert_eq!(first["time_refreshed"], json!("2026-12-10T09:00:00"));
    assert_eq!(first["key"], json!({"by": "columns", "columns": ["ID"]}));
    assert_eq!(
        first["source"],
        json!({
            "kind": "csv", "path": "/tables/costs.csv", "selection": null, "named_range": false, "headers": true,
            "delimiter": ",", "encoding": "utf-8", "columns_kept": null, "rows_left_out": 0
        })
    );
    assert_eq!(
        (first["columns"][2]["field_name"].clone(), first["columns"][2]["type"].clone(), first["columns"][2]["order"].clone()),
        (json!("_VisDM_Cost"), json!("number"), json!(2))
    );
    let page = run(&mut s, "data.rows", json!({"set": set, "from": 1, "count": 1}));
    assert_eq!(page["rows"], json!([{"id": 2, "values": ["2", "Bo", "20"], "shapes": []}]));
    assert_eq!((page["total"].clone(), page["more"].clone()), (json!(2), json!(false)));
    assert_eq!(run(&mut s, "data.rows", json!({"set": set, "count": 1}))["more"], json!(true));
    assert_eq!(snapshot(&s), before, "queries change nothing");
}

#[test]
fn the_data_set_commands_are_greyed_until_the_drawing_holds_a_data_set() {
    let mut s = blank_session();
    assert_eq!(run(&mut s, "data.sets", json!({}))["sets"], json!([]));
    let calls = [
        ("data.rows", json!({"set": 1})),
        ("data.set", json!({"set": 1, "remove": true})),
        ("data.columns", json!({"set": 1, "column": "ID", "visible": false})),
        ("data.view", json!({"active": null})),
    ];
    for (command, params) in calls {
        let e = s.execute(command, &params).expect_err("greyed");
        let said = e.to_string();
        assert!(said.contains("not available right now") && said.contains("no data set"), "{command}: {said}");
    }
}

#[test]
fn a_drawing_holds_at_most_64_data_sets() {
    // A refusal names the cap and changes nothing.
    let mut s = blank_session();
    for n in 0..MAX_DATA_SETS {
        import(&mut s, costs(&format!("table {n}")));
    }
    let d = doc(&s);
    let mut sets = d.data_sets.as_ref().clone();
    let why = sets.add(costs("one more")).unwrap_err().to_string();
    assert!(why.contains("at most 64 data sets"), "{why}");
    assert_eq!(&sets, d.data_sets.as_ref());
}

// ----: the keys of Types and Units ---------------------------------------------------------------------------

/// A data set of four string columns and one row; its id.
fn typed_set() -> NewDataSet {
    NewDataSet {
        name: "types".to_owned(),
        source: None,
        columns: ["Qty", "Price", "Due", "Note"].iter().map(|n| column(n, ColumnType::String)).collect(),
        rows: vec![cells(&["12", "3", "2026-03-04", "x"])],
        key: Key::RowOrder,
        time_refreshed: None,
    }
}

fn typed(s: &mut Session) -> u32 {
    import(s, typed_set())
}

fn column_of(s: &mut Session, at: usize) -> Json {
    sets(s)[0]["columns"][at].clone()
}

#[test]
fn the_types_and_units_keys_are_checked_against_the_type_the_call_leaves() {
    let mut s = blank_session();
    let set = typed(&mut s);
    let steps = undo_steps(&s);
    run(&mut s, "data.columns", json!({"set": set, "column": "Qty", "type": "number", "unit": "cm"}));
    let qty = column_of(&mut s, 0);
    assert_eq!((qty["type"].clone(), qty["unit"].clone()), (json!("number"), json!("CM")), "the code as the list spells it");
    assert_eq!(undo_steps(&s), steps + 1);
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Column Settings"));

    let why = refused(&mut s, "data.columns", json!({"set": set, "column": "Qty", "currency": "EUR"}));
    assert!(why.contains("currency column"), "{why}");

    run(&mut s, "data.columns", json!({"set": set, "column": "Price", "type": "currency", "currency": "eur"}));
    assert_eq!(column_of(&mut s, 1)["currency"], json!("EUR"));

    let why = refused(&mut s, "data.columns", json!({"set": set, "column": "Due", "type": "date", "calendar": 14}));
    assert!(why.contains("0 to 13"), "{why}");
    assert_eq!(column_of(&mut s, 2)["type"], json!("string"), "nothing of the call was done");

    let why = refused(&mut s, "data.columns", json!({"set": set, "column": "Note", "lang_id": "en US"}));
    assert!(why.contains("language tag"), "{why}");
    run(&mut s, "data.columns", json!({"set": set, "column": "Note", "lang_id": "de-DE", "hyperlink": true}));
    let note = column_of(&mut s, 3);
    assert_eq!((note["lang_id"].clone(), note["hyperlink"].clone()), (json!("de-DE"), json!(true)));

    run(&mut s, "data.columns", json!({"set": set, "column": "Qty", "type": "string"}));
    let qty = column_of(&mut s, 0);
    assert_eq!((qty["type"].clone(), qty["unit"].clone()), (json!("string"), json!("CM")), "a change of type keeps what the column held");
    let why = refused(&mut s, "data.columns", json!({"set": set, "column": "Qty", "unit": null}));
    assert!(why.contains("number") && why.contains("duration"), "{why}");
}

#[test]
fn a_types_and_units_key_takes_only_what_its_list_has() {
    let mut s = blank_session();
    let set = typed(&mut s);
    for (params, words) in [
        // A unit of time for a number, a length for a duration, a word for a code.
        (json!({"set": set, "column": "Qty", "type": "number", "unit": "ED"}), "`unit` of a number column"),
        (json!({"set": set, "column": "Qty", "type": "duration", "unit": "CM"}), "`unit` of a duration column"),
        (json!({"set": set, "column": "Qty", "type": "number", "unit": "Centimeters"}), "`unit` of a number column"),
        (json!({"set": set, "column": "Qty", "type": "number", "unit": 3}), "text or null"),
        (json!({"set": set, "column": "Qty", "type": "currency", "currency": "EURO"}), "currency code"),
        (json!({"set": set, "column": "Qty", "type": "date", "calendar": -1}), "0 to 13"),
        (json!({"set": set, "column": "Qty", "type": "date", "calendar": "Gregorian"}), "0 to 13"),
        (json!({"set": set, "column": "Qty", "type": "number", "lang_id": "de-DE"}), "string, fixed_list, variable_list or date"),
        (json!({"set": set, "column": "Qty", "type": "date", "hyperlink": true}), "string column"),
    ] {
        let why = refused(&mut s, "data.columns", params.clone());
        assert!(why.contains(words), "{params}: {why}");
    }
}

#[test]
fn a_unit_and_a_language_are_taken_away_by_null_and_a_call_that_changes_nothing_is_no_step() {
    let mut s = blank_session();
    let mut note = column("Note", ColumnType::String);
    note.raw = RawAttrs::from_pairs([("Degree", "0"), ("LangID", "1033"), ("OrigLabel", "Note")]);
    let mut new = typed_set();
    new.columns[3] = note;
    let set = import(&mut s, new);
    // A number a file holds is listed as its text.
    assert_eq!(column_of(&mut s, 3)["lang_id"], json!("1033"));
    run(&mut s, "data.columns", json!({"set": set, "column": "Note", "lang_id": "fr-FR"}));
    // The file's other attributes of the column stay, in their order, when its language changes.
    let held: Vec<(String, String)> =
        doc(&s).data_sets.get(set).unwrap().column("Note").unwrap().raw.iter().map(|(n, v)| (n.to_owned(), v.to_owned())).collect();
    let wanted = [("Degree", "0"), ("LangID", "fr-FR"), ("OrigLabel", "Note")].map(|(n, v)| (n.to_owned(), v.to_owned()));
    assert_eq!(held, wanted);
    assert_eq!(column_of(&mut s, 3)["lang_id"], json!("fr-FR"));
    run(&mut s, "data.columns", json!({"set": set, "column": "Note", "lang_id": null}));
    assert_eq!(column_of(&mut s, 3)["lang_id"], Json::Null);
    run(&mut s, "data.columns", json!({"set": set, "column": "Qty", "type": "number", "unit": "M"}));
    run(&mut s, "data.columns", json!({"set": set, "column": "Qty", "unit": null}));
    assert_eq!(column_of(&mut s, 0)["unit"], Json::Null);
    // Calendar 0 is the calendar of a column that holds none.
    run(&mut s, "data.columns", json!({"set": set, "column": "Due", "type": "date"}));
    let steps = undo_steps(&s);
    let answer = run(&mut s, "data.columns", json!({"set": set, "column": "Due", "calendar": 0}));
    assert_eq!(answer["changed"], json!(false));
    assert_eq!(undo_steps(&s), steps);
    let answer = run(&mut s, "data.columns", json!({"set": set, "column": "Due", "calendar": 1}));
    assert_eq!(answer["sets"][0]["columns"][2]["calendar"], json!(1));
}
