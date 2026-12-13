//! What a drop of a process-diagram component holds and what the four process lists say of it (the public issue about a valve list that read `0.0000` and `V-0`).
//! The masters here are the shipped ones, not the reports' fixture family.
//!
//! * A string row the reference holds as the number 0 shows empty; the masters hold it empty.
//! * A valve keeps the tag its master or its source gives it and takes no number on arrival; the other letters take one number to a letter in the drawing.
//! * The Valve list's columns are the six the reference's list has, in its order and with its labels: Displayed Text, which is always
//!   there, Description, Line Size, Valve Class, Manufacturer and Model; no Tag column and no Valve type column.
//! * The census's other three lists (provisional): the Equipment list's columns are Displayed Text, Description, Manufacturer, Material and Model, the
//!   Pipeline list's Displayed Text, Description, Line Size, Schedule, Design Pressure, Design Temperature and Quantity, the Instrument list's Displayed Text, Description, Connection Size, Service, Manufacturer and Model; their
//!   Displayed Text is the shape's text, or its component tag where it has none.

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef, TextPart};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::native_common::Dir;
use crate::run;

const GATE: &str = "pe-valves-fittings.gate-valve";
const GLOBE: &str = "pe-valves-fittings.globe-valve";
const CHECK: &str = "pe-valves-fittings.check-valve";
const VESSEL: &str = "pe-vessels.vessel";
const PIPELINE: &str = "pe-pipelines.major-pipeline";
const INDICATOR: &str = "pe-instruments.indicator";
const SIGNAL: &str = "pe-instruments.signal";
const PUMP: &str = "pe-pumps.centrifugal-pump";

/// The process stencils, whose masters hold the tags and the data of the four lists.
const STENCILS: [&str; 7] =
    ["pe-valves-fittings", "pe-equipment-general", "pe-heat-exchangers", "pe-pumps", "pe-vessels", "pe-instruments", "pe-pipelines"];

fn drawing() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    s
}

/// A drawing in inches (the reference's list was read on a US drawing).
fn us_drawing() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    s
}

fn made_id(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("no shape was made: {answer}"))).unwrap()
}

fn drop_at(s: &mut Session, master: &str, page: u32, x: f64, y: f64) -> u32 {
    made_id(&run(s, "shape.drop", json!({"master": master, "page": page, "x": x, "y": y})))
}

/// A drop on page 1, at its own place across the page so that no drop lands on another.
fn drop(s: &mut Session, master: &str, at: u32) -> u32 {
    drop_at(s, master, 1, 1.0 + f64::from(at % 8), 1.0 + f64::from(at / 8))
}

fn ids(answer: &Value) -> Vec<u32> {
    answer["ids"].as_array().unwrap().iter().map(|i| u32::try_from(i.as_u64().unwrap()).unwrap()).collect()
}

fn add_page(s: &mut Session) -> u32 {
    u32::try_from(run(s, "page.add", json!({}))["id"].as_u64().unwrap()).unwrap()
}

/// The `Value` of the `User` row `row` of shape `id`, its master's while it holds none.
fn user(s: &Session, page: u32, id: u32, row: &str) -> String {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"));
    let addr = CellAddr::in_row("User", None, RowKey::name(row), "Value");
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &addr).unwrap_or_else(|| panic!("no User.{row}"));
    found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default()
}

fn tag(s: &Session, id: u32) -> String {
    user(s, 1, id, "PEComponentTag")
}

fn report(s: &mut Session, id: &str) -> Value {
    run(s, "report.run", json!({"report": id}))
}

fn keys(answer: &Value) -> Vec<&str> {
    answer["columns"].as_array().unwrap().iter().map(|c| c["key"].as_str().unwrap()).collect()
}

fn labels(answer: &Value) -> Vec<&str> {
    answer["columns"].as_array().unwrap().iter().map(|c| c["label"].as_str().unwrap()).collect()
}

/// The text of each member of the table `table` placed on page `page`, empty for a member with no text: the frame, then the heading row, then each row.
fn member_texts(s: &Session, page: u32, table: u32) -> Vec<String> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page), table).unwrap();
    let members = &doc.shape(&at).unwrap().children;
    members
        .iter()
        .map(|m| {
            m.text
                .as_ref()
                .map(|t| t.parts.iter().filter_map(|p| if let TextPart::Chars(c) = p { Some(c.to_string()) } else { None }).collect::<String>())
                .unwrap_or_default()
        })
        .collect()
}

/// The cells of the column `key`, row by row.
fn column(answer: &Value, key: &str) -> Vec<String> {
    let at = keys(answer).iter().position(|k| *k == key).unwrap_or_else(|| panic!("no column {key} in {}", answer["columns"]));
    answer["rows"].as_array().unwrap().iter().map(|r| r[at].as_str().unwrap().to_owned()).collect()
}

// ------------------------------------------------------------------------------------------------------------------------------- fault 1: empty data

/// Every string row of every process master is empty on drop: none holds the words `0.0000`.
#[test]
fn every_process_master_drops_with_its_text_rows_empty() {
    let mut wrong = Vec::new();
    let mut read = 0_usize;
    for stencil in STENCILS {
        let mut s = drawing();
        // `stencil.list` gives the masters of the stencils that are open.
        run(&mut s, "stencil.open", json!({"id": stencil}));
        let listed = run(&mut s, "stencil.list", json!({}));
        let found = listed["stencils"].as_array().unwrap().iter().find(|e| e["id"] == stencil).unwrap_or_else(|| panic!("{stencil} is not listed"));
        let masters: Vec<String> = found["masters"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_owned()).collect();
        for (n, master) in masters.iter().enumerate() {
            let id = drop(&mut s, master, u32::try_from(n % 60).unwrap());
            let fields = run(&mut s, "shapedata.list", json!({"id": id, "page": 1, "hidden": true}));
            for field in fields["fields"].as_array().unwrap() {
                if field["type"] != "string" {
                    continue;
                }
                read += 1;
                if field["value"] != "" || field["shown"] != "" {
                    wrong.push(format!("{master} {}: value {}, shown {}", field["row"], field["value"], field["shown"]));
                }
            }
        }
    }
    assert!(read > 500, "the sweep read the data rows of the process masters: {read}");
    assert!(wrong.is_empty(), "{} text rows are not empty, the first: {:?}", wrong.len(), &wrong[..wrong.len().min(5)]);
}

#[test]
fn the_valve_list_of_dropped_valves_shows_empty_data_cells() {
    let mut s = drawing();
    drop(&mut s, GATE, 0);
    drop(&mut s, GLOBE, 1);
    let answer = report(&mut s, "valve-list");
    for key in ["description", "line_size", "valve_class", "manufacturer", "model"] {
        assert_eq!(column(&answer, key), ["", ""], "{key}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- fault 2: tags

/// The number row of shape `id` of page 1 as it shows: `0` while the shape holds its master's.
fn number(s: &mut Session, id: u32) -> String {
    let cell = run(s, "sheet.cell", json!({"id": id, "page": 1, "cell": "User.PETagNumber.Value"}));
    cell["shown"].as_str().unwrap_or_else(|| panic!("no shown number in {cell}")).to_owned()
}

/// A person or a file gives shape `id` of page 1 a tag and its number.
fn give_tag(s: &mut Session, id: u32, text: &str, number: u32) {
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "User.PEComponentTag.Value", "formula": format!("\"{text}\"")}));
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "User.PETagNumber.Value", "formula": number.to_string()}));
}

/// The valve letter, as the census read it: a valve that arrives keeps its master's tag and holds no number of its own. In one drawing, two Gate valves dropped, one pasted, one
/// duplicated, a Globe valve and a Check valve each hold `V-0` and the number 0, and a drop on another page does too.
#[test]
fn a_valve_keeps_its_masters_tag_on_every_way_in() {
    let mut s = drawing();
    let first = drop(&mut s, GATE, 0);
    let second = drop(&mut s, GATE, 1);
    run(&mut s, "edit.copy", json!({"ids": [first], "page": 1}));
    let pasted = ids(&run(&mut s, "edit.paste", json!({"page": 1})))[0];
    let twin = ids(&run(&mut s, "shape.duplicate", json!({"ids": [second], "page": 1})))[0];
    let globe = drop(&mut s, GLOBE, 2);
    let check = drop(&mut s, CHECK, 3);
    for id in [first, second, pasted, twin, globe, check] {
        assert_eq!(tag(&s, id), "V-0", "shape {id}");
        assert_eq!(number(&mut s, id), "0", "shape {id}");
    }
    let page = add_page(&mut s);
    let there = drop_at(&mut s, GATE, page, 2.0, 2.0);
    assert_eq!(user(&s, page, there, "PEComponentTag"), "V-0");
}

/// A copy of a valve holds the tag and the number its source holds, whatever other shape holds them: a paste (twice), a duplicate, a duplicate of two valves at once, a cut valve pasted back,
/// and a paste on another page.
#[test]
fn a_copy_of_a_valve_keeps_the_tag_and_number_of_its_source() {
    let mut s = drawing();
    let source = drop(&mut s, GATE, 0);
    give_tag(&mut s, source, "V-3", 3);
    run(&mut s, "edit.copy", json!({"ids": [source], "page": 1}));
    let pasted = ids(&run(&mut s, "edit.paste", json!({"page": 1})))[0];
    let again = ids(&run(&mut s, "edit.paste", json!({"page": 1})))[0];
    let twin = ids(&run(&mut s, "shape.duplicate", json!({"ids": [source], "page": 1})))[0];
    for id in [source, pasted, again, twin] {
        assert_eq!((tag(&s, id), number(&mut s, id)), ("V-3".to_owned(), "3".to_owned()), "shape {id}");
    }

    let other = drop(&mut s, GLOBE, 1);
    give_tag(&mut s, other, "V-7", 7);
    let both = ids(&run(&mut s, "shape.duplicate", json!({"ids": [source, other], "page": 1})));
    let mut tags: Vec<String> = both.iter().map(|id| tag(&s, *id)).collect();
    tags.sort();
    assert_eq!(tags, ["V-3", "V-7"], "two copies at once keep one tag each");

    run(&mut s, "edit.cut", json!({"ids": [twin], "page": 1}));
    let back = ids(&run(&mut s, "edit.paste", json!({"page": 1})))[0];
    assert_eq!((tag(&s, back), number(&mut s, back)), ("V-3".to_owned(), "3".to_owned()));

    run(&mut s, "edit.copy", json!({"ids": [other], "page": 1}));
    let page = add_page(&mut s);
    let there = ids(&run(&mut s, "edit.paste", json!({"page": page})))[0];
    assert_eq!(user(&s, page, there, "PEComponentTag"), "V-7");
    assert_eq!([tag(&s, source), tag(&s, other)], ["V-3", "V-7"], "the sources keep theirs");
}

/// Each drop of another letter takes the next number of its class's letter, one run of numbers to a letter, and a valve dropped among them takes none and leaves their run as it was.
#[test]
fn each_other_dropped_component_takes_the_next_number_of_its_letter() {
    let mut s = drawing();
    let first_valve = drop(&mut s, GATE, 0);
    let vessel = drop(&mut s, VESSEL, 3);
    let pipeline = drop(&mut s, PIPELINE, 4);
    let second_valve = drop(&mut s, GLOBE, 1);
    let indicator = drop(&mut s, INDICATOR, 5);
    let signal = drop(&mut s, SIGNAL, 6);
    let second = drop(&mut s, VESSEL, 7);
    assert_eq!([first_valve, second_valve].map(|id| tag(&s, id)), ["V-0", "V-0"]);
    assert_eq!([vessel, pipeline, indicator, signal, second].map(|id| tag(&s, id)), ["E-1", "P-1", "I-1", "S-1", "E-2"]);
    assert_eq!([vessel, second].map(|id| user(&s, 1, id, "PETagNumber")), ["1", "2"]);
    assert!(!keys(&report(&mut s, "valve-list")).contains(&"tag"), "the Valve list has no Tag column");
    // The three lists have no Tag column: a shape with no text is listed by its tag.
    assert_eq!(column(&report(&mut s, "equipment-list"), "text"), ["E-1", "E-2"]);
    assert_eq!(column(&report(&mut s, "pipeline-list"), "text"), ["P-1"]);
    assert_eq!(column(&report(&mut s, "instrument-list"), "text"), ["I-1"]);
}

/// A number is the drawing's, not the page's; a drop's number is undone with the drop.
#[test]
fn the_numbers_run_over_every_page_and_undo_takes_one_back_with_its_drop() {
    let mut s = drawing();
    let first = drop(&mut s, VESSEL, 0);
    let page = add_page(&mut s);
    let there = drop_at(&mut s, VESSEL, page, 2.0, 2.0);
    assert_eq!(tag(&s, first), "E-1");
    assert_eq!(user(&s, page, there, "PEComponentTag"), "E-2");
    run(&mut s, "edit.undo", json!({}));
    let again = drop_at(&mut s, VESSEL, page, 2.0, 2.0);
    assert_eq!(user(&s, page, again, "PEComponentTag"), "E-2", "the number the undone drop held is free again");
}

/// A copy of another letter takes a new number, whether it was pasted or duplicated; a shape cut and pasted keeps the number it left free.
#[test]
fn a_copy_takes_a_new_number_and_a_cut_shape_keeps_its_own() {
    let mut s = drawing();
    let first = drop(&mut s, VESSEL, 0);
    let second = drop(&mut s, VESSEL, 1);
    let twin = ids(&run(&mut s, "shape.duplicate", json!({"ids": [first], "page": 1})))[0];
    assert_eq!(tag(&s, twin), "E-3");
    run(&mut s, "edit.copy", json!({"ids": [second], "page": 1}));
    let pasted = ids(&run(&mut s, "edit.paste", json!({"page": 1})))[0];
    assert_eq!(tag(&s, pasted), "E-4");
    assert_eq!([tag(&s, first), tag(&s, second)], ["E-1", "E-2"], "the originals keep theirs");
    run(&mut s, "edit.cut", json!({"ids": [twin], "page": 1}));
    let back = ids(&run(&mut s, "edit.paste", json!({"page": 1})))[0];
    assert_eq!(tag(&s, back), "E-3", "its number was free");
    let both = ids(&run(&mut s, "shape.duplicate", json!({"ids": [first, second], "page": 1})));
    let mut tags: Vec<String> = both.iter().map(|id| tag(&s, *id)).collect();
    tags.sort();
    assert_eq!(tags, ["E-5", "E-6"], "two copies at once take two numbers");
}

/// A valve dropped on a pipeline splits it: the new piece of pipeline takes a number of its own, and the valve takes none.
#[test]
fn a_pipeline_split_by_a_valve_numbers_the_new_piece_and_not_the_valve() {
    let mut s = drawing();
    let pipe = drop_at(&mut s, PIPELINE, 1, 4.0, 4.0);
    run(&mut s, "connector.style", json!({"style": "straight", "ids": [pipe]}));
    let answer = run(&mut s, "shape.drop", json!({"master": GATE, "page": 1, "x": 4.0, "y": 4.0}));
    let added = u32::try_from(answer["split"]["added"].as_u64().unwrap_or_else(|| panic!("no split: {answer}"))).unwrap();
    let valve = made_id(&answer);
    assert_eq!([tag(&s, pipe), tag(&s, added), tag(&s, valve)], ["P-1", "P-2", "V-0"]);
    assert_eq!(number(&mut s, valve), "0");
}

// ------------------------------------------------------------------------------------------------------------------------------- the Valve list's six columns

const VALVE_KEYS: [&str; 6] = ["text", "description", "line_size", "valve_class", "manufacturer", "model"];
const VALVE_LABELS: [&str; 6] = ["Displayed Text", "Description", "Line Size", "Valve Class", "Manufacturer", "Model"];

/// The Valve list, read: on a US drawing with four Gate valves, a Globe valve and a Check valve the list's columns are Displayed Text, Description, Line Size, Valve Class,
/// Manufacturer and Model, in that order, and its six rows hold an empty Displayed Text and empty data cells (no dash); there is no Tag column and no Valve type column.
#[test]
fn the_valve_list_has_the_six_columns_of_the_reference_in_its_order() {
    let mut s = us_drawing();
    for at in 0..4 {
        drop(&mut s, GATE, at);
    }
    drop(&mut s, GLOBE, 4);
    drop(&mut s, CHECK, 5);
    let answer = report(&mut s, "valve-list");
    assert_eq!(answer["matched"], 6, "{answer}");
    assert_eq!(keys(&answer), VALVE_KEYS, "{answer}");
    assert_eq!(labels(&answer), VALVE_LABELS, "{answer}");
    let rows = answer["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 6);
    for row in rows {
        assert_eq!(
            row.as_array().unwrap().iter().map(|c| c.as_str().unwrap()).collect::<Vec<_>>(),
            ["", "", "", "", "", ""],
            "an empty field stays empty: {answer}"
        );
    }
    assert_eq!(column(&answer, "text"), [""; 6], "Displayed Text is there although no valve has text");
}

/// `report.list` gives the same six columns and the same labels; the description names them.
#[test]
fn report_list_gives_the_valve_list_its_six_columns() {
    let mut s = us_drawing();
    let listed = run(&mut s, "report.list", json!({}));
    let valve = listed["reports"].as_array().unwrap().iter().find(|r| r["id"] == "valve-list").unwrap();
    let columns = valve["columns"].as_array().unwrap();
    assert_eq!(columns.iter().map(|c| c["key"].as_str().unwrap()).collect::<Vec<_>>(), VALVE_KEYS);
    assert_eq!(columns.iter().map(|c| c["label"].as_str().unwrap()).collect::<Vec<_>>(), VALVE_LABELS);
    let words = valve["description"].as_str().unwrap();
    assert!(words.contains("displayed text") && !words.contains("tag") && !words.contains("valve type"), "{words}");
}

/// The census's other three lists: the Equipment list on a pump has Displayed Text, Description, Manufacturer, Material and Model, no Tag column, and the pump's tag in Displayed Text;
/// `report.list` gives the three lists' keys and labels as read (the Pipeline list's Quantity and the Instrument list's Connection Size and Service among them).
#[test]
fn the_other_process_lists_have_the_columns_of_the_reference_in_its_order() {
    let mut s = us_drawing();
    drop(&mut s, PUMP, 0);
    let answer = report(&mut s, "equipment-list");
    assert_eq!(answer["matched"], 1, "{answer}");
    assert_eq!(keys(&answer), ["text", "description", "manufacturer", "material", "model"], "{answer}");
    assert_eq!(labels(&answer), ["Displayed Text", "Description", "Manufacturer", "Material", "Model"], "{answer}");
    assert_eq!(answer["rows"][0].as_array().unwrap().iter().map(|c| c.as_str().unwrap()).collect::<Vec<_>>(), ["E-1", "", "", "", ""], "{answer}");
    let listed = run(&mut s, "report.list", json!({}));
    let definition = |id: &str| -> (Vec<String>, Vec<String>) {
        let r = listed["reports"].as_array().unwrap().iter().find(|r| r["id"] == id).unwrap();
        let of = |what: &str| r["columns"].as_array().unwrap().iter().map(|c| c[what].as_str().unwrap().to_owned()).collect::<Vec<_>>();
        (of("key"), of("label"))
    };
    let owned = |words: &[&str]| words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        definition("equipment-list"),
        (
            owned(&["text", "description", "manufacturer", "material", "model"]),
            owned(&["Displayed Text", "Description", "Manufacturer", "Material", "Model"])
        )
    );
    assert_eq!(
        definition("pipeline-list"),
        (
            owned(&["text", "description", "line_size", "schedule", "design_pressure", "design_temperature", "quantity"]),
            owned(&["Displayed Text", "Description", "Line Size", "Schedule", "Design Pressure", "Design Temperature", "Quantity"])
        )
    );
    assert_eq!(
        definition("instrument-list"),
        (
            owned(&["text", "description", "connection_size", "service", "manufacturer", "model"]),
            owned(&["Displayed Text", "Description", "Connection Size", "Service", "Manufacturer", "Model"])
        )
    );
}

// ------------------------------------------------------------------------------------------------------------------------------- the Text column

/// A Valve list placed on the page shows the six headings in the order the reference's shows them, and leaves an empty field blank (no dash).
#[test]
fn a_valve_list_placed_on_the_page_has_the_six_headings_and_blank_empty_fields() {
    let mut s = us_drawing();
    drop(&mut s, GATE, 0);
    let table = made_id(&run(&mut s, "report.run", json!({"report": "valve-list", "place": true})));
    let words = member_texts(&s, 1, table);
    assert_eq!(words.len(), 1 + 2 * VALVE_KEYS.len(), "the frame, the heading row and one row: {words:?}");
    assert_eq!(words[1..=VALVE_KEYS.len()].to_vec(), VALVE_LABELS, "{words:?}");
    assert!(words[0].is_empty(), "the frame holds no text");
    assert!(words[1 + VALVE_KEYS.len()..].iter().all(String::is_empty), "an empty field is blank, with no dash: {words:?}");
}

/// The Valve list's Displayed Text column is there with no text on any valve and with text on one, in the answer, the placed table and the CSV file, always first.
#[test]
fn the_valve_lists_displayed_text_is_always_there_and_first() {
    let mut s = us_drawing();
    let first = drop(&mut s, GATE, 0);
    drop(&mut s, GLOBE, 1);
    let bare = report(&mut s, "valve-list");
    assert_eq!(keys(&bare), VALVE_KEYS);
    assert!(bare["rows"].as_array().unwrap().iter().all(|r| r.as_array().unwrap().len() == VALVE_KEYS.len()), "{bare}");

    let dir = Dir::new();
    let path = dir.path("bare.csv");
    run(&mut s, "report.export", json!({"report": "valve-list", "path": path}));
    let file = std::fs::read_to_string(&path).unwrap();
    assert!(file.trim_start_matches('\u{feff}').starts_with("Displayed Text,Description,Line Size,Valve Class,Manufacturer,Model"), "{file}");

    let placed = run(&mut s, "report.run", json!({"report": "valve-list", "place": true}));
    let table = made_id(&placed);
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), table).unwrap();
    assert_eq!(
        doc.shape(&at).unwrap().children.len(),
        1 + VALVE_KEYS.len() * 3,
        "the frame, the heading row and two rows, Displayed Text among the cells"
    );

    run(&mut s, "shape.set_text", json!({"id": first, "page": 1, "text": "Inlet"}));
    let said = report(&mut s, "valve-list");
    assert_eq!(keys(&said), VALVE_KEYS, "the same six columns with text on a valve");
    assert_eq!(column(&said, "text"), ["Inlet", ""]);
    let path = dir.path("said.csv");
    run(&mut s, "report.export", json!({"report": "valve-list", "path": path}));
    let file = std::fs::read_to_string(&path).unwrap();
    assert!(file.trim_start_matches('\u{feff}').starts_with("Displayed Text,Description,"), "{file}");
    assert!(file.contains("Inlet,"), "{file}");
}

/// Provisional: the Equipment list's Displayed Text is the shape's text, or its component tag where it has none, in the answer, the placed table and the CSV file; the column is always there.
#[test]
fn the_equipment_lists_displayed_text_is_the_text_or_else_the_tag() {
    let mut s = us_drawing();
    let first = drop(&mut s, VESSEL, 0);
    drop(&mut s, VESSEL, 1);
    let bare = report(&mut s, "equipment-list");
    let wanted = ["text", "description", "manufacturer", "material", "model"];
    assert_eq!(keys(&bare), wanted);
    assert_eq!(column(&bare, "text"), ["E-1", "E-2"]);
    assert!(bare["rows"].as_array().unwrap().iter().all(|r| r.as_array().unwrap().len() == wanted.len()), "{bare}");

    let dir = Dir::new();
    let path = dir.path("bare.csv");
    run(&mut s, "report.export", json!({"report": "equipment-list", "path": path}));
    let file = std::fs::read_to_string(&path).unwrap();
    assert!(file.trim_start_matches('\u{feff}').starts_with("Displayed Text,Description,Manufacturer,Material,Model"), "{file}");
    assert!(file.contains("E-1,") && file.contains("E-2,"), "{file}");

    let placed = run(&mut s, "report.run", json!({"report": "equipment-list", "place": true}));
    let table = made_id(&placed);
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), table).unwrap();
    assert_eq!(doc.shape(&at).unwrap().children.len(), 1 + wanted.len() * 3, "the frame, the heading row and two rows");

    run(&mut s, "shape.set_text", json!({"id": first, "page": 1, "text": "Tank"}));
    let said = report(&mut s, "equipment-list");
    assert_eq!(keys(&said), wanted, "the same five columns with text on a shape");
    assert_eq!(column(&said, "text"), ["Tank", "E-2"], "its own text wins over its tag");
}

/// The Pipeline and Instrument lists: Displayed Text first, a pipeline's Quantity is 1 for each row, and a list that matches nothing names every column.
#[test]
fn the_pipeline_and_instrument_lists_have_displayed_text_first_and_a_list_with_no_match_names_every_column() {
    let mut s = us_drawing();
    drop(&mut s, VESSEL, 0);
    drop(&mut s, PIPELINE, 1);
    drop(&mut s, INDICATOR, 2);
    let pipes = report(&mut s, "pipeline-list");
    assert_eq!(pipes["matched"], 1, "{pipes}");
    assert_eq!(keys(&pipes), ["text", "description", "line_size", "schedule", "design_pressure", "design_temperature", "quantity"]);
    assert_eq!(column(&pipes, "text"), ["P-1"]);
    assert_eq!(column(&pipes, "quantity"), ["1"], "one row for one pipeline");
    let instruments = report(&mut s, "instrument-list");
    assert_eq!(instruments["matched"], 1, "{instruments}");
    assert_eq!(keys(&instruments), ["text", "description", "connection_size", "service", "manufacturer", "model"]);
    assert_eq!(column(&instruments, "text"), ["I-1"]);
    for key in ["description", "connection_size", "service", "manufacturer", "model"] {
        assert_eq!(column(&instruments, key), [""], "{key}: an empty field stays empty");
    }
    // A list that matches nothing names all its columns.
    let empty = us_drawing().execute("report.run", &json!({"report": "valve-list"})).unwrap();
    assert_eq!(keys(&empty), VALVE_KEYS);
    let empty = us_drawing().execute("report.run", &json!({"report": "pipeline-list"})).unwrap();
    assert_eq!(keys(&empty).len(), 7);
}

/// All pages: every list's file has Displayed Text, with or without text on a shape.
#[test]
fn the_csv_of_every_page_has_displayed_text_whether_or_not_a_shape_has_text() {
    let mut s = us_drawing();
    drop(&mut s, VESSEL, 0);
    drop(&mut s, GATE, 1);
    let page = add_page(&mut s);
    let there = drop_at(&mut s, VESSEL, page, 2.0, 2.0);
    let valve = drop_at(&mut s, GATE, page, 4.0, 2.0);
    let dir = Dir::new();
    let head = |s: &mut Session, name: &str, list: &str| {
        let path = dir.path(name);
        run(s, "report.export", json!({"report": list, "path": path, "scope": "all"}));
        std::fs::read_to_string(&path).unwrap().trim_start_matches('\u{feff}').lines().next().unwrap().to_owned()
    };
    assert_eq!(head(&mut s, "e1.csv", "equipment-list"), "Page,Displayed Text,Description,Manufacturer,Material,Model");
    assert_eq!(head(&mut s, "v1.csv", "valve-list"), "Page,Displayed Text,Description,Line Size,Valve Class,Manufacturer,Model");
    run(&mut s, "shape.set_text", json!({"id": there, "page": page, "text": "Tank"}));
    run(&mut s, "shape.set_text", json!({"id": valve, "page": page, "text": "Outlet"}));
    assert_eq!(head(&mut s, "e2.csv", "equipment-list"), "Page,Displayed Text,Description,Manufacturer,Material,Model");
    assert_eq!(head(&mut s, "v2.csv", "valve-list"), "Page,Displayed Text,Description,Line Size,Valve Class,Manufacturer,Model");
}
