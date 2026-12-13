//! Copy, Cut, Paste, Duplicate, Group and Ungroup in the window: the Clipboard group and the Group menu follow the selection and the clipboard,
//! the keys, the events a desktop sends for Ctrl+C, X and V, the copy-drag, the context menu, and the cut-and-undo and paste-and-undo cycles. The pointer and
//! the keyboard are given to egui as a person's would be, and what is checked is the document the commands changed.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use diacraft_clipboard::{Format, Item, Written};
use diacraft_engine::doc::{Document, Owner, TextPart};
use diacraft_engine::draw::shape_frame;
use diacraft_engine::{EngineError, Session};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use diacraft_ui_egui::clipboard::labels_of;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::system_clipboard::{PendingOffer, Put, Wake, shapes_format, web_data_format, web_map_format};
use diacraft_ui_egui::{DiacraftApp, SystemClipboard};
use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use serde_json::json;

use crate::editing::{
    at, click_at, click_with, drag_with, edit_window, edit_window_with, frame_of, hold, key, legacy_drop, shape_ids, three_shapes, type_text,
};
use crate::support::{Rest, Window, button, click, fast_window, move_to, press, run_command};

const CTRL: Modifiers = Modifiers::COMMAND;
const CTRL_SHIFT: Modifiers = Modifiers { alt: false, ctrl: false, shift: true, mac_cmd: false, command: true };

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// A click on the control called `name`, and the window comes to rest.
fn hit(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn centre_of(w: &Window, id: u32) -> (f64, f64) {
    let (x, y, width, height) = frame_of(w, id);
    (x + width / 2.0, y + height / 2.0)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// The step a paste or a duplicate with no place goes right and down by on the first page, in paper inches: 3% of the page's width.
pub(crate) fn page_step(w: &Window) -> f64 {
    let doc = w.state().session().document().unwrap();
    let setup = diacraft_engine::draw::read_setup(doc, page_id(w)).unwrap();
    0.03 * setup.drawing_width / setup.units_per_inch
}

fn at_middle(w: &Window, id: u32, (x, y): (f64, f64)) -> bool {
    let (a, b) = centre_of(w, id);
    near(a, x) && near(b, y)
}

fn undo(w: &mut Window) {
    key(w, Key::Z, CTRL);
}

/// A right click at `pos`: the pointer comes, the button goes down and up.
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

/// The texts egui was asked to put on the system clipboard in the last frame.
fn system_copies(w: &Window) -> Vec<String> {
    w.output()
        .platform_output
        .commands
        .iter()
        .filter_map(|c| match c {
            egui::OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// The three shapes of [`three_shapes`], a rectangle at (3, 6), a diamond at (7, 6) and an ellipse at (5, 3), with the rectangle selected.
fn three() -> (Window, Vec<u32>) {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = three_shapes(&mut w);
    click_at(&mut w, 3.0, 6.0);
    assert_eq!(w.state().selection(), &ids[..1]);
    (w, ids)
}

// ---- the controls ----------------------------------------------------------------------------------------------------------------------------

/// Cut and Copy follow the selection and Paste the clipboard; Paste's menu holds what applies; Format Painter follows the selection.
#[test]
fn the_clipboard_group_follows_the_selection_and_the_clipboard() {
    let mut w = edit_window([1280.0, 900.0]);
    for name in ["Cut", "Copy", "PasteMenu", "FormatPainter"] {
        assert!(!enabled(&w, &format!("ribbon.Home.{name}")), "{name} has nothing to act on");
    }
    let ids = three_shapes(&mut w);
    assert!(enabled(&w, "ribbon.Home.Cut") && enabled(&w, "ribbon.Home.Copy"), "a shape is selected");
    assert!(!enabled(&w, "ribbon.Home.PasteMenu.main"), "the clipboard is empty: Paste does nothing");
    assert!(enabled(&w, "ribbon.Home.PasteMenu.menu"), "but its menu holds Duplicate, which needs only a selection");
    assert!(enabled(&w, "ribbon.Home.FormatPainter"), "Format Painter has a shape to copy the formatting of");
    let revision = w.state().session().revision();
    press(&mut w, "ribbon.Home.Copy");
    w.rest();
    assert!(enabled(&w, "ribbon.Home.PasteMenu.main"), "after a copy Paste can run");
    assert!(w.state().session().clipboard().is_some_and(|c| c.len() == 1));
    assert_eq!(w.state().session().revision(), revision, "a copy changes nothing in the drawing");
    assert_eq!(shape_ids(&w), ids);
    // Escape: nothing is selected, and Cut is quiet again; Copy takes the page, which has shapes, and Paste is not quiet.
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!enabled(&w, "ribbon.Home.Cut") && enabled(&w, "ribbon.Home.Copy"));
    assert!(enabled(&w, "ribbon.Home.PasteMenu.main"));
}

/// Copy and Paste from the ribbon: the copy lands a step right and down, is selected, and one undo takes it away; a second paste is a
/// step on.
#[test]
fn copy_and_paste_from_the_ribbon_select_the_copy_and_undo_takes_it_back() {
    let (mut w, ids) = three();
    press(&mut w, "ribbon.Home.Copy");
    w.rest();
    press(&mut w, "ribbon.Home.PasteMenu.main");
    w.rest();
    let now = shape_ids(&w);
    assert_eq!(now.len(), 4, "one shape was added");
    let copy = *now.last().unwrap();
    assert!(!ids.contains(&copy));
    assert_eq!(w.state().selection(), [copy], "the new shape is selected");
    let step = page_step(&w);
    assert!(at_middle(&w, copy, (3.0 + step, 6.0 - step)), "a step right and down of the original at (3, 6): {:?}", centre_of(&w, copy));
    assert_eq!(centre_of(&w, ids[0]), (3.0, 6.0), "the original did not move");
    // The next paste is one step more.
    press(&mut w, "ribbon.Home.PasteMenu.main");
    w.rest();
    let second = *shape_ids(&w).last().unwrap();
    assert!(at_middle(&w, second, (3.0 + 2.0 * step, 6.0 - 2.0 * step)), "{:?}", centre_of(&w, second));
    assert_eq!(w.state().selection(), [second]);
    // One undo for each paste.
    undo(&mut w);
    assert_eq!(shape_ids(&w).len(), 4);
    undo(&mut w);
    assert_eq!(shape_ids(&w), ids, "both pastes are undone");
    assert!(w.state().selection().is_empty(), "and what was selected is gone");
    assert!(w.state().session().clipboard().is_some(), "an undo leaves the clipboard");
}

/// Cut from the ribbon: the shape goes, nothing is selected, one undo brings it back, and Paste puts it again.
#[test]
fn cut_from_the_ribbon_removes_the_shape_and_undo_and_paste_bring_it_back() {
    let (mut w, ids) = three();
    press(&mut w, "ribbon.Home.Cut");
    w.rest();
    assert_eq!(shape_ids(&w), ids[1..], "the rectangle was cut");
    assert!(w.state().selection().is_empty());
    assert!(w.state().session().clipboard().is_some());
    // Paste after a cut: the shapes land a step from where they were.
    press(&mut w, "ribbon.Home.PasteMenu.main");
    w.rest();
    assert_eq!(shape_ids(&w).len(), 3);
    let pasted = *shape_ids(&w).last().unwrap();
    let step = page_step(&w);
    assert!(at_middle(&w, pasted, (3.0 + step, 6.0 - step)), "{:?}", centre_of(&w, pasted));
    undo(&mut w);
    assert_eq!(shape_ids(&w), ids[1..], "the paste is undone");
    undo(&mut w);
    assert_eq!(shape_ids(&w), ids, "and the cut: the rectangle is back, where it was");
    assert_eq!(centre_of(&w, ids[0]), (3.0, 6.0));
    assert!(w.state().session().clipboard().is_some_and(|c| !c.is_empty()), "the clipboard is kept through undo");
}

/// Duplicate, in the Paste menu, duplicates the selection with no clipboard: the copy is selected and a page step right and down.
#[test]
fn paste_duplicate_in_the_menu_duplicates_the_selection() {
    let (mut w, ids) = three();
    hit(&mut w, "ribbon.Home.PasteMenu.menu");
    assert!(!enabled(&w, "menu.Paste"), "the clipboard is empty");
    assert!(enabled(&w, "menu.PasteDuplicate"));
    assert!(!enabled(&w, "menu.PasteSpecialDialog"), "no system clipboard here whose formats Paste Special can list (`paste_special.rs`)");
    assert!(!enabled(&w, "menu.PasteAsHyperlink"), "no system clipboard here whose formats Paste as Hyperlink can list (`paste_hyperlink.rs`)");
    hit(&mut w, "menu.PasteDuplicate");
    assert_eq!(shape_ids(&w).len(), 4);
    let copy = *shape_ids(&w).last().unwrap();
    assert_eq!(w.state().selection(), [copy]);
    let step = page_step(&w);
    assert!(at_middle(&w, copy, (3.0 + step, 6.0 - step)), "{:?}", centre_of(&w, copy));
    assert!(w.state().session().clipboard().is_none(), "the clipboard is not used");
    undo(&mut w);
    assert_eq!(shape_ids(&w), ids);
}

// ---- the keys --------------------------------------------------------------------------------------------------------------------------------

/// Ctrl+C, Ctrl+V, Ctrl+X, Ctrl+D as keys (the control channel and the tests give keys): each does what its control does.
#[test]
fn the_clipboard_keys_do_what_the_controls_do() {
    let (mut w, ids) = three();
    key(&mut w, Key::C, CTRL);
    assert!(w.state().session().clipboard().is_some(), "Ctrl+C");
    key(&mut w, Key::V, CTRL);
    assert_eq!(shape_ids(&w).len(), 4, "Ctrl+V");
    let pasted = *shape_ids(&w).last().unwrap();
    assert_eq!(w.state().selection(), [pasted]);
    // Ctrl+D duplicates what is selected, and the copy is selected, so the next Ctrl+D steps on.
    key(&mut w, Key::D, CTRL);
    let duplicate = *shape_ids(&w).last().unwrap();
    assert_eq!(shape_ids(&w).len(), 5, "Ctrl+D");
    assert_eq!(w.state().selection(), [duplicate]);
    let (step, (x, y)) = (page_step(&w), centre_of(&w, pasted));
    assert!(at_middle(&w, duplicate, (x + step, y - step)), "{:?} from {:?}", centre_of(&w, duplicate), (x, y));
    key(&mut w, Key::D, CTRL);
    assert_eq!(shape_ids(&w).len(), 6, "and again");
    // Ctrl+X cuts what is selected.
    let last = *shape_ids(&w).last().unwrap();
    key(&mut w, Key::X, CTRL);
    assert_eq!(shape_ids(&w).len(), 5, "Ctrl+X");
    assert!(!shape_ids(&w).contains(&last));
    assert!(w.state().selection().is_empty());
    undo(&mut w);
    assert!(shape_ids(&w).contains(&last), "undo brings the cut back");
    assert!(shape_ids(&w).starts_with(&ids));
}

/// On a desktop egui-winit turns Ctrl+C, X and V into events and sends no key: the window takes the events when no text field has the keyboard.
#[test]
fn the_events_a_desktop_sends_for_copy_cut_and_paste_run_the_commands() {
    let (mut w, ids) = three();
    w.input_mut().events.push(Event::Copy);
    w.step();
    w.rest();
    assert!(w.state().session().clipboard().is_some_and(|c| c.len() == 1), "Event::Copy");
    w.input_mut().events.push(Event::Paste("text from another program".to_owned()));
    w.step();
    w.rest();
    assert_eq!(shape_ids(&w).len(), 4, "Event::Paste pastes the session's clipboard and not the text");
    w.input_mut().events.push(Event::Cut);
    w.step();
    w.rest();
    assert_eq!(shape_ids(&w).len(), 3, "Event::Cut cut the pasted shape");
    assert_eq!(&shape_ids(&w)[..], &ids[..], "and the original is where it was");
}

/// Group and Ungroup, from the keys and the Group menu: the group is selected after grouping, the members after ungrouping, and each is one undo step.
#[test]
fn group_and_ungroup_from_the_keys_and_the_menu() {
    let (mut w, ids) = three();
    assert!(enabled(&w, "ribbon.Home.ObjectsGroupMenu"), "one rectangle can be grouped, so the menu opens");
    click_with(&mut w, (7.0, 6.0), Modifiers::SHIFT);
    assert_eq!(w.state().selection(), &ids[..2]);
    key(&mut w, Key::G, CTRL_SHIFT);
    let after = shape_ids(&w);
    assert_eq!(after.len(), 2, "two shapes became one group: the group and the ellipse");
    // The group stands where the topmost of its members stood, and is what is selected.
    assert_eq!(w.state().selection().len(), 1, "the group is selected");
    let group = w.state().selection()[0];
    assert!(after.contains(&group) && !ids.contains(&group), "a new shape");
    let before = w.state().session().revision();
    // The menu: Ungroup applies, Group does not (the one shape selected is a group), and the rest wait.
    hit(&mut w, "ribbon.Home.ObjectsGroupMenu");
    assert!(enabled(&w, "menu.ObjectsUngroup"));
    assert!(!enabled(&w, "menu.ObjectsGroup"), "a group alone is not grouped again");
    for quiet in ["menu.ObjectsAddToGroup", "menu.ObjectsRemoveFromGroup", "menu.ObjectsConvertToGroup"] {
        assert!(!enabled(&w, quiet), "{quiet} does not apply to a group selected alone");
    }
    hit(&mut w, "menu.ObjectsUngroup");
    assert_eq!(shape_ids(&w).len(), 3, "the group is taken apart");
    let mut selected = w.state().selection().to_vec();
    selected.sort_unstable();
    assert_eq!(selected, ids[..2], "the members are selected");
    assert_eq!(w.state().session().revision(), before + 1, "one command");
    // Ctrl+Shift+G again with the two selected, then Ctrl+Shift+U.
    key(&mut w, Key::G, CTRL_SHIFT);
    assert_eq!(shape_ids(&w).len(), 2);
    key(&mut w, Key::U, CTRL_SHIFT);
    assert_eq!(shape_ids(&w).len(), 3, "Ctrl+Shift+U");
    // Undo, undo, undo, undo walks back to three plain shapes at their places.
    for _ in 0..4 {
        undo(&mut w);
    }
    assert_eq!(shape_ids(&w), ids);
    assert_eq!(centre_of(&w, ids[0]), (3.0, 6.0));
    assert_eq!(centre_of(&w, ids[1]), (7.0, 6.0));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A window command that cannot run says why: Group wants a shape, and no group alone (a member alone is grouped); Ungroup wants a group.
#[test]
fn group_and_ungroup_say_why_they_cannot_run() {
    let (mut w, ids) = three();
    assert_eq!(w.state().command_enabled("arrange.group"), Ok(()), "one rectangle can be grouped");
    assert_eq!(w.state().command_enabled("arrange.ungroup"), Err("no shape selected is a group".to_owned()));
    assert!(w.state().command_enabled("clipboard.copy").is_ok());
    assert_eq!(w.state().command_enabled("clipboard.paste"), Err("the clipboard is empty".to_owned()));
    assert!(w.state().command_enabled("clipboard.duplicate").is_ok());
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().command_enabled("arrange.group"), Err("nothing is selected".to_owned()));
    // The Rectangle and the Diamond in a group: the group alone is refused; one member of it alone is not, and neither is the group with the Ellipse.
    w.state_mut().select(&ids[..2]);
    w.rest();
    key(&mut w, Key::G, CTRL_SHIFT);
    let group = w.state().selection()[0];
    let by_itself = "a group is not grouped by itself: select another shape with it";
    assert_eq!(w.state().command_enabled("arrange.group"), Err(by_itself.to_owned()));
    w.state_mut().select(&ids[..1]);
    w.rest();
    assert_eq!(w.state().command_enabled("arrange.group"), Ok(()), "a member is grouped alone");
    w.state_mut().select(&[group, ids[2]]);
    w.rest();
    assert_eq!(w.state().command_enabled("arrange.group"), Ok(()));
    assert_eq!(w.state().ui_panics(), 0);
}

/// The members of the group `group` of the page on view.
fn members_of(w: &Window, group: u32) -> Vec<u32> {
    let doc = w.state().session().document().unwrap();
    let place = doc.find_shape(Owner::Page(page_id(w)), group).unwrap();
    doc.shape(&place).unwrap().children.iter().map(|s| s.id).collect()
}

/// Group renders live for one member of a group subselected; a click takes it out into a new group that holds it, just above the old one, and selects it, in one step.
#[test]
fn group_on_one_member_from_the_menu_makes_a_new_group_of_it_and_selects_it() {
    let (mut w, ids) = three();
    w.state_mut().select(&ids[..2]);
    w.rest();
    key(&mut w, Key::G, CTRL_SHIFT);
    let old = w.state().selection()[0];
    let steps = undo_len(&w);
    w.state_mut().select(&ids[..1]);
    w.rest();
    hit(&mut w, "ribbon.Home.ObjectsGroupMenu");
    assert!(enabled(&w, "menu.ObjectsGroup"), "one member selected");
    hit(&mut w, "menu.ObjectsGroup");
    let shapes = shape_ids(&w);
    assert_eq!(shapes.len(), 3, "the old group, the new group and the ellipse");
    let new = w.state().selection().to_vec();
    assert_eq!(new.len(), 1, "the new group is selected");
    assert!(shapes.contains(&new[0]) && new[0] != old && !ids.contains(&new[0]), "a new shape");
    assert_eq!(members_of(&w, new[0]), [ids[0]]);
    assert_eq!(members_of(&w, old), [ids[1]]);
    assert_eq!(undo_len(&w), steps + 1);
    assert_eq!(w.state().session().history().unwrap().next_undo_label(), Some("Group"));
    undo(&mut w);
    assert_eq!(members_of(&w, old), [ids[0], ids[1]]);
    assert_eq!(shape_ids(&w).len(), 2);
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- a group of one -------------------------------------------------------------------------------------------------------------------------

fn undo_len(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// The shape `inside` of `ids` was made a group of one: the page holds three shapes still, the new group is selected and holds `inside` alone, and it took one undo step.
fn assert_grouped_alone(w: &Window, ids: &[u32], inside: u32, steps_before: usize, how: &str) {
    let after = shape_ids(w);
    assert_eq!(after.len(), 3, "{how}: the rectangle is inside the group, and the other two shapes are beside it");
    assert!(!after.contains(&inside), "{how}");
    let selected = w.state().selection();
    assert_eq!(selected.len(), 1, "{how}: the group is selected");
    let group = selected[0];
    assert!(after.contains(&group) && !ids.contains(&group), "{how}: a new shape");
    let doc = w.state().session().document().unwrap();
    let place = doc.find_shape(Owner::Page(page_id(w)), group).unwrap();
    let members: Vec<u32> = doc.shape(&place).unwrap().children.iter().map(|s| s.id).collect();
    assert_eq!(members, [inside], "{how}: the group holds the rectangle");
    assert_eq!(undo_len(w), steps_before + 1, "{how}: one undo step");
    assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label()), Some("Group shapes"), "{how}");
}

/// Group renders live for one rectangle. The Home tab's Group menu groups it.
#[test]
fn group_is_live_for_one_rectangle_and_the_ribbon_makes_a_group_that_holds_it() {
    let (mut w, ids) = three();
    let steps = undo_len(&w);
    hit(&mut w, "ribbon.Home.ObjectsGroupMenu");
    assert!(enabled(&w, "menu.ObjectsGroup"), "one rectangle selected");
    assert!(!enabled(&w, "menu.ObjectsUngroup"), "and it is no group");
    hit(&mut w, "menu.ObjectsGroup");
    assert_grouped_alone(&w, &ids, ids[0], steps, "the ribbon");
    undo(&mut w);
    assert_eq!(shape_ids(&w), ids, "one undo gives the rectangle back");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The right-click menu's Group submenu groups one rectangle too.
#[test]
fn the_shape_menu_groups_one_rectangle() {
    let (mut w, ids) = three();
    let steps = undo_len(&w);
    let on_shape = at(&w, 3.0, 6.0);
    right_click(&mut w, on_shape);
    hit(&mut w, "menu.CanvasGroupMenu");
    assert!(enabled(&w, "menu.ObjectsGroup"));
    hit(&mut w, "menu.ObjectsGroup");
    assert_grouped_alone(&w, &ids, ids[0], steps, "the shape menu");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of Group for one rectangle, written to the folder `GROUP_SHOTS` names: the Group menu of the Home tab with one rectangle selected, the group it makes, and the
/// right-click menu's Group list. Not a test of anything.
#[test]
#[ignore = "writes pictures of Group for one rectangle to GROUP_SHOTS, for a person to look at"]
fn a_look_at_grouping_one_rectangle() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("GROUP_SHOTS").expect("GROUP_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    let textures = Textures::default();
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
    let mut w = crate::support::fast_window_with(app, [1280.0, 900.0], textures.clone());
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    three_shapes(&mut w);
    click_at(&mut w, 3.0, 6.0);
    let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{name}.png")), paint(w, &textures));
    hit(&mut w, "ribbon.Home.ObjectsGroupMenu");
    shot(&w, "menu-one-rectangle");
    hit(&mut w, "menu.ObjectsGroup");
    shot(&w, "after-group");
    undo(&mut w);
    click_at(&mut w, 3.0, 6.0);
    let on_shape = at(&w, 3.0, 6.0);
    right_click(&mut w, on_shape);
    hit(&mut w, "menu.CanvasGroupMenu");
    shot(&w, "shape-menu-one-rectangle");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Both of the reference's keys group one rectangle ("Ctrl+G or Ctrl+Shift+G").
#[test]
fn ctrl_g_and_ctrl_shift_g_group_one_rectangle() {
    for (name, modifiers) in [("Ctrl+Shift+G", CTRL_SHIFT), ("Ctrl+G", CTRL)] {
        let (mut w, ids) = three();
        let steps = undo_len(&w);
        key(&mut w, Key::G, modifiers);
        assert_grouped_alone(&w, &ids, ids[0], steps, name);
        // The key again does nothing: a group alone is not grouped.
        key(&mut w, Key::G, modifiers);
        assert_eq!(undo_len(&w), steps + 1, "{name}: no second step");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

// ---- Ctrl-drag ----------------------------------------------------------------------------------------------------------------------------------

/// A drag that begins with Ctrl held leaves the shape and makes a copy the drag's distance away, and selects the copy; one undo takes it away.
#[test]
fn a_ctrl_drag_copies_the_shape_and_leaves_the_original() {
    let (mut w, ids) = three();
    let revision = w.state().session().revision();
    drag_with(&mut w, (3.0, 6.0), (4.5, 5.0), CTRL);
    assert_eq!(shape_ids(&w).len(), 4, "a copy was made");
    assert_eq!(centre_of(&w, ids[0]), (3.0, 6.0), "the original did not move");
    let copy = *shape_ids(&w).last().unwrap();
    let (x, y) = centre_of(&w, copy);
    assert!(near(x, 4.5) && near(y, 5.0), "the copy is where a move would have put the shape, on the grid: ({x}, {y})");
    assert_eq!(w.state().selection(), [copy], "the copy is selected");
    assert_eq!(w.state().session().revision(), revision + 1, "one command");
    undo(&mut w);
    assert_eq!(shape_ids(&w), ids);
    // The clipboard was not used.
    assert!(w.state().session().clipboard().is_none());
}

/// Ctrl is looked at once, at the press: Ctrl pressed in the middle of a drag does not make it a copy, and Ctrl let go in the middle of
/// a copy-drag does not make it a move.
#[test]
fn ctrl_gained_or_lost_in_the_middle_of_a_drag_changes_nothing() {
    let (mut w, ids) = three();
    // Begun without Ctrl, Ctrl held for the second half: a move.
    let from = crate::editing::at(&w, 3.0, 6.0);
    // To (4.625, 5): the rectangle's middle on a line of the grid (an eighth of an inch apart at 100% on a new drawing).
    let to = crate::editing::at(&w, 4.625, 5.0);
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    for step in 1..=3 {
        move_to(&mut w, from + (to - from) * (step as f32 / 6.0));
    }
    hold(&mut w, CTRL);
    for step in 4..=6 {
        move_to(&mut w, from + (to - from) * (step as f32 / 6.0));
    }
    button(&mut w, to, false);
    hold(&mut w, Modifiers::NONE);
    w.rest();
    assert_eq!(shape_ids(&w), ids, "no copy: Ctrl was gained in the middle");
    assert!(near(centre_of(&w, ids[0]).0, 4.625) && near(centre_of(&w, ids[0]).1, 5.0), "the shape moved: {:?}", centre_of(&w, ids[0]));
    // Begun with Ctrl, let go for the second half: a copy.
    hold(&mut w, CTRL);
    let (from, to) = (crate::editing::at(&w, 4.625, 5.0), crate::editing::at(&w, 6.0, 4.0));
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    for step in 1..=3 {
        move_to(&mut w, from + (to - from) * (step as f32 / 6.0));
    }
    hold(&mut w, Modifiers::NONE);
    for step in 4..=6 {
        move_to(&mut w, from + (to - from) * (step as f32 / 6.0));
    }
    button(&mut w, to, false);
    w.rest();
    assert_eq!(shape_ids(&w).len(), 4, "a copy: Ctrl was held at the press");
    assert!(near(centre_of(&w, ids[0]).0, 4.625) && near(centre_of(&w, ids[0]).1, 5.0), "the original stayed");
}

/// A Ctrl-click, with no drag, still adds a shape to the selection and drops one from it; a Ctrl-drag of a shape that is selected with others copies them all.
#[test]
fn a_ctrl_click_still_toggles_and_a_ctrl_drag_copies_the_whole_selection() {
    let (mut w, ids) = three();
    click_with(&mut w, (7.0, 6.0), CTRL);
    assert_eq!(w.state().selection(), &ids[..2], "Ctrl-click adds");
    click_with(&mut w, (7.0, 6.0), CTRL);
    assert_eq!(w.state().selection(), &ids[..1], "and drops what is selected");
    click_with(&mut w, (7.0, 6.0), CTRL);
    assert_eq!(shape_ids(&w).len(), 3, "no copy was made by clicks");
    // Both selected: a Ctrl-drag by one of them copies both, a whole step away.
    drag_with(&mut w, (3.0, 6.0), (3.0, 4.0), CTRL);
    assert_eq!(shape_ids(&w).len(), 5, "two copies");
    let selected = w.state().selection().to_vec();
    assert_eq!(selected.len(), 2, "both copies are selected");
    assert!(
        near(centre_of(&w, selected[0]).1, 4.0) && near(centre_of(&w, selected[1]).1, 4.0),
        "{:?}",
        selected.iter().map(|id| centre_of(&w, *id)).collect::<Vec<_>>()
    );
    assert_eq!(centre_of(&w, ids[0]), (3.0, 6.0));
}

// ---- keys that belong to a text ----------------------------------------------------------------------------------------------------------------------

/// With the shape's text box open the clipboard keys, Ctrl+G and Ctrl+Shift+G are the box's: Ctrl+C and the copy event copy its text and not the shape,
/// and nothing runs on the drawing. (Ctrl+D is the exception: it ends the edit and duplicates the shape, `paste_duplicate.rs`.)
#[test]
fn the_clipboard_keys_leave_a_text_box_its_own_keys() {
    let (mut w, ids) = three();
    key(&mut w, Key::F2, Modifiers::NONE);
    assert!(w.state().window_state()["editingText"].as_bool().unwrap());
    type_text(&mut w, "abc");
    let revision = w.state().session().revision();
    for (k, mods) in [
        (Key::C, CTRL),
        (Key::X, CTRL),
        (Key::V, CTRL),
        (Key::G, CTRL),
        (Key::G, CTRL_SHIFT),
        (Key::U, CTRL_SHIFT),
        (Key::B, CTRL_SHIFT),
        (Key::I, CTRL_SHIFT),
    ] {
        key(&mut w, k, mods);
    }
    for event in [Event::Copy, Event::Cut, Event::Paste("zz".to_owned())] {
        w.input_mut().events.push(event);
        w.step();
        w.rest();
    }
    assert!(w.state().session().clipboard().is_none(), "the shape was not copied");
    assert_eq!(w.state().session().revision(), revision, "nothing ran on the drawing");
    assert_eq!(shape_ids(&w), ids);
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "the box is open");
    // The ribbon says why: the box holds a caret and no selected characters (the cut and the paste above), so Copy and Cut are quiet (`label_copy.rs` has the
    // selection's case).
    for name in ["Cut", "Copy"] {
        assert!(!enabled(&w, &format!("ribbon.Home.{name}")), "{name}");
    }
    assert_eq!(w.state().command_enabled("clipboard.copy"), Err("no text is selected in the open text box".to_owned()));
}

/// With a text box open, a caret and no selected characters in it, a program's Cut is refused in words: the box stays open, the shape and its
/// text stay, and neither the session's clipboard nor the system's takes anything.
#[test]
fn a_programs_cut_with_only_a_caret_in_the_text_box_is_refused() {
    let (mut w, ids) = three();
    let page = page_id(&w);
    run_command(&mut w, "shape.set_text", json!({"id": ids[0], "text": "typed words", "page": page}));
    run_command(&mut w, "window.editText", json!({"id": ids[0]}));
    key(&mut w, Key::End, Modifiers::NONE);
    assert_eq!(w.state().edited_text_selection(), Some((11, 11)), "a caret and no selected characters");
    let refused = w.state_mut().execute("clipboard.cut", &json!({})).unwrap_err();
    assert_eq!(refused, EngineError::BadParams { cmd: "clipboard.cut".to_owned(), msg: "no text is selected in the open text box".to_owned() });
    w.rest();
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "the box is still open");
    assert_eq!(shape_ids(&w), ids, "the shape was not cut");
    assert_eq!(w.state().selection(), &ids[..1], "the selection is unchanged");
    assert_eq!(labels_of(w.state().session().document().unwrap(), page, &[ids[0]]), "typed words");
    assert!(w.state().session().clipboard().is_none(), "nothing was cut");
    assert!(system_copies(&w).is_empty(), "nothing went to the system clipboard");
}

/// The same for Copy: a program's Copy with a caret and no selected characters in the open box is refused in words, and nothing is copied.
#[test]
fn a_programs_copy_with_only_a_caret_in_the_text_box_is_refused() {
    let (mut w, ids) = three();
    let page = page_id(&w);
    run_command(&mut w, "shape.set_text", json!({"id": ids[0], "text": "typed words", "page": page}));
    run_command(&mut w, "window.editText", json!({"id": ids[0]}));
    key(&mut w, Key::End, Modifiers::NONE);
    assert_eq!(w.state().edited_text_selection(), Some((11, 11)), "a caret and no selected characters");
    let refused = w.state_mut().execute("clipboard.copy", &json!({})).unwrap_err();
    assert_eq!(refused, EngineError::BadParams { cmd: "clipboard.copy".to_owned(), msg: "no text is selected in the open text box".to_owned() });
    w.rest();
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "the box is still open");
    assert_eq!(shape_ids(&w), ids, "the shape is unchanged");
    assert_eq!(w.state().selection(), &ids[..1], "the selection is unchanged");
    assert_eq!(labels_of(w.state().session().document().unwrap(), page, &[ids[0]]), "typed words");
    assert!(w.state().session().clipboard().is_none(), "nothing was copied");
    assert!(system_copies(&w).is_empty(), "nothing went to the system clipboard");
}

/// With characters selected in the open box, a program's Cut still cuts only those characters, and the box stays open.
#[test]
fn a_programs_cut_of_characters_in_the_text_box_cuts_only_them() {
    let (mut w, ids) = three();
    let page = page_id(&w);
    run_command(&mut w, "shape.set_text", json!({"id": ids[0], "text": "abc", "page": page}));
    run_command(&mut w, "window.editText", json!({"id": ids[0]}));
    key(&mut w, Key::Home, Modifiers::NONE);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    key(&mut w, Key::ArrowRight, Modifiers::SHIFT);
    assert_eq!(w.state().edited_text_selection(), Some((1, 2)), "the second character is selected");
    w.state_mut().execute("clipboard.cut", &json!({})).unwrap();
    w.rest();
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "the box is still open");
    assert_eq!(w.state().edited_text(), Some("ac"), "only the selected character went");
    assert_eq!(shape_ids(&w), ids, "the shape stays");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!w.state().window_state()["editingText"].as_bool().unwrap());
    assert_eq!(labels_of(w.state().session().document().unwrap(), page, &[ids[0]]), "ac", "the cut is what the shape keeps");
}

/// A text field that is not the shape's box keeps its keys as well: with the Font list's box focused, Ctrl+C, Ctrl+D and the copy event leave the drawing alone.
#[test]
fn another_text_field_keeps_the_clipboard_keys_too() {
    let scan: diacraft_ui_egui::font_list::Scan = std::sync::Arc::new(|| vec!["Test Sans".to_owned()]);
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_font_scan(scan));
    let ids = three_shapes(&mut w);
    click_at(&mut w, 3.0, 6.0);
    hit(&mut w, "ribbon.Home.Font");
    assert!(w.state().element("font.filter").is_some(), "the Font list is open");
    let revision = w.state().session().revision();
    key(&mut w, Key::C, CTRL);
    key(&mut w, Key::D, CTRL);
    key(&mut w, Key::G, CTRL_SHIFT);
    w.input_mut().events.push(Event::Copy);
    w.step();
    w.rest();
    assert!(w.state().session().clipboard().is_none());
    assert_eq!(w.state().session().revision(), revision);
    assert_eq!(shape_ids(&w), ids);
}

// ---- the system clipboard -----------------------------------------------------------------------------------------------------------------------------

/// Copy puts the text of the shapes' labels on the system clipboard (egui carries text or an image, one of them): one shape to a line; a copy of shapes
/// with no text leaves the system clipboard alone.
#[test]
fn copy_puts_the_text_of_the_labels_on_the_system_clipboard() {
    let (mut w, ids) = three();
    // No text on the rectangle: nothing goes to the system clipboard.
    w.input_mut().events.push(Event::Key { key: Key::C, physical_key: None, pressed: true, repeat: false, modifiers: CTRL });
    w.step();
    assert!(system_copies(&w).is_empty(), "no label: {:?}", system_copies(&w));
    w.rest();
    // Two labelled shapes: the text of both, in the order selected.
    let page = page_id(&w);
    run_command(&mut w, "shape.set_text", json!({"id": ids[0], "text": "Start", "page": page}));
    run_command(&mut w, "shape.set_text", json!({"id": ids[1], "text": "Is it ready?", "page": page}));
    click_at(&mut w, 7.0, 6.0);
    click_with(&mut w, (3.0, 6.0), Modifiers::SHIFT);
    assert_eq!(w.state().selection(), [ids[1], ids[0]]);
    w.input_mut().events.push(Event::Key { key: Key::C, physical_key: None, pressed: true, repeat: false, modifiers: CTRL });
    w.step();
    assert_eq!(system_copies(&w), ["Is it ready?\nStart"]);
    w.rest();
    // Cut sends the text too, and the shapes go.
    w.input_mut().events.push(Event::Key { key: Key::X, physical_key: None, pressed: true, repeat: false, modifiers: CTRL });
    w.step();
    assert_eq!(system_copies(&w), ["Is it ready?\nStart"]);
    w.rest();
    assert_eq!(shape_ids(&w), ids[2..]);
    // The text of a group's members comes after the group's own.
    let doc = w.state().session().document().unwrap();
    assert_eq!(labels_of(doc, page_id(&w), &[ids[2]]), "", "no text on the ellipse");
    assert_eq!(labels_of(doc, page_id(&w), &[999]), "", "no such shape");
}

// ---- the text a shape shows from its master ------------------------------------------------------------------------------------------------------------

/// The frame cells a built shape needs to be selected, copied and drawn.
fn placed(shape: ShapeBuilder, x: &str) -> ShapeBuilder {
    shape.cell("PinX", x).cell("PinY", "5").cell("Width", "1").cell("Height", "0.5")
}

fn chars(text: &str) -> TextPart {
    TextPart::Chars(Arc::from(text))
}

/// Masters that show text (a field in one, none but markers in another, a group with a nested group) and a page of shapes that show it, override it, empty it or have none.
///
/// Page shape 1 shows its master's text, 2 holds its own, 3 holds an empty text of its own, 4 has no master and no text, 5 is an instance of a master with markers only, and
/// 10 is an instance of the group master: members 11 and 13 (in the nested group 12) show their master's, 14 holds its own and 15 holds an empty text.
fn labelled_page() -> Document {
    let field = vec![TextPart::Cp(0), chars("  Field: "), TextPart::Fld { ix: 0, text: Arc::from("7") }, chars("  \n")];
    let deep = ShapeBuilder::new(7).group().child(ShapeBuilder::new(9).text("Deepest"));
    let group_master = ShapeBuilder::new(5)
        .group()
        .text("Group label")
        .child(ShapeBuilder::new(6).text("First"))
        .child(deep)
        .child(ShapeBuilder::new(8).text("Last"));
    let nested = ShapeBuilder::new(12).master_shape(7).group().child(ShapeBuilder::new(13).master_shape(9));
    let group = ShapeBuilder::new(10)
        .master(2)
        .group()
        .child(ShapeBuilder::new(11).master_shape(6))
        .child(nested)
        .child(ShapeBuilder::new(14).master_shape(8).text("Own last"))
        .child(ShapeBuilder::new(15).master_shape(6).text_parts(Vec::new()));
    let page = PageBuilder::new()
        .shape(placed(ShapeBuilder::new(1).master(1), "1"))
        .shape(placed(ShapeBuilder::new(2).master(1).text("Local"), "2"))
        .shape(placed(ShapeBuilder::new(3).master(1).text_parts(Vec::new()), "3"))
        .shape(placed(ShapeBuilder::new(4), "4"))
        .shape(placed(ShapeBuilder::new(5).master(3), "5"))
        .shape(placed(group, "7"));
    DocBuilder::new()
        .master(1, MasterBuilder::new().shape(ShapeBuilder::new(5).text_parts(field)))
        .master(2, MasterBuilder::new().shape(group_master))
        .master(3, MasterBuilder::new().shape(ShapeBuilder::new(5).text_parts(vec![TextPart::Cp(0), TextPart::Pp(0)])))
        .page(1, page)
        .build()
}

/// A window on the drawing `built`.
fn window_showing(built: Document) -> Window {
    window_showing_with(built, |app| app)
}

fn window_showing_with(built: Document, make: impl FnOnce(DiacraftApp) -> DiacraftApp) -> Window {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session
        .edit("build", |d| {
            *d = built;
            Ok(())
        })
        .unwrap();
    let mut w = fast_window(make(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer())), [1280.0, 900.0]);
    w.rest();
    w
}

fn select_shapes(w: &mut Window, ids: &[u32]) {
    run_command(w, "edit.select", json!({"ids": ids}));
    assert_eq!(w.state().selection(), ids, "the shapes are selected in the order asked");
}

/// What egui is asked to put on the system clipboard when the event `event` (what a desktop sends for Ctrl+C or Ctrl+X) comes.
fn copied_by(w: &mut Window, event: Event) -> Vec<String> {
    w.input_mut().events.push(event);
    w.step();
    let copies = system_copies(w);
    w.rest();
    copies
}

/// A shape that shows its master's text puts that text on the system clipboard, by the event a desktop sends for Ctrl+C and by the key; the engine's clipboard holds the shape as before.
#[test]
fn copy_puts_the_text_a_shape_shows_from_its_master_on_the_system_clipboard() {
    let mut w = window_showing(labelled_page());
    select_shapes(&mut w, &[1]);
    assert_eq!(copied_by(&mut w, Event::Copy), ["Field: 7"], "the field's result is part of the label, and the ends are trimmed");
    assert!(w.state().session().clipboard().is_some_and(|c| c.len() == 1), "the shape is on the session's clipboard");
    let by_key = Event::Key { key: Key::C, physical_key: None, pressed: true, repeat: false, modifiers: CTRL };
    assert_eq!(copied_by(&mut w, by_key), ["Field: 7"], "Ctrl+C as a key");
    // The pasted copy is an instance of the same master and shows the same text.
    key(&mut w, Key::V, CTRL);
    let pasted = *shape_ids(&w).last().unwrap();
    assert_eq!(w.state().selection(), [pasted]);
    assert_eq!(copied_by(&mut w, Event::Copy), ["Field: 7"]);
    // A cut says what a copy says.
    select_shapes(&mut w, &[1]);
    assert_eq!(copied_by(&mut w, Event::Cut), ["Field: 7"]);
    assert!(!shape_ids(&w).contains(&1), "and the shape goes");
}

/// A member shows what the editor opens on, and a UML Class copied as a whole puts its compartments' placeholders and its name there, members in order.
#[test]
fn copy_of_a_dropped_uml_class_gives_the_text_its_members_show() {
    let _legacy = diacraft_engine::stencil::synthetic::legacy::install();
    let mut w = edit_window([1280.0, 900.0]);
    let page = page_id(&w);
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": "legacy.uml-class.class", "page": page, "x": 4.0, "y": 6.0})).unwrap();
    w.rest();
    let class = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    let attributes = {
        let doc = w.state().session().document().unwrap();
        let at = doc.find_shape(Owner::Page(page), class).unwrap();
        doc.shape(&at).unwrap().children.iter().nth(1).map(|m| m.id).unwrap()
    };
    // What the person sees and edits: the member holds no text of its own, and the box opens on the master's.
    select_shapes(&mut w, &[attributes]);
    key(&mut w, Key::F2, Modifiers::NONE);
    assert_eq!(w.state().edited_text(), Some("+ attribute : Type"));
    key(&mut w, Key::Escape, Modifiers::NONE);
    select_shapes(&mut w, &[class]);
    assert_eq!(copied_by(&mut w, Event::Copy), ["+ operation()\n+ attribute : Type\nClass"]);
    assert!(w.state().session().clipboard().is_some_and(|c| c.len() == 1));
}

/// A selection of several shapes gives, in the order selected, a line for each shape that shows a text, a group's own ahead of its members' and a member inside a member where it
/// stands. A shape's own text wins over its master's, an empty one shows none, and a shape with nothing to show adds no line.
#[test]
fn the_labels_follow_the_selection_and_each_shapes_own_text_over_its_masters() {
    let mut w = window_showing(labelled_page());
    select_shapes(&mut w, &[10, 3, 2, 4, 5, 1]);
    assert_eq!(copied_by(&mut w, Event::Copy), ["Group label\nFirst\nDeepest\nOwn last\nLocal\nField: 7"]);
}

/// Shapes that show nothing (an empty text of their own, no text and no master, a master with markers only) leave the system clipboard alone, and are still copied.
#[test]
fn copy_of_shapes_that_show_no_text_leaves_the_system_clipboard_alone() {
    let mut w = window_showing(labelled_page());
    select_shapes(&mut w, &[3, 4, 5]);
    assert!(copied_by(&mut w, Event::Copy).is_empty());
    assert!(w.state().session().clipboard().is_some_and(|c| c.len() == 3));
    key(&mut w, Key::V, CTRL);
    assert_eq!(shape_ids(&w).len(), 9, "the three shapes were pasted");
}

// ---- the host's system clipboard -------------------------------------------------------------------------------------------------------------

/// A system clipboard of the tests' own, put in the place of the desktop's: the formats and the text of each item it was handed, and whether it takes them.
#[derive(Default)]
struct Handed {
    items: Vec<(Vec<Format>, String)>,
    refuse: bool,
    /// Whether the window let the host's clipboard go.
    dropped: bool,
}

struct Host(Arc<Mutex<Handed>>);

impl Drop for Host {
    fn drop(&mut self) {
        self.0.lock().unwrap().dropped = true;
    }
}

impl SystemClipboard for Host {
    fn put(&mut self, mut item: Item, _wake: Wake) -> Put {
        let formats = item.formats();
        let text = item.fetch(&Format::Text, Instant::now() + Duration::from_secs(5)).unwrap().map(|b| String::from_utf8(b.to_vec()).unwrap());
        let mut handed = self.0.lock().unwrap();
        handed.items.push((formats.clone(), text.unwrap_or_default()));
        if handed.refuse { Put::Failed("no system clipboard".to_owned()) } else { Put::Done(Written { offered: formats, left_out: Vec::new() }) }
    }

    fn read_shapes(&mut self, _trust_own: bool, _wake: Wake) -> Option<Box<dyn PendingOffer>> {
        None
    }
}

/// A window on [`labelled_page`] whose system clipboard is the tests' own, which takes what it is handed unless `refuse`.
fn hosted(refuse: bool) -> (Window, Arc<Mutex<Handed>>) {
    let handed = Arc::new(Mutex::new(Handed { refuse, ..Handed::default() }));
    let host = Host(Arc::clone(&handed));
    let w = window_showing_with(labelled_page(), |app| app.with_system_clipboard(Box::new(host)));
    (w, handed)
}

fn handed_texts(handed: &Arc<Mutex<Handed>>) -> Vec<String> {
    handed.lock().unwrap().items.iter().map(|(_, text)| text.clone()).collect()
}

/// A copy and a cut, by the events a desktop sends and by the key, hand one item with the shapes and no plain text to the host's clipboard, and egui is asked
/// for nothing: egui's text alone would take the clipboard from the item.
#[test]
fn a_copy_or_a_cut_hands_the_shapes_to_the_hosts_clipboard_and_not_to_egui() {
    let (mut w, handed) = hosted(false);
    select_shapes(&mut w, &[1]);
    assert!(copied_by(&mut w, Event::Copy).is_empty());
    let by_key = Event::Key { key: Key::C, physical_key: None, pressed: true, repeat: false, modifiers: CTRL };
    assert!(copied_by(&mut w, by_key).is_empty());
    assert!(copied_by(&mut w, Event::Cut).is_empty());
    assert_eq!(handed.lock().unwrap().items.len(), 3, "the copy, the key and the cut each hand the host one item");
    assert!(handed_texts(&handed).iter().all(String::is_empty), "a copy that holds shapes offers no plain text");
    let own = [shapes_format().unwrap(), web_map_format().unwrap(), web_data_format(0).unwrap()];
    assert!(
        handed
            .lock()
            .unwrap()
            .items
            .iter()
            .all(|(formats, _)| formats.starts_with(&own) && formats.contains(&Format::Png) && !formats.contains(&Format::Text)),
        "the shapes first and the pictures (`clipboard_picture.rs`), and no plain text"
    );
    assert!(w.state().session().clipboard().is_some_and(|c| c.len() == 1), "and the session's clipboard holds the shape");
}

/// A host that cannot take the item (no display, a compositor without the protocol, a program that holds the clipboard) leaves the labels to egui, as before.
#[test]
fn a_copy_the_hosts_clipboard_cannot_take_goes_through_egui() {
    let (mut w, handed) = hosted(true);
    select_shapes(&mut w, &[1]);
    assert_eq!(copied_by(&mut w, Event::Copy), ["Field: 7"]);
    assert!(handed_texts(&handed).iter().all(String::is_empty), "the item had no plain text");
    select_shapes(&mut w, &[1]);
    assert_eq!(copied_by(&mut w, Event::Cut), ["Field: 7"]);
}

/// A copy of shapes that show no text puts the shapes on the host's clipboard and no text, and nothing on egui's.
#[test]
fn a_copy_of_shapes_with_no_text_puts_the_shapes_and_no_text() {
    let (mut w, handed) = hosted(false);
    select_shapes(&mut w, &[3, 4, 5]);
    assert!(copied_by(&mut w, Event::Copy).is_empty());
    let held = handed.lock().unwrap();
    assert_eq!(held.items.len(), 1);
    assert!(held.items[0].0.contains(&shapes_format().unwrap()) && !held.items[0].0.contains(&Format::Text), "{:?}", held.items[0].0);
}

/// With the shape's text box open, a copy is the box's own characters and never the shape: the host's clipboard gets them as rich and plain text ( `label_copy.rs`),
/// and egui is asked for nothing.
#[test]
fn a_text_box_copies_its_own_characters_and_never_the_shape() {
    let (mut w, handed) = hosted(false);
    select_shapes(&mut w, &[2]);
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "typed");
    key(&mut w, Key::A, CTRL);
    assert!(copied_by(&mut w, Event::Copy).is_empty());
    let texts = handed_texts(&handed);
    assert!(texts.len() == 1 && texts[0].contains("typed"), "{texts:?}");
    let formats = handed.lock().unwrap().items[0].0.clone();
    assert!(formats.len() == 2 && formats[1] == Format::Text && !formats.contains(&shapes_format().unwrap()), "{formats:?}");
}

/// A closing window lets the host's clipboard go, so that the desktop can hand over what it holds before the program ends; it is not left to the end of the process.
#[test]
fn closing_the_window_lets_the_hosts_clipboard_go() {
    let (mut w, handed) = hosted(false);
    select_shapes(&mut w, &[1]);
    copied_by(&mut w, Event::Copy);
    assert!(!handed.lock().unwrap().dropped);
    eframe::App::on_exit(w.state_mut());
    assert!(handed.lock().unwrap().dropped);
}

/// A page of `count` instances of a master that shows `text`, with the `ID`s 1 to `count`.
fn instances_of(text: &str, count: u32) -> Document {
    let mut page = PageBuilder::new();
    for id in 1..=count {
        page = page.shape(ShapeBuilder::new(id).master(1));
    }
    DocBuilder::new().master(1, MasterBuilder::new().shape(ShapeBuilder::new(5).text(text))).page(1, page).build()
}

/// The labels of the shapes of [`instances_of`] with the `ID`s 1 to `count`.
fn labels_of_instances(doc: &Document, count: u32) -> String {
    let ids: Vec<u32> = (1..=count).collect();
    labels_of(doc, 1, &ids)
}

/// The bounds hold for text that comes from a master as they do for a shape's own: 2,000 shapes, 100,000 characters, and a bounded amount of text read, since the shapes share the
/// master's text and what they show is not bounded by what the file holds.
#[test]
fn the_labels_are_bounded_in_shapes_in_characters_and_in_the_text_read() {
    let many = instances_of("ab", 2_001);
    let out = labels_of_instances(&many, 2_001);
    assert_eq!(out.lines().count(), 2_000, "2,000 shapes at most");
    assert!(out.lines().all(|line| line == "ab"));
    let long = instances_of(&"a".repeat(60_000), 3);
    let out = labels_of_instances(&long, 3);
    assert_eq!(out.chars().count(), 100_000, "100,000 characters at most");
    assert_eq!(out, format!("{}\n{}", "a".repeat(60_000), "a".repeat(39_999)));
    // Each shape shows `x` after 200,000 spaces: read whole for all 2,000 it is 400 million characters.
    let blank = instances_of(&format!("{}x", " ".repeat(200_000)), 2_000);
    let out = labels_of_instances(&blank, 2_000);
    assert!(!out.is_empty() && out.lines().all(|line| line == "x"), "{out:?}");
    assert!(out.lines().count() < 10, "the reading stops after a few shapes: {} lines", out.lines().count());
}

/// A group of `members` shapes that each show the text of one member of its master.
fn wide_group(members: u32) -> Document {
    let master = ShapeBuilder::new(5).group().child(ShapeBuilder::new(6).text("m"));
    let mut group = ShapeBuilder::new(1).master(1).group();
    for id in 2..=members + 1 {
        group = group.child(ShapeBuilder::new(id).master_shape(6));
    }
    DocBuilder::new().master(1, MasterBuilder::new().shape(master)).page(1, PageBuilder::new().shape(group)).build()
}

/// Resolving the members' text costs a look-up in what the master's shapes are mapped by once, not a map or a search of the page for each member.
#[test]
fn the_members_of_a_group_are_resolved_without_a_search_for_each() {
    let cost = |members: u32| {
        let doc = wide_group(members);
        diacraft_doc::work::reset();
        let out = labels_of(&doc, 1, &[1]);
        assert_eq!(out.lines().count(), members as usize);
        (diacraft_doc::work::resolver_builds(), diacraft_doc::work::finds_visited())
    };
    let (few, many) = (cost(20), cost(400));
    assert_eq!(few, many, "(maps built, shapes visited by a search) does not grow with the members");
    assert_eq!(many.1, 1, "one search, for the selected group");
    assert!(many.0 <= 8, "a few maps: {}", many.0);
}

// ---- the context menu ---------------------------------------------------------------------------------------------------------------------------------

/// A right click selects the shape under it when it is not selected, opens the menu, and Paste there puts the middle of the copies at the click.
#[test]
fn the_context_menu_pastes_at_the_click() {
    let (mut w, ids) = three();
    key(&mut w, Key::C, CTRL);
    // Right click on the diamond: it becomes the selection, and the menu opens.
    let on_diamond = crate::editing::at(&w, 7.0, 6.0);
    right_click(&mut w, on_diamond);
    assert_eq!(w.state().selection(), [ids[1]], "the shape under the click is selected");
    for name in ["Cut", "Copy", "Paste", "Duplicate", "GroupMenu"] {
        assert!(w.state().element(&format!("menu.Canvas{name}")).is_some(), "{name} is in the menu");
    }
    assert!(enabled(&w, "menu.CanvasPaste") && enabled(&w, "menu.CanvasCopy") && enabled(&w, "menu.CanvasDuplicate"));
    assert!(enabled(&w, "menu.CanvasGroupMenu"), "one shape can be grouped, so the Group menu applies");
    // Close it, and right click on bare page: Paste there.
    key(&mut w, Key::Escape, Modifiers::NONE);
    let bare = crate::editing::at(&w, 8.5, 2.5);
    right_click(&mut w, bare);
    hit(&mut w, "menu.CanvasPaste");
    assert_eq!(shape_ids(&w).len(), 4);
    let pasted = *shape_ids(&w).last().unwrap();
    let (x, y) = centre_of(&w, pasted);
    assert!(near(x, 8.5) && near(y, 2.5) || (x - 8.5).abs() < 0.02 && (y - 2.5).abs() < 0.02, "the middle of the copy is at the click: ({x}, {y})");
    assert_eq!(w.state().selection(), [pasted]);
    undo(&mut w);
    assert_eq!(shape_ids(&w), ids);
}

// ---- another page -------------------------------------------------------------------------------------------------------------------------------

/// Paste goes onto the page on view: the first paste on another page is where the shapes were.
#[test]
fn paste_goes_onto_the_page_on_view() {
    let (mut w, ids) = three();
    key(&mut w, Key::C, CTRL);
    run_command(&mut w, "page.add", json!({}));
    let pages: Vec<u32> = w.state().session().document().unwrap().pages.iter().map(|p| p.id).collect();
    assert_eq!(pages.len(), 2);
    run_command(&mut w, "page.select", json!({"id": pages[1]}));
    key(&mut w, Key::V, CTRL);
    let doc = w.state().session().document().unwrap();
    assert_eq!(doc.page(pages[1]).unwrap().shapes.len(), 1, "the copy is on the second page");
    assert_eq!(doc.page(pages[0]).unwrap().shapes.len(), 3, "and the first is as it was");
    let id = doc.page(pages[1]).unwrap().shapes.iter().next().unwrap().id;
    assert_eq!(w.state().selection(), [id]);
    let f = shape_frame(doc, pages[1], id).unwrap();
    assert!(near(f.x + f.width / 2.0, 3.0) && near(f.y + f.height / 2.0, 6.0), "where the original was: {f:?}");
    let _ = ids;
}

// ---- Copy as a diagram ---------------------------------------------------------------------------------------------------------

/// `text` with its `%XX` escapes decoded, as the reader decodes a copy.
fn uri_decoded(text: &str) -> String {
    let (bytes, mut out, mut at) = (text.as_bytes(), Vec::new(), 0);
    while at < bytes.len() {
        if bytes[at] == b'%' {
            out.push(u8::from_str_radix(&text[at + 1..at + 3], 16).unwrap());
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(out).unwrap()
}

/// The right-click menu of a shape and of a connector offers Copy as a diagram after Copy; it hands the host's clipboard one item of text alone, the model
/// percent-encoded, and leaves the session's copy and the drawing as they were.
#[test]
fn copy_as_a_diagram_on_the_right_click_menu_hands_the_host_the_text_alone() {
    let (mut w, handed) = hosted(false);
    let before = w.state().session().document().cloned();
    select_shapes(&mut w, &[1]);
    let on_shape = {
        let (x, y) = centre_of(&w, 1);
        crate::editing::at(&w, x, y)
    };
    right_click(&mut w, on_shape);
    assert!(enabled(&w, "menu.CanvasCopyDrawio"), "the row is in the shape's menu and can run");
    let copy = w.state().element("menu.CanvasCopy").unwrap().rect;
    let row = w.state().element("menu.CanvasCopyDrawio").unwrap().rect;
    assert!(row.top() >= copy.bottom() - 1.0, "it comes after Copy");
    hit(&mut w, "menu.CanvasCopyDrawio");
    let items = handed.lock().unwrap().items.clone();
    assert_eq!(items.len(), 1, "one item");
    let (formats, text) = &items[0];
    assert_eq!(formats, &vec![Format::Text], "text alone, as the editor's own copy");
    assert!(text.starts_with("%3CmxGraphModel%3E%3Croot%3E"), "{}", &text[..text.len().min(60)]);
    let xml = uri_decoded(text);
    assert!(xml.contains("Field: 7"), "the shape's label: {xml}");
    assert!(w.state().session().clipboard().is_none(), "the session's copy is not changed");
    assert_eq!(w.state().session().document().cloned(), before, "nor the drawing");
}

/// With no host, the text goes through egui; with nothing selected the page on view is copied; with an empty page the command cannot run.
#[test]
fn copy_as_a_diagram_with_no_host_goes_through_egui_and_takes_the_page_with_nothing_selected() {
    let (mut w, _) = three();
    run_command(&mut w, "edit.select", json!({"ids": []}));
    w.state_mut().execute("clipboard.copyDrawio", &json!({})).unwrap();
    w.step();
    let copies = system_copies(&w);
    w.rest();
    assert_eq!(copies.len(), 1, "{copies:?}");
    let xml = uri_decoded(&copies[0]);
    assert_eq!(xml.matches("vertex=\"1\"").count(), 3, "the three shapes of the page: {xml}");
    let mut empty = edit_window([1280.0, 900.0]);
    let refused = empty.state_mut().execute("clipboard.copyDrawio", &json!({})).unwrap_err().to_string();
    assert!(refused.contains("nothing is selected"), "{refused}");
}

/// A picture of the right-click menu with Copy as a diagram, written to the folder `CLIP_DRAWIO_DUMP` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes a picture of the menu to CLIP_DRAWIO_DUMP, for a person to look at"]
fn a_look_at_the_menu() {
    let dir = std::path::PathBuf::from(std::env::var_os("CLIP_DRAWIO_DUMP").expect("CLIP_DRAWIO_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = crate::stencils::Textures::default();
        let mut session = Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
        let mut w = egui_kittest::Harness::builder()
            .with_size([1000.0, 700.0])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| {
                app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
            });
        w.rest();
        run_command(&mut w, "window.theme", json!({ "theme": theme }));
        run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0}));
        let (x, y) = centre_of(&w, 1);
        let at = crate::editing::at(&w, x, y);
        right_click(&mut w, at);
        crate::stencils::save_png(&dir.join(format!("menu-{theme}.png")), crate::stencils::paint(&w, &textures));
    }
}

// ---- a paste after a click on empty paper (census) -------------------------------------------------------

/// The three shapes with the rectangle at (3, 6) selected and copied by Ctrl+C. The window's page is 11 by 8.5 inches, empty at (9, 1).
fn three_copied() -> (Window, Vec<u32>) {
    let (mut w, ids) = three();
    key(&mut w, Key::C, CTRL);
    (w, ids)
}

fn newest(w: &Window) -> u32 {
    *shape_ids(w).last().unwrap()
}

/// A place the pointer cannot be exactly on: a click's point comes back through the screen's pixels.
fn at_click(w: &Window, id: u32, (x, y): (f64, f64)) -> bool {
    let (a, b) = centre_of(w, id);
    (a - x).abs() < 0.02 && (b - y).abs() < 0.02
}

/// The newest shape stands the paste's `steps` steps right and down of the rectangle at (3, 6): the paste took no click.
fn assert_stepped_from_the_original(w: &Window, what: &str, steps: f64) {
    let on = steps * page_step(w);
    let id = newest(w);
    assert!(at_middle(w, id, (3.0 + on, 6.0 - on)), "{what}: {:?}, want {steps} steps from (3, 6)", centre_of(w, id));
}

/// Copy, click empty paper, move the pointer away, scroll and zoom, Ctrl+V: the copy's middle is at the click. A second Ctrl+V steps from that copy.
#[test]
fn v12_a_paste_after_a_click_on_empty_paper_lands_at_the_click() {
    let (mut w, ids) = three_copied();
    click_at(&mut w, 9.0, 1.0);
    assert!(w.state().selection().is_empty(), "the click on empty paper dropped the selection");
    let away = crate::editing::at(&w, 1.5, 7.5);
    move_to(&mut w, away);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 80}));
    run_command(&mut w, "view.pan", json!({"dx": 40.0, "dy": -20.0}));
    key(&mut w, Key::V, CTRL);
    let pasted = newest(&w);
    assert!(!ids.contains(&pasted));
    assert!(at_click(&w, pasted, (9.0, 1.0)), "at the click: {:?}", centre_of(&w, pasted));
    assert_eq!(w.state().selection(), [pasted]);
    assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label()), Some("Paste"), "one step named Paste");
    // The click served one paste: with the copy selected, the next Ctrl+V takes no click and goes a step right and down of the click's copy.
    key(&mut w, Key::V, CTRL);
    let (at, step) = (centre_of(&w, pasted), page_step(&w));
    assert!(at_middle(&w, newest(&w), (at.0 + step, at.1 - step)), "a step from the copy before: {:?} from {at:?}", centre_of(&w, newest(&w)));
}

/// V13 (census): on A4 landscape, a rectangle with its pin at (90, 140) mm copied, empty paper clicked at (240, 60) mm, then Ctrl+V three times: the
/// copies stand at the click and a step of 8.91 mm right and down of the one before, each selected after its paste.
#[test]
fn v13_three_ctrl_v_after_a_click_go_to_the_click_and_step_on_from_it() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "page.size", json!({"preset": "a4"}));
    run_command(&mut w, "page.orientation", json!({"orientation": "landscape"}));
    let mm = |v: f64| v / 25.4;
    let id = legacy_drop(&mut w, "rectangle", mm(90.0), mm(140.0));
    click_at(&mut w, mm(90.0), mm(140.0));
    assert_eq!(w.state().selection(), [id]);
    key(&mut w, Key::C, CTRL);
    click_at(&mut w, mm(240.0), mm(60.0));
    let mut made = Vec::new();
    for _ in 0..3 {
        key(&mut w, Key::V, CTRL);
        assert_eq!(w.state().selection(), [newest(&w)], "each paste selects its copy");
        made.push(newest(&w));
    }
    for (id, want) in made.iter().zip([(240.0, 60.0), (248.91, 51.09), (257.82, 42.18)]) {
        let (x, y) = centre_of(&w, *id);
        assert!((x - mm(want.0)).abs() < 0.02 && (y - mm(want.1)).abs() < 0.02, "shape {id} at ({}, {}) mm, want {want:?}", x * 25.4, y * 25.4);
    }
    assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label()), Some("Paste"));
    for left in [[id, made[0], made[1]].as_slice(), &[id, made[0]], &[id]] {
        undo(&mut w);
        assert_eq!(shape_ids(&w), left, "three undo steps take the copies away in order");
    }
}

/// V14 (census (c)): Copy, Ctrl+V, click the original again, Ctrl+V: the second copy stands one step from the original too, not two. The copy before it, selected,
/// still gives the step on from it.
#[test]
fn v14_a_paste_with_the_original_selected_again_steps_from_the_original() {
    let (mut w, ids) = three_copied();
    key(&mut w, Key::V, CTRL);
    let first = newest(&w);
    assert_stepped_from_the_original(&w, "the first paste", 1.0);
    assert_eq!(w.state().selection(), [first], "the paste selects its copy");
    // The rectangle is 1.5 by 1 inch at (3, 6): its top left corner is clear of the copy, which stands a step right and down of it.
    click_at(&mut w, 2.4, 6.4);
    assert_eq!(w.state().selection(), &ids[..1], "the original is selected again");
    key(&mut w, Key::V, CTRL);
    let second = newest(&w);
    assert_ne!(second, first);
    assert_stepped_from_the_original(&w, "the second paste, the original selected", 1.0);
    assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label()), Some("Paste"), "one step named Paste");
    // The second copy is selected: the next Ctrl+V goes a step on from it.
    key(&mut w, Key::V, CTRL);
    assert_stepped_from_the_original(&w, "the third paste, the copy before it selected", 2.0);
    for left in [3_usize + 2, 3 + 1, 3] {
        undo(&mut w);
        assert_eq!(shape_ids(&w).len(), left, "one undo step per paste");
    }
}

/// The ribbon's Paste sends the selection too.
#[test]
fn v14_the_ribbons_paste_with_the_original_selected_steps_from_the_original() {
    let (mut w, ids) = three_copied();
    press(&mut w, "ribbon.Home.PasteMenu.main");
    w.rest();
    click_at(&mut w, 2.4, 6.4);
    assert_eq!(w.state().selection(), &ids[..1]);
    press(&mut w, "ribbon.Home.PasteMenu.main");
    w.rest();
    assert_stepped_from_the_original(&w, "the ribbon's second paste, the original selected", 1.0);
}

/// Anything but the originals selected leaves the step as it was: another shape selected, or the originals with another.
#[test]
fn v14_another_selection_leaves_the_step_on_from_the_paste_before() {
    let (mut w, ids) = three_copied();
    key(&mut w, Key::V, CTRL);
    click_at(&mut w, 7.0, 6.0);
    assert_eq!(w.state().selection(), &ids[1..2]);
    key(&mut w, Key::V, CTRL);
    assert_stepped_from_the_original(&w, "another shape selected", 2.0);
    click_at(&mut w, 2.4, 6.4);
    click_with(&mut w, (7.0, 6.0), Modifiers::SHIFT);
    assert_eq!(w.state().selection(), &ids[..2], "the original and another");
    key(&mut w, Key::V, CTRL);
    assert_stepped_from_the_original(&w, "the original with another selected", 3.0);
}

/// A picture of the window after the two pastes of V14, written to the folder `PASTE_STEP_DUMP` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes a picture of the two pastes to PASTE_STEP_DUMP, for a person to look at"]
fn a_look_at_the_two_pastes() {
    let dir = std::path::PathBuf::from(std::env::var_os("PASTE_STEP_DUMP").expect("PASTE_STEP_DUMP names the folder to write to"));
    let textures = crate::stencils::Textures::default();
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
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
    legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    click_at(&mut w, 3.0, 6.0);
    key(&mut w, Key::C, CTRL);
    key(&mut w, Key::V, CTRL);
    click_at(&mut w, 2.4, 6.4);
    key(&mut w, Key::V, CTRL);
    assert_eq!(shape_ids(&w).len(), 3, "the original and two copies");
    crate::stencils::save_png(&dir.join("two-pastes.png"), crate::stencils::paint(&w, &textures));
}

#[test]
fn the_ribbon_s_paste_goes_to_the_click_too() {
    let (mut w, _) = three_copied();
    click_at(&mut w, 9.0, 1.0);
    press(&mut w, "ribbon.Home.PasteMenu.main");
    w.rest();
    assert!(at_click(&w, newest(&w), (9.0, 1.0)), "{:?}", centre_of(&w, newest(&w)));
}

#[test]
fn a_paste_with_x_and_y_goes_there_and_not_to_the_click() {
    let (mut w, _) = three_copied();
    click_at(&mut w, 9.0, 1.0);
    run_command(&mut w, "clipboard.paste", json!({"x": 2.0, "y": 2.0}));
    assert!(at_click(&w, newest(&w), (2.0, 2.0)), "{:?}", centre_of(&w, newest(&w)));
}

/// Selecting a shape forgets the click, even when nothing is selected again by the time of the paste.
#[test]
fn a_shape_selected_forgets_the_click() {
    let (mut w, ids) = three_copied();
    click_at(&mut w, 9.0, 1.0);
    click_at(&mut w, 7.0, 6.0);
    assert_eq!(w.state().selection(), &ids[1..2]);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().selection().is_empty());
    key(&mut w, Key::V, CTRL);
    assert_stepped_from_the_original(&w, "after a selection", 1.0);
}

/// A selection made by a command (not by a click) forgets it too, though it is dropped again before the paste.
#[test]
fn a_shape_selected_by_a_command_forgets_the_click() {
    let (mut w, ids) = three_copied();
    click_at(&mut w, 9.0, 1.0);
    run_command(&mut w, "edit.select", json!({"ids": [ids[1]]}));
    run_command(&mut w, "edit.selectAll", json!({}));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    assert!(w.state().selection().is_empty());
    key(&mut w, Key::V, CTRL);
    assert_stepped_from_the_original(&w, "after a selection by command", 1.0);
}

/// Another page on view forgets the click, even after coming back to the page it was made on.
#[test]
fn another_page_on_view_forgets_the_click() {
    let (mut w, _) = three_copied();
    let first = page_id(&w);
    click_at(&mut w, 9.0, 1.0);
    let made = w.state_mut().execute("page.add", &json!({"name": "Second"})).unwrap();
    w.rest();
    let second = made["id"].as_u64().unwrap();
    run_command(&mut w, "page.select", json!({"id": second}));
    run_command(&mut w, "page.select", json!({"id": first}));
    key(&mut w, Key::V, CTRL);
    assert_stepped_from_the_original(&w, "after another page", 1.0);
}

/// A new drawing forgets the click: its pages have the ids of the old one's.
#[test]
fn a_new_drawing_forgets_the_click() {
    let (mut w, _) = three_copied();
    click_at(&mut w, 9.0, 1.0);
    run_command(&mut w, "file.new", json!({}));
    let id = legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    run_command(&mut w, "edit.copy", json!({"ids": [id]}));
    assert!(w.state().selection().is_empty(), "the engine's copy selects nothing");
    key(&mut w, Key::V, CTRL);
    assert_stepped_from_the_original(&w, "in the new drawing", 1.0);
}

/// A drag on empty paper is no click, and a click off the paper is on no paper: a paste after either steps.
#[test]
fn a_net_or_a_click_off_the_paper_leaves_the_paste_stepping() {
    let (mut w, _) = three_copied();
    drag_with(&mut w, (8.0, 2.0), (10.0, 1.0), Modifiers::NONE);
    assert!(w.state().selection().is_empty(), "the net took nothing");
    key(&mut w, Key::V, CTRL);
    assert_stepped_from_the_original(&w, "after a net", 1.0);
    // A new copy: click on empty paper, then off the paper (left of the page, which a zoom of half leaves room to see).
    run_command(&mut w, "view.zoom", json!({"percent": 50}));
    click_at(&mut w, 3.0, 6.0);
    assert_eq!(w.state().selection().len(), 1, "a shape to copy");
    key(&mut w, Key::C, CTRL);
    click_at(&mut w, 9.0, 1.0);
    let off = crate::editing::at(&w, -0.5, 4.0);
    assert!(w.state().element("canvas").unwrap().rect.contains(off), "the place off the paper is on the drawing area: {off:?}");
    click(&mut w, off);
    w.rest();
    assert!(w.state().selection().is_empty());
    key(&mut w, Key::V, CTRL);
    let (x, y) = centre_of(&w, newest(&w));
    assert!(!at_click(&w, newest(&w), (9.0, 1.0)), "not at the earlier click: ({x}, {y})");
}

/// A click the Pointer Tool did not make is no place: the Area Select tool's click leaves Paste stepping.
#[test]
fn another_tool_s_click_is_no_place() {
    let (mut w, _) = three_copied();
    run_command(&mut w, "tool.area_select", json!({}));
    click_at(&mut w, 9.0, 1.0);
    key(&mut w, Key::V, CTRL);
    assert_stepped_from_the_original(&w, "after Area Select's click", 1.0);
}

/// A program's own paste goes by its params: the person's click is not its business.
#[test]
fn a_programs_paste_does_not_take_the_persons_click() {
    let (mut w, tx) = crate::support::controlled_with(|app| app);
    crate::support::call(&mut w, &tx, "engine.execute", json!({"command": "file.new", "params": {}})).unwrap();
    w.rest();
    let id = legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    click_at(&mut w, 3.0, 6.0);
    key(&mut w, Key::C, CTRL);
    click_at(&mut w, 6.0, 2.0);
    assert!(w.state().selection().is_empty());
    crate::support::call(&mut w, &tx, "engine.execute", json!({"command": "clipboard.paste", "params": {}})).unwrap();
    w.rest();
    let pasted = newest(&w);
    assert_ne!(pasted, id);
    assert!(!at_click(&w, pasted, (6.0, 2.0)), "a program's paste steps: {:?}", centre_of(&w, pasted));
}
