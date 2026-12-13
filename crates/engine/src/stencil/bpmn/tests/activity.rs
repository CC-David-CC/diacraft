//! The Activity Type items convert the activity (vectors): a Task set to Collapsed Sub-Process draws, offers and holds what a Sub-Process does,
//! and a Sub-Process or a Call Activity set to Task what a Task does.

use super::*;

/// A shape's own menu items while it is a task, and while it is a collapsed sub-process. DiaCraft lists a menu in the order of its rows, so Activity Type comes before Call and before
/// Boundary.
const TASK_MENU: [&str; 5] = ["Loop", "Task Type", "Compensation", "Activity Type", "Call"];
const SUB_PROCESS_MENU: [&str; 5] = ["Loop", "Ad-Hoc", "Compensation", "Activity Type", "Boundary"];

/// The words of `BpmnTaskType` that draw a marker.
const MARKED_TYPES: [&str; 8] = ["Service", "Receive", "Send", "User", "Script", "Manual", "Instantiating Receive", "Business Rule"];

fn choose(s: &mut Session, id: u32, row: &str) -> Value {
    run(s, "shape.run_action", json!({ "id": id, "row": row }))
}

/// The value of a cell of a shape, named as a formula names it (`Prop.BpmnIsCollapsed`, `Actions.BoundaryCall.FlyoutChild`).
fn cell(s: &mut Session, id: u32, name: &str) -> Value {
    let page = first_page(s);
    run(s, "sheet.cell", json!({ "page": page, "id": id, "cell": name }))["value"].clone()
}

fn truth(s: &mut Session, id: u32, name: &str) -> bool {
    let value = cell(s, id, name);
    value.as_bool().unwrap_or_else(|| value.as_f64().is_some_and(|n| n != 0.0))
}

fn word(s: &mut Session, id: u32, row: &str) -> String {
    cell(s, id, &format!("Prop.{row}")).as_str().unwrap_or_default().to_owned()
}

fn item(s: &Session, id: u32, row: &str) -> draw::actions::Item {
    draw::actions::item(s.document().unwrap(), first_page(s), id, row).unwrap()
}

/// The shape's menu: its own items, each with the labels of the rows in its flyout (a row whose `FlyoutChild` is true goes under the item before it).
fn menu(s: &mut Session, id: u32) -> Vec<(String, Vec<String>)> {
    let items = draw::actions::menu(s.document().unwrap(), first_page(s), id).unwrap();
    let mut tree: Vec<(String, Vec<String>)> = Vec::new();
    for found in items {
        if truth(s, id, &format!("Actions.{}.FlyoutChild", found.row)) {
            tree.last_mut().expect("a row of a flyout follows an item").1.push(found.label);
        } else {
            tree.push((found.label, Vec::new()));
        }
    }
    tree
}

fn own_items(tree: &[(String, Vec<String>)]) -> Vec<&str> {
    tree.iter().map(|(label, _)| label.as_str()).collect()
}

fn flyout<'a>(tree: &'a [(String, Vec<String>)], of: &str) -> Vec<&'a str> {
    let (_, rows) = tree.iter().find(|(label, _)| label == of).unwrap_or_else(|| panic!("no item {of}: {tree:?}"));
    rows.iter().map(String::as_str).collect()
}

/// The picture of a freshly dropped `master` with these Shape Data rows set.
fn dropped(master: &str, rows: &[(&str, &str)]) -> Rendered {
    let (mut s, shape) = one(master);
    for (row, value) in rows {
        set_data(&mut s, shape, row, json!(value));
    }
    picture(&s)
}

/// The shape: a Task, Task Type > Service, Activity Type > Collapsed Sub-Process.
fn converted_task() -> (Session, u32) {
    let (mut s, shape) = one("bpmn.task");
    choose(&mut s, shape, "Service");
    choose(&mut s, shape, "CollapsedSubProcess");
    (s, shape)
}

/// Where the middle of the member `name` of a Task stands, in inches from the Task's left edge.
fn place(s: &Session, shape: u32, name: &str) -> f64 {
    member_number(s.document().unwrap(), first_page(s), shape, member_index("bpmn.task", name), "PinX").unwrap()
}

// ----: a task made a collapsed sub-process ------------------------------------------------------------------------------------------

#[test]
fn a_task_with_a_task_type_set_to_collapsed_sub_process_draws_the_plus_box_and_no_task_type_marker() {
    let (mut s, shape) = converted_task();
    assert_eq!(difference(&dropped("bpmn.sub-process", &[]), &picture(&s)), None, "it draws what a dropped Sub-Process does: the plus, and no gear");
    assert_eq!(word(&mut s, shape, "BpmnActivityType"), "Sub-Process");
    assert_eq!(word(&mut s, shape, "BpmnTaskType"), "Service", "the task type is kept");
}

/// A collapsed sub-process draws no task-type marker whatever the row holds, and a word that is neither kind draws no marker of either.
#[test]
fn only_a_task_draws_a_task_type_marker() {
    let plain_sub = dropped("bpmn.sub-process", &[]);
    let bare_task = dropped("bpmn.task", &[]);
    for kind in MARKED_TYPES {
        let sub = dropped("bpmn.task", &[("BpmnTaskType", kind), ("BpmnActivityType", "Sub-Process")]);
        assert_eq!(difference(&plain_sub, &sub), None, "{kind}: a collapsed sub-process");
        let (mut s, shape) = one("bpmn.task");
        set_data(&mut s, shape, "BpmnTaskType", json!(kind));
        run(&mut s, "sheet.set_cell", json!({ "id": shape, "cell": "Prop.BpmnActivityType", "formula": "\"Orbit\"" }));
        assert_eq!(difference(&bare_task, &picture(&s)), None, "{kind}: a word that is no activity type");
    }
}

/// The loop stands left of the plus, 0.2 inch apart, and the pair is centred.
#[test]
fn the_loop_of_a_converted_task_stands_left_of_the_plus_box() {
    let (mut s, shape) = converted_task();
    choose(&mut s, shape, "StandardLoop");
    let (loop_x, plus_x) = (place(&s, shape, "Loop"), place(&s, shape, "Collapsed"));
    assert!((loop_x - 0.4).abs() < 1e-6 && (plus_x - 0.6).abs() < 1e-6, "0.1 inch to each side of the middle: {loop_x}, {plus_x}");
}

#[test]
fn a_converted_task_offers_the_items_of_a_sub_process() {
    let (mut s, shape) = converted_task();
    let tree = menu(&mut s, shape);
    assert_eq!(own_items(&tree), SUB_PROCESS_MENU);
    assert_eq!(flyout(&tree, "Boundary"), ["Default", "Event", "Call"]);
    assert_eq!(flyout(&tree, "Compensation"), ["Transaction"]);
    assert!(!item(&s, shape, "BoundaryCall").begins_group, "Call is in Boundary's flyout and starts no group");
}

/// Both rows, in one undo step.
#[test]
fn the_activity_type_items_write_whether_the_activity_is_collapsed_in_one_undo_step() {
    let (mut s, shape) = converted_task();
    assert!(truth(&mut s, shape, "Prop.BpmnIsCollapsed"), "the Collapsed Sub-Process item says collapsed");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(word(&mut s, shape, "BpmnActivityType"), "Task");
    assert!(!truth(&mut s, shape, "Prop.BpmnIsCollapsed"), "the one step undone takes both rows back");
    choose(&mut s, shape, "CollapsedSubProcess");
    choose(&mut s, shape, "Task");
    assert_eq!(word(&mut s, shape, "BpmnActivityType"), "Task");
    assert!(!truth(&mut s, shape, "Prop.BpmnIsCollapsed"), "the Task item says not collapsed");
    assert_eq!(word(&mut s, shape, "BpmnTaskType"), "Service", "neither item writes the task type");
}

#[test]
fn a_converted_task_set_back_to_task_shows_its_task_type_marker_and_its_own_items_again() {
    let (mut s, shape) = converted_task();
    choose(&mut s, shape, "Task");
    assert_eq!(difference(&dropped("bpmn.task", &[("BpmnTaskType", "Service")]), &picture(&s)), None, "the gear is back and the plus gone");
    assert_eq!(own_items(&menu(&mut s, shape)), TASK_MENU);
}

/// The ad hoc tilde joins the bottom row (loop, tilde, compensation, plus) and the Event boundary is dotted.
#[test]
fn a_converted_task_takes_the_ad_hoc_marker_and_the_event_border() {
    let (mut s, shape) = converted_task();
    let before = picture(&s);
    choose(&mut s, shape, "AdHoc");
    let tilde = difference(&before, &picture(&s)).expect("the ad hoc tilde shows");
    assert!(within(tilde, at::bottom_row(), 0.02), "in the bottom row: {tilde:?}");
    assert_eq!(runs_along(&picture(&s), 0.375, (-0.35, 0.35)), 1, "the border is still solid");
    choose(&mut s, shape, "BoundaryEvent");
    let runs = runs_along(&picture(&s), 0.375, (-0.35, 0.35));
    assert!(runs >= 7, "the border is dotted: {runs} runs");
    choose(&mut s, shape, "StandardLoop");
    choose(&mut s, shape, "Compensation");
    let row = ["Loop", "Ad hoc", "Compensation", "Collapsed"].map(|name| place(&s, shape, name));
    for (at, (x, want)) in row.iter().zip([0.2, 0.4, 0.6, 0.8]).enumerate() {
        assert!((x - want).abs() < 1e-6, "marker {at} of {row:?} stands at {want}");
    }
}

// ----: a sub-process or a call activity made a task ---------------------------------------------------------------------------------

/// And, for the Call Activity: no plus, a Task's items, and the border it had.
#[test]
fn a_sub_process_or_a_call_activity_set_to_task_draws_offers_and_holds_what_a_task_does() {
    for (master, boundary) in [("bpmn.sub-process", "Default"), ("bpmn.call-activity", "Call")] {
        let (mut s, shape) = one(master);
        choose(&mut s, shape, "Task");
        assert_eq!(difference(&dropped("bpmn.task", &[("BpmnBoundaryType", boundary)]), &picture(&s)), None, "{master}: it draws as a Task");
        assert_eq!(word(&mut s, shape, "BpmnBoundaryType"), boundary, "{master}: the border is kept");
        let tree = menu(&mut s, shape);
        assert_eq!(own_items(&tree), TASK_MENU, "{master}");
        assert_eq!(flyout(&tree, "Compensation"), Vec::<&str>::new(), "{master}: no Transaction");
        assert!(item(&s, shape, "BoundaryCall").begins_group, "{master}: Call is an item of its own, in a group of its own");
        assert!(!truth(&mut s, shape, "Prop.BpmnIsCollapsed"), "{master}");
    }
    let (mut call, shape) = one("bpmn.call-activity");
    let thick = thickness_at(&picture(&call), (0.0, 0.375));
    choose(&mut call, shape, "Task");
    assert_eq!(thickness_at(&picture(&call), (0.0, 0.375)), thick, "the thick border stays");
    assert!(thick > thickness_at(&dropped("bpmn.task", &[]), (0.0, 0.375)), "and it is the thick one");
}

#[test]
fn a_sub_process_set_to_task_takes_a_task_type_and_draws_its_marker() {
    let (mut s, shape) = one("bpmn.sub-process");
    choose(&mut s, shape, "Task");
    let bare = picture(&s);
    choose(&mut s, shape, "Service");
    let gear = difference(&bare, &picture(&s)).expect("the gear shows");
    assert!(within(gear, at::task_type(), 0.02), "at the upper left: {gear:?}");
    assert_eq!(difference(&dropped("bpmn.task", &[("BpmnTaskType", "Service")]), &picture(&s)), None, "as on a Task");
}

#[test]
fn a_sub_process_draws_no_task_type_marker_while_it_is_a_sub_process() {
    for master in ["bpmn.sub-process", "bpmn.call-activity"] {
        let (mut s, shape) = one(master);
        let before = picture(&s);
        set_data(&mut s, shape, "BpmnTaskType", json!("Service"));
        assert_eq!(difference(&before, &picture(&s)), None, "{master}");
    }
}

// ---- the menu follows the row ------------------------------------------------------------------------------------------------------------

/// The ticks and the items follow `BpmnActivityType` however it is set, by a menu item or in the Shape Data.
#[test]
fn the_menu_of_an_activity_follows_its_activity_type_row() {
    let (mut s, shape) = one("bpmn.task");
    let ticks = |s: &Session| (item(s, shape, "Task").checked, item(s, shape, "CollapsedSubProcess").checked);
    assert_eq!(ticks(&s), (true, false));
    choose(&mut s, shape, "CollapsedSubProcess");
    assert_eq!(ticks(&s), (false, true));
    set_data(&mut s, shape, "BpmnActivityType", json!("Task"));
    assert_eq!(ticks(&s), (true, false));
    assert_eq!(own_items(&menu(&mut s, shape)), TASK_MENU);
    set_data(&mut s, shape, "BpmnActivityType", json!("Sub-Process"));
    assert_eq!(ticks(&s), (false, true));
    assert_eq!(own_items(&menu(&mut s, shape)), SUB_PROCESS_MENU);
}

#[test]
fn choosing_the_kind_an_activity_already_is_changes_nothing() {
    for (master, row) in [("bpmn.task", "Task"), ("bpmn.sub-process", "CollapsedSubProcess"), ("bpmn.call-activity", "CollapsedSubProcess")] {
        let (mut s, shape) = one(master);
        assert_eq!(choose(&mut s, shape, row)["changed"], false, "{master}");
    }
}

/// The menu's `Invisible`, `FlyoutChild` and `BeginGroup` are formulas of the row, so a saved file keeps them and the menu still converts after it is opened again.
#[test]
fn a_converted_task_keeps_its_menu_through_a_save_and_can_be_converted_back() {
    let dir = crate::stencil::flowchart_tests::Dir::new();
    for name in ["converted.diacraft", "converted.vsdx", "converted.odg"] {
        let (mut s, _) = converted_task();
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = Session::new();
        run(&mut again, "file.open", json!({ "path": path }));
        let shape = again.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
        let tree = menu(&mut again, shape);
        assert_eq!(own_items(&tree), SUB_PROCESS_MENU, "{name}");
        assert_eq!(flyout(&tree, "Boundary"), ["Default", "Event", "Call"], "{name}");
        choose(&mut again, shape, "Task");
        assert_eq!(own_items(&menu(&mut again, shape)), TASK_MENU, "{name}");
        assert!(item(&again, shape, "BoundaryCall").begins_group, "{name}");
        assert!(!truth(&mut again, shape, "Prop.BpmnIsCollapsed"), "{name}");
    }
}
