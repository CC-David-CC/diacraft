//! Add to Group, Remove from Group and Rotate Diagram in the window: the
//! rows of the Group menu on Home, Arrange and of a shape's right-click menu, and of Rotate Diagram under Position. What a test checks is the document the command changed, one
//! undo step, what is selected afterwards, and which rows are live.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use egui::Modifiers;
use serde_json::json;

use crate::editing::{at, click_at, edit_window, shape_ids, three_shapes};
use crate::support::{Rest, Window, click, move_to, press, run_command};

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn document(w: &Window) -> &Document {
    w.state().session().document().unwrap()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn undo_label(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label().map(str::to_owned))
}

/// The `ID`s of the members of the shape `id`, bottom first.
fn members(w: &Window, id: u32) -> Vec<u32> {
    let d = document(w);
    let place = d.find_shape(Owner::Page(page_id(w)), id).unwrap();
    d.shape(&place).unwrap().children.iter().map(|s| s.id).collect()
}

fn select(w: &mut Window, ids: &[u32]) {
    w.state_mut().select(ids);
    w.rest();
}

fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// A click on the row `name` of the menu that is open.
fn press_row(w: &mut Window, name: &str) {
    let pos = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    for _ in 0..3 {
        move_to(w, pos);
    }
    click(w, pos);
    w.rest();
}

fn right_click_at(w: &mut Window, x: f64, y: f64) {
    let pos = at(w, x, y);
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

/// A window with a Rectangle at (3, 6) and a Diamond at (7, 6) in one group, and an Ellipse at (5, 3) beside it. → the window, the group, the three shapes.
fn grouped() -> (Window, u32, [u32; 3]) {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = three_shapes(&mut w);
    let (r, d, e) = (ids[0], ids[1], ids[2]);
    select(&mut w, &[r, d]);
    run_command(&mut w, "arrange.group", json!({}));
    let g = w.state().selection()[0];
    (w, g, [r, d, e])
}

#[test]
fn the_group_menu_on_home_adds_the_shape_selected_with_the_group_and_takes_the_member_selected_out() {
    let (mut w, g, [r, d, e]) = grouped();
    select(&mut w, &[g, e]);
    press(&mut w, "ribbon.Home.ObjectsGroupMenu");
    assert!(is_enabled(&w, "menu.ObjectsAddToGroup"), "a group and a shape are selected");
    assert!(!is_enabled(&w, "menu.ObjectsRemoveFromGroup"), "no member is selected");
    let steps = undo_steps(&w);
    press_row(&mut w, "menu.ObjectsAddToGroup");
    assert_eq!(shape_ids(&w), [g]);
    assert_eq!(members(&w, g), [r, d, e]);
    assert_eq!(w.state().selection(), [g], "the group is selected");
    assert_eq!((undo_steps(&w), undo_label(&w)), (steps + 1, Some("Add to Group".to_owned())));
    // The second selection inside the group: a click on the ellipse while the group is selected.
    click_at(&mut w, 5.0, 3.0);
    assert_eq!(w.state().selection(), [e], "the member is selected");
    press(&mut w, "ribbon.Home.ObjectsGroupMenu");
    assert!(!is_enabled(&w, "menu.ObjectsAddToGroup"), "no group is selected");
    assert!(is_enabled(&w, "menu.ObjectsRemoveFromGroup"));
    let steps = undo_steps(&w);
    press_row(&mut w, "menu.ObjectsRemoveFromGroup");
    assert_eq!(shape_ids(&w), [g, e]);
    assert_eq!(members(&w, g), [r, d]);
    assert_eq!(w.state().selection(), [e], "the shape taken out is selected");
    assert_eq!((undo_steps(&w), undo_label(&w)), (steps + 1, Some("Remove from Group".to_owned())));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(members(&w, g), [r, d, e]);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_group_submenu_of_a_shapes_right_click_menu_has_the_two_rows_and_they_run() {
    let (mut w, g, [r, d, e]) = grouped();
    select(&mut w, &[g, e]);
    right_click_at(&mut w, 5.0, 3.0);
    press_row(&mut w, "menu.CanvasGroupMenu");
    assert!(is_enabled(&w, "menu.ObjectsAddToGroup"));
    press_row(&mut w, "menu.ObjectsAddToGroup");
    assert_eq!(members(&w, g), [r, d, e]);
    click_at(&mut w, 5.0, 3.0);
    assert_eq!(w.state().selection(), [e]);
    right_click_at(&mut w, 5.0, 3.0);
    press_row(&mut w, "menu.CanvasGroupMenu");
    assert!(is_enabled(&w, "menu.ObjectsRemoveFromGroup"));
    press_row(&mut w, "menu.ObjectsRemoveFromGroup");
    assert_eq!((shape_ids(&w), members(&w, g)), (vec![g, e], vec![r, d]));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_two_window_commands_say_why_they_cannot_run() {
    let (mut w, g, [r, _, e]) = grouped();
    let add = "select one group and the shapes to add to it";
    let remove = "no shape selected is a member of a group";
    for (selected, add_why, remove_why) in
        [(vec![], "nothing is selected", "nothing is selected"), (vec![g], add, remove), (vec![e], add, remove), (vec![r], add, "")]
    {
        select(&mut w, &selected);
        assert_eq!(w.state().command_enabled("arrange.add_to_group"), Err(add_why.to_owned()), "{selected:?}");
        let want = if remove_why.is_empty() { Ok(()) } else { Err(remove_why.to_owned()) };
        assert_eq!(w.state().command_enabled("arrange.remove_from_group"), want, "{selected:?}");
    }
    // Two groups selected: the one selected first, the primary, takes the other.
    let f = crate::editing::legacy_drop(&mut w, "rectangle", 9.0, 3.0);
    select(&mut w, &[e, f]);
    run_command(&mut w, "arrange.group", json!({}));
    let h = w.state().selection()[0];
    select(&mut w, &[g, h]);
    assert_eq!(w.state().command_enabled("arrange.add_to_group"), Ok(()), "two groups, the primary a group");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Two groups and a rectangle on the page: `g` holds a Rectangle and a Diamond, `h` an Ellipse and a Rectangle, `loose` is a Rectangle of its own.
fn two_groups_and_a_rectangle() -> (Window, u32, u32, u32) {
    let (mut w, g, [_, _, e]) = grouped();
    let f = crate::editing::legacy_drop(&mut w, "rectangle", 9.0, 3.0);
    select(&mut w, &[e, f]);
    run_command(&mut w, "arrange.group", json!({}));
    let h = w.state().selection()[0];
    let loose = crate::editing::legacy_drop(&mut w, "rectangle", 9.0, 7.0);
    (w, g, h, loose)
}

/// With several groups among the shapes selected, Add to Group goes to the first group in the selection: it takes every other shape selected, the other groups too
/// (census wave A: Add to Group was live with two groups and one rectangle selected).
#[test]
fn add_to_group_with_several_groups_selected_goes_to_the_group_selected_first() {
    let (mut w, g, h, loose) = two_groups_and_a_rectangle();
    let (g_members, h_members) = (members(&w, g), members(&w, h));
    // The second group, then the first, then the rectangle.
    select(&mut w, &[h, g, loose]);
    assert_eq!(w.state().selection(), [h, g, loose], "the selection keeps the order shapes were selected in");
    assert_eq!(w.state().command_enabled("arrange.add_to_group"), Ok(()));
    press(&mut w, "ribbon.Home.ObjectsGroupMenu");
    assert!(is_enabled(&w, "menu.ObjectsAddToGroup"), "the primary is a group");
    let steps = undo_steps(&w);
    press_row(&mut w, "menu.ObjectsAddToGroup");
    assert_eq!(shape_ids(&w), [h], "the other group and the rectangle went into the first");
    let mut now = members(&w, h);
    now.sort_unstable();
    let mut want: Vec<u32> = h_members.iter().copied().chain([g, loose]).collect();
    want.sort_unstable();
    assert_eq!(now, want, "the group's own members, the other group and the rectangle");
    assert_eq!(members(&w, g), g_members, "the other group keeps its members");
    assert_eq!(w.state().selection(), [h], "the group that took them is selected");
    assert_eq!((undo_steps(&w), undo_label(&w)), (steps + 1, Some("Add to Group".to_owned())));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(shape_ids(&w), [g, h, loose]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// With several groups and a loose shape selected before them the row is live, and the first group in the selection takes the others (four readings of the reference app,
/// 2026-12-10); one group among the shapes still takes the rest, and a member of another group is still refused.
#[test]
fn add_to_group_with_a_loose_shape_selected_first_takes_the_first_group_selected() {
    let (mut w, g, h, loose) = two_groups_and_a_rectangle();
    let (g_members, h_members) = (members(&w, g), members(&w, h));
    for (order, taker, other, own, other_own) in [([loose, g, h], g, h, &g_members, &h_members), ([loose, h, g], h, g, &h_members, &g_members)] {
        select(&mut w, &order);
        assert_eq!(w.state().command_enabled("arrange.add_to_group"), Ok(()), "{order:?}");
        press(&mut w, "ribbon.Home.ObjectsGroupMenu");
        assert!(is_enabled(&w, "menu.ObjectsAddToGroup"), "the row is live");
        let steps = undo_steps(&w);
        press_row(&mut w, "menu.ObjectsAddToGroup");
        assert_eq!(shape_ids(&w), [taker], "the other group and the loose shape went into the first group");
        let mut now = members(&w, taker);
        now.sort_unstable();
        let mut want: Vec<u32> = own.iter().copied().chain([other, loose]).collect();
        want.sort_unstable();
        assert_eq!(now, want, "the group's own members, the other group and the loose shape");
        assert_eq!(members(&w, other), *other_own, "the other group keeps its members");
        assert_eq!(w.state().selection(), [taker], "the group that took them is selected");
        assert_eq!((undo_steps(&w), undo_label(&w)), (steps + 1, Some("Add to Group".to_owned())));
        run_command(&mut w, "edit.undo", json!({}));
        assert_eq!(shape_ids(&w), [g, h, loose]);
    }
    // One group among them: the group takes the rest, selected first or last.
    for order in [[loose, g], [g, loose]] {
        select(&mut w, &order);
        assert_eq!(w.state().command_enabled("arrange.add_to_group"), Ok(()), "{order:?}");
    }
    // A shape of another group is not beside the group.
    let inside = members(&w, g)[0];
    select(&mut w, &[h, loose, inside]);
    assert!(w.state().command_enabled("arrange.add_to_group").is_err(), "a member of another group is not beside the group");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of Add to Group with two groups and a rectangle selected, written to the folder `ARRANGE_SHOTS` names: the Group menu with the second group selected first (the
/// row live), the drawing after Add to Group, and the menu with the rectangle selected first (the row live too: the first group selected takes the others). Not a test of anything.
#[test]
#[ignore = "writes pictures of Add to Group to ARRANGE_SHOTS, for a person to look at"]
fn a_look_at_add_to_group_with_two_groups() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("ARRANGE_SHOTS").expect("ARRANGE_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    let textures = Textures::default();
    let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
        .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window_with(app, [1280.0, 900.0], textures.clone());
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    let ids = three_shapes(&mut w);
    let (r, d, e) = (ids[0], ids[1], ids[2]);
    select(&mut w, &[r, d]);
    run_command(&mut w, "arrange.group", json!({}));
    let g = w.state().selection()[0];
    let f = crate::editing::legacy_drop(&mut w, "rectangle", 9.0, 3.0);
    select(&mut w, &[e, f]);
    run_command(&mut w, "arrange.group", json!({}));
    let h = w.state().selection()[0];
    let loose = crate::editing::legacy_drop(&mut w, "rectangle", 9.0, 7.0);
    let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{name}.png")), paint(w, &textures));
    select(&mut w, &[h, g, loose]);
    press(&mut w, "ribbon.Home.ObjectsGroupMenu");
    w.rest();
    shot(&w, "menu-second-group-selected-first");
    press_row(&mut w, "menu.ObjectsAddToGroup");
    w.rest();
    shot(&w, "after-add-to-group");
    run_command(&mut w, "edit.undo", json!({}));
    select(&mut w, &[loose, g, h]);
    press(&mut w, "ribbon.Home.ObjectsGroupMenu");
    w.rest();
    shot(&w, "menu-rectangle-selected-first");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The pin of a shape at the top of the page.
fn pin(w: &Window, id: u32) -> (f64, f64) {
    let d = document(w);
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(page_id(w)), id).unwrap());
    let number =
        |name: &str| Resolver::new(d).resolve(&sheet, &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0);
    (number("PinX"), number("PinY"))
}

fn assert_pins(w: &Window, ids: &[u32], want: &[(f64, f64)]) {
    let got: Vec<(f64, f64)> = ids.iter().map(|id| pin(w, *id)).collect();
    assert!(got.iter().zip(want).all(|(g, w)| (g.0 - w.0).abs() < 1e-6 && (g.1 - w.1).abs() < 1e-6), "at {got:?}, want {want:?}");
}

/// Three rectangles 2 by 1 at (2, 7), (5, 7) and (5, 4), joined in a chain, and a loose one at (2, 2). → their `ID`s.
fn joined_chain(w: &mut Window) -> [u32; 4] {
    let ids = [(2.0, 7.0), (5.0, 7.0), (5.0, 4.0), (2.0, 2.0)].map(|(x, y)| {
        let id = crate::editing::legacy_drop(w, "rectangle", x, y);
        for (cell, formula) in [("Width", "2 in"), ("Height", "1 in")] {
            run_command(w, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": formula}));
        }
        id
    });
    for (from, to) in [(ids[0], ids[1]), (ids[1], ids[2])] {
        run_command(w, "connector.add", json!({"from": {"id": from}, "to": {"id": to}}));
    }
    ids
}

/// Opens Home, Arrange, Position, Rotate Diagram.
fn open_rotate_diagram(w: &mut Window) {
    press(w, "ribbon.Home.PositionMenu");
    assert!(is_enabled(w, "menu.RotateDiagram"));
    press_row(w, "menu.RotateDiagram");
}

const ROTATE_DIAGRAM_ROWS: [&str; 4] =
    ["menu.DiagramRotateRight", "menu.DiagramRotateLeft", "menu.DiagramFlipVertical", "menu.DiagramFlipHorizontal"];

#[test]
fn rotate_diagram_has_four_rows_that_turn_the_joined_shapes_in_one_step_each() {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = joined_chain(&mut w);
    select(&mut w, &[]);
    open_rotate_diagram(&mut w);
    let tops: Vec<f32> =
        ROTATE_DIAGRAM_ROWS.iter().map(|name| w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.top()).collect();
    assert!(tops.windows(2).all(|p| p[0] < p[1]), "Rotate Right, Rotate Left, Flip Vertical, Flip Horizontal: {tops:?}");
    for name in ROTATE_DIAGRAM_ROWS {
        assert!(is_enabled(&w, name), "{name} with nothing selected");
    }
    let was = document(&w).clone();
    let steps = undo_steps(&w);
    press_row(&mut w, "menu.DiagramRotateRight");
    assert_eq!((undo_steps(&w), undo_label(&w)), (steps + 1, Some("Rotate Diagram".to_owned())));
    // The middle of the box that holds the three, (3.5, 5.5), stays; B goes below A and C left of B; the loose one stays.
    assert_pins(&w, &ids, &[(5.5, 6.5), (5.5, 4.5), (1.5, 4.5), (2.0, 2.0)]);
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(document(&w), &was);
    // With shapes selected: they turn about the first of them, and the selection stays.
    select(&mut w, &ids[..2]);
    open_rotate_diagram(&mut w);
    for name in ROTATE_DIAGRAM_ROWS {
        assert!(is_enabled(&w, name), "{name} with a selection");
    }
    let steps = undo_steps(&w);
    press_row(&mut w, "menu.DiagramFlipHorizontal");
    assert_eq!((undo_steps(&w), undo_label(&w)), (steps + 1, Some("Flip Diagram".to_owned())));
    assert_eq!(w.state().selection(), &ids[..2], "the selection is kept");
    // B goes to the other side of A, and C, not selected, goes with B.
    assert_pins(&w, &ids[..3], &[(2.0, 7.0), (-1.0, 7.0), (-1.0, 4.0)]);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn rotate_diagram_makes_its_step_when_nothing_moves_and_is_greyed_in_an_empty_drawing() {
    let mut w = edit_window([1280.0, 900.0]);
    assert!(w.state().command_enabled("arrange.rotate_diagram").is_err(), "no shapes");
    let alone = crate::editing::legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    select(&mut w, &[alone]);
    let (was, steps) = (document(&w).clone(), undo_steps(&w));
    run_command(&mut w, "arrange.rotate_diagram", json!({"how": "rotate_left"}));
    assert_eq!((undo_steps(&w), undo_label(&w)), (steps + 1, Some("Rotate Diagram".to_owned())));
    assert_eq!(document(&w), &was, "a loose shape never moves");
    assert!(w.state_mut().execute("arrange.rotate_diagram", &json!({})).is_err(), "`how` is needed");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of Rotate Diagram written to the folder `ROTATE_DIAGRAM_SHOTS` names: the drawing, the submenu open, and the drawing after each of Rotate Right and Flip Vertical.
/// Not a test of anything.
#[test]
#[ignore = "writes pictures of Rotate Diagram to ROTATE_DIAGRAM_SHOTS, for a person to look at"]
fn a_look_at_rotate_diagram() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("ROTATE_DIAGRAM_SHOTS").expect("ROTATE_DIAGRAM_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    let textures = Textures::default();
    let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
        .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window_with(app, [1280.0, 900.0], textures.clone());
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 75}));
    let ids = joined_chain(&mut w);
    let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{name}.png")), paint(w, &textures));
    select(&mut w, &[]);
    w.rest();
    shot(&w, "1-before");
    open_rotate_diagram(&mut w);
    w.rest();
    shot(&w, "2-submenu");
    press_row(&mut w, "menu.DiagramRotateRight");
    w.rest();
    shot(&w, "3-after-rotate-right");
    run_command(&mut w, "edit.undo", json!({}));
    select(&mut w, &ids[..2]);
    run_command(&mut w, "arrange.rotate_diagram", json!({"how": "rotate_right"}));
    w.rest();
    shot(&w, "4-after-rotate-right-of-a-and-b");
    assert_eq!(w.state().ui_panics(), 0);
}
