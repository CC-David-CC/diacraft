//! Color by Value in the saved form: the `visDGColorItem` row of a
//! definition, read and written, and the rows of the host. The commands are called through `Session::execute`; a master as a reference file holds it is built in the test.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Master, RawAttrs, RowKey, SectionKey, Shape, ShapeType, Sheet, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::data_graphic::definition::{self, ColoringMethod, ItemType, Matches};
use serde_json::{Value as Json, json};

use super::{doc, shape, user_of, value};
use crate::edit::drop_shape;
use crate::{blank_session, check_session, run};

const OFF_FILL: &str = "Theme(RGB(191, 64, 64))";
const ON_FILL: &str = "Theme(RGB(191, 159, 64))";

// ---- reading the rows ----------------------------------------------------------------------------------------------------------

fn text_of(cell: &Cell) -> String {
    cell.value.as_ref().map_or_else(String::new, |v| v.text().to_owned())
}

fn user(sheet: &Sheet, row: &str) -> Option<String> {
    sheet.section(&SectionKey::new("User", None))?.row(&RowKey::name(row))?.cells.get("Value").map(text_of)
}

fn user_rows(sheet: &Sheet) -> Vec<String> {
    sheet
        .section(&SectionKey::new("User", None))
        .map_or_else(Vec::new, |s| s.rows.iter().filter_map(|r| r.name.as_deref().map(str::to_owned)).collect())
}

/// The formula of a direct cell or of a `User` row; empty for none.
fn formula_of(sheet: &Sheet, row: Option<&str>, cell: &str) -> String {
    let found = match row {
        Some(row) => sheet.section(&SectionKey::new("User", None)).and_then(|s| s.row(&RowKey::name(row))).and_then(|r| r.cells.get("Value")),
        None => sheet.cell(cell),
    };
    match found.map(|c| &c.formula) {
        Some(FormulaSlot::Local(f)) => f.source.to_string(),
        _ => String::new(),
    }
}

fn named<'a>(d: &'a Document, name: &str) -> &'a Master {
    let found: Vec<&Master> = d.masters.iter().map(|m| &**m).filter(|m| m.name_u.as_deref() == Some(name)).collect();
    assert_eq!(found.len(), 1, "one master called {name}");
    found[0]
}

fn top(master: &Master) -> &Shape {
    master.shapes.get(0).expect("a top shape")
}

/// The `visDGColorItem` rows of a master's top group: name and text.
fn colour_rows(master: &Master) -> Vec<(String, String)> {
    let group = top(master);
    user_rows(&group.sheet)
        .into_iter()
        .filter(|n| n.starts_with("visDGColorItem"))
        .map(|n| {
            let text = user(&group.sheet, &n).unwrap_or_default();
            (n, text)
        })
        .collect()
}

// ---- a master as the reference saves it -----------------------------------------------------------------------------------------

fn string(value: &str) -> Cell {
    Cell::constant(Value::from_text(value)).with_unit("STR")
}

fn bare(value: &str) -> Cell {
    Cell::constant(Value::from_text(value))
}

fn put_row(sheet: &mut Sheet, row: &str, value: Cell) {
    sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name(row), "Value"), value).unwrap();
}

/// The text of for item 2 on `{Status}`: the rows Off and On with the two colours read, the text colour u.
fn colour_text() -> String {
    format!("2'{{Status}}'AD0('Off','{OFF_FILL}',u)('On','{ON_FILL}',u)R0")
}

/// A data graphic master whose top group holds the row `visDGColorItem1F9` of `text` and whose page sheet holds `visDGNextItemID` 3.
fn colour_master(text: &str) -> Master {
    let mut sheet = Sheet::default();
    for (row, value) in [("visUSEType", "1"), ("visDGVisible", "1"), ("visDGShowBorder", "0"), ("visDGHideText", "0"), ("visDGNextItemID", "3")] {
        put_row(&mut sheet, row, bare(value));
    }
    let mut group = Shape { kind: ShapeType::Group, ..Shape::new(5) };
    put_row(Arc::make_mut(&mut group.sheet), "visDGDefaultPos", Cell::with_formula("PNT(6,3)", Some(Value::from_text("PNT(6,3)"))).with_unit("PNT"));
    put_row(Arc::make_mut(&mut group.sheet), "visDGColorItem1F9", string(text));
    let mut raw = RawAttrs::new();
    for (key, value) in [("Hidden", "1"), ("MasterType", "2")] {
        raw.push(key, value);
    }
    let mut master = Master {
        id: 14,
        name: Some(Arc::from("Colours")),
        name_u: Some(Arc::from("Colours")),
        unique_id: Some(Arc::from("{0B0B0B0B-1111-2222-3333-444444444444}")),
        raw,
        sheet: Arc::new(sheet),
        ..Master::default()
    };
    master.edit_shapes(|list| list.push(Arc::new(group)));
    master
}

fn with_master(text: &str) -> Document {
    let mut d = Document::new_blank();
    d.add_master(colour_master(text)).unwrap();
    d
}

#[test]
fn a_reference_colour_row_is_read_whole_and_written_again_in_its_form() {
    let mut d = with_master(&colour_text());
    let found = definition::find(&d, "Colours").expect("a definition");
    assert_eq!(found.items.len(), 1);
    let item = &found.items[0];
    assert_eq!((item.kind, item.field.as_str(), item.coloring, item.number), (ItemType::ColorByValue, "{Status}", ColoringMethod::Unique, 2));
    let rows: Vec<(&Matches, &str, Option<&str>)> = item.assignments.iter().map(|a| (&a.matches, a.fill.as_str(), a.text_color.as_deref())).collect();
    assert_eq!(
        rows,
        [(&Matches::Value("Off".to_owned()), OFF_FILL, None), (&Matches::Value("On".to_owned()), ON_FILL, None)],
        "the rows in the order of the text, each fill as written and no text colour"
    );

    // Saved untouched, the row's text is the same, whatever else changes.
    let mut changed = found.clone();
    changed.hides_text = true;
    definition::put(&mut d, changed).unwrap();
    assert_eq!(colour_rows(named(&d, "Colours")), [("visDGColorItem1F9".to_owned(), colour_text())]);

    // A value changed writes the row again in the same form.
    let mut changed = definition::find(&d, "Colours").unwrap();
    changed.items[0].assignments[1].matches = Matches::Value("Ready".to_owned());
    definition::put(&mut d, changed).unwrap();
    let rows = colour_rows(named(&d, "Colours"));
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].1, format!("2'{{Status}}'AD0('Off','{OFF_FILL}',u)('Ready','{ON_FILL}',u)R0"));
    let again = definition::find(&d, "Colours").unwrap();
    assert_eq!(again.items[0].number, 2);

    // A fill chosen from DiaCraft's palette (RGB 10, 20, 30) writes the row again in the same form, that row's fill an RGB colour with no spaces.
    let mut changed = again;
    changed.items[0].assignments[0].fill = "#0a141e".to_owned();
    definition::put(&mut d, changed).unwrap();
    let master = named(&d, "Colours");
    let rows = colour_rows(master);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].1, format!("2'{{Status}}'AD0('Off','RGB(10,20,30)',u)('Ready','{ON_FILL}',u)R0"));
    assert!(
        user_rows(&top(master).sheet).iter().all(|n| !n.starts_with("DiaCraft")),
        "none of DiaCraft's own rows: {:?}",
        user_rows(&top(master).sheet)
    );
}

#[test]
fn a_colour_row_that_is_not_read_whole_is_listed_with_its_field_and_kept() {
    let whole = colour_text();
    let open = whole.trim_end_matches("R0").trim_end_matches(')').to_owned();
    let missing_end = whole.trim_end_matches("R0").to_owned();
    for text in [
        open,
        missing_end,
        whole.replace("AD0", "AD1"),
        whole.replace("',u)", "',3)"),
        whole.replacen('2', "x", 1),
        format!("{whole}extra"),
        whole.replace("'Off'", "'O'ff'"),
    ] {
        let mut d = with_master(&text);
        let found = definition::find(&d, "Colours").unwrap_or_else(|| panic!("a definition: {text}"));
        assert_eq!(found.items.len(), 1, "{text}");
        let item = &found.items[0];
        assert_eq!((item.kind, item.field.as_str()), (ItemType::ColorByValue, "{Status}"), "{text}");
        assert!(item.assignments.is_empty(), "no assignments for {text}");
        let mut changed = found.clone();
        changed.hides_text = true;
        definition::put(&mut d, changed).unwrap();
        assert_eq!(colour_rows(named(&d, "Colours")), [("visDGColorItem1F9".to_owned(), text.clone())], "kept as read");
    }
    // A number past the limit, and 0, are no number of an item.
    for text in [whole_with_number("1000000001"), whole_with_number("0")] {
        let d = with_master(&text);
        let found = definition::find(&d, "Colours").unwrap();
        assert!(found.items[0].assignments.is_empty(), "{text}");
    }
}

fn whole_with_number(number: &str) -> String {
    colour_text().replacen('2', number, 1)
}

// ---- the colours in the commands -------------------------------------------------------------------------------------------------

#[test]
fn a_fill_in_the_references_form_is_taken_by_the_commands_and_listed_as_written() {
    let mut s = blank_session();
    let items = json!([{"type": "color_by_value", "field": "{Status}", "assignments": [
        {"value": "Off", "fill": OFF_FILL}, {"value": "On", "fill": ON_FILL}]}]);
    run(&mut s, "data_graphic.define", json!({"name": "Colours", "items": items}));
    let listed = run(&mut s, "data_graphic.list", json!({}))["definitions"][0]["items"][0]["assignments"].clone();
    assert_eq!(listed[0]["fill"], OFF_FILL);
    assert_eq!(listed[1]["fill"], ON_FILL);
    // In the reference's form: its row, and none of DiaCraft's.
    let master = named(doc(&s), "Colours");
    assert_eq!(colour_rows(master).len(), 1);
    assert!(user_rows(&top(master).sheet).iter().all(|n| !n.starts_with("DiaCraft")), "{:?}", user_rows(&top(master).sheet));
    let text = &colour_rows(master)[0].1;
    assert!(text.starts_with("1'{Status}'AD0(") && text.ends_with("R0"), "{text}");
    check_session(&s).unwrap();
}

// ----: the host's rows -----------------------------------------------------------------------------------------------------

/// A rectangle with a text field Status of `value`.
fn status_host(s: &mut Session, value: &str) -> u32 {
    let id = drop_shape(s, "rectangle", 3.0, 5.0);
    run(s, "shapedata.define", json!({"id": id, "fields": [{"label": "Status", "name": "Status", "type": "string", "value": value}]}));
    id
}

fn set_status(s: &mut Session, id: u32, text: &str) {
    run(s, "shapedata.set", json!({"id": id, "row": "Status", "value": text}));
}

fn colour_of(s: &Session, id: u32, cell: &str) -> String {
    value(s, 1, id, &CellAddr::direct(cell)).map_or_else(String::new, |v| v.text().to_owned())
}

fn two_colours() -> Json {
    json!([{"type": "color_by_value", "field": "{Status}", "assignments": [
        {"value": "On", "fill": "#00aa00"}, {"value": "Off", "fill": "#aa0000"}]}])
}

#[test]
fn color_by_value_colours_the_host_by_formulas_over_its_field_row() {
    let mut s = blank_session();
    let host = status_host(&mut s, "On");
    // The fill the shape has: colour index 1, which Color by Value keeps as the white it is, written as an RGB colour.
    assert_eq!(colour_of(&s, host, "FillForegnd"), "1");
    let plain = "#ffffff";
    run(&mut s, "data_graphic.define", json!({"name": "Colours", "items": two_colours()}));
    let (foreground, background) = (shape(&s, host).sheet.cell("FillForegnd").cloned(), shape(&s, host).sheet.cell("FillBkgnd").cloned());
    run(&mut s, "data_graphic.apply", json!({"graphic": "Colours", "ids": [host]}));
    let square = shape(&s, host);
    assert_eq!(user_of(&square, "visDGCBVFill").as_deref(), Some("#00aa00"), "the colour of the assignment the value meets");
    assert_eq!(user_of(&square, "visDGOldColors").as_deref(), Some("0"));
    let fill = formula_of(&square.sheet, Some("visDGCBVFill"), "");
    assert!(fill.contains("Prop.Status") && fill.contains("STRSAME") && fill.contains("RGB(0,170,0)"), "{fill}");
    assert!(formula_of(&square.sheet, None, "FillForegnd").contains("User.visDGCBVFill"));
    let tint = formula_of(&square.sheet, None, "FillBkgnd");
    assert!(tint.contains("User.visDGCBVFill") && tint.contains("FillForegnd"), "{tint}");
    assert_eq!(colour_of(&s, host, "FillForegnd"), "#00aa00");
    assert!(user_rows(&square.sheet).iter().all(|n| !n.starts_with("DiaCraftDgValue")), "no row of DiaCraft's for a field of Shape Data");

    // A change of the value is a change of the colour, in the same undo step.
    let steps = s.history().map_or(0, |h| h.undo_len());
    set_status(&mut s, host, "Off");
    assert_eq!(s.history().map_or(0, |h| h.undo_len()), steps + 1);
    assert_eq!(user_of(&shape(&s, host), "visDGCBVFill").as_deref(), Some("#aa0000"));
    assert_eq!(colour_of(&s, host, "FillForegnd"), "#aa0000");
    // A value that meets no assignment gives the fill the shape had.
    set_status(&mut s, host, "Away");
    assert_eq!(colour_of(&s, host, "FillForegnd"), plain);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(colour_of(&s, host, "FillForegnd"), "#aa0000");

    // Taking the graphic off: the cells as they were, and none of the rows.
    run(&mut s, "data_graphic.remove", json!({"ids": [host]}));
    let square = shape(&s, host);
    assert_eq!(square.sheet.cell("FillForegnd").cloned(), foreground);
    assert_eq!(square.sheet.cell("FillBkgnd").cloned(), background);
    assert!(
        user_rows(&square.sheet).iter().all(|n| n != "visDGCBVFill" && n != "visDGOldColors" && !n.starts_with("DiaCraftDgOld")),
        "{:?}",
        user_rows(&square.sheet)
    );
    check_session(&s).unwrap();
}

#[test]
fn a_value_that_meets_no_assignment_gives_the_fill_the_shape_had() {
    let mut s = blank_session();
    let host = status_host(&mut s, "Away");
    run(&mut s, "shape.format", json!({"ids": [host], "fill": "#123456"}));
    run(&mut s, "data_graphic.define", json!({"name": "Colours", "items": two_colours()}));
    run(&mut s, "data_graphic.apply", json!({"graphic": "Colours", "ids": [host]}));
    assert_eq!(colour_of(&s, host, "FillForegnd"), "#123456");
    set_status(&mut s, host, "On");
    assert_eq!(colour_of(&s, host, "FillForegnd"), "#00aa00");
    set_status(&mut s, host, "Away");
    assert_eq!(colour_of(&s, host, "FillForegnd"), "#123456");
}

fn set_formula(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": formula}));
}

#[test]
fn the_rows_of_a_reference_host_stay_until_its_value_changes_and_are_then_written_as_diacrafts() {
    let mut s = blank_session();
    let host = status_host(&mut s, "On");
    let items = json!([{"type": "color_by_value", "field": "{Status}", "assignments": [
        {"value": "Off", "fill": OFF_FILL}, {"value": "On", "fill": ON_FILL}]}]);
    run(&mut s, "data_graphic.define", json!({"name": "Colours", "items": items}));
    run(&mut s, "data_graphic.apply", json!({"graphic": "Colours", "ids": [host]}));
    assert_eq!(colour_of(&s, host, "FillForegnd"), "#fdbe00", "the colour the reference showed for the second row");
    // The host as the reference saves it: its colour row is a formula that calls THEME with a colour.
    set_formula(&mut s, host, "User.visDGCBVFill", "IF(STRSAME(Prop.Status,\"On\"),THEME(RGB(191,159,64)),THEME(RGB(191,64,64)))");
    set_status(&mut s, host, "Off");
    let held = formula_of(&shape(&s, host).sheet, Some("visDGCBVFill"), "");
    assert_eq!(
        user_of(&shape(&s, host), "visDGCBVFill").as_deref(),
        Some("#fd0000"),
        "DiaCraft's rows are written again, the fill 253, 0, 0: {held}"
    );
    assert_eq!(colour_of(&s, host, "FillForegnd"), "#fd0000");
    let fill = formula_of(&shape(&s, host).sheet, Some("visDGCBVFill"), "");
    assert!(fill.contains("STRSAME") && !fill.to_ascii_uppercase().contains("THEME("), "{fill}");
    check_session(&s).unwrap();
}

// ---- B1: the unique-value colour item on a number field and on a text field --------------------------

#[test]
fn unique_values_on_a_number_field_and_on_a_text_field_are_both_the_reference_row() {
    let mut s = blank_session();
    let host = drop_shape(&mut s, "rectangle", 3.0, 5.0);
    let fields = json!([
        {"label": "Progress", "name": "Progress", "type": "number", "value": "21"},
        {"label": "Status", "name": "Status", "type": "string", "value": "On"}
    ]);
    run(&mut s, "shapedata.define", json!({"id": host, "fields": fields}));
    let items = |field: &str| json!([{"type": "color_by_value", "field": field, "assignments": [{"value": "21", "fill": OFF_FILL}, {"value": "42", "fill": ON_FILL}]}]);
    run(&mut s, "data_graphic.define", json!({"name": "Numbers", "items": items("{Progress}")}));
    run(&mut s, "data_graphic.define", json!({"name": "Words", "items": items("{Status}")}));
    let numbers = named(doc(&s), "Numbers");
    let rows = colour_rows(numbers);
    assert_eq!(
        rows.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>(),
        [format!("1'{{Progress}}'0D0('21','{OFF_FILL}',u)('42','{ON_FILL}',u)R0")],
        "a number field writes the reference's row: the character 0, D0 with the rows, then R0 with none"
    );
    let own = user_rows(&top(numbers).sheet);
    assert!(own.iter().all(|n| !n.starts_with("DiaCraft")), "none of DiaCraft's own rows: {own:?}");
    let words = colour_rows(named(doc(&s), "Words"));
    assert_eq!(
        words.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>(),
        [format!("1'{{Status}}'AD0('21','{OFF_FILL}',u)('42','{ON_FILL}',u)R0")],
        "a text field writes the character A"
    );
    // Both come back as set.
    for name in ["Numbers", "Words"] {
        let read = definition::find(doc(&s), name).expect("the definition");
        let item = &read.items[0];
        assert_eq!((item.kind, item.coloring, item.assignments.len()), (ItemType::ColorByValue, ColoringMethod::Unique, 2), "{name}");
    }
    check_session(&s).unwrap();
}

// ----: both forms of the text, and the other table -------------------------------------------

const BASES: [&str; 3] = ["Theme(RGB(191, 64, 64))", "Theme(RGB(191, 159, 64))", "Theme(RGB(128, 191, 64))"];

/// The text of for item 1 on `{Progress}`: the four ranges as offered (fill and text u), then the three unique-value rows of 21, 42 and 63.
fn progress_text() -> String {
    let [one, two, three] = BASES;
    format!(
        "1'{{Progress}}'0R0('52.5','70',u,u)('35','52.5',u,u)('17.5','35',u,u)('0','17.5',u,u)D0('21','{one}',u)('42','{two}',u)('63','{three}',u)"
    )
}

/// The text of for item 2 on `{Status}` with picked colours.
fn picked_text() -> String {
    "2'{Status}'AD0('Off','RGB(10,20,30)','RGB(0,112,192)')('On','RGB(0,176,80)',u)R0".to_owned()
}

fn session_with_master(text: &str) -> Session {
    let mut s = blank_session();
    s.edit("build", |d| {
        d.add_master(colour_master(text)).unwrap();
        Ok(())
    })
    .unwrap();
    s
}

fn first_item(s: &mut Session) -> Json {
    run(s, "data_graphic.list", json!({}))["definitions"][0]["items"][0].clone()
}

fn saved_and_opened(s: &mut Session, file: &str) -> Session {
    let dir = crate::native_common::Dir::new();
    let path = dir.path(file);
    run(s, "file.save_as", json!({"path": path}));
    let mut opened = blank_session();
    run(&mut opened, "file.open", json!({"path": path}));
    opened
}

#[test]
fn a_range_item_is_read_with_its_other_table_and_written_back_in_the_same_text() {
    let mut s = session_with_master(&progress_text());
    let item = first_item(&mut s);
    assert_eq!(item["coloring_method"], "range");
    let ranges: Vec<(String, String)> = item["assignments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["from"].as_str().unwrap().to_owned(), r["to"].as_str().unwrap().to_owned()))
        .collect();
    let want = [("52.5", "70"), ("35", "52.5"), ("17.5", "35"), ("0", "17.5")].map(|(a, b)| (a.to_owned(), b.to_owned()));
    assert_eq!(ranges, want, "four ranges, the highest first");
    assert!(
        item["assignments"].as_array().unwrap().iter().all(|r| r["fill"].is_null() && r["text_color"] == "default"),
        "no fill and no text colour"
    );
    let other = item["other_assignments"].as_array().expect("the other table is answered");
    let values: Vec<(&str, &str)> = other.iter().map(|r| (r["value"].as_str().unwrap(), r["fill"].as_str().unwrap())).collect();
    assert_eq!(values, [("21", BASES[0]), ("42", BASES[1]), ("63", BASES[2])]);

    // Saved untouched and reopened, the text is the same.
    let kept = vec![("visDGColorItem1F9".to_owned(), progress_text())];
    assert_eq!(colour_rows(named(doc(&s), "Colours")), kept);
    let opened = saved_and_opened(&mut s, "ranges.vsdx");
    assert_eq!(colour_rows(named(doc(&opened), "Colours")), kept, "through a .vsdx");
    // Another setting changed writes the row again, in the same text.
    run(&mut s, "data_graphic.edit", json!({"name": "Colours", "hides_text": true}));
    assert_eq!(colour_rows(named(doc(&s), "Colours")), kept);

    // Row 1's fill set to RGB 255, 128, 0 writes the same text with that row's fill an RGB colour.
    let mut changed = first_item(&mut s);
    changed["assignments"][0]["fill"] = json!("#ff8000");
    run(&mut s, "data_graphic.item", json!({"name": "Colours", "index": 1, "item": changed}));
    let rows = colour_rows(named(doc(&s), "Colours"));
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].1, progress_text().replace("('52.5','70',u,u)", "('52.5','70','RGB(255,128,0)',u)"));
    check_session(&s).unwrap();
}

#[test]
fn picked_colours_are_read_and_written_in_the_references_form_and_the_text_stays() {
    let mut s = session_with_master(&picked_text());
    let item = first_item(&mut s);
    assert_eq!((item["coloring_method"].as_str(), item["field"].as_str()), (Some("unique"), Some("{Status}")));
    let rows: Vec<(String, String, String)> = item["assignments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["value"].as_str().unwrap().to_owned(), r["fill"].as_str().unwrap().to_owned(), r["text_color"].as_str().unwrap().to_owned()))
        .collect();
    let want = [("Off", "#0a141e", "#0070c0"), ("On", "#00b050", "default")].map(|(a, b, c)| (a.to_owned(), b.to_owned(), c.to_owned()));
    assert_eq!(rows, want, "the fills and the text colours as written");
    assert!(item["other_assignments"].as_array().unwrap().is_empty(), "the R0 table has no rows");
    let kept = vec![("visDGColorItem1F9".to_owned(), picked_text())];
    assert_eq!(colour_rows(named(doc(&s), "Colours")), kept);
    let opened = saved_and_opened(&mut s, "picked.vsdx");
    assert_eq!(colour_rows(named(doc(&opened), "Colours")), kept, "through a .vsdx");
    // A colour of DiaCraft's palette, a colour of the theme and a text colour given to a command: the same form, each as the RGB colour of its value.
    let mut changed = first_item(&mut s);
    changed["assignments"][1]["fill"] = json!("#ff0000");
    changed["assignments"][1]["text_color"] = json!("#112233");
    run(&mut s, "data_graphic.item", json!({"name": "Colours", "index": 1, "item": changed}));
    let rows = colour_rows(named(doc(&s), "Colours"));
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].1, "2'{Status}'AD0('Off','RGB(10,20,30)','RGB(0,112,192)')('On','RGB(255,0,0)','RGB(17,34,51)')R0");
    assert!(user_rows(&top(named(doc(&s), "Colours")).sheet).iter().all(|n| !n.starts_with("DiaCraft")), "none of DiaCraft's own rows");
    check_session(&s).unwrap();
}

#[test]
fn a_text_not_in_the_form_is_listed_with_its_field_and_no_assignments_and_saved_as_read() {
    let ranges = progress_text();
    let picked = picked_text();
    for text in [
        picked.replacen("AD0", "BD0", 1),
        picked.replacen("R0", "D0", 1),
        ranges.replacen("'52.5','70'", "'x','70'", 1),
        picked.replacen("'RGB(0,176,80)'", "'HSL(1,2,3)'", 1),
        ranges.replacen("0R0", "A", 1),
        format!("{picked}('a','b',u,u)"),
    ] {
        let mut s = session_with_master(&text);
        let item = first_item(&mut s);
        assert!(item["field"].as_str().is_some_and(|f| f == "{Status}" || f == "{Progress}"), "listed with its field: {text}");
        assert!(item["assignments"].as_array().unwrap().is_empty(), "no assignments for {text}");
        assert!(item["other_assignments"].as_array().unwrap().is_empty(), "no other rows for {text}");
        run(&mut s, "data_graphic.edit", json!({"name": "Colours", "hides_text": true}));
        assert_eq!(colour_rows(named(doc(&s), "Colours")), [("visDGColorItem1F9".to_owned(), text.clone())], "saved as read: {text}");
    }
}

// ---- E1: what the commands make ((4)) ------------------------------------------------------------------------------------------

fn progress_host(s: &mut Session) -> u32 {
    let host = drop_shape(s, "rectangle", 3.0, 5.0);
    let fields = json!([
        {"label": "Progress", "name": "Progress", "type": "number", "value": "21"},
        {"label": "Status", "name": "Status", "type": "string", "value": "On"}
    ]);
    run(s, "shapedata.define", json!({"id": host, "fields": fields}));
    host
}

#[test]
fn ranges_on_a_number_field_are_the_references_text_with_an_empty_other_table() {
    let mut s = blank_session();
    progress_host(&mut s);
    let item = json!({"type": "color_by_value", "field": "{Progress}", "coloring_method": "range", "assignments": [
        {"from": "50", "to": "100"}, {"from": "0", "to": "50", "fill": "#00aa00", "text_color": "#ffffff"}]});
    run(&mut s, "data_graphic.define", json!({"name": "Ranges", "items": [item]}));
    let master = named(doc(&s), "Ranges");
    assert_eq!(
        colour_rows(master).iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>(),
        ["1'{Progress}'0R0('50','100',u,u)('0','50','RGB(0,170,0)','RGB(255,255,255)')D0"],
        "the character 0, R0 with the rows, D0 with none"
    );
    assert!(user_rows(&top(master).sheet).iter().all(|n| !n.starts_with("DiaCraft")), "none of DiaCraft's own rows");
    // The same item on a text field has no such form, and unique values on a number field are the reference's text too: the character 0, D0 first.
    let words = json!({"type": "color_by_value", "field": "{Status}", "coloring_method": "range", "assignments": [{"from": "0", "to": "5"}]});
    run(&mut s, "data_graphic.define", json!({"name": "Words", "items": [words]}));
    assert!(colour_rows(named(doc(&s), "Words")).is_empty(), "ranges on a text field stay in DiaCraft's rows");
    let numbers = json!({"type": "color_by_value", "field": "{Progress}", "assignments": [{"value": "21", "fill": "#ff0000"}]});
    run(&mut s, "data_graphic.define", json!({"name": "Numbers", "items": [numbers]}));
    assert_eq!(
        colour_rows(named(doc(&s), "Numbers")).iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>(),
        ["1'{Progress}'0D0('21','RGB(255,0,0)',u)R0"],
        "unique values on a number field are the reference's text, R0 with no rows"
    );
    check_session(&s).unwrap();
}

#[test]
fn the_other_table_is_given_and_taken_by_the_commands_and_kept_in_every_form() {
    let mut s = blank_session();
    progress_host(&mut s);
    let item = json!({"type": "color_by_value", "field": "{Progress}", "coloring_method": "range",
        "assignments": [{"from": "0", "to": "70"}],
        "other_assignments": [{"value": "21", "fill": "#ff0000"}, {"value": "42", "fill": "Theme(RGB(191, 159, 64))", "text_color": "#000000"}]});
    run(&mut s, "data_graphic.define", json!({"name": "Ranges", "items": [item]}));
    let master = named(doc(&s), "Ranges");
    assert_eq!(
        colour_rows(master).iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>(),
        ["1'{Progress}'0R0('0','70',u,u)D0('21','RGB(255,0,0)',u)('42','Theme(RGB(191, 159, 64))','RGB(0,0,0)')"]
    );
    let listed = first_item(&mut s);
    assert_eq!(listed["other_assignments"].as_array().unwrap().len(), 2);
    // What list answers can be given back.
    run(&mut s, "data_graphic.define", json!({"name": "Again", "items": [listed.clone()]}));
    assert_eq!(first_item_of(&mut s, "Again"), listed);
    // Unique values on a number field are the reference's text (the character 0, D0 first), and keep the ranges they hold as their other table through a save and a reopen.
    let own = json!({"type": "color_by_value", "field": "{Progress}", "assignments": [{"value": "21", "fill": "#ff0000"}],
        "other_assignments": [{"from": "0", "to": "70"}]});
    run(&mut s, "data_graphic.define", json!({"name": "Own", "items": [own]}));
    assert_eq!(
        colour_rows(named(doc(&s), "Own")).iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>(),
        ["1'{Progress}'0D0('21','RGB(255,0,0)',u)R0('0','70',u,u)"]
    );
    assert!(user_rows(&top(named(doc(&s), "Own")).sheet).iter().all(|n| !n.starts_with("DiaCraft")), "none of DiaCraft's own rows");
    let before = first_item_of(&mut s, "Own");
    let mut opened = saved_and_opened(&mut s, "own.vsdx");
    assert_eq!(first_item_of(&mut opened, "Own"), before);
    assert_eq!(before["other_assignments"].as_array().unwrap().len(), 1);
    check_session(&s).unwrap();
}

fn first_item_of(s: &mut Session, name: &str) -> Json {
    let all = run(s, "data_graphic.list", json!({}));
    all["definitions"].as_array().unwrap().iter().find(|d| d["name"] == name).unwrap()["items"][0].clone()
}

// ----: unique values on a number field, as the reference saves them ----------------------------

/// The four ranges offered for 21, 42 and 63, the highest first.
const OFFERED: [(&str, &str); 4] = [("52.5", "70"), ("35", "52.5"), ("17.5", "35"), ("0", "17.5")];

/// Three squares with a Number field Progress of 21, 42 and 63, and a definition `Colours` of one Color by Value item on Progress as the editor makes it for them: the unique-value rows
/// are the item's table and the four ranges its other table, the method never changed. The first square's id.
fn three_squares_with_both_tables(s: &mut Session) -> u32 {
    let ids: Vec<u32> = [("21", 3.0), ("42", 5.0), ("63", 7.0)]
        .iter()
        .map(|(value, x)| {
            let id = drop_shape(s, "rectangle", *x, 5.0);
            let fields = json!([{"label": "Progress", "name": "Progress", "type": "number", "value": value}]);
            run(s, "shapedata.define", json!({"id": id, "fields": fields}));
            id
        })
        .collect();
    let unique: Vec<Json> = ["21", "42", "63"].iter().zip(BASES).map(|(v, fill)| json!({"value": v, "fill": fill})).collect();
    let ranges: Vec<Json> = OFFERED.iter().map(|(from, to)| json!({"from": from, "to": to})).collect();
    let item = json!({"type": "color_by_value", "field": "{Progress}", "assignments": unique, "other_assignments": ranges});
    run(s, "data_graphic.define", json!({"name": "Colours", "items": [item]}));
    run(s, "data_graphic.apply", json!({"graphic": "Colours", "ids": [ids[0]]}));
    ids[0]
}

/// The text expects for the unique-value method: item 1, the character 0, D0 with the three rows, then R0 with the four ranges.
fn both_tables_unique_first() -> String {
    let [one, two, three] = BASES;
    format!(
        "1'{{Progress}}'0D0('21','{one}',u)('42','{two}',u)('63','{three}',u)R0('52.5','70',u,u)('35','52.5',u,u)('17.5','35',u,u)('0','17.5',u,u)"
    )
}

#[test]
fn unique_values_on_a_number_field_are_the_references_text_with_both_tables_and_the_host_compares_a_number() {
    let mut s = blank_session();
    let host = three_squares_with_both_tables(&mut s);
    let master = named(doc(&s), "Colours");
    let text = both_tables_unique_first();
    assert_eq!(colour_rows(master).iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>(), [text.as_str()], "the colour item's row");
    assert!(
        user_rows(&top(master).sheet).iter().all(|n| !n.starts_with("DiaCraft")),
        "no `DiaCraft1Field` or other row of DiaCraft's: {:?}",
        user_rows(&top(master).sheet)
    );
    assert_eq!(user(&master.sheet, "visDGNextItemID").as_deref(), Some("2"));

    // The square holds the colour of the row 21 meets, by a formula over its Progress row that compares a number, and no colour of its own on the text.
    let square = shape(&s, host);
    assert_eq!(user_of(&square, "visDGCBVFill").as_deref(), Some("#fd0000"));
    let fill = formula_of(&square.sheet, Some("visDGCBVFill"), "");
    assert!(fill.contains("Prop.Progress=21") && !fill.contains("STRSAME(Prop.Progress,\"21\")"), "{fill}");
    assert_eq!(colour_of(&s, host, "FillForegnd"), "#fd0000");
    assert_eq!(character_formula(&s, host), "", "no local Character colour");

    // The item as the commands list it: unique values with the three rows, the four ranges as the other table.
    let item = first_item(&mut s);
    assert_eq!(item["coloring_method"], "unique");
    let rows: Vec<(&str, &str)> =
        item["assignments"].as_array().unwrap().iter().map(|r| (r["value"].as_str().unwrap(), r["fill"].as_str().unwrap())).collect();
    assert_eq!(rows, [("21", BASES[0]), ("42", BASES[1]), ("63", BASES[2])]);
    let other: Vec<(&str, &str)> =
        item["other_assignments"].as_array().unwrap().iter().map(|r| (r["from"].as_str().unwrap(), r["to"].as_str().unwrap())).collect();
    assert_eq!(other, OFFERED);

    // Saved as .vsdx and reopened: the same item, and a second save writes the same text.
    let mut opened = saved_and_opened(&mut s, "both-tables.vsdx");
    assert_eq!(first_item(&mut opened), item);
    assert_eq!(colour_rows(named(doc(&opened), "Colours")).iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>(), [text.as_str()]);
    let mut again = saved_and_opened(&mut opened, "both-tables-again.vsdx");
    assert_eq!(
        colour_rows(named(doc(&again), "Colours")).iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>(),
        [text.as_str()],
        "a second save writes the same text"
    );
    assert_eq!(first_item(&mut again), item);
    check_session(&s).unwrap();
}

#[test]
fn the_same_item_with_ranges_chosen_writes_the_character_0_r0_then_d0() {
    let mut s = blank_session();
    three_squares_with_both_tables(&mut s);
    let mut item = first_item(&mut s);
    // Choosing ranges swaps the two tables, as the editor does.
    let (unique, ranges) = (item["assignments"].clone(), item["other_assignments"].clone());
    item["coloring_method"] = json!("range");
    item["assignments"] = ranges;
    item["other_assignments"] = unique;
    run(&mut s, "data_graphic.item", json!({"name": "Colours", "index": 1, "item": item}));
    let [one, two, three] = BASES;
    let want = format!(
        "1'{{Progress}}'0R0('52.5','70',u,u)('35','52.5',u,u)('17.5','35',u,u)('0','17.5',u,u)D0('21','{one}',u)('42','{two}',u)('63','{three}',u)"
    );
    let rows = colour_rows(named(doc(&s), "Colours"));
    assert_eq!(rows.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>(), [want.as_str()]);
    check_session(&s).unwrap();
}

// ----: the host's rows -----------------------------------------------------------------------

/// `base` (`#rrggbb`) mixed with white by `white`, as `BLEND` of the calculation does it.
fn mixed_with_white(base: &str, white: f64) -> String {
    let at = |i: usize| u8::from_str_radix(&base[i..i + 2], 16).unwrap();
    let mix = |c: u8| (f64::from(c) * (1.0 - white) + 255.0 * white).round() as u8;
    format!("#{:02x}{:02x}{:02x}", mix(at(1)), mix(at(3)), mix(at(5)))
}

/// The `Character` row 0's `Color` as the shape shows it, and its formula.
fn character_colour(s: &Session, id: u32) -> String {
    value(s, 1, id, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Color")).map_or_else(String::new, |v| v.text().to_ascii_lowercase())
}

fn character_formula(s: &Session, id: u32) -> String {
    let square = shape(s, id);
    let found = square
        .sheet
        .section(&SectionKey::new("Character", None))
        .and_then(|c| c.rows.iter().find(|r| r.ix == Some(0)).and_then(|r| r.cells.get("Color")));
    match found.map(|c| &c.formula) {
        Some(FormulaSlot::Local(f)) => f.source.to_string(),
        _ => String::new(),
    }
}

/// A shape whose `FillBkgnd` is the drawing theme's fill colour, which the host's range fills are mixes of.
fn theme_fill_probe(s: &mut Session) -> u32 {
    let probe = drop_shape(s, "rectangle", 7.0, 5.0);
    set_formula(s, probe, "FillBkgnd", "THEMEVAL(\"FillColor\")");
    probe
}

#[test]
fn a_range_row_with_no_fill_follows_the_drawings_theme_by_calculation_alone() {
    let mut s = session_with_master(&progress_text());
    let host = progress_host(&mut s);
    let probe = theme_fill_probe(&mut s);
    run(&mut s, "data_graphic.apply", json!({"graphic": "Colours", "ids": [host]}));
    let square = shape(&s, host);
    let fill = formula_of(&square.sheet, Some("visDGCBVFill"), "");
    assert!(fill.contains("Prop.Progress") && fill.contains("THEMEVAL") && fill.contains("BLEND"), "{fill}");
    // Progress 21 is in the third range, the theme's fill colour mixed with white by two thirds.
    let theme_fill = colour_of(&s, probe, "FillBkgnd");
    assert!(theme_fill.starts_with('#'), "the theme's fill colour: {theme_fill}");
    let want = mixed_with_white(&theme_fill, 2.0 / 3.0);
    assert_eq!(user_of(&square, "visDGCBVFill").as_deref(), Some(want.as_str()), "the value of the colour row");
    assert_eq!(colour_of(&s, host, "FillForegnd"), want);
    let held = (
        colour_rows(named(doc(&s), "Colours")),
        fill.clone(),
        formula_of(&square.sheet, None, "FillForegnd"),
        formula_of(&square.sheet, None, "FillBkgnd"),
    );

    // A change of theme recolours the host by calculation; nothing is written again.
    let steps_rows = user_rows(&square.sheet);
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let theme_after = colour_of(&s, probe, "FillBkgnd");
    assert_ne!(theme_after, theme_fill, "the new theme has another fill colour");
    let want_after = mixed_with_white(&theme_after, 2.0 / 3.0);
    let square = shape(&s, host);
    assert_eq!(user_of(&square, "visDGCBVFill").as_deref(), Some(want_after.as_str()));
    assert_eq!(colour_of(&s, host, "FillForegnd"), want_after);
    let now = (
        colour_rows(named(doc(&s), "Colours")),
        formula_of(&square.sheet, Some("visDGCBVFill"), ""),
        formula_of(&square.sheet, None, "FillForegnd"),
        formula_of(&square.sheet, None, "FillBkgnd"),
    );
    assert_eq!(now, held, "the master's text and every row's formula are as they were");
    assert_eq!(user_rows(&square.sheet), steps_rows, "no row came or went");
    check_session(&s).unwrap();
}

#[test]
fn a_text_colour_is_a_formula_on_the_character_row_and_comes_back_with_the_graphic() {
    let mut s = session_with_master(&picked_text());
    let host = status_host(&mut s, "Off");
    let (fill_before, text_before) = (shape(&s, host).sheet.cell("FillForegnd").cloned(), character_colour(&s, host));
    let cell_before = shape(&s, host).sheet.section(&SectionKey::new("Character", None)).cloned();
    run(&mut s, "data_graphic.apply", json!({"graphic": "Colours", "ids": [host]}));
    let square = shape(&s, host);
    assert_eq!(user_of(&square, "visDGCBVFill").as_deref(), Some("#0a141e"));
    let formula = character_formula(&s, host);
    assert!(formula.contains("Prop.Status") && formula.contains("RGB(0,112,192)"), "an IF over the row Status: {formula}");
    assert_eq!(character_colour(&s, host), "#0070c0");
    assert!(
        user_rows(&square.sheet).iter().all(|n| !n.to_ascii_lowercase().contains("textcolor")),
        "a text colour has no User row: {:?}",
        user_rows(&square.sheet)
    );

    // A change of theme changes neither.
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!(user_of(&shape(&s, host), "visDGCBVFill").as_deref(), Some("#0a141e"));
    assert_eq!(character_colour(&s, host), "#0070c0");
    assert_eq!(character_formula(&s, host), formula, "no row is written again");

    // Status On: the fill 0, 176, 80 and the text colour the square had before.
    set_status(&mut s, host, "On");
    assert_eq!(user_of(&shape(&s, host), "visDGCBVFill").as_deref(), Some("#00b050"));
    let own = character_colour(&s, host);
    assert!(own.starts_with('#') && own != "#0070c0", "the text colour the square had: {own} (was {text_before})");

    // The graphic taken off: the fill and the text colour the square had, and no colour row.
    run(&mut s, "data_graphic.remove", json!({"ids": [host]}));
    assert_eq!(shape(&s, host).sheet.cell("FillForegnd").cloned(), fill_before, "the fill cell as it was");
    assert_eq!(shape(&s, host).sheet.section(&SectionKey::new("Character", None)).cloned(), cell_before, "the Character section as it was");
    assert!(user_rows(&shape(&s, host).sheet).iter().all(|n| n != "visDGCBVFill"));
    check_session(&s).unwrap();
}

#[test]
fn an_item_that_sets_no_text_colour_writes_no_character_cell() {
    let mut s = session_with_master(&colour_text());
    let host = status_host(&mut s, "On");
    let before = shape(&s, host).sheet.section(&SectionKey::new("Character", None)).cloned();
    run(&mut s, "data_graphic.apply", json!({"graphic": "Colours", "ids": [host]}));
    assert_eq!(shape(&s, host).sheet.section(&SectionKey::new("Character", None)).cloned(), before);
    // A unique-value item as offered on a square with Name Gamma: the colour 126, 253, 0 under every theme.
    let names = drop_shape(&mut s, "rectangle", 5.0, 5.0);
    run(&mut s, "shapedata.define", json!({"id": names, "fields": [{"label": "Name", "name": "Name", "type": "string", "value": "Gamma"}]}));
    let rows = ["Alpha", "Beta", "Gamma"]
        .iter()
        .enumerate()
        .map(|(n, v)| json!({"value": v, "fill": diacraft_engine::draw::data_graphic::offered_fill(n + 1)}))
        .collect::<Vec<_>>();
    run(&mut s, "data_graphic.define", json!({"name": "Names", "items": [{"type": "color_by_value", "field": "{Name}", "assignments": rows}]}));
    run(&mut s, "data_graphic.apply", json!({"graphic": "Names", "ids": [names]}));
    assert_eq!(user_of(&shape(&s, names), "visDGCBVFill").as_deref(), Some("#7efd00"));
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!(user_of(&shape(&s, names), "visDGCBVFill").as_deref(), Some("#7efd00"), "the same under every theme");
    check_session(&s).unwrap();
}
