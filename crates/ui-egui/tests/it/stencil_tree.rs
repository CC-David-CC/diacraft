//! The tree of More Shapes in the window: categories, folders inside folders and stencils, driven as a person drives them (the pointer and the keys) on the engine's own
//! stencils and, for folders that no shipped stencil stands in yet, on descriptors a test gives the window (`with_stencil_list`) and on the synthetic catalogue of the engine's test support.
//! Nothing here ships a stencil: the descriptors and the synthetic families exist in tests alone.

use diacraft_engine::stencil::synthetic;
use diacraft_engine::stencil::work;
use diacraft_ui_egui::DiacraftApp;
use egui::{Key, Modifiers, Rect, pos2, vec2};
use serde_json::{Value, json};

use crate::editing::{drag_tile_to, edit_window, edit_window_with, key, shape_ids};
use crate::support::{Rest, TempDir, Window, click, elements_named, move_to, run_command};

const SIZE: [f32; 2] = [1280.0, 900.0];

fn at(w: &Window, name: &str) -> egui::Pos2 {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn: {:?}", menu_names(w))).rect.center()
}

fn hit(w: &mut Window, name: &str) {
    let pos = at(w, name);
    click(w, pos);
    w.rest();
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn: {:?}", menu_names(w))).rect
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

/// The names of the elements the window drew whose name starts with `prefix`, with the prefix off, left to right and top to bottom.
fn names(w: &Window, prefix: &str) -> Vec<String> {
    let mut found = elements_named(w, prefix);
    found.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y).then(a.1.min.x.total_cmp(&b.1.min.x)));
    found.into_iter().map(|(name, ..)| name.strip_prefix(prefix).unwrap_or(&name).to_owned()).collect()
}

/// Every element of the menus the last frame drew: for the words of a failure.
fn menu_names(w: &Window) -> Vec<String> {
    w.state()
        .elements()
        .iter()
        .filter(|e| ["shapes.more", "shapes.category", "shapes.submenuOf"].iter().any(|p| e.name.starts_with(p)))
        .map(|e| e.name.clone())
        .collect()
}

/// More Shapes, then each folder of `path` in turn.
fn open_folder(w: &mut Window, path: &[&str]) {
    hit(w, "shapes.more");
    for folder in path {
        hit(w, &format!("shapes.category.{folder}"));
    }
}

/// Escape closes one menu at a time: enough of them closes all.
fn close_menus(w: &mut Window) {
    for _ in 0..6 {
        key(w, Key::Escape, Modifiers::NONE);
    }
}

/// The ids the engine has open, in the order of the list.
fn engine_open(w: &mut Window) -> Vec<String> {
    let list = w.state_mut().execute("stencil.list", &json!({})).expect("stencil.list");
    list["stencils"].as_array().expect("stencils").iter().filter_map(|s| s["id"].as_str().map(str::to_owned)).collect()
}

fn shown_stencil(w: &Window) -> Value {
    w.state().window_state()["stencil"].clone()
}

fn titles(w: &mut Window) -> Vec<String> {
    crate::stencil_files::rows(w)
}

/// A folder of a descriptor.
fn folder(id: &str, name: &str) -> Value {
    json!({"id": id, "name": name})
}

/// An open stencil of a test's own with one master, standing under `path`.
fn opened(id: &str, name: &str, path: &[Value]) -> Value {
    json!({"id": id, "name": name, "builtin": true, "category": path[0]["name"], "category_path": path,
        "masters": [{"id": format!("{id}.one"), "name": "One", "width": 1.0, "height": 1.0}]})
}

/// A closed stencil of a test's own, standing under `path`.
fn closed(id: &str, name: &str, path: &[Value]) -> Value {
    json!({"id": id, "name": name, "builtin": true, "category": path[0]["name"], "category_path": path, "masters_total": 3})
}

/// Descriptors of stencils that stand in folders the shipped catalogue has none in: two documented paths (Business > Charts and Graphs and Maps
/// and Floor Plans > Building Plan), the drawing aids' category, and places that hold nothing to see.
fn nested() -> Value {
    let business = folder("business", "Business");
    let charts = folder("charts-graphs", "Charts and Graphs");
    let maps = folder("maps", "Maps and Floor Plans");
    let building = folder("building-plan", "Building Plan");
    let mut aids = folder("drawing-aids", "Drawing Aids");
    aids["last"] = json!(true);
    json!({
        "stencils": [
            opened("basic", "Basic Shapes", &[folder("general", "General")]),
            opened("t-walls", "Test Walls", &[maps.clone(), building.clone()]),
            // Open and with no master to see: it makes no folder.
            json!({"id": "t-blank", "name": "Test Blank", "builtin": true, "category": "Blank Place",
                "category_path": [folder("blank", "Blank Place")], "masters": []})
        ],
        "available": [
            closed("t-charting", "Test Charting", &[business.clone(), charts]),
            closed("t-org", "Test Org", std::slice::from_ref(&business)),
            closed("t-aid", "Test Aid", &[aids]),
            json!({"id": "t-empty", "name": "Test Empty", "category": "Empty Place", "category_path": [folder("empty", "Empty Place")], "masters_total": 0}),
            json!({"id": "t-void", "name": "Test Void", "category": "Business",
                "category_path": [business, folder("void", "Void Folder")], "masters_total": 0})
        ]
    })
}

fn window_with(list: Value) -> Window {
    edit_window_with(SIZE, move |app: DiacraftApp| app.with_stencil_list(&list))
}

#[test]
fn general_has_basic_shapes_and_flowchart_opens_bpmn_exactly_once() {
    let mut w = edit_window(SIZE);
    open_folder(&mut w, &["General"]);
    assert!(drawn(&w, "shapes.more.Basic Shapes") && drawn(&w, "shapes.open.Basic Shapes"), "an open stencil is checked");
    close_menus(&mut w);
    // BPMN Shapes is shipped and closed: it is offered without a check mark.
    open_folder(&mut w, &["Flowchart"]);
    assert!(drawn(&w, "shapes.more.BPMN Shapes") && !drawn(&w, "shapes.open.BPMN Shapes"));
    let before = engine_open(&mut w);
    assert!(!before.iter().any(|id| id == "bpmn"));
    hit(&mut w, "shapes.more.BPMN Shapes");
    assert_eq!(shown_stencil(&w), "bpmn");
    // The menu stays open. Chosen again, checked, it closes; chosen once more it opens again, once.
    assert!(drawn(&w, "shapes.open.BPMN Shapes"), "now it is checked");
    hit(&mut w, "shapes.more.BPMN Shapes");
    assert!(!engine_open(&mut w).iter().any(|id| id == "bpmn"), "the checked entry closes it");
    assert!(!titles(&mut w).iter().any(|n| n == "BPMN Shapes"));
    assert!(!drawn(&w, "shapes.open.BPMN Shapes"));
    hit(&mut w, "shapes.more.BPMN Shapes");
    assert_eq!(shown_stencil(&w), "bpmn");
    let after = engine_open(&mut w);
    assert_eq!(after.iter().filter(|id| *id == "bpmn").count(), 1, "{after:?}");
    assert_eq!(after.len(), before.len() + 1);
    assert_eq!(titles(&mut w).iter().filter(|n| *n == "BPMN Shapes").count(), 1);
    assert!(w.state().element("shapes.tile.Task").is_some(), "its masters are on view");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn nested_folders_open_one_after_another_and_a_row_acts_by_its_id() {
    let mut w = window_with(nested());
    open_folder(&mut w, &["Business"]);
    // Folders come first, then the stencils of the folder; the folder under Business is a row that opens.
    let rows: Vec<String> = names(&w, "shapes.category.").into_iter().filter(|n| n == "Charts and Graphs").collect();
    assert_eq!(rows.len(), 1, "{:?}", menu_names(&w));
    assert!(drawn(&w, "shapes.more.Test Org"));
    assert!(!drawn(&w, "shapes.more.Test Charting"), "its folder is not open yet");
    assert!(rect_of(&w, "shapes.category.Charts and Graphs").center().y < rect_of(&w, "shapes.more.Test Org").center().y, "folders first");
    hit(&mut w, "shapes.category.Charts and Graphs");
    assert!(drawn(&w, "shapes.more.Test Charting") && !drawn(&w, "shapes.open.Test Charting"));
    // The choice sends the id to the engine, which has no such stencil and says so, naming it.
    hit(&mut w, "shapes.more.Test Charting");
    assert!(w.state().notice().is_some_and(|n| n.contains("t-charting")), "{:?}", w.state().notice());
    close_menus(&mut w);
    open_folder(&mut w, &["Maps and Floor Plans", "Building Plan"]);
    assert!(drawn(&w, "shapes.more.Test Walls") && drawn(&w, "shapes.open.Test Walls"));
    // Checked, the choice closes it: the id goes to the engine, which has no such stencil open and says so, naming it.
    hit(&mut w, "shapes.more.Test Walls");
    assert!(w.state().notice().is_some_and(|n| n.contains("t-walls")), "{:?}", w.state().notice());
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_folder_with_nothing_to_see_is_not_listed_and_the_drawing_aids_stand_last() {
    let mut w = window_with(nested());
    hit(&mut w, "shapes.more");
    assert_eq!(names(&w, "shapes.category."), ["Business", "General", "Maps and Floor Plans", "Drawing Aids"]);
    hit(&mut w, "shapes.category.Business");
    assert!(!drawn(&w, "shapes.category.Void Folder"), "a folder whose one stencil holds nothing is not there");
    assert!(!drawn(&w, "shapes.more.Test Void"));
    close_menus(&mut w);
    // No gathering of the window's own is in the menu.
    hit(&mut w, "shapes.more");
    assert!(!drawn(&w, "shapes.more.Quick Shapes"));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Two stencils that share a name, in folders whose names then change so that their order turns round: the open folder, the stencil on view and the check marks stay with the ids.
#[test]
fn a_change_of_names_keeps_the_open_folder_and_the_stencil_on_view() {
    let list = |alpha: &str, beta: &str, shared: &str| {
        json!({"stencils": [
            opened("t-one", shared, &[folder("alpha", alpha)]),
            opened("t-two", shared, &[folder("beta", beta)])
        ], "available": []})
    };
    let mut w = window_with(list("Alpha", "Beta", "Parts"));
    open_folder(&mut w, &["Beta"]);
    hit(&mut w, "shapes.more.Parts");
    // A checked row closes its stencil: the engine, which has no such stencil open, names the id it was sent.
    assert!(w.state().notice().is_some_and(|n| n.contains("t-two")), "the row acts by its id, whatever its name: {:?}", w.state().notice());
    run_command(&mut w, "window.stencil", json!({"stencil": "t-two"}));
    // The choice left the menu open: it is closed and opened again.
    close_menus(&mut w);
    // The folder of t-two stays open when its new name moves it to the top. The pointer is taken off the menu first: a row that comes under a resting pointer opens, as any menu's does.
    open_folder(&mut w, &["Beta"]);
    move_to(&mut w, pos2(1100.0, 700.0));
    w.rest();
    assert!(drawn(&w, "shapes.submenuOf.Beta"), "{:?}", menu_names(&w));
    w.state_mut().set_stencil_list(&list("Zulu", "Mike", "Pieces"));
    w.step();
    w.step();
    assert_eq!(shown_stencil(&w), "t-two", "the stencil on view is the same one");
    assert_eq!(names(&w, "shapes.category."), ["Mike", "Zulu"]);
    assert!(drawn(&w, "shapes.submenuOf.Mike") && !drawn(&w, "shapes.submenuOf.Zulu"), "the open folder is the same one: {:?}", menu_names(&w));
    // And a click on the row of that folder acts on its stencil, t-two, whatever the view was meanwhile.
    run_command(&mut w, "window.stencil", json!({"stencil": "t-one"}));
    w.step();
    hit(&mut w, "shapes.more.Pieces");
    assert!(w.state().notice().is_some_and(|n| n.contains("t-two")), "{:?}", w.state().notice());
    assert_eq!(shown_stencil(&w), "t-one", "the view stays where it was");
    assert_eq!(titles(&mut w), ["Pieces", "Pieces"]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// Every open menu is inside the window and its rows can be seen and pressed, at two small sizes.
#[test]
fn nested_menus_stay_inside_a_small_window_and_every_row_works() {
    for size in [[700.0_f32, 600.0], [480.0, 340.0]] {
        let mut w = edit_window_with(size, |app| app.with_stencil_list(&nested()));
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(size[0], size[1]));
        open_folder(&mut w, &["Business", "Charts and Graphs"]);
        for name in ["shapes.category.Charts and Graphs", "shapes.more.Test Charting"] {
            let row = rect_of(&w, name);
            assert!(screen.contains_rect(row), "{size:?} {name}: {row:?} is inside {screen:?}");
            assert!(row.width() >= 100.0 && row.height() >= 20.0, "{size:?} {name} has room: {row:?}");
        }
        for (name, rect, _) in elements_named(&w, "shapes.submenuOf.") {
            assert!(screen.contains_rect(rect), "{size:?} {name}: {rect:?}");
        }
        hit(&mut w, "shapes.more.Test Charting");
        assert!(w.state().notice().is_some_and(|n| n.contains("t-charting")), "{size:?}: {:?}", w.state().notice());
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// The name of the menu row that has the keyboard, if one does.
fn focused_row(w: &Window) -> Option<String> {
    let id = w.ctx.memory(|m| m.focused())?;
    let rect = w.ctx.read_response(id)?.rect;
    w.state()
        .elements()
        .iter()
        .find(|e| (e.name.starts_with("shapes.category.") || e.name.starts_with("shapes.more.")) && e.rect == rect)
        .map(|e| e.name.clone())
}

/// A stroke of the accent colour round `rect` is drawn: the ring of the row that has the keyboard.
fn has_ring(w: &Window, rect: Rect) -> bool {
    let accent = diacraft_ui_egui::theme::Tokens::get(&w.ctx).accent;
    w.output().shapes.iter().any(|clipped| {
        matches!(&clipped.shape, egui::Shape::Rect(r) if r.stroke.color == accent && (r.rect.min - rect.min).length() < 1.0 && (r.rect.max - rect.max).length() < 1.0)
    })
}

/// A key, and the frames egui takes to move the focus and open a menu.
fn press(w: &mut Window, k: Key) {
    key(w, k, Modifiers::NONE);
    w.step();
    w.step();
    w.rest();
}

#[test]
fn the_keyboard_reaches_every_level_with_a_visible_focus() {
    let mut w = window_with(nested());
    press(&mut w, Key::F6);
    press(&mut w, Key::Tab);
    press(&mut w, Key::Tab);
    assert_eq!(w.state().window_state()["shapesFocus"], "more");
    press(&mut w, Key::Enter);
    assert!(drawn(&w, "shapes.category.Business"), "Enter opens More Shapes");
    press(&mut w, Key::ArrowDown);
    assert_eq!(focused_row(&w).as_deref(), Some("shapes.category.Business"), "My Shapes is quiet and passed over");
    assert!(has_ring(&w, rect_of(&w, "shapes.category.Business")), "the focus is drawn");
    press(&mut w, Key::ArrowRight);
    assert_eq!(focused_row(&w).as_deref(), Some("shapes.category.Charts and Graphs"), "Right goes into the submenu");
    assert!(has_ring(&w, rect_of(&w, "shapes.category.Charts and Graphs")));
    press(&mut w, Key::ArrowRight);
    assert_eq!(focused_row(&w).as_deref(), Some("shapes.more.Test Charting"), "and into the folder inside");
    assert!(has_ring(&w, rect_of(&w, "shapes.more.Test Charting")));
    press(&mut w, Key::ArrowLeft);
    assert_eq!(focused_row(&w).as_deref(), Some("shapes.category.Charts and Graphs"), "Left goes back one menu");
    assert!(!drawn(&w, "shapes.more.Test Charting"));
    press(&mut w, Key::ArrowDown);
    assert_eq!(focused_row(&w).as_deref(), Some("shapes.more.Test Org"));
    press(&mut w, Key::ArrowUp);
    press(&mut w, Key::ArrowRight);
    press(&mut w, Key::Enter);
    assert!(w.state().notice().is_some_and(|n| n.contains("t-charting")), "Enter chooses: {:?}", w.state().notice());
    // The menus stay open and the keyboard stays on the row; Escape closes every one.
    assert!(drawn(&w, "shapes.category.Business") && drawn(&w, "shapes.more.Test Charting"), "{:?}", menu_names(&w));
    assert_eq!(focused_row(&w).as_deref(), Some("shapes.more.Test Charting"));
    press(&mut w, Key::Escape);
    assert!(!drawn(&w, "shapes.category.Business") && !drawn(&w, "shapes.more.Test Charting"), "{:?}", menu_names(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A stencil of the Flowchart category that a new drawing keeps closed and that stands after another closed one (BPMN Shapes), so that opening it moves it among the open ones the
/// next time the menu opens.
const WORKFLOW: &str = "Work Flow Objects - 3D";
const WORKFLOW_ID: &str = "workflow-objects-3d";

fn is_open(w: &mut Window, id: &str) -> bool {
    engine_open(w).iter().any(|open| open == id)
}

/// A click on a stencil's row opens or closes the stencil and leaves More Shapes and the submenu open, the row where it was; Escape and a click on the
/// drawing close the menu and open or close nothing.
#[test]
fn a_click_on_a_stencil_row_toggles_it_and_more_shapes_stays_open() {
    let mut w = edit_window(SIZE);
    open_folder(&mut w, &["Flowchart"]);
    let row_name = format!("shapes.more.{WORKFLOW}");
    let mark = format!("shapes.open.{WORKFLOW}");
    assert!(drawn(&w, &row_name) && !drawn(&w, &mark), "closed in a new drawing: {:?}", menu_names(&w));
    assert!(!is_open(&mut w, WORKFLOW_ID));
    let row = rect_of(&w, &row_name);
    hit(&mut w, &row_name);
    assert!(is_open(&mut w, WORKFLOW_ID), "the click opens it");
    assert_eq!(shown_stencil(&w), WORKFLOW_ID, "and shows it");
    assert_eq!(titles(&mut w).iter().filter(|n| *n == WORKFLOW).count(), 1, "with its title row");
    assert!(
        drawn(&w, "shapes.category.General") && drawn(&w, "shapes.submenuOf.Flowchart"),
        "More Shapes and the submenu stay open: {:?}",
        menu_names(&w)
    );
    assert!(drawn(&w, &mark), "checked at once");
    assert_eq!(rect_of(&w, &row_name), row, "the row keeps its place while the menu stays open");
    // A second click closes it, and the menus stay.
    hit(&mut w, &row_name);
    assert!(!is_open(&mut w, WORKFLOW_ID), "the second click closes it");
    assert!(!titles(&mut w).iter().any(|n| n == WORKFLOW));
    assert!(drawn(&w, "shapes.submenuOf.Flowchart") && !drawn(&w, &mark), "{:?}", menu_names(&w));
    assert_eq!(rect_of(&w, &row_name), row);
    // Opened once more; Escape closes every menu and opens or closes nothing.
    hit(&mut w, &row_name);
    let open = engine_open(&mut w);
    assert!(open.iter().any(|id| id == WORKFLOW_ID));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!drawn(&w, "shapes.category.General") && !drawn(&w, "shapes.submenuOf.Flowchart"), "{:?}", menu_names(&w));
    assert_eq!(engine_open(&mut w), open);
    // Opened again, the menu lists the open stencils first: the row is no longer where it stood when the stencil was closed.
    open_folder(&mut w, &["Flowchart"]);
    assert!(drawn(&w, &mark));
    assert!(rect_of(&w, &row_name).top() < row.top(), "among the open ones now: {:?} was {row:?}", rect_of(&w, &row_name));
    // A click on the drawing closes the menu too, and places nothing.
    let canvas = rect_of(&w, "canvas");
    let spot = pos2(canvas.right() - 80.0, canvas.bottom() - 80.0);
    assert!(elements_named(&w, "shapes.submenu").iter().all(|(_, r, _)| !r.contains(spot)), "the spot is off the menus");
    let shapes = shape_ids(&w);
    click(&mut w, spot);
    w.rest();
    assert!(!drawn(&w, "shapes.category.General") && !drawn(&w, "shapes.submenuOf.Flowchart"), "{:?}", menu_names(&w));
    assert_eq!(engine_open(&mut w), open);
    assert_eq!(shape_ids(&w), shapes, "the click placed nothing");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Enter and Space on the row that has the keyboard do what a click does, and the menus and the keyboard stay where they were.
#[test]
fn enter_and_space_on_a_stencil_row_toggle_it_and_keep_the_menus_and_the_keyboard() {
    let mut w = edit_window(SIZE);
    press(&mut w, Key::F6);
    press(&mut w, Key::Tab);
    press(&mut w, Key::Tab);
    assert_eq!(w.state().window_state()["shapesFocus"], "more");
    press(&mut w, Key::Enter);
    for _ in 0..16 {
        if focused_row(&w).as_deref() == Some("shapes.category.Flowchart") {
            break;
        }
        press(&mut w, Key::ArrowDown);
    }
    assert_eq!(focused_row(&w).as_deref(), Some("shapes.category.Flowchart"), "{:?}", menu_names(&w));
    press(&mut w, Key::ArrowRight);
    let row_name = format!("shapes.more.{WORKFLOW}");
    for _ in 0..60 {
        if focused_row(&w).as_deref() == Some(row_name.as_str()) {
            break;
        }
        press(&mut w, Key::ArrowDown);
    }
    assert_eq!(focused_row(&w).as_deref(), Some(row_name.as_str()), "{:?}", menu_names(&w));
    press(&mut w, Key::Enter);
    assert!(is_open(&mut w, WORKFLOW_ID), "Enter opens it");
    assert_eq!(shown_stencil(&w), WORKFLOW_ID);
    assert!(drawn(&w, &format!("shapes.open.{WORKFLOW}")) && drawn(&w, "shapes.category.General"), "{:?}", menu_names(&w));
    assert_eq!(focused_row(&w).as_deref(), Some(row_name.as_str()), "the keyboard stays on the row");
    assert!(has_ring(&w, rect_of(&w, &row_name)), "and its ring is drawn");
    press(&mut w, Key::Space);
    assert!(!is_open(&mut w, WORKFLOW_ID), "Space closes it");
    assert!(drawn(&w, "shapes.submenuOf.Flowchart") && !drawn(&w, &format!("shapes.open.{WORKFLOW}")), "{:?}", menu_names(&w));
    assert_eq!(focused_row(&w).as_deref(), Some(row_name.as_str()));
    press(&mut w, Key::Space);
    assert!(is_open(&mut w, WORKFLOW_ID), "Space opens it again");
    // The arrows still move from there.
    press(&mut w, Key::ArrowUp);
    let above = focused_row(&w);
    assert!(above.is_some() && above.as_deref() != Some(row_name.as_str()), "Up moves to the row above: {above:?}");
    press(&mut w, Key::Escape);
    assert!(!drawn(&w, "shapes.category.General") && !drawn(&w, &row_name), "{:?}", menu_names(&w));
    assert!(is_open(&mut w, WORKFLOW_ID), "Escape opens or closes nothing");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The marks of the folders the last frame drew, for the words of a failure.
fn marks(w: &Window) -> Vec<String> {
    names(w, "shapes.holdsOpen.")
}

/// A dot of the accent colour is painted inside `rect`: the mark of a folder that holds an open stencil.
fn has_dot(w: &Window, rect: Rect) -> bool {
    let accent = diacraft_ui_egui::theme::Tokens::get(&w.ctx).accent;
    w.output().shapes.iter().any(|clipped| matches!(&clipped.shape, egui::Shape::Circle(c) if c.fill == accent && rect.contains(c.center)))
}

/// A category row, and each folder row down to an open stencil, carries a mark while the stencil is open, and loses it when it closes; the stencil's
/// row keeps its check mark.
#[test]
fn a_category_marks_an_open_stencil_inside_it_and_loses_the_mark_when_it_closes() {
    let mut w = edit_window(SIZE);
    let list = w.state_mut().execute("stencil.list", &json!({})).expect("stencil.list");
    let entry = list["available"]
        .as_array()
        .expect("available")
        .iter()
        .find(|s| s["id"] == "network")
        .cloned()
        .expect("the network stencil is closed in a new drawing");
    let name = entry["name"].as_str().expect("its name").to_owned();
    let path: Vec<String> =
        entry["category_path"].as_array().expect("its folders").iter().map(|f| f["name"].as_str().expect("a folder's name").to_owned()).collect();
    assert!(!path.is_empty(), "{entry}");
    hit(&mut w, "shapes.more");
    // The categories of the stencils a new drawing opens carry the mark; the network's does not yet.
    assert!(drawn(&w, "shapes.holdsOpen.General") && drawn(&w, "shapes.holdsOpen.Flowchart"), "{:?}", marks(&w));
    assert!(has_dot(&w, rect_of(&w, "shapes.holdsOpen.General")), "the mark is painted");
    assert!(!drawn(&w, &format!("shapes.holdsOpen.{}", path[0])), "{:?}", marks(&w));
    for folder in &path {
        hit(&mut w, &format!("shapes.category.{folder}"));
    }
    for folder in &path {
        assert!(!drawn(&w, &format!("shapes.holdsOpen.{folder}")), "{folder}: {:?}", marks(&w));
    }
    let row = format!("shapes.more.{name}");
    hit(&mut w, &row);
    assert!(is_open(&mut w, "network"));
    for folder in &path {
        let mark = format!("shapes.holdsOpen.{folder}");
        assert!(drawn(&w, &mark), "{folder} marks the open stencil, at every level: {:?}", marks(&w));
        let category = rect_of(&w, &format!("shapes.category.{folder}"));
        assert!(category.contains_rect(rect_of(&w, &mark)), "{folder}: the mark is on its row");
        assert!(has_dot(&w, rect_of(&w, &mark)), "{folder}: the mark is painted");
    }
    assert!(drawn(&w, &format!("shapes.open.{name}")), "the stencil's row keeps its check mark");
    // The last open stencil inside closes: no folder of its path keeps the mark, and the others keep theirs.
    hit(&mut w, &row);
    assert!(!is_open(&mut w, "network"));
    for folder in &path {
        assert!(!drawn(&w, &format!("shapes.holdsOpen.{folder}")), "{folder}: {:?}", marks(&w));
    }
    assert!(drawn(&w, "shapes.holdsOpen.General"), "{:?}", marks(&w));
    close_menus(&mut w);
    assert!(marks(&w).is_empty(), "nothing is marked with the menu closed");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A stencil four folders deep marks each of the four rows, and the marks go when the list the window reads has it closed.
#[test]
fn a_stencil_four_folders_deep_marks_every_level_and_the_marks_follow_the_list() {
    let deep: Vec<Value> = (1..=4).map(|i| folder(&format!("level-{i}"), &format!("Level {i}"))).collect();
    let business = folder("business", "Business");
    let general = folder("general", "General");
    let list = |deep_open: bool| {
        let (mut stencils, mut available) = (
            vec![opened("basic", "Basic Shapes", std::slice::from_ref(&general))],
            vec![closed("t-org", "Test Org", std::slice::from_ref(&business))],
        );
        if deep_open {
            stencils.push(opened("t-deep", "Test Deep", &deep));
        } else {
            available.push(closed("t-deep", "Test Deep", &deep));
        }
        json!({"stencils": stencils, "available": available})
    };
    let levels = ["Level 1", "Level 2", "Level 3", "Level 4"];
    let mut w = window_with(list(true));
    open_folder(&mut w, &levels);
    for level in levels {
        assert!(drawn(&w, &format!("shapes.holdsOpen.{level}")), "{level}: {:?}", marks(&w));
    }
    assert!(drawn(&w, "shapes.holdsOpen.General") && !drawn(&w, "shapes.holdsOpen.Business"), "{:?}", marks(&w));
    assert!(drawn(&w, "shapes.open.Test Deep"));
    close_menus(&mut w);
    // The list changes: the deep stencil is closed now.
    w.state_mut().set_stencil_list(&list(false));
    w.step();
    open_folder(&mut w, &levels);
    for level in levels {
        assert!(!drawn(&w, &format!("shapes.holdsOpen.{level}")), "{level}: {:?}", marks(&w));
    }
    assert!(drawn(&w, "shapes.more.Test Deep") && !drawn(&w, "shapes.open.Test Deep"), "{:?}", menu_names(&w));
    assert!(drawn(&w, "shapes.holdsOpen.General"), "{:?}", marks(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_stencil_file_the_title_order_and_quick_shapes_are_as_before() {
    let dir = TempDir::new("tree-file");
    let path = crate::stencil_files::write_stencil(&dir, "Parts.vssx");
    let mut w = edit_window(SIZE);
    run_command(&mut w, "shapes.openStencil", json!({"path": path.to_str().unwrap()}));
    let before = titles(&mut w);
    assert_eq!(before.last().map(String::as_str), Some("Parts"), "{before:?}");
    open_folder(&mut w, &["Flowchart"]);
    assert!(!drawn(&w, "shapes.more.Parts"), "More Shapes lists no file");
    hit(&mut w, "shapes.more.BPMN Shapes");
    let after = titles(&mut w);
    assert_eq!(after.iter().filter(|n| *n != "BPMN Shapes").cloned().collect::<Vec<_>>(), before, "the titles there were keep their order");
    assert_eq!(engine_open(&mut w).iter().filter(|id| *id == "bpmn").count(), 1);
    // Quick Shapes, of the file and of a built-in stencil, are as they were.
    run_command(&mut w, "stencil.add_quick", json!({"stencil": "bpmn", "master": "bpmn.task"}));
    run_command(&mut w, "stencil.add_quick", json!({"stencil": "file-1", "master": "1"}));
    run_command(&mut w, "window.stencil", json!({"stencil": "quick"}));
    assert!(w.state().element("shapes.tile.Task").is_some() && w.state().element("shapes.tile.Box").is_some());
    run_command(&mut w, "window.stencil", json!({"stencil": "file-1"}));
    assert!(w.state().element("shapes.tile.Box").is_some());
    // The file closes and opens again from its path; the built-in stencils stay.
    run_command(&mut w, "stencil.close", json!({"id": "file-1"}));
    run_command(&mut w, "shapes.openStencil", json!({"path": path.to_str().unwrap()}));
    assert_eq!(shown_stencil(&w), "file-2");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_minimised_strip_reaches_the_folders() {
    let mut w = window_with(nested());
    hit(&mut w, "shapes.collapse");
    hit(&mut w, "shapes.stripMore");
    assert!(drawn(&w, "shapes.category.Maps and Floor Plans"), "{:?}", menu_names(&w));
    hit(&mut w, "shapes.category.Maps and Floor Plans");
    hit(&mut w, "shapes.category.Building Plan");
    hit(&mut w, "shapes.more.Test Walls");
    // Checked, the row closes it: the engine names the id it was sent, from the minimised strip too.
    assert!(w.state().notice().is_some_and(|n| n.contains("t-walls")), "{:?}", w.state().notice());
    assert!(drawn(&w, "shapes.strip"), "the pane stays minimised");
    assert!(
        drawn(&w, "shapes.submenuOf.Building Plan") && drawn(&w, "shapes.more.Test Walls"),
        "the strip's menu stays open too: {:?}",
        menu_names(&w)
    );
    assert_eq!(w.state().ui_panics(), 0);
}

/// Where the rows of More Shapes and of the open submenus stand, by name: the rows of the stencil commands, of the categories and folders, of the stencils and the lists of the open
/// submenus. The title rows of the strip's own list and the marks are left out: they are what changes.
fn menu_places(w: &Window) -> Vec<(String, Rect)> {
    let mut found: Vec<(String, Rect)> = ["shapes.moreMenu.", "shapes.category.", "shapes.more.", "shapes.submenuOf."]
        .iter()
        .flat_map(|prefix| elements_named(w, prefix))
        .map(|(name, rect, _)| (name, rect))
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// How far My Shapes stands below the first row of the strip's list of open stencils: the height of that list, whatever the place the window gave the menu.
fn list_depth(w: &Window) -> f32 {
    rect_of(w, "shapes.moreMenu.myShapes").min.y - rect_of(w, "shapes.stripMenu.Quick Shapes").min.y
}

/// The rows of the minimised strip's More Shapes menu keep their places while a stencil is opened or closed in a submenu and the menu stays open: the list of
/// open stencils above them is as tall as it was when the menu opened, so My Shapes, the categories and the open submenus do not move by a row.
fn strip_rows_keep_their_places(folder: &str, stencil: &str, id: &str, opens: bool) {
    let mut w = edit_window(SIZE);
    hit(&mut w, "shapes.collapse");
    hit(&mut w, "shapes.stripMore");
    hit(&mut w, &format!("shapes.category.{folder}"));
    assert_eq!(engine_open(&mut w).iter().any(|open| open == id), !opens, "{stencil} starts {}", if opens { "closed" } else { "open" });
    let first = list_depth(&w);
    let before = menu_places(&w);
    assert!(before.len() >= 6, "{before:?}");
    hit(&mut w, &format!("shapes.more.{stencil}"));
    assert_eq!(engine_open(&mut w).iter().any(|open| open == id), opens, "the click {} {stencil}", if opens { "opens" } else { "closes" });
    assert!(drawn(&w, &format!("shapes.submenuOf.{folder}")) && drawn(&w, "shapes.moreMenu.myShapes"), "the menus stay open: {:?}", menu_names(&w));
    let after = menu_places(&w);
    assert_eq!(after, before, "every row keeps its place while the menu stays open");
    // The click is toggled back, and the rows are where they were again.
    hit(&mut w, &format!("shapes.more.{stencil}"));
    assert_eq!(engine_open(&mut w).iter().any(|open| open == id), !opens);
    assert_eq!(menu_places(&w), before, "and again after the second click");
    assert_eq!(w.state().ui_panics(), 0);
    // The menu opened again gives the list the rows of that moment: one row more or fewer than at the first opening.
    close_menus(&mut w);
    hit(&mut w, "shapes.stripMore");
    assert_eq!(list_depth(&w), first, "the same rows, the same list");
    hit(&mut w, &format!("shapes.category.{folder}"));
    hit(&mut w, &format!("shapes.more.{stencil}"));
    close_menus(&mut w);
    hit(&mut w, "shapes.stripMore");
    let moved = list_depth(&w) - first;
    assert!(if opens { moved > 20.0 } else { moved < -20.0 }, "the list follows its rows when the menu is opened again: {moved} points taller");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_stencil_opened_in_the_minimised_strips_menu_moves_none_of_its_rows() {
    strip_rows_keep_their_places("Flowchart", "BPMN Shapes", "bpmn", true);
}

#[test]
fn a_stencil_closed_in_the_minimised_strips_menu_moves_none_of_its_rows() {
    strip_rows_keep_their_places("General", "Basic Shapes", "basic", false);
}

/// Opens More Shapes from the minimised strip with the category `folder` open: where its list of open stencils begins, and the rows of the menu as they stand.
fn strip_menu_with(w: &mut Window, folder: &str) -> (f32, Vec<(String, Rect)>) {
    hit(w, "shapes.collapse");
    hit(w, "shapes.stripMore");
    hit(w, &format!("shapes.category.{folder}"));
    (rect_of(w, "shapes.stripMenu.Quick Shapes").min.y, menu_places(w))
}

/// Whether the title row of `stencil` in the strip menu's list is inside the list: below its top, `top`, and above the rows that follow the list.
fn row_in_view(w: &Window, stencil: &str, top: f32) -> Result<(), String> {
    let row = rect_of(w, &format!("shapes.stripMenu.{stencil}"));
    let below = rect_of(w, "shapes.moreMenu.myShapes").min.y;
    if row.min.y >= top - 0.5 && row.max.y <= below { Ok(()) } else { Err(format!("{stencil}'s row {row:?} is not between {top} and {below}")) }
}

/// The list of open stencils at the top of the minimised strip's menu keeps its height, so the title row of a stencil that is opened from a submenu is below
/// its edge unless the list scrolls to it: it does, and the rows around the list stay where they are. A close scrolls nothing.
#[test]
fn the_row_of_a_stencil_opened_from_the_minimised_strips_menu_is_scrolled_into_view() {
    let mut w = edit_window(SIZE);
    let (top, before) = strip_menu_with(&mut w, "Flowchart");
    hit(&mut w, "shapes.more.BPMN Shapes");
    assert!(engine_open(&mut w).iter().any(|id| id == "bpmn"), "the click opens BPMN Shapes");
    row_in_view(&w, "BPMN Shapes", top).unwrap();
    assert_eq!(menu_places(&w), before, "the rows and the open submenu keep their places");
    assert_eq!(w.state().ui_panics(), 0);
    // The click that closes it again leaves the list as it was at the first opening.
    hit(&mut w, "shapes.more.BPMN Shapes");
    assert!(!engine_open(&mut w).iter().any(|id| id == "bpmn"));
    assert_eq!(rect_of(&w, "shapes.stripMenu.Quick Shapes").min.y, top, "the list is back at its top");
    assert_eq!(menu_places(&w), before);
    // Opened again, it is scrolled to once more.
    hit(&mut w, "shapes.more.BPMN Shapes");
    row_in_view(&w, "BPMN Shapes", top).unwrap();
    assert_eq!(w.state().ui_panics(), 0);
}

/// A stencil that is opened into the room a closed one left in the list needs no scroll: no title row of the list moves, and the new one is in view.
#[test]
fn a_stencil_opened_into_the_room_a_closed_one_left_scrolls_nothing() {
    let mut w = edit_window(SIZE);
    let (top, _) = strip_menu_with(&mut w, "General");
    hit(&mut w, "shapes.more.Basic Shapes");
    assert!(!engine_open(&mut w).iter().any(|id| id == "basic"), "the click closes Basic Shapes");
    hit(&mut w, "shapes.category.Flowchart");
    let rows = elements_named(&w, "shapes.stripMenu.");
    let before = menu_places(&w);
    assert!(rows.len() >= 5, "{rows:?}");
    hit(&mut w, "shapes.more.BPMN Shapes");
    assert!(engine_open(&mut w).iter().any(|id| id == "bpmn"), "the click opens BPMN Shapes");
    for (name, rect, _) in &rows {
        assert_eq!(rect_of(&w, name), *rect, "{name} stays where it was: nothing scrolled");
    }
    row_in_view(&w, "BPMN Shapes", top).unwrap();
    assert_eq!(menu_places(&w), before, "the rows and the open submenu keep their places");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of the minimised strip's More Shapes menu with a submenu open, before a stencil is opened from it, while the menu stays open after the click and after the second click closes
/// the stencil again, for an open and a closed stencil, at a wide and a narrow window, written to the folder `STRIPMENU_SHOTS` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the strip's menu to STRIPMENU_SHOTS, for a person to look at"]
fn a_look_at_the_minimised_strips_menu() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("STRIPMENU_SHOTS").expect("STRIPMENU_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for (tag, size) in [("wide", [1280.0_f32, 900.0]), ("narrow", [640.0, 520.0])] {
        for (folder, stencil) in [("Flowchart", "BPMN Shapes"), ("General", "Basic Shapes")] {
            let textures = Textures::default();
            let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
                .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
            let mut w = crate::support::fast_window_with(app, size, textures.clone());
            w.rest();
            run_command(&mut w, "view.zoom", json!({"percent": 100}));
            hit(&mut w, "shapes.collapse");
            hit(&mut w, "shapes.stripMore");
            hit(&mut w, &format!("shapes.category.{folder}"));
            let name = stencil.replace(' ', "-");
            save_png(&dir.join(format!("{tag}-{name}-1-menu-opened.png")), paint(&w, &textures));
            hit(&mut w, &format!("shapes.more.{stencil}"));
            save_png(&dir.join(format!("{tag}-{name}-2-after-the-click.png")), paint(&w, &textures));
            hit(&mut w, &format!("shapes.more.{stencil}"));
            save_png(&dir.join(format!("{tag}-{name}-3-after-the-second-click.png")), paint(&w, &textures));
            close_menus(&mut w);
            hit(&mut w, "shapes.stripMore");
            save_png(&dir.join(format!("{tag}-{name}-4-menu-opened-again.png")), paint(&w, &textures));
            assert_eq!(w.state().ui_panics(), 0);
        }
    }
}

/// A catalogue of several hundred stencils is offered whole, a path that is too deep stops at the depth limit with the stencil still reachable, and a folder that has no name ends its path.
#[test]
fn many_stencils_and_hostile_paths_are_bounded_and_still_reachable() {
    let many: Vec<Value> = (0..300).map(|i| closed(&format!("t-{i}"), &format!("Many {i:03}"), &[folder("many", "Many")])).collect();
    let deep: Vec<Value> = (0..50).map(|i| folder(&format!("d{i}"), &format!("Depth {i}"))).collect();
    let mut available = many;
    available.push(closed("t-deep", "Deep Stencil", &deep));
    available.push(closed("t-blankname", "Half Named", &[folder("named", "Named"), folder("", "")]));
    let mut w = window_with(json!({"stencils": [], "available": available}));
    hit(&mut w, "shapes.more");
    assert_eq!(names(&w, "shapes.category."), ["Depth 0", "Many", "Named"]);
    hit(&mut w, "shapes.category.Many");
    assert_eq!(names(&w, "shapes.more.").iter().filter(|n| n.starts_with("Many ")).count(), 300, "every one of the many is in the menu");
    close_menus(&mut w);
    open_folder(&mut w, &["Depth 0", "Depth 1", "Depth 2", "Depth 3"]);
    assert!(drawn(&w, "shapes.more.Deep Stencil"), "the path stops at four folders: {:?}", menu_names(&w));
    assert!(!drawn(&w, "shapes.category.Depth 4"));
    close_menus(&mut w);
    open_folder(&mut w, &["Named"]);
    assert!(drawn(&w, "shapes.more.Half Named"), "a folder with no name is no folder: {:?}", menu_names(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Opening More Shapes and its folders over thousands of masters reads the stencils the window already has: no master is looked up, listed or made, and no descriptor is read. A closed
/// family chosen three folders deep is opened once, and its list is read as before.
#[test]
fn opening_the_menus_over_thousands_of_masters_looks_none_up() {
    let _installed = synthetic::install();
    let mut w = edit_window(SIZE);
    work::reset();
    open_folder(&mut w, &["Business", "Charts and Graphs"]);
    let opened_menus = work::counts();
    println!("COUNTS menu open Business > Charts and Graphs: {opened_menus:?}");
    assert_eq!(opened_menus, work::Counts::default(), "a menu reads no descriptor: {opened_menus:?}");
    assert!(drawn(&w, "shapes.more.Synthetic Family 07"), "{:?}", menu_names(&w));
    hit(&mut w, "shapes.category.Test Folder");
    assert!(drawn(&w, "shapes.more.Synthetic Family 12"));
    let deep = work::counts();
    println!("COUNTS menu open depth three: {deep:?}");
    assert_eq!(deep, work::Counts::default(), "{deep:?}");
    close_menus(&mut w);
    open_folder(&mut w, &["Maps and Floor Plans", "Building Plan"]);
    assert!(drawn(&w, "shapes.more.Synthetic Family 17"));
    assert_eq!(work::counts(), work::Counts::default());
    // The Building Plan holds the shipped stencils before the family: the wheel brings its row into view.
    for _ in 0..80 {
        let row = w.state().element("shapes.more.Synthetic Family 17").unwrap().rect;
        // The list shows what its scroll area holds in view, which may end above the window's edge.
        let list = w.state().element("shapes.submenuOf.Building Plan").map_or_else(|| w.ctx.content_rect(), |e| e.rect);
        if list.contains_rect(row) {
            break;
        }
        // The wheel over the list itself: its first rows scroll out of view as it turns (the Building Plan holds more stencils and B12).
        move_to(&mut w, list.center());
        w.input_mut().events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -400.0),
            phase: egui::TouchPhase::Move,
            modifiers: Modifiers::NONE,
            source: egui::MouseWheelSource::Unknown,
        });
        w.step();
    }
    assert_eq!(work::counts(), work::Counts::default());
    // Choosing it opens that one family, and the window lists the open stencils once more.
    work::reset();
    // (Not `hit`: the wheel left the pointer over a row whose tooltip is on its way, which asks for frames until it shows.)
    let row = at(&w, "shapes.more.Synthetic Family 17");
    click(&mut w, row);
    for _ in 0..20 {
        w.step();
    }
    let chosen = work::counts();
    println!("COUNTS choose a closed family: {chosen:?}");
    assert_eq!(shown_stencil(&w), "syn-17");
    assert_eq!(engine_open(&mut w).iter().filter(|id| *id == "syn-17").count(), 1);
    assert!(chosen.geometry <= 60 && chosen.masters <= 60, "only the tiles in view are made: {chosen:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A stencil in a second folder (`also_paths`): it is a row of each of its folders, the same stencil by either, opened once.
#[test]
fn a_stencil_with_a_second_path_is_a_row_of_both_folders_and_opens_once() {
    let business = folder("business", "Business");
    let process = folder("business-process", "Business Process");
    let flowchart = folder("flowchart", "Flowchart");
    let list = json!({"stencils": [], "available": [
        {"id": "t-arrows", "name": "Test Arrows", "category": "Flowchart", "category_path": [flowchart.clone()],
            "also_paths": [[business.clone(), process.clone()], [flowchart.clone()]], "masters_total": 3}
    ]});
    let mut w = window_with(list);
    open_folder(&mut w, &["Flowchart"]);
    let rows: Vec<String> = names(&w, "shapes.more.").into_iter().filter(|n| n != "open").collect();
    assert_eq!(rows, ["Test Arrows"], "once in a folder, though its paths name that folder twice");
    close_menus(&mut w);
    open_folder(&mut w, &["Business", "Business Process"]);
    assert!(drawn(&w, "shapes.more.Test Arrows"), "{:?}", menu_names(&w));
    hit(&mut w, "shapes.more.Test Arrows");
    assert!(w.state().notice().is_some_and(|n| n.contains("t-arrows")), "{:?}", w.state().notice());
    assert_eq!(w.state().ui_panics(), 0);
}

/// Arrow Shapes stands under Flowchart and under Business > Business Process: either path shows the one open stencil.
#[test]
fn arrow_shapes_opens_from_flowchart_and_from_business_process_as_one_stencil() {
    let mut w = edit_window(SIZE);
    open_folder(&mut w, &["Flowchart"]);
    assert!(drawn(&w, "shapes.open.Arrow Shapes"));
    // Checked, it closes from either path, and the other path shows it closed.
    hit(&mut w, "shapes.more.Arrow Shapes");
    assert!(!engine_open(&mut w).iter().any(|id| id == "arrows"));
    close_menus(&mut w);
    open_folder(&mut w, &["Business", "Business Process"]);
    assert!(!drawn(&w, "shapes.open.Arrow Shapes"), "{:?}", menu_names(&w));
    hit(&mut w, "shapes.more.Arrow Shapes");
    assert_eq!(shown_stencil(&w), "arrows");
    close_menus(&mut w);
    open_folder(&mut w, &["Flowchart"]);
    assert!(drawn(&w, "shapes.open.Arrow Shapes"), "one stencil, checked in both folders");
    close_menus(&mut w);
    assert_eq!(engine_open(&mut w).iter().filter(|id| *id == "arrows").count(), 1);
    assert_eq!(titles(&mut w).iter().filter(|n| *n == "Arrow Shapes").count(), 1);
    open_folder(&mut w, &["General"]);
    assert!(!drawn(&w, "shapes.more.Arrow Shapes"), "it is no longer under General");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A tile of a stencil that lists another's master with something that differs is dropped from that stencil, and a tile of an id past 64 bytes drops the master of that id.
#[test]
fn a_tile_of_a_member_drops_with_its_stencil_and_a_long_id_is_not_cut() {
    let _installed = synthetic::registry::install();
    let mut w = edit_window(SIZE);
    run_command(&mut w, "stencil.open", json!({"id": synthetic::registry::TWO}));
    run_command(&mut w, "window.stencil", json!({"stencil": synthetic::registry::TWO}));
    w.step();
    drag_tile_to(&mut w, "Registry Line", 4.0, 4.0);
    let line = *shape_ids(&w).last().expect("a shape was dropped");
    let doc = w.state().session().document().expect("a drawing");
    let page = doc.pages.get(0).expect("a page");
    let shape = page.shapes.iter().find(|s| s.id == line).expect("the line");
    let lock = shape.sheet.cell("LockHeight").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned());
    assert_eq!(lock.as_deref(), Some("1"), "the membership's cell is the instance's own");
    run_command(&mut w, "stencil.open", json!({"id": synthetic::registry::ONE}));
    run_command(&mut w, "window.stencil", json!({"stencil": synthetic::registry::ONE}));
    w.step();
    drag_tile_to(&mut w, "Registry Long 128", 6.0, 4.0);
    assert_eq!(shape_ids(&w).len(), 2, "{:?}", w.state().notice());
    assert_eq!(w.state().notice(), None);
    // A former title of a stencil shows it.
    run_command(&mut w, "window.stencil", json!({"stencil": synthetic::registry::TWO}));
    run_command(&mut w, "window.stencil", json!({"stencil": synthetic::registry::FORMER_TITLE}));
    assert_eq!(shown_stencil(&w), synthetic::registry::ONE);
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of More Shapes before and after a stencil's row is chosen, and of a folder's mark, in each theme, written to the folder `MORE_SHAPES_DUMP` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of More Shapes to MORE_SHAPES_DUMP, for a person to look at"]
fn a_look_at_more_shapes() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("MORE_SHAPES_DUMP").expect("MORE_SHAPES_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let mut session = diacraft_engine::Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let app = DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size(SIZE)
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        open_folder(&mut w, &["Flowchart"]);
        save_png(&dir.join(format!("{theme}-1-flowchart.png")), paint(&w, &textures));
        hit(&mut w, &format!("shapes.more.{WORKFLOW}"));
        save_png(&dir.join(format!("{theme}-2-after-a-click.png")), paint(&w, &textures));
        close_menus(&mut w);
        open_folder(&mut w, &["Business", "Business Process"]);
        save_png(&dir.join(format!("{theme}-3-business-process.png")), paint(&w, &textures));
        close_menus(&mut w);
    }
}
