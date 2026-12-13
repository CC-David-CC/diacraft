//! The numbers a parsed element is repaired with: a negative size turned positive, a label position held on its
//! path, and the box of a path's points. Every coordinate that reaches them is finite and within 1,000,000 (`repair` refuses the rest first).
use super::*;

/// `turned` for **every** finite position and size within 1,000,000: the size it gives is never negative and is the size's own length, a size of 0 or
/// more is kept as it is, and a negative one moves the position by it, so that the box keeps its place to within a billionth of a pixel (one rounding).
#[kani::proof]
fn a_turned_size_is_never_negative_and_the_box_keeps_its_place() {
    let at: f64 = kani::any();
    let size: f64 = kani::any();
    kani::assume(at.is_finite() && size.is_finite() && at.abs() <= 1_000_000.0 && size.abs() <= 1_000_000.0);
    let (to, length) = turned(at, size);
    assert!(to.is_finite() && length.is_finite());
    assert!(length >= 0.0);
    if size >= 0.0 {
        assert!(to == at && length == size);
    } else {
        assert!(length == -size);
        assert!(((to + length) - at).abs() <= 1e-9);
    }
    kani::cover!(size < 0.0, "a negative size");
    kani::cover!(size > 0.0, "a positive size");
}

/// `held_on_path` for **every** `f64`: no position for one that is no number; a position from 0 to 1 is kept exactly and not counted; any other is
/// moved to the end it lies past, and counted.
#[kani::proof]
fn a_label_position_is_held_between_the_ends_of_its_path() {
    let v: f64 = kani::any();
    let (held, clamped) = held_on_path(v);
    match held {
        None => {
            assert!(!v.is_finite() && !clamped);
        }
        Some(h) => {
            assert!(v.is_finite());
            assert!((0.0..=1.0).contains(&h));
            assert!(clamped != (0.0..=1.0).contains(&v));
            if clamped {
                assert!(h == if v < 0.0 { 0.0 } else { 1.0 });
            } else {
                assert!(h == v);
            }
        }
    }
    kani::cover!(clamped & (v < 0.0), "a position before the start");
    kani::cover!(clamped & (v > 1.0), "a position past the end");
    kani::cover!(held.is_none(), "no number");
}

/// `points_box` for **every** list of up to three finite points: none only for no points; otherwise its low corner is at or below its high corner,
/// every point lies within it, and each of its four sides passes through a point.
#[kani::proof]
#[kani::unwind(5)]
fn the_box_of_points_holds_every_point_and_each_side_touches_one() {
    let all: [[f64; 2]; 3] = kani::any();
    let n: usize = kani::any_where(|n| *n <= 3);
    let points = &all[..n];
    kani::assume(points.iter().flatten().all(|v| v.is_finite()));
    match points_box(points) {
        None => {
            assert!(n == 0);
        }
        Some((lo, hi)) => {
            assert!(n > 0);
            for axis in 0..2 {
                assert!(lo[axis] <= hi[axis]);
                assert!(points.iter().all(|p| lo[axis] <= p[axis] && p[axis] <= hi[axis]));
                assert!(points.iter().any(|p| p[axis] == lo[axis]));
                assert!(points.iter().any(|p| p[axis] == hi[axis]));
            }
        }
    }
    kani::cover!(n == 3, "three points");
}
