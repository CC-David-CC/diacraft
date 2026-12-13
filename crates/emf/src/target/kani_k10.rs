//! Kani proofs of group K10 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! **The numbers of the points records** (MS-EMF's 16-bit and 32-bit point records): the field size of a polypolygon record
//! ([`polypolygon_fields`]), whether a coordinate fits the 16-bit records ([`fits16`]), the box of a record's points ([`box_of`]) and that box
//! grown by half a pen's width ([`grow_box`]).

use super::*;

/// `polypolygon_fields` with the step a 16-bit (4) or 32-bit (8) point record writes: for **every** count of figures and of points, the
/// size is exactly 24 + 4 × figures + step × points, or `None` when that passes a `usize`; never a wrapped size.
macro_rules! fields_of_step {
    ($name:ident, $step:literal) => {
        #[kani::proof]
        fn $name() {
            let (figures, points): (usize, usize) = (kani::any(), kani::any());
            let want = 4 * figures as u128 + $step * points as u128 + 24;
            let got = polypolygon_fields(figures, points, $step);
            if want <= usize::MAX as u128 {
                assert!(got == Some(want as usize));
            } else {
                assert!(got.is_none());
            }
            kani::cover!(got.is_none(), "a size past usize");
            kani::cover!(got == Some(usize::MAX - 3), "the largest size a whole number of words can be");
        }
    };
}

fields_of_step!(the_fields_of_a_sixteen_bit_polypolygon_are_its_exact_size_or_none, 4);
fields_of_step!(the_fields_of_a_thirty_two_bit_polypolygon_are_its_exact_size_or_none, 8);

/// `polypolygon_fields` with **any** step: the same law, 24 + 4 × figures + step × points exactly or `None` past a `usize`.
#[kani::proof]
fn the_fields_of_a_polypolygon_of_any_step_are_its_exact_size_or_none() {
    let (figures, points, step): (usize, usize, usize) = (kani::any(), kani::any(), kani::any());
    // The product of two usize fits a u128, but the sum after it may not: past a u128 is past a usize too.
    let want = ((points as u128) * (step as u128)).checked_add(4 * figures as u128 + 24);
    let got = polypolygon_fields(figures, points, step);
    match want {
        Some(w) if w <= usize::MAX as u128 => {
            assert!(got == Some(w as usize));
        }
        _ => {
            assert!(got.is_none());
        }
    }
}

/// `fits16`: a coordinate fits the 16-bit records exactly when the two bytes `write_points` writes for it (`v as u16`) read back, as the
/// signed 16-bit value of MS-EMF's `PointS`, to the same coordinate. So no 16-bit record moves a point.
#[kani::proof]
fn a_coordinate_fits_the_sixteen_bit_records_exactly_when_its_two_bytes_read_back_as_it() {
    let v: i32 = kani::any();
    assert!(fits16(v) == (i32::from(v as u16 as i16) == v));
    kani::cover!(fits16(v) & (v < 0), "a negative coordinate that fits");
    kani::cover!(!fits16(v) & (v > 0), "a coordinate too large");
}

/// `box_of` of up to four points: each point lies inside the box, both edges in, and each edge is a coordinate of one of the points (the
/// box is the least that holds them). No points give the empty box, every edge past the other.
#[kani::proof]
#[kani::unwind(5)]
fn the_box_of_up_to_four_points_holds_each_point_and_each_edge_is_one_of_theirs() {
    let pts: [[i32; 2]; 4] = kani::any();
    let n: usize = kani::any();
    kani::assume(n <= 4);
    let some = &pts[..n];
    let b = box_of(some);
    for p in some {
        assert!(b[0] <= p[0] && p[0] <= b[2] && b[1] <= p[1] && p[1] <= b[3]);
    }
    if n == 0 {
        assert!(b[0] == i32::MAX && b[1] == i32::MAX && b[2] == i32::MIN && b[3] == i32::MIN);
    } else {
        assert!(some.iter().any(|p| p[0] == b[0]));
        assert!(some.iter().any(|p| p[1] == b[1]));
        assert!(some.iter().any(|p| p[0] == b[2]));
        assert!(some.iter().any(|p| p[1] == b[3]));
    }
    kani::cover!((n == 4) & (b[0] < b[2]) & (b[1] < b[3]), "four points of a box with an area");
}

/// `grow_box`: each edge moves out by `grow` (in by a negative one) exactly, and stops at the end of an `i32` instead of wrapping; a box
/// grown by a width of no less than nothing holds the box.
#[kani::proof]
fn a_grown_box_moves_each_edge_by_grow_and_stops_at_the_ends_of_an_i32() {
    let b: [i32; 4] = kani::any();
    let grow: i32 = kani::any();
    let g = grow_box(b, grow);
    let held = |v: i64| v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
    let d = i64::from(grow);
    assert!(g[0] == held(i64::from(b[0]) - d) && g[1] == held(i64::from(b[1]) - d));
    assert!(g[2] == held(i64::from(b[2]) + d) && g[3] == held(i64::from(b[3]) + d));
    if grow >= 0 {
        assert!(g[0] <= b[0] && g[1] <= b[1] && g[2] >= b[2] && g[3] >= b[3]);
    }
    kani::cover!((grow > 0) & (g[0] == i32::MIN) & (b[0] > i32::MIN), "an edge stopped at the least i32");
    kani::cover!((grow > 0) & (g[3] == i32::MAX) & (b[3] < i32::MAX), "an edge stopped at the largest i32");
}
