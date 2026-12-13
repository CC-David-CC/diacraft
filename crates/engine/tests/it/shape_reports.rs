//! Shape reports through the commands a person and a program use: `report.list`, `report.run` and the drop of a report master
//! (`shape.drop`). The masters of the Maps and process families are not built yet, so the shapes come from a fixture family of the tests' own
//! (`stencil::synthetic::reports`), whose masters carry the class rows and data of the stencil specifications, and from shapes whose cells a test
//! writes itself.
//!
//! Vectors: a page with one vessel whose Description is V1, a shape of no class and an unrelated door, and
//! the Equipment list gives one row whose Description reads V1, and a table with that row.
//! On a blank page each report answers that nothing matched, places nothing and records no undo step.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Links, Owner, Row, Section, Shape, ShapeType, Sheet, Text, TextPart, Value as DocValue};
use diacraft_engine::Session;
use diacraft_engine::report;
use diacraft_engine::stencil::synthetic::{Installed, reports};
use serde_json::{Value, json};

use crate::native_common::{Dir, PINNED, opened};
use crate::{run, snapshot};

/// The fixture catalogue and a session on a blank US drawing, made after it.
fn fixture() -> (Installed, Session) {
    let held = reports::install();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    (held, s)
}

fn page_of(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id
}

fn drop(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let page = page_of(s);
    let made = run(s, "shape.drop", json!({"master": master, "page": page, "x": x, "y": y}));
    u32::try_from(made["id"].as_u64().unwrap_or_else(|| panic!("{master} made no shape: {made}"))).unwrap()
}

fn set(s: &mut Session, id: u32, row: &str, value: &str) {
    run(s, "shapedata.set", json!({"id": id, "row": row, "value": value}));
}

fn report_run(s: &mut Session, report: &str, more: Value) -> Value {
    let mut params = json!({"report": report});
    if let (Some(map), Value::Object(more)) = (params.as_object_mut(), more) {
        map.extend(more);
    }
    run(s, "report.run", params)
}

/// The index of the column `key` in a run's answer.
fn column(answer: &Value, key: &str) -> usize {
    answer["columns"].as_array().unwrap().iter().position(|c| c["key"] == key).unwrap_or_else(|| panic!("no column {key} in {}", answer["columns"]))
}

fn cell<'a>(answer: &'a Value, row: usize, key: &str) -> &'a str {
    answer["rows"][row][column(answer, key)].as_str().unwrap()
}

fn shape(s: &Session, page: u32, id: u32) -> Shape {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id}"));
    Shape::clone(doc.shape(&at).unwrap())
}

fn texts(group: &Shape) -> Vec<String> {
    group
        .children
        .iter()
        .map(|m| {
            m.text
                .as_ref()
                .map(|t| t.parts.iter().filter_map(|p| if let TextPart::Chars(c) = p { Some(c.to_string()) } else { None }).collect::<String>())
                .unwrap_or_default()
        })
        .collect()
}

fn number(shape: &Shape, cell: &str) -> f64 {
    shape.sheet.cell(cell).and_then(|c| c.value.as_ref()).and_then(DocValue::number).unwrap_or(f64::NAN)
}

fn user_text(shape: &Shape, row: &str) -> Option<String> {
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "User")?;
    let found = section.rows.iter().find(|r| r.name.as_deref() == Some(row))?;
    found.cells.get(&CellName::new("Value")).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

// ------------------------------------------------------------------------------------------------------------------------------- the list

#[test]
fn report_list_gives_the_ten_definitions_in_order_each_provisional_within_the_column_cap() {
    let mut s = Session::isolated();
    let listed = run(&mut s, "report.list", json!({}));
    let ids: Vec<&str> = listed["reports"].as_array().unwrap().iter().map(|r| r["id"].as_str().unwrap()).collect();
    assert_eq!(
        ids,
        [
            "inventory",
            "door-schedule",
            "window-schedule",
            "space-report",
            "asset-report",
            "move-report",
            "equipment-list",
            "pipeline-list",
            "valve-list",
            "instrument-list"
        ]
    );
    let names: Vec<&str> = listed["reports"].as_array().unwrap().iter().map(|r| r["name"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        [
            "Inventory",
            "Door schedule",
            "Window schedule",
            "Space report",
            "Asset report",
            "Move report",
            "Equipment list",
            "Pipeline list",
            "Valve list",
            "Instrument list"
        ]
    );
    for r in listed["reports"].as_array().unwrap() {
        assert_eq!(r["provisional"], true, "{}: no source gives the columns, so every definition is provisional", r["id"]);
        let columns = r["columns"].as_array().unwrap();
        assert!(!columns.is_empty() && columns.len() <= report::MAX_REPORT_COLUMNS, "{}", r["id"]);
        if r["id"] != "inventory" {
            assert_eq!(columns[0]["key"], "text", "{}: the shape's text comes first", r["id"]);
        }
        assert!(!r["description"].as_str().unwrap().is_empty());
    }
    assert_eq!(listed["caps"], json!({"shapes": 20000, "rows": 500, "columns": 16, "cell_chars": 160}));
}

#[test]
fn a_report_is_named_by_its_id_or_its_name_and_an_unknown_one_is_refused() {
    let (_held, mut s) = fixture();
    assert_eq!(report_run(&mut s, "Door Schedule", json!({}))["report"], "door-schedule");
    assert_eq!(report_run(&mut s, "valve-list", json!({}))["report"], "valve-list");
    let before = snapshot(&s);
    for (bad, words) in [
        (json!({"report": "no-such"}), "there is no report"),
        (json!({}), "missing `report`"),
        (json!({"report": 3}), "`report` must be text"),
        (json!({"report": "door-schedule", "at": [1, 2]}), "`at` goes with `place`"),
        (json!({"report": "door-schedule", "place": "yes"}), "`place` must be true or false"),
        (json!({"report": "door-schedule", "place": true, "at": [1]}), "`at` must be an array of two numbers"),
        (json!({"report": "door-schedule", "page": 99}), "there is no page 99"),
    ] {
        let err = s.execute("report.run", &bad).unwrap_err().to_string();
        assert!(err.contains(words), "{bad}: {err}");
    }
    let after = snapshot(&s);
    assert_eq!(after.document, before.document);
    assert_eq!(after.undo_steps, before.undo_steps);
}

/// One vessel whose Description is V1, a shape of no class and an unrelated door: the Equipment list answers one row whose Description
/// reads V1, and with `place` a table with that one row, which undo takes away alone.
#[test]
fn pa_19_v1_the_equipment_list_of_one_vessel_is_one_row_whose_description_reads_v1() {
    let (_held, mut s) = fixture();
    let page = page_of(&s);
    let vessel = drop(&mut s, reports::VESSEL, 2.0, 2.0);
    set(&mut s, vessel, "Description", "V1");
    drop(&mut s, "rectangle", 4.0, 2.0);
    drop(&mut s, reports::DOOR, 6.0, 2.0);
    let answer = report_run(&mut s, "equipment-list", json!({}));
    assert_eq!(answer["matched"], 1);
    assert_eq!(answer["rows"].as_array().unwrap().len(), 1);
    assert_eq!(cell(&answer, 0, "description"), "V1");
    assert_eq!(cell(&answer, 0, "text"), "E-0", "a shape with no text is listed by its tag");
    assert!(answer.get("id").is_none(), "a run without place places nothing");

    let before = snapshot(&s);
    let placed = report_run(&mut s, "equipment-list", json!({"place": true, "at": [5.0, 6.0]}));
    let table = u32::try_from(placed["id"].as_u64().expect("the table's id")).unwrap();
    let after = snapshot(&s);
    assert_eq!(after.undo_steps, before.undo_steps + 1, "one undo step");
    let group = shape(&s, page, table);
    assert_eq!(group.kind, ShapeType::Group);
    // The Displayed Text column is always there.
    let columns = report::EQUIPMENT_LIST.columns.len();
    assert_eq!(group.children.len(), 1 + columns * 2, "the frame, the heading row and the one row");
    let words = texts(&group);
    assert!(words.contains(&"Description".to_owned()), "{words:?}");
    assert!(words.contains(&"V1".to_owned()), "{words:?}");
    assert_eq!(user_text(&group, report::REPORT_ROW).as_deref(), Some("equipment-list"));
    assert!((number(&group, "PinX") - 5.0).abs() < 1e-9 && (number(&group, "PinY") - 6.0).abs() < 1e-9, "centred where asked");
    assert_eq!(number(&group, "LockWidth"), 1.0);
    assert_eq!(number(&group, "LockHeight"), 1.0);

    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "undo takes the table away and nothing else");
}

// ------------------------------------------------------------------------------------------------------------------------------- empty pages

/// A run that matches nothing names the report once, in quotes: the report's own name already ends in "report" or "list", so the old sentence
/// read "the Space report report".
#[test]
fn a_run_that_matches_nothing_names_the_report_in_quotes() {
    let (_held, mut s) = fixture();
    let answer = report_run(&mut s, "space-report", json!({}));
    assert_eq!(answer["matched"], 0, "{answer}");
    assert_eq!(answer["message"], "No shape on the page matches the report \"Space report\", so nothing was placed.", "{answer}");
}

/// And the empty case: on a blank page every report, run and placed
/// or dropped, answers that nothing matched and a message, places nothing, records no undo step, and the document is as it was, byte for byte.
#[test]
fn on_a_blank_page_every_report_answers_nothing_matched_and_changes_nothing() {
    let (_held, mut s) = fixture();
    s.pin_clock(Some(PINNED));
    let page = page_of(&s);
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({"path": dir.path("before.diacraft")}));
    let before = snapshot(&s);
    for (master, id) in reports::REPORT_MASTERS {
        let named = report::find(id).unwrap();
        for answer in [
            report_run(&mut s, id, json!({})),
            report_run(&mut s, id, json!({"place": true})),
            run(&mut s, "shape.drop", json!({"master": master, "page": page, "x": 3.0, "y": 3.0})),
        ] {
            assert_eq!(answer["matched"], 0, "{id}: {answer}");
            assert_eq!(answer["rows"], json!([]), "{id}");
            assert!(answer.get("id").is_none(), "{id}: nothing is placed: {answer}");
            let message = answer["message"].as_str().unwrap_or_else(|| panic!("{id}: a message: {answer}"));
            assert!(message.contains(named.name), "{id}: the message names the report: {message}");
        }
        let now = snapshot(&s);
        assert_eq!(now.document, before.document, "{id}");
        assert_eq!((now.undo_steps, now.redo_steps), (before.undo_steps, before.redo_steps), "{id}: no undo step");
    }
    // Inventory has no master: run and placed, it counts nothing on a blank page.
    for answer in [report_run(&mut s, "inventory", json!({})), report_run(&mut s, "inventory", json!({"place": true}))] {
        assert_eq!(answer["matched"], 0, "{answer}");
        assert_eq!(answer["rows"], json!([]));
        assert!(answer.get("id").is_none(), "nothing is placed: {answer}");
        assert_eq!(answer["message"], "No shape on the page matches the report \"Inventory\", so nothing was placed.");
    }
    let now = snapshot(&s);
    assert_eq!(now.document, before.document);
    assert_eq!((now.undo_steps, now.redo_steps), (before.undo_steps, before.redo_steps), "inventory: no undo step");
    run(&mut s, "file.save_as", json!({"path": dir.path("after.diacraft")}));
    assert_eq!(dir.read("before.diacraft"), dir.read("after.diacraft"), "the document saves to the same bytes");
}

// ------------------------------------------------------------------------------------------------------------------------------- a mixed page

/// One shape of every class, and shapes of none: each report picks its own class only, its columns in the defined order, the hidden rows left
/// out but where a column reads them on purpose (the Move report's Belongs to).
#[test]
fn on_a_mixed_page_each_report_picks_only_its_class_in_the_defined_column_order() {
    let (_held, mut s) = fixture();
    let mut ids = std::collections::HashMap::new();
    for (k, master) in [
        reports::DOOR,
        reports::WINDOW,
        reports::SPACE,
        reports::CHAIR,
        reports::COMPUTER,
        reports::VESSEL,
        reports::PIPELINE,
        reports::VALVE,
        reports::INSTRUMENT,
        "rectangle",
        "ellipse",
    ]
    .into_iter()
    .enumerate()
    {
        let id = drop(&mut s, master, 1.0 + (k % 5) as f64 * 1.5, 1.0 + (k / 5) as f64 * 1.5);
        ids.insert(master, id);
    }
    // What each shape says, so a row can be told from another.
    for (master, words) in [
        (reports::DOOR, "D-01"),
        (reports::WINDOW, "W-01"),
        (reports::SPACE, "Room 1"),
        (reports::CHAIR, "Chair 1"),
        (reports::COMPUTER, "PC 1"),
        (reports::VESSEL, "Vessel 1"),
        (reports::PIPELINE, "Line 1"),
        (reports::VALVE, "Valve 1"),
        (reports::INSTRUMENT, "FT 101"),
        ("rectangle", "plain box"),
    ] {
        run(&mut s, "shape.set_text", json!({"id": ids[master], "text": words}));
    }
    set(&mut s, ids[reports::CHAIR], "BelongsTo", "Room 1");
    set(&mut s, ids[reports::DOOR], "FireRating", "60 min");

    let expect: [(&str, &[&str]); 9] = [
        ("door-schedule", &["D-01"]),
        ("window-schedule", &["W-01"]),
        ("space-report", &["Room 1"]),
        ("asset-report", &["Chair 1", "PC 1"]),
        ("move-report", &["Chair 1", "PC 1"]),
        ("equipment-list", &["Vessel 1"]),
        ("pipeline-list", &["Line 1"]),
        ("valve-list", &["Valve 1"]),
        ("instrument-list", &["FT 101"]),
    ];
    for (id, rows) in expect {
        let answer = report_run(&mut s, id, json!({}));
        let got: Vec<&str> = (0..answer["rows"].as_array().unwrap().len()).map(|r| cell(&answer, r, "text")).collect();
        assert_eq!(got, rows, "{id} picks its class only");
        assert_eq!(answer["matched"], rows.len());
        let keys: Vec<&str> = answer["columns"].as_array().unwrap().iter().map(|c| c["key"].as_str().unwrap()).collect();
        let defined: Vec<&str> = report::find(id).unwrap().columns.iter().map(|c| c.key).collect();
        assert_eq!(keys, defined, "{id}: the columns in the defined order");
        for row in answer["rows"].as_array().unwrap() {
            assert_eq!(row.as_array().unwrap().len(), keys.len(), "{id}: a cell for each column");
        }
    }
    // The door schedule's columns, in the order of the door rows of the specification.
    let doors = report_run(&mut s, "door-schedule", json!({}));
    let labels: Vec<&str> = doors["columns"].as_array().unwrap().iter().map(|c| c["label"].as_str().unwrap()).collect();
    assert_eq!(labels, ["Text", "Door height", "Door width", "Door open percentage", "Fire rating", "Door number", "Base elevation"]);
    assert_eq!(cell(&doors, 0, "door_height"), "2100 mm");
    assert_eq!(cell(&doors, 0, "door_width"), "900 mm");
    assert_eq!(cell(&doors, 0, "fire_rating"), "60 min");
    // No report lists a row the masters hold hidden (the class rows, a door's reference line offset), but the Move report's Belongs to.
    for r in report::REPORTS {
        for c in r.columns {
            if let report::Source::Prop(row) = c.source {
                let hidden = ["ShapeClass", "ShapeType", "SubShapeType", "RefLn", "VisDoorLeaf", "ID", "Modify"].contains(&row)
                    || (row == "BelongsTo" && r.id != "move-report");
                assert!(!hidden, "{}: {row} is hidden on the masters", r.id);
            }
        }
    }
    let moves = report_run(&mut s, "move-report", json!({}));
    assert_eq!(cell(&moves, 0, "belongs_to"), "Room 1", "the Move report reads the hidden Belongs to");
    // A row a person hides is left out of the report: the door's fire rating, hidden, reads empty.
    run(&mut s, "sheet.set_cell", json!({"id": ids[reports::DOOR], "cell": "Prop.FireRating.Invisible", "formula": "1"}));
    let doors = report_run(&mut s, "door-schedule", json!({}));
    assert_eq!(cell(&doors, 0, "fire_rating"), "", "a hidden row is left out");
}

/// A report's own table is not reported: a second run reads past it, its members unread, even when a person gives the table the class.
#[test]
fn a_second_run_does_not_report_the_first_runs_table() {
    let (_held, mut s) = fixture();
    let page = page_of(&s);
    let vessel = drop(&mut s, reports::VESSEL, 2.0, 2.0);
    set(&mut s, vessel, "Description", "V1");
    let first = report_run(&mut s, "equipment-list", json!({"place": true}));
    let table = u32::try_from(first["id"].as_u64().unwrap()).unwrap();
    let read_before = first["read"].as_u64().unwrap();
    // The table given the class of equipment, as a person might.
    run(&mut s, "sheet.add_row", json!({"id": table, "page": page, "section": "User", "name": "ShapeClass"}));
    run(&mut s, "sheet.set_cell", json!({"id": table, "page": page, "cell": "User.ShapeClass", "formula": "\"Equipment\""}));
    let second = report_run(&mut s, "equipment-list", json!({}));
    assert_eq!(second["matched"], 1, "the vessel alone: {second}");
    assert_eq!(second["read"].as_u64().unwrap(), read_before + 1, "the table is passed over and its members are not read");
    // The table's cells are not reported by any report.
    for r in report::REPORTS {
        let answer = report_run(&mut s, r.id, json!({}));
        for row in answer["rows"].as_array().unwrap() {
            assert!(!row.to_string().contains("Description"), "{}: a heading of the table was reported: {row}", r.id);
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- the drop

/// A drop of a report master runs its report and places the table at the drop point, and no instance of the master: one undo step. On a page that
/// has nothing of its class it says so and changes nothing. The window's drag and Ctrl+Enter, and every program, drop through this command.
#[test]
fn a_drop_of_a_report_master_places_the_table_at_the_drop_point_and_no_instance() {
    let (_held, mut s) = fixture();
    let page = page_of(&s);
    let valve = drop(&mut s, reports::VALVE, 2.0, 2.0);
    set(&mut s, valve, "Description", "Gate valve");
    let before = snapshot(&s);
    let masters_before = s.document().unwrap().masters.len();
    let shapes_before = s.document().unwrap().page(page).unwrap().shapes.len();
    let dropped = run(&mut s, "shape.drop", json!({"master": "syn-rep.valve-list", "page": page, "x": 7.0, "y": 5.5}));
    assert_eq!(dropped["master"], Value::Null, "{dropped}");
    assert_eq!(dropped["matched"], 1);
    assert_eq!(cell(&dropped, 0, "description"), "Gate valve");
    let table = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    let doc = s.document().unwrap();
    assert_eq!(doc.masters.len(), masters_before, "the report master is not copied into the drawing");
    assert_eq!(doc.page(page).unwrap().shapes.len(), shapes_before + 1, "the table alone is added");
    let group = shape(&s, page, table);
    assert_eq!(group.master, None);
    assert!((number(&group, "PinX") - 7.0).abs() < 1e-9 && (number(&group, "PinY") - 5.5).abs() < 1e-9, "at the drop point");
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "one undo step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
    // Nothing of a class on the page: the message, and nothing changed.
    let empty = run(&mut s, "shape.drop", json!({"master": "syn-rep.pipeline-list", "page": page, "x": 7.0, "y": 5.5}));
    assert_eq!(empty["matched"], 0);
    assert!(empty["message"].is_string());
    let after = snapshot(&s);
    assert_eq!(after.document, before.document);
    assert_eq!(after.undo_steps, before.undo_steps);
    // A listing says which masters run a report, so the window draws their tiles without running it.
    run(&mut s, "stencil.open", json!({"id": reports::STENCIL}));
    let listed = run(&mut s, "stencil.list", json!({}));
    let fixture = listed["stencils"].as_array().unwrap().iter().find(|st| st["id"] == reports::STENCIL).expect("the fixture stencil is listed");
    let master = |id: &str| fixture["masters"].as_array().unwrap().iter().find(|m| m["id"] == id).cloned().unwrap();
    assert_eq!(master("syn-rep.valve-list")["report"], "valve-list");
    assert!(master(reports::VALVE).get("report").is_none());
    // The declaration is what the catalogue says of the master.
    let spec = diacraft_engine::stencil::find_master("syn-rep.pipeline-list").unwrap();
    assert_eq!(spec.report().map(|r| r.id), Some("pipeline-list"));
    assert!(diacraft_engine::stencil::find_master(reports::VALVE).unwrap().report().is_none());
}

/// A drop of a report master on a scaled page: the table keeps its size on paper, as a drop says its sizes in paper inches.
#[test]
fn a_table_on_a_scaled_page_keeps_its_size_on_paper() {
    let (_held, mut s) = fixture();
    let page = page_of(&s);
    let plain = {
        let vessel = drop(&mut s, reports::VESSEL, 2.0, 2.0);
        set(&mut s, vessel, "Description", "V1");
        report_run(&mut s, "equipment-list", json!({"place": true}))
    };
    run(&mut s, "page.scale", json!({"page": page, "paper": 1.0, "drawing": 100.0}));
    let scaled = report_run(&mut s, "equipment-list", json!({"place": true, "at": [3.0, 3.0]}));
    assert!((scaled["width"].as_f64().unwrap() - plain["width"].as_f64().unwrap()).abs() < 1e-9);
    let group = shape(&s, page, u32::try_from(scaled["id"].as_u64().unwrap()).unwrap());
    assert!((number(&group, "Width") - plain["width"].as_f64().unwrap() * 100.0).abs() < 1e-6, "drawing units are 100 to the paper inch");
    assert!((number(&group, "PinX") - 300.0).abs() < 1e-6);
}

// ------------------------------------------------------------------------------------------------------------------------------- limits

/// A shape of the tests' own with the instrument class and a text, its cells its own.
fn instrument(id: u32, x: f64, text: &str) -> Shape {
    let mut user = Section::new("User", None);
    user.append_row(Arc::new(Row {
        name: Some(Arc::from("ShapeClass")),
        cells: std::iter::once((CellName::new("Value"), Cell::constant(DocValue::from_text("Instrument")).with_unit("STR"))).collect(),
        ..Row::default()
    }));
    let cells = [("PinX", x), ("PinY", 1.0), ("Width", 0.5), ("Height", 0.5), ("LocPinX", 0.25), ("LocPinY", 0.25)]
        .into_iter()
        .map(|(name, n)| (CellName::new(name), Cell::constant(DocValue::from_number(n).unwrap()).with_unit("IN")))
        .collect();
    let sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, cells, sections: vec![Arc::new(user)], ..Sheet::default() };
    let text = (!text.is_empty()).then(|| Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(text))], ..Default::default() }));
    Shape { kind: ShapeType::Shape, sheet: Arc::new(sheet), text, ..Shape::new(id) }
}

/// A session on a document whose first page holds `shapes`.
fn session_with(shapes: Vec<Shape>) -> Session {
    let mut doc: Document = diacraft_engine::snap::blank_drawing();
    let page = doc.pages.get_mut(0).map(Arc::make_mut).unwrap();
    for shape in shapes {
        page.push_shape(Arc::new(shape));
    }
    Session::with_test_document(doc).unwrap()
}

#[test]
fn past_the_row_cap_the_first_rows_are_kept_and_the_answer_says_so() {
    let n = report::MAX_REPORT_ROWS + 3;
    let mut s = session_with((1..=n).map(|k| instrument(u32::try_from(k).unwrap(), 0.01 * k as f64, &format!("FT {k}"))).collect());
    let answer = report_run(&mut s, "instrument-list", json!({}));
    assert_eq!(answer["matched"], n);
    assert_eq!(answer["rows"].as_array().unwrap().len(), report::MAX_REPORT_ROWS);
    assert_eq!(answer["cut"], true);
    assert!(answer["notes"].to_string().contains("500"), "{}", answer["notes"]);
    assert_eq!(cell(&answer, 0, "text"), "FT 1", "the first in the page's order");
    // Placed, the table holds the rows kept: a member for each cell and the frame.
    let placed = report_run(&mut s, "instrument-list", json!({"place": true}));
    let page = s.document().unwrap().pages.iter().next().unwrap().id;
    let group = shape(&s, page, u32::try_from(placed["id"].as_u64().unwrap()).unwrap());
    assert_eq!(group.children.len(), 1 + report::INSTRUMENT_LIST.columns.len() * (report::MAX_REPORT_ROWS + 1));
}

#[test]
fn past_the_shape_cap_the_scan_stops_and_says_so() {
    let n = report::MAX_REPORT_SHAPES + 10;
    // The last shapes are instruments, past the cap: the scan never reads them.
    let shapes =
        (1..=n).map(|k| instrument(u32::try_from(k).unwrap(), 1.0, if k > report::MAX_REPORT_SHAPES { "late" } else { "" })).collect::<Vec<_>>();
    let shapes = shapes
        .into_iter()
        .enumerate()
        .map(|(at, mut shape)| {
            if at < report::MAX_REPORT_SHAPES {
                // Of no class: the user row taken out.
                Arc::make_mut(&mut shape.sheet).sections.clear();
            }
            shape
        })
        .collect();
    let mut s = session_with(shapes);
    let answer = report_run(&mut s, "instrument-list", json!({}));
    assert_eq!(answer["read"], report::MAX_REPORT_SHAPES);
    assert_eq!(answer["matched"], 0, "the instruments past the cap are not read");
    assert_eq!(answer["cut"], true);
    assert!(answer["notes"].to_string().contains("20000"), "{}", answer["notes"]);
}

#[test]
fn hostile_text_is_plain_and_cut_at_the_cell_cap() {
    let long = "w".repeat(10_000);
    let markup = "<b>bold</b> &amp; <script>x</script> {{field}} %s \\n";
    let controls = "a\u{1}b\u{7}c\u{1b}[31md\u{2028}e\u{fffc}f";
    let mut s = session_with(vec![instrument(1, 1.0, &long), instrument(2, 2.0, markup), instrument(3, 3.0, controls), instrument(4, 4.0, "")]);
    let answer = report_run(&mut s, "instrument-list", json!({"place": true}));
    assert_eq!(answer["matched"], 4);
    let first = cell(&answer, 0, "text");
    assert_eq!(first.chars().count(), report::MAX_CELL_CHARS);
    assert!(first.ends_with('\u{2026}'));
    assert_eq!(cell(&answer, 1, "text"), markup.trim(), "markup is kept as the characters it is");
    assert_eq!(cell(&answer, 2, "text"), "a b c [31md e f");
    assert_eq!(cell(&answer, 3, "text"), "");
    let page = s.document().unwrap().pages.iter().next().unwrap().id;
    let group = shape(&s, page, u32::try_from(answer["id"].as_u64().unwrap()).unwrap());
    for words in texts(&group) {
        assert!(words.chars().count() <= report::MAX_CELL_CHARS);
        assert!(!words.chars().any(char::is_control), "{words:?}");
    }
    // Every shape's text in the table is a run of characters only: no field, no markup the model reads.
    for member in group.children.iter() {
        if let Some(text) = &member.text {
            assert!(text.parts.iter().all(|p| matches!(p, TextPart::Chars(_))));
        }
    }
    // The table is as tall as the long text's lines and no more.
    assert!(answer["height"].as_f64().unwrap() < 4.0);
}

// ------------------------------------------------------------------------------------------------------------------------------- round trips

/// A placed table saved as `.diacraft`, `.vsdx` and `.odg` and opened again: the same group, its members and their words, its mark and its place;
/// the save says nothing of it is lost.
#[test]
fn a_placed_table_comes_back_from_each_format() {
    let (_held, mut s) = fixture();
    let page = page_of(&s);
    let vessel = drop(&mut s, reports::VESSEL, 2.0, 2.0);
    set(&mut s, vessel, "Description", "V1");
    let placed = report_run(&mut s, "equipment-list", json!({"place": true, "at": [6.0, 5.0]}));
    let table = u32::try_from(placed["id"].as_u64().unwrap()).unwrap();
    let group = shape(&s, page, table);
    let name = group.name.as_deref().unwrap().to_owned();
    let words = texts(&group);
    let dir = Dir::new();
    for ext in ["diacraft", "vsdx", "odg"] {
        let path = dir.path(&format!("table.{ext}"));
        let said = run(&mut s, "file.save_as", json!({"path": path}));
        let lost = said["checked"]["classes"].as_array().map_or(0, |c| c.len());
        assert_eq!(lost, 0, "{ext}: {}", said["checked"]);
        let back = opened(&path);
        let doc = back.document().unwrap();
        let page = doc.pages.iter().find(|p| !p.background).unwrap();
        let found = page.shapes.iter().find(|sh| sh.name.as_deref() == Some(name.as_str())).unwrap_or_else(|| panic!("{ext}: the table by name"));
        assert_eq!(found.kind, ShapeType::Group, "{ext}");
        assert_eq!(texts(found), words, "{ext}: the same members and words");
        assert_eq!(user_text(found, report::REPORT_ROW).as_deref(), Some("equipment-list"), "{ext}: the mark");
        let pin = |sh: &Shape, c: &str| number(sh, c);
        assert!((pin(found, "PinX") - 6.0).abs() < 1e-6 && (pin(found, "PinY") - 5.0).abs() < 1e-6, "{ext}: the place");
        assert!((pin(found, "Width") - number(&group, "Width")).abs() < 1e-6, "{ext}: the size");
        // The second run on the reopened drawing still passes over its table.
        let mut back = back;
        let again = run(&mut back, "report.run", json!({"report": "equipment-list"}));
        assert_eq!(again["matched"], 1, "{ext}: {again}");
    }
}
