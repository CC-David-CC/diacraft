//! The window (vectors in the window): the Process tab's Diagram
//! Validation group, the Issues pane, the fixes and the box that says no issue was found. The pointer is given to egui as a person's would be, and what is checked is the document the commands
//! changed and what the window drew.

use diacraft_ui_egui::Pane;
use egui::{Event, Modifiers, Pos2};
use serde_json::{Value, json};

use crate::editing::edit_window;
use crate::support::{Rest, Window, click, move_to, press, run_command};

const CHECK: &str = "ribbon.Process.DiagramCheckMenu";
const IGNORE: &str = "ribbon.Process.IgnoreThisIssueMenu";
const WINDOW: &str = "ribbon.Process.IssuesWindow";

fn id_of(made: &Value) -> u32 {
    u32::try_from(made["id"].as_u64().expect("an id")).unwrap()
}

fn exec(w: &mut Window, id: &str, params: Value) -> Value {
    let answer = w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("`{id}` failed: {e}"));
    w.rest();
    answer
}

/// The drawing in a window: DiaCraft's Basic Flowchart with a Start/End `S`, a Process `P`, a Start/End `E`, a connector glued from `S` to `P`, and a second glued at its begin to `P` with its end
/// free. → the window, the page, and the ids of `S`, `P`, `E`, the first connector and the second.
fn flowchart_window() -> (Window, u32, [u32; 5]) {
    let mut w = edit_window([1280.0, 900.0]);
    exec(&mut w, "file.new", json!({"template": "basic_flowchart", "units": "us"}));
    let page = w.state().session().document().unwrap().first_foreground_page().expect("a page").id;
    let drop = |w: &mut Window, master: &str, x: f64, y: f64, text: &str| {
        let id = id_of(&exec(w, "shape.drop", json!({"master": master, "stencil": "flowchart", "page": page, "x": x, "y": y})));
        exec(w, "shape.set_text", json!({"id": id, "text": text}));
        id
    };
    let start = drop(&mut w, "Start/End", 2.0, 6.0, "Start");
    let process = drop(&mut w, "Process", 2.0, 4.0, "Do it");
    let end = drop(&mut w, "Start/End", 7.0, 6.0, "End");
    let first = id_of(&exec(&mut w, "connector.add", json!({"page": page, "from": {"id": start}, "to": {"id": process}, "context": "tool"})));
    let second = id_of(&exec(&mut w, "connector.add", json!({"page": page, "from": {"id": process}, "to": {"x": 5.0, "y": 1.0}, "context": "tool"})));
    run_command(&mut w, "window.tab", json!({"tab": "Process"}));
    (w, page, [start, process, end, first, second])
}

fn issues_state(w: &Window) -> Value {
    w.state().window_state()["issues"].clone()
}

fn rows(w: &Window) -> Vec<Value> {
    issues_state(w)["issues"].as_array().cloned().unwrap_or_default()
}

fn row_named(w: &Window, name_u: &str) -> Value {
    rows(w)
        .into_iter()
        .find(|r| r["rule"].as_str().is_some_and(|s| s.contains(name_u)))
        .unwrap_or_else(|| panic!("no row says {name_u}: {:?}", rows(w)))
}

fn panes(w: &Window) -> Value {
    w.state().window_state()["panes"].clone()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

/// A press on the icon of a large split button (its main part, which runs its command), and not on the caption under it that opens its menu.
fn press_main(w: &mut Window, name: &str) {
    let rect = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect;
    click(w, Pos2::new(rect.center().x, rect.top() + 14.0));
    w.rest();
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// The pane has a word, a title and a place among the panes; the View's Issues Window check box names it.
#[test]
fn the_issues_pane_is_a_pane_of_the_window_with_a_word_and_a_title() {
    assert_eq!(Pane::Issues.word(), "issues");
    assert_eq!(Pane::Issues.title(), "Issues");
    assert_eq!(Pane::from_name("issues"), Some(Pane::Issues));
    assert_eq!(Pane::from_name("Issues"), Some(Pane::Issues));
    assert!(Pane::ALL.contains(&Pane::Issues));
}

/// Check Diagram and Issues Window wait for a drawing only; the ignore menu waits for the drawing to hold an issue, and each ignore row for an issue selected in the
/// pane and for the state it leads to. An issue ignored leaves the list and the selection with it, until the ignored issues are shown again.
#[test]
fn the_controls_are_enabled_as_chk_r2_says() {
    let (mut w, _page, [_s, _p, _e, _first, second]) = flowchart_window();
    assert!(enabled(&w, CHECK), "a drawing is all Check Diagram needs");
    assert!(enabled(&w, WINDOW), "and Issues Window");
    assert!(!enabled(&w, IGNORE), "no issue is selected");
    exec(&mut w, "window.checkDiagram", json!({}));
    assert!(enabled(&w, IGNORE), "the drawing holds issues: the menu's Show Ignored Issues has something to do");
    assert!(w.state_mut().execute("window.ignoreIssue", &json!({"rule": false, "on": true})).is_err(), "no issue is selected yet");
    let connector_issue = row_named(&w, "not glued")["id"].as_u64().unwrap();
    exec(&mut w, "window.showIssue", json!({"issue": connector_issue}));
    assert_eq!(w.state().window_state()["selection"], json!([second]), "the connector is selected");
    assert!(enabled(&w, IGNORE), "an issue is selected");
    // Each row of the menu leads to a state: Stop Ignoring has nothing to do before an ignore, Ignore has nothing to do after it.
    let verdict = |w: &mut Window, rule: bool, on: bool| w.state_mut().execute("window.ignoreIssue", &json!({"rule": rule, "on": on}));
    assert!(verdict(&mut w, false, false).is_err(), "the issue is not ignored");
    assert!(verdict(&mut w, true, false).is_err(), "nor its rule");
    verdict(&mut w, false, true).expect("Ignore This Issue");
    w.rest();
    assert_eq!(issues_state(&w)["selected"], Value::Null, "the issue left the list, and the selection with it");
    exec(&mut w, "window.showIgnoredIssues", json!({"on": true}));
    exec(&mut w, "window.showIssue", json!({"issue": connector_issue}));
    assert_eq!(issues_state(&w)["selected"], json!(connector_issue));
    assert!(verdict(&mut w, false, true).is_err(), "the issue is ignored already");
    assert!(verdict(&mut w, false, false).is_ok(), "and Stop Ignoring This Issue has something to do");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Check Diagram on the drawing opens the Issues pane with three rows; the status line says how many.
#[test]
fn check_diagram_on_the_flowchart_drawing_opens_the_pane_with_three_rows() {
    let (mut w, _page, [_s, _p, end, _first, second]) = flowchart_window();
    assert_eq!(panes(&w), json!([]), "no pane is open");
    press_main(&mut w, CHECK);
    assert_eq!(panes(&w), json!([["issues"]]), "the check opened the pane");
    let state = issues_state(&w);
    assert_eq!(state["issues"].as_array().unwrap().len(), 3, "{state}");
    assert_eq!(state["checks"], 1);
    assert!(state["status"].as_str().unwrap().starts_with("Last checked "), "{state}");
    assert!(state["status"].as_str().unwrap().ends_with("3 issues"), "{state}");
    let loose = row_named(&w, "not glued");
    assert_eq!(
        (loose["shape"].clone(), loose["fix"].clone(), loose["category"].clone()),
        (json!(second), json!("delete_connector"), json!("Connectivity"))
    );
    assert_eq!(row_named(&w, "connected to no other shape")["shape"], json!(end));
    assert_eq!(row_named(&w, "no end shape")["shape"], Value::Null, "an issue of the page selects no shape");
    assert!(w.state().element("issues.status").is_some());
    assert!(w.state().element("issues.check").is_some_and(|e| e.enabled), "the pane has a button to check again");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A click on a row goes to the issue's page and selects its shape, and the one row selected has its fix button.
#[test]
fn a_row_goes_to_its_page_and_selects_its_shape_and_shows_its_fix() {
    let (mut w, page, [_s, _p, end, _first, second]) = flowchart_window();
    exec(&mut w, "window.checkDiagram", json!({}));
    let loose = row_named(&w, "not glued")["id"].as_u64().unwrap();
    assert!(w.state().element("issues.fix").is_none(), "no row is selected, so no fix is offered");
    press(&mut w, &format!("issues.row.{loose}"));
    w.rest();
    assert_eq!(w.state().window_state()["selection"], json!([second]));
    assert_eq!(w.state_mut().current_page(), Some(page));
    assert_eq!(issues_state(&w)["selected"], json!(loose));
    assert!(w.state().element("issues.fix").is_some_and(|e| e.enabled), "Delete Connector");
    // The shape that is alone: its row has no fix.
    let alone = row_named(&w, "connected to no other shape")["id"].as_u64().unwrap();
    press(&mut w, &format!("issues.row.{alone}"));
    w.rest();
    assert_eq!(w.state().window_state()["selection"], json!([end]));
    assert!(w.state().element("issues.fix").is_none(), "an unconnected shape has nothing to fix");
    // An issue the drawing does not list is refused in words.
    let words = w.state_mut().execute("window.showIssue", &json!({"issue": 999_999})).unwrap_err().to_string();
    assert!(words.contains("no issue"), "{words}");
}

/// Ignore This Issue hides one row, Show Ignored Issues lists it again, shaded and marked Yes, and Stop Ignoring brings it back; each is one undo step.
#[test]
fn ignore_this_issue_hides_one_row_and_show_ignored_issues_shows_it_shaded() {
    let (mut w, _page, _ids) = flowchart_window();
    exec(&mut w, "window.checkDiagram", json!({}));
    let loose = row_named(&w, "not glued")["id"].as_u64().unwrap();
    exec(&mut w, "window.showIssue", json!({"issue": loose}));
    let before = undo_steps(&w);
    exec(&mut w, "window.ignoreIssue", json!({"rule": false, "on": true}));
    assert_eq!(undo_steps(&w), before + 1, "one undo step");
    assert_eq!(rows(&w).len(), 2, "the row is hidden");
    assert!(issues_state(&w)["status"].as_str().unwrap().ends_with("2 issues, 1 ignored"), "{}", issues_state(&w));
    exec(&mut w, "window.showIgnoredIssues", json!({}));
    // The issue left the list when it was ignored, and the selection with it: shown again, it is selected again.
    exec(&mut w, "window.showIssue", json!({"issue": loose}));
    let listed = rows(&w);
    assert_eq!(listed.len(), 3, "the ignored issue is listed");
    let shaded = listed.iter().find(|r| r["id"].as_u64() == Some(loose)).unwrap();
    assert_eq!((shaded["ignored"].clone(), shaded["ignored_by"].clone()), (json!(true), json!("issue")));
    assert!(w.state().element(&format!("issues.row.{loose}")).is_some(), "the row is drawn");
    exec(&mut w, "window.ignoreIssue", json!({"rule": false, "on": false}));
    assert_eq!(rows(&w).iter().filter(|r| r["ignored"] == true).count(), 0, "Stop Ignoring brings it back");
    // Ignore Rule hides every issue of the rule.
    exec(&mut w, "window.ignoreIssue", json!({"rule": true, "on": true}));
    exec(&mut w, "window.showIgnoredIssues", json!({"on": false}));
    assert_eq!(rows(&w).len(), 2);
    assert_eq!(w.state().ui_panics(), 0);
}

/// The pane's right-click menu has the ignore choices, Show Ignored Issues and Arrange By.
#[test]
fn the_right_click_menu_of_a_row_ignores_and_arranges() {
    let (mut w, _page, _ids) = flowchart_window();
    exec(&mut w, "window.checkDiagram", json!({}));
    let loose = row_named(&w, "not glued")["id"].as_u64().unwrap();
    let at = w.state().element(&format!("issues.row.{loose}")).unwrap().rect.center();
    right_click(&mut w, at);
    for name in ["IgnoreThisIssue", "IgnoreRule", "StopIgnoringThisIssue", "StopIgnoringRule", "ShowIgnoredIssues"] {
        assert!(w.state().element(&format!("issues.menu.{name}")).is_some(), "the menu has {name}");
    }
    assert!(w.state().element("issues.menu.arrange.category").is_some(), "and Arrange By");
    assert!(!enabled(&w, "issues.menu.StopIgnoringThisIssue"), "the issue is not ignored yet");
    press(&mut w, "issues.menu.arrange.category");
    w.rest();
    assert_eq!(issues_state(&w)["arrange"], json!("category"));
    let categories: Vec<String> = rows(&w).iter().map(|r| r["category"].as_str().unwrap_or("").to_owned()).collect();
    let mut sorted = categories.clone();
    sorted.sort();
    assert_eq!(categories, sorted, "the rows are in the order of their categories");
}

/// Delete Connector deletes the connector as Delete does, in one undo step, and the list does not change until the next check.
#[test]
fn delete_connector_deletes_the_connector_in_one_undo_step() {
    let (mut w, page, [_s, _p, _e, first, second]) = flowchart_window();
    exec(&mut w, "window.checkDiagram", json!({}));
    let loose = row_named(&w, "not glued")["id"].as_u64().unwrap();
    press(&mut w, &format!("issues.row.{loose}"));
    w.rest();
    let before = undo_steps(&w);
    press(&mut w, "issues.fix");
    w.rest();
    assert_eq!(undo_steps(&w), before + 1, "one undo step");
    let doc = w.state().session().document().unwrap();
    let ids: Vec<u32> = doc.page(page).unwrap().shapes.iter().map(|s| s.id).collect();
    assert!(!ids.contains(&second), "the connector is gone");
    assert!(ids.contains(&first), "the other connector stays");
    // The list is the check's until the next one: the row stays, dimmed, with the words that say its shape is gone.
    let row = row_named(&w, "not glued");
    assert_eq!(row["note"], json!("shape not found"), "{row}");
    assert!(w.state().element("issues.fix").is_some_and(|e| !e.enabled), "an issue whose shape is gone has nothing to fix");
    exec(&mut w, "window.checkDiagram", json!({}));
    assert!(rows(&w).iter().all(|r| !r["rule"].as_str().unwrap_or("").contains("not glued")), "the next check no longer has it");
}

/// Select Both selects the shape and the shapes it overlaps, on a drawing that holds the DiaCraft Rule Set.
#[test]
fn select_both_selects_the_two_shapes_that_overlap() {
    let mut w = edit_window([1280.0, 900.0]);
    exec(&mut w, "process.import_rules", json!({"from": "diacraft"}));
    let page = w.state().session().document().unwrap().first_foreground_page().unwrap().id;
    let a = id_of(&exec(&mut w, "shape.drop", json!({"master": "rectangle", "page": page, "x": 3.0, "y": 6.0})));
    let b = id_of(&exec(&mut w, "shape.drop", json!({"master": "rectangle", "page": page, "x": 3.2, "y": 6.2})));
    run_command(&mut w, "window.tab", json!({"tab": "Process"}));
    exec(&mut w, "window.checkDiagram", json!({}));
    let overlaps: Vec<Value> = rows(&w).into_iter().filter(|r| r["fix"] == json!("select_both")).collect();
    assert_eq!(overlaps.len(), 2, "one issue for each shape: {:?}", rows(&w));
    let first = overlaps[0]["id"].as_u64().unwrap();
    press(&mut w, &format!("issues.row.{first}"));
    w.rest();
    press(&mut w, "issues.fix");
    w.rest();
    let mut selected: Vec<u64> = w.state().window_state()["selection"].as_array().unwrap().iter().filter_map(Value::as_u64).collect();
    selected.sort_unstable();
    assert_eq!(selected, [u64::from(a.min(b)), u64::from(a.max(b))], "both shapes are selected");
}

/// A check that finds nothing opens no pane and shows a box with OK.
#[test]
fn a_drawing_with_no_issue_opens_no_pane_and_a_box_says_so() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Process"}));
    exec(&mut w, "window.checkDiagram", json!({}));
    assert_eq!(panes(&w), json!([]), "no pane opened");
    assert!(w.state().element("issues.none.ok").is_some(), "the box has OK");
    assert!(w.state().is_modal_open(), "the box is a modal until it is answered");
    press(&mut w, "issues.none.ok");
    w.rest();
    assert!(w.state().element("issues.none.ok").is_none(), "OK closes the box");
    assert_eq!(panes(&w), json!([]));
    // The check imported the DiaCraft Rule Set into the drawing that had none.
    let sets = exec(&mut w, "process.rule_sets", json!({}));
    assert_eq!(sets["rule_sets"].as_array().unwrap().len(), 1);
    assert_eq!(w.state().ui_panics(), 0);
}

/// Issues Window shows and hides the pane without a check; the pane lists what the drawing holds.
#[test]
fn issues_window_shows_the_pane_and_it_lists_what_the_drawing_holds_without_checking() {
    let (mut w, _page, _ids) = flowchart_window();
    exec(&mut w, "process.check_diagram", json!({}));
    assert_eq!(w.state().window_state()["issues"], Value::Null, "the pane is not drawn");
    press(&mut w, WINDOW);
    w.rest();
    assert_eq!(panes(&w), json!([["issues"]]));
    assert_eq!(rows(&w).len(), 3, "the issues the check made are listed");
    assert_eq!(issues_state(&w)["checks"], 0, "showing the pane checks nothing");
    press(&mut w, WINDOW);
    w.rest();
    assert_eq!(panes(&w), json!([]));
}

/// A rule set turned off leaves the drawing with no active set, so the next check imports the DiaCraft one.
#[test]
fn a_rule_set_turned_off_leaves_no_active_set_so_the_check_imports_the_diacraft_one() {
    let (mut w, _page, _ids) = flowchart_window();
    let sets = exec(&mut w, "process.rule_sets", json!({}));
    let id = sets["rule_sets"][0]["id"].as_u64().unwrap();
    exec(&mut w, "process.rule_set_enable", json!({"rule_set": id, "enabled": false}));
    let none = exec(&mut w, "process.check_diagram", json!({}));
    // A drawing whose only set is off is given the DiaCraft Rule Set, as one with no set is.
    assert_eq!(none["imported"], json!(true));
}

/// Pictures of the window with the Issues pane open, in each theme, written to the folder `CHECK_DIAGRAM_DUMP` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Issues pane to CHECK_DIAGRAM_DUMP, for a person to look at"]
fn a_look_at_the_issues_pane() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("CHECK_DIAGRAM_DUMP").expect("CHECK_DIAGRAM_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let mut session = diacraft_engine::Session::new();
        session.execute("file.new", &json!({"template": "basic_flowchart", "units": "us"})).unwrap();
        let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([1280.0, 900.0])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        run_command(&mut w, "window.tab", json!({"tab": "Process"}));
        let page = w.state().session().document().unwrap().first_foreground_page().unwrap().id;
        let drop = |w: &mut Window, master: &str, x: f64, y: f64, text: &str| {
            let id = id_of(&exec(w, "shape.drop", json!({"master": master, "stencil": "flowchart", "page": page, "x": x, "y": y})));
            exec(w, "shape.set_text", json!({"id": id, "text": text}));
            id
        };
        let start = drop(&mut w, "Start/End", 2.0, 6.0, "Start");
        let process = drop(&mut w, "Process", 2.0, 4.0, "Do it");
        let _end = drop(&mut w, "Start/End", 7.0, 6.0, "End");
        exec(&mut w, "connector.add", json!({"page": page, "from": {"id": start}, "to": {"id": process}, "context": "tool"}));
        exec(&mut w, "connector.add", json!({"page": page, "from": {"id": process}, "to": {"x": 5.0, "y": 1.0}, "context": "tool"}));
        save_png(&dir.join(format!("{theme}-before.png")), paint(&w, &textures));
        exec(&mut w, "window.checkDiagram", json!({}));
        let loose = row_named(&w, "not glued")["id"].as_u64().unwrap();
        exec(&mut w, "window.showIssue", json!({"issue": loose}));
        save_png(&dir.join(format!("{theme}-checked.png")), paint(&w, &textures));
        exec(&mut w, "window.ignoreIssue", json!({"rule": false, "on": true}));
        exec(&mut w, "window.showIgnoredIssues", json!({"on": true}));
        save_png(&dir.join(format!("{theme}-ignored-shown.png")), paint(&w, &textures));
    }
}
