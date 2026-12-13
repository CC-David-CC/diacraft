//! In the window: the insertion bar of a classifier list while a Member or a Separator is dragged, the Resize List handle, the header
//! items of the right-click menu, selection and no Container Format tab for a classifier. The pointer is given to egui as a person's would be;
//! what is checked is the drawing the commands changed and what the window drew. Lengths are paper millimetres on a page at 1:1, so a Class is 65 by 26.7785 mm.

use diacraft_engine::draw::container::ListPlace;
use diacraft_engine::draw::shape_frame;
use diacraft_ui_egui::edit::autoconnect::ARROWS_DELAY;
use diacraft_ui_egui::edit::list_place as bar_cost;
use diacraft_ui_egui::theme::Tokens;
use egui::accesskit::{Role, Toggled};
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Shape};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::autoconnect::arrow;
use crate::editing::{at, edit_window, frame_of, hold, key, shape_ids};
use crate::support::{Rest, Window, button, click, elements_named, move_to, run_command};

const MM: f64 = 1.0 / 25.4;
/// A place on the page where a Class is dropped.
const CLASS: (f64, f64) = (4.0, 5.0);
/// A place well away from it.
const AWAY: (f64, f64) = (8.0, 5.0);

/// A window on a metric page at 1:1 with Snap off (a drag lands where the pointer is), the UML Class stencil on view.
fn list_window() -> Window {
    let mut w = edit_window([1400.0, 900.0]);
    run_command(&mut w, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
    run_command(&mut w, "snap.set", json!({"snap": false}));
    run_command(&mut w, "stencil.open", json!({"id": "uml-class"}));
    run_command(&mut w, "window.stencil", json!({"stencil": "uml-class"}));
    w
}

fn execute(w: &mut Window, id: &str, params: Value) -> Value {
    let answer = w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("`{id}` failed: {e}"));
    w.rest();
    answer
}

fn drop_by_command(w: &mut Window, master: &str, (x, y): (f64, f64)) -> u32 {
    let answer = execute(w, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn items(w: &mut Window, list: u32) -> Vec<u32> {
    let answer = execute(w, "list.info", json!({"id": list}));
    answer["items"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

/// The names of the masters of `ids`, as the drawing holds them.
fn master_names(w: &Window, ids: &[u32]) -> Vec<String> {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap();
    ids.iter()
        .map(|id| {
            let shape = page.shapes.iter().find(|s| s.id == *id).unwrap();
            shape.master.and_then(|m| doc.master(m)).and_then(|m| m.name.as_deref().map(str::to_owned)).unwrap_or_default()
        })
        .collect()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn last_undo(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

fn tile_centre(w: &Window, name: &str) -> Pos2 {
    let found = w.state().element(&format!("shapes.tile.{name}"));
    found.unwrap_or_else(|| panic!("no tile {name}: {:?}", elements_named(w, "shapes.tile."))).rect.center()
}

/// Presses at `from` and moves to `to` in steps, and stops there with the button still down.
fn press_and_move(w: &mut Window, from: Pos2, to: Pos2) {
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    for step in 1..=6 {
        move_to(w, from + (to - from) * (step as f32 / 6.0));
    }
}

/// Drags the tile `name` over the page place `to` and holds it there. → the screen point.
fn hold_tile(w: &mut Window, name: &str, to: (f64, f64)) -> Pos2 {
    let (from, to) = (tile_centre(w, name), at(w, to.0, to.1));
    press_and_move(w, from, to);
    to
}

/// Presses on the page place `from` and drags to `to`, button still down. → the screen point of `to`.
fn hold_drag(w: &mut Window, from: (f64, f64), to: (f64, f64)) -> Pos2 {
    let (a, b) = (at(w, from.0, from.1), at(w, to.0, to.1));
    press_and_move(w, a, b);
    b
}

fn release(w: &mut Window, at: Pos2) {
    button(w, at, false);
    w.rest();
}

fn bars(w: &Window) -> Vec<ListPlace> {
    w.state().list_places()
}

/// The box of a shape in inches: left, bottom, right, top.
fn bounds(w: &Window, id: u32) -> (f64, f64, f64, f64) {
    let (x, y, width, height) = frame_of(w, id);
    (x, y, x + width, y + height)
}

fn middle(w: &Window, id: u32) -> (f64, f64) {
    let b = bounds(w, id);
    ((b.0 + b.2) / 2.0, (b.1 + b.3) / 2.0)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 2.0e-3
}

/// The bar that a shape going between the items of `class` above the line `y` would draw: across the list's inside, a 1 mm margin in from each side.
fn line(w: &Window, class: u32, y: f64) -> ((f64, f64), (f64, f64)) {
    let b = bounds(w, class);
    ((b.0 + MM, y), (b.2 - MM, y))
}

fn assert_bar(found: &ListPlace, list: u32, at_place: usize, want: ((f64, f64), (f64, f64))) {
    assert_eq!((found.list, found.at), (list, at_place), "{found:?}");
    let (a, b) = found.bar;
    assert!(near(a.0, want.0.0) && near(a.1, want.0.1) && near(b.0, want.1.0) && near(b.1, want.1.1), "{found:?} for {want:?}");
}

/// The lines of the last frame drawn 2 points wide in the theme's accent, as screen points: the insertion bar is the only one on the page.
fn painted_bars(w: &Window) -> Vec<[Pos2; 2]> {
    fn walk(shape: &Shape, tokens: &Tokens, out: &mut Vec<[Pos2; 2]>) {
        match shape {
            Shape::LineSegment { points, stroke } if stroke.color == tokens.accent && (stroke.width - 2.0).abs() < 1.0e-3 => out.push(*points),
            Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, tokens, out)),
            _ => {}
        }
    }
    let tokens = Tokens::get(&w.ctx);
    let area = w.state().element("canvas").unwrap().rect;
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, &tokens, &mut out);
    }
    out.retain(|[a, b]| area.contains(*a) && area.contains(*b));
    out
}

fn assert_painted(w: &Window, place: &ListPlace) {
    let (a, b) = (at(w, place.bar.0.0, place.bar.0.1), at(w, place.bar.1.0, place.bar.1.1));
    let found = painted_bars(w);
    assert!(found.iter().any(|[p, q]| (*p - a).length() < 1.0 && (*q - b).length() < 1.0), "no bar painted {a:?} to {b:?}: {found:?}");
}

/// A Class dropped by command and the places between its items: its id, the items and the height of the line under the first Member.
fn class_with_items(w: &mut Window) -> (u32, Vec<u32>, f64) {
    let class = drop_by_command(w, "uml-class.class", CLASS);
    let members = items(w, class);
    assert_eq!(master_names(w, &members), ["Member", "Separator", "Member"]);
    let under_first = bounds(w, members[0]).1;
    (class, members, under_first)
}

/// A point inside the list between the first Member and the Separator: above the Separator's middle and below the first Member's.
fn between(w: &Window, class: u32, under_first: f64) -> (f64, f64) {
    (middle(w, class).0, under_first + 0.5 * MM)
}

// ---- the drop, and the tile's drag -------------------------------------------------------------------------------------------------------------------------------

/// Through the window: a Class tile dropped on a blank page makes the classifier and its three items, and a click on an item selects the item and one on the header
/// selects the classifier.
#[test]
fn a_class_tile_dropped_on_a_blank_page_makes_three_items() {
    let mut w = list_window();
    let to = hold_tile(&mut w, "Class", CLASS);
    assert!(bars(&w).is_empty(), "a Class joins no list: {:?}", bars(&w));
    release(&mut w, to);
    let class = w.state().selection()[0];
    let members = items(&mut w, class);
    assert_eq!(master_names(&w, &members), ["Member", "Separator", "Member"]);
    assert_eq!(shape_ids(&w).len(), 4, "the classifier and its three items are the page's shapes");
    let b = bounds(&w, class);
    assert!(near(b.2 - b.0, 65.0 * MM) && near(b.3 - b.1, 26.7785 * MM), "{b:?}");
    let first = middle(&w, members[0]);
    let to = at(&w, first.0, first.1);
    click(&mut w, to);
    w.rest();
    assert_eq!(w.state().selection(), [members[0]], "an item selects itself");
    // Half a second of frames, so that the next click is not the second of a double click.
    for _ in 0..30 {
        w.step();
    }
    // The header: under the top edge, over the items. Off its middle: the selected item's rotation handle stands in the middle of the header.
    let header = at(&w, b.0 + 12.0 * MM, b.3 - 4.0 * MM);
    click(&mut w, header);
    w.rest();
    assert_eq!(w.state().selection(), [class], "the header selects the classifier");
}

#[test]
fn a_member_tile_over_a_class_shows_the_insertion_bar_where_it_would_join_and_the_release_puts_it_there() {
    for tile in ["Member", "Separator"] {
        let mut w = list_window();
        let (class, members, under_first) = class_with_items(&mut w);
        let target = between(&w, class, under_first);
        let to = hold_tile(&mut w, tile, target);
        let found = bars(&w);
        assert_eq!(found.len(), 1, "{tile}: {found:?}");
        assert_bar(&found[0], class, 1, line(&w, class, under_first));
        assert_painted(&w, &found[0]);
        release(&mut w, to);
        assert!(bars(&w).is_empty() && painted_bars(&w).is_empty(), "{tile}: the bar leaves with the drag");
        let now = items(&mut w, class);
        assert_eq!(now.len(), 4, "{tile}: {now:?}");
        assert_eq!((now[0], now[2], now[3]), (members[0], members[1], members[2]), "{tile}: the new item is second");
        assert_eq!(master_names(&w, &now[1..2]), [tile]);
    }
}

/// The release is what the bar showed with Snap on too: the bar is worked out where the snap puts the shape.
#[test]
fn with_snap_on_the_bar_is_where_the_release_joins() {
    let mut w = list_window();
    run_command(&mut w, "snap.set", json!({"snap": true}));
    let (class, _, under_first) = class_with_items(&mut w);
    let target = between(&w, class, under_first);
    let to = hold_tile(&mut w, "Member", target);
    let found = bars(&w);
    assert_eq!(found.len(), 1, "{found:?}");
    release(&mut w, to);
    let now = items(&mut w, class);
    assert_eq!(now.len(), 4);
    assert_eq!(now.iter().position(|id| w.state().selection().contains(id)), Some(found[0].at));
}

#[test]
fn no_bar_over_a_rectangle_nor_on_bare_page_nor_for_a_shape_that_is_no_item() {
    let mut w = list_window();
    let (class, _, under_first) = class_with_items(&mut w);
    let rectangle = drop_by_command(&mut w, "rectangle", AWAY);
    let target = between(&w, class, under_first);
    bar_cost::reset_queries();
    let over = middle(&w, rectangle);
    let to = hold_tile(&mut w, "Member", over);
    assert!(bars(&w).is_empty() && painted_bars(&w).is_empty(), "over a Rectangle: {:?}", bars(&w));
    // Out over the bare page below.
    let bare = at(&w, AWAY.0, AWAY.1 - 2.0);
    move_to(&mut w, bare);
    assert!(bars(&w).is_empty(), "on bare page");
    release(&mut w, to);
    // A Class over a Class: a list joins no list, and the engine is not asked.
    bar_cost::reset_queries();
    let to = hold_tile(&mut w, "Class", target);
    assert!(bars(&w).is_empty(), "a Class over a Class: {:?}", bars(&w));
    assert_eq!(bar_cost::queries(), 0, "a master that names neither Member nor Separator is not asked about");
    release(&mut w, to);
}

/// Over an AutoConnect arrow of an item the release places the shape beside that item and joins it with a line, which is no drop into the list: no bar shows there.
#[test]
fn over_an_autoconnect_arrow_no_bar_shows() {
    let mut w = list_window();
    let (class, members, _) = class_with_items(&mut w);
    let first = middle(&w, members[0]);
    let _ = hold_tile(&mut w, "Member", first);
    assert_eq!(bars(&w).len(), 1);
    w.advance(ARROWS_DELAY);
    w.step();
    w.step();
    let down = arrow(&w, "down");
    assert!(down.y > at(&w, first.0, first.1).y, "the arrow under the item, inside the class");
    move_to(&mut w, down);
    w.step();
    assert!(bars(&w).is_empty() && painted_bars(&w).is_empty(), "on the arrow: {:?}", bars(&w));
    release(&mut w, down);
    assert_eq!(items(&mut w, class), members, "the release placed it by the arrow, not in the list");
}

/// The bar is worked out once for each place of the pointer and the drop on a copy of the document once for the drag.
#[test]
fn the_bar_is_asked_for_once_for_each_place_of_the_pointer_and_the_preview_drop_stays_once_a_drag() {
    let mut w = list_window();
    let (class, _, under_first) = class_with_items(&mut w);
    let target = between(&w, class, under_first);
    diacraft_engine::snap::reset_counts();
    let to = hold_tile(&mut w, "Member", target);
    assert_eq!(bars(&w).len(), 1);
    bar_cost::reset_queries();
    for _ in 0..30 {
        move_to(&mut w, to);
    }
    assert_eq!(bar_cost::queries(), 0, "a still pointer asks nothing");
    move_to(&mut w, to + egui::vec2(3.0, 0.0));
    assert_eq!(bar_cost::queries(), 1, "a new place asks once");
    assert_eq!(diacraft_engine::snap::counts().drops, 1, "one drop on a copy for the whole drag");
    release(&mut w, to);
}

#[test]
fn escape_drops_a_move_and_its_bar() {
    let mut w = list_window();
    let (class, members, under_first) = class_with_items(&mut w);
    let free = drop_by_command(&mut w, "uml-class.member", AWAY);
    let target = between(&w, class, under_first);
    let from = middle(&w, free);
    let to = hold_drag(&mut w, from, target);
    assert_eq!(bars(&w).len(), 1);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(bars(&w).is_empty() && painted_bars(&w).is_empty());
    release(&mut w, to);
    assert_eq!(items(&mut w, class), members);
}

// ---- moving shapes ---------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn moving_a_free_member_over_a_class_shows_the_bar_and_the_release_joins_it_there() {
    let mut w = list_window();
    let (class, members, under_first) = class_with_items(&mut w);
    let free = drop_by_command(&mut w, "uml-class.member", AWAY);
    let from = middle(&w, free);
    let target = between(&w, class, under_first);
    let to = hold_drag(&mut w, from, target);
    let found = bars(&w);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_bar(&found[0], class, 1, line(&w, class, under_first));
    assert_painted(&w, &found[0]);
    let steps = undo_steps(&w);
    release(&mut w, to);
    assert!(bars(&w).is_empty());
    assert_eq!(items(&mut w, class), [members[0], free, members[1], members[2]]);
    assert_eq!(undo_steps(&w), steps + 1, "the join is the move's own step");
}

/// Through the pointer: a Member dragged out of its Class is "Remove from List", and a free one dragged in is "Insert into List"; a Class dragged by its header is "Move Object".
#[test]
fn a_drag_names_its_step_by_what_it_joined_or_left() {
    let mut w = list_window();
    let (class, members, under_first) = class_with_items(&mut w);
    let first = middle(&w, members[0]);
    let to = hold_drag(&mut w, first, AWAY);
    release(&mut w, to);
    assert!(!items(&mut w, class).contains(&members[0]), "the fixture: it left");
    assert_eq!(last_undo(&w).as_deref(), Some("Remove from List"));
    let free = drop_by_command(&mut w, "uml-class.member", (AWAY.0, AWAY.1 - 2.0));
    let from = middle(&w, free);
    let target = between(&w, class, under_first);
    let to = hold_drag(&mut w, from, target);
    release(&mut w, to);
    assert!(items(&mut w, class).contains(&free), "the fixture: it joined");
    assert_eq!(last_undo(&w).as_deref(), Some("Insert into List"));
    // The Class by its header.
    let b = bounds(&w, class);
    let header = ((b.0 + b.2) / 2.0, b.3 - 3.0 * MM);
    let to = hold_drag(&mut w, header, (header.0 - 1.0, header.1));
    release(&mut w, to);
    assert_eq!(last_undo(&w).as_deref(), Some("Move Object"));
}

#[test]
fn moving_a_rectangle_over_a_class_shows_no_bar_and_asks_nothing() {
    let mut w = list_window();
    let (class, members, under_first) = class_with_items(&mut w);
    let rectangle = drop_by_command(&mut w, "rectangle", AWAY);
    let target = between(&w, class, under_first);
    bar_cost::reset_queries();
    let from = middle(&w, rectangle);
    let to = hold_drag(&mut w, from, target);
    assert!(bars(&w).is_empty() && painted_bars(&w).is_empty());
    assert_eq!(bar_cost::queries(), 0);
    release(&mut w, to);
    assert_eq!(items(&mut w, class), members);
}

/// For an item: moved inside its list the bar is between the others, moved out of it there is none.
#[test]
fn moving_an_item_shows_the_bar_among_the_others_inside_its_list_and_none_outside() {
    let mut w = list_window();
    let (class, members, under_first) = class_with_items(&mut w);
    let last = members[2];
    let (from, target) = (middle(&w, last), between(&w, class, under_first));
    let to = hold_drag(&mut w, from, target);
    let found = bars(&w);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_bar(&found[0], class, 1, line(&w, class, under_first));
    let outside = at(&w, AWAY.0, AWAY.1);
    move_to(&mut w, outside);
    assert!(bars(&w).is_empty(), "outside the list it leaves: {:?}", bars(&w));
    move_to(&mut w, to);
    assert_eq!(bars(&w).len(), 1);
    release(&mut w, to);
    assert_eq!(items(&mut w, class), [members[0], last, members[1]]);
}

#[test]
fn two_members_moved_together_show_one_bar_where_the_first_goes() {
    let mut w = list_window();
    let (class, members, under_first) = class_with_items(&mut w);
    let upper = drop_by_command(&mut w, "uml-class.member", AWAY);
    let lower = drop_by_command(&mut w, "uml-class.member", (AWAY.0, AWAY.1 - 0.2));
    w.state_mut().select(&[upper, lower]);
    w.rest();
    // The upper one goes between the first Member and the Separator, the lower one 5.08 mm under it, between the Separator and the last Member.
    let from = middle(&w, upper);
    let target = between(&w, class, under_first);
    let to = hold_drag(&mut w, from, target);
    let found = bars(&w);
    assert_eq!(found.len(), 1, "one bar for a list: {found:?}");
    assert_bar(&found[0], class, 1, line(&w, class, under_first));
    release(&mut w, to);
    assert_eq!(items(&mut w, class), [members[0], upper, lower, members[1], members[2]]);
}

#[test]
fn many_members_moved_ask_about_a_bounded_number_at_each_place() {
    let mut w = list_window();
    let (class, _, under_first) = class_with_items(&mut w);
    let many: Vec<u32> = (0..24).map(|n| drop_by_command(&mut w, "uml-class.member", (AWAY.0, AWAY.1 - 0.1 * f64::from(n)))).collect();
    w.state_mut().select(&many);
    w.rest();
    let from = middle(&w, many[0]);
    let target = between(&w, class, under_first);
    let to = hold_drag(&mut w, from, target);
    bar_cost::reset_queries();
    move_to(&mut w, to + egui::vec2(2.0, 0.0));
    let asked = bar_cost::queries();
    assert!(asked > 0 && asked <= 16, "{asked} queries for 24 members");
    key(&mut w, Key::Escape, Modifiers::NONE);
    release(&mut w, to);
}

#[test]
fn a_copy_drag_of_a_free_member_over_a_class_shows_the_bar_and_the_copy_joins() {
    let mut w = list_window();
    let (class, members, under_first) = class_with_items(&mut w);
    let free = drop_by_command(&mut w, "uml-class.member", AWAY);
    let target = between(&w, class, under_first);
    let (a, b) = (at(&w, AWAY.0, AWAY.1), at(&w, target.0, target.1));
    for _ in 0..3 {
        move_to(&mut w, a);
    }
    hold(&mut w, Modifiers::CTRL);
    button(&mut w, a, true);
    for step in 1..=6 {
        move_to(&mut w, a + (b - a) * (step as f32 / 6.0));
    }
    let found = bars(&w);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_bar(&found[0], class, 1, line(&w, class, under_first));
    release(&mut w, b);
    hold(&mut w, Modifiers::NONE);
    let now = items(&mut w, class);
    assert_eq!(now.len(), 4);
    assert!(now[1] != free && now[0] == members[0], "the copy joins: {now:?}");
}

// ---- the Resize List handle ------------------------------------------------------------------------------------------------------------------------------------

/// Through the pointer: the Class selected shows the handle with its tip; dragged 20 mm right it is 85 mm wide with its left edge where it was and its items
/// 83 mm wide, in one `shape.move_control`.
#[test]
fn the_resize_list_handle_widens_the_class_and_its_items_in_one_step() {
    let mut w = list_window();
    let (class, members, _) = class_with_items(&mut w);
    w.state_mut().select(&[class]);
    w.rest();
    let handle = w.state().control_handle_point(class, 0).expect("the Resize List handle shows");
    let state = w.state().window_state()["controls"].clone();
    assert_eq!(state["handles"][0]["drag"], json!([true, false]), "it drags along x alone");
    for _ in 0..3 {
        move_to(&mut w, handle);
    }
    w.rest();
    assert_eq!(w.output().platform_output.cursor_icon, egui::CursorIcon::Crosshair);
    let left = bounds(&w, class).0;
    let steps = undo_steps(&w);
    let grab = middle(&w, class);
    let by = at(&w, grab.0 + 20.0 * MM, grab.1 + 3.0 * MM) - at(&w, grab.0, grab.1);
    press_and_move(&mut w, handle, handle + by);
    release(&mut w, handle + by);
    let b = bounds(&w, class);
    assert!((b.2 - b.0 - 85.0 * MM).abs() < 0.6 * MM, "width {} mm", (b.2 - b.0) / MM);
    assert!(near(b.0, left), "the left edge stays");
    for item in &members {
        let i = bounds(&w, *item);
        assert!(near(i.2 - i.0, b.2 - b.0 - 2.0 * MM), "item {item}: {} mm", (i.2 - i.0) / MM);
    }
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert_eq!(last_undo(&w).as_deref(), Some("Modify Control"));
}

/// M8: the handle's tip says "Resize List" (the row's `Prompt`, which writes in `stencil/uml_class.rs`): the window shows what the row holds.
#[test]
fn the_resize_list_handle_s_tip_is_resize_list() {
    let mut w = list_window();
    for master in ["uml-class.class", "uml-class.interface", "uml-class.enumeration"] {
        let class = drop_by_command(&mut w, master, CLASS);
        w.state_mut().select(&[class]);
        w.rest();
        let state = w.state().window_state()["controls"].clone();
        assert_eq!(state["handles"][0]["tip"], "Resize List", "{master}: {state}");
        execute(&mut w, "shape.delete", json!({"ids": [class]}));
    }
}

// ---- the header items ------------------------------------------------------------------------------------------------------------------------------------------

fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

fn right_click_header(w: &mut Window, class: u32) {
    let b = bounds(w, class);
    let header = at(w, (b.0 + b.2) / 2.0, b.3 - 3.0 * MM);
    right_click(w, header);
}

/// The menu's item `label` is drawn ticked.
fn ticked(w: &Window, label: &str) -> bool {
    w.query_by_role_and_label(Role::CheckBox, label).is_some_and(|n| n.accesskit_node().toggled() == Some(Toggled::True))
}

fn header_of(w: &mut Window, class: u32) -> f64 {
    execute(w, "list.info", json!({"id": class}))["header"].as_f64().unwrap()
}

/// Each classifier's menu has Show Template Parameter and its own header item, ticked as its cell says, and running one turns it over and moves the items.
#[test]
fn the_header_items_show_on_the_menu_with_their_ticks_and_run() {
    for (master, item, shown) in [
        ("uml-class.class", "Show Stereotype", false),
        ("uml-class.interface", "Show Interface", true),
        ("uml-class.enumeration", "Show Enumeration", true),
    ] {
        let mut w = list_window();
        let class = drop_by_command(&mut w, master, CLASS);
        right_click_header(&mut w, class);
        assert_eq!(w.state().selection(), [class], "{master}: a right click on the header is the classifier's");
        assert!(w.query_by_label("Show Template Parameter").is_some(), "{master}");
        assert_eq!(ticked(&w, item), shown, "{master}: {item} on drop");
        assert!(!ticked(&w, "Show Template Parameter"), "{master}: the template parameter is off on drop");
        let steps = undo_steps(&w);
        let before = header_of(&mut w, class);
        w.get_by_label(item).click();
        w.rest();
        assert_eq!(undo_steps(&w), steps + 1, "{master}: one step");
        let after = header_of(&mut w, class);
        let want = if shown { 11.0785 } else { 15.1368 };
        assert!(near(after, want * MM) && !near(after, before), "{master}: header {} mm", after / MM);
        right_click_header(&mut w, class);
        assert_eq!(ticked(&w, item), !shown, "{master}: {item} after");
        key(&mut w, Key::Escape, Modifiers::NONE);
    }
}

// ---- shapes that never join ---------------------------------------------------------------------------------------------------------------

/// Writes `User.msvShapeCategories` of the shape `id` as a person would in the ShapeSheet.
fn name_categories(w: &mut Window, id: u32, words: &str) {
    execute(w, "sheet.add_row", json!({"id": id, "section": "User", "name": "msvShapeCategories"}));
    execute(w, "sheet.set_cell", json!({"id": id, "cell": "User.msvShapeCategories", "formula": format!("\"{words}\"")}));
}

/// A connector that names Member joins no list, so its drag over a Class shows no bar and asks nothing.
#[test]
fn moving_a_connector_that_names_member_over_a_class_shows_no_bar() {
    let mut w = list_window();
    let (class, members, under_first) = class_with_items(&mut w);
    let line = u32::try_from(
        execute(&mut w, "connector.add", json!({"from": {"x": AWAY.0 - 0.5, "y": AWAY.1}, "to": {"x": AWAY.0 + 0.5, "y": AWAY.1}}))["id"]
            .as_u64()
            .unwrap(),
    )
    .unwrap();
    name_categories(&mut w, line, "Member");
    let target = between(&w, class, under_first);
    bar_cost::reset_queries();
    let was = middle(&w, line);
    let to = hold_drag(&mut w, AWAY, target);
    assert_eq!(w.state().selection(), [line], "the drag moves the connector");
    assert!(bars(&w).is_empty() && painted_bars(&w).is_empty(), "{:?}", bars(&w));
    assert_eq!(bar_cost::queries(), 0, "a shape that joins no list is not asked about");
    release(&mut w, to);
    let now = middle(&w, line);
    assert!((now.0 - was.0).abs() > 1.0, "the release moved the connector: {was:?} to {now:?}");
    assert_eq!(items(&mut w, class), members);
}

/// A move the lock holds goes only where the shape is free to go: the bar is where the shape lands.
#[test]
fn a_member_locked_left_and_right_shows_no_bar_for_a_class_it_cannot_reach() {
    let mut w = list_window();
    let (class, members, under_first) = class_with_items(&mut w);
    let free = drop_by_command(&mut w, "uml-class.member", AWAY);
    execute(&mut w, "shape.protect", json!({"ids": [free], "locks": {"move_x": true}}));
    let target = between(&w, class, under_first);
    let from = middle(&w, free);
    let to = hold_drag(&mut w, from, target);
    assert!(bars(&w).is_empty() && painted_bars(&w).is_empty(), "{:?}", bars(&w));
    release(&mut w, to);
    let now = middle(&w, free);
    assert!(near(now.0, from.0) && (now.1 - from.1).abs() > 1.0e-3, "the release moved it up or down only: {from:?} to {now:?}");
    assert_eq!(items(&mut w, class), members);
}

/// A Member written into the box of the Class (a ShapeSheet write is no move, so it joins nothing), then held by the move locks `locks`. → its id.
fn written_inside(w: &mut Window, class: u32, under_first: f64, locks: &[&str]) -> u32 {
    let id = drop_by_command(w, "uml-class.member", AWAY);
    let (x, y) = between(w, class, under_first);
    execute(w, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "PinX", "formula": format!("{x} in")}));
    execute(w, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "PinY", "formula": format!("{y} in")}));
    let on: serde_json::Map<String, Value> = locks.iter().map(|lock| ((*lock).to_owned(), Value::Bool(true))).collect();
    execute(w, "shape.protect", json!({"ids": [id], "locks": on}));
    assert!(!items(w, class).contains(&id), "written in, it joins nothing");
    id
}

/// A move of several shapes that holds a shape both move locks hold, standing in a Class without being its item, shows no bar and leaves it free.
#[test]
fn a_move_with_a_shape_locked_both_ways_inside_a_class_leaves_it_out_of_the_list() {
    let mut w = list_window();
    let (class, members, under_first) = class_with_items(&mut w);
    let held = written_inside(&mut w, class, under_first, &["move_x", "move_y"]);
    let free = drop_by_command(&mut w, "uml-class.member", (AWAY.0, AWAY.1 - 2.0));
    w.state_mut().select(&[held, free]);
    w.rest();
    let was = middle(&w, held);
    let from = middle(&w, free);
    let to = hold_drag(&mut w, from, (from.0 + 0.1, from.1));
    assert_eq!(w.state().selection(), [held, free], "the drag moves both");
    assert!(bars(&w).is_empty() && painted_bars(&w).is_empty(), "{:?}", bars(&w));
    release(&mut w, to);
    assert!((middle(&w, free).0 - from.0).abs() > 1.0e-3, "the free Member moved");
    assert_eq!(middle(&w, held), was, "the locked one stayed");
    assert_eq!(items(&mut w, class), members, "and is no item");
}

/// The same with one lock: dragged along the locked axis alone the shape does not move, so no bar shows and it joins nothing.
#[test]
fn a_shape_dragged_only_along_its_locked_axis_inside_a_class_shows_no_bar_and_joins_nothing() {
    let mut w = list_window();
    let (class, members, under_first) = class_with_items(&mut w);
    let held = written_inside(&mut w, class, under_first, &["move_x"]);
    w.state_mut().select(&[]);
    w.rest();
    let from = middle(&w, held);
    let to = hold_drag(&mut w, from, (from.0 + 0.2, from.1));
    assert_eq!(w.state().selection(), [held], "the drag moves it");
    assert!(bars(&w).is_empty() && painted_bars(&w).is_empty(), "{:?}", bars(&w));
    release(&mut w, to);
    assert_eq!(middle(&w, held), from);
    assert_eq!(items(&mut w, class), members);
}

// ---- no Container Format tab -----------------------------------------------------------------------------------------------------------------------------------

fn tabs(w: &Window) -> Vec<String> {
    diacraft_ui_egui::ribbon::spec::tab_names(w.state().tab_context()).iter().map(|s| (*s).to_owned()).collect()
}

fn has_container_tab(w: &Window) -> bool {
    tabs(w).iter().any(|t| t == "Container Format")
}

/// The contextual tab of a container does not show for a classifier, alone or with its items; it does for a container, and a container selected with a classifier
/// is what the tab acts on.
#[test]
fn a_selected_classifier_brings_no_container_format_tab_and_a_container_does() {
    let mut w = list_window();
    for master in ["uml-class.class", "uml-class.interface", "uml-class.enumeration"] {
        let class = drop_by_command(&mut w, master, CLASS);
        w.state_mut().select(&[class]);
        w.rest();
        assert!(!has_container_tab(&w), "{master}: {:?}", tabs(&w));
        let mut all = items(&mut w, class);
        all.push(class);
        w.state_mut().select(&all);
        w.rest();
        assert!(!has_container_tab(&w), "{master} with its items: {:?}", tabs(&w));
        execute(&mut w, "shape.delete", json!({"ids": [class]}));
    }
    let class = drop_by_command(&mut w, "uml-class.class", CLASS);
    let container = u32::try_from(execute(&mut w, "container.add", json!({"x": AWAY.0, "y": AWAY.1}))["id"].as_u64().unwrap()).unwrap();
    w.state_mut().select(&[container]);
    w.rest();
    assert!(has_container_tab(&w), "{:?}", tabs(&w));
    w.state_mut().select(&[class, container]);
    w.rest();
    assert!(has_container_tab(&w), "the container selected with a classifier");
    assert_eq!(w.state().window_state()["container"]["selected"], json!([container]), "the tab's commands are the container's");
    w.state_mut().select(&[class]);
    w.rest();
    assert!(!has_container_tab(&w), "{:?}", tabs(&w));
    assert!(near(shape_frame(w.state().session().document().unwrap(), 1, class).unwrap().width, 65.0 * MM), "the class is as it was");
}

// ---- pictures for a person to look at ----------------------------------------------------------------------------------------------------------------------------

/// Pictures of a Class with its items, of the insertion bar during a tile's drag and during a move, of the Resize List handle and of the header menu, in each theme, written to the
/// folder `LIST_WINDOW_DUMP` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the classifier lists to LIST_WINDOW_DUMP, for a person to look at"]
fn a_look_at_the_classifier_lists() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("LIST_WINDOW_DUMP").expect("LIST_WINDOW_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let mut session = diacraft_engine::Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([1400.0, 900.0])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| {
                app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
            });
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
        run_command(&mut w, "snap.set", json!({"snap": false}));
        run_command(&mut w, "stencil.open", json!({"id": "uml-class"}));
        run_command(&mut w, "window.stencil", json!({"stencil": "uml-class"}));
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{name}.png")), paint(w, &textures));
        let class = drop_by_command(&mut w, "uml-class.class", CLASS);
        let interface = drop_by_command(&mut w, "uml-class.interface", (CLASS.0, CLASS.1 - 2.0));
        let free = drop_by_command(&mut w, "uml-class.member", AWAY);
        w.state_mut().select(&[]);
        w.rest();
        shot(&w, "classes");
        let members = items(&mut w, class);
        let under_first = bounds(&w, members[0]).1;
        let target = between(&w, class, under_first);
        let to = hold_tile(&mut w, "Member", target);
        shot(&w, "tile-bar");
        let away = at(&w, AWAY.0, AWAY.1 - 2.5);
        move_to(&mut w, away);
        shot(&w, "tile-no-bar");
        move_to(&mut w, to);
        release(&mut w, to);
        run_command(&mut w, "edit.undo", json!({}));
        w.state_mut().select(&[]);
        w.rest();
        let from = middle(&w, free);
        let to = hold_drag(&mut w, from, target);
        shot(&w, "move-bar");
        key(&mut w, Key::Escape, Modifiers::NONE);
        release(&mut w, to);
        w.state_mut().select(&[class]);
        w.rest();
        shot(&w, "selected");
        right_click_header(&mut w, class);
        shot(&w, "menu-class");
        key(&mut w, Key::Escape, Modifiers::NONE);
        w.state_mut().select(&[interface]);
        w.rest();
        right_click_header(&mut w, interface);
        shot(&w, "menu-interface");
        key(&mut w, Key::Escape, Modifiers::NONE);
        // The template parameter box shown on both.
        execute(&mut w, "shape.run_action", json!({"id": class, "row": "Row_1"}));
        execute(&mut w, "shape.run_action", json!({"id": interface, "row": "Row_1"}));
        w.state_mut().select(&[]);
        w.rest();
        shot(&w, "template");
        run_command(&mut w, "view.zoom", json!({"percent": 200}));
        shot(&w, "template-zoomed");
    }
}

/// Census: a copy of a classifier's Member pasted after a click on empty paper goes to the click and stays free, tied to no list.
#[test]
fn a_member_pasted_after_a_click_on_empty_paper_goes_to_the_click_and_stays_free() {
    let mut w = list_window();
    let class = drop_by_command(&mut w, "uml-class.class", CLASS);
    let was = items(&mut w, class);
    run_command(&mut w, "edit.select", json!({"ids": [was[0]]}));
    key(&mut w, Key::C, Modifiers::COMMAND);
    let empty = at(&w, AWAY.0, AWAY.1 - 2.0);
    click(&mut w, empty);
    w.rest();
    assert!(w.state().selection().is_empty(), "the click on empty paper dropped the selection");
    key(&mut w, Key::V, Modifiers::COMMAND);
    let pasted = *shape_ids(&w).last().unwrap();
    assert_eq!(items(&mut w, class), was, "the list is as it was");
    let (x, y, width, height) = frame_of(&w, pasted);
    assert!((x + width / 2.0 - AWAY.0).abs() < 0.02 && (y + height / 2.0 - (AWAY.1 - 2.0)).abs() < 0.02, "at the click: {x} {y} {width} {height}");
}

// ---- Crow's Foot's entities -------------------------------------------------------------------------------------------

/// The window of [`list_window`] with the Crow's Foot stencil on view.
fn entity_window() -> Window {
    let mut w = list_window();
    run_command(&mut w, "stencil.open", json!({"id": "crows-foot"}));
    run_command(&mut w, "window.stencil", json!({"stencil": "crows-foot"}));
    w
}

/// The 0.2.6 video session's window finding: Attribute tiles dragged onto an entity lay on top of it and its list stayed empty. Now the tile over the entity shows the insertion bar where it
/// would join, the release puts it there, and the entity grows by a list item's height.
#[test]
fn an_attribute_tile_dropped_on_an_entity_joins_its_list_and_the_entity_grows() {
    for master in ["crows-foot.entity", "crows-foot.entity-with-attributes"] {
        let mut w = entity_window();
        let entity = drop_by_command(&mut w, master, CLASS);
        let before = items(&mut w, entity);
        assert_eq!(master_names(&w, &before), ["Primary Key Attribute", "Primary Key Separator", "Attribute", "Attribute"], "{master}");
        let b = bounds(&w, entity);
        // Over the lower half of the last attribute: the new one goes after it.
        let last = bounds(&w, before[3]);
        let target = (middle(&w, entity).0, last.1 + 1.0 * MM);
        let to = hold_tile(&mut w, "Attribute", target);
        let found = bars(&w);
        assert_eq!(found.len(), 1, "{master}: {found:?}");
        assert_eq!((found[0].list, found[0].at), (entity, 4), "{master}: {found:?}");
        assert_painted(&w, &found[0]);
        release(&mut w, to);
        let now = items(&mut w, entity);
        assert_eq!(now.len(), 5, "{master}: {now:?}");
        assert_eq!(now[..4], before[..], "{master}");
        assert_eq!(master_names(&w, &now[4..]), ["Attribute"], "{master}");
        let grown = bounds(&w, entity);
        assert!(near(grown.3, b.3) && near(grown.3 - grown.1, b.3 - b.1 + 9.88 * MM), "{master}: {b:?} became {grown:?}");
        let added = bounds(&w, now[4]);
        assert!(
            near(added.0, grown.0) && near(added.2, grown.2) && near(added.1, grown.1),
            "{master}: the new attribute is the list's last row: {added:?} in {grown:?}"
        );
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// Pictures of a Crow's Foot entity, written to the folder `CROWSFOOT_DUMP` names: as dropped, with an Attribute tile dropped on it, and with nine lines typed into an attribute and into
/// its name. Not a test of anything.
#[test]
#[ignore = "writes pictures of Crow's Foot entities to CROWSFOOT_DUMP, for a person to look at"]
fn a_look_at_crows_foot_entities() {
    use crate::stencils::{Textures, paint, save_png};
    const NINE: &str = "id: Integer\nname: Text\nemail: Text\nstreet: Text\ncity: Text\ncountry: Text\nphone: Text\njoined: Date\nstatus: Text";
    let dir = std::path::PathBuf::from(std::env::var_os("CROWSFOOT_DUMP").expect("CROWSFOOT_DUMP names the folder to write to"));
    let textures = Textures::default();
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({"template": "crows_foot"})).unwrap();
    let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w: Window = egui_kittest::Harness::builder()
        .with_size([1400.0, 900.0])
        .with_pixels_per_point(1.0)
        .with_step_dt(1.0 / 60.0)
        .renderer(textures.clone())
        .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
    w.rest();
    run_command(&mut w, "snap.set", json!({"snap": false}));
    run_command(&mut w, "window.stencil", json!({"stencil": "crows-foot"}));
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    let entity = drop_by_command(&mut w, "crows-foot.entity", (2.5, 7.0));
    let wide = drop_by_command(&mut w, "crows-foot.entity-with-attributes", (6.0, 7.0));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    w.rest();
    save_png(&dir.join("1-dropped.png"), paint(&w, &textures));
    let last = items(&mut w, entity)[3];
    let target = (middle(&w, entity).0, bounds(&w, last).1 + 1.0 * MM);
    let to = hold_tile(&mut w, "Attribute", target);
    save_png(&dir.join("2-tile-over-entity.png"), paint(&w, &textures));
    release(&mut w, to);
    run_command(&mut w, "edit.select", json!({"ids": []}));
    w.rest();
    save_png(&dir.join("3-attribute-joined.png"), paint(&w, &textures));
    let attribute = items(&mut w, wide)[2];
    execute(&mut w, "shape.set_text", json!({"page": 1, "id": attribute, "text": NINE}));
    execute(&mut w, "shape.set_text", json!({"page": 1, "id": entity, "text": "Customer\nwith a name\nof three lines"}));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    w.rest();
    save_png(&dir.join("4-typed.png"), paint(&w, &textures));
    assert_eq!(w.state().ui_panics(), 0);
}
