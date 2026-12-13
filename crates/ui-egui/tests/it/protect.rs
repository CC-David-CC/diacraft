//! In the window (owner ruling, 2026-11-30: "DiaCraft honours every Protection lock as the reference does"): a click, a rubber band and Select
//! All pass over a shape with `LockSelect` while the drawing protects shapes; the Delete key, the handles and Flip leave a locked shape, and the status bar tells the engine's
//! words. The window holds no rule of its own: it asks the engine which shapes may be selected, sends the commands and shows the answers.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, Owner, RawAttrs, RawElement, RawNode, RowKey, SheetRef, Value, WriteOrigin};
use diacraft_engine::draw::shape_frame;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Event, Key, Modifiers};
use serde_json::json;

use crate::clipboard_shapes::{Shared, select, send, settle, window as system_window};
use crate::editing::{click_at, drag_with, frame_of, key};
use crate::support::{Rest, Window, fast_window, run_command};

fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn notice(w: &Window) -> String {
    w.state().notice().unwrap_or("").to_owned()
}

fn on_page(w: &Window, id: u32) -> bool {
    w.state().session().document().is_some_and(|d| d.find_shape(Owner::Page(1), id).is_some())
}

/// A session with two rectangles 2 by 1 inches, the first at (3, 5) holding 1 in each of the lock cells `cells` (made as a file holds them), the second at (7, 5) free; and,
/// with `protected`, Protect Document's Shapes box on (`ProtectShapes` 1 in the drawing's settings, as a file holds it). → the session and the two `ID`s.
fn locked_session(cells: &[&str], protected: bool) -> (diacraft_engine::Session, u32, u32) {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let mut drop = |x: f64| {
        let made = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 5.0})).unwrap();
        let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
        s.execute("sheet.set_cell", &json!({"id": id, "page": 1, "cell": "Width", "formula": "2 in"})).unwrap();
        s.execute("sheet.set_cell", &json!({"id": id, "page": 1, "cell": "Height", "formula": "1 in"})).unwrap();
        id
    };
    let (locked, free) = (drop(3.0), drop(7.0));
    let cells: Vec<String> = cells.iter().map(|c| (*c).to_owned()).collect();
    s.edit("test: the lock cells", move |d| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), locked).unwrap());
        for cell in &cells {
            d.write_cell(&sheet, &CellAddr::direct(cell), CellEdit::Value(Value::from_text("1")), WriteOrigin::Drawing).unwrap();
        }
        if protected {
            let child = RawNode::Element(RawElement {
                name: Arc::from("ProtectShapes"),
                attrs: RawAttrs::new(),
                children: vec![RawNode::Text(Arc::from("1"))],
            });
            d.passthrough
                .push(0, RawNode::Element(RawElement { name: Arc::from("DocumentSettings"), attrs: RawAttrs::new(), children: vec![child] }));
        }
        Ok(())
    })
    .unwrap();
    (s, locked, free)
}

/// A session with a list as a file holds one, its own `LockDelete` 1: a rectangle 3 by 3 inches at (4, 5) typed `List`, holding under code 2 three rectangles
/// 2 by 0.6 inches inside it, each naming it under code 5. → the session, the list and its items.
fn locked_list_session() -> (diacraft_engine::Session, u32, Vec<u32>) {
    list_session(true, &[])
}

/// [`locked_list_session`]'s list with its own `LockDelete` only when `own`, and `LockDelete` 1 on the items `locked` (by their place in the list).
fn list_session(own: bool, locked: &[usize]) -> (diacraft_engine::Session, u32, Vec<u32>) {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let mut drop = |y: f64, width: &str, height: &str| {
        let made = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4.0, "y": y})).unwrap();
        let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
        s.execute("sheet.set_cell", &json!({"id": id, "page": 1, "cell": "Width", "formula": width})).unwrap();
        s.execute("sheet.set_cell", &json!({"id": id, "page": 1, "cell": "Height", "formula": height})).unwrap();
        id
    };
    let list = drop(5.0, "3 in", "3 in");
    let items = vec![drop(6.0, "2 in", "0.6 in"), drop(5.0, "2 in", "0.6 in"), drop(4.0, "2 in", "0.6 in")];
    let calls: String = items.iter().map(|i| format!(",Sheet.{i}!SheetRef()")).collect();
    let held = items.clone();
    s.edit("test: a locked list", move |d| {
        let mut put = |id: u32, addr: CellAddr, cell: Cell| {
            let at = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
            d.counted_mut(&at).unwrap().set_cell(&addr, cell).unwrap();
        };
        put(
            list,
            CellAddr::in_row("User", None, RowKey::name("msvStructureType"), "Value"),
            Cell::with_formula("\"List\"", Some(Value::from_text("List"))),
        );
        put(list, CellAddr::direct("Relationships"), Cell::with_formula(&format!("SUM(DEPENDSON(2{calls}))"), Some(Value::from_text("0"))));
        if own {
            put(list, CellAddr::direct("LockDelete"), Cell::constant(Value::from_text("1")));
        }
        for item in &held {
            put(
                *item,
                CellAddr::direct("Relationships"),
                Cell::with_formula(&format!("SUM(DEPENDSON(5,Sheet.{list}!SheetRef()))"), Some(Value::from_text("0"))),
            );
        }
        Ok(())
    })
    .unwrap();
    for at in locked {
        lock_delete(&mut s, items[*at]);
    }
    (s, list, items)
}

/// Gives shape `id` of page 1 a `LockDelete` cell holding 1, made as a file holds it (as `locked_session` does).
pub(crate) fn lock_delete(s: &mut diacraft_engine::Session, id: u32) {
    s.edit("test: a LockDelete cell", move |d| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
        d.write_cell(&sheet, &CellAddr::direct("LockDelete"), CellEdit::Value(Value::from_text("1")), WriteOrigin::Drawing).unwrap();
        Ok(())
    })
    .unwrap();
}

/// A session with a container (from `container.add`) holding two rectangles, the first with `LockDelete` 1 and the second free, or, with `free` false, the first
/// alone. → the session, the container, the locked member and the free one, if there is one.
fn container_with_a_locked_member_session(free: bool) -> (diacraft_engine::Session, u32, u32, Option<u32>) {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let mut drop = |x: f64| {
        let made = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 5.0})).unwrap();
        let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
        s.execute("sheet.set_cell", &json!({"id": id, "page": 1, "cell": "Width", "formula": "2 in"})).unwrap();
        s.execute("sheet.set_cell", &json!({"id": id, "page": 1, "cell": "Height", "formula": "1 in"})).unwrap();
        id
    };
    let locked = drop(3.0);
    let other = free.then(|| drop(7.0));
    let ids: Vec<u32> = std::iter::once(locked).chain(other).collect();
    let made = s.execute("container.add", &json!({"ids": ids, "heading": "Stage"})).unwrap();
    let container = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    lock_delete(&mut s, locked);
    (s, container, locked, other)
}

fn window_of(s: diacraft_engine::Session) -> Window {
    let mut w = fast_window(DiacraftApp::new(s, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w.rest();
    w
}

/// While the drawing protects shapes, a click on a shape with `LockSelect` selects nothing, a rubber band round both shapes takes the free one only, and Select
/// All takes the free one only.
#[test]
fn a_click_a_rubber_band_and_select_all_pass_over_a_shape_locked_against_selection() {
    let (s, locked, free) = locked_session(&["LockSelect"], true);
    let mut w = window_of(s);
    click_at(&mut w, 3.0, 5.0);
    assert!(w.state().selection().is_empty(), "the click selected {:?}", w.state().selection());
    drag_with(&mut w, (0.5, 3.5), (9.5, 6.5), Modifiers::NONE);
    assert_eq!(w.state().selection(), [free], "the rubber band");
    run_command(&mut w, "edit.selectAll", json!({}));
    assert_eq!(w.state().selection(), [free], "Select All");
    assert!(on_page(&w, locked));
    assert_eq!(w.state().ui_panics(), 0);
}

/// The first case: with Protect Document's shapes off, `LockSelect` bars nothing and a click selects the shape.
#[test]
fn a_shape_locked_against_selection_is_selected_while_shapes_are_not_protected() {
    let (s, locked, _) = locked_session(&["LockSelect"], false);
    let mut w = window_of(s);
    click_at(&mut w, 3.0, 5.0);
    assert_eq!(w.state().selection(), [locked]);
}

/// The Delete key on two shapes, one with `LockDelete`, deletes the free one, keeps the locked one, and the status bar says why; on the locked one alone it
/// makes no undo step and says why.
#[test]
fn the_delete_key_keeps_a_shape_locked_against_deletion_and_says_why() {
    let (s, locked, free) = locked_session(&["LockDelete"], false);
    let mut w = window_of(s);
    run_command(&mut w, "edit.select", json!({"ids": [locked]}));
    let before = steps(&w);
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(on_page(&w, locked) && steps(&w) == before, "the locked shape stays, no undo step");
    assert!(notice(&w).contains("is locked against deletion"), "the status bar: {:?}", notice(&w));
    run_command(&mut w, "edit.select", json!({"ids": [locked, free]}));
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(on_page(&w, locked) && !on_page(&w, free), "the free one goes");
    assert!(notice(&w).contains("is locked against deletion, so it was not deleted"), "the status bar: {:?}", notice(&w));
    // Cut of the locked shape (the owner's ruling on Q37): it stays, no undo step, a note in the status bar and no refusal.
    run_command(&mut w, "edit.select", json!({"ids": [locked]}));
    let before = steps(&w);
    run_command(&mut w, "clipboard.cut", json!({}));
    assert!(on_page(&w, locked) && steps(&w) == before, "the locked shape stays, no undo step");
    assert!(notice(&w).contains("is locked against deletion, so it was not removed"), "the status bar: {:?}", notice(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Observed, census: a Delete or a Cut that removes nothing keeps the selection. A shape with `LockDelete` selected alone stays selected after the
/// Delete key and after Cut, with no undo step.
#[test]
fn a_delete_or_cut_that_removes_nothing_keeps_the_shape_selected() {
    let (s, locked, _) = locked_session(&["LockDelete"], false);
    let mut w = window_of(s);
    run_command(&mut w, "edit.select", json!({"ids": [locked]}));
    let before = steps(&w);
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(on_page(&w, locked), "the locked shape stays");
    assert_eq!(w.state().selection(), [locked], "the Delete key keeps it selected");
    assert_eq!(steps(&w), before, "no undo step");
    run_command(&mut w, "clipboard.cut", json!({}));
    assert!(on_page(&w, locked), "the locked shape stays");
    assert_eq!(w.state().selection(), [locked], "Cut keeps it selected");
    assert_eq!(steps(&w), before, "no undo step");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The name a shape is shown by in the status bar's words: its name, else `Sheet.<ID>`.
fn shown(w: &Window, id: u32) -> String {
    let d = w.state().session().document().unwrap();
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    d.shape(&at).unwrap().name.as_deref().filter(|n| !n.is_empty()).map_or_else(|| format!("Sheet.{id}"), str::to_owned)
}

/// The Delete key and Cut, each on `ids` selected: the way a person runs them.
fn press(w: &mut Window, cut: bool) {
    if cut {
        run_command(w, "clipboard.cut", json!({}));
    } else {
        key(w, Key::Delete, Modifiers::NONE);
    }
}

/// Observed, census; owner ruling, 2026-12-03: the Delete key and Cut on a container with a locked member remove the frame and
/// the free member, leave the locked one, leave nothing selected, make one undo step, and the status bar names the locked member and not the frame. This was
/// `a_delete_or_cut_of_a_container_holding_a_locked_member_keeps_it_selected` (census the rule, superseded).
#[test]
fn a_delete_or_cut_of_a_container_holding_a_locked_member_takes_the_frame_and_leaves_the_member() {
    for free in [true, false] {
        let (s, container, locked_member, other) = container_with_a_locked_member_session(free);
        let mut w = window_of(s);
        let (member, frame) = (shown(&w, locked_member), shown(&w, container));
        for (cut, word) in [(false, "deleted"), (true, "removed")] {
            run_command(&mut w, "edit.select", json!({"ids": [container]}));
            let before = steps(&w);
            press(&mut w, cut);
            assert!(!on_page(&w, container) && on_page(&w, locked_member), "cut {cut}: the frame goes, the locked member stays");
            assert!(other.is_none_or(|o| !on_page(&w, o)), "cut {cut}: the free member goes");
            assert!(w.state().selection().is_empty(), "cut {cut}: nothing is selected, got {:?}", w.state().selection());
            assert_eq!(steps(&w), before + 1, "cut {cut}: one undo step");
            let words = notice(&w);
            assert!(words.contains(&format!("{member} is locked against deletion, so it was not {word}")), "cut {cut}: {words:?}");
            assert!(!words.contains(&frame) && !words.contains("holds"), "cut {cut}: {words:?}");
            run_command(&mut w, "edit.undo", json!({}));
            assert!(on_page(&w, container) && on_page(&w, locked_member), "cut {cut}: Undo gives them back");
        }
        // The locked member selected alone: it stays and stays selected, with no undo step.
        for cut in [false, true] {
            run_command(&mut w, "edit.select", json!({"ids": [locked_member]}));
            let before = steps(&w);
            press(&mut w, cut);
            assert!(on_page(&w, container) && on_page(&w, locked_member), "cut {cut}: nothing goes");
            assert_eq!(w.state().selection(), [locked_member], "cut {cut}: it stays selected");
            assert_eq!(steps(&w), before, "cut {cut}: no undo step");
        }
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// The container and its locked member selected together: the container and the free member go, the member stays and stays selected.
#[test]
fn a_delete_of_a_container_and_its_locked_member_keeps_the_member_selected() {
    let (s, container, locked_member, other) = container_with_a_locked_member_session(true);
    let mut w = window_of(s);
    run_command(&mut w, "edit.select", json!({"ids": [container, locked_member]}));
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(!on_page(&w, container) && on_page(&w, locked_member) && other.is_some_and(|o| !on_page(&w, o)));
    assert_eq!(w.state().selection(), [locked_member]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// By Ctrl+X through the system clipboard: the Cut copies first and takes the shapes off when the system clipboard has them; a locked shape that
/// stayed keeps its selection, whether it was selected alone or beside a container that went (the window dropped every shape the cut copied from the selection).
#[test]
fn a_cut_through_the_system_clipboard_keeps_a_locked_shape_that_stayed_selected() {
    let desk = Shared::default();
    let (s, locked, _) = locked_session(&["LockDelete"], false);
    let mut w = system_window(s, 1, &desk, false);
    select(&mut w, &[locked]);
    let before = steps(&w);
    send(&mut w, Event::Cut);
    settle(&mut w);
    assert!(on_page(&w, locked) && steps(&w) == before, "the locked shape stays, no undo step");
    assert_eq!(w.state().selection(), [locked], "it stays selected");
    assert!(notice(&w).contains("is locked against deletion, so it was not removed"), "the status bar: {:?}", notice(&w));

    let (s, container, locked_member, other) = container_with_a_locked_member_session(true);
    let mut w = system_window(s, 1, &desk, false);
    select(&mut w, &[container]);
    send(&mut w, Event::Cut);
    settle(&mut w);
    assert!(!on_page(&w, container) && on_page(&w, locked_member) && other.is_some_and(|o| !on_page(&w, o)), "{:?}", notice(&w));
    assert!(w.state().selection().is_empty(), "nothing is selected: {:?}", w.state().selection());

    let (s, container, locked_member, _) = container_with_a_locked_member_session(true);
    let mut w = system_window(s, 1, &desk, false);
    select(&mut w, &[container, locked_member]);
    send(&mut w, Event::Cut);
    settle(&mut w);
    assert!(!on_page(&w, container) && on_page(&w, locked_member), "{:?}", notice(&w));
    assert_eq!(w.state().selection(), [locked_member], "the locked member stays selected");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Observed, census: a mixed selection loses the shapes a Delete removes and keeps the locked one selected.
#[test]
fn a_mixed_delete_keeps_the_locked_shape_selected() {
    let (s, locked, free) = locked_session(&["LockDelete"], false);
    let mut w = window_of(s);
    run_command(&mut w, "edit.select", json!({"ids": [locked, free]}));
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(on_page(&w, locked) && !on_page(&w, free), "the free shape goes and the locked one stays");
    assert_eq!(w.state().selection(), [locked], "only the shape that went leaves the selection");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The list case: the Delete key on a list with its own `LockDelete` keeps the list, deletes its three items in one undo step, and the status bar
/// names the list; Undo brings the items back, and Cut does the same.
#[test]
fn the_delete_key_on_a_locked_list_keeps_it_and_deletes_its_items() {
    let (s, list, items) = locked_list_session();
    let mut w = window_of(s);
    run_command(&mut w, "edit.select", json!({"ids": [list]}));
    let before = steps(&w);
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(on_page(&w, list), "the list stays");
    assert!(items.iter().all(|i| !on_page(&w, *i)), "its items go");
    assert_eq!(steps(&w), before + 1, "one undo step");
    assert!(notice(&w).contains("is locked against deletion, so it was not deleted"), "the status bar: {:?}", notice(&w));
    run_command(&mut w, "edit.undo", json!({}));
    assert!(items.iter().all(|i| on_page(&w, *i)), "Undo brings the items back");
    run_command(&mut w, "edit.select", json!({"ids": [list]}));
    run_command(&mut w, "clipboard.cut", json!({}));
    assert!(on_page(&w, list) && items.iter().all(|i| !on_page(&w, *i)), "Cut keeps the list and takes its items");
    assert!(notice(&w).contains("is locked against deletion, so it was not removed"), "the status bar: {:?}", notice(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

/// observed, census and V23 (census, Home > Cut is the same command as Ctrl+X): the Delete key and Cut on a list with a locked item remove the
/// free items, keep the list selected, make one undo step, and the status bar names the list and the item; by the system clipboard the list stays selected too.
#[test]
fn a_delete_or_cut_of_a_list_with_a_locked_item_keeps_the_list_selected_and_says_why() {
    let (s, list, items) = list_session(false, &[1]);
    let mut w = window_of(s);
    let (name_l, name_b) = (shown(&w, list), shown(&w, items[1]));
    for (cut, word) in [(false, "deleted"), (true, "removed")] {
        run_command(&mut w, "edit.select", json!({"ids": [list]}));
        let before = steps(&w);
        press(&mut w, cut);
        assert!(on_page(&w, list) && on_page(&w, items[1]), "cut {cut}: the list and the locked item stay");
        assert!(!on_page(&w, items[0]) && !on_page(&w, items[2]), "cut {cut}: the free items go");
        assert_eq!(w.state().selection(), [list], "cut {cut}: the list stays selected");
        assert_eq!(steps(&w), before + 1, "cut {cut}: one undo step");
        let words = notice(&w);
        assert!(words.contains(&format!("{name_l} (holds {name_b}, which is locked against deletion)")), "cut {cut}: {words:?}");
        assert!(
            words.contains(&format!("{name_b} (is locked against deletion)")) && words.contains(&format!("were not {word}")),
            "cut {cut}: {words:?}"
        );
        run_command(&mut w, "edit.undo", json!({}));
        assert!(items.iter().all(|i| on_page(&w, *i)), "cut {cut}: Undo gives them back");
    }
    assert_eq!(w.state().ui_panics(), 0);

    let desk = Shared::default();
    let (s, list, items) = list_session(false, &[1]);
    let mut w = system_window(s, 1, &desk, false);
    select(&mut w, &[list]);
    send(&mut w, Event::Cut);
    settle(&mut w);
    assert!(on_page(&w, list) && on_page(&w, items[1]) && !on_page(&w, items[0]) && !on_page(&w, items[2]), "{:?}", notice(&w));
    assert_eq!(w.state().selection(), [list], "the list stays selected");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A session with a Cross-Functional Flowchart of two lanes and two phases. → the session, the frame, the list of lanes and the two lanes.
fn flowchart_session() -> (diacraft_engine::Session, u32, u32, Vec<u32>) {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let made =
        s.execute("swimlane.create", &json!({"page": 1, "x": 1.0, "y": 7.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 2})).unwrap();
    let id = |v: &serde_json::Value| u32::try_from(v.as_u64().unwrap()).unwrap();
    let lanes: Vec<u32> = made["lanes"].as_array().unwrap().iter().map(id).collect();
    let (frame, list) = (id(&made["frame"]), id(&made["lane_list"]));
    (s, frame, list, lanes)
}

/// [`flowchart_session`]'s flowchart with `LockDelete` 1 on the second lane.
fn flowchart_with_a_locked_lane_session() -> (diacraft_engine::Session, u32, u32, Vec<u32>) {
    let (mut s, frame, list, lanes) = flowchart_session();
    lock_delete(&mut s, lanes[1]);
    (s, frame, list, lanes)
}

/// Observed, census; owner ruling, 2026-12-03: the Delete key and Cut on a flowchart's frame with one locked lane remove the frame, its list and its
/// free lane, leave the locked one, leave nothing selected, make one undo step, and the status bar names the lane and neither the frame nor the list. Ctrl+X through the system
/// clipboard does the same.
#[test]
fn a_delete_or_cut_of_a_flowchart_frame_with_a_locked_lane_takes_the_frame_and_leaves_the_lane() {
    let (s, frame, list, lanes) = flowchart_with_a_locked_lane_session();
    let (a, b) = (lanes[0], lanes[1]);
    let mut w = window_of(s);
    let (name_b, name_d, name_l) = (shown(&w, b), shown(&w, frame), shown(&w, list));
    for (cut, word) in [(false, "deleted"), (true, "removed")] {
        run_command(&mut w, "edit.select", json!({"ids": [frame]}));
        let before = steps(&w);
        press(&mut w, cut);
        assert!(!on_page(&w, frame) && !on_page(&w, list) && !on_page(&w, a) && on_page(&w, b), "cut {cut}: {:?}", notice(&w));
        assert!(w.state().selection().is_empty(), "cut {cut}: nothing is selected, got {:?}", w.state().selection());
        assert_eq!(steps(&w), before + 1, "cut {cut}: one undo step");
        let words = notice(&w);
        assert!(words.contains(&format!("{name_b} is locked against deletion, so it was not {word}")), "cut {cut}: {words:?}");
        assert!(!words.contains(&format!("{name_d} ")) && !words.contains(&format!("{name_l} ")) && !words.contains("holds"), "cut {cut}: {words:?}");
        run_command(&mut w, "edit.undo", json!({}));
        assert!(on_page(&w, frame) && on_page(&w, list) && on_page(&w, a), "cut {cut}: Undo gives them back");
    }
    assert_eq!(w.state().ui_panics(), 0);

    let desk = Shared::default();
    let (s, frame, list, lanes) = flowchart_with_a_locked_lane_session();
    let mut w = system_window(s, 1, &desk, false);
    select(&mut w, &[frame]);
    send(&mut w, Event::Cut);
    settle(&mut w);
    assert!(!on_page(&w, frame) && !on_page(&w, list) && on_page(&w, lanes[1]), "{:?}", notice(&w));
    assert!(w.state().selection().is_empty(), "nothing is selected: {:?}", w.state().selection());
    assert_eq!(w.state().ui_panics(), 0);
}

/// How many shapes stand on the pages of the window's drawing.
fn shape_count(w: &Window) -> usize {
    w.state().session().document().map_or(0, |d| d.pages.iter().map(|p| p.shapes.len()).sum())
}

/// Observed, census F882; owner ruling, 2026-12-03; the words are ours: a flowchart's frame and its list of lanes selected, and nothing else, with an empty
/// locked lane: the Delete key, Cut and Ctrl+X leave that lane alone on the page with nothing selected, make one undo step, and the status bar names the lane and neither the frame
/// nor the list. Undo gives the flowchart back with the frame and its list selected again (which replaces the vector's "selects nothing" after Undo). Ctrl+X through the system clipboard does the same.
#[test]
fn a_delete_or_cut_of_a_flowchart_frame_and_its_list_selected_leaves_the_locked_lane_and_selects_nothing() {
    let (s, frame, list, lanes) = flowchart_with_a_locked_lane_session();
    let (a, b) = (lanes[0], lanes[1]);
    let mut w = window_of(s);
    let (name_b, name_d, name_l) = (shown(&w, b), shown(&w, frame), shown(&w, list));
    let all = shape_count(&w);
    for (route, word) in [("Delete", "deleted"), ("Cut", "removed"), ("Ctrl+X", "removed")] {
        run_command(&mut w, "edit.select", json!({"ids": [frame, list]}));
        assert_eq!(w.state().selection(), [frame, list], "{route}: the fixture");
        let before = steps(&w);
        match route {
            "Delete" => press(&mut w, false),
            "Cut" => press(&mut w, true),
            _ => {
                send(&mut w, Event::Cut);
                settle(&mut w);
            }
        }
        assert!(on_page(&w, b) && shape_count(&w) == 1, "{route}: {:?}", notice(&w));
        assert!(w.state().selection().is_empty(), "{route}: nothing is selected, got {:?}", w.state().selection());
        assert_eq!(steps(&w), before + 1, "{route}: one undo step");
        let words = notice(&w);
        assert!(words.contains(&format!("{name_b} is locked against deletion, so it was not {word}")), "{route}: {words:?}");
        assert!(!words.contains(&format!("{name_d} ")) && !words.contains(&format!("{name_l} ")) && !words.contains("holds"), "{route}: {words:?}");
        run_command(&mut w, "edit.undo", json!({}));
        assert!(shape_count(&w) == all && on_page(&w, frame) && on_page(&w, list) && on_page(&w, a), "{route}: Undo gives them back");
        assert_eq!(w.state().selection(), [frame, list], "{route}: after Undo");
    }
    assert_eq!(w.state().ui_panics(), 0);

    let desk = Shared::default();
    let (s, frame, list, lanes) = flowchart_with_a_locked_lane_session();
    let mut w = system_window(s, 1, &desk, false);
    let name_b = shown(&w, lanes[1]);
    select(&mut w, &[frame, list]);
    let before = steps(&w);
    send(&mut w, Event::Cut);
    settle(&mut w);
    assert!(on_page(&w, lanes[1]) && shape_count(&w) == 1, "{:?}", notice(&w));
    assert!(w.state().selection().is_empty(), "nothing is selected: {:?}", w.state().selection());
    assert_eq!(steps(&w), before + 1, "one undo step");
    assert!(notice(&w).contains(&format!("{name_b} is locked against deletion, so it was not removed")), "{:?}", notice(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Observed, census F881: after Select All the Delete key and Cut on a flowchart alone on its page with an empty locked lane leave the lane alone, on the page and
/// selected, make one undo step, and the status bar names the lane and neither the frame nor the list. Ctrl+X through the system clipboard does the same.
#[test]
fn select_all_and_delete_keeps_only_the_locked_lane_of_a_flowchart() {
    let (s, frame, list, lanes) = flowchart_with_a_locked_lane_session();
    let (a, b) = (lanes[0], lanes[1]);
    let mut w = window_of(s);
    let (name_b, name_d, name_l) = (shown(&w, b), shown(&w, frame), shown(&w, list));
    for (cut, word) in [(false, "deleted"), (true, "removed")] {
        run_command(&mut w, "edit.selectAll", json!({}));
        let before = steps(&w);
        press(&mut w, cut);
        assert!(
            on_page(&w, b) && w.state().session().document().is_some_and(|d| d.pages.iter().map(|p| p.shapes.len()).sum::<usize>() == 1),
            "cut {cut}: {:?}",
            notice(&w)
        );
        assert_eq!(w.state().selection(), [b], "cut {cut}: the lane alone is selected");
        assert_eq!(steps(&w), before + 1, "cut {cut}: one undo step");
        let words = notice(&w);
        assert!(words.contains(&format!("{name_b} is locked against deletion, so it was not {word}")), "cut {cut}: {words:?}");
        assert!(!words.contains(&format!("{name_d} ")) && !words.contains(&format!("{name_l} ")) && !words.contains("holds"), "cut {cut}: {words:?}");
        run_command(&mut w, "edit.undo", json!({}));
        assert!(on_page(&w, frame) && on_page(&w, list) && on_page(&w, a), "cut {cut}: Undo gives them back");
    }
    assert_eq!(w.state().ui_panics(), 0);

    let desk = Shared::default();
    let (s, frame, list, lanes) = flowchart_with_a_locked_lane_session();
    let mut w = system_window(s, 1, &desk, false);
    run_command(&mut w, "edit.selectAll", json!({}));
    send(&mut w, Event::Cut);
    settle(&mut w);
    assert!(!on_page(&w, frame) && !on_page(&w, list) && !on_page(&w, lanes[0]) && on_page(&w, lanes[1]), "{:?}", notice(&w));
    assert_eq!(w.state().selection(), [lanes[1]], "the lane alone is selected");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Observed, census: the Delete key and Cut on the list of lanes of a flowchart with no locked lane remove the whole flowchart, leave nothing selected, make
/// one undo step and say nothing. Ctrl+X through the system clipboard does the same.
#[test]
fn a_delete_or_cut_of_a_flowcharts_list_of_lanes_takes_the_whole_flowchart_and_says_nothing() {
    let (s, frame, list, lanes) = flowchart_session();
    let mut w = window_of(s);
    for (cut, word) in [(false, "delete"), (true, "cut")] {
        run_command(&mut w, "edit.select", json!({"ids": [list]}));
        let before = steps(&w);
        press(&mut w, cut);
        assert!(!on_page(&w, frame) && !on_page(&w, list) && lanes.iter().all(|i| !on_page(&w, *i)), "{word}: {:?}", notice(&w));
        assert!(w.state().session().document().is_some_and(|d| d.pages.iter().all(|p| p.shapes.is_empty())), "{word}: nothing is left");
        assert!(w.state().selection().is_empty(), "{word}: nothing is selected, got {:?}", w.state().selection());
        assert_eq!(steps(&w), before + 1, "{word}: one undo step");
        assert!(notice(&w).is_empty(), "{word}: the status bar says nothing: {:?}", notice(&w));
        run_command(&mut w, "edit.undo", json!({}));
        assert!(on_page(&w, frame) && on_page(&w, list) && lanes.iter().all(|i| on_page(&w, *i)), "{word}: Undo gives them back");
    }
    assert_eq!(w.state().ui_panics(), 0);

    let desk = Shared::default();
    let (s, frame, list, _) = flowchart_session();
    let mut w = system_window(s, 1, &desk, false);
    select(&mut w, &[list]);
    send(&mut w, Event::Cut);
    settle(&mut w);
    assert!(!on_page(&w, frame) && !on_page(&w, list), "{:?}", notice(&w));
    assert!(w.state().session().document().is_some_and(|d| d.pages.iter().all(|p| p.shapes.is_empty())), "nothing is left");
    assert!(w.state().selection().is_empty(), "nothing is selected: {:?}", w.state().selection());
    assert_eq!(w.state().ui_panics(), 0);
}

/// [`flowchart_session`]'s flowchart with a rectangle with `LockDelete` 1 in its first lane, which holds it. → the session, the frame, the list of lanes, the lanes and
/// the rectangle.
fn flowchart_with_a_locked_shape_in_a_lane_session() -> (diacraft_engine::Session, u32, u32, Vec<u32>, u32) {
    let (mut s, frame, list, lanes) = flowchart_session();
    let f = shape_frame(s.document().unwrap(), 1, lanes[0]).unwrap();
    let made = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": f.x + f.width * 0.4, "y": f.y + f.height / 2.0})).unwrap();
    let r = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let held = s.execute("container.info", &json!({"ids": [lanes[0]]})).unwrap()["containers"][0]["members"].clone();
    assert!(held.as_array().unwrap().iter().any(|m| m.as_u64() == Some(u64::from(r))), "the fixture: the lane holds the rectangle: {held}");
    lock_delete(&mut s, r);
    (s, frame, list, lanes, r)
}

/// Observed, census, F859: the Delete key and Cut on a flowchart's list of lanes with a locked rectangle in a free lane remove the lanes, leave the
/// frame, the list and the rectangle, keep the list selected, make one undo step, and the status bar names the list and the rectangle. Ctrl+X through the system clipboard does the
/// same.
#[test]
fn a_delete_or_cut_of_a_list_of_lanes_round_a_locked_shape_keeps_the_list_selected_and_says_why() {
    let (s, frame, list, lanes, r) = flowchart_with_a_locked_shape_in_a_lane_session();
    let mut w = window_of(s);
    let (name_l, name_r) = (shown(&w, list), shown(&w, r));
    for (cut, word) in [(false, "deleted"), (true, "removed")] {
        run_command(&mut w, "edit.select", json!({"ids": [list]}));
        let before = steps(&w);
        press(&mut w, cut);
        assert!(lanes.iter().all(|i| !on_page(&w, *i)) && [frame, list, r].iter().all(|i| on_page(&w, *i)), "cut {cut}: {:?}", notice(&w));
        assert_eq!(w.state().selection(), [list], "cut {cut}: the list stays selected");
        assert_eq!(steps(&w), before + 1, "cut {cut}: one undo step");
        let words = format!(
            "2 shapes were not {word}, as their locks say: {name_l} (holds {name_r}, which is locked against deletion), {name_r} (is locked against deletion)"
        );
        assert!(notice(&w).contains(&words), "cut {cut}: {:?}", notice(&w));
        run_command(&mut w, "edit.undo", json!({}));
        assert!(lanes.iter().all(|i| on_page(&w, *i)), "cut {cut}: Undo gives them back");
    }
    assert_eq!(w.state().ui_panics(), 0);

    let desk = Shared::default();
    let (s, frame, list, lanes, r) = flowchart_with_a_locked_shape_in_a_lane_session();
    let mut w = system_window(s, 1, &desk, false);
    select(&mut w, &[list]);
    send(&mut w, Event::Cut);
    settle(&mut w);
    assert!(lanes.iter().all(|i| !on_page(&w, *i)) && [frame, list, r].iter().all(|i| on_page(&w, *i)), "{:?}", notice(&w));
    assert_eq!(w.state().selection(), [list], "the list stays selected");
    assert!(notice(&w).contains("which is locked against deletion"), "{:?}", notice(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Observed, the frame rider of census, F890: the Delete key and Cut on a flowchart's frame with a locked rectangle in a free lane remove everything
/// but the rectangle, leave nothing selected, make one undo step, and the status bar names the rectangle and neither the frame nor the list. Ctrl+X through the system
/// clipboard does the same.
#[test]
fn a_delete_or_cut_of_a_flowchart_frame_round_a_locked_shape_in_a_lane_leaves_the_shape_alone() {
    let (s, frame, list, lanes, r) = flowchart_with_a_locked_shape_in_a_lane_session();
    let mut w = window_of(s);
    let (name_r, name_d, name_l) = (shown(&w, r), shown(&w, frame), shown(&w, list));
    for (cut, word) in [(false, "deleted"), (true, "removed")] {
        run_command(&mut w, "edit.select", json!({"ids": [frame]}));
        let before = steps(&w);
        press(&mut w, cut);
        assert!(
            on_page(&w, r) && w.state().session().document().is_some_and(|d| d.pages.iter().map(|p| p.shapes.len()).sum::<usize>() == 1),
            "cut {cut}: {:?}",
            notice(&w)
        );
        assert!(w.state().selection().is_empty(), "cut {cut}: nothing is selected, got {:?}", w.state().selection());
        assert_eq!(steps(&w), before + 1, "cut {cut}: one undo step");
        let words = notice(&w);
        assert!(words.contains(&format!("{name_r} is locked against deletion, so it was not {word}")), "cut {cut}: {words:?}");
        assert!(!words.contains(&format!("{name_d} ")) && !words.contains(&format!("{name_l} ")) && !words.contains("holds"), "cut {cut}: {words:?}");
        run_command(&mut w, "edit.undo", json!({}));
        assert!(on_page(&w, frame) && on_page(&w, list) && lanes.iter().all(|i| on_page(&w, *i)), "cut {cut}: Undo gives them back");
    }
    assert_eq!(w.state().ui_panics(), 0);

    let desk = Shared::default();
    let (s, frame, list, _, r) = flowchart_with_a_locked_shape_in_a_lane_session();
    let mut w = system_window(s, 1, &desk, false);
    select(&mut w, &[frame]);
    send(&mut w, Event::Cut);
    settle(&mut w);
    assert!(!on_page(&w, frame) && !on_page(&w, list) && on_page(&w, r), "{:?}", notice(&w));
    assert!(w.state().selection().is_empty(), "nothing is selected: {:?}", w.state().selection());
    assert_eq!(w.state().ui_panics(), 0);
}

/// The window's selection, sorted.
fn selected(w: &Window) -> Vec<u32> {
    let mut ids = w.state().selection().to_vec();
    ids.sort_unstable();
    ids
}

/// The first case (observed, census): after Select All the Delete key on a flowchart with a locked rectangle in a free lane removes everything but
/// the rectangle, which stays selected, and the status bar names it. (Until a later change the frame and the list stayed too.)
#[test]
fn select_all_and_delete_leaves_only_a_locked_shape_of_a_free_lane_selected() {
    let (s, frame, list, lanes, r) = flowchart_with_a_locked_shape_in_a_lane_session();
    let mut w = window_of(s);
    let name_r = shown(&w, r);
    run_command(&mut w, "edit.selectAll", json!({}));
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(on_page(&w, r) && [frame, list, lanes[0], lanes[1]].iter().all(|i| !on_page(&w, *i)), "{:?}", notice(&w));
    assert_eq!(selected(&w), [r]);
    assert!(notice(&w).contains(&format!("{name_r} is locked against deletion, so it was not deleted")), "{:?}", notice(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

/// [`flowchart_with_a_locked_shape_in_a_lane_session`]'s flowchart with its second lane locked too: the drawing for cases 2 and 8. → the session, the frame, the
/// list of lanes, the lanes and the rectangle.
fn flowchart_with_a_locked_lane_and_a_locked_shape_in_the_free_one_session() -> (diacraft_engine::Session, u32, u32, Vec<u32>, u32) {
    let (mut s, frame, list, lanes, r) = flowchart_with_a_locked_shape_in_a_lane_session();
    lock_delete(&mut s, lanes[1]);
    (s, frame, list, lanes, r)
}

/// The second case (observed, census, F1208): after Select All the Delete key and Cut on a flowchart with a locked lane and a locked rectangle in
/// the free one leave the two alone, on the page and selected, make one undo step, and the status bar names both and neither the frame nor the list. Ctrl+X through the system
/// clipboard does the same.
#[test]
fn select_all_and_delete_leaves_a_locked_lane_and_a_locked_rectangle_both_selected() {
    let (s, frame, list, lanes, r) = flowchart_with_a_locked_lane_and_a_locked_shape_in_the_free_one_session();
    let b = lanes[1];
    let mut w = window_of(s);
    let (told, others) = ([shown(&w, b), shown(&w, r)], [shown(&w, frame), shown(&w, list)]);
    for (cut, word) in [(false, "deleted"), (true, "removed")] {
        run_command(&mut w, "edit.selectAll", json!({}));
        let before = steps(&w);
        press(&mut w, cut);
        assert!([frame, list, lanes[0]].iter().all(|i| !on_page(&w, *i)) && on_page(&w, b) && on_page(&w, r), "cut {cut}: {:?}", notice(&w));
        assert_eq!(selected(&w), [b.min(r), b.max(r)], "cut {cut}: both are selected");
        assert_eq!(steps(&w), before + 1, "cut {cut}: one undo step");
        let words = notice(&w);
        assert!(words.contains(&format!("not {word}")) && told.iter().all(|name| words.contains(name.as_str())), "cut {cut}: {words:?}");
        assert!(!others.iter().any(|name| words.contains(&format!("{name} "))) && !words.contains("holds"), "cut {cut}: {words:?}");
        run_command(&mut w, "edit.undo", json!({}));
        assert!([frame, list, lanes[0]].iter().all(|i| on_page(&w, *i)), "cut {cut}: Undo gives them back");
    }
    assert_eq!(w.state().ui_panics(), 0);

    let desk = Shared::default();
    let (s, frame, list, lanes, r) = flowchart_with_a_locked_lane_and_a_locked_shape_in_the_free_one_session();
    let mut w = system_window(s, 1, &desk, false);
    run_command(&mut w, "edit.selectAll", json!({}));
    send(&mut w, Event::Cut);
    settle(&mut w);
    assert!([frame, list, lanes[0]].iter().all(|i| !on_page(&w, *i)) && on_page(&w, lanes[1]) && on_page(&w, r), "{:?}", notice(&w));
    assert_eq!(selected(&w), [lanes[1].min(r), lanes[1].max(r)], "both are selected");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The eighth case (observed, census, F1214): the Delete key and Cut on the frame of that flowchart leave the locked lane and the locked rectangle,
/// leave nothing selected, make one undo step, and the status bar names both. Ctrl+X through the system clipboard does the same.
#[test]
fn a_delete_or_cut_of_a_flowchart_frame_with_a_locked_lane_and_a_locked_rectangle_leaves_both_and_selects_nothing() {
    let (s, frame, list, lanes, r) = flowchart_with_a_locked_lane_and_a_locked_shape_in_the_free_one_session();
    let b = lanes[1];
    let mut w = window_of(s);
    let (told, others) = ([shown(&w, b), shown(&w, r)], [shown(&w, frame), shown(&w, list)]);
    for (cut, word) in [(false, "deleted"), (true, "removed")] {
        run_command(&mut w, "edit.select", json!({"ids": [frame]}));
        let before = steps(&w);
        press(&mut w, cut);
        assert!([frame, list, lanes[0]].iter().all(|i| !on_page(&w, *i)) && on_page(&w, b) && on_page(&w, r), "cut {cut}: {:?}", notice(&w));
        assert!(w.state().selection().is_empty(), "cut {cut}: nothing is selected, got {:?}", w.state().selection());
        assert_eq!(steps(&w), before + 1, "cut {cut}: one undo step");
        let words = notice(&w);
        assert!(words.contains(&format!("not {word}")) && told.iter().all(|name| words.contains(name.as_str())), "cut {cut}: {words:?}");
        assert!(!others.iter().any(|name| words.contains(&format!("{name} "))) && !words.contains("holds"), "cut {cut}: {words:?}");
        run_command(&mut w, "edit.undo", json!({}));
        assert!([frame, list, lanes[0]].iter().all(|i| on_page(&w, *i)), "cut {cut}: Undo gives them back");
    }
    assert_eq!(w.state().ui_panics(), 0);

    let desk = Shared::default();
    let (s, frame, list, lanes, r) = flowchart_with_a_locked_lane_and_a_locked_shape_in_the_free_one_session();
    let mut w = system_window(s, 1, &desk, false);
    select(&mut w, &[frame]);
    send(&mut w, Event::Cut);
    settle(&mut w);
    assert!([frame, list, lanes[0]].iter().all(|i| !on_page(&w, *i)) && on_page(&w, lanes[1]) && on_page(&w, r), "{:?}", notice(&w));
    assert!(w.state().selection().is_empty(), "nothing is selected: {:?}", w.state().selection());
    assert_eq!(w.state().ui_panics(), 0);
}

/// [`flowchart_session`]'s flowchart with a free rectangle in its first lane, and a free and a locked rectangle in its second lane, which is locked. → the session, the frame, the
/// list of lanes, the lanes, and the rectangles in the order of that sentence.
fn flowchart_with_a_locked_lane_of_shapes_session() -> (diacraft_engine::Session, u32, u32, Vec<u32>, [u32; 3]) {
    let (mut s, frame, list, lanes) = flowchart_session();
    let mut drop = |lane: u32, across: f64| {
        let f = shape_frame(s.document().unwrap(), 1, lane).unwrap();
        let made =
            s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": f.x + f.width * across, "y": f.y + f.height / 2.0})).unwrap();
        let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
        let held = s.execute("container.info", &json!({"ids": [lane]})).unwrap()["containers"][0]["members"].clone();
        assert!(held.as_array().unwrap().iter().any(|m| m.as_u64() == Some(u64::from(id))), "the fixture: the lane holds the rectangle: {held}");
        id
    };
    let (x, y, k) = (drop(lanes[0], 0.4), drop(lanes[1], 0.4), drop(lanes[1], 0.75));
    lock_delete(&mut s, lanes[1]);
    lock_delete(&mut s, k);
    (s, frame, list, lanes, [x, y, k])
}

/// Observed, census, F880: the Delete key and Cut on a flowchart's frame with a locked lane that holds a free and a locked rectangle remove the frame,
/// its list, the free lane and its rectangle, leave the locked lane with both its rectangles, leave nothing selected, make one undo step, and the status bar names the lane and
/// neither the frame, the list nor a rectangle. Ctrl+X through the system clipboard does the same.
#[test]
fn a_delete_or_cut_of_a_flowchart_frame_round_a_locked_lane_with_shapes_leaves_the_lane_and_all_it_holds() {
    let (s, frame, list, lanes, [x, y, k]) = flowchart_with_a_locked_lane_of_shapes_session();
    let (a, b) = (lanes[0], lanes[1]);
    let mut w = window_of(s);
    let (name_b, name_d, name_l, name_k) = (shown(&w, b), shown(&w, frame), shown(&w, list), shown(&w, k));
    for (cut, word) in [(false, "deleted"), (true, "removed")] {
        run_command(&mut w, "edit.select", json!({"ids": [frame]}));
        let before = steps(&w);
        press(&mut w, cut);
        assert!([frame, list, a, x].iter().all(|i| !on_page(&w, *i)) && [b, y, k].iter().all(|i| on_page(&w, *i)), "cut {cut}: {:?}", notice(&w));
        assert!(w.state().selection().is_empty(), "cut {cut}: nothing is selected, got {:?}", w.state().selection());
        assert_eq!(steps(&w), before + 1, "cut {cut}: one undo step");
        let words = notice(&w);
        assert!(words.contains(&format!("{name_b} is locked against deletion, so it was not {word}")), "cut {cut}: {words:?}");
        let named = [&name_d, &name_l, &name_k].iter().any(|name| words.contains(&format!("{name} ")));
        assert!(!named && !words.contains("holds"), "cut {cut}: {words:?}");
        run_command(&mut w, "edit.undo", json!({}));
        assert!(on_page(&w, frame) && on_page(&w, list) && on_page(&w, a) && on_page(&w, x), "cut {cut}: Undo gives them back");
    }
    assert_eq!(w.state().ui_panics(), 0);

    let desk = Shared::default();
    let (s, frame, list, lanes, [x, y, k]) = flowchart_with_a_locked_lane_of_shapes_session();
    let mut w = system_window(s, 1, &desk, false);
    select(&mut w, &[frame]);
    send(&mut w, Event::Cut);
    settle(&mut w);
    assert!([frame, list, lanes[0], x].iter().all(|i| !on_page(&w, *i)) && [lanes[1], y, k].iter().all(|i| on_page(&w, *i)), "{:?}", notice(&w));
    assert!(w.state().selection().is_empty(), "nothing is selected: {:?}", w.state().selection());
    assert_eq!(w.state().ui_panics(), 0);
}

/// [`flowchart_with_a_locked_lane_session`]'s flowchart with a free rectangle in each lane. → the session, the frame, the list of lanes, the lanes and the rectangles.
fn flowchart_with_free_shapes_in_its_lanes_session() -> (diacraft_engine::Session, u32, u32, Vec<u32>, [u32; 2]) {
    let (mut s, frame, list, lanes) = flowchart_session();
    let mut drop = |lane: u32| {
        let f = shape_frame(s.document().unwrap(), 1, lane).unwrap();
        let made = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": f.x + f.width * 0.4, "y": f.y + f.height / 2.0})).unwrap();
        u32::try_from(made["id"].as_u64().unwrap()).unwrap()
    };
    let (x, y) = (drop(lanes[0]), drop(lanes[1]));
    lock_delete(&mut s, lanes[1]);
    (s, frame, list, lanes, [x, y])
}

/// Observed, census, F926: after Select All the Delete key and Cut on a flowchart alone on its page with a locked lane and a free rectangle in each lane
/// leave the locked lane alone, on the page and selected, make one undo step, and the status bar names the lane and no other shape. Ctrl+X through the system clipboard does the
/// same.
#[test]
fn select_all_and_delete_takes_the_free_shapes_of_the_lanes_and_leaves_the_locked_lane() {
    let (s, frame, list, lanes, [x, y]) = flowchart_with_free_shapes_in_its_lanes_session();
    let b = lanes[1];
    let mut w = window_of(s);
    let (name_b, others) = (shown(&w, b), [shown(&w, frame), shown(&w, list), shown(&w, x), shown(&w, y)]);
    for (cut, word) in [(false, "deleted"), (true, "removed")] {
        run_command(&mut w, "edit.selectAll", json!({}));
        let before = steps(&w);
        press(&mut w, cut);
        assert!(
            on_page(&w, b) && w.state().session().document().is_some_and(|d| d.pages.iter().map(|p| p.shapes.len()).sum::<usize>() == 1),
            "cut {cut}: {:?}",
            notice(&w)
        );
        assert_eq!(w.state().selection(), [b], "cut {cut}: the lane alone is selected");
        assert_eq!(steps(&w), before + 1, "cut {cut}: one undo step");
        let words = notice(&w);
        assert!(words.contains(&format!("{name_b} is locked against deletion, so it was not {word}")), "cut {cut}: {words:?}");
        assert!(!others.iter().any(|name| words.contains(&format!("{name} "))) && !words.contains("holds"), "cut {cut}: {words:?}");
        run_command(&mut w, "edit.undo", json!({}));
        assert!([frame, list, lanes[0], x, y].iter().all(|i| on_page(&w, *i)), "cut {cut}: Undo gives them back");
    }
    assert_eq!(w.state().ui_panics(), 0);

    let desk = Shared::default();
    let (s, frame, list, lanes, [x, y]) = flowchart_with_free_shapes_in_its_lanes_session();
    let mut w = system_window(s, 1, &desk, false);
    run_command(&mut w, "edit.selectAll", json!({}));
    send(&mut w, Event::Cut);
    settle(&mut w);
    assert!([frame, list, lanes[0], x, y].iter().all(|i| !on_page(&w, *i)) && on_page(&w, lanes[1]), "{:?}", notice(&w));
    assert_eq!(w.state().selection(), [lanes[1]], "the lane alone is selected");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The second case (observed, census, F885): the Delete key and Cut on a flowchart's frame with both lanes locked and empty remove the frame, its list and its
/// phases, leave the lanes, leave nothing selected, make one undo step, and the status bar names the lanes and neither the frame nor the list. Ctrl+X through the system clipboard
/// does the same.
#[test]
fn a_delete_or_cut_of_a_flowchart_frame_with_every_lane_locked_takes_the_frame_and_leaves_the_lanes() {
    let session = || {
        let (mut s, frame, list, lanes) = flowchart_session();
        for lane in &lanes {
            lock_delete(&mut s, *lane);
        }
        (s, frame, list, lanes)
    };
    let (s, frame, list, lanes) = session();
    let mut w = window_of(s);
    let (names, others) = ([shown(&w, lanes[0]), shown(&w, lanes[1])], [shown(&w, frame), shown(&w, list)]);
    for (cut, word) in [(false, "deleted"), (true, "removed")] {
        run_command(&mut w, "edit.select", json!({"ids": [frame]}));
        let before = steps(&w);
        press(&mut w, cut);
        assert!(!on_page(&w, frame) && !on_page(&w, list) && lanes.iter().all(|i| on_page(&w, *i)), "cut {cut}: {:?}", notice(&w));
        assert!(w.state().selection().is_empty(), "cut {cut}: nothing is selected, got {:?}", w.state().selection());
        assert_eq!(steps(&w), before + 1, "cut {cut}: one undo step");
        let words = notice(&w);
        assert!(words.contains(&format!("not {word}")) && names.iter().all(|name| words.contains(name.as_str())), "cut {cut}: {words:?}");
        assert!(!others.iter().any(|name| words.contains(&format!("{name} "))) && !words.contains("holds"), "cut {cut}: {words:?}");
        run_command(&mut w, "edit.undo", json!({}));
        assert!(on_page(&w, frame) && on_page(&w, list), "cut {cut}: Undo gives them back");
    }
    assert_eq!(w.state().ui_panics(), 0);

    let desk = Shared::default();
    let (s, frame, list, lanes) = session();
    let mut w = system_window(s, 1, &desk, false);
    select(&mut w, &[frame]);
    send(&mut w, Event::Cut);
    settle(&mut w);
    assert!(!on_page(&w, frame) && !on_page(&w, list) && lanes.iter().all(|i| on_page(&w, *i)), "{:?}", notice(&w));
    assert!(w.state().selection().is_empty(), "nothing is selected: {:?}", w.state().selection());
    assert_eq!(w.state().ui_panics(), 0);
}

/// The first case (observed for the Delete key, census F927): after Select All the Delete key and Cut on a flowchart alone on its page with a locked lane, free
/// rectangles in both lanes and a locked one in the locked lane leave the lane and the locked rectangle, both selected, in one undo step. Ctrl+X through the system clipboard
/// does the same.
#[test]
fn select_all_and_delete_keeps_a_locked_lane_and_its_locked_shape_selected() {
    let session = || {
        let (mut s, frame, list, lanes, [x, y]) = flowchart_with_free_shapes_in_its_lanes_session();
        let f = shape_frame(s.document().unwrap(), 1, lanes[1]).unwrap();
        let made = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": f.x + f.width * 0.75, "y": f.y + f.height / 2.0})).unwrap();
        let k = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
        lock_delete(&mut s, k);
        (s, frame, list, lanes, [x, y], k)
    };
    let selected = |w: &Window| {
        let mut ids = w.state().selection().to_vec();
        ids.sort_unstable();
        ids
    };
    let (s, frame, list, lanes, [x, y], k) = session();
    let b = lanes[1];
    let mut w = window_of(s);
    let (name_b, name_k) = (shown(&w, b), shown(&w, k));
    for cut in [false, true] {
        run_command(&mut w, "edit.selectAll", json!({}));
        let before = steps(&w);
        press(&mut w, cut);
        assert!([frame, list, lanes[0], x, y].iter().all(|i| !on_page(&w, *i)) && on_page(&w, b) && on_page(&w, k), "cut {cut}: {:?}", notice(&w));
        assert_eq!(selected(&w), [b.min(k), b.max(k)], "cut {cut}: both are selected");
        assert_eq!(steps(&w), before + 1, "cut {cut}: one undo step");
        let words = notice(&w);
        assert!(words.contains(&name_b) && words.contains(&name_k) && !words.contains("holds"), "cut {cut}: {words:?}");
        run_command(&mut w, "edit.undo", json!({}));
        assert!([frame, list, lanes[0], x, y].iter().all(|i| on_page(&w, *i)), "cut {cut}: Undo gives them back");
    }
    assert_eq!(w.state().ui_panics(), 0);

    let desk = Shared::default();
    let (s, frame, _, lanes, _, k) = session();
    let mut w = system_window(s, 1, &desk, false);
    run_command(&mut w, "edit.selectAll", json!({}));
    send(&mut w, Event::Cut);
    settle(&mut w);
    assert!(!on_page(&w, frame) && on_page(&w, lanes[1]) && on_page(&w, k), "{:?}", notice(&w));
    assert_eq!(selected(&w), [lanes[1].min(k), lanes[1].max(k)], "both are selected");
    assert_eq!(w.state().ui_panics(), 0);
}

/// By the handles: the upper-right handle of a shape 2 by 1 with `LockWidth` dragged up and right keeps its width and takes the new height.
#[test]
fn a_handle_drag_of_a_shape_locked_in_width_keeps_its_width() {
    let (s, locked, _) = locked_session(&["LockWidth"], false);
    let mut w = window_of(s);
    run_command(&mut w, "edit.select", json!({"ids": [locked]}));
    w.rest();
    let was = frame_of(&w, locked);
    drag_with(&mut w, (was.0 + was.2, was.1 + was.3), (was.0 + was.2 + 1.0, was.1 + was.3 + 2.0), Modifiers::NONE);
    let now = frame_of(&w, locked);
    assert!((now.2 - 2.0).abs() < 1e-6, "the width is kept: {now:?}");
    assert!((now.3 - 3.0).abs() < 0.05, "the height is the new one: {now:?}");
    assert!(notice(&w).contains("is locked against changes to its width"), "the status bar: {:?}", notice(&w));
}

/// Home > Arrange > Flip Horizontal on a shape with `LockRotate` and a free one flips the free one, and the status bar tells the engine's words after the window's command.
#[test]
fn flip_passes_over_a_shape_locked_against_turning_and_says_why() {
    let (s, locked, free) = locked_session(&["LockRotate"], false);
    let mut w = window_of(s);
    run_command(&mut w, "edit.select", json!({"ids": [locked, free]}));
    run_command(&mut w, "arrange.flip", json!({"axis": "horizontal"}));
    let flipped = |w: &Window, id: u32| {
        let d = w.state().session().document().unwrap();
        let at = d.find_shape(Owner::Page(1), id).unwrap();
        d.shape(&at).unwrap().sheet.cell("FlipX").and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.0)
    };
    assert_eq!((flipped(&w, locked), flipped(&w, free)), (0.0, 1.0));
    assert!(notice(&w).contains("so it was not flipped"), "the status bar: {:?}", notice(&w));
}

/// A session with a container (from `container.add`) round a UML Class that DiaCraft made and each of its items, the items at `locked` with `LockDelete` 1.
/// → the session, the container, the Class and its items (Member, Separator, Member).
fn class_in_a_container_session(locked: &[usize]) -> (diacraft_engine::Session, u32, u32, Vec<u32>) {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let id = |v: &serde_json::Value| u32::try_from(v.as_u64().unwrap()).unwrap();
    let class = id(&s.execute("shape.drop", &json!({"master": "uml-class.class", "page": 1, "x": 4.0, "y": 5.0})).unwrap()["id"]);
    let items: Vec<u32> = s.execute("list.info", &json!({"id": class})).unwrap()["items"].as_array().unwrap().iter().map(id).collect();
    let all: Vec<u32> = std::iter::once(class).chain(items.iter().copied()).collect();
    let container = id(&s.execute("container.add", &json!({"ids": all, "heading": "Stage"})).unwrap()["id"]);
    for at in locked {
        lock_delete(&mut s, items[*at]);
    }
    (s, container, class, items)
}

/// Observed, census (a), F1007: the Delete key and Cut on a container round a classifier list with one locked item remove the container, the list and the
/// other items, and **the locked item is then the one shape selected**; with two locked items nothing is selected. Ctrl+X through the system clipboard does the same. One Undo then
/// gives back every shape with the container alone selected.
#[test]
fn a_delete_or_cut_of_a_class_in_a_container_selects_the_one_locked_item() {
    for (locked, selects) in [(&[0][..], true), (&[0, 2][..], false)] {
        let (s, container, class, items) = class_in_a_container_session(locked);
        let member = items[0];
        let then: Vec<u32> = if selects { vec![member] } else { Vec::new() };
        let mut w = window_of(s);
        for cut in [false, true] {
            run_command(&mut w, "edit.select", json!({"ids": [container]}));
            let before = steps(&w);
            press(&mut w, cut);
            assert!(!on_page(&w, container) && !on_page(&w, class) && on_page(&w, member), "{locked:?}, cut {cut}: {:?}", notice(&w));
            assert_eq!(w.state().selection(), then, "{locked:?}, cut {cut}: the selection after");
            assert_eq!(steps(&w), before + 1, "{locked:?}, cut {cut}: one undo step");
            run_command(&mut w, "edit.undo", json!({}));
            assert!(
                on_page(&w, container) && on_page(&w, class) && items.iter().all(|i| on_page(&w, *i)),
                "{locked:?}, cut {cut}: Undo gives them back"
            );
            assert_eq!(w.state().selection(), [container], "{locked:?}, cut {cut}: the selection after Undo");
        }
        assert_eq!(w.state().ui_panics(), 0);

        let desk = Shared::default();
        let (s, container, class, items) = class_in_a_container_session(locked);
        let mut w = system_window(s, 1, &desk, false);
        select(&mut w, &[container]);
        send(&mut w, Event::Cut);
        settle(&mut w);
        assert!(!on_page(&w, container) && !on_page(&w, class) && on_page(&w, items[0]), "{locked:?}: {:?}", notice(&w));
        assert_eq!(w.state().selection(), then, "{locked:?}: the selection after Ctrl+X");
        run_command(&mut w, "edit.undo", json!({}));
        assert_eq!(w.state().selection(), [container], "{locked:?}: the selection after Undo of the system clipboard's cut");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// Pictures of the window after the Delete key on a shape locked against deletion beside a free one, and after a click on a shape locked against selection in a drawing
/// that protects its shapes, before and after the Delete key on a list locked against deletion, and before and after the Delete key and Cut on a container
/// with a locked member and on a list with a locked item, on a flowchart's frame with a locked lane and its list of lanes with none, written to the folder `PROTECT_DUMP` names, for a person to
/// look at the status bar's words and the selection. Not a test of anything.
#[test]
#[ignore = "writes pictures of the window to PROTECT_DUMP, for a person to look at"]
fn a_look_at_the_words_of_the_protection_locks() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("PROTECT_DUMP").expect("PROTECT_DUMP names the folder to write to"));
    let window = |session: diacraft_engine::Session| {
        let textures = Textures::default();
        let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
        let mut w = egui_kittest::Harness::builder()
            .with_size([1280.0, 900.0])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| {
                app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
            });
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        w.rest();
        (w, textures)
    };
    let look = |cells: &[&str], protected: bool| {
        let (session, locked, free) = locked_session(cells, protected);
        let (w, textures) = window(session);
        (w, textures, locked, free)
    };
    let (mut w, textures, locked, free) = look(&["LockDelete"], false);
    run_command(&mut w, "edit.select", json!({"ids": [locked, free]}));
    key(&mut w, Key::Delete, Modifiers::NONE);
    save_png(&dir.join("1-delete-of-a-shape-locked-against-deletion-and-a-free-one.png"), paint(&w, &textures));
    let (mut w, textures, _, _) = look(&["LockSelect"], true);
    run_command(&mut w, "edit.selectAll", json!({}));
    save_png(&dir.join("2-select-all-with-a-shape-locked-against-selection.png"), paint(&w, &textures));
    let (mut w, textures, locked, _) = look(&["LockWidth"], false);
    run_command(&mut w, "edit.select", json!({"ids": [locked]}));
    w.rest();
    let was = frame_of(&w, locked);
    drag_with(&mut w, (was.0 + was.2, was.1 + was.3), (was.0 + was.2 + 1.0, was.1 + was.3 + 2.0), Modifiers::NONE);
    save_png(&dir.join("3-handle-drag-of-a-shape-locked-in-width.png"), paint(&w, &textures));
    // A list with its own `LockDelete`, before and after the Delete key.
    let (session, list, _) = locked_list_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.select", json!({"ids": [list]}));
    w.rest();
    save_png(&dir.join("4-a-list-locked-against-deletion-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("5-delete-of-a-list-locked-against-deletion.png"), paint(&w, &textures));
    // A container with a locked member, selected, and after the Delete key and after Cut: the frame and the free member go and the locked member stays.
    for cut in [false, true] {
        let (session, container, _, _) = container_with_a_locked_member_session(true);
        let (mut w, textures) = window(session);
        run_command(&mut w, "edit.select", json!({"ids": [container]}));
        w.rest();
        if !cut {
            save_png(&dir.join("6-a-container-with-a-locked-member-selected.png"), paint(&w, &textures));
        }
        press(&mut w, cut);
        w.rest();
        let name = if cut { "8-cut-of-the-container.png" } else { "7-delete-of-the-container.png" };
        save_png(&dir.join(name), paint(&w, &textures));
    }
    // A list with a locked item, selected, and after the Delete key: the free items go and the list and the locked item stay.
    let (session, list, _) = list_session(false, &[1]);
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.select", json!({"ids": [list]}));
    w.rest();
    save_png(&dir.join("9-a-list-with-a-locked-item-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("10-delete-of-a-list-with-a-locked-item.png"), paint(&w, &textures));
    // A flowchart's frame with a locked lane, selected and after the Delete key; then Select All and the Delete key.
    let (session, frame, _, _) = flowchart_with_a_locked_lane_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.select", json!({"ids": [frame]}));
    w.rest();
    save_png(&dir.join("11-a-flowchart-frame-with-a-locked-lane-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("12-delete-of-a-flowchart-frame-with-a-locked-lane.png"), paint(&w, &textures));
    let (session, _, _, _) = flowchart_with_a_locked_lane_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.selectAll", json!({}));
    w.rest();
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("13-select-all-then-delete.png"), paint(&w, &textures));
    // A flowchart's list of lanes with no locked shape, selected, and after the Delete key.
    let (session, _, list, _) = flowchart_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.select", json!({"ids": [list]}));
    w.rest();
    save_png(&dir.join("14-a-list-of-lanes-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("15-delete-of-a-list-of-lanes.png"), paint(&w, &textures));
    // A flowchart with a locked rectangle in a free lane, the list of lanes selected and after the Delete key; the frame likewise; then Select All and the Delete key.
    for (frame_selected, before, after) in [
        (false, "16-a-list-of-lanes-with-a-locked-shape-in-a-lane.png", "17-delete-of-that-list.png"),
        (true, "18-the-frame-selected.png", "19-delete-of-the-frame.png"),
    ] {
        let (session, frame, list, _, _) = flowchart_with_a_locked_shape_in_a_lane_session();
        let (mut w, textures) = window(session);
        run_command(&mut w, "edit.select", json!({"ids": [if frame_selected { frame } else { list }]}));
        w.rest();
        save_png(&dir.join(before), paint(&w, &textures));
        key(&mut w, Key::Delete, Modifiers::NONE);
        w.rest();
        save_png(&dir.join(after), paint(&w, &textures));
    }
    let (session, _, _, _, _) = flowchart_with_a_locked_shape_in_a_lane_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.selectAll", json!({}));
    w.rest();
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("20-select-all-then-delete-with-a-locked-shape-in-a-lane.png"), paint(&w, &textures));
    // A flowchart's frame round a locked lane that holds shapes, selected and after the Delete key.
    let (session, frame, _, _, _) = flowchart_with_a_locked_lane_of_shapes_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.select", json!({"ids": [frame]}));
    w.rest();
    save_png(&dir.join("21-a-frame-with-a-locked-lane-of-shapes-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("22-delete-of-that-frame.png"), paint(&w, &textures));
    // Select All and the Delete key on a flowchart with a locked lane and a free rectangle in each lane.
    let (session, _, _, _, _) = flowchart_with_free_shapes_in_its_lanes_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.selectAll", json!({}));
    w.rest();
    save_png(&dir.join("23-select-all-with-free-shapes-in-the-lanes.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("24-delete-of-that-selection.png"), paint(&w, &textures));
    // A flowchart with a locked lane and a locked rectangle in the free one, the frame selected and after the Delete key; then Select All and the Delete key.
    let (session, frame, _, _, _) = flowchart_with_a_locked_lane_and_a_locked_shape_in_the_free_one_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.select", json!({"ids": [frame]}));
    w.rest();
    save_png(&dir.join("25-a-frame-with-a-locked-lane-and-a-locked-rectangle-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("26-delete-of-that-frame.png"), paint(&w, &textures));
    let (session, _, _, _, _) = flowchart_with_a_locked_lane_and_a_locked_shape_in_the_free_one_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.selectAll", json!({}));
    w.rest();
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("27-select-all-then-delete-on-that-flowchart.png"), paint(&w, &textures));
    // A container round a Class with one locked Member, selected and after the Delete key: the Member stays and is selected.
    let (session, container, _, _) = class_in_a_container_session(&[0]);
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.select", json!({"ids": [container]}));
    w.rest();
    save_png(&dir.join("28-a-container-round-a-class-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("29-delete-of-that-container.png"), paint(&w, &textures));
}
