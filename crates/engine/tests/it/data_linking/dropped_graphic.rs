//! The data graphic of the shapes `data.create_shapes` makes from rows, through `Session::execute` as the control channel, the CLI and MCP call it
//! Census (2026-12-13) read a Progress bar for Price and Flags for Part on the
//! shapes rows of the columns Part, Qty, Due and Price made, with a red flag for Bolt, an orange one for Nut and a yellow one for Washer, in one data graphic "Data - Parts" whose items are the
//! icon set at Right and Top and then the bar at the default position: the rule behind them is the owner's ruling (a).

use std::sync::Arc;

use diacraft_doc::data_sets::ColumnType;
use diacraft_doc::{Owner, RowKey, SectionKey, Shape};
use diacraft_engine::Session;
use diacraft_engine::draw::data_graphic::definition::{Horizontal, Vertical};
use serde_json::{Value as Json, json};

use super::{graphics, ids_of, import, link_row, linked_to, no_graphics, rect, steps};
use crate::edit::doc;
use crate::{blank_session, check_session, run};

/// The census's data set: Part, Qty, Due and Price, with the rows Bolt, Nut and Washer.
fn parts(s: &mut Session) -> u32 {
    let columns = [("Part", ColumnType::String), ("Qty", ColumnType::Number), ("Due", ColumnType::Date), ("Price", ColumnType::Number)];
    let rows: [&[&str]; 3] = [&["Bolt", "12", "2026-03-01", "1.25"], &["Nut", "40", "2026-03-02", "0.75"], &["Washer", "7", "2026-03-03", "0.10"]];
    import(s, "Parts", &columns, &rows)
}

fn drop_rows(s: &mut Session, set: u32, rows: &[u32]) -> Json {
    run(s, "data.create_shapes", json!({"set": set, "rows": rows, "at": {"x": 2.0, "y": 6.0}}))
}

/// The data graphics of the drawing, as `data_graphic.list` shows them.
fn definitions(s: &mut Session) -> Vec<Json> {
    run(s, "data_graphic.list", json!({"page": 1}))["definitions"].as_array().unwrap().clone()
}

fn names(s: &mut Session) -> Vec<String> {
    definitions(s).iter().map(|d| d["name"].as_str().unwrap().to_owned()).collect()
}

/// The name of the data graphic of the drawing that shape `shape` has.
fn name_on(s: &mut Session, shape: u32) -> Option<String> {
    let listed = run(s, "data_graphic.list", json!({"page": 1}));
    let shapes = listed["shapes"].as_array().unwrap();
    shapes.iter().find(|h| h["shape"] == json!(shape)).and_then(|h| h["definition"].as_str().map(str::to_owned))
}

fn shape_of(s: &Session, id: u32) -> Arc<Shape> {
    let d = doc(s);
    d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap().clone()
}

/// Where the bar of an item starts and ends.
fn ends_of(item: &Json) -> (&str, &str) {
    (item["details"]["Minimum Value"].as_str().unwrap(), item["details"]["Maximum Value"].as_str().unwrap())
}

/// The operator of a rule as `data_graphic.list` shows it, and how many operands it has.
fn rule_of(rule: &Json) -> (&str, usize) {
    (rule["operator"].as_str().unwrap(), rule["operands"].as_array().map_or(0, Vec::len))
}

/// The number of the icon the icon set member of shape `id` shows, counted from 0 (-1 for none).
fn flag_on(s: &Session, id: u32) -> Option<String> {
    let host = shape_of(s, id);
    host.children.iter().find_map(|member| {
        let number = member.sheet.section(&SectionKey::new("User", None))?.row(&RowKey::name("msvCalloutIconNumber"))?.cells.get("Value")?;
        number.value.as_ref().map(|v| v.text().to_owned())
    })
}

/// Census and the owner's ruling (a): rows dropped on the page make shapes that share one data graphic, Flags of Part and a Progress bar of Price, in the drop's own step.
#[test]
fn rows_dropped_on_the_page_show_flags_of_the_first_text_and_a_progress_bar_of_the_last_number() {
    let mut s = blank_session();
    let set = parts(&mut s);
    let before = steps(&s);
    let answer = drop_rows(&mut s, set, &[1, 2, 3]);
    let ids = ids_of(&answer);
    assert_eq!(answer["graphics"], json!(ids), "{answer}");
    assert_eq!(steps(&s), before + 1, "one step");
    assert!(graphics(&mut s).is_empty(), "no design of DiaCraft's own");
    assert_eq!(names(&mut s), ["Data - Parts"], "one data graphic for the three");
    for &id in &ids {
        assert_eq!(name_on(&mut s, id).as_deref(), Some("Data - Parts"));
    }
    let made = definitions(&mut s).remove(0);
    let items = made["items"].as_array().unwrap();
    let said: Vec<[&str; 3]> = items.iter().map(|i| ["type", "style", "field"].map(|key| i[key].as_str().unwrap())).collect();
    assert_eq!(said, [["icon_set", "Flags", "{Part}"], ["data_bar", "Progress bar", "{Price}"]], "{made}");
    let place = json!([Horizontal::Right.value(), Vertical::Top.value()]);
    assert_eq!((items[0]["use_default_position"].clone(), json!([items[0]["horizontal"], items[0]["vertical"]])), (json!(false), place), "{made}");
    assert_eq!(items[1]["use_default_position"], json!(true), "{made}");
    assert_eq!(made["default_position"], json!({"horizontal": Horizontal::FarRight.value(), "vertical": Vertical::Middle.value()}), "{made}");
    assert_eq!(ends_of(&items[1]), ("0", "2"), "from 0 to the greatest price, 1.25, rounded up");
    // The rules as the census read them: a rule for each value of Part in the order of the rows, and the rest [Not Used].
    let rules: Vec<(&str, usize)> = items[0]["rules"].as_array().unwrap().iter().map(rule_of).collect();
    assert_eq!(rules, [("equals", 1), ("equals", 1), ("equals", 1), ("not_used", 0), ("not_used", 0)], "{made}");
    for (rule, part) in items[0]["rules"].as_array().unwrap().iter().zip(["Bolt", "Nut", "Washer"]) {
        assert!(rule["operands"][0].to_string().contains(part), "{rule} is for {part}");
    }
    let flags: Vec<String> = ids.iter().map(|&id| flag_on(&s, id).unwrap()).collect();
    assert_eq!(flags, ["0", "1", "2"], "the first three icons of Flags: red for Bolt, orange for Nut and yellow for Washer");
    check_session(&s).unwrap();

    run(&mut s, "edit.undo", json!({}));
    assert!(names(&mut s).is_empty(), "Undo takes the data graphic with the shapes");
    assert!(linked_to(&mut s, set, 1).is_empty());
}

#[test]
fn a_later_drop_uses_the_data_graphic_the_drawing_has_and_leaves_one_that_was_changed_alone() {
    let mut s = blank_session();
    let set = parts(&mut s);
    drop_rows(&mut s, set, &[1]);
    let again = ids_of(&drop_rows(&mut s, set, &[2]));
    assert_eq!(names(&mut s), ["Data - Parts"], "the same data graphic");
    assert_eq!(name_on(&mut s, again[0]).as_deref(), Some("Data - Parts"));

    run(&mut s, "data_graphic.define", json!({"name": "Data - Parts", "items": [{"type": "text", "field": "{Part}"}]}));
    let third = ids_of(&drop_rows(&mut s, set, &[3]));
    assert_eq!(names(&mut s), ["Data - Parts", "Data - Parts 2"], "the person's stays as it is");
    assert_eq!(name_on(&mut s, third[0]).as_deref(), Some("Data - Parts 2"));
}

/// Census: a row another shape of the page is linked to gives the new shape that shape's data graphic.
#[test]
fn a_row_already_linked_gives_the_graphic_of_its_shape() {
    let mut s = blank_session();
    let set = parts(&mut s);
    let held = rect(&mut s, 8.0);
    link_row(&mut s, set, 1, &[held]);
    run(&mut s, "data_graphic.define", json!({"name": "Mine", "items": [{"type": "text", "field": "{Part}"}]}));
    run(&mut s, "data_graphic.apply", json!({"graphic": "Mine", "ids": [held]}));
    let ids = ids_of(&drop_rows(&mut s, set, &[1, 2]));
    assert_eq!(name_on(&mut s, ids[0]).as_deref(), Some("Mine"), "Bolt's");
    assert_eq!(name_on(&mut s, ids[1]).as_deref(), Some("Data - Parts"), "no shape shows Nut yet");
}

#[test]
fn a_drawing_that_says_no_gets_no_graphic_and_neither_do_columns_with_nothing_to_show() {
    let mut s = blank_session();
    let set = parts(&mut s);
    no_graphics(&mut s);
    let answer = drop_rows(&mut s, set, &[1]);
    assert_eq!((answer["graphics"].clone(), names(&mut s)), (json!([]), vec![]), "Apply after Linking Data is off");

    let mut s = blank_session();
    let dates = import(&mut s, "Dates", &[("Due", ColumnType::Date)], &[&["2026-03-01"]]);
    let answer = drop_rows(&mut s, dates, &[1]);
    assert_eq!((answer["graphics"].clone(), names(&mut s)), (json!([]), vec![]), "a date has no item");
    assert!(answer.get("notes").is_none(), "{answer}");
}

/// Only shown columns count, by the names they show; a text column alone gives Flags, a number column alone a bar; and a sixth value shows no flag.
#[test]
fn the_items_follow_the_columns_that_show() {
    let kinds = |s: &mut Session| -> Vec<(Json, Json)> {
        definitions(s)[0]["items"].as_array().unwrap().iter().map(|i| (i["style"].clone(), i["field"].clone())).collect()
    };
    let mut s = blank_session();
    let set = parts(&mut s);
    run(&mut s, "data.columns", json!({"set": set, "column": "Price", "visible": false}));
    run(&mut s, "data.columns", json!({"set": set, "column": "Part", "display_name": "Item"}));
    drop_rows(&mut s, set, &[2]);
    assert_eq!(kinds(&mut s), [(json!("Flags"), json!("{Item}")), (json!("Progress bar"), json!("{Qty}"))]);

    let mut s = blank_session();
    let rows: Vec<[&str; 1]> = ["a", "b", "a", "", "c", "d", "e", "f"].map(|v| [v]).to_vec();
    let rows: Vec<&[&str]> = rows.iter().map(|r| &r[..]).collect();
    let set = import(&mut s, "Letters", &[("Letter", ColumnType::String)], &rows);
    let ids = ids_of(&drop_rows(&mut s, set, &[1, 2, 3, 4, 5, 6, 7, 8]));
    assert_eq!(kinds(&mut s), [(json!("Flags"), json!("{Letter}"))]);
    let flags: Vec<String> = ids.iter().map(|&id| flag_on(&s, id).unwrap()).collect();
    assert_eq!(flags, ["0", "1", "0", "-1", "2", "3", "4", "-1"], "blank and the sixth value show none");

    let mut s = blank_session();
    let set = import(&mut s, "Sums", &[("Sum", ColumnType::Currency)], &[&["12.5"]]);
    drop_rows(&mut s, set, &[1]);
    assert_eq!(kinds(&mut s), [(json!("Progress bar"), json!("{Sum}"))]);
}

/// The bar ends at the column's greatest value rounded up to a whole number, and at 100 for a column with nothing above 0 (ours: the census read 0 to 2 for a greatest value of 1.25).
#[test]
fn the_bar_ends_at_the_greatest_value_rounded_up() {
    for (values, end) in [
        (["40", "12", "7"], "40"),
        (["99.01", "", "n/a"], "100"),
        (["0.2", "-5", "0"], "1"),
        (["-5", "0", ""], "100"),
        (["1e9", "2", "3"], "1000000000"),
    ] {
        let mut s = blank_session();
        let rows: Vec<&[&str]> = values.iter().map(std::slice::from_ref).collect();
        let set = import(&mut s, "Sums", &[("Sum", ColumnType::Number)], &rows);
        drop_rows(&mut s, set, &[1, 2, 3]);
        assert_eq!(ends_of(&definitions(&mut s)[0]["items"][0]), ("0", end), "{values:?}");
    }
}

/// More rows than one call of a data graphic takes: every shape gets it.
#[test]
fn three_hundred_rows_dropped_at_once_all_get_the_data_graphic() {
    let mut s = blank_session();
    let rows: Vec<[&str; 2]> = vec![["a", "5"]; 300];
    let rows: Vec<&[&str]> = rows.iter().map(|r| &r[..]).collect();
    let set = import(&mut s, "Many", &[("Key", ColumnType::String), ("Sum", ColumnType::Number)], &rows);
    let all: Vec<u32> = (1..=300).collect();
    let answer = drop_rows(&mut s, set, &all);
    assert_eq!(answer["graphics"], answer["ids"]);
    assert_eq!(names(&mut s), ["Data - Many"]);
}
