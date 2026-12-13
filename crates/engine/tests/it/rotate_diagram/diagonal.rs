//! Rotate Diagram of a diagonal link between boxes that are not square: census the reading of the
//! reference application, in words and numbers. A 12 by 12 inch page; two boxes of 2 by 1 inches, A (1, 9) and B (9.25, 1.0625); a connector glued from the whole of A to the whole of B;
//! nothing selected; Rotate Right four times. The boxes keep their sizes and do not turn: what turns is the gap between their edges on each axis, 6.25 across and 6.9375 down before the
//! first turn, and four turns put both back where they started.

use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape_with};
use serde_json::json;

use super::{P, assert_pins, file_connector, parts, turned_in_one_step};
use crate::connect_whole::reopened;
use crate::edit::{doc, num};
use crate::edit_foreign::{Dir, box_master};
use crate::run;

/// A (shape 1) and B (shape 2) after each Rotate Right, as the census read them.
const TURNS: [[P; 2]; 4] =
    [[(9.59375, 8.65625), (0.65625, 1.40625)], [(9.25, 1.0625), (1.0, 9.0)], [(0.65625, 1.40625), (9.59375, 8.65625)], [(1.0, 9.0), (9.25, 1.0625)]];

/// The census's drawing as a file holds it: boxes of 2 by 1 with a connection point on the middle of each side, A (1) at (1, 9) and B (2) at (9.25, 1.0625), and connector 3 glued from
/// the whole of A, at the middle of A's bottom side (1, 8.5), to the whole of B, at the middle of B's left side (8.25, 1.0625).
fn census_drawing() -> (Session, Dir) {
    two_boxes([(1.0, 9.0), (9.25, 1.0625)], [(1.0, 8.5), (8.25, 1.0625)])
}

/// A 12 by 12 inch page with boxes of 2 by 1, A (1) and B (2) at `places`, and connector 3 glued from the whole of A to the whole of B, its ends saved at `ends`.
fn two_boxes(places: [P; 2], ends: [P; 2]) -> (Session, Dir) {
    let boxes: String = [(1, places[0]), (2, places[1])]
        .iter()
        .map(|(id, (x, y))| shape_with(*id, r#" Master="7""#, &format!(r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="{y}"/>"#)))
        .collect();
    let (connector, rows) = file_connector(3, ((1, None), ends[0]), ((2, None), ends[1]));
    let page = PageSpec::new(1, "Page-1")
        .sheet(r#"<Cell N="PageWidth" V="12"/><Cell N="PageHeight" V="12"/>"#)
        .shapes(&format!("{boxes}{connector}"))
        .connects(&rows);
    let dir = Dir::new();
    let path = dir.path("k5.vsdx");
    std::fs::write(&path, VsdxBuilder::new().master(MasterSpec::new(7, "Box").shapes(&box_master())).page(page).build()).unwrap();
    (reopened(&path), dir)
}

/// Each end of connector 3 is glued to the whole of its box: a `ToPart` of 3, and no connection point.
const WHOLE: [(u32, u32); 2] = [(1, 3), (2, 3)];

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

#[test]
fn four_right_turns_with_nothing_selected_bring_a_diagonal_link_back_as_the_census_read_it() {
    let (mut s, _dir) = census_drawing();
    assert_eq!(parts(&s, 3), WHOLE);
    let steps = s.history().unwrap().undo_len();
    for (k, want) in TURNS.iter().enumerate() {
        let r = turned_in_one_step(&mut s, "rotate_right", &[]);
        assert_eq!(r["moved"].as_u64(), Some(2), "turn {}: {r}", k + 1);
        assert_pins(&format!("A and B after turn {}", k + 1), &s, &[1, 2], want);
        assert_eq!(parts(&s, 3), WHOLE, "turn {}: both ends are still glued to the whole of their boxes", k + 1);
        if k == 0 {
            // The census read the end at the middle of B's right side, (1.65625, 1.40625), and the begin at the middle of A's bottom side, (9.59375, 8.15625). The begin is the side
            // the router takes for whole-shape glue, which before any turn leaves A by its right side where the census read its bottom one; so the begin is on a side of A that
            // faces B, its left or its bottom.
            let d = doc(&s);
            let (begin, end) = ((num(d, 3, "BeginX"), num(d, 3, "BeginY")), (num(d, 3, "EndX"), num(d, 3, "EndY")));
            assert!(near(end, (1.65625, 1.40625)), "the end is at {end:?}, the middle of B's right side is (1.65625, 1.40625)");
            assert!(near(begin, (8.59375, 8.65625)) || near(begin, (9.59375, 8.15625)), "the begin is at {begin:?}, on no side of A that faces B");
        }
    }
    // Every turn was its own step: four undos give back the drawing as it was opened.
    assert_eq!(s.history().unwrap().undo_len(), steps + 4);
    run(&mut s, "edit.undo", json!({}));
    assert_pins("A and B undone to turn 3", &s, &[1, 2], &TURNS[2]);
    for _ in 0..3 {
        run(&mut s, "edit.undo", json!({}));
    }
    assert_eq!(s.history().unwrap().undo_len(), steps);
    assert_pins("A and B as drawn", &s, &[1, 2], &TURNS[3]);
    assert_eq!(parts(&s, 3), WHOLE);
}

#[test]
fn four_left_turns_bring_it_back_and_a_left_turn_undoes_a_right_one() {
    let (mut s, _dir) = census_drawing();
    turned_in_one_step(&mut s, "rotate_left", &[]);
    // The mirror of the first right turn: the gaps turn the other way about the same middle, (5.125, 5.03125).
    assert_pins("A and B after a left turn", &s, &[1, 2], &[(0.65625, 1.40625), (9.59375, 8.65625)]);
    for _ in 0..3 {
        turned_in_one_step(&mut s, "rotate_left", &[]);
    }
    assert_pins("A and B after four left turns", &s, &[1, 2], &TURNS[3]);
    turned_in_one_step(&mut s, "rotate_right", &[]);
    turned_in_one_step(&mut s, "rotate_left", &[]);
    assert_pins("A and B after a right turn and a left one", &s, &[1, 2], &TURNS[3]);
    assert_eq!(parts(&s, 3), WHOLE);
}

#[test]
fn a_selection_of_both_turns_b_about_a_with_both_gaps_and_four_turns_bring_it_back() {
    // A has nothing upstream, so it stays; B goes 6.9375 left of A's left edge and 6.25 below its bottom edge.
    let (mut s, _dir) = census_drawing();
    turned_in_one_step(&mut s, "rotate_right", &[1, 2]);
    assert_pins("A stays, B turned about it", &s, &[1, 2], &[(1.0, 9.0), (1.0 - 8.9375, 9.0 - 7.25)]);
    for _ in 0..3 {
        turned_in_one_step(&mut s, "rotate_right", &[1, 2]);
    }
    assert_pins("A and B after four turns of the selection", &s, &[1, 2], &TURNS[3]);
    assert_eq!(parts(&s, 3), WHOLE);
}

#[test]
fn the_flips_mirror_a_diagonal_link_about_the_middle_of_its_box() {
    let (mut s, _dir) = census_drawing();
    turned_in_one_step(&mut s, "flip_horizontal", &[]);
    assert_pins("flipped across", &s, &[1, 2], &[(9.25, 9.0), (1.0, 1.0625)]);
    turned_in_one_step(&mut s, "flip_vertical", &[]);
    assert_pins("and flipped up and down", &s, &[1, 2], &[(9.25, 1.0625), (1.0, 9.0)]);
    turned_in_one_step(&mut s, "flip_vertical", &[]);
    turned_in_one_step(&mut s, "flip_horizontal", &[]);
    assert_pins("each flip twice is no flip", &s, &[1, 2], &TURNS[3]);
    assert_eq!(parts(&s, 3), WHOLE);
}

#[test]
fn a_straight_link_keeps_the_offset_of_its_middles_across_it_and_the_gap_along_it() {
    // A (3, 6) and B (6, 6.5), 2 by 1, the connector from the whole of A to the whole of B, straight across the 0.5 the two overlap up and down, (4, 6.25) to
    // (5, 6.25). Rotate Right: B goes below A with the edges 1 apart, as they were across, and stays 0.5 right of A, its middle 0.5 from A's as it was up and down.
    let (mut s, _dir) = two_boxes([(3.0, 6.0), (6.0, 6.5)], [(4.0, 6.25), (5.0, 6.25)]);
    let steps = s.history().unwrap().undo_len();
    turned_in_one_step(&mut s, "rotate_right", &[]);
    assert_pins("A and B after one turn", &s, &[1, 2], &[(4.25, 7.25), (4.75, 5.25)]);
    assert_eq!(parts(&s, 3), WHOLE, "both ends are still glued to the whole of their boxes");
    // The census read one straight line through the middle of the 1.5 the two now overlap across, (4.5, 6.75) to (4.5, 5.75). The router places a whole-shape end where it
    // routes, which here is the middle of each side, so each end is asserted on the side that faces the other box: A's bottom and B's top.
    let d = doc(&s);
    let (begin, end) = ((num(d, 3, "BeginX"), num(d, 3, "BeginY")), (num(d, 3, "EndX"), num(d, 3, "EndY")));
    assert!((begin.1 - 6.75).abs() < 1.0e-6 && (3.25..=5.25).contains(&begin.0), "the begin is at {begin:?}, not on A's bottom side");
    assert!((end.1 - 5.75).abs() < 1.0e-6 && (3.75..=5.75).contains(&end.0), "the end is at {end:?}, not on B's top side");
    // Turns 2 to 4, as the census read them: the link turns on round, and the fourth turn puts both back.
    for (k, want) in [[(6.0, 6.5), (3.0, 6.0)], [(4.75, 5.25), (4.25, 7.25)], [(3.0, 6.0), (6.0, 6.5)]].iter().enumerate() {
        turned_in_one_step(&mut s, "rotate_right", &[]);
        assert_pins(&format!("A and B after turn {}", k + 2), &s, &[1, 2], want);
        assert_eq!(parts(&s, 3), WHOLE, "turn {}", k + 2);
    }
    assert_eq!(s.history().unwrap().undo_len(), steps + 4, "every turn is its own step");
}

#[test]
fn an_offset_across_a_link_longer_than_the_other_axis_holds_comes_apart_and_four_turns_do_not_bring_it_back() {
    // A (3, 8) and B (4.5, 3), 2 by 1, the connector from the whole of A to the whole of B. B is 1.5 right of A, which their widths overlap (half of
    // them add up to 2), and 5 below it. Rotate Right: B goes left of A with the edges 4 apart, as they were up and down, and 1.5 below it, past the 1 that half their heights
    // add up to: after the turn the boxes are 0.5 apart up and down too.
    let (mut s, _dir) = two_boxes([(3.0, 8.0), (4.5, 3.0)], [(3.75, 7.5), (3.75, 3.5)]);
    let steps = s.history().unwrap().undo_len();
    turned_in_one_step(&mut s, "rotate_right", &[]);
    assert_pins("A and B after one turn", &s, &[1, 2], &[(6.75, 6.25), (0.75, 4.75)]);
    assert_eq!(parts(&s, 3), WHOLE, "both ends are still glued to the whole of their boxes");
    // The census read the end at the middle of B's right side and the begin at the middle of A's bottom side, (6.75, 5.75); the router takes A's left side, (5.75, 6.25).
    let d = doc(&s);
    let (begin, end) = ((num(d, 3, "BeginX"), num(d, 3, "BeginY")), (num(d, 3, "EndX"), num(d, 3, "EndY")));
    assert!(near(end, (1.75, 4.75)), "the end is at {end:?}, the middle of B's right side is (1.75, 4.75)");
    assert!(near(begin, (5.75, 6.25)) || near(begin, (6.75, 5.75)), "the begin is at {begin:?}, on no side of A that faces B");
    // Turns 2 to 4, as the census read them: the next turns keep the 0.5 gap up and down, so the fourth turn does not put the two back. A is 0.5 left of where it started and
    // B 0.5 right: B ends 2.5 right of A, not 1.5 (the limit of the rule).
    for (k, want) in [[(5.0, 3.0), (2.5, 8.0)], [(0.75, 4.75), (6.75, 6.25)], [(2.5, 8.0), (5.0, 3.0)]].iter().enumerate() {
        turned_in_one_step(&mut s, "rotate_right", &[]);
        assert_pins(&format!("A and B after turn {}", k + 2), &s, &[1, 2], want);
        assert_eq!(parts(&s, 3), WHOLE, "turn {}", k + 2);
    }
    assert_eq!(s.history().unwrap().undo_len(), steps + 4, "every turn is its own step");
}
