//! In the window: Review > Reports > Shape Reports opens DiaCraft's Reports dialog over its ten reports, on Inventory; Run opens the Run Report step,
//! whose OK with Table on the page places the chosen report's table on the page on view as one undo step and selects it, and with CSV file writes the report as a CSV file
//! A report that matches nothing says so in the step and changes nothing; Close and Escape change nothing. A drop of a report master's tile places the
//! table at the drop point, or says in the status bar that nothing matched.
//! The shapes come from the tests' own fixture family (`stencil::synthetic::reports`), installed on the test's thread before the window is made.

use std::path::PathBuf;
use std::sync::Arc;

use diacraft_engine::stencil::synthetic::{Installed, reports};
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::editing::{drag_tile_to, edit_window, edit_window_with, key, shape_ids};
use crate::effects_pane::type_in;
use crate::stencils::{Textures, paint, save_png};
use crate::support::{Rest, TempDir, Window, fast_window_with, press, run_command};

fn window_with_fixtures() -> (Installed, Window) {
    let held = reports::install();
    let w = edit_window([1400.0, 900.0]);
    (held, w)
}

fn chosen(w: &Window) -> Value {
    w.state().window_state()["shapeReports"].clone()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn page(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

/// A shape of the fixture family dropped by the command, with a Shape Data value set: its `ID`.
fn dropped_with(w: &mut Window, master: &str, row: &str, value: &str, x: f64) -> u32 {
    let page = page(w);
    let made = w.state_mut().execute("shape.drop", &json!({"master": master, "page": page, "x": x, "y": 2.0})).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    w.state_mut().execute("shapedata.set", &json!({"id": id, "row": row, "value": value})).unwrap();
    w.rest();
    id
}

fn open_from_ribbon(w: &mut Window) {
    run_command(w, "window.tab", json!({"tab": "Review"}));
    assert!(chosen(w).is_null(), "closed to begin with");
    let control = w.state().element("ribbon.Review.ShapeReports").expect("Shape Reports is drawn").clone();
    assert!(control.enabled, "Shape Reports works with a drawing open");
    press(w, "ribbon.Review.ShapeReports");
    w.rest();
}

#[test]
fn shape_reports_opens_the_dialog_with_the_ten_reports_and_changes_nothing() {
    let (_held, mut w) = window_with_fixtures();
    let revision = w.state().session().revision();
    open_from_ribbon(&mut w);
    assert_eq!(chosen(&w), "inventory", "the first report, Inventory, is chosen");
    assert_eq!(diacraft_engine::report::REPORTS.len(), 10);
    let mut tops = Vec::new();
    let mut bottom = 0.0_f32;
    for r in diacraft_engine::report::REPORTS {
        let e = w.state().element(&format!("reports.item.{}", r.id)).unwrap_or_else(|| panic!("{} is not listed", r.id)).clone();
        tops.push(e.rect.min.y);
        bottom = bottom.max(e.rect.max.y);
    }
    assert!(tops.windows(2).all(|p| p[0] < p[1]), "listed in order: {tops:?}");
    // The ten names show without a scroll bar in a window this tall: the last row ends inside the list.
    let list = w.state().element("reports.list").expect("the list is drawn").clone();
    assert!(bottom <= list.rect.max.y + 0.5, "the last report is in view: {bottom} past {:?}", list.rect);
    for name in ["reports.description", "reports.columns", "reports.run", "reports.close"] {
        assert!(w.state().element(name).is_some(), "{name} is drawn");
    }
    // A click on another report chooses it.
    press(&mut w, "reports.item.valve-list");
    w.rest();
    assert_eq!(chosen(&w), "valve-list");
    // Close changes nothing, nor does Escape.
    press(&mut w, "reports.close");
    w.rest();
    assert!(chosen(&w).is_null());
    run_command(&mut w, "window.shapeReports", json!({"report": "Space report"}));
    assert_eq!(chosen(&w), "space-report", "the command chooses a report by its name");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(chosen(&w).is_null(), "Escape is Close");
    run_command(&mut w, "window.shapeReports", json!({}));
    run_command(&mut w, "window.shapeReports", json!({"close": true}));
    assert!(chosen(&w).is_null(), "the command closes it");
    assert!(w.state_mut().execute("window.shapeReports", &json!({"report": "no such report"})).is_err());
    assert_eq!(w.state().session().revision(), revision, "the drawing was never touched");
}

#[test]
fn run_places_the_chosen_reports_table_and_selects_it() {
    let (_held, mut w) = window_with_fixtures();
    dropped_with(&mut w, reports::VESSEL, "Description", "V1", 2.0);
    let steps = undo_steps(&w);
    let shapes = shape_ids(&w).len();
    open_from_ribbon(&mut w);
    press(&mut w, "reports.item.equipment-list");
    w.rest();
    press(&mut w, "reports.run");
    w.rest();
    assert_eq!(chosen(&w), "equipment-list", "Run opens the step and places nothing yet");
    assert_eq!(undo_steps(&w), steps, "no table yet");
    press(&mut w, "runreport.ok");
    w.rest();
    assert!(chosen(&w).is_null(), "the dialog closes once the table is placed");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), shapes + 1, "the table is added");
    let table = *ids.last().unwrap();
    assert_eq!(w.state().window_state()["selection"], json!([table]), "the table is selected");
    assert!(w.state().notice().is_some_and(|n| n.contains("Equipment list")), "{:?}", w.state().notice());
    // Undo takes it away.
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(shape_ids(&w).len(), shapes);
}

#[test]
fn run_of_a_report_that_matches_nothing_says_so_and_changes_nothing() {
    let (_held, mut w) = window_with_fixtures();
    let revision = w.state().session().revision();
    open_from_ribbon(&mut w);
    press(&mut w, "reports.item.pipeline-list");
    w.rest();
    press(&mut w, "reports.run");
    w.rest();
    press(&mut w, "runreport.ok");
    w.rest();
    assert_eq!(chosen(&w), "pipeline-list", "the dialog stays open");
    let said = w.state().window_state()["shapeReportsRun"]["message"].as_str().unwrap_or_default().to_owned();
    assert!(said.contains("Pipeline list"), "{said}");
    assert!(w.state().element("runreport.message").is_some());
    assert_eq!(w.state().session().revision(), revision, "nothing changed");
}

#[test]
fn a_drop_of_a_report_master_tile_places_the_table_or_says_nothing_matched() {
    let _held = reports::install();
    // Tall enough that every tile of the fixture stencil is in view.
    let mut w = edit_window([1400.0, 1600.0]);
    w.state_mut().execute("stencil.open", &json!({"id": reports::STENCIL})).unwrap();
    assert!(w.state_mut().show_stencil(reports::STENCIL));
    w.rest();
    for tile in ["shapes.tile.Fixture Pipeline list", "shapes.tile.Fixture Valve list"] {
        let rect = w.state().element(tile).unwrap_or_else(|| panic!("{tile} is drawn")).rect;
        assert!(rect.max.y < 1600.0, "{tile} is in view: {rect:?}");
    }
    // Nothing of the class: the status bar says so and the page is as it was.
    let revision = w.state().session().revision();
    let before = shape_ids(&w);
    drag_tile_to(&mut w, "Fixture Pipeline list", 6.0, 4.0);
    assert_eq!(shape_ids(&w), before);
    assert_eq!(w.state().session().revision(), revision);
    assert!(w.state().notice().is_some_and(|n| n.contains("Pipeline list")), "{:?}", w.state().notice());
    // A valve on the page: the drop places the table where it fell, and nothing else.
    dropped_with(&mut w, reports::VALVE, "Description", "Gate", 2.0);
    let before = shape_ids(&w);
    let steps = undo_steps(&w);
    drag_tile_to(&mut w, "Fixture Valve list", 6.0, 4.0);
    let after = shape_ids(&w);
    let journal: Vec<_> = w.state().session().journal().iter().rev().take(3).cloned().collect();
    assert_eq!(after.len(), before.len() + 1, "the table alone: notice {:?}, journal {journal:?}", w.state().notice());
    assert_eq!(undo_steps(&w), steps + 1);
    let table = *after.last().unwrap();
    let frame = crate::editing::frame_of(&w, table);
    let centre = (frame.0 + frame.2 / 2.0, frame.1 + frame.3 / 2.0);
    assert!((centre.0 - 6.0).abs() < 0.3 && (centre.1 - 4.0).abs() < 0.3, "at the drop point: {centre:?}");
}

// ------------------------------------------------------------------------------------------------------------------------------- the Run Report step

const BOM: &str = "\u{feff}";
const ASSET_HEADER: &str =
    "Text,Name,Department,Asset number,Serial number,Manufacturer,Product number,Product description,Purchase date,Base elevation";

fn run_state(w: &Window) -> Value {
    w.state().window_state()["shapeReportsRun"].clone()
}

/// An asset of fixture R on `page`: a rectangle with the class, name and number rows and a text.
fn asset(w: &mut Window, page: u32, text: &str, name: &str, number: &str, x: f64) -> u32 {
    let made = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": x, "y": 2.0})).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let fields = json!([
        {"name": "ShapeClass", "label": "Shape class", "value": "Asset", "invisible": true},
        {"name": "Name", "label": "Name", "value": name},
        {"name": "AssetNumber", "label": "Asset number", "value": number},
    ]);
    w.state_mut().execute("shapedata.define", &json!({"id": id, "page": page, "fields": fields})).unwrap();
    if !text.is_empty() {
        w.state_mut().execute("shape.set_text", &json!({"id": id, "page": page, "text": text})).unwrap();
    }
    w.rest();
    id
}

/// Fixture R: a page "Plan" with a desk, a chair and a lamp, and a page "Store" with a box.
fn fixture_r(w: &mut Window) {
    let plan = page(w);
    w.state_mut().execute("page.rename", &json!({"id": plan, "name": "Plan"})).unwrap();
    let store = w.state_mut().execute("page.add", &json!({"name": "Store"})).unwrap()["id"].as_u64().unwrap();
    let store = u32::try_from(store).unwrap();
    asset(w, plan, "Desk, oak", "Ana's \"big\" desk", "A-1", 1.0);
    asset(w, plan, "=1+2", "", "-5", 3.0);
    asset(w, plan, " Lamp ", "", "", 5.0);
    asset(w, store, "Box", "", "", 1.0);
    w.state_mut().execute("page.select", &json!({"id": plan})).unwrap();
    w.rest();
}

/// The step, open on the report `report`, from the ribbon.
fn open_step(w: &mut Window, report: &str) {
    open_from_ribbon(w);
    press(w, &format!("reports.item.{report}"));
    w.rest();
    press(w, "reports.run");
    w.rest();
    assert!(!run_state(w).is_null(), "Run opens the step");
}

fn choose_csv(w: &mut Window) {
    press(w, "runreport.format.csv");
    w.rest();
}

/// A window whose Browse is answered with `chosen`, as the system's Save dialog would.
fn window_choosing(chosen: Option<PathBuf>) -> Window {
    let picker: diacraft_ui_egui::ExportPicker = Arc::new(move |_suggestion: String| chosen.clone());
    edit_window_with([1400.0, 900.0], |app| app.with_csv_picker(picker))
}

/// Writes the picture the window shows now as `name` in the folder `REPORTCSV_PICS` names, when a person asked for pictures with it.
fn picture(w: &Window, textures: &Textures, name: &str) {
    if let Some(folder) = std::env::var_os("REPORTCSV_PICS") {
        save_png(&std::path::Path::new(&folder).join(name), paint(w, textures));
    }
}

fn file_text(path: &std::path::Path) -> String {
    String::from_utf8(std::fs::read(path).unwrap()).unwrap()
}

/// Run opens the Run Report step on Table on the page; Cancel and Escape leave it, one step at a time, and nothing changes.
#[test]
fn run_opens_the_step_on_table_on_the_page_and_cancel_and_escape_leave_it() {
    let (_held, mut w) = window_with_fixtures();
    let revision = w.state().session().revision();
    open_from_ribbon(&mut w);
    assert!(run_state(&w).is_null(), "closed to begin with");
    press(&mut w, "reports.item.asset-report");
    w.rest();
    press(&mut w, "reports.run");
    w.rest();
    assert_eq!(run_state(&w)["format"], "table");
    for name in ["runreport.format.table", "runreport.format.csv", "runreport.ok", "runreport.cancel"] {
        assert!(w.state().element(name).is_some(), "{name} is drawn");
    }
    for name in ["runreport.path", "runreport.separator.comma", "runreport.pages.all", "runreport.browse"] {
        assert!(w.state().element(name).is_none(), "{name} is for a CSV file only");
    }
    choose_csv(&mut w);
    for name in [
        "runreport.path",
        "runreport.separator.comma",
        "runreport.separator.semicolon",
        "runreport.separator.tab",
        "runreport.pages.this",
        "runreport.pages.all",
    ] {
        assert!(w.state().element(name).is_some(), "{name} is drawn for a CSV file");
    }
    assert!(w.state().element("runreport.browse").is_none(), "no Save dialog was given to the window");
    let state = run_state(&w);
    assert_eq!((state["format"].as_str(), state["separator"].as_str(), state["pages"].as_str()), (Some("csv"), Some("comma"), Some("this")));
    assert!(state["path"].as_str().unwrap().ends_with("Asset report.csv"), "{state}");
    press(&mut w, "runreport.cancel");
    w.rest();
    assert!(run_state(&w).is_null(), "Cancel leaves the step");
    assert_eq!(chosen(&w), "asset-report", "and the dialog is as it was");
    press(&mut w, "reports.run");
    w.rest();
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(run_state(&w).is_null() && !chosen(&w).is_null(), "Escape leaves the step first");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(chosen(&w).is_null(), "and then the dialog");
    run_command(&mut w, "window.shapeReports", json!({"report": "door-schedule", "run": true}));
    assert_eq!(run_state(&w)["format"], "table", "the command opens the step too, on Table on the page until a file has been written");
    assert_eq!(chosen(&w), "door-schedule", "a report named is chosen in place of the first");
    assert_eq!(w.state().session().revision(), revision, "the drawing was never touched");
}

/// Shape Reports, Asset report, Run, CSV file, a path, OK writes the file of and the window says "Exported a.csv: 3 rows."; this is the picture of it.
#[test]
fn rpt_v9_csv_file_writes_the_file_of_the_asset_report_and_says_so() {
    let textures = Textures::default();
    let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None);
    let mut w = fast_window_with(app, [1100.0, 760.0], textures.clone());
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    fixture_r(&mut w);
    let dir = TempDir::new("report-csv-v9");
    let steps = undo_steps(&w);
    let revision = w.state().session().revision();
    open_step(&mut w, "asset-report");
    choose_csv(&mut w);
    let out = dir.file("a.csv");
    type_in(&mut w, "runreport.path", out.to_str().unwrap());
    assert_eq!(run_state(&w)["path"], json!(out.to_str().unwrap()));
    picture(&w, &textures, "run-report-csv.png");
    press(&mut w, "runreport.ok");
    w.rest();
    picture(&w, &textures, "exported-notice.png");
    let expected = format!("{BOM}{ASSET_HEADER}\r\n\"Desk, oak\",\"Ana's \"\"big\"\" desk\",,A-1,,,,,,\r\n'=1+2,,,-5,,,,,,\r\nLamp,,,,,,,,,\r\n");
    assert_eq!(file_text(&out), expected);
    assert!(chosen(&w).is_null(), "the dialog closes");
    assert_eq!(w.state().notice(), Some("Exported a.csv: 3 rows."));
    assert_eq!(undo_steps(&w), steps, "an export is no undo step");
    assert_eq!(w.state().session().revision(), revision, "and changes nothing in the drawing");
}

/// The choices of format, separator and pages are kept for the session, and All pages writes the Page column with every page's records.
#[test]
fn the_choices_are_kept_and_all_pages_writes_the_page_column() {
    let (_held, mut w) = window_with_fixtures();
    fixture_r(&mut w);
    let dir = TempDir::new("report-csv-all");
    open_step(&mut w, "asset-report");
    choose_csv(&mut w);
    press(&mut w, "runreport.separator.semicolon");
    press(&mut w, "runreport.pages.all");
    w.rest();
    let out = dir.file("all.csv");
    type_in(&mut w, "runreport.path", out.to_str().unwrap());
    press(&mut w, "runreport.ok");
    w.rest();
    let text = file_text(&out);
    let lines: Vec<&str> = text.trim_start_matches(BOM).split("\r\n").collect();
    assert_eq!(lines[0], format!("Page;{}", ASSET_HEADER.replace(',', ";")));
    assert_eq!(lines[1], "Plan;Desk, oak;\"Ana's \"\"big\"\" desk\";;A-1;;;;;;");
    assert_eq!(lines[4], "Store;Box;;;;;;;;;");
    assert_eq!(w.state().notice(), Some("Exported all.csv: 4 rows."));
    // The next step starts with the same choices, and its file beside the one written.
    open_step(&mut w, "asset-report");
    let state = run_state(&w);
    assert_eq!((state["format"].as_str(), state["separator"].as_str(), state["pages"].as_str()), (Some("csv"), Some("semicolon"), Some("all")));
    let expected = dir.file("Asset report.csv");
    assert_eq!(state["path"], json!(expected.to_str().unwrap()), "the folder last written to");
}

/// A report that matches nothing says so in the step, which stays open, and no file is written.
#[test]
fn a_csv_report_that_matches_nothing_says_so_and_writes_no_file() {
    let (_held, mut w) = window_with_fixtures();
    let dir = TempDir::new("report-csv-none");
    open_step(&mut w, "asset-report");
    choose_csv(&mut w);
    let out = dir.file("none.csv");
    type_in(&mut w, "runreport.path", out.to_str().unwrap());
    press(&mut w, "runreport.ok");
    w.rest();
    assert_eq!(chosen(&w), "asset-report", "the dialog stays open");
    let said = run_state(&w)["message"].as_str().unwrap_or_default().to_owned();
    assert!(said.contains("Asset report") && said.contains("no file was written"), "{said}");
    assert!(w.state().element("runreport.message").is_some());
    assert!(!out.exists());
}

/// A name with another type is refused in words, a name with none gets .csv, and a file that is there is replaced only by a second OK.
#[test]
fn the_name_is_judged_and_a_file_that_is_there_is_replaced_only_by_a_second_ok() {
    let (_held, mut w) = window_with_fixtures();
    fixture_r(&mut w);
    let dir = TempDir::new("report-csv-names");
    open_step(&mut w, "asset-report");
    choose_csv(&mut w);
    type_in(&mut w, "runreport.path", dir.file("a.txt").to_str().unwrap());
    press(&mut w, "runreport.ok");
    w.rest();
    let said = run_state(&w)["message"].as_str().unwrap_or_default().to_owned();
    assert!(said.contains(".txt") && said.contains(".csv"), "{said}");
    assert!(!dir.file("a.txt").exists());
    // No type: .csv is added.
    type_in(&mut w, "runreport.path", dir.file("plain").to_str().unwrap());
    press(&mut w, "runreport.ok");
    w.rest();
    assert!(dir.file("plain.csv").exists(), "the type is added");
    assert_eq!(w.state().notice(), Some("Exported plain.csv: 3 rows."));
    // A file that is there.
    std::fs::write(dir.file("old.csv"), "old").unwrap();
    open_step(&mut w, "asset-report");
    choose_csv(&mut w);
    type_in(&mut w, "runreport.path", dir.file("old.csv").to_str().unwrap());
    press(&mut w, "runreport.ok");
    w.rest();
    assert!(run_state(&w)["message"].as_str().unwrap_or_default().contains("already there"), "{}", run_state(&w));
    assert_eq!(file_text(&dir.file("old.csv")), "old", "the first OK replaces nothing");
    press(&mut w, "runreport.ok");
    w.rest();
    assert!(file_text(&dir.file("old.csv")).starts_with(&format!("{BOM}Text,Name")), "the second OK does");
    assert!(chosen(&w).is_null());
}

/// Browse: the system's Save dialog (here a fake that answers at once) fills the box with the file it chose, and OK writes it without asking again.
#[test]
fn browse_fills_the_box_with_the_file_the_save_dialog_chose() {
    let dir = TempDir::new("report-csv-browse");
    let chosen_file = dir.file("chosen.csv");
    let mut w = window_choosing(Some(chosen_file.clone()));
    fixture_r(&mut w);
    open_step(&mut w, "asset-report");
    choose_csv(&mut w);
    assert!(w.state().element("runreport.browse").is_some(), "the window has a Save dialog for Browse");
    std::fs::write(&chosen_file, "old").unwrap();
    press(&mut w, "runreport.browse");
    // The dialog runs on its own thread: the answer is taken on a later frame.
    for _ in 0..400 {
        w.step();
        if run_state(&w)["path"] == json!(chosen_file.to_str().unwrap()) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(run_state(&w)["path"], json!(chosen_file.to_str().unwrap()));
    press(&mut w, "runreport.ok");
    w.rest();
    assert!(file_text(&chosen_file).starts_with(&format!("{BOM}Text,Name")), "a file the dialog chose is replaced: the dialog asked");
    assert_eq!(w.state().notice(), Some("Exported chosen.csv: 3 rows."));
    // A dialog that is cancelled changes nothing.
    let mut w = window_choosing(None);
    fixture_r(&mut w);
    open_step(&mut w, "asset-report");
    choose_csv(&mut w);
    let before = run_state(&w)["path"].clone();
    press(&mut w, "runreport.browse");
    for _ in 0..40 {
        w.step();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(run_state(&w)["path"], before);
}

/// The pictures of the step as a person sees it: the first stop with Table on the page, the CSV choices with Browse where the window has a Save dialog, and the words of a
/// report that matches nothing.
#[test]
fn the_step_is_drawn_with_table_csv_browse_and_its_message() {
    let textures = Textures::default();
    let picker: diacraft_ui_egui::ExportPicker = Arc::new(|_suggestion: String| None);
    let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_csv_picker(picker);
    let mut w = fast_window_with(app, [1100.0, 760.0], textures.clone());
    w.rest();
    open_from_ribbon(&mut w);
    press(&mut w, "reports.item.asset-report");
    w.rest();
    picture(&w, &textures, "reports-list.png");
    press(&mut w, "reports.run");
    w.rest();
    picture(&w, &textures, "run-report-table.png");
    choose_csv(&mut w);
    press(&mut w, "runreport.separator.semicolon");
    press(&mut w, "runreport.pages.all");
    w.rest();
    let browse = w.state().element("runreport.browse").expect("Browse is drawn where the window has a Save dialog").clone();
    assert!(browse.enabled);
    picture(&w, &textures, "run-report-csv-browse.png");
    // A drawing with no file has no folder for a name typed with none.
    press(&mut w, "runreport.ok");
    w.rest();
    assert!(run_state(&w)["message"].as_str().unwrap_or_default().contains("no folder yet"), "{}", run_state(&w));
    picture(&w, &textures, "run-report-no-folder.png");
    let dir = TempDir::new("report-csv-pictures");
    type_in(&mut w, "runreport.path", dir.file("none.csv").to_str().unwrap());
    press(&mut w, "runreport.ok");
    w.rest();
    assert!(run_state(&w)["message"].as_str().unwrap_or_default().contains("no file was written"), "{}", run_state(&w));
    picture(&w, &textures, "run-report-nothing-matched.png");
}

/// With the step: its help button and F1 name the Reports dialog's tab `run` and open the topic's CSV section; on the list they name the dialog.
#[test]
fn help_in_the_step_opens_the_csv_section_and_on_the_list_the_topic() {
    let (_held, mut w) = window_with_fixtures();
    open_from_ribbon(&mut w);
    key(&mut w, Key::F1, Modifiers::NONE);
    let help = w.state().window_state()["help"].clone();
    assert_eq!((help["context"].as_str(), help["topic"].as_str()), (Some("dialog:reports"), Some("shape-reports")), "{help}");
    run_command(&mut w, "window.help", json!({"close": true}));
    press(&mut w, "reports.run");
    w.rest();
    press(&mut w, "dialog.help.reports");
    w.rest();
    let help = w.state().window_state()["help"].clone();
    assert_eq!(help["open"], true, "{help}");
    assert_eq!(
        (help["context"].as_str(), help["topic"].as_str(), help["anchor"].as_str()),
        (Some("dialog:reports/run"), Some("shape-reports"), Some("csv")),
        "{help}"
    );
    assert!(!run_state(&w).is_null(), "the step stays open");
    run_command(&mut w, "window.help", json!({"close": true}));
    key(&mut w, Key::F1, Modifiers::NONE);
    assert_eq!(w.state().window_state()["help"]["context"], "dialog:reports/run");
}

/// Fixture I of part E on the window's page, made by the commands: three Rectangles and two Circles, a connector, a Triangle and a
/// Square grouped, and a rectangle drawn with the Rectangle tool.
fn fixture_i(w: &mut Window) {
    let page = page(w);
    let put = |w: &mut Window, master: &str, x: f64, y: f64| {
        let made = w.state_mut().execute("shape.drop", &json!({"master": master, "page": page, "x": x, "y": y})).unwrap();
        u32::try_from(made["id"].as_u64().unwrap()).unwrap()
    };
    let rectangle = put(w, "rectangle", 1.0, 1.0);
    put(w, "rectangle", 2.5, 1.0);
    put(w, "rectangle", 4.0, 1.0);
    let circle = put(w, "circle", 1.0, 4.0);
    put(w, "circle", 2.5, 4.0);
    w.state_mut().execute("connector.add", &json!({"from": {"id": rectangle}, "to": {"id": circle}})).unwrap();
    let triangle = put(w, "triangle", 6.0, 5.0);
    let square = put(w, "square", 7.5, 5.0);
    w.state_mut().execute("shape.group", &json!({"ids": [triangle, square]})).unwrap();
    w.state_mut().execute("shape.draw", &json!({"page": page, "tool": "rectangle", "points": [[6.0, 1.0], [7.0, 2.0]]})).unwrap();
    w.rest();
}

/// In the window: Shape Reports opens on Inventory, whose line of columns reads "Columns: Master Name, Quantity"; Run, Table on the page, OK places
/// the table of fixture I as one undo step, selects it and says "Placed the Inventory: 5 rows."; these are its pictures.
#[test]
fn rpt_v20_shape_reports_opens_on_inventory_and_table_on_the_page_places_its_table() {
    let textures = Textures::default();
    let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None);
    let mut w = fast_window_with(app, [1100.0, 760.0], textures.clone());
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    fixture_i(&mut w);
    let steps = undo_steps(&w);
    let shapes = shape_ids(&w).len();
    open_from_ribbon(&mut w);
    assert_eq!(chosen(&w), "inventory", "the dialog opens on Inventory");
    w.get_by_label("Columns: Master Name, Quantity");
    picture(&w, &textures, "reports-inventory.png");
    press(&mut w, "reports.run");
    w.rest();
    assert_eq!(run_state(&w)["format"], "table");
    press(&mut w, "runreport.ok");
    w.rest();
    assert!(chosen(&w).is_null(), "the dialog closes once the table is placed");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), shapes + 1, "the table is added");
    let table = *ids.last().unwrap();
    assert_eq!(w.state().window_state()["selection"], json!([table]), "the table is selected");
    assert_eq!(w.state().notice(), Some("Placed the Inventory: 5 rows."));
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(page(&w)), table).unwrap();
    let group = doc.shape(&at).unwrap();
    assert_eq!(group.children.len(), 13, "the frame and 12 cells");
    assert_eq!(group.name.as_deref(), Some(format!("Inventory.{table}").as_str()));
    picture(&w, &textures, "inventory-table.png");
}
