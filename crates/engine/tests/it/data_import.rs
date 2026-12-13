//! `data.preview` and `data.import`, a data set made from a local file (part B), as
//! the control channel, the CLI and MCP call them. All values are invented.

use base64::Engine as _;
use diacraft_doc::data_sets::{DataSet, SourceKind};
use diacraft_engine::Session;
use diacraft_opc::{Limits, Package, PackageWriter};
use serde_json::{Value, json};

use crate::edit::drop_shape;
use crate::native_common::Dir;
use crate::shapedata::{refused, value_of};
use crate::{blank_session, run, snapshot};

const RELS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const DOC: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const SHEET: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";

/// `ID,Name,Cost` with rows `1,Ann,12`, `2,Bo,20` and `3,Cy,7`.
const COSTS: &str = "ID,Name,Cost\n1,Ann,12\n2,Bo,20\n3,Cy,7\n";

/// A workbook with the sheets `Data` and `Costs` and the named range `Prices`, which is `Data!A1:B3`. `rows` are the rows of `Data`.
fn workbook(rows: &str) -> Vec<u8> {
    let mut zip = PackageWriter::new(br#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/></Types>"#).unwrap();
    let root = format!(r#"<Relationships xmlns="{RELS}"><Relationship Id="w" Type="{DOC}/officeDocument" Target="book.xml"/></Relationships>"#);
    let book = format!(
        r#"<workbook xmlns="{SHEET}" xmlns:r="{DOC}"><sheets><sheet name="Data" sheetId="1" r:id="a"/><sheet name="Costs" sheetId="2" r:id="b"/></sheets><definedNames><definedName name="Prices">Data!$A$1:$B$3</definedName></definedNames></workbook>"#
    );
    let rels = format!(
        r#"<Relationships xmlns="{RELS}"><Relationship Id="a" Type="{DOC}/worksheet" Target="data.xml"/><Relationship Id="b" Type="{DOC}/worksheet" Target="costs.xml"/></Relationships>"#
    );
    let data = format!(r#"<worksheet xmlns="{SHEET}"><sheetData>{rows}</sheetData></worksheet>"#);
    let costs = format!(
        r#"<worksheet xmlns="{SHEET}"><sheetData><row><c t="str"><v>Note</v></c></row><row><c t="str"><v>seen</v></c></row></sheetData></worksheet>"#
    );
    for (part, xml) in [("/_rels/.rels", root), ("/book.xml", book), ("/_rels/book.xml.rels", rels), ("/data.xml", data), ("/costs.xml", costs)] {
        zip.add_with(part, xml.as_bytes(), Some(false)).unwrap();
    }
    zip.finish().unwrap()
}

/// `ID`, `Name` and `Cost` with the rows `1,Ann,12`, `2,Bo,20` and `3,Cy,7`.
const BOOK_ROWS: &str = r#"<row r="1"><c r="A1" t="str"><v>ID</v></c><c r="B1" t="str"><v>Name</v></c><c r="C1" t="str"><v>Cost</v></c></row>
<row r="2"><c r="A2"><v>1</v></c><c r="B2" t="str"><v>Ann</v></c><c r="C2"><v>12</v></c></row>
<row r="3"><c r="A3"><v>2</v></c><c r="B3" t="str"><v>Bo</v></c><c r="C3"><v>20</v></c></row>
<row r="4"><c r="A4"><v>3</v></c><c r="B4" t="str"><v>Cy</v></c><c r="C4"><v>7</v></c></row>"#;

/// A CSV file `name` of `text` and the params that import it.
fn csv(dir: &Dir, name: &str, text: &str) -> Value {
    json!({"kind": "csv", "path": dir.write(name, text.as_bytes())})
}

/// The `.xlsx` file `book.xlsx` of [`BOOK_ROWS`] and the params that import it.
fn book(dir: &Dir) -> Value {
    json!({"kind": "xlsx", "path": dir.write("book.xlsx", &workbook(BOOK_ROWS))})
}

/// `params` with the keys of `more` added.
fn with(params: &Value, more: Value) -> Value {
    let mut out = params.clone();
    for (key, value) in more.as_object().unwrap() {
        out[key] = value.clone();
    }
    out
}

fn import(s: &mut Session, params: Value) -> Value {
    run(s, "data.import", params)
}

/// The one data set an import answers.
fn imported(s: &mut Session, params: Value) -> Value {
    let answer = import(s, params);
    answer["sets"][0].clone()
}

fn column_words(set: &Value, key: &str) -> Vec<String> {
    set["columns"].as_array().unwrap().iter().map(|c| c[key].as_str().unwrap().to_owned()).collect()
}

fn model(s: &Session, id: u32) -> DataSet {
    DataSet::clone(s.document().unwrap().data_sets.get(id).unwrap())
}

#[test]
fn field_names_are_the_heading_with_other_characters_made_underscores() {
    // A second `Unit_Cost` is numbered, `#` leaves one underscore, and a heading that is empty takes its identity.
    let dir = Dir::new();
    let mut s = blank_session();
    let set = imported(&mut s, csv(&dir, "headings.csv", "Unit Cost,Unit-Cost,#,\n1,2,3,4\n"));
    assert_eq!(column_words(&set, "field_name"), ["_VisDM_Unit_Cost", "_VisDM_Unit_Cost_2", "_VisDM__", "_VisDM_F4"]);
    // The identity is the heading as the data set can use it, and the display name starts as it.
    assert_eq!(column_words(&set, "identity"), ["Unit Cost", "Unit-Cost", "#", "F4"]);
    assert_eq!(column_words(&set, "display_name"), column_words(&set, "identity"));
    // The second heading row: a blank heading among repeated ones is named by its identity too.
    let set = imported(&mut s, csv(&dir, "v6.csv", "ID,,Cost,Cost,Due\n1,Ann,2,3,2026-01-01\n"));
    assert_eq!(column_words(&set, "field_name"), ["_VisDM_ID", "_VisDM_F2", "_VisDM_Cost", "_VisDM_Cost1", "_VisDM_Due"]);
    // A table with no headings: every one is empty.
    let set = imported(&mut s, with(&csv(&dir, "plain.csv", "1,2\n"), json!({"headers": false})));
    assert_eq!(column_words(&set, "field_name"), ["_VisDM_Column1", "_VisDM_Column2"]);
    // Names that differ in letter case only are one name for a Shape Data row, so the second is numbered.
    let set = imported(&mut s, csv(&dir, "case.csv", "a b,A_B\n1,2\n"));
    assert_eq!(column_words(&set, "field_name"), ["_VisDM_a_b", "_VisDM_A_B_2"]);
}

#[test]
fn a_blank_headings_field_name_is_the_linked_shape_data_row_and_the_data_column_saved() {
    // The blank heading's identity names the Shape Data row linking makes and the `DataColumn` a `.vsdx` save writes.
    let dir = Dir::new();
    let mut s = blank_session();
    let answer = import(&mut s, csv(&dir, "v6.csv", "ID,,Cost,Cost,Due\n1,Ann,2,3,2026-01-01\n"));
    assert_eq!(column_words(&answer["sets"][0], "field_name"), ["_VisDM_ID", "_VisDM_F2", "_VisDM_Cost", "_VisDM_Cost1", "_VisDM_Due"]);
    let shape = drop_shape(&mut s, "rectangle", 2.0, 4.0);
    run(&mut s, "data.link", json!({"set": answer["set"], "row": 1, "shapes": [shape]}));
    assert_eq!(value_of(&s, shape, "_VisDM_F2", "Value").as_deref(), Some("Ann"));
    run(&mut s, "file.save_as", json!({"path": dir.path("linked.vsdx")}));
    let package = Package::read(&dir.read("linked.vsdx"), &Limits::default()).unwrap();
    let part = package.parts().find(|name| name.ends_with("/recordsets.xml")).expect("the data sets' part");
    let xml = String::from_utf8_lossy(package.part(part).expect("the data sets' part"));
    assert!(xml.contains(r#"DataColumn ColumnNameID="F2" Name="_VisDM_F2""#), "{xml}");
}

#[test]
fn a_long_heading_gives_a_field_name_a_shape_data_row_can_have() {
    let dir = Dir::new();
    let mut s = blank_session();
    let long = "h".repeat(400);
    let text = format!("{long},{long}x\n1,2\n");
    let set = imported(&mut s, csv(&dir, "long.csv", &text));
    let fields = column_words(&set, "field_name");
    assert!(fields.iter().all(|f| f.chars().count() <= diacraft_engine::draw::shapedata::MAX_NAME_CHARS), "{fields:?}");
    assert_ne!(fields[0], fields[1], "the two cut names are told apart");
}

#[test]
fn a_second_import_of_a_file_is_named_apart_and_a_removed_id_is_not_given_again() {
    let dir = Dir::new();
    let params = csv(&dir, "costs.csv", COSTS);
    let mut s = blank_session();
    let first = import(&mut s, params.clone());
    assert_eq!((&first["set"], &first["sets"][0]["name"]), (&json!(1), &json!("costs")));
    let second = import(&mut s, params.clone());
    assert_eq!((&second["set"], &second["sets"][0]["name"]), (&json!(2), &json!("costs (2)")));
    run(&mut s, "data.set", json!({"set": 2, "remove": true}));
    let third = import(&mut s, params.clone());
    assert_eq!((&third["set"], &third["sets"][0]["name"]), (&json!(3), &json!("costs (2)")));
    // A name the caller gives is used, and numbered when it is taken.
    let named = imported(&mut s, with(&params, json!({"name": "Plants"})));
    assert_eq!(named["name"], json!("Plants"));
    assert_eq!(imported(&mut s, with(&params, json!({"name": "plants"})))["name"], json!("plants (2)"));
    let why = refused(&mut s, "data.import", with(&params, json!({"name": "  "})));
    assert!(why.contains("name"), "{why}");
}

#[test]
fn the_values_are_typed_and_the_rows_numbered_in_the_order_of_the_file() {
    let dir = Dir::new();
    let mut s = blank_session();
    let text = "Code,Qty,When,Ok\n007,12,2026-03-04,TRUE\n12,3.50,,false\n";
    let set = imported(&mut s, csv(&dir, "types.csv", text));
    assert_eq!(column_words(&set, "type"), ["string", "number", "date", "boolean"]);
    let rows = run(&mut s, "data.rows", json!({"set": 1}));
    assert_eq!(
        rows["rows"],
        json!([
            {"id": 1, "values": ["007", "12", "2026-03-04T00:00:00", "TRUE"], "shapes": []},
            {"id": 2, "values": ["12", "3.5", null, "FALSE"], "shapes": []},
        ])
    );
}

#[test]
fn the_suggested_key_is_the_first_column_whose_values_are_all_there_and_all_different() {
    // `Dept` repeats, `Code` has a blank, `Qty` holds one number twice (`1` and `1.0`), and `Tag` is the first whose values are all different: text is compared with its case.
    let dir = Dir::new();
    let mut s = blank_session();
    let params = csv(&dir, "parts.csv", "Dept,Code,Qty,Tag,Id\nA,x,1,p,1\nA,,1.0,P,2\nB,y,2,q,3\n");
    assert_eq!(run(&mut s, "data.preview", params.clone())["key"], json!({"by": "columns", "columns": ["Tag"]}));
    assert_eq!(imported(&mut s, params.clone())["key"], json!({"by": "columns", "columns": ["Tag"]}));
    // An empty text is no value.
    let set = imported(&mut s, csv(&dir, "empty.csv", "A,B\n\"\",1\nx,2\n"));
    assert_eq!(set["key"], json!({"by": "columns", "columns": ["B"]}));
    // No column qualifies: the rows are told apart by their order.
    let set = imported(&mut s, csv(&dir, "same.csv", "a,b\n1,x\n1,x\n"));
    assert_eq!(set["key"], json!({"by": "row_order"}));
}

#[test]
fn a_key_the_caller_gives_is_kept_though_its_values_repeat() {
    let dir = Dir::new();
    let mut s = blank_session();
    let params = csv(&dir, "parts.csv", "Dept,Name\nA,Ann\nA,Bo\n");
    assert_eq!(imported(&mut s, with(&params, json!({"key": ["dept"]})))["key"], json!({"by": "columns", "columns": ["Dept"]}));
    assert_eq!(imported(&mut s, with(&params, json!({"key": ["Dept", "Name"]})))["key"], json!({"by": "columns", "columns": ["Dept", "Name"]}));
    assert_eq!(imported(&mut s, with(&params, json!({"key": "row_order"})))["key"], json!({"by": "row_order"}));
    for (key, part) in [
        (json!(["Salary"]), "no column"),
        (json!([]), "at least one"),
        (json!(["Dept", "dept"]), "twice"),
        (json!("Dept"), "row_order"),
        (json!(3), "key"),
    ] {
        let why = refused(&mut s, "data.import", with(&params, json!({"key": key})));
        assert!(why.contains(part), "{key}: {why}");
    }
}

#[test]
fn a_preview_of_a_two_sheet_workbook_lists_its_sheets_and_names_and_changes_nothing() {
    let dir = Dir::new();
    let mut s = blank_session();
    let params = book(&dir);
    let before = snapshot(&s);
    let preview = run(&mut s, "data.preview", params.clone());
    assert_eq!(snapshot(&s), before, "a preview changes nothing and records no undo step");
    assert_eq!(
        preview["choices"],
        json!([
            {"kind": "worksheet", "name": "Data", "sheet": "Data", "scope": null},
            {"kind": "worksheet", "name": "Costs", "sheet": "Costs", "scope": null},
            {"kind": "named_range", "name": "Prices", "sheet": "Data", "scope": null},
        ])
    );
    assert_eq!((&preview["selection"], &preview["named_range"]), (&json!("Data"), &json!(false)));
    assert_eq!(preview["refusal"], Value::Null);
}

#[test]
fn a_preview_shows_the_first_sheets_headings_types_rows_and_key() {
    let dir = Dir::new();
    let mut s = blank_session();
    let preview = run(&mut s, "data.preview", book(&dir));
    let headings: Vec<&str> = preview["columns"].as_array().unwrap().iter().map(|c| c["heading"].as_str().unwrap()).collect();
    assert_eq!(headings, ["ID", "Name", "Cost"]);
    assert_eq!(preview["columns"][0]["type"], json!("number"));
    assert_eq!(preview["columns"][1]["field_name"], json!("_VisDM_Name"));
    assert_eq!(preview["rows"], json!([["1", "Ann", "12"], ["2", "Bo", "20"], ["3", "Cy", "7"]]));
    assert_eq!((&preview["row_count"], &preview["column_count"]), (&json!(3), &json!(3)));
    assert_eq!(preview["key"], json!({"by": "columns", "columns": ["ID"]}));
    assert_eq!(preview["name"], json!("Data"));
}

#[test]
fn a_preview_answers_as_many_rows_as_it_is_asked_for() {
    // The window's Select Rows lists every row, and the grid of a custom range many of a sheet's.
    let dir = Dir::new();
    let mut s = blank_session();
    let rows: String = (1..=50).map(|n| format!("{n},x{n}\n")).collect();
    let params = csv(&dir, "many.csv", &format!("a,b\n{rows}"));
    let rows_of = |s: &mut Session, params: Value| run(s, "data.preview", params)["rows"].as_array().unwrap().len();
    assert_eq!(rows_of(&mut s, params.clone()), 20, "twenty rows when it is not asked");
    let all = run(&mut s, "data.preview", with(&params, json!({"count": 16384})));
    assert_eq!(all["rows"].as_array().unwrap().len(), 50);
    assert_eq!(all["rows"][49][1], json!("x50"));
    assert_eq!(all["row_count"], json!(50));
    assert_eq!(rows_of(&mut s, with(&params, json!({"count": 0}))), 0);
    let why = refused(&mut s, "data.preview", with(&params, json!({"count": "many"})));
    assert!(why.contains("count"), "{why}");
}

/// A semicolon file in Windows-1252 of `Name` and `Cost` and 41 rows, and the params that read it.
fn western(dir: &Dir) -> Value {
    let mut text = b"Name;Cost\n".to_vec();
    text.extend_from_slice(b"Jos\xe9;12,5\n");
    for n in 0..40 {
        text.extend_from_slice(format!("n{n};{n}\n").as_bytes());
    }
    json!({"kind": "csv", "path": dir.write("western.csv", &text)})
}

#[test]
fn a_preview_of_a_text_file_says_the_delimiter_and_encoding_read_and_shows_twenty_rows() {
    let dir = Dir::new();
    let mut s = blank_session();
    let preview = run(&mut s, "data.preview", western(&dir));
    assert_eq!(
        (&preview["delimiter"], &preview["encoding"], &preview["encoding_label"]),
        (&json!(";"), &json!("windows-1252"), &json!("Western (Windows-1252)"))
    );
    assert_eq!(preview["rows"].as_array().unwrap().len(), 20);
    assert_eq!(preview["rows"][0], json!(["Jos\u{e9}", "12,5"]));
    assert_eq!(preview["row_count"], json!(41));
    assert_eq!(preview["choices"][0]["kind"], json!("text"));
}

#[test]
fn the_delimiter_and_encoding_of_a_text_file_can_be_chosen() {
    let dir = Dir::new();
    let mut s = blank_session();
    let params = western(&dir);
    // The delimiter and the encoding can be chosen: no line holds a tab, so a tab leaves one column.
    let tab = run(&mut s, "data.preview", with(&params, json!({"delimiter": "tab", "encoding": "Windows-1252", "headers": false})));
    assert_eq!((&tab["delimiter"], &tab["column_count"], &tab["row_count"]), (&json!("\t"), &json!(1), &json!(42)));
    assert_eq!(run(&mut s, "data.preview", with(&params, json!({"delimiter": "semicolon"})))["delimiter"], json!(";"));
    let why = refused(&mut s, "data.preview", with(&params, json!({"delimiter": ";;"})));
    assert!(why.contains("delimiter"), "{why}");
    let why = refused(&mut s, "data.preview", with(&params, json!({"encoding": "latin-9"})));
    assert!(why.contains("windows-1252"), "{why}");
}

#[test]
fn a_tab_separated_file_is_read_at_its_tabs() {
    let dir = Dir::new();
    let mut s = blank_session();
    let set = imported(&mut s, csv(&dir, "t.tsv", "A,x\tB\n1\t2\n"));
    assert_eq!(column_words(&set, "identity"), ["A,x", "B"]);
    assert_eq!(set["source"]["delimiter"], json!("\t"));
}

#[test]
fn an_import_is_one_undo_step_that_brings_the_new_tab_to_the_front() {
    let dir = Dir::new();
    let mut s = blank_session();
    let params = csv(&dir, "costs.csv", COSTS);
    import(&mut s, params.clone());
    run(&mut s, "data.view", json!({"active": null}));
    let before = snapshot(&s);
    let answer = import(&mut s, params);
    assert_eq!(answer["changed"], json!(true));
    let after = snapshot(&s);
    assert_eq!(after.undo_steps, before.undo_steps + 1);
    assert_eq!(after.next_undo.as_deref(), Some("Import Data"));
    let listed = run(&mut s, "data.sets", json!({}));
    assert_eq!((&listed["order"], &listed["active"]), (&json!([1, 2]), &json!(2)));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document(), before.document.as_ref());
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(s.document(), after.document.as_ref());
}

#[test]
fn the_source_record_keeps_what_a_refresh_needs() {
    let dir = Dir::new();
    let mut s = blank_session();
    s.pin_clock(Some(1_799_000_000));
    let path = dir.write("western.csv", b"Name;Cost\nJos\xe9;1\n");
    let set = imported(&mut s, json!({"kind": "csv", "path": path}));
    assert_eq!(
        set["source"],
        json!({"kind": "csv", "path": path, "selection": null, "named_range": false, "headers": true, "delimiter": ";", "encoding": "windows-1252", "columns_kept": null, "rows_left_out": 0})
    );
    assert_eq!(set["time_refreshed"], json!("2027-01-03T18:13:20"));
    assert_eq!(set["settings"], json!({"interval": 0, "overwrite": false, "no_conflict_window": false, "replace_links": "prompt", "options": 0}));
    let source = model(&s, 1).source().unwrap().clone();
    assert_eq!(source.kind, SourceKind::Csv);
    assert!(std::path::Path::new(&*source.path).is_absolute());
}

#[test]
fn a_workbook_selection_is_a_sheet_a_named_range_or_a_typed_range() {
    // A worksheet is named after the worksheet; a named range or a typed range after the file and the range.
    let dir = Dir::new();
    let mut s = blank_session();
    let params = book(&dir);
    let cases = [
        (None, "Data", false, "Data", 3),
        (Some("data"), "Data", false, "Data (2)", 3),
        (Some("Costs"), "Costs", false, "Costs", 1),
        (Some("Prices"), "Prices", true, "book Prices", 2),
        (Some("Data!A1:B3"), "Data!A1:B3", false, "book Data!A1:B3", 2),
        (Some("a1:$B$2"), "Data!A1:B2", false, "book Data!A1:B2", 1),
    ];
    for (selection, kept, named, name, rows) in cases {
        let params = match selection {
            Some(selection) => with(&params, json!({"selection": selection})),
            None => params.clone(),
        };
        let set = imported(&mut s, params);
        assert_eq!(
            (&set["source"]["selection"], &set["source"]["named_range"], &set["name"], &set["rows"]),
            (&json!(kept), &json!(named), &json!(name), &json!(rows)),
            "{selection:?}"
        );
    }
}

#[test]
fn a_worksheet_import_is_named_after_the_worksheet() {
    // The worksheet's name, whichever worksheet it is; a name taken gets the number the data sets use.
    let dir = Dir::new();
    let mut s = blank_session();
    let params = book(&dir);
    let first = imported(&mut s, params.clone());
    assert_eq!((&first["name"], &first["source"]["selection"]), (&json!("Data"), &json!("Data")));
    let second = imported(&mut s, with(&params, json!({"selection": "Costs"})));
    assert_eq!((&second["name"], &second["source"]["selection"]), (&json!("Costs"), &json!("Costs")));
    let again = imported(&mut s, with(&params, json!({"selection": "Costs"})));
    assert_eq!(again["name"], json!("Costs (2)"));
}

#[test]
fn a_selection_the_workbook_has_not_is_refused_naming_the_file() {
    let dir = Dir::new();
    let mut s = blank_session();
    let params = book(&dir);
    for selection in ["Nothing", "Other!A1:B2", "B3:A1", ""] {
        let why = refused(&mut s, "data.import", with(&params, json!({"selection": selection})));
        assert!(why.contains("book.xlsx"), "{selection:?}: {why}");
    }
    // A text file has one table.
    let why = refused(&mut s, "data.import", with(&csv(&dir, "c.csv", COSTS), json!({"selection": "Data"})));
    assert!(why.contains("selection"), "{why}");
    let why = refused(&mut s, "data.import", with(&params, json!({"delimiter": ","})));
    assert!(why.contains("text file"), "{why}");
}

#[test]
fn the_columns_and_rows_left_out_are_recorded_for_a_refresh() {
    let dir = Dir::new();
    let mut s = blank_session();
    let params = csv(&dir, "costs.csv", COSTS);
    let set = imported(&mut s, with(&params, json!({"columns": ["cost", "ID"], "filter": [3, 1]})));
    // The columns and rows keep the order of the file, and the rows are numbered from 1.
    assert_eq!(column_words(&set, "identity"), ["ID", "Cost"]);
    assert_eq!((&set["source"]["columns_kept"], &set["source"]["rows_left_out"]), (&json!(["ID", "Cost"]), &json!(1)));
    let rows = run(&mut s, "data.rows", json!({"set": 1}));
    assert_eq!(rows["rows"], json!([{"id": 1, "values": ["1", "12"], "shapes": []}, {"id": 2, "values": ["3", "7"], "shapes": []}]));
    // A row left out is told by its key values.
    let source = model(&s, 1).source().unwrap().clone();
    assert_eq!(source.rows_left_out, [vec![std::sync::Arc::<str>::from("2")]]);
}

#[test]
fn a_row_left_out_of_a_set_told_apart_by_order_is_recorded_by_its_place() {
    let dir = Dir::new();
    let mut s = blank_session();
    let params = csv(&dir, "costs.csv", COSTS);
    import(&mut s, with(&params, json!({"filter": [3], "key": "row_order"})));
    let source = model(&s, 1).source().unwrap().clone();
    assert_eq!(source.rows_left_out, [vec![std::sync::Arc::<str>::from("1")], vec![std::sync::Arc::<str>::from("2")]]);
    assert_eq!(source.columns_kept, None);
}

#[test]
fn a_preview_offers_a_key_among_the_columns_an_import_would_keep() {
    let dir = Dir::new();
    let mut s = blank_session();
    let params = csv(&dir, "costs.csv", COSTS);
    let preview = run(&mut s, "data.preview", with(&params, json!({"columns": ["Name"]})));
    assert_eq!(preview["key"], json!({"by": "columns", "columns": ["Name"]}));
    let kept: Vec<bool> = preview["columns"].as_array().unwrap().iter().map(|c| c["kept"].as_bool().unwrap()).collect();
    assert_eq!(kept, [false, true, false]);
}

#[test]
fn columns_rows_and_keys_a_table_does_not_have_are_refused() {
    let dir = Dir::new();
    let mut s = blank_session();
    let params = csv(&dir, "costs.csv", COSTS);
    for (more, part) in [
        (json!({"columns": []}), "at least one column"),
        (json!({"columns": ["Salary"]}), "no column"),
        (json!({"columns": ["ID", "id"]}), "twice"),
        (json!({"columns": "ID"}), "columns"),
        (json!({"filter": []}), "at least one row"),
        (json!({"filter": [0]}), "row 0"),
        (json!({"filter": [4]}), "row 4"),
        (json!({"filter": [1, 1]}), "twice"),
        (json!({"filter": ["1"]}), "filter"),
        (json!({"columns": ["Name"], "key": ["ID"]}), "ID"),
    ] {
        let why = refused(&mut s, "data.import", with(&params, more.clone()));
        assert!(why.contains(part), "{more}: {why}");
    }
}

#[test]
fn a_table_with_no_data_rows_is_refused_in_the_readers_words_and_makes_no_data_set() {
    let dir = Dir::new();
    let mut s = blank_session();
    for (name, text) in [("heads.csv", "ID,Name\n"), ("nothing.csv", "")] {
        let why = refused(&mut s, "data.import", csv(&dir, name, text));
        assert!(why.contains("the table has no data rows") && why.contains(name), "{name}: {why}");
    }
    assert_eq!(run(&mut s, "data.sets", json!({}))["sets"], json!([]));
}

#[test]
fn a_preview_answers_the_readers_refusal_beside_the_choices_it_read() {
    let dir = Dir::new();
    let mut s = blank_session();
    let preview = run(&mut s, "data.preview", csv(&dir, "wide.csv", "a,b\n1,2,3\n"));
    assert_eq!(preview["refusal"], json!("line 2 has 3 fields; the first line has 2"));
    assert_eq!(preview["choices"], json!([]));
    // The workbook reads, the selection does not: the choices are there to pick another.
    let preview = run(&mut s, "data.preview", with(&book(&dir), json!({"selection": "Nothing"})));
    assert!(preview["refusal"].as_str().unwrap().contains("Nothing"), "{preview}");
    assert_eq!(preview["choices"].as_array().unwrap().len(), 3);
}

#[test]
fn a_refusal_names_the_file_and_changes_nothing() {
    let dir = Dir::new();
    let mut s = blank_session();
    let why = refused(&mut s, "data.import", csv(&dir, "wide.csv", "a,b\n1,2,3\n"));
    assert_eq!(why, "wide.csv: line 2 has 3 fields; the first line has 2");
    let why = refused(&mut s, "data.import", json!({"kind": "csv", "path": dir.path("absent.csv")}));
    assert!(why.starts_with("absent.csv: "), "{why}");
    let why = refused(&mut s, "data.import", json!({"kind": "xlsx", "path": dir.write("text.xlsx", b"a,b\n1,2\n")}));
    assert!(why.starts_with("text.xlsx: "), "{why}");
}

#[test]
fn the_old_workbook_forms_and_a_file_over_16_mib_are_refused() {
    let dir = Dir::new();
    let mut s = blank_session();
    // The old workbook forms are refused with words that name the forms read, whatever kind is asked for.
    for name in ["old.xls", "old.XLSB", "old.xlw"] {
        for kind in ["xlsx", "csv"] {
            let why = refused(&mut s, "data.import", json!({"kind": kind, "path": dir.write(name, b"x")}));
            assert!(why.contains(".xlsx") && why.contains(".xlsm") && why.contains(name), "{name}: {why}");
        }
    }
    // A file over 16 MiB is refused by its size.
    let big = dir.write("big.csv", &vec![b'a'; (16 << 20) + 1]);
    let why = refused(&mut s, "data.import", json!({"kind": "csv", "path": big}));
    assert!(why.contains("big.csv") && why.contains("16 MiB"), "{why}");
}

#[test]
fn params_that_name_no_file_to_read_are_refused() {
    let mut s = blank_session();
    for (params, part) in [
        (json!({"path": "x.csv"}), "kind"),
        (json!({"kind": "access", "path": "x.csv"}), "csv or xlsx"),
        (json!({"kind": "csv"}), "path"),
        (json!({"kind": "csv", "path": ""}), "path"),
        (json!({"kind": "csv", "path": "x".repeat(5_000)}), "path"),
        (json!({"kind": "csv", "bytes": "not base64 !!"}), "base64"),
    ] {
        let why = refused(&mut s, "data.import", params.clone());
        assert!(why.contains(part), "{params}: {why}");
    }
    assert_eq!(run(&mut s, "data.sets", json!({}))["sets"], json!([]));
}

#[test]
fn bytes_in_the_call_are_read_instead_of_a_file() {
    // The web app has the file's bytes and its name, and keeps only the name.
    let mut s = blank_session();
    let bytes = base64::engine::general_purpose::STANDARD.encode(COSTS);
    let set = imported(&mut s, json!({"kind": "csv", "bytes": bytes, "path": "C:/Users/someone/costs.csv"}));
    assert_eq!((&set["name"], &set["source"]["path"], &set["rows"]), (&json!("costs"), &json!("costs.csv"), &json!(3)));
    // With no name there is still a data set.
    let set = imported(&mut s, json!({"kind": "csv", "bytes": bytes}));
    assert_eq!((&set["name"], &set["source"]["path"]), (&json!("Data"), &json!("")));
    // More text than 16 MiB of bytes can be is refused before it is decoded.
    let long = "A".repeat(23_000_000);
    let why = refused(&mut s, "data.import", json!({"kind": "csv", "bytes": long}));
    assert!(why.contains("16 MiB"), "{why}");
}

#[test]
fn a_source_the_reference_calls_large_imports_whole() {
    let dir = Dir::new();
    let mut s = blank_session();
    let mut text = String::from("ID\n");
    for n in 1..=1_500 {
        text.push_str(&format!("{n}\n"));
    }
    assert_eq!(imported(&mut s, csv(&dir, "large.csv", &text))["rows"], json!(1_500));
}

#[test]
fn formulas_with_no_saved_result_are_read_as_blank_and_counted() {
    let dir = Dir::new();
    let mut s = blank_session();
    let rows = r#"<row><c t="str"><v>A</v></c><c t="str"><v>B</v></c></row><row><c><v>1</v></c><c><f>A2*2</f></c></row><row><c><v>2</v></c><c><f>A3*2</f></c></row>"#;
    let params = json!({"kind": "xlsx", "path": dir.write("formulas.xlsx", &workbook(rows))});
    let note = json!(["2 formula cells had no saved result and were read as blank"]);
    assert_eq!(run(&mut s, "data.preview", params.clone())["notes"], note);
    let answer = import(&mut s, params);
    assert_eq!((&answer["blank_formulas"], &answer["notes"]), (&json!(2), &note));
}
