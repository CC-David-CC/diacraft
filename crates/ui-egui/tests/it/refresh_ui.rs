//! In the window: Refresh All and its menu, the question before a file is read, the Refresh Data box,
//! Configure Refresh with Change Data Source, the refresh by the clock, the refresh in the browser and the Refresh Conflicts pane with Select Matching Row.
//! The pointer is given to egui as a person's would be, and what is checked is the document the commands changed and what the window drew. The files are real ones in a scratch folder.
//! All values are invented.

use std::sync::Arc;

use base64::Engine as _;
use diacraft_doc::{Owner, RowKey, SectionKey};
use diacraft_engine::Session;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{DiacraftApp, Element};
use egui::Modifiers;
use serde_json::{Value, json};

use crate::editing::{hold, shape_ids, type_text};
use crate::file_host::{Memory, Page};
use crate::stencils::{Textures, paint, save_png};
use crate::support::{Rest, TempDir, Window, click, fast_window, fast_window_with, run_command};

const SIZE: [f32; 2] = [1280.0, 900.0];

/// `ID,Name,Cost` with rows `1,Ann,12`, `2,Bo,20` and `3,Cy,7`.
const COSTS: &str = "ID,Name,Cost\n1,Ann,12\n2,Bo,20\n3,Cy,7\n";
/// Row 2 is gone, row 3 costs 9 and ID 4 is new.
const CHANGED: &str = "ID,Name,Cost\n1,Ann,12\n3,Cy,9\n4,Di,5\n";
/// ID 1 twice, so that a shape linked to row 1 cannot be told from either.
const TWICE: &str = "ID,Name,Cost\n1,Ann,12\n1,Zed,5\n3,Cy,7\n";
/// The key column is gone.
const NO_KEY: &str = "Name,Cost\nAnn,12\nBo,20\n";

/// A window on a drawing with the data set `costs`, the folder its file is in, and the set's id.
struct Costs {
    w: Window,
    dir: TempDir,
    set: u32,
}

fn import(s: &mut Session, dir: &TempDir, name: &str, text: &str) -> u32 {
    let path = dir.file(name);
    std::fs::write(&path, text).unwrap();
    let answer = s.execute("data.import", &json!({"kind": "csv", "path": path.to_str().unwrap(), "key": ["ID"]})).unwrap();
    u32::try_from(answer["set"].as_u64().unwrap()).unwrap()
}

fn window_of(session: Session) -> Window {
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), SIZE);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w
}

/// A drawing whose data set `costs` was imported in this window's session, so its file is one the person picked.
fn trusted_costs() -> Costs {
    let dir = TempDir::new("refresh-ui");
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let set = import(&mut s, &dir, "costs.csv", COSTS);
    Costs { w: window_of(s), dir, set }
}

/// The same drawing saved and opened in a session that picked no file: the person has not said yes to it.
fn untrusted_costs() -> Costs {
    let dir = TempDir::new("refresh-ui");
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let set = import(&mut s, &dir, "costs.csv", COSTS);
    Costs { w: window_of(reopened(&mut s, &dir)), dir, set }
}

fn reopened(s: &mut Session, dir: &TempDir) -> Session {
    let drawing = dir.file("drawing.diacraft");
    s.execute("file.save_as", &json!({"path": drawing.to_str().unwrap()})).unwrap();
    let mut other = diacraft_testkit::fixtures::landscape_session();
    other.execute("file.open", &json!({"path": drawing.to_str().unwrap()})).unwrap();
    other
}

impl Costs {
    /// Writes `text` in place of the file.
    fn file(&self, text: &str) {
        std::fs::write(self.dir.file("costs.csv"), text).unwrap();
    }

    fn cmd(&mut self, id: &str, params: Value) {
        run_command(&mut self.w, id, params);
    }

    /// The rows of the data set as `data.rows` lists them.
    fn rows(&mut self) -> Value {
        self.w.state_mut().execute("data.rows", &json!({"set": self.set})).unwrap()
    }

    /// The data set as `data.sets` lists it.
    fn set(&mut self) -> Value {
        let sets = self.w.state_mut().execute("data.sets", &json!({})).unwrap();
        sets["sets"].as_array().unwrap().iter().find(|s| s["id"] == json!(self.set)).unwrap().clone()
    }

    /// A rectangle linked to row `row`.
    fn linked(&mut self, x: f64, row: u32) -> u32 {
        let before = shape_ids(&self.w);
        run_command(&mut self.w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 5.0}));
        let shape = *shape_ids(&self.w).iter().find(|id| !before.contains(id)).unwrap();
        run_command(&mut self.w, "data.link", json!({"set": self.set, "row": row, "shapes": [shape]}));
        shape
    }

    /// What Refresh All did: the window's answer.
    fn refresh_all(&mut self) -> Value {
        let answer = self.w.state_mut().execute("window.refreshAll", &json!({})).unwrap();
        self.w.rest();
        answer
    }
}

fn refresh(w: &Window) -> Value {
    w.state().window_state()["refresh"].clone()
}

fn drawn<'a>(w: &'a Window, name: &str) -> &'a Element {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn"))
}

fn enabled(w: &Window, name: &str) -> bool {
    drawn(w, name).enabled
}

fn click_on(w: &mut Window, name: &str) {
    let to = drawn(w, name).rect.center();
    click(w, to);
    w.rest();
}

fn next_undo(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// A cell of the row `row` of shape `id`'s `Property` section.
fn cell(w: &Window, id: u32, row: &str, name: &str) -> Option<String> {
    let doc = w.state().session().document()?;
    let found = doc.find_shape(Owner::Page(1), id)?;
    let shape = doc.shape(&found)?;
    let row = shape.sheet.section(&SectionKey::new("Property", None))?.row(&RowKey::name(row))?;
    row.cells.get(name)?.value.as_ref().map(|v| v.text().to_owned())
}

fn cost(w: &Window, shape: u32) -> Option<String> {
    cell(w, shape, "_VisDM_Cost", "Value")
}

fn shapes_on_page(w: &Window) -> usize {
    shape_ids(w).len()
}

// ------------------------------------------------------------------------------------------------ R60: the split button

#[test]
fn refresh_all_and_refresh_data_need_a_data_set_and_autolink_only_a_drawing() {
    let mut w = window_of(diacraft_testkit::fixtures::landscape_session());
    for id in ["window.refreshAll", "window.refreshData", "window.configureRefresh"] {
        assert!(w.state().command_enabled(id).is_err(), "{id} is greyed with no data set");
    }
    assert!(w.state().command_enabled("window.autolinkAfterRefresh").is_ok(), "Autolink After Refresh is live with no data set");
    let dir = TempDir::new("refresh-ui-none");
    std::fs::write(dir.file("costs.csv"), COSTS).unwrap();
    run_command(&mut w, "data.import", json!({"kind": "csv", "path": dir.file("costs.csv").to_str().unwrap(), "key": ["ID"]}));
    for id in ["window.refreshAll", "window.refreshData", "window.configureRefresh"] {
        assert!(w.state().command_enabled(id).is_ok(), "{id} is live with a data set");
    }
}

#[test]
fn autolink_after_refresh_is_a_check_item_the_window_keeps() {
    let mut c = trusted_costs();
    assert_eq!(refresh(&c.w)["autolink"], json!(false));
    let steps = undo_steps(&c.w);
    c.cmd("window.autolinkAfterRefresh", json!({}));
    assert_eq!(refresh(&c.w)["autolink"], json!(true));
    c.cmd("window.autolinkAfterRefresh", json!({"on": false}));
    assert_eq!(refresh(&c.w)["autolink"], json!(false));
    assert_eq!(undo_steps(&c.w), steps, "the item is no step of Undo");
}

// ------------------------------------------------------------------------------------------------ R64: the Refresh Data box

#[test]
fn refresh_and_configure_are_greyed_until_a_data_source_is_selected() {
    let mut c = trusted_costs();
    c.cmd("window.refreshData", json!({}));
    assert!(refresh(&c.w)["dialog"].is_object());
    assert!(!enabled(&c.w, "refreshdata.refresh"));
    assert!(!enabled(&c.w, "refreshdata.configure"));
    assert!(enabled(&c.w, "refreshdata.refresh_all"));
    assert!(!enabled(&c.w, "refreshdata.stop"), "nothing runs, so there is nothing to stop");
    assert!(enabled(&c.w, "refreshdata.close"));
    click_on(&mut c.w, &format!("refreshdata.row.{}", c.set));
    assert!(enabled(&c.w, "refreshdata.refresh"));
    assert!(enabled(&c.w, "refreshdata.configure"));
    assert_eq!(refresh(&c.w)["dialog"]["selected"], json!([c.set]));
    click_on(&mut c.w, "refreshdata.close");
    assert!(refresh(&c.w)["dialog"].is_null());
}

#[test]
fn the_box_lists_each_data_set_and_says_how_its_refresh_went() {
    let mut c = trusted_costs();
    c.file(CHANGED);
    c.cmd("window.refreshData", json!({}));
    let line = refresh(&c.w)["dialog"]["sets"][0].clone();
    assert_eq!((line["name"].clone(), line["progress"].clone()), (json!("costs"), json!("")));
    click_on(&mut c.w, "refreshdata.refresh_all");
    let line = refresh(&c.w)["dialog"]["sets"][0].clone();
    assert_eq!(line["progress"], json!("Completed"));
    assert!(line["lastRefreshed"].as_str().is_some_and(|t| t.ends_with(" UTC")), "{line}");
    assert_eq!(c.rows()["total"], json!(3), "row 2 is gone and ID 4 is new");
    assert_eq!(next_undo(&c.w).as_deref(), Some("Refresh Data"));
}

#[test]
fn a_press_on_data_source_sets_the_order_and_ctrl_selects_several() {
    let dir = TempDir::new("refresh-ui-order");
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let costs = import(&mut s, &dir, "costs.csv", COSTS);
    let parts = import(&mut s, &dir, "parts.csv", "ID,Part\n1,bolt\n");
    let mut w = window_of(s);
    run_command(&mut w, "window.refreshData", json!({}));
    let names = |w: &Window| -> Vec<String> {
        refresh(w)["dialog"]["sets"].as_array().unwrap().iter().map(|l| l["name"].as_str().unwrap().to_owned()).collect()
    };
    assert_eq!(names(&w), ["costs", "parts"], "the order of the tabs");
    click_on(&mut w, "refreshdata.heading.source");
    assert_eq!((refresh(&w)["dialog"]["order"].clone(), names(&w)), (json!("name"), vec!["costs".to_owned(), "parts".to_owned()]));
    click_on(&mut w, "refreshdata.heading.source");
    assert_eq!(names(&w), ["parts", "costs"], "by name backwards");
    // A press selects one row, and a press with Ctrl held adds another.
    click_on(&mut w, &format!("refreshdata.row.{costs}"));
    hold(&mut w, Modifiers::COMMAND);
    click_on(&mut w, &format!("refreshdata.row.{parts}"));
    hold(&mut w, Modifiers::NONE);
    assert_eq!(refresh(&w)["dialog"]["selected"], json!([costs, parts]));
    click_on(&mut w, "refreshdata.refresh");
    let lines = refresh(&w)["dialog"]["sets"].clone();
    assert!(lines.as_array().unwrap().iter().all(|l| l["progress"] == json!("Completed")), "{lines}");
}

// ------------------------------------------------------------------------------------------------ R61: the question

#[test]
fn the_question_names_the_file_and_asks_once() {
    let mut c = untrusted_costs();
    c.file(CHANGED);
    let steps = undo_steps(&c.w);
    let answer = c.w.state_mut().execute("window.refreshAll", &json!({})).unwrap();
    c.w.rest();
    assert_eq!(answer["asked"], json!(true));
    let path = c.dir.file("costs.csv");
    let asking = refresh(&c.w)["asking"].clone();
    assert_eq!(asking["words"], json!(format!("Refresh reads {}. Read it?", path.to_str().unwrap())));
    assert!(enabled(&c.w, "refresh_trust.read") && enabled(&c.w, "refresh_trust.cancel"));
    // Cancel reads nothing of the data set, and the box says so.
    click_on(&mut c.w, "refresh_trust.cancel");
    assert!(refresh(&c.w)["asking"].is_null());
    assert_eq!(c.rows()["total"], json!(3));
    assert_eq!(undo_steps(&c.w), steps);
    c.cmd("window.refreshData", json!({}));
    assert_eq!(refresh(&c.w)["dialog"]["sets"][0]["progress"], json!("Canceled"));
    click_on(&mut c.w, "refreshdata.close");
    // Asked again, since nothing was said yes to; Read refreshes.
    c.refresh_all();
    assert!(refresh(&c.w)["asking"].is_object());
    click_on(&mut c.w, "refresh_trust.read");
    assert!(refresh(&c.w)["asking"].is_null());
    let ids: Vec<u64> = c.rows()["rows"].as_array().unwrap().iter().map(|r| r["id"].as_u64().unwrap()).collect();
    assert_eq!(ids, [1, 3, 4], "the file was read");
    // The yes holds for the rest of the session: no question this time.
    c.file(COSTS);
    let answer = c.refresh_all();
    assert_eq!(answer.get("asked"), None, "{answer}");
    assert!(refresh(&c.w)["asking"].is_null());
}

#[test]
fn a_file_the_person_picked_is_read_with_no_question() {
    let mut c = trusted_costs();
    c.file(CHANGED);
    let answer = c.refresh_all();
    assert_eq!(answer["results"][0]["status"], json!("completed"), "{answer}");
    assert!(refresh(&c.w)["asking"].is_null());
}

#[test]
fn two_data_sets_of_one_file_ask_once() {
    let dir = TempDir::new("refresh-ui-twice");
    let mut s = diacraft_testkit::fixtures::landscape_session();
    import(&mut s, &dir, "costs.csv", COSTS);
    import(&mut s, &dir, "costs.csv", COSTS);
    let mut w = window_of(reopened(&mut s, &dir));
    w.state_mut().execute("window.refreshAll", &json!({})).unwrap();
    w.rest();
    assert!(refresh(&w)["asking"].is_object());
    click_on(&mut w, "refresh_trust.read");
    assert!(refresh(&w)["asking"].is_null(), "the second data set reads the same file: one yes covers both");
    let sets = w.state_mut().execute("data.refresh_status", &json!({})).unwrap();
    assert!(sets["sets"].as_array().unwrap().iter().all(|s| s["trusted"] == json!(true)));
}

// ------------------------------------------------------------------------------------------------: a key column that is gone

#[test]
fn a_data_set_whose_key_column_is_gone_gets_a_box_and_nothing_changes() {
    let mut c = trusted_costs();
    c.file(NO_KEY);
    let steps = undo_steps(&c.w);
    c.refresh_all();
    let failures = refresh(&c.w)["failures"].clone();
    assert_eq!(failures.as_array().map(Vec::len), Some(1), "{failures}");
    assert!(failures[0]["reason"].as_str().is_some_and(|r| r.contains("ID")), "{failures}");
    assert!(enabled(&c.w, "refresh_error.skip"), "Skip Refresh is live");
    assert!(!enabled(&c.w, "refresh_error.stop") && !enabled(&c.w, "refresh_error.more"), "Stop All and More Info are greyed");
    assert_eq!((c.rows()["total"].clone(), undo_steps(&c.w)), (json!(3), steps), "nothing changes and no step is added");
    click_on(&mut c.w, "refresh_error.skip");
    assert_eq!(refresh(&c.w)["failures"], json!([]));
    c.cmd("window.refreshData", json!({}));
    assert_eq!(refresh(&c.w)["dialog"]["sets"][0]["progress"], json!("Unable to connect"));
}

// ------------------------------------------------------------------------------------------------ R67: when a file opens

#[test]
fn show_this_dialog_box_on_file_open_is_kept_and_opens_the_box_without_reading() {
    let mut c = trusted_costs();
    c.cmd("window.refreshData", json!({}));
    let steps = undo_steps(&c.w);
    click_on(&mut c.w, "refreshdata.show_on_open");
    assert_eq!(refresh(&c.w)["dialog"]["showOnOpen"], json!(true));
    assert_eq!(undo_steps(&c.w), steps, "the box is no step of Undo");
    click_on(&mut c.w, "refreshdata.close");
    let drawing = c.dir.file("drawing.diacraft");
    c.cmd("file.save_as", json!({"path": drawing.to_str().unwrap()}));
    c.file(CHANGED);
    c.cmd("file.open", json!({"path": drawing.to_str().unwrap()}));
    assert!(refresh(&c.w)["dialog"].is_object(), "the box shows after the drawing is open");
    assert_eq!(c.rows()["total"], json!(3), "nothing is read until Refresh");
}

// ------------------------------------------------------------------------------------------------ R65: Configure Refresh

#[test]
fn the_interval_is_greyed_until_refresh_every_is_ticked_and_ok_is_one_step() {
    let mut c = trusted_costs();
    c.file(CHANGED);
    c.cmd("window.configureRefresh", json!({"set": c.set}));
    let state = refresh(&c.w)["configure"].clone();
    assert_eq!((state["name"].clone(), state["every"].clone(), state["interval"].clone()), (json!("costs"), json!(false), json!("60")));
    assert_eq!(state["key"], json!(["ID"]));
    assert!(!enabled(&c.w, "configure.interval"));
    assert!(!enabled(&c.w, "configure.interval.up"));
    click_on(&mut c.w, "configure.every");
    assert!(enabled(&c.w, "configure.interval"));
    click_on(&mut c.w, "configure.interval.up");
    assert_eq!(refresh(&c.w)["configure"]["interval"], json!("61"));
    click_on(&mut c.w, "configure.overwrite");
    let steps = undo_steps(&c.w);
    click_on(&mut c.w, "configure.ok");
    assert!(refresh(&c.w)["configure"].is_null());
    assert_eq!((undo_steps(&c.w), next_undo(&c.w).as_deref()), (steps + 1, Some("Configure Data Refresh")));
    let set = c.set();
    assert_eq!((set["settings"]["interval"].clone(), set["settings"]["overwrite"].clone()), (json!(61), json!(true)));
    assert_eq!(c.rows()["total"], json!(3), "nothing is read until Refresh");
}

#[test]
fn configure_refresh_by_row_order_and_cancel_changes_nothing() {
    let mut c = trusted_costs();
    c.cmd("window.configureRefresh", json!({}));
    assert!(enabled(&c.w, "configure.key.column.0"));
    click_on(&mut c.w, "configure.key.order");
    assert!(!enabled(&c.w, "configure.key.column.0"), "the column list is greyed with the order of the rows");
    assert_eq!(refresh(&c.w)["configure"]["key"], json!("row_order"));
    let steps = undo_steps(&c.w);
    click_on(&mut c.w, "configure.cancel");
    assert_eq!((refresh(&c.w)["configure"].clone(), undo_steps(&c.w)), (Value::Null, steps));
    assert_eq!(c.set()["key"]["by"], json!("columns"));
    c.cmd("window.configureRefresh", json!({}));
    click_on(&mut c.w, "configure.key.order");
    click_on(&mut c.w, "configure.ok");
    assert_eq!(c.set()["key"], json!({"by": "row_order"}));
}

#[test]
fn change_data_source_warns_first_and_the_new_file_is_read_at_the_next_refresh() {
    let mut c = trusted_costs();
    let other = c.dir.file("other.csv");
    std::fs::write(&other, "ID,Name,Cost\n1,Ann,99\n").unwrap();
    c.cmd("window.configureRefresh", json!({}));
    click_on(&mut c.w, "configure.change_source");
    assert_eq!(refresh(&c.w)["configure"]["warning"], json!(true));
    assert!(c.w.state().window_state()["dataSelector"].is_null(), "the Data Selector opens after the warning is accepted");
    assert!(enabled(&c.w, "change_source.ok") && enabled(&c.w, "change_source.cancel"));
    click_on(&mut c.w, "change_source.ok");
    let selector = c.w.state().window_state()["dataSelector"].clone();
    assert_eq!((selector["page"].clone(), selector["changing"].clone()), (json!("file"), json!(true)), "{selector}");
    click_on(&mut c.w, "data.selector.file");
    type_text(&mut c.w, other.to_str().unwrap());
    click_on(&mut c.w, "data.selector.finish");
    assert!(c.w.state().window_state()["dataSelector"].is_null(), "the Data Selector closes");
    let configure = refresh(&c.w)["configure"].clone();
    assert_eq!(configure["location"], json!(other.to_str().unwrap()));
    assert!(c.set()["source"]["path"].as_str().is_some_and(|p| p.ends_with("costs.csv")), "the source changes at OK");
    click_on(&mut c.w, "configure.ok");
    assert!(c.set()["source"]["path"].as_str().is_some_and(|p| p.ends_with("other.csv")), "{}", c.set()["source"]);
    assert_eq!(next_undo(&c.w).as_deref(), Some("Configure Data Refresh"));
    assert_eq!(c.rows()["total"], json!(3), "nothing is read until Refresh");
    c.refresh_all();
    assert_eq!(c.rows()["total"], json!(1), "the next refresh reads the new file");
}

#[test]
fn cancel_at_the_warning_leaves_the_source_alone() {
    let mut c = trusted_costs();
    c.cmd("window.configureRefresh", json!({}));
    click_on(&mut c.w, "configure.change_source");
    click_on(&mut c.w, "change_source.cancel");
    assert_eq!(refresh(&c.w)["configure"]["warning"], json!(false));
    assert!(c.w.state().window_state()["dataSelector"].is_null());
    assert!(refresh(&c.w)["configure"]["source"].is_null());
}

// ------------------------------------------------------------------------------------------------ R66: by the clock

#[test]
fn a_data_set_that_is_due_is_refreshed_by_the_window_and_one_that_is_not_is_left() {
    let dir = TempDir::new("refresh-ui-clock");
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let due = import(&mut s, &dir, "costs.csv", COSTS);
    let fresh_dir = TempDir::new("refresh-ui-clock-fresh");
    let fresh = import(&mut s, &fresh_dir, "parts.csv", "ID,Part\n1,bolt\n");
    s.execute("data.configure_refresh", &json!({"set": due, "interval": 1})).unwrap();
    s.execute("data.configure_refresh", &json!({"set": fresh, "interval": 60})).unwrap();
    s.edit("test: a data set last read long ago", |d| {
        Arc::make_mut(&mut d.data_sets).get_mut(due).unwrap().settings_mut().time_refreshed = Some(Arc::from("2020-01-01T00:00:00"));
        Ok(())
    })
    .unwrap();
    std::fs::write(dir.file("costs.csv"), CHANGED).unwrap();
    std::fs::write(fresh_dir.file("parts.csv"), "ID,Part\n1,bolt\n2,nut\n").unwrap();
    let steps = undo_steps_of(&s);
    let mut w = window_of(s);
    let rows = |w: &mut Window, set: u32| w.state_mut().execute("data.rows", &json!({"set": set})).unwrap()["total"].clone();
    assert_eq!(rows(&mut w, due), json!(3), "the data set that was due is read without a press");
    assert_eq!(rows(&mut w, fresh), json!(1), "the one whose time has not passed is not");
    assert_eq!(undo_steps(&w), steps + 1, "one step, and it is called Refresh Data");
    assert_eq!(next_undo(&w).as_deref(), Some("Refresh Data"));
}

fn undo_steps_of(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

#[test]
fn a_refresh_by_the_clock_waits_for_a_file_the_person_has_not_said_yes_to() {
    let dir = TempDir::new("refresh-ui-clock-wait");
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let set = import(&mut s, &dir, "costs.csv", COSTS);
    s.execute("data.configure_refresh", &json!({"set": set, "interval": 1})).unwrap();
    s.edit("test: a data set last read long ago", |d| {
        Arc::make_mut(&mut d.data_sets).get_mut(set).unwrap().settings_mut().time_refreshed = Some(Arc::from("2020-01-01T00:00:00"));
        Ok(())
    })
    .unwrap();
    let mut w = window_of(reopened(&mut s, &dir));
    std::fs::write(dir.file("costs.csv"), CHANGED).unwrap();
    w.advance(std::time::Duration::from_secs(60));
    w.rest();
    assert!(refresh(&w)["asking"].is_null(), "a refresh by the clock asks nothing");
    let rows = w.state_mut().execute("data.rows", &json!({"set": set})).unwrap();
    assert_eq!(rows["total"], json!(3), "and reads nothing");
}

// ------------------------------------------------------------------------------------------------: the conflicts pane

/// Three shapes linked to rows 1 to 3, the file changed so that row 2 is gone, and Refresh All pressed.
fn deleted_row_conflict() -> (Costs, u32) {
    let mut c = trusted_costs();
    c.linked(2.0, 1);
    let b = c.linked(5.0, 2);
    c.linked(8.0, 3);
    c.file(CHANGED);
    c.refresh_all();
    (c, b)
}

fn conflict_row(set: u32, shape: u32) -> String {
    format!("pane.refresh_conflicts.row.{set}.1.{shape}")
}

#[test]
fn the_pane_opens_by_itself_and_lists_the_shape_under_its_page() {
    let (c, b) = deleted_row_conflict();
    assert!(c.w.state().element("pane.refresh_conflicts").is_some(), "the pane opens after a refresh that leaves a conflict");
    let listed = refresh(&c.w)["conflicts"]["listed"].clone();
    assert_eq!(listed.as_array().map(Vec::len), Some(1), "{listed}");
    let name = listed[0]["shapeName"].as_str().unwrap().to_owned();
    assert_eq!(listed[0]["line"], json!(format!("costs: {name}")), "the data set's name, a colon and the shape's name");
    assert!(listed[0]["pageName"].as_str().is_some());
    assert!(c.w.state().element(&conflict_row(c.set, b)).is_some(), "the row is drawn");
}

#[test]
fn delete_shape_keep_shape_and_link_are_greyed_until_a_row_is_selected() {
    let (mut c, b) = deleted_row_conflict();
    for name in ["delete", "keep", "autolink", "match"] {
        assert!(!enabled(&c.w, &format!("pane.refresh_conflicts.{name}")), "{name} is greyed with nothing selected");
    }
    assert!(enabled(&c.w, "pane.refresh_conflicts.delete_all"));
    assert!(enabled(&c.w, "pane.refresh_conflicts.keep_all"));
    assert!(!enabled(&c.w, "pane.refresh_conflicts.ignore"), "no row is repeated");
    click_on(&mut c.w, &conflict_row(c.set, b));
    for name in ["delete", "keep", "autolink"] {
        assert!(enabled(&c.w, &format!("pane.refresh_conflicts.{name}")), "{name} is live with a row selected");
    }
    assert!(!enabled(&c.w, "pane.refresh_conflicts.match"), "Select Matching Row is for a repeated row");
}

#[test]
fn keep_shape_keeps_it_with_no_link_and_undo_offers_delete_conflict() {
    let (mut c, b) = deleted_row_conflict();
    let shapes = shapes_on_page(&c.w);
    click_on(&mut c.w, &conflict_row(c.set, b));
    click_on(&mut c.w, "pane.refresh_conflicts.keep");
    assert_eq!(refresh(&c.w)["conflicts"]["listed"], json!([]), "0 rows");
    assert_eq!(shapes_on_page(&c.w), shapes);
    assert_eq!(next_undo(&c.w).as_deref(), Some("Delete Conflict"));
    assert_eq!(cost(&c.w, b).as_deref(), Some("20"), "the shape keeps its value");
    c.cmd("edit.undo", json!({}));
    assert_eq!(refresh(&c.w)["conflicts"]["listed"].as_array().map(Vec::len), Some(1), "Undo brings the conflict back");
}

/// How many shapes the data set's row `row` lists as linked to it.
fn linked_count(c: &mut Costs, row: u64) -> usize {
    let rows = c.rows();
    rows["rows"].as_array().unwrap().iter().find(|r| r["id"] == json!(row)).map_or(0, |r| r["shapes"].as_array().map_or(0, Vec::len))
}

#[test]
fn delete_all_listed_shapes_deletes_them_in_one_step() {
    let (mut c, b) = deleted_row_conflict();
    let steps = undo_steps(&c.w);
    click_on(&mut c.w, "pane.refresh_conflicts.delete_all");
    assert!(!shape_ids(&c.w).contains(&b), "the shape whose row is gone is deleted");
    assert_eq!((linked_count(&mut c, 1), linked_count(&mut c, 3)), (1, 1), "the shapes of the rows that are still there stay linked");
    assert_eq!(refresh(&c.w)["conflicts"]["listed"], json!([]));
    assert_eq!((undo_steps(&c.w), next_undo(&c.w).as_deref()), (steps + 1, Some("Resolve Conflict")));
}

#[test]
fn delete_shape_deletes_only_the_shape_selected() {
    let (mut c, b) = deleted_row_conflict();
    click_on(&mut c.w, &conflict_row(c.set, b));
    click_on(&mut c.w, "pane.refresh_conflicts.delete");
    assert!(!shape_ids(&c.w).contains(&b));
    assert_eq!((linked_count(&mut c, 1), linked_count(&mut c, 3)), (1, 1), "the other shapes stay linked");
}

#[test]
fn automatically_link_opens_the_wizard_for_the_data_set_of_the_shape() {
    let (mut c, b) = deleted_row_conflict();
    click_on(&mut c.w, &conflict_row(c.set, b));
    click_on(&mut c.w, "pane.refresh_conflicts.autolink");
    assert_eq!(c.w.state().window_state()["linkData"]["wizard"]["set"], json!(c.set));
}

// ------------------------------------------------------------------------------------------------ R72: a repeated row

fn repeated_row_conflict() -> (Costs, u32) {
    let mut c = trusted_costs();
    let a = c.linked(2.0, 1);
    c.file(TWICE);
    c.refresh_all();
    (c, a)
}

#[test]
fn select_matching_row_lists_the_candidates_and_links_the_one_picked() {
    let (mut c, a) = repeated_row_conflict();
    let listed = refresh(&c.w)["conflicts"]["listed"].clone();
    assert_eq!(listed[0]["kind"], json!("repeated_row"), "{listed}");
    click_on(&mut c.w, &conflict_row(c.set, a));
    assert!(!enabled(&c.w, "pane.refresh_conflicts.delete"), "Delete Shape is for a row that is gone");
    assert!(enabled(&c.w, "pane.refresh_conflicts.match"));
    click_on(&mut c.w, "pane.refresh_conflicts.match");
    let matching = refresh(&c.w)["conflicts"]["matching"].clone();
    assert_eq!(matching["rows"].as_array().map(Vec::len), Some(2), "{matching}");
    assert!(!enabled(&c.w, "selectrow.ok"), "OK is greyed until a row is chosen");
    click_on(&mut c.w, "selectrow.row.1");
    assert!(enabled(&c.w, "selectrow.ok"));
    let second = refresh(&c.w)["conflicts"]["matching"]["chosen"].clone();
    click_on(&mut c.w, "selectrow.ok");
    assert!(refresh(&c.w)["conflicts"]["matching"].is_null());
    assert_eq!(refresh(&c.w)["conflicts"]["listed"], json!([]));
    let rows = c.rows();
    let linked = rows["rows"].as_array().unwrap().iter().find(|r| r["id"] == second).unwrap();
    assert_eq!(linked["shapes"].as_array().map(Vec::len), Some(1), "the shape is linked to the row picked");
}

#[test]
fn ignore_all_conflicts_unlinks_the_shape_and_keeps_its_value() {
    let (mut c, a) = repeated_row_conflict();
    assert!(enabled(&c.w, "pane.refresh_conflicts.ignore"));
    click_on(&mut c.w, "pane.refresh_conflicts.ignore");
    assert_eq!(refresh(&c.w)["conflicts"]["listed"], json!([]));
    assert_eq!(cost(&c.w, a).as_deref(), Some("12"));
    assert_eq!(c.rows()["total"], json!(3), "both rows stay");
}

// ------------------------------------------------------------------------------------------------ R74: Autolink After Refresh

#[test]
fn autolink_after_refresh_opens_the_wizard_once_when_the_data_set_has_no_rules() {
    let mut c = trusted_costs();
    c.file(CHANGED);
    c.cmd("window.autolinkAfterRefresh", json!({"on": true}));
    c.refresh_all();
    assert_eq!(c.w.state().window_state()["linkData"]["wizard"]["set"], json!(c.set), "the wizard opens for the data set with no rules");
}

// ------------------------------------------------------------------------------------------------ R68: in the browser

#[test]
fn in_the_browser_refresh_asks_the_browser_for_the_file_and_the_clock_and_open_are_off() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let bytes = base64::engine::general_purpose::STANDARD.encode(COSTS);
    let answer = s.execute("data.import", &json!({"kind": "csv", "path": "costs.csv", "bytes": bytes, "key": ["ID"]})).unwrap();
    let set = u32::try_from(answer["set"].as_u64().unwrap()).unwrap();
    let mut w = fast_window(DiacraftApp::new(s, None).with_inline_pictures(bundled_drawer()).with_file_host(page.clone()), SIZE);
    w.rest();
    run_command(&mut w, "window.refreshData", json!({}));
    assert!(!enabled(&w, "refreshdata.show_on_open"), "Show this dialog box on file open is greyed in the browser");
    click_on(&mut w, &format!("refreshdata.row.{set}"));
    page.will_pick("costs.csv", CHANGED.as_bytes().to_vec());
    click_on(&mut w, "refreshdata.refresh");
    assert_eq!(refresh(&w)["dialog"]["sets"][0]["progress"], json!("Completed"), "{}", refresh(&w));
    let rows = w.state_mut().execute("data.rows", &json!({"set": set})).unwrap();
    assert_eq!(rows["total"], json!(3), "the file the browser chose was read: row 2 is gone and ID 4 is new");
    assert!(refresh(&w)["web"].is_null(), "no chooser is left open");
    run_command(&mut w, "window.configureRefresh", json!({"set": set}));
    assert!(!enabled(&w, "configure.every"), "Refresh every is greyed in the browser");
}

// ------------------------------------------------------------------------------------------------ the boxes the help map opens

/// Refresh Data, open on a drawing with a data set.
pub fn refresh_data_open() -> Window {
    let mut c = trusted_costs();
    c.cmd("window.refreshData", json!({}));
    c.w
}

/// Configure Refresh, open on a drawing with a data set.
pub fn configure_open() -> Window {
    let mut c = trusted_costs();
    c.cmd("window.configureRefresh", json!({}));
    c.w
}

/// The warning before Change Data Source.
pub fn change_source_open() -> Window {
    let mut c = trusted_costs();
    c.cmd("window.configureRefresh", json!({}));
    click_on(&mut c.w, "configure.change_source");
    c.w
}

/// The question before a file is read.
pub fn trust_open() -> Window {
    let mut c = untrusted_costs();
    c.refresh_all();
    c.w
}

/// The box of a data set that could not be read.
pub fn error_open() -> Window {
    let mut c = trusted_costs();
    c.file(NO_KEY);
    c.refresh_all();
    c.w
}

/// Select Matching Row, open for a shape whose row is repeated.
pub fn matching_open() -> Window {
    let (mut c, _) = repeated_row_conflict();
    c.cmd("window.selectMatchingRow", json!({}));
    c.w
}

// ------------------------------------------------------------------------------------------------ pictures

/// Writes the window's frame as `<name>.png` into `frames`.
fn picture(w: &mut Window, textures: &Textures, frames: &std::path::Path, name: &str) {
    w.advance(std::time::Duration::from_secs(1));
    w.rest();
    save_png(&frames.join(format!("{name}.png")), paint(w, textures));
}

/// Writes pictures of the boxes, the cards and the pane into the folder `REFRESH_UI_FRAMES` names, for a person to look at. Nothing is asserted on them.
#[test]
fn pictures_of_the_boxes() {
    let Some(frames) = std::env::var_os("REFRESH_UI_FRAMES").map(std::path::PathBuf::from) else { return };
    for (size, tag) in [([1280.0, 900.0], "wide"), ([800.0, 560.0], "narrow")] {
        let textures = Textures::default();
        let dir = TempDir::new("refresh-ui-pictures");
        let mut s = diacraft_testkit::fixtures::landscape_session();
        let costs = import(&mut s, &dir, "costs.csv", COSTS);
        let parts = import(&mut s, &dir, "parts.csv", "ID,Part\n1,bolt\n2,nut\n");
        let session = reopened(&mut s, &dir);
        let mut w = fast_window_with(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), size, textures.clone());
        w.rest();
        let shot = |w: &mut Window, name: &str| picture(w, &textures, &frames, &format!("{tag}-{name}"));
        std::fs::write(dir.file("costs.csv"), CHANGED).unwrap();
        run_command(&mut w, "window.refreshData", json!({}));
        shot(&mut w, "01-refresh-data");
        click_on(&mut w, &format!("refreshdata.row.{costs}"));
        shot(&mut w, "02-selected");
        click_on(&mut w, "refreshdata.refresh_all");
        shot(&mut w, "03-question");
        // One question for each file: the second data set has a file of its own.
        click_on(&mut w, "refresh_trust.read");
        shot(&mut w, "04-second-question");
        click_on(&mut w, "refresh_trust.read");
        shot(&mut w, "05-completed");
        std::fs::write(dir.file("costs.csv"), NO_KEY).unwrap();
        click_on(&mut w, "refreshdata.refresh_all");
        shot(&mut w, "06-unable-to-connect");
        click_on(&mut w, "refresh_error.skip");
        shot(&mut w, "07-after-skip");
        click_on(&mut w, "refreshdata.close");
        run_command(&mut w, "window.configureRefresh", json!({"set": parts}));
        shot(&mut w, "08-configure");
        click_on(&mut w, "configure.every");
        shot(&mut w, "09-configure-every");
        click_on(&mut w, "configure.change_source");
        shot(&mut w, "10-warning");
        click_on(&mut w, "change_source.cancel");
        click_on(&mut w, "configure.cancel");
        // Three shapes linked to rows 1, 3 and 4 of the data set `costs` (the refresh above took row 2 away), then a file that has lost row 3.
        for (x, row) in [(2.0, 1), (5.0, 3), (8.0, 4)] {
            let before = shape_ids(&w);
            run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 5.0}));
            let shape = *shape_ids(&w).iter().find(|id| !before.contains(id)).unwrap();
            run_command(&mut w, "data.link", json!({"set": costs, "row": row, "shapes": [shape]}));
        }
        std::fs::write(dir.file("costs.csv"), "ID,Name,Cost\n1,Ann,12\n4,Di,5\n").unwrap();
        run_command(&mut w, "window.refreshAll", json!({}));
        shot(&mut w, "11-pane");
        if let Some(row) = w.state().elements().iter().find(|e| e.name.starts_with("pane.refresh_conflicts.row.")).map(|e| e.name.clone()) {
            click_on(&mut w, &row);
            shot(&mut w, "12-pane-selected");
        }
    }
}
