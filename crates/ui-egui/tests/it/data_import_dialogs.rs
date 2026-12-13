//! In the window: Data, External Data, Custom Import opens the Data Selector, whose pages end in one `data.import`.
//! Quick Import imports a file in one step, links rows to shapes by their text and says how far it got. The files are written by the tests, and all their values are invented.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use diacraft_opc::PackageWriter;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::editing::{edit_window, edit_window_with, key, type_text};
use crate::stencils::{Textures, paint, save_png};
use crate::support::{Rest, TempDir, Window, drag, fast_window_with, press, run_command};

const RELS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const DOC: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const SHEET: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";

/// `ID,Name,Cost` with rows `1,Ann,12`, `2,Bo,20` and `3,Cy,7`.
const COSTS: &str = "ID,Name,Cost\n1,Ann,12\n2,Bo,20\n3,Cy,7\n";

/// A workbook with the sheets `Data` (ID, Name, Cost and three rows) and `Notes`, and the named range `Prices`, which is `Data!A1:B3`.
fn workbook() -> Vec<u8> {
    let types = br#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/></Types>"#;
    let mut zip = PackageWriter::new(types).unwrap();
    let root = format!(r#"<Relationships xmlns="{RELS}"><Relationship Id="w" Type="{DOC}/officeDocument" Target="book.xml"/></Relationships>"#);
    let book = format!(
        r#"<workbook xmlns="{SHEET}" xmlns:r="{DOC}"><sheets><sheet name="Data" sheetId="1" r:id="a"/><sheet name="Notes" sheetId="2" r:id="b"/></sheets><definedNames><definedName name="Prices">Data!$A$1:$B$3</definedName></definedNames></workbook>"#
    );
    let rels = format!(
        r#"<Relationships xmlns="{RELS}"><Relationship Id="a" Type="{DOC}/worksheet" Target="data.xml"/><Relationship Id="b" Type="{DOC}/worksheet" Target="notes.xml"/></Relationships>"#
    );
    let cell = |at: &str, text: &str| format!(r#"<c r="{at}" t="str"><v>{text}</v></c>"#);
    let number = |at: &str, n: u32| format!(r#"<c r="{at}"><v>{n}</v></c>"#);
    let row = |n: u32, cells: String| format!(r#"<row r="{n}">{cells}</row>"#);
    let rows = [
        row(1, cell("A1", "ID") + &cell("B1", "Name") + &cell("C1", "Cost")),
        row(2, number("A2", 1) + &cell("B2", "Ann") + &number("C2", 12)),
        row(3, number("A3", 2) + &cell("B3", "Bo") + &number("C3", 20)),
        row(4, number("A4", 3) + &cell("B4", "Cy") + &number("C4", 7)),
    ]
    .concat();
    let data = format!(r#"<worksheet xmlns="{SHEET}"><sheetData>{rows}</sheetData></worksheet>"#);
    let notes =
        format!(r#"<worksheet xmlns="{SHEET}"><sheetData>{}</sheetData></worksheet>"#, row(1, cell("A1", "Note")) + &row(2, cell("A2", "seen")));
    for (part, xml) in [("/_rels/.rels", root), ("/book.xml", book), ("/_rels/book.xml.rels", rels), ("/data.xml", data), ("/notes.xml", notes)] {
        zip.add_with(part, xml.as_bytes(), Some(false)).unwrap();
    }
    zip.finish().unwrap()
}

fn window() -> Window {
    edit_window([1400.0, 900.0])
}

fn selector(w: &Window) -> Value {
    w.state().window_state()["dataSelector"].clone()
}

fn quick(w: &Window) -> Value {
    w.state().window_state()["quickImport"].clone()
}

fn data_sets(w: &mut Window) -> Vec<Value> {
    w.state_mut().execute("data.sets", &json!({})).unwrap()["sets"].as_array().unwrap().clone()
}

fn identities(set: &Value) -> Vec<String> {
    set["columns"].as_array().unwrap().iter().map(|c| c["identity"].as_str().unwrap().to_owned()).collect()
}

/// A file `name` in `dir` of `bytes`, as the path a person would type.
fn file(dir: &TempDir, name: &str, bytes: &[u8]) -> String {
    let path = dir.file(name);
    std::fs::write(&path, bytes).unwrap();
    path.to_str().unwrap().to_owned()
}

fn enabled(w: &Window, name: &str) -> Option<bool> {
    w.state().element(name).map(|e| e.enabled)
}

fn click_and_rest(w: &mut Window, name: &str) {
    press(w, name);
    w.rest();
}

/// Opens the Data Selector, chooses the source `kind` (`excel` or `csv`), goes to the file page and types `path` there.
fn to_file_page(w: &mut Window, kind: &str, path: &str) {
    run_command(w, "window.dataSelector", json!({}));
    click_and_rest(w, &format!("data.selector.source.{kind}"));
    click_and_rest(w, "data.selector.next");
    assert_eq!(selector(w)["page"], json!("file"), "{}", selector(w));
    click_and_rest(w, "data.selector.file");
    type_text(w, path);
}

/// To the page `page`, by Next as often as it takes (at most four times).
fn next_to(w: &mut Window, page: &str) {
    for _ in 0..4 {
        if selector(w)["page"] == json!(page) {
            return;
        }
        click_and_rest(w, "data.selector.next");
    }
    assert_eq!(selector(w)["page"], json!(page), "{}", selector(w));
}

fn finish(w: &mut Window) {
    click_and_rest(w, "data.selector.finish");
}

/// Types `path` in Quick Import's box and chooses Done.
fn quick_import(w: &mut Window, path: &str) {
    run_command(w, "window.quickImport", json!({}));
    click_and_rest(w, "data.quick.file");
    type_text(w, path);
    click_and_rest(w, "data.quick.done");
}

/// The sources of the first page, in order: its word, its label and whether it can be chosen.
const SOURCES: [(&str, &str, bool); 7] = [
    ("excel", "Excel workbook", true),
    ("csv", "Text file (CSV)", true),
    ("access", "Access database", false),
    ("sharepoint", "SharePoint Foundation list", false),
    ("sqlserver", "SQL Server database", false),
    ("odbc", "Other OLEDB or ODBC data source", false),
    ("previous", "Previously created connection", false),
];

/// Seven sources in order, the five DiaCraft does not read greyed and saying so, Excel chosen, Back and Finish greyed.
#[test]
fn the_first_page_lists_seven_sources_in_order_and_greys_five() {
    let mut w = window();
    run_command(&mut w, "window.dataSelector", json!({}));
    assert_eq!(selector(&w)["page"], json!("source"));
    assert_eq!(selector(&w)["kind"], json!("excel"));
    let mut above = f32::MIN;
    for (word, label, usable) in SOURCES {
        let name = format!("data.selector.source.{word}");
        let row = w.state().element(&name).unwrap_or_else(|| panic!("{name} is not drawn")).clone();
        assert_eq!(row.enabled, usable, "{label}");
        assert!(row.rect.top() > above, "{label} is under the one before it");
        above = row.rect.top();
        let node = w.get_by_label(label);
        assert_eq!(node.accesskit_node().is_disabled(), !usable, "{label}");
        if !usable {
            assert_eq!(node.accesskit_node().description().as_deref(), Some("Not available in DiaCraft"), "{label}");
        }
    }
    for (name, usable) in
        [("data.selector.back", false), ("data.selector.next", true), ("data.selector.finish", false), ("data.selector.cancel", true)]
    {
        assert_eq!(enabled(&w, name), Some(usable), "{name}");
    }
    // A greyed source takes no click.
    click_and_rest(&mut w, "data.selector.source.access");
    assert_eq!(selector(&w)["kind"], json!("excel"));
}

/// Finish on the file page imports the first worksheet and lets the engine choose the key; the wizard closes and the new set is in front.
#[test]
fn finish_on_the_file_page_of_a_two_sheet_workbook_imports_the_first_sheet() {
    let mut w = window();
    let dir = TempDir::new("selector");
    let book = file(&dir, "book.xlsx", &workbook());
    to_file_page(&mut w, "excel", &book);
    assert_eq!(enabled(&w, "data.selector.finish"), Some(true));
    finish(&mut w);
    assert!(selector(&w).is_null(), "Finish closes the wizard: {}", selector(&w));
    let sets = data_sets(&mut w);
    assert_eq!(sets.len(), 1);
    assert_eq!(sets[0]["name"], json!("Data"));
    assert_eq!(sets[0]["source"]["selection"], json!("Data"));
    assert_eq!(sets[0]["rows"], json!(3));
    assert_eq!(sets[0]["key"], json!({"by": "columns", "columns": ["ID"]}));
    let answer = w.state_mut().execute("data.sets", &json!({})).unwrap();
    assert_eq!(answer["active"], sets[0]["id"]);
}

/// With no file typed, Next and Finish are greyed; a file that is not there says so and stays on the page.
#[test]
fn the_file_page_waits_for_a_file_it_can_read() {
    let mut w = window();
    run_command(&mut w, "window.dataSelector", json!({}));
    click_and_rest(&mut w, "data.selector.next");
    for name in ["data.selector.next", "data.selector.finish"] {
        assert_eq!(enabled(&w, name), Some(false), "{name} with nothing typed");
    }
    assert_eq!(enabled(&w, "data.selector.back"), Some(true));
    let dir = TempDir::new("selector");
    let absent = dir.file("absent.xlsx").to_str().unwrap().to_owned();
    click_and_rest(&mut w, "data.selector.file");
    type_text(&mut w, &absent);
    let revision = w.state().session().revision();
    click_and_rest(&mut w, "data.selector.next");
    let st = selector(&w);
    assert_eq!(st["page"], json!("file"), "{st}");
    assert!(st["message"].as_str().is_some_and(|m| m.contains("absent.xlsx")), "{st}");
    finish(&mut w);
    assert!(selector(&w)["message"].as_str().is_some_and(|m| m.contains("absent.xlsx")), "{}", selector(&w));
    assert_eq!(w.state().session().revision(), revision, "a refused import changes nothing");
}

/// The worksheet page lists the worksheets and the named ranges and imports the one chosen, under the engine's name for it.
#[test]
fn the_worksheet_page_imports_the_sheet_chosen() {
    let mut w = window();
    let dir = TempDir::new("selector");
    let book = file(&dir, "book.xlsx", &workbook());
    to_file_page(&mut w, "excel", &book);
    next_to(&mut w, "table");
    assert_eq!(selector(&w)["choices"], json!(["Data", "Notes", "Prices"]));
    assert_eq!(selector(&w)["selection"], json!("Data"));
    assert_eq!(selector(&w)["headers"], json!(true));
    assert_eq!(selector(&w)["headings"], json!(["ID", "Name", "Cost"]));
    click_and_rest(&mut w, "data.selector.choice.1");
    assert_eq!(selector(&w)["selection"], json!("Notes"));
    assert_eq!(selector(&w)["headings"], json!(["Note"]));
    finish(&mut w);
    let sets = data_sets(&mut w);
    assert_eq!(sets[0]["name"], json!("Notes"));
    assert_eq!(sets[0]["source"]["selection"], json!("Notes"));
}

/// The box "First row of data contains column headings", ticked at first.
#[test]
fn a_first_row_that_holds_no_headings_is_data() {
    let mut w = window();
    let dir = TempDir::new("selector");
    let path = file(&dir, "plain.csv", b"1,2\n3,4\n");
    to_file_page(&mut w, "csv", &path);
    next_to(&mut w, "table");
    assert_eq!(selector(&w)["headings"], json!(["1", "2"]));
    click_and_rest(&mut w, "data.selector.headers");
    assert_eq!(selector(&w)["headers"], json!(false));
    assert_eq!(selector(&w)["headings"], json!(["Column 1", "Column 2"]));
    finish(&mut w);
    let sets = data_sets(&mut w);
    assert_eq!(sets[0]["rows"], json!(2));
    assert_eq!(sets[0]["source"]["headers"], json!(false));
}

/// The text page guesses the semicolon of `a;b`, and the person can choose another delimiter.
#[test]
fn the_text_page_guesses_the_delimiter_and_takes_another() {
    let mut w = window();
    let dir = TempDir::new("selector");
    let path = file(&dir, "pairs.csv", b"a;b\n1;2\n");
    to_file_page(&mut w, "csv", &path);
    next_to(&mut w, "table");
    let st = selector(&w);
    assert_eq!(st["delimiter"], json!(";"), "{st}");
    assert_eq!(st["headings"], json!(["a", "b"]));
    assert!(w.state().element("data.selector.preview").is_some(), "the first rows are shown");
    for name in ["comma", "semicolon", "tab", "other"] {
        assert!(w.state().element(&format!("data.selector.delimiter.{name}")).is_some(), "{name}");
    }
    assert_eq!(w.get_by_label("Semicolon").accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
    click_and_rest(&mut w, "data.selector.delimiter.comma");
    assert_eq!(selector(&w)["headings"], json!(["a;b"]));
    click_and_rest(&mut w, "data.selector.delimiter.semicolon");
    assert_eq!(selector(&w)["headings"], json!(["a", "b"]));
    finish(&mut w);
    let sets = data_sets(&mut w);
    assert_eq!(sets[0]["source"]["delimiter"], json!(";"));
    assert_eq!(identities(&sets[0]), ["a", "b"]);
}

/// A delimiter of the person's own, typed beside Other.
#[test]
fn the_text_page_takes_a_delimiter_typed_beside_other() {
    let mut w = window();
    let dir = TempDir::new("selector");
    let path = file(&dir, "bars.txt", b"a|b\n1|2\n");
    to_file_page(&mut w, "csv", &path);
    next_to(&mut w, "table");
    click_and_rest(&mut w, "data.selector.delimiter.other");
    click_and_rest(&mut w, "data.selector.otherDelimiter");
    type_text(&mut w, "|");
    assert_eq!(selector(&w)["headings"], json!(["a", "b"]), "{}", selector(&w));
    finish(&mut w);
    assert_eq!(data_sets(&mut w)[0]["source"]["delimiter"], json!("|"));
}

/// A file that is not UTF-8 is read as Windows-1252, and the page says so.
#[test]
fn the_text_page_names_the_encoding_it_read() {
    let mut w = window();
    let dir = TempDir::new("selector");
    let path = file(&dir, "western.csv", b"Name\nJos\xe9\n");
    to_file_page(&mut w, "csv", &path);
    next_to(&mut w, "table");
    assert_eq!(selector(&w)["encoding"], json!("windows-1252"), "{}", selector(&w));
    w.get_by_label("Encoding: Western (Windows-1252)");
    finish(&mut w);
    assert_eq!(data_sets(&mut w)[0]["source"]["encoding"], json!("windows-1252"));
}

/// Select Columns and Select Rows are check lists, all ticked at first, and only what stays ticked is imported.
#[test]
fn select_columns_and_rows_keep_what_stays_ticked() {
    let mut w = window();
    let dir = TempDir::new("selector");
    let path = file(&dir, "costs.csv", COSTS.as_bytes());
    to_file_page(&mut w, "csv", &path);
    next_to(&mut w, "choose");
    assert_eq!((&selector(&w)["columnsKept"], &selector(&w)["rowsKept"]), (&json!(3), &json!(3)));
    click_and_rest(&mut w, "data.selector.selectColumns");
    assert_eq!(selector(&w)["box"], json!("columns"));
    click_and_rest(&mut w, "data.columns.1");
    click_and_rest(&mut w, "data.box.ok");
    assert_eq!(selector(&w)["box"], Value::Null);
    assert_eq!(selector(&w)["columnsKept"], json!(2));
    click_and_rest(&mut w, "data.selector.selectRows");
    assert_eq!(selector(&w)["box"], json!("rows"));
    click_and_rest(&mut w, "data.rows.1");
    click_and_rest(&mut w, "data.box.ok");
    assert_eq!(selector(&w)["rowsKept"], json!(2));
    finish(&mut w);
    let sets = data_sets(&mut w);
    assert_eq!(identities(&sets[0]), ["ID", "Cost"]);
    assert_eq!(sets[0]["rows"], json!(2));
    let rows = w.state_mut().execute("data.rows", &json!({"set": 1})).unwrap();
    assert_eq!(rows["rows"][1]["values"], json!(["3", "7"]), "the second row, Bo's, was left out");
}

/// Select All and Clear All; an empty choice is refused in words and the box stays, and Cancel keeps what was there.
#[test]
fn the_rows_box_has_select_all_and_clear_all_and_keeps_one_row_at_least() {
    let mut w = window();
    let dir = TempDir::new("selector");
    let path = file(&dir, "costs.csv", COSTS.as_bytes());
    to_file_page(&mut w, "csv", &path);
    next_to(&mut w, "choose");
    click_and_rest(&mut w, "data.selector.selectRows");
    click_and_rest(&mut w, "data.rows.clearAll");
    click_and_rest(&mut w, "data.box.ok");
    assert_eq!(selector(&w)["box"], json!("rows"), "no row is no import");
    assert!(selector(&w)["message"].as_str().is_some_and(|m| m.contains("at least one row")), "{}", selector(&w));
    click_and_rest(&mut w, "data.rows.selectAll");
    click_and_rest(&mut w, "data.rows.0");
    click_and_rest(&mut w, "data.box.cancel");
    assert_eq!(selector(&w)["rowsKept"], json!(3), "Cancel keeps the ticks as they were");
    // Escape closes the box and not the wizard.
    click_and_rest(&mut w, "data.selector.selectColumns");
    key(&mut w, egui::Key::Escape, egui::Modifiers::NONE);
    assert_eq!(selector(&w)["box"], Value::Null);
    assert_eq!(selector(&w)["page"], json!("choose"));
}

/// The key page suggests the first column whose values are all there and all different, and offers row order.
#[test]
fn the_key_page_suggests_a_column_and_offers_row_order() {
    let mut w = window();
    let dir = TempDir::new("selector");
    let path = file(&dir, "costs.csv", COSTS.as_bytes());
    to_file_page(&mut w, "csv", &path);
    next_to(&mut w, "key");
    assert_eq!(selector(&w)["key"], json!(["ID"]));
    assert_eq!(enabled(&w, "data.selector.next"), Some(false), "the key page is the last");
    click_and_rest(&mut w, "data.selector.keyOrder");
    assert_eq!(selector(&w)["key"], json!("row_order"));
    finish(&mut w);
    assert_eq!(data_sets(&mut w)[0]["key"], json!({"by": "row_order"}));
}

/// The key page marks the column the engine suggests "Recommended", only that column, and the mark stays when another column is ticked.
#[test]
fn the_key_page_marks_the_suggested_column_recommended() {
    let mut w = window();
    let dir = TempDir::new("selector");
    let path = file(&dir, "costs.csv", COSTS.as_bytes());
    to_file_page(&mut w, "csv", &path);
    next_to(&mut w, "key");
    assert_eq!(selector(&w)["key"], json!(["ID"]));
    w.get_by_label("ID (Recommended)");
    for label in ["Name", "Cost"] {
        assert!(w.query_by_label(label).is_some(), "{label} keeps its name alone");
    }
    for label in ["ID", "Name (Recommended)", "Cost (Recommended)"] {
        assert!(w.query_by_label(label).is_none(), "{label} is not a row's label");
    }
    click_and_rest(&mut w, "data.selector.key.1");
    assert_eq!(selector(&w)["key"], json!(["ID", "Name"]));
    w.get_by_label("ID (Recommended)");
    assert!(w.query_by_label("Name (Recommended)").is_none(), "only the suggested column is marked");
    finish(&mut w);
    assert_eq!(data_sets(&mut w)[0]["key"], json!({"by": "columns", "columns": ["ID", "Name"]}));
}

/// Several columns together make a key, and a key of no column is refused in words.
#[test]
fn the_key_page_takes_several_columns() {
    let mut w = window();
    let dir = TempDir::new("selector");
    let path = file(&dir, "costs.csv", COSTS.as_bytes());
    to_file_page(&mut w, "csv", &path);
    next_to(&mut w, "key");
    click_and_rest(&mut w, "data.selector.key.0");
    finish(&mut w);
    assert!(selector(&w)["message"].as_str().is_some_and(|m| m.contains("at least one column")), "{}", selector(&w));
    click_and_rest(&mut w, "data.selector.key.1");
    click_and_rest(&mut w, "data.selector.key.2");
    assert_eq!(selector(&w)["key"], json!(["Name", "Cost"]));
    finish(&mut w);
    assert_eq!(data_sets(&mut w)[0]["key"], json!({"by": "columns", "columns": ["Name", "Cost"]}));
}

/// Select Custom Range opens a box with a range field over a read-only grid of the chosen sheet, and dragging over cells fills the field.
#[test]
fn select_custom_range_fills_the_field_by_dragging_over_cells() {
    let mut w = window();
    let dir = TempDir::new("selector");
    let book = file(&dir, "book.xlsx", &workbook());
    to_file_page(&mut w, "excel", &book);
    next_to(&mut w, "table");
    let revision = w.state().session().revision();
    click_and_rest(&mut w, "data.selector.customRange");
    assert_eq!(selector(&w)["box"], json!("range"));
    let from = w.state().element("data.range.cell.A1").expect("cell A1 is drawn").rect.center();
    let to = w.state().element("data.range.cell.B3").expect("cell B3 is drawn").rect.center();
    drag(&mut w, from, to - from);
    w.rest();
    assert_eq!(selector(&w)["range"], json!("Data!A1:B3"), "{}", selector(&w));
    click_and_rest(&mut w, "data.box.ok");
    assert_eq!(selector(&w)["selection"], json!("Data!A1:B3"), "{}", selector(&w));
    assert_eq!(selector(&w)["headings"], json!(["ID", "Name"]));
    assert_eq!(w.state().session().revision(), revision, "choosing a range changes nothing");
    finish(&mut w);
    let sets = data_sets(&mut w);
    assert_eq!(sets[0]["source"]["selection"], json!("Data!A1:B3"));
    assert_eq!(sets[0]["rows"], json!(2));
}

/// A range typed in the field that the workbook has none of is refused in words, and the box stays.
#[test]
fn a_range_that_is_not_there_is_refused_in_the_box() {
    let mut w = window();
    let dir = TempDir::new("selector");
    let book = file(&dir, "book.xlsx", &workbook());
    to_file_page(&mut w, "excel", &book);
    next_to(&mut w, "table");
    click_and_rest(&mut w, "data.selector.customRange");
    click_and_rest(&mut w, "data.range.field");
    type_text(&mut w, "Nothing!A1:B2");
    click_and_rest(&mut w, "data.box.ok");
    assert_eq!(selector(&w)["box"], json!("range"));
    assert!(selector(&w)["message"].as_str().is_some_and(|m| m.contains("Nothing")), "{}", selector(&w));
    click_and_rest(&mut w, "data.box.cancel");
    assert_eq!(selector(&w)["selection"], json!("Data"), "Cancel keeps the sheet");
}

/// Back goes one page back with the choices kept, and Cancel and Escape close the wizard without a change.
#[test]
fn back_keeps_the_choices_and_cancel_changes_nothing() {
    let mut w = window();
    let dir = TempDir::new("selector");
    let path = file(&dir, "pairs.csv", b"a;b\n1;2\n");
    let revision = w.state().session().revision();
    to_file_page(&mut w, "csv", &path);
    next_to(&mut w, "choose");
    click_and_rest(&mut w, "data.selector.back");
    assert_eq!(selector(&w)["page"], json!("table"));
    click_and_rest(&mut w, "data.selector.back");
    assert_eq!(selector(&w)["page"], json!("file"));
    assert_eq!(selector(&w)["path"], json!(path));
    click_and_rest(&mut w, "data.selector.back");
    assert_eq!(selector(&w)["page"], json!("source"));
    assert_eq!(selector(&w)["kind"], json!("csv"));
    click_and_rest(&mut w, "data.selector.cancel");
    assert!(selector(&w).is_null());
    run_command(&mut w, "window.dataSelector", json!({}));
    key(&mut w, egui::Key::Escape, egui::Modifiers::NONE);
    assert!(selector(&w).is_null());
    assert_eq!(w.state().session().revision(), revision);
    assert!(data_sets(&mut w).is_empty());
}

/// The ribbon's two buttons open the two dialogs, and the window commands close them.
#[test]
fn the_data_tab_buttons_open_the_two_dialogs() {
    let mut w = window();
    run_command(&mut w, "window.tab", json!({"tab": "Data"}));
    for (control, open) in [("QuickDataLinkDataToShapes", true), ("DataLinkDataToShapes", false)] {
        let name = format!("ribbon.Data.{control}");
        assert_eq!(enabled(&w, &name), Some(true), "{control} works with a drawing open");
        click_and_rest(&mut w, &name);
        assert_eq!(quick(&w).is_null(), !open, "{control}");
        assert_eq!(selector(&w).is_null(), open, "{control}");
        run_command(&mut w, if open { "window.quickImport" } else { "window.dataSelector" }, json!({"close": true}));
        assert!(quick(&w).is_null() && selector(&w).is_null());
    }
}

/// A drawing that takes the place of the one on view closes the dialogs, which were about it.
#[test]
fn a_new_drawing_closes_the_dialogs() {
    let mut w = window();
    run_command(&mut w, "window.dataSelector", json!({}));
    run_command(&mut w, "file.new", json!({}));
    assert!(selector(&w).is_null(), "{}", selector(&w));
    run_command(&mut w, "window.quickImport", json!({}));
    run_command(&mut w, "file.new", json!({}));
    assert!(quick(&w).is_null(), "{}", quick(&w));
}

/// Quick Import of a CSV file makes a data set, shows the four phases, and brings up the External Data window when the build has it.
#[test]
fn quick_import_of_a_csv_makes_a_set_and_opens_the_window() {
    let mut w = window();
    let dir = TempDir::new("selector");
    let path = file(&dir, "costs.csv", COSTS.as_bytes());
    quick_import(&mut w, &path);
    let sets = data_sets(&mut w);
    assert_eq!(sets.len(), 1);
    assert_eq!(sets[0]["name"], json!("costs"));
    assert_eq!(sets[0]["rows"], json!(3));
    let st = quick(&w);
    assert_eq!(st["stage"], json!("done"), "{st}");
    assert_eq!(st["set"], sets[0]["id"]);
    let names: Vec<&str> = st["phases"].as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Identify source data", "Import rows", "Link data to diagram shapes", "Apply data graphics"]);
    assert_eq!((&st["phases"][0]["state"], &st["phases"][1]["state"]), (&json!("done"), &json!("done")), "{st}");
    assert_eq!(enabled(&w, "data.quick.cancel"), Some(false), "there is nothing to cancel once it runs");
    for name in ["data.quick.close", "data.quick.done"] {
        assert_eq!(enabled(&w, name), Some(true), "{name}");
    }
    if diacraft_ui_egui::commands::find_ui_command("window.externalData").is_some() {
        assert_eq!(w.state().window_state()["externalData"]["shown"], json!(true));
    }
    click_and_rest(&mut w, "data.quick.done");
    assert!(quick(&w).is_null());
}

/// The first column from the left in which a value is the text of a shape links the rows, and the linked shapes get a data graphic. Without the link command the
/// box says that linking is not part of the build, and the data is imported all the same.
#[test]
fn quick_import_links_the_shapes_whose_text_is_a_value() {
    let mut w = window();
    let mut ids = Vec::new();
    for (text, x) in [("Ann", 2.0), ("Bo", 5.0), ("Nobody", 8.0)] {
        let id = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 4.0})).unwrap()["id"].as_u64().unwrap();
        run_command(&mut w, "shape.set_text", json!({"id": id, "text": text}));
        ids.push(id);
    }
    let dir = TempDir::new("selector");
    let path = file(&dir, "costs.csv", COSTS.as_bytes());
    quick_import(&mut w, &path);
    let st = quick(&w);
    assert_eq!(st["stage"], json!("done"), "{st}");
    let rows = w.state_mut().execute("data.rows", &json!({"set": 1})).unwrap();
    let linked: Vec<usize> = rows["rows"].as_array().unwrap().iter().map(|r| r["shapes"].as_array().unwrap().len()).collect();
    if diacraft_engine::find_command("data.autolink").is_some() {
        assert_eq!(st["phases"][2]["state"], json!("done"), "{st}");
        assert_eq!(st["phases"][3]["state"], json!("done"), "{st}");
        assert_eq!(linked, [1, 1, 0], "Ann and Bo, by the Name column; Nobody is no row's value");
    } else {
        assert_eq!(st["phases"][2]["state"], json!("skipped"), "{st}");
        assert_eq!(st["phases"][3]["state"], json!("skipped"), "{st}");
        assert_eq!(linked, [0, 0, 0]);
    }
}

/// With no shape whose text is a value, nothing is linked and the box says so.
#[test]
fn quick_import_with_no_matching_shape_links_nothing() {
    let mut w = window();
    let dir = TempDir::new("selector");
    let path = file(&dir, "costs.csv", COSTS.as_bytes());
    quick_import(&mut w, &path);
    let st = quick(&w);
    assert_eq!(st["phases"][2]["state"], json!("skipped"), "{st}");
    assert_eq!(st["phases"][3]["state"], json!("skipped"), "{st}");
}

/// A file that cannot be imported names itself and the reason, offers Custom Import, and changes nothing.
#[test]
fn a_quick_import_that_fails_names_the_file_and_offers_custom_import() {
    let mut w = window();
    let dir = TempDir::new("selector");
    let path = file(&dir, "headings.csv", b"ID,Name\n");
    let revision = w.state().session().revision();
    quick_import(&mut w, &path);
    let st = quick(&w);
    assert_eq!(st["stage"], json!("failed"), "{st}");
    let words = st["message"].as_str().unwrap();
    assert!(words.contains("headings.csv") && words.contains("no data rows"), "{words}");
    assert_eq!(w.state().session().revision(), revision);
    assert!(data_sets(&mut w).is_empty());
    click_and_rest(&mut w, "data.quick.custom");
    assert!(quick(&w).is_null());
    let sel = selector(&w);
    assert_eq!((&sel["page"], &sel["kind"], &sel["path"]), (&json!("file"), &json!("csv"), &json!(path)), "{sel}");
}

/// An older workbook is refused in words that name the forms read.
#[test]
fn an_older_workbook_is_refused_with_the_forms_read() {
    let mut w = window();
    let dir = TempDir::new("selector");
    let path = file(&dir, "old.xls", b"not a workbook");
    quick_import(&mut w, &path);
    let st = quick(&w);
    assert_eq!(st["stage"], json!("failed"), "{st}");
    assert!(st["message"].as_str().is_some_and(|m| m.contains("old.xls") && m.contains(".xlsx")), "{st}");
}

/// Done with nothing typed says so and stays; Cancel closes the box.
#[test]
fn quick_import_waits_for_a_file() {
    let mut w = window();
    run_command(&mut w, "window.quickImport", json!({}));
    click_and_rest(&mut w, "data.quick.done");
    assert_eq!(quick(&w)["stage"], json!("box"));
    assert!(quick(&w)["message"].as_str().is_some_and(|m| m.contains("Choose")), "{}", quick(&w));
    click_and_rest(&mut w, "data.quick.cancel");
    assert!(quick(&w).is_null());
}

/// The files used before are offered again, none at first.
#[test]
fn the_files_used_before_are_listed_again() {
    let mut w = window();
    run_command(&mut w, "window.quickImport", json!({}));
    assert_eq!(quick(&w)["recent"], json!([]));
    run_command(&mut w, "window.quickImport", json!({"close": true}));
    let dir = TempDir::new("selector");
    let path = file(&dir, "costs.csv", COSTS.as_bytes());
    quick_import(&mut w, &path);
    click_and_rest(&mut w, "data.quick.done");
    run_command(&mut w, "window.quickImport", json!({}));
    assert_eq!(quick(&w)["recent"], json!([path]));
    click_and_rest(&mut w, "data.quick.recent");
    click_and_rest(&mut w, "data.quick.recent.0");
    assert_eq!(quick(&w)["path"], json!(path));
}

/// A window of a start with the person's settings in `host`, and the notes the settings file gave.
fn window_on(host: &Arc<MemoryHost>) -> (Window, Vec<String>) {
    let (profile, report) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    (edit_window_with([1400.0, 900.0], |app| app.with_prefs(profile)), report.notes)
}

/// The workbooks used before are kept with the person's settings. One run imports a workbook and closes; a new run, made from the same settings, offers the workbook on the
/// workbook page of the Data Selector, as it did in the run before, and none on the text file page.
#[test]
fn the_workbooks_used_before_are_offered_again_by_the_next_run() {
    let host = Arc::new(MemoryHost::default());
    let dir = TempDir::new("selector");
    let book = file(&dir, "book.xlsx", &workbook());
    let (mut first, _) = window_on(&host);
    to_file_page(&mut first, "excel", &book);
    assert_eq!(enabled(&first, "data.selector.recent"), Some(false), "none at first");
    finish(&mut first);
    assert_eq!(data_sets(&mut first).len(), 1);
    first.state_mut().prefs_mut().unwrap().flush().unwrap();
    drop(first);

    let (mut second, notes) = window_on(&host);
    assert!(notes.is_empty(), "{notes:?}");
    run_command(&mut second, "window.dataSelector", json!({}));
    click_and_rest(&mut second, "data.selector.source.excel");
    click_and_rest(&mut second, "data.selector.next");
    assert_eq!(enabled(&second, "data.selector.recent"), Some(true), "the new run offers the workbook");
    click_and_rest(&mut second, "data.selector.recent");
    click_and_rest(&mut second, "data.selector.recent.0");
    assert_eq!(selector(&second)["path"], json!(book));
    assert!(second.state().element("data.selector.recent.1").is_none(), "one workbook was used");
    // The text file page offers workbooks never.
    click_and_rest(&mut second, "data.selector.back");
    click_and_rest(&mut second, "data.selector.source.csv");
    click_and_rest(&mut second, "data.selector.next");
    assert_eq!(enabled(&second, "data.selector.recent"), Some(false));
}

/// The list kept is the one the window keeps: newest first, at most ten. A file the person has since deleted stays in it.
#[test]
fn the_files_kept_are_newest_first_and_ten_at_most_and_a_missing_file_stays() {
    let host = Arc::new(MemoryHost::default());
    let dir = TempDir::new("selector");
    let (mut first, _) = window_on(&host);
    let paths: Vec<String> = (0..12).map(|n| file(&dir, &format!("part{n}.csv"), COSTS.as_bytes())).collect();
    for path in &paths {
        quick_import(&mut first, path);
        click_and_rest(&mut first, "data.quick.done");
    }
    std::fs::remove_file(&paths[11]).unwrap();
    first.state_mut().prefs_mut().unwrap().flush().unwrap();
    drop(first);

    let (mut second, notes) = window_on(&host);
    assert!(notes.is_empty(), "{notes:?}");
    run_command(&mut second, "window.quickImport", json!({}));
    let want: Vec<&String> = (2..12).rev().map(|n| &paths[n]).collect();
    assert_eq!(quick(&second)["recent"], json!(want), "the ten newest, newest first, the missing file among them");
}

/// A settings file with no list reads none; one with a list nobody wrote by hand of the window's own (empty, repeated, too long, a control character, more than ten) is brought into
/// range, with a note in words.
#[test]
fn a_settings_file_with_no_list_offers_none_and_one_with_a_bad_list_is_brought_into_range() {
    let none = Arc::new(MemoryHost::default());
    none.set_config("[interface]\nrecent_count = 3\n");
    let (mut w, notes) = window_on(&none);
    assert!(notes.is_empty(), "{notes:?}");
    run_command(&mut w, "window.quickImport", json!({}));
    assert_eq!(quick(&w)["recent"], json!([]));

    let bad = Arc::new(MemoryHost::default());
    let long = format!("{}.csv", "x".repeat(5_000));
    let mut list: Vec<String> = vec![String::new(), "   ".to_owned(), "a.csv".to_owned(), "a.csv".to_owned(), long, "b\u{7}.csv".to_owned()];
    list.extend((0..12).map(|n| format!("n{n}.csv")));
    let quoted: Vec<String> =
        list.iter().map(|path| format!("\"{}\"", path.replace('\\', "\\\\").replace('"', "\\\"").replace('\u{7}', "\\u0007"))).collect();
    bad.set_config(&format!("[interface]\ndata_files = [{}]\n", quoted.join(", ")));
    let (mut w, notes) = window_on(&bad);
    assert!(notes.iter().any(|n| n.contains("interface.data_files")), "{notes:?}");
    run_command(&mut w, "window.quickImport", json!({}));
    let listed: Vec<String> = quick(&w)["recent"].as_array().unwrap().iter().map(|p| p.as_str().unwrap().to_owned()).collect();
    assert_eq!(listed.len(), 10, "{listed:?}");
    assert_eq!(listed[0], "a.csv");
    assert_eq!(listed[1], "n0.csv");
    assert!(listed.iter().all(|p| !p.trim().is_empty() && p.chars().count() <= 4_096 && !p.contains('\u{7}')), "{listed:?}");
}

/// The dialogs fit a small window: their buttons stay inside it.
#[test]
fn the_dialogs_fit_a_small_window() {
    let mut w = edit_window([800.0, 560.0]);
    let dir = TempDir::new("selector");
    let book = file(&dir, "book.xlsx", &workbook());
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 560.0));
    let fits = |w: &Window, names: &[&str]| {
        for name in names {
            let e = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn"));
            assert!(screen.contains_rect(e.rect), "{name} is at {:?}", e.rect);
        }
    };
    let buttons = ["data.selector.cancel", "data.selector.back", "data.selector.next", "data.selector.finish"];
    to_file_page(&mut w, "excel", &book);
    fits(&w, &buttons);
    for page in ["table", "choose", "key"] {
        next_to(&mut w, page);
        fits(&w, &buttons);
    }
    click_and_rest(&mut w, "data.selector.back");
    click_and_rest(&mut w, "data.selector.back");
    click_and_rest(&mut w, "data.selector.customRange");
    fits(&w, &["data.box.ok", "data.box.cancel"]);
    click_and_rest(&mut w, "data.box.cancel");
    click_and_rest(&mut w, "data.selector.cancel");
    quick_import(&mut w, &book);
    fits(&w, &["data.quick.cancel", "data.quick.done"]);
}

/// Writes the window's frame as `<name>.png` into `frames`.
fn picture(w: &mut Window, textures: &Textures, frames: &std::path::Path, name: &str) {
    w.advance(Duration::from_secs(1));
    w.rest();
    save_png(&frames.join(format!("{name}.png")), paint(w, textures));
}

/// Pictures of the Data Selector's file page in a run that finds the workbooks of the run before, with the arrow's list shut and open, written to the folder `DATA_FILES_LOOK` names, for a
/// person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Data Selector to DATA_FILES_LOOK, for a person to look at"]
fn a_look_at_the_files_a_new_run_offers() {
    let frames = PathBuf::from(std::env::var_os("DATA_FILES_LOOK").expect("DATA_FILES_LOOK names the folder to write to"));
    let host = Arc::new(MemoryHost::default());
    let dir = TempDir::new("selector");
    let paths = [file(&dir, "book.xlsx", &workbook()), file(&dir, "plan.xlsx", &workbook())];
    let (mut first, _) = window_on(&host);
    for path in &paths {
        to_file_page(&mut first, "excel", path);
        finish(&mut first);
    }
    first.state_mut().prefs_mut().unwrap().flush().unwrap();
    drop(first);

    let textures = Textures::default();
    let (profile, _) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer()).with_prefs(profile);
    let mut w = fast_window_with(app, [900.0, 600.0], textures.clone());
    w.rest();
    run_command(&mut w, "window.dataSelector", json!({}));
    click_and_rest(&mut w, "data.selector.source.excel");
    click_and_rest(&mut w, "data.selector.next");
    picture(&mut w, &textures, &frames, "1-file-page-of-the-next-run");
    click_and_rest(&mut w, "data.selector.recent");
    picture(&mut w, &textures, &frames, "2-arrow-open");
}

/// Writes pictures of the dialogs into the folder `DATA_IMPORT_FRAMES` names, for a person to look at. Nothing is asserted on them.
#[test]
fn pictures_of_the_dialogs() {
    let Some(frames) = std::env::var_os("DATA_IMPORT_FRAMES").map(PathBuf::from) else { return };
    let dir = TempDir::new("selector");
    let book = file(&dir, "book.xlsx", &workbook());
    let pairs = file(&dir, "pairs.csv", b"Part;Price;Stock\nBolt;0,10;400\nNut;0,05;900\n");
    let costs = file(&dir, "costs.csv", COSTS.as_bytes());
    let empty = file(&dir, "headings.csv", b"ID,Name\n");
    for (size, tag) in [([1400.0, 900.0], "wide"), ([800.0, 560.0], "narrow")] {
        let textures = Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let mut w = fast_window_with(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), size, textures.clone());
        w.rest();
        let shot = |w: &mut Window, name: &str| picture(w, &textures, &frames, &format!("{tag}-{name}"));
        run_command(&mut w, "window.dataSelector", json!({}));
        shot(&mut w, "01-source");
        click_and_rest(&mut w, "data.selector.next");
        shot(&mut w, "02-file-empty");
        click_and_rest(&mut w, "data.selector.file");
        type_text(&mut w, &book);
        shot(&mut w, "03-file");
        next_to(&mut w, "table");
        shot(&mut w, "04-sheets");
        click_and_rest(&mut w, "data.selector.customRange");
        let from = w.state().element("data.range.cell.A1").expect("cell A1").rect.center();
        let to = w.state().element("data.range.cell.B3").expect("cell B3").rect.center();
        drag(&mut w, from, to - from);
        shot(&mut w, "05-range");
        click_and_rest(&mut w, "data.box.cancel");
        next_to(&mut w, "choose");
        shot(&mut w, "06-choose");
        click_and_rest(&mut w, "data.selector.selectColumns");
        shot(&mut w, "07-columns");
        click_and_rest(&mut w, "data.box.cancel");
        click_and_rest(&mut w, "data.selector.selectRows");
        shot(&mut w, "08-rows");
        click_and_rest(&mut w, "data.box.cancel");
        next_to(&mut w, "key");
        shot(&mut w, "09-key");
        click_and_rest(&mut w, "data.selector.cancel");
        to_file_page(&mut w, "csv", &pairs);
        next_to(&mut w, "table");
        shot(&mut w, "10-text");
        click_and_rest(&mut w, "data.selector.cancel");
        run_command(&mut w, "window.quickImport", json!({}));
        shot(&mut w, "11-quick");
        click_and_rest(&mut w, "data.quick.cancel");
        quick_import(&mut w, &costs);
        shot(&mut w, "12-quick-done");
        click_and_rest(&mut w, "data.quick.done");
        quick_import(&mut w, &empty);
        shot(&mut w, "13-quick-failed");
        click_and_rest(&mut w, "data.quick.close");
    }
}
