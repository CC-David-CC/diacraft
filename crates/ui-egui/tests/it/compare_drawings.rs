//! In the window: Review > Compare > Compare Drawings opens a dialog; OK compares the drawing on view with
//! another file off the window's thread and opens the Compare pane; choosing a line shows its page and selects its shape; the marks are the window's and are never in an export; Compare Again, the filters
//! and Close work; the Org Chart tab's Compare is the same dialog on positions only.
//!
//! The drawings are made by the commands a person uses: A (a rectangle, an ellipse and a connector between them) is saved as a file, and the drawing on view is A edited into B.

use diacraft_engine::draw::shape_frame;
use egui::{Key, Modifiers};
use serde_json::{Value, json};

use crate::editing::{edit_window, key, type_text};
use crate::support::{Rest, TempDir, Window, press, run_command};

fn state(w: &Window) -> Value {
    w.state().window_state()["compareDrawings"].clone()
}

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn run(w: &mut Window, id: &str, params: Value) -> Value {
    w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// The window on B, with A saved at `a`.
struct World {
    w: Window,
    _dir: TempDir,
    a: String,
    rect: u32,
    ellipse: u32,
    connector: u32,
    triangle: u32,
}

fn world() -> World {
    let mut w = edit_window([1400.0, 900.0]);
    let dir = TempDir::new("compare");
    let rect = id_of(&run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0})));
    let ellipse = id_of(&run(&mut w, "shape.drop", json!({"master": "ellipse", "page": 1, "x": 5.0, "y": 2.0})));
    run(&mut w, "shape.set_text", json!({"id": rect, "text": "Start"}));
    run(&mut w, "shape.set_text", json!({"id": ellipse, "text": "End"}));
    run(&mut w, "shapedata.define", json!({"id": rect, "fields": [{"label": "Cost", "type": "number", "value": 5}]}));
    let connector = id_of(&run(&mut w, "connector.add", json!({"from": {"id": rect}, "to": {"id": ellipse}})));
    let a = dir.file("a.vsdx").to_str().unwrap().to_owned();
    run(&mut w, "file.save_as", json!({"path": a}));
    run(&mut w, "shape.move", json!({"ids": [rect], "dx": 1.0, "dy": 0.0, "page": 1}));
    run(&mut w, "shapedata.set", json!({"id": rect, "row": "Cost", "value": 7}));
    run(&mut w, "shape.set_text", json!({"id": ellipse, "text": "Done"}));
    let triangle = id_of(&run(&mut w, "shape.drop", json!({"master": "triangle", "page": 1, "x": 5.0, "y": 5.0})));
    run(&mut w, "shape.delete", json!({"ids": [connector]}));
    run(&mut w, "page.rename", json!({"id": 1, "name": "Flow"}));
    w.rest();
    World { w, _dir: dir, a, rect, ellipse, connector, triangle }
}

fn open_dialog(w: &mut Window) {
    run_command(w, "window.tab", json!({"tab": "Review"}));
    let control = w.state().element("ribbon.Review.CompareDrawings").expect("Compare Drawings is drawn").clone();
    assert!(control.enabled, "Compare Drawings works with a drawing open");
    press(w, "ribbon.Review.CompareDrawings");
    w.rest();
}

/// The button opens the dialog; the path typed and OK open the pane with the items.
#[test]
fn compare_drawings_dialog_and_pane() {
    let mut world = world();
    let (revision, a) = (world.w.state().session().revision(), world.a.clone());
    assert!(state(&world.w).is_null(), "nothing of it is open to begin with");
    open_dialog(&mut world.w);
    let st = state(&world.w);
    assert_eq!((st["dialog"]["org"].clone(), st["dialog"]["this_is"].clone()), (json!(false), json!("newer")), "{st}");
    for name in ["compare.dialog", "compare.other", "compare.browse", "compare.newer", "compare.older", "compare.ok", "compare.cancel"] {
        assert!(world.w.state().element(name).is_some(), "{name} is drawn");
    }
    // OK with nothing typed says so and stays.
    press(&mut world.w, "compare.ok");
    world.w.rest();
    let st = state(&world.w);
    assert!(st["dialog"]["message"].as_str().is_some_and(|m| m.contains("Choose")), "{st}");
    assert!(world.w.state().element("compare.message").is_some());
    // The box takes the keyboard when it is clicked: the path typed and OK.
    press(&mut world.w, "compare.other");
    type_text(&mut world.w, &a);
    assert_eq!(state(&world.w)["dialog"]["other"], json!(a));
    press(&mut world.w, "compare.ok");
    world.w.rest();
    let st = state(&world.w);
    assert!(st["dialog"].is_null(), "OK closes the dialog: {st}");
    assert_eq!(st["running"], false);
    assert_eq!(st["pane"], true, "{st}");
    assert_eq!(st["run"]["this_is"], "newer");
    let kinds: Vec<&str> = st["run"]["kinds"].as_array().unwrap().iter().map(|k| k.as_str().unwrap()).collect();
    assert_eq!(kinds.first(), Some(&"page_renamed"), "{kinds:?}");
    for kind in ["moved", "data", "connections", "text", "shape_added", "shape_removed"] {
        assert!(kinds.contains(&kind), "{kind} is listed: {kinds:?}");
    }
    assert!(st["run"]["total"].as_u64().unwrap() >= 8, "{st}");
    for name in
        ["pane.compare", "compare.head", "compare.total", "compare.again", "compare.save", "compare.close", "compare.filter.added", "compare.item.0"]
    {
        assert!(world.w.state().element(name).is_some(), "{name} is drawn");
    }
    assert!(world.w.state().notice().is_some_and(|n| n.contains("change")), "{:?}", world.w.state().notice());
    assert_eq!(world.w.state().session().revision(), revision, "a comparison changes nothing of the drawing");
    // The head names both drawings and which is newer: the window state's `this_is` says the same.
    assert_eq!(state(&world.w)["run"]["this_is"], "newer");
}

/// Choosing a line shows its page and selects its shape.
#[test]
fn choosing_a_line_selects_its_shape_and_a_removed_shape_selects_nothing() {
    let mut world = world();
    let a = world.a.clone();
    run_command(&mut world.w, "window.compareDrawings", json!({"other": a}));
    world.w.rest();
    let kinds: Vec<String> = state(&world.w)["run"]["kinds"].as_array().unwrap().iter().map(|k| k.as_str().unwrap().to_owned()).collect();
    let at = |kind: &str| kinds.iter().position(|k| k == kind).unwrap_or_else(|| panic!("no {kind} line in {kinds:?}"));
    press(&mut world.w, &format!("compare.item.{}", at("data")));
    world.w.rest();
    assert_eq!(world.w.state().window_state()["selection"], json!([world.rect]), "the Cost line selects the rectangle");
    assert_eq!(state(&world.w)["chosen"], json!(at("data")));
    press(&mut world.w, &format!("compare.item.{}", at("text")));
    world.w.rest();
    assert_eq!(world.w.state().window_state()["selection"], json!([world.ellipse]));
    // The connector is only in A: its line shows the page and selects nothing.
    press(&mut world.w, &format!("compare.item.{}", at("shape_removed")));
    world.w.rest();
    assert_eq!(world.w.state().window_state()["selection"], json!([]), "a removed shape is not in this drawing");
    // The command chooses by number and refuses a number the pane has no line for.
    run_command(&mut world.w, "window.compareDrawings", json!({"choose": at("moved")}));
    assert_eq!(world.w.state().window_state()["selection"], json!([world.rect]));
    assert!(world.w.state_mut().execute("window.compareDrawings", &json!({"choose": 9999})).is_err());
}

/// The marks: an outline round each shape with a change, a dashed one where a removed shape stood; they are the window's, and an export made with the pane open is the export made without it.
#[test]
fn the_marks_are_the_windows_and_an_export_has_none() {
    let mut world = world();
    let a = world.a.clone();
    run_command(&mut world.w, "window.compareDrawings", json!({"other": a}));
    world.w.rest();
    let marks = state(&world.w)["run"]["marks"].as_array().unwrap().clone();
    let styles: Vec<&str> = marks.iter().map(|m| m["style"].as_str().unwrap()).collect();
    assert!(styles.contains(&"changed") && styles.contains(&"only_here") && styles.contains(&"only_there"), "{styles:?}");
    // The mark of the rectangle is its box on the page.
    let doc = world.w.state().session().document().unwrap();
    let frame = shape_frame(doc, 1, world.rect).unwrap();
    let round_rect = marks.iter().any(|m| {
        let b: Vec<f64> = m["box"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        m["style"] == "changed"
            && b[0] <= frame.x + 0.01
            && b[1] <= frame.y + 0.01
            && b[2] >= frame.x + frame.width - 0.01
            && b[3] >= frame.y + frame.height - 0.01
    });
    assert!(round_rect, "a changed mark holds the rectangle's box {frame:?}: {marks:?}");
    let dir = TempDir::new("compare-export");
    let (open_png, closed_png) = (dir.file("open.png"), dir.file("closed.png"));
    run(&mut world.w, "file.export", json!({"path": open_png.to_str().unwrap(), "page": 1}));
    run_command(&mut world.w, "window.compareDrawings", json!({"close": true}));
    assert!(state(&world.w).is_null(), "Close takes the marks away");
    run(&mut world.w, "file.export", json!({"path": closed_png.to_str().unwrap(), "page": 1}));
    assert_eq!(std::fs::read(&open_png).unwrap(), std::fs::read(&closed_png).unwrap(), "an export draws no outline");
    assert!(!world.w.state().pane_open(diacraft_ui_egui::Pane::Compare), "Close closes the pane");
}

/// Compare Again runs the comparison again with what it asked, after edits; the filters hide the lines of a group.
#[test]
fn compare_again_sees_a_later_edit_and_a_filter_hides_its_lines() {
    let mut world = world();
    let a = world.a.clone();
    run_command(&mut world.w, "window.compareDrawings", json!({"other": a}));
    world.w.rest();
    let before = state(&world.w)["run"]["total"].as_u64().unwrap();
    run(&mut world.w, "shape.set_text", json!({"id": world.rect, "text": "Changed again"}));
    world.w.rest();
    press(&mut world.w, "compare.again");
    world.w.rest();
    let after = state(&world.w)["run"]["total"].as_u64().unwrap();
    assert_eq!(after, before + 1, "the new text of the rectangle is one more change");
    // Added: the triangle's line goes when the filter is off, and comes back when it is on.
    let kinds: Vec<String> = state(&world.w)["run"]["kinds"].as_array().unwrap().iter().map(|k| k.as_str().unwrap().to_owned()).collect();
    let added = kinds.iter().position(|k| k == "shape_added").unwrap();
    assert!(world.w.state().element(&format!("compare.item.{added}")).is_some());
    press(&mut world.w, "compare.filter.added");
    world.w.rest();
    assert!(world.w.state().element(&format!("compare.item.{added}")).is_none(), "the Added filter is off");
    assert_eq!(state(&world.w)["hidden"], json!(["added"]));
    let marks = state(&world.w)["run"]["marks"].as_array().unwrap().len();
    press(&mut world.w, "compare.filter.added");
    world.w.rest();
    assert!(world.w.state().element(&format!("compare.item.{added}")).is_some());
    assert!(state(&world.w)["run"]["marks"].as_array().unwrap().len() > marks, "a mark goes with its line");
    let _ = (world.triangle, world.connector);
}

/// Cancel, Escape and a path that is no drawing: nothing is compared, and the dialog says why.
#[test]
fn cancel_and_escape_compare_nothing_and_a_missing_file_is_told_in_the_dialog() {
    let mut world = world();
    open_dialog(&mut world.w);
    press(&mut world.w, "compare.cancel");
    world.w.rest();
    assert!(state(&world.w).is_null());
    open_dialog(&mut world.w);
    key(&mut world.w, Key::Escape, Modifiers::NONE);
    assert!(state(&world.w).is_null(), "Escape is Cancel");
    open_dialog(&mut world.w);
    type_text(&mut world.w, "/no/such/folder/nothing.vsdx");
    press(&mut world.w, "compare.ok");
    world.w.rest();
    let st = state(&world.w);
    assert!(st["dialog"].is_object() && st["run"].is_null(), "the dialog stays: {st}");
    assert!(st["dialog"]["message"].as_str().is_some_and(|m| m.contains("not compared")), "{st}");
    // Compare type: the older choice is kept in the dialog.
    press(&mut world.w, "compare.older");
    assert_eq!(state(&world.w)["dialog"]["this_is"], "older");
}

/// F1 on the dialog and its help button name the dialog `compare` and open the topic's section on it.
#[test]
fn help_on_the_dialog_opens_its_section_of_the_topic() {
    let mut world = world();
    open_dialog(&mut world.w);
    key(&mut world.w, Key::F1, Modifiers::NONE);
    let help = world.w.state().window_state()["help"].clone();
    assert_eq!(
        (help["context"].as_str(), help["topic"].as_str(), help["anchor"].as_str()),
        (Some("dialog:compare"), Some("compare-drawings"), Some("compare")),
        "{help}"
    );
    run_command(&mut world.w, "window.help", json!({"close": true}));
    press(&mut world.w, "dialog.help.compare");
    world.w.rest();
    let help = world.w.state().window_state()["help"].clone();
    assert_eq!((help["open"].as_bool(), help["context"].as_str()), (Some(true), Some("dialog:compare")), "{help}");
    assert!(state(&world.w)["dialog"].is_object(), "the dialog stays open");
}

/// The command's refusals, in words, and its results path.
#[test]
fn the_command_refuses_what_it_cannot_do_in_words() {
    let mut world = world();
    for params in [
        json!({"scope": "everything"}),
        json!({"this_is": "sideways"}),
        json!({"choose": 0}),
        json!({"again": true}),
        json!({"other": 5}),
        json!({"other": " "}),
    ] {
        let e = world.w.state_mut().execute("window.compareDrawings", &params).unwrap_err().to_string();
        assert!(!e.is_empty(), "{params}");
    }
    let a = world.a.clone();
    run_command(&mut world.w, "window.compareDrawings", json!({"other": a, "this_is": "older"}));
    world.w.rest();
    assert_eq!(state(&world.w)["run"]["this_is"], "older");
    let e = world.w.state_mut().execute("window.compareDrawings", &json!({"results": "changes.txt"})).unwrap_err().to_string();
    assert!(e.contains(".csv"), "{e}");
}

/// In the window: Save Results is the comparison again with `results`, which writes the items of the pane as a CSV file and leaves the pane as it was.
#[test]
fn save_results_writes_the_items_of_the_pane_as_csv_and_keeps_the_pane() {
    let mut world = world();
    let a = world.a.clone();
    run_command(&mut world.w, "window.compareDrawings", json!({"other": a}));
    world.w.rest();
    let rows = state(&world.w)["run"]["rows"].as_u64().unwrap();
    assert!(rows >= 8, "the items: {rows}");
    let target = world._dir.file("changes.csv");
    run_command(&mut world.w, "window.compareDrawings", json!({"results": target.to_str().unwrap()}));
    world.w.rest();
    let bytes = std::fs::read(&target).expect("Save Results wrote the file");
    assert_eq!(&bytes[..3], &[0xEF, 0xBB, 0xBF], "a byte order mark first");
    let body = std::str::from_utf8(&bytes[3..]).expect("UTF-8");
    let records: Vec<&str> = body.split("\r\n").take_while(|r| !r.is_empty()).collect();
    assert_eq!(records[0], "Page,Shape ID,Shape name,Shape text,Kind,Item,Was,Now");
    assert_eq!(u64::try_from(records.len()).unwrap(), rows + 1, "one record for each item of the pane");
    assert_eq!(state(&world.w)["run"]["rows"].as_u64(), Some(rows), "the pane is as it was");
}

/// Org Chart > Organization Data > Compare opens the same dialog titled Compare Organization Data; its pane lists positions and no connectors.
#[test]
fn v11_the_org_chart_compare_lists_the_positions_that_changed() {
    let mut w = edit_window([1400.0, 900.0]);
    let dir = TempDir::new("compare-org");
    let put = |w: &mut Window, master: &str, at: (f64, f64)| {
        id_of(&run(w, "shape.drop", json!({"master": format!("orgchart.{master}"), "page": 1, "x": at.0, "y": at.1})))
    };
    // A position dropped onto another reports to it.
    let centre = |w: &Window, id: u32| {
        let corners = diacraft_engine::draw::shape_corners(w.state().session().document().unwrap(), 1, id).unwrap();
        (corners.iter().map(|p| p.0).sum::<f64>() / 4.0, corners.iter().map(|p| p.1).sum::<f64>() / 4.0)
    };
    let ana = put(&mut w, "executive", (4.25, 9.5));
    let at = centre(&w, ana);
    let bo = put(&mut w, "manager", at);
    let at = centre(&w, ana);
    let cy = put(&mut w, "manager", at);
    for (id, name) in [(ana, "Ana"), (bo, "Bo"), (cy, "Cy")] {
        run(&mut w, "shapedata.set", json!({"id": id, "row": "Name", "value": name}));
    }
    let a = dir.file("v1.vsdx").to_str().unwrap().to_owned();
    run(&mut w, "file.save_as", json!({"path": a}));
    run(&mut w, "orgchart.link", json!({"id": cy, "manager": bo}));
    run(&mut w, "shapedata.set", json!({"id": bo, "row": "Title", "value": "Lead"}));
    let at = centre(&w, ana);
    let di = put(&mut w, "manager", at);
    run(&mut w, "shapedata.set", json!({"id": di, "row": "Name", "value": "Di"}));
    w.rest();
    run_command(&mut w, "window.tab", json!({"tab": "Org Chart"}));
    press(&mut w, "ribbon.Org Chart.OrgChartDataCompare");
    w.rest();
    let st = state(&w);
    assert_eq!(st["dialog"]["org"], true, "{st}");
    type_text(&mut w, &a);
    press(&mut w, "compare.ok");
    w.rest();
    let st = state(&w);
    assert_eq!(st["run"]["org"], true);
    let kinds: Vec<&str> = st["run"]["kinds"].as_array().unwrap().iter().map(|k| k.as_str().unwrap()).collect();
    assert_eq!(kinds, ["title", "reports_to", "position_added"], "{st}");
    assert!(w.state().pane_layout().iter().any(|space| space.contains(&"compare")));
}

/// Pictures of the window for a person to look at: the dialog, then the pane over the page with the marks, in each theme. Not a test of anything.
#[test]
#[ignore = "writes pictures of Compare Drawings to COMPARE_DUMP, for a person to look at"]
fn a_look_at_compare_drawings() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("COMPARE_DUMP").expect("COMPARE_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let mut session = diacraft_engine::Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([1280.0, 800.0])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        let dir_files = TempDir::new("compare-look");
        let rect = id_of(&run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 6.0})));
        let ellipse = id_of(&run(&mut w, "shape.drop", json!({"master": "ellipse", "page": 1, "x": 5.0, "y": 6.0})));
        run(&mut w, "shape.set_text", json!({"id": rect, "text": "Start"}));
        run(&mut w, "shape.set_text", json!({"id": ellipse, "text": "End"}));
        run(&mut w, "shapedata.define", json!({"id": rect, "fields": [{"label": "Cost", "type": "number", "value": 5}]}));
        let connector = id_of(&run(&mut w, "connector.add", json!({"from": {"id": rect}, "to": {"id": ellipse}})));
        let a = dir_files.file("a.vsdx").to_str().unwrap().to_owned();
        run(&mut w, "file.save_as", json!({"path": a}));
        run(&mut w, "shape.move", json!({"ids": [rect], "dx": 1.0, "dy": 0.0, "page": 1}));
        run(&mut w, "shapedata.set", json!({"id": rect, "row": "Cost", "value": 7}));
        run(&mut w, "shape.set_text", json!({"id": ellipse, "text": "Done"}));
        run(&mut w, "shape.drop", json!({"master": "triangle", "page": 1, "x": 5.0, "y": 3.0}));
        run(&mut w, "shape.delete", json!({"ids": [connector]}));
        run(&mut w, "page.rename", json!({"id": 1, "name": "Flow"}));
        w.rest();
        run_command(&mut w, "window.tab", json!({"tab": "Review"}));
        w.rest();
        save_png(&dir.join(format!("{theme}-ribbon.png")), paint(&w, &textures));
        run_command(&mut w, "window.compareDrawings", json!({}));
        w.rest();
        type_text(&mut w, &a);
        save_png(&dir.join(format!("{theme}-dialog.png")), paint(&w, &textures));
        press(&mut w, "compare.ok");
        w.rest();
        save_png(&dir.join(format!("{theme}-pane.png")), paint(&w, &textures));
    }
}
