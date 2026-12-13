//! Rotate Diagram and Flip Diagram: `shape.rotate_diagram`, through `Session::execute` as the control
//! channel calls it. The first vectors are the census's readings of the reference application, in words and numbers: rectangles 2 by 1 inches, A (2, 8), B (5, 8), C (5, 5) and a
//! loose D (2, 3), connectors glued from A to B and from B to C. Numbers are inches of the page, of the default scale; a place is a shape's pin.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::connection_points;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::{Value, json};

use crate::connect_whole::reopened;
use crate::edit::{doc, id_of, num, route};
use crate::edit_foreign::{Dir, box_master};
use crate::protect::box_at;
use crate::{blank_session, check_session, run, snapshot};

mod diagonal;

type P = (f64, f64);

const WAYS: [&str; 4] = ["rotate_right", "rotate_left", "flip_vertical", "flip_horizontal"];

fn pin(d: &Document, id: u32) -> P {
    (num(d, id, "PinX"), num(d, id, "PinY"))
}

fn assert_pins(what: &str, s: &Session, ids: &[u32], want: &[P]) {
    let got: Vec<P> = ids.iter().map(|id| pin(doc(s), *id)).collect();
    let near = got.len() == want.len() && got.iter().zip(want).all(|(g, w)| (g.0 - w.0).abs() < 1.0e-6 && (g.1 - w.1).abs() < 1.0e-6);
    assert!(near, "{what}: at {got:?}, want {want:?}");
}

/// The number the shape `id` of page 1 holds in the cell `name`, if it holds one.
fn held(d: &Document, id: u32, name: &str) -> Option<f64> {
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id)?);
    Resolver::new(d).resolve(&sheet, &CellAddr::direct(name))?.value.cell?.value.as_ref()?.number()
}

/// Whether the shape `id` of page 1 is a connector or a line (it has ends).
fn has_ends(d: &Document, id: u32) -> bool {
    held(d, id, "BeginX").is_some()
}

/// A rectangle of `w` by `h` inches with its pin at (`x`, `y`).
fn sized(s: &mut Session, (x, y): P, w: f64, h: f64) -> u32 {
    let id = box_at(s, x, y);
    for (cell, v) in [("Width", w), ("Height", h)] {
        run(s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": format!("{v} in")}));
    }
    id
}

/// A connector glued shape to shape, from `from` to `to`.
fn join(s: &mut Session, from: u32, to: u32) -> u32 {
    id_of(&run(s, "connector.add", json!({"from": {"id": from}, "to": {"id": to}})))
}

/// The census's drawing: A, B, C and the loose D, 2 by 1.
fn drawing() -> (Session, [u32; 4]) {
    let mut s = blank_session();
    let ids = [box_at(&mut s, 2.0, 8.0), box_at(&mut s, 5.0, 8.0), box_at(&mut s, 5.0, 5.0), box_at(&mut s, 2.0, 3.0)];
    join(&mut s, ids[0], ids[1]);
    join(&mut s, ids[1], ids[2]);
    (s, ids)
}

/// A chain of boxes joined each to the next.
fn chain(places: &[P]) -> (Session, Vec<u32>) {
    let mut s = blank_session();
    let ids: Vec<u32> = places.iter().map(|(x, y)| box_at(&mut s, *x, *y)).collect();
    for pair in ids.windows(2) {
        join(&mut s, pair[0], pair[1]);
    }
    (s, ids)
}

/// Runs the command on `ids`, or on the whole page when there are none.
fn turn(s: &mut Session, how: &str, ids: &[u32]) -> Value {
    let params = if ids.is_empty() { json!({"how": how}) } else { json!({"how": how, "ids": ids}) };
    run(s, "shape.rotate_diagram", params)
}

/// Runs the command and checks what holds after every call: one undo step of the name the way has, which undo takes back and redo makes again; no shape turned, mirrored or
/// resized; no glue lost.
fn turned_in_one_step(s: &mut Session, how: &str, ids: &[u32]) -> Value {
    let before = doc(s).clone();
    let steps = s.history().unwrap().undo_len();
    let glue = before.page(1).unwrap().connects.len();
    let boxes: Vec<u32> = before.page(1).unwrap().shapes.iter().map(|s| s.id).filter(|id| !has_ends(&before, *id)).collect();
    let looks = |d: &Document| -> Vec<[Option<f64>; 5]> {
        boxes.iter().map(|id| ["Width", "Height", "Angle", "FlipX", "FlipY"].map(|cell| held(d, *id, cell))).collect()
    };
    let r = turn(s, how, ids);
    let label = if how.starts_with("flip") { "Flip Diagram" } else { "Rotate Diagram" };
    assert_eq!((s.history().unwrap().undo_len(), s.history().unwrap().next_undo_label()), (steps + 1, Some(label)), "{how} {ids:?}");
    assert_eq!(looks(doc(s)), looks(&before), "{how}: a shape turned, mirrored or changed size");
    assert_eq!(doc(s).page(1).unwrap().connects.len(), glue, "{how}: glue was lost");
    assert_eq!(check_session(s), Ok(()), "{how}");
    let after = doc(s).clone();
    run(s, "edit.undo", json!({}));
    assert_eq!(doc(s), &before, "{how}: one undo takes it back");
    run(s, "edit.redo", json!({}));
    assert_eq!(doc(s), &after, "{how}: redo makes it again");
    r
}

#[test]
fn with_nothing_selected_rotate_right_turns_the_joined_shapes_and_leaves_the_loose_one() {
    let (mut s, ids) = drawing();
    let r = turned_in_one_step(&mut s, "rotate_right", &[]);
    assert_pins("A, B, C, D", &s, &ids, &[(5.5, 7.5), (5.5, 5.5), (1.5, 5.5), (2.0, 3.0)]);
    assert_eq!(
        (r["page"].as_u64(), r["how"].as_str(), r["shapes"].as_u64(), r["moved"].as_u64()),
        (Some(1), Some("rotate_right"), Some(3), Some(3)),
        "{r}"
    );
}

#[test]
fn a_selection_turns_with_its_first_shape_the_rest_follow_and_the_part_goes_on_clear_of_a_shape() {
    // A and B selected: B turns below A, C keeps its place from B (3 straight below), which puts it on D: the whole part goes on down until C is 0.125 below D.
    let (mut s, ids) = drawing();
    turned_in_one_step(&mut s, "rotate_right", &ids[..2]);
    assert_pins("A, B, C, D", &s, &ids, &[(2.0, 6.875), (2.0, 4.875), (2.0, 1.875), (2.0, 3.0)]);
}

#[test]
fn with_nothing_selected_flip_horizontal_mirrors_the_joined_shapes_about_the_middle_of_their_box() {
    let (mut s, ids) = drawing();
    turned_in_one_step(&mut s, "flip_horizontal", &[]);
    assert_pins("A, B, C, D", &s, &ids, &[(5.0, 8.0), (2.0, 8.0), (2.0, 5.0), (2.0, 3.0)]);
}

#[test]
fn rotate_left_and_flip_vertical_are_the_mirrors_of_the_others() {
    let (mut s, ids) = drawing();
    turned_in_one_step(&mut s, "rotate_left", &[]);
    assert_pins("rotate left", &s, &ids, &[(1.5, 5.5), (1.5, 7.5), (5.5, 7.5), (2.0, 3.0)]);
    let (mut s, ids) = drawing();
    turned_in_one_step(&mut s, "flip_vertical", &[]);
    assert_pins("flip vertical", &s, &ids, &[(2.0, 5.0), (5.0, 5.0), (5.0, 8.0), (2.0, 3.0)]);
}

#[test]
fn with_nothing_to_cover_the_first_shape_of_a_selection_stays_where_it_is() {
    let (mut s, ids) = drawing();
    run(&mut s, "shape.delete", json!({"ids": [ids[3]]}));
    turned_in_one_step(&mut s, "rotate_right", &ids[..2]);
    assert_pins("A, B, C", &s, &ids[..3], &[(2.0, 8.0), (2.0, 6.0), (2.0, 3.0)]);
}

#[test]
fn shapes_of_three_sizes_keep_the_gaps_between_their_edges_about_the_middle_of_their_box() {
    let mut s = blank_session();
    let a = sized(&mut s, (2.0, 8.0), 2.0, 1.0);
    let b = sized(&mut s, (5.0, 8.0), 1.0, 1.0);
    let c = sized(&mut s, (5.0, 5.0), 1.0, 2.0);
    join(&mut s, a, b);
    join(&mut s, b, c);
    turned_in_one_step(&mut s, "rotate_right", &[]);
    assert_pins("A, B, C", &s, &[a, b, c], &[(4.25, 7.75), (4.25, 5.25), (1.75, 5.25)]);
}

#[test]
fn a_selection_below_a_shape_not_selected_turns_about_it() {
    // The Rectangle's own size, 1.5 by 1: B and C selected and A not. A stays, B goes above it, C right of B.
    let mut s = blank_session();
    let [a, b, c] = [(2.0, 5.0), (5.0, 5.0), (5.0, 2.0)].map(|at| sized(&mut s, at, 1.5, 1.0));
    join(&mut s, a, b);
    join(&mut s, b, c);
    turned_in_one_step(&mut s, "rotate_left", &[b, c]);
    assert_pins("A, B, C", &s, &[a, b, c], &[(2.0, 5.0), (2.0, 7.5), (5.5, 7.5)]);
}

#[test]
fn one_shape_selected_moves_nothing_and_is_still_one_step() {
    let (mut s, ids) = chain(&[(2.0, 5.0), (5.0, 5.0), (5.0, 2.0)]);
    for id in ids.clone() {
        let before = doc(&s).clone();
        let r = turned_in_one_step(&mut s, "rotate_left", &[id]);
        assert_eq!((r["moved"].as_u64(), doc(&s) == &before), (Some(0), true), "{id}: {r}");
    }
}

#[test]
fn two_shapes_selected_that_are_not_next_to_each_other_each_turn_about_the_one_before_it() {
    // A and C selected, B not: A is first and stays, B goes with A (which does not move), and C turns about B, its edges 2 from B's.
    let (mut s, ids) = chain(&[(2.0, 5.0), (5.0, 5.0), (5.0, 2.0)]);
    turned_in_one_step(&mut s, "rotate_left", &[ids[0], ids[2]]);
    assert_pins("C turned about B", &s, &ids, &[(2.0, 5.0), (5.0, 5.0), (9.0, 5.0)]);
}

#[test]
fn a_shape_below_a_turned_one_goes_as_far_as_it_without_turning() {
    let (mut s, ids) = chain(&[(1.0, 5.0), (4.0, 5.0), (7.0, 5.0), (7.0, 2.0)]);
    turned_in_one_step(&mut s, "rotate_right", &ids[..2]);
    assert_pins("B turned below A, C and E with it", &s, &ids, &[(1.0, 5.0), (1.0, 3.0), (4.0, 3.0), (4.0, 0.0)]);
}

#[test]
fn upstream_is_the_end_the_connector_begins_at() {
    let mut s = blank_session();
    let [a, b] = [box_at(&mut s, 2.0, 5.0), box_at(&mut s, 5.0, 5.0)];
    join(&mut s, b, a);
    // The connector begins at B, so B is the first, which stays, and A turns about it.
    turned_in_one_step(&mut s, "rotate_right", &[a, b]);
    assert_pins("A turned about B", &s, &[a, b], &[(5.0, 7.0), (5.0, 5.0)]);
}

#[test]
fn two_joined_sets_turn_each_about_the_middle_of_its_own_box() {
    let mut s = blank_session();
    let [a, b, e, f] = [(2.0, 8.0), (5.0, 8.0), (2.0, 4.0), (5.0, 4.0)].map(|(x, y)| box_at(&mut s, x, y));
    join(&mut s, a, b);
    join(&mut s, e, f);
    turned_in_one_step(&mut s, "rotate_right", &[]);
    assert_pins("A, B, E, F", &s, &[a, b, e, f], &[(3.5, 9.0), (3.5, 7.0), (3.5, 5.0), (3.5, 3.0)]);
}

#[test]
fn a_ring_of_shapes_turns_and_so_does_a_tree_with_two_branches() {
    let (mut s, ids) = chain(&[(2.0, 5.0), (5.0, 5.0), (5.0, 2.0)]);
    join(&mut s, ids[2], ids[0]);
    for (how, ids_named) in [("rotate_right", vec![]), ("rotate_left", ids.clone()), ("flip_vertical", ids[1..].to_vec())] {
        turned_in_one_step(&mut s, how, &ids_named);
    }
    let mut s = blank_session();
    let [a, b, c] = [(2.0, 5.0), (5.0, 5.0), (2.0, 2.0)].map(|(x, y)| box_at(&mut s, x, y));
    join(&mut s, a, b);
    join(&mut s, a, c);
    turned_in_one_step(&mut s, "rotate_right", &[a, b, c]);
    // B turns below A (the edges 1 apart), C turns left of it (the edges 2 apart).
    assert_pins("A, B, C", &s, &[a, b, c], &[(2.0, 5.0), (2.0, 3.0), (-2.0, 5.0)]);
}

#[test]
fn a_shape_the_turned_part_lay_on_before_is_no_shape_to_clear() {
    // A frame under the whole drawing: nothing is pushed off it.
    let mut s = blank_session();
    let frame = sized(&mut s, (4.0, 5.0), 10.0, 10.0);
    let [a, b] = [box_at(&mut s, 2.0, 8.0), box_at(&mut s, 5.0, 8.0)];
    join(&mut s, a, b);
    turned_in_one_step(&mut s, "rotate_right", &[a, b]);
    assert_pins("the frame, A, B", &s, &[frame, a, b], &[(4.0, 5.0), (2.0, 8.0), (2.0, 6.0)]);
}

#[test]
fn with_nothing_selected_a_turned_set_is_pushed_clear_of_a_shape_it_would_cover() {
    // The turn alone puts C on the loose shape at (1.5, 5.5); the whole set goes on the way A to B now runs, down, until C's top edge is 0.125 below its bottom edge.
    let (mut s, ids) = drawing();
    let under = box_at(&mut s, 1.5, 5.5);
    turned_in_one_step(&mut s, "rotate_right", &[]);
    assert_pins(
        "A, B, C, D, the shape C would land on",
        &s,
        &[ids[0], ids[1], ids[2], ids[3], under],
        &[(5.5, 6.375), (5.5, 4.375), (1.5, 4.375), (2.0, 3.0), (1.5, 5.5)],
    );
}

#[test]
fn with_nothing_selected_a_set_goes_on_the_way_its_first_link_now_runs() {
    // Rotate Left puts A below-left of B, so A to B now runs up: C would land on the loose shape at (7, 7.6), which did not touch the set before the turn. The set goes up until
    // C's bottom edge (7) is 0.125 above the loose shape's top edge (8.1): 1.225 up.
    let (mut s, ids) = drawing();
    let over = sized(&mut s, (7.0, 7.6), 2.0, 1.0);
    turned_in_one_step(&mut s, "rotate_left", &[]);
    assert_pins(
        "A, B, C, D, the loose shape",
        &s,
        &[ids[0], ids[1], ids[2], ids[3], over],
        &[(1.5, 6.725), (1.5, 8.725), (5.5, 8.725), (2.0, 3.0), (7.0, 7.6)],
    );
}

#[test]
fn a_set_that_is_pushed_no_longer_keeps_the_middle_of_its_box() {
    // The box that holds A, B and C was x 1 to 6, y 4.5 to 8.5, its middle (3.5, 6.5), which a turn that pushes nothing keeps. With the push 1.125 down it is (3.5, 5.375).
    let (mut s, ids) = drawing();
    box_at(&mut s, 1.5, 5.5);
    turn(&mut s, "rotate_right", &[]);
    let ys: Vec<f64> = ids[..3].iter().map(|id| num(doc(&s), *id, "PinY")).collect();
    let (top, bottom) = (ys.iter().copied().fold(f64::MIN, f64::max) + 0.5, ys.iter().copied().fold(f64::MAX, f64::min) - 0.5);
    assert!(((top + bottom) / 2.0 - 5.375).abs() < 1.0e-6, "the middle of the set's box: {top} {bottom}");
}

#[test]
fn a_loose_shape_on_a_locked_layer_is_one_a_pushed_set_goes_clear_of() {
    let (mut s, ids) = drawing();
    let under = box_at(&mut s, 1.5, 5.5);
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [under], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    turned_in_one_step(&mut s, "rotate_right", &[]);
    assert_pins("A, B, C, the locked shape", &s, &[ids[0], ids[1], ids[2], under], &[(5.5, 6.375), (5.5, 4.375), (1.5, 4.375), (1.5, 5.5)]);
}

#[test]
fn two_sets_that_land_on_one_another_are_not_pushed_apart() {
    // Two rows of two, 2 apart: each turns about its own middle into a column, and the second column's lower box lands on the first column's upper one. Both turn in the same
    // gesture, so neither is a shape that stays, and neither goes anywhere but where its own turn puts it.
    let mut s = blank_session();
    let [a, b, g, h] = [(2.0, 8.0), (5.0, 8.0), (2.0, 10.0), (5.0, 10.0)].map(|(x, y)| box_at(&mut s, x, y));
    join(&mut s, a, b);
    join(&mut s, g, h);
    turned_in_one_step(&mut s, "rotate_right", &[]);
    assert_pins("A, B, G, H", &s, &[a, b, g, h], &[(3.5, 9.0), (3.5, 7.0), (3.5, 11.0), (3.5, 9.0)]);
}

#[test]
fn with_nothing_selected_a_frame_the_set_lay_on_before_is_no_shape_to_clear() {
    let mut s = blank_session();
    let frame = sized(&mut s, (4.0, 5.0), 10.0, 10.0);
    let [a, b] = [box_at(&mut s, 2.0, 8.0), box_at(&mut s, 5.0, 8.0)];
    join(&mut s, a, b);
    turned_in_one_step(&mut s, "rotate_right", &[]);
    assert_pins("the frame, A, B", &s, &[frame, a, b], &[(4.0, 5.0), (3.5, 9.0), (3.5, 7.0)]);
}

#[test]
fn a_set_that_covers_nothing_is_not_pushed_however_near_a_shape_lies() {
    // A loose shape whose top edge (4.95) is 0.05 below C's bottom edge (5) after the turn: near, not covered.
    let (mut s, ids) = drawing();
    let near = sized(&mut s, (1.5, 4.45), 2.0, 1.0);
    turned_in_one_step(&mut s, "rotate_right", &[]);
    assert_pins("A, B, C, the near shape", &s, &[ids[0], ids[1], ids[2], near], &[(5.5, 7.5), (5.5, 5.5), (1.5, 5.5), (1.5, 4.45)]);
}

#[test]
fn loose_shapes_never_move_and_every_call_is_one_step_with_its_name() {
    let mut s = blank_session();
    let a = box_at(&mut s, 2.0, 5.0);
    let b = box_at(&mut s, 6.0, 5.0);
    // A line with a free end is no joined shape either.
    run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"x": 4.0, "y": 8.0}}));
    run(&mut s, "connector.add", json!({"from": {"x": 1.0, "y": 1.0}, "to": {"x": 3.0, "y": 2.0}}));
    for how in WAYS {
        for ids in [vec![a, b], vec![]] {
            let before = doc(&s).clone();
            let r = turned_in_one_step(&mut s, how, &ids);
            assert_eq!(r["moved"], 0, "{how} {ids:?}: {r}");
            assert_eq!(doc(&s), &before, "{how} {ids:?}");
        }
    }
}

#[test]
fn a_call_that_moves_nothing_is_a_step_of_a_batch_too_and_a_step_to_the_drawing() {
    let mut s = blank_session();
    box_at(&mut s, 2.0, 5.0);
    let (steps, revision) = (s.history().unwrap().undo_len(), s.revision());
    run(&mut s, "command.batch", json!({"commands": [{"command": "shape.rotate_diagram", "params": {"how": "rotate_right"}}], "label": "Turn"}));
    assert_eq!((s.history().unwrap().undo_len(), s.history().unwrap().next_undo_label()), (steps + 1, Some("Turn")));
    assert!(s.revision() != revision && s.is_dirty());
}

#[test]
fn a_shape_on_a_locked_layer_stays_and_a_page_whose_joined_shapes_are_all_on_one_is_refused() {
    let (mut s, ids) = drawing();
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [ids[2]], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let r = turn(&mut s, "rotate_right", &[]);
    assert_eq!((r["shapes"].as_u64(), &r["locked"]), (Some(2), &json!([ids[2]])), "{r}");
    assert_pins("A and B turn about their own middle, C stays", &s, &ids[..3], &[(3.5, 9.0), (3.5, 7.0), (5.0, 5.0)]);
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": false}));
    run(&mut s, "layer.assign", json!({"ids": ids[..3], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let before = snapshot(&s);
    let e = s.execute("shape.rotate_diagram", &json!({"how": "rotate_right"})).expect_err("every joined shape is locked");
    assert!(e.to_string().contains("on a locked layer, so nothing was turned"), "{e}");
    // A shape named that is on a locked layer is refused by the layer's name, as every command refuses it.
    let e = s.execute("shape.rotate_diagram", &json!({"how": "rotate_right", "ids": [ids[0]]})).expect_err("the shape named is locked");
    assert!(e.to_string().contains("Frozen"), "{e}");
    assert_eq!(snapshot(&s), before, "a refusal is no step");
}

#[test]
fn a_group_is_one_shape_and_a_connector_to_a_member_joins_it() {
    let mut s = blank_session();
    let [m, n, y] = [(2.0, 5.0), (2.0, 3.0), (6.0, 4.0)].map(|(x, y)| box_at(&mut s, x, y));
    join(&mut s, m, y);
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [m, n]})));
    turned_in_one_step(&mut s, "rotate_right", &[]);
    // The group (2 by 3 about (2, 4)) and the box: the gap of 2 stays, now between the bottom of the group and the top of the box.
    assert_pins("the group and the box", &s, &[g, y], &[(4.0, 5.5), (4.0, 1.5)]);
    let r = turn(&mut s, "rotate_right", &[m]);
    assert_eq!((r["inside_groups"].as_u64(), r["moved"].as_u64()), (Some(1), Some(0)), "{r}");
}

#[test]
fn a_call_without_a_way_it_knows_or_with_a_shape_or_page_it_lacks_is_refused_and_is_no_step() {
    let (mut s, ids) = drawing();
    for (params, words) in [
        (json!({}), "`how`"),
        (json!({"how": "sideways"}), "rotate_right, rotate_left, flip_horizontal or flip_vertical"),
        (json!({"how": "rotate_right", "ids": [99]}), "no shape 99"),
        (json!({"how": "rotate_right", "ids": []}), "`ids`"),
        (json!({"how": "rotate_right", "ids": [ids[0]], "page": 7}), "no page 7"),
    ] {
        let before = snapshot(&s);
        let e = s.execute("shape.rotate_diagram", &params).expect_err("refused");
        assert!(e.to_string().contains(words), "{params}: {e}");
        assert_eq!(snapshot(&s), before, "{params}");
    }
}

// ---- the connectors: no turn and no flip glues an end again, with or without a selection --------------------------------

const SIDES: [&str; 4] = ["left", "right", "top", "bottom"];

fn near_p(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

/// The middle of the side `side` of the box `id`, where its connection point of that side is.
fn middle_of(d: &Document, id: u32, side: &str) -> P {
    let ((x, y), w, h) = (pin(d, id), num(d, id, "Width") / 2.0, num(d, id, "Height") / 2.0);
    match side {
        "left" => (x - w, y),
        "right" => (x + w, y),
        "top" => (x, y + h),
        _ => (x, y - h),
    }
}

/// The number of the connection point in the middle of the side `side` of the box `id`.
fn point_on(d: &Document, id: u32, side: &str) -> u32 {
    let at = middle_of(d, id, side);
    connection_points(d, 1, id).into_iter().find(|p| near_p((p.x, p.y), at)).unwrap().index
}

/// A connector glued by hand to the points named by their sides, from the first shape to the second.
fn join_at(s: &mut Session, from: (u32, &str), to: (u32, &str)) -> u32 {
    let (a, b) = (point_on(doc(s), from.0, from.1), point_on(doc(s), to.0, to.1));
    id_of(&run(s, "connector.add", json!({"from": {"id": from.0, "point": a}, "to": {"id": to.0, "point": b}})))
}

/// The shape and the side of it that each end of connector `c` is glued to, the begin and then the end. Each end must be at the place of its point.
fn glued(s: &Session, c: u32) -> [(u32, &'static str); 2] {
    let d = doc(s);
    [("BeginX", "BeginY"), ("EndX", "EndY")].map(|(x, y)| {
        let row = d.page(1).unwrap().connects.iter().find(|r| r.from_sheet == c && r.from_cell.as_deref() == Some(x)).unwrap();
        let index = row.to_part.unwrap() - 100;
        let side = SIDES.into_iter().find(|side| point_on(d, row.to_sheet, side) == index).unwrap_or_else(|| {
            panic!("connector {c} {x}: point {index} of {} is on no side: {:?}", row.to_sheet, connection_points(d, 1, row.to_sheet))
        });
        let (end, point) = ((num(d, c, x), num(d, c, y)), middle_of(d, row.to_sheet, side));
        assert!(near_p(end, point), "connector {c} {x} is at {end:?}, its point on the {side} of {} is at {point:?}", row.to_sheet);
        (row.to_sheet, side)
    })
}

/// The one connector of the page: its only shape with ends.
fn connector_of(s: &Session) -> u32 {
    let d = doc(s);
    d.page(1).unwrap().shapes.iter().map(|s| s.id).find(|id| has_ends(d, *id)).unwrap()
}

#[test]
fn a_chain_turned_right_or_left_keeps_the_points_its_connector_is_glued_to() {
    let (mut s, ids) = chain(&[(2.0, 5.0), (5.0, 5.0)]);
    let [a, b] = [ids[0], ids[1]];
    let c = connector_of(&s);
    let old = [(a, "right"), (b, "left")];
    assert_eq!(glued(&s, c), old);
    turned_in_one_step(&mut s, "rotate_right", &[]);
    assert_pins("A above B", &s, &[a, b], &[(3.5, 6.0), (3.5, 4.0)]);
    // A's right point is at (4.5, 6) and B's left point at (2.5, 4): each end went with its point.
    assert_eq!(glued(&s, c), old);
    assert_ends("the ends went with their points", &s, c, [(4.5, 6.0), (2.5, 4.0)]);
    // One undo step puts the old places back, and the glue is the same.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(glued(&s, c), old);
    turned_in_one_step(&mut s, "rotate_left", &[]);
    assert_eq!(glued(&s, c), old);
}

#[test]
fn a_point_a_person_chose_stays_when_the_shapes_turn_about_each_other() {
    let mut s = blank_session();
    let [a, b] = [box_at(&mut s, 2.0, 5.0), box_at(&mut s, 5.0, 5.0)];
    let c = join_at(&mut s, (a, "top"), (b, "top"));
    turned_in_one_step(&mut s, "rotate_left", &[]);
    assert_eq!(glued(&s, c), [(a, "top"), (b, "top")]);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(glued(&s, c), [(a, "top"), (b, "top")]);
}

#[test]
fn a_flip_keeps_the_points_its_connector_is_glued_to() {
    // A's right point and B's left point stay, though after the flip B is left of A.
    let (mut s, ids) = chain(&[(2.0, 5.0), (5.0, 5.0)]);
    let c = connector_of(&s);
    turned_in_one_step(&mut s, "flip_horizontal", &[]);
    assert_pins("A right of B", &s, &ids, &[(5.0, 5.0), (2.0, 5.0)]);
    assert_eq!(glued(&s, c), [(ids[0], "right"), (ids[1], "left")]);
    assert_ends("A's right point and B's left point went with their shapes", &s, c, [(6.0, 5.0), (1.0, 5.0)]);
    let (mut s, ids) = chain(&[(3.0, 7.0), (3.0, 4.0)]);
    let c = connector_of(&s);
    assert_eq!(glued(&s, c), [(ids[0], "bottom"), (ids[1], "top")]);
    turned_in_one_step(&mut s, "flip_vertical", &[]);
    assert_eq!(glued(&s, c), [(ids[0], "bottom"), (ids[1], "top")]);
}

#[test]
fn a_flip_that_leaves_two_shapes_as_they_lie_keeps_the_points_a_person_chose() {
    // Side by side, and mirrored top to bottom: neither goes anywhere from the other.
    let mut s = blank_session();
    let [a, b] = [box_at(&mut s, 2.0, 5.0), box_at(&mut s, 5.0, 5.0)];
    let c = join_at(&mut s, (a, "top"), (b, "top"));
    turned_in_one_step(&mut s, "flip_vertical", &[]);
    assert_eq!(glued(&s, c), [(a, "top"), (b, "top")]);
}

#[test]
fn a_selections_turn_keeps_the_points_of_the_turned_connector_and_of_the_one_that_goes_along() {
    // A and B selected: B turns below A, and C goes along from B without turning.
    let mut s = blank_session();
    let [a, b, e] = [(1.0, 5.0), (4.0, 5.0), (7.0, 5.0)].map(|(x, y)| box_at(&mut s, x, y));
    let turned = join_at(&mut s, (a, "right"), (b, "left"));
    let kept = join_at(&mut s, (b, "bottom"), (e, "top"));
    turned_in_one_step(&mut s, "rotate_right", &[a, b]);
    assert_pins("B below A, C from B as before", &s, &[a, b, e], &[(1.0, 5.0), (1.0, 3.0), (4.0, 3.0)]);
    assert_eq!(glued(&s, turned), [(a, "right"), (b, "left")]);
    assert_eq!(glued(&s, kept), [(b, "bottom"), (e, "top")]);
}

#[test]
fn the_connector_to_the_shape_a_selection_turns_about_keeps_its_points_too() {
    // B and C selected and A not: B turns about A, so A and B turned about each other, and so did B and C. Neither connector is glued again.
    let mut s = blank_session();
    let [a, b, c] = [(2.0, 5.0), (5.0, 5.0), (5.0, 2.0)].map(|at| sized(&mut s, at, 1.5, 1.0));
    let first = join(&mut s, a, b);
    let second = join(&mut s, b, c);
    assert_eq!((glued(&s, first), glued(&s, second)), ([(a, "right"), (b, "left")], [(b, "bottom"), (c, "top")]));
    turned_in_one_step(&mut s, "rotate_left", &[b, c]);
    assert_eq!(glued(&s, first), [(a, "right"), (b, "left")]);
    assert_eq!(glued(&s, second), [(b, "bottom"), (c, "top")]);
}

#[test]
fn a_connector_to_a_shape_that_stays_on_a_locked_layer_keeps_its_points_and_so_does_the_other() {
    let mut s = blank_session();
    let [a, b, c] = [(2.0, 8.0), (5.0, 8.0), (5.0, 5.0)].map(|(x, y)| box_at(&mut s, x, y));
    let turned = join(&mut s, a, b);
    let kept = join_at(&mut s, (b, "right"), (c, "right"));
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [c], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    turn(&mut s, "rotate_right", &[]);
    assert_pins("A and B turn about their own middle, C stays", &s, &[a, b, c], &[(3.5, 9.0), (3.5, 7.0), (5.0, 5.0)]);
    assert_eq!(glued(&s, turned), [(a, "right"), (b, "left")]);
    assert_eq!(glued(&s, kept), [(b, "right"), (c, "right")]);
}

// ---- glue to a whole shape stays so ---------------------------------------------------------------------------------

/// How an end of a file's connector is glued: the shape, and the number of its connection point, or none for the whole of the shape.
type Glue = (u32, Option<u32>);

/// A connector as a file holds it, from the end `begin` saved at `from` to the end `end` saved at `to`, and its two `Connect` elements. An end glued to a point holds the formula that
/// reads the point and has `ToPart` 100 plus its number; one glued to the whole of a shape holds the formula of that glue, a trigger that names the shape, and `ToPart` 3.
fn file_connector(id: u32, (begin, from): (Glue, P), (end, to): (Glue, P)) -> (String, String) {
    let (mut cells, mut rows) = (String::new(), String::new());
    for ((target, point), at, x, y, from_part, own, other) in
        [(begin, from, "BeginX", "BeginY", 9, "BegTrigger", "EndTrigger"), (end, to, "EndX", "EndY", 12, "EndTrigger", "BegTrigger")]
    {
        let (formula, to_cell, to_part) = match point {
            Some(ix) => {
                let n = ix + 1;
                (format!("PAR(PNT(Sheet.{target}!Connections.X{n},Sheet.{target}!Connections.Y{n}))"), format!("Connections.X{n}"), 100 + ix)
            }
            None => {
                cells += &format!(r#"<Cell N="{own}" V="2" F="_XFTRIGGER(Sheet.{target}!EventXFMod)"/>"#);
                (format!("_WALKGLUE({own},{other},WalkPreference)"), "PinX".to_owned(), 3)
            }
        };
        cells += &format!(r#"<Cell N="{x}" V="{}" F="{formula}"/><Cell N="{y}" V="{}" F="{formula}"/>"#, at.0, at.1);
        rows +=
            &format!(r#"<Connect FromSheet="{id}" FromCell="{x}" FromPart="{from_part}" ToSheet="{target}" ToCell="{to_cell}" ToPart="{to_part}"/>"#);
    }
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let (width, angle) = (dx.hypot(dy), dy.atan2(dx));
    let (px, py, half) = ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0, width / 2.0);
    cells += &format!(
        r#"<Cell N="PinX" V="{px}" F="(BeginX+EndX)/2"/><Cell N="PinY" V="{py}" F="(BeginY+EndY)/2"/><Cell N="Width" V="{width}" F="SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"/>"#
    );
    cells += &format!(
        r#"<Cell N="Height" V="0"/><Cell N="LocPinX" V="{half}" F="Width*0.5"/><Cell N="LocPinY" V="0" F="Height*0.5"/><Cell N="Angle" V="{angle}" F="ATAN2(EndY-BeginY,EndX-BeginX)"/>"#
    );
    cells += &format!(
        r#"<Cell N="ObjType" V="2"/><Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="{width}"/><Cell N="Y" V="0"/></Row></Section>"#
    );
    (shape(id, &cells), rows)
}

/// J as a file holds it: boxes of 2 by 1 with a connection point on the middle of each side (0 right, 1 left, 2 top, 3 bottom), A (1) at (2, 8), B (2) at (5, 8), C (3) at (5, 5) and
/// the loose D (4) at (2, 3); connector 5 from A's right side to B's left one and connector 6 from B's bottom to C's top, glued as `first` and `second` say.
fn j_of_a_file(first: [Glue; 2], second: [Glue; 2]) -> (Session, Dir) {
    j_and_loose_boxes(first, second, &[])
}

/// [`j_of_a_file`] and more loose boxes of 2 by 1, each as its shape number and the place of its pin.
fn j_and_loose_boxes(first: [Glue; 2], second: [Glue; 2], loose: &[(u32, f64, f64)]) -> (Session, Dir) {
    let boxes: String = [(1, 2.0, 8.0), (2, 5.0, 8.0), (3, 5.0, 5.0), (4, 2.0, 3.0)]
        .iter()
        .chain(loose)
        .map(|(id, x, y)| shape_with(*id, r#" Master="7""#, &format!(r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="{y}"/>"#)))
        .collect();
    let (ab, ab_rows) = file_connector(5, (first[0], (3.0, 8.0)), (first[1], (4.0, 8.0)));
    let (bc, bc_rows) = file_connector(6, (second[0], (5.0, 7.5)), (second[1], (5.0, 5.5)));
    let page = PageSpec::new(1, "Page-1")
        .sheet(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#)
        .shapes(&format!("{boxes}{ab}{bc}"))
        .connects(&format!("{ab_rows}{bc_rows}"));
    let dir = Dir::new();
    let path = dir.path("j.vsdx");
    std::fs::write(&path, VsdxBuilder::new().master(MasterSpec::new(7, "Box").shapes(&box_master())).page(page).build()).unwrap();
    (reopened(&path), dir)
}

/// The shape and the `ToPart` of each end of connector `c`, the begin and then the end. Each end has one `Connect` row.
fn parts(s: &Session, c: u32) -> [(u32, u32); 2] {
    let page = doc(s).page(1).unwrap();
    ["BeginX", "EndX"].map(|cell| {
        let rows: Vec<_> = page.connects.iter().filter(|r| r.from_sheet == c && r.from_cell.as_deref() == Some(cell)).collect();
        assert_eq!(rows.len(), 1, "connector {c} has one row for {cell}");
        (rows[0].to_sheet, rows[0].to_part.unwrap())
    })
}

/// Asserts where the begin and the end of connector `c` are.
fn assert_ends(what: &str, s: &Session, c: u32, want: [P; 2]) {
    let d = doc(s);
    let got = [(num(d, c, "BeginX"), num(d, c, "BeginY")), (num(d, c, "EndX"), num(d, c, "EndY"))];
    assert!(near_p(got[0], want[0]) && near_p(got[1], want[1]), "{what}: connector {c} is at {got:?}, want {want:?}");
}

#[test]
fn a_connector_glued_to_whole_shapes_stays_so_and_takes_the_sides_that_face_each_other() {
    let (mut s, _dir) = j_of_a_file([(1, None), (2, None)], [(2, None), (3, None)]);
    let whole = ([(1, 3), (2, 3)], [(2, 3), (3, 3)]);
    assert_eq!((parts(&s, 5), parts(&s, 6)), whole);
    let answer = turned_in_one_step(&mut s, "rotate_right", &[]);
    assert!(answer.get("not_reglued").is_none(), "no end is glued again, so there is nothing to count: {answer}");
    assert_pins("J turned right", &s, &[1, 2, 3, 4], &[(5.5, 7.5), (5.5, 5.5), (1.5, 5.5), (2.0, 3.0)]);
    assert_eq!((parts(&s, 5), parts(&s, 6)), whole, "the glue is still to the whole shapes");
    assert_ends("from A's bottom to B's top", &s, 5, [(5.5, 7.0), (5.5, 6.0)]);
    assert_ends("from B's left to C's right", &s, 6, [(4.5, 5.5), (2.5, 5.5)]);
    let line = route(doc(&s), 5);
    assert!(line.iter().all(|p| (p.0 - 5.5).abs() < 1.0e-6 && p.1 > 6.0 - 1.0e-6 && p.1 < 7.0 + 1.0e-6), "straight down: {line:?}");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((parts(&s, 5), parts(&s, 6)), whole);
    assert_ends("from A's right to B's left again", &s, 5, [(3.0, 8.0), (4.0, 8.0)]);
}

#[test]
fn an_end_glued_to_a_point_stays_on_it_while_the_other_end_stays_glued_to_the_whole_shape() {
    // Connector 5 begins on the whole of A and ends on B's left point; connector 6 begins on B's bottom point and ends on the whole of C.
    let (mut s, _dir) = j_of_a_file([(1, None), (2, Some(1))], [(2, Some(3)), (3, None)]);
    turned_in_one_step(&mut s, "rotate_right", &[]);
    assert_eq!(parts(&s, 5), [(1, 3), (2, 101)], "the whole of A, and B's left point");
    assert_eq!(parts(&s, 6), [(2, 103), (3, 3)], "B's bottom point, and the whole of C");
    let d = doc(&s);
    assert!(near_p((num(d, 5, "EndX"), num(d, 5, "EndY")), (4.5, 5.5)), "connector 5 ends at B's left point, now at (4.5, 5.5)");
    assert!(near_p((num(d, 6, "BeginX"), num(d, 6, "BeginY")), (5.5, 5.0)), "connector 6 begins at B's bottom point, now at (5.5, 5)");
}

// ---- point glue stays and the push with nothing selected -----------------------------------------------

#[test]
fn rotate_right_with_nothing_selected_keeps_every_end_on_the_connection_point_it_has() {
    // The first connector from A's right point (row 0 here) to B's left point (row 1), the second from B's bottom point (3) to C's top point (2).
    let (mut s, _dir) = j_of_a_file([(1, Some(0)), (2, Some(1))], [(2, Some(3)), (3, Some(2))]);
    let glue = ([(1, 100), (2, 101)], [(2, 103), (3, 102)]);
    assert_eq!((parts(&s, 5), parts(&s, 6)), glue);
    let answer = turned_in_one_step(&mut s, "rotate_right", &[]);
    assert!(answer.get("not_reglued").is_none(), "no end is glued again, so there is nothing to count: {answer}");
    assert_pins("J turned right", &s, &[1, 2, 3, 4], &[(5.5, 7.5), (5.5, 5.5), (1.5, 5.5), (2.0, 3.0)]);
    assert_eq!((parts(&s, 5), parts(&s, 6)), glue, "every end is on the point it was on, and none is on the whole of a shape");
    assert_ends("A's right point, now at (6.5, 7.5), to B's left point, now at (4.5, 5.5)", &s, 5, [(6.5, 7.5), (4.5, 5.5)]);
    assert_ends("B's bottom point to C's top point", &s, 6, [(5.5, 5.0), (1.5, 6.0)]);
    let line = route(doc(&s), 5);
    assert!(
        near_p(line[0], (6.5, 7.5)) && near_p(line[line.len() - 1], (4.5, 5.5)),
        "the connector is routed again from where its ends are: {line:?}"
    );
    run(&mut s, "edit.undo", json!({}));
    assert_pins("J as it was", &s, &[1, 2, 3, 4], &[(2.0, 8.0), (5.0, 8.0), (5.0, 5.0), (2.0, 3.0)]);
    assert_eq!((parts(&s, 5), parts(&s, 6)), glue, "undo gives back every glue");
    assert_ends("A's right point to B's left point as before", &s, 5, [(3.0, 8.0), (4.0, 8.0)]);
}

#[test]
fn rotate_left_with_nothing_selected_keeps_the_points_too() {
    let (mut s, _dir) = j_of_a_file([(1, Some(0)), (2, Some(1))], [(2, Some(3)), (3, Some(2))]);
    let glue = ([(1, 100), (2, 101)], [(2, 103), (3, 102)]);
    turned_in_one_step(&mut s, "rotate_left", &[]);
    assert_pins("J turned left", &s, &[1, 2, 3, 4], &[(1.5, 5.5), (1.5, 7.5), (5.5, 7.5), (2.0, 3.0)]);
    assert_eq!((parts(&s, 5), parts(&s, 6)), glue);
}

#[test]
fn a_selections_turn_of_a_file_keeps_all_four_ends_on_their_points_and_pushes_the_part_off_the_loose_box() {
    // As the census read it (fixture J, A and B selected, Rotate Right, both connectors glued to points): A (2, 6.875), B (2, 4.875), C (2, 1.875), and every end on its point.
    let (mut s, _dir) = j_of_a_file([(1, Some(0)), (2, Some(1))], [(2, Some(3)), (3, Some(2))]);
    let glue = ([(1, 100), (2, 101)], [(2, 103), (3, 102)]);
    turned_in_one_step(&mut s, "rotate_right", &[1, 2]);
    assert_pins("A, B, C, D", &s, &[1, 2, 3, 4], &[(2.0, 6.875), (2.0, 4.875), (2.0, 1.875), (2.0, 3.0)]);
    assert_eq!((parts(&s, 5), parts(&s, 6)), glue, "every end is on the point it was on");
    assert_ends("A's right point to B's left point", &s, 5, [(3.0, 6.875), (1.0, 4.875)]);
    assert_ends("B's bottom point to C's top point", &s, 6, [(2.0, 4.375), (2.0, 2.375)]);
}

#[test]
fn a_whole_set_with_whole_shape_glue_is_pushed_clear_of_a_loose_box_with_nothing_selected() {
    // J with whole-shape glue and a loose 2 by 1 box E at (1.5, 5.5), where C would land.
    let (mut s, _dir) = j_and_loose_boxes([(1, None), (2, None)], [(2, None), (3, None)], &[(9, 1.5, 5.5)]);
    let e = 9;
    let whole = ([(1, 3), (2, 3)], [(2, 3), (3, 3)]);
    turned_in_one_step(&mut s, "rotate_right", &[]);
    assert_pins("A, B, C, D, E", &s, &[1, 2, 3, 4, e], &[(5.5, 6.375), (5.5, 4.375), (1.5, 4.375), (2.0, 3.0), (1.5, 5.5)]);
    for id in [1, 2, 3, 4, e] {
        assert_eq!(held(doc(&s), id, "Angle").unwrap_or(0.0), 0.0, "shape {id} turned");
    }
    assert_eq!((parts(&s, 5), parts(&s, 6)), whole, "the glue is still to the whole shapes");
    run(&mut s, "edit.undo", json!({}));
    assert_pins("A, B, C as before", &s, &[1, 2, 3], &[(2.0, 8.0), (5.0, 8.0), (5.0, 5.0)]);
}
