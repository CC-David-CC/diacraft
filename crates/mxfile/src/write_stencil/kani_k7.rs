//! Kani proofs of group K7 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! What the writer of a stencil counts and leaves out:
//! - **`rows`** of a path is one row for each segment and [`ARC_ROWS`] for each `arc`, the count the reader's own harness holds `model::stencil`'s `Figure::rows` to (its
//!   commands and these segments are the same six kinds, numbered alike in both harnesses), so the writer counts the rows the reader counts for the same commands, and
//!   its check against `MAX_STENCIL_ROWS` is the reader's; an ellipse is one row.
//! - **`draws`** of a path is true exactly when a segment other than a `move` and a `close` follows a `move` (the reader draws nothing before the first), and of an
//!   ellipse exactly when both its sides are numbers above nought and below infinity.
//!
//! Paths of up to four segments, the kind of each free; the points are fixed, since neither function looks at them. An ellipse's sides are any two numbers.

use super::{Figure, Segment, draws, rows};
use crate::model::ARC_ROWS;

/// The most segments of a path.
const MOST: usize = 4;

/// A segment of any kind, by its number (the order of [`Segment`]'s kinds, the reader's harness numbers its commands the same): 0 `Move`, 1 `Line`, 2 `Quad`, 3
/// `Curve`, 4 `Arc`, 5 `Close`.
fn segment(kind: u8) -> Segment {
    match kind {
        0 => Segment::Move { x: 0.0, y: 0.0 },
        1 => Segment::Line { x: 3.0, y: 4.0 },
        2 => Segment::Quad { x1: 1.0, y1: 1.0, x2: 3.0, y2: 4.0 },
        3 => Segment::Curve { x1: 1.0, y1: 1.0, x2: 2.0, y2: 2.0, x3: 3.0, y3: 4.0 },
        4 => Segment::Arc { rx: 2.0, ry: 1.0, rotation: 0.0, large: false, sweep: true, x: 3.0, y: 4.0 },
        _ => Segment::Close,
    }
}

/// The kinds of a path of up to [`MOST`] segments, each free (0 to 5), with how many there are.
fn any_kinds() -> ([u8; MOST], usize) {
    let n: usize = kani::any();
    kani::assume(n <= MOST);
    let kinds: [u8; MOST] = kani::any();
    for kind in kinds {
        kani::assume(kind < 6);
    }
    (kinds, n)
}

/// The path of those kinds.
fn path(kinds: &[u8]) -> Figure {
    let mut segments = Vec::with_capacity(MOST);
    for kind in kinds {
        segments.push(segment(*kind));
    }
    Figure::Path(segments)
}

/// `rows` of every path of up to four segments is one row for each segment and [`ARC_ROWS`] for each `arc`; an ellipse is one row.
#[kani::proof]
#[kani::unwind(6)]
fn the_writer_counts_one_row_a_segment_and_an_arcs_four_as_the_reader_does() {
    let (kinds, n) = any_kinds();
    let kinds = kinds.get(..n).unwrap_or_default();
    let mut arcs = 0usize;
    for kind in kinds {
        if *kind == 4 {
            arcs += 1;
        }
    }
    let got = rows(&path(kinds));
    assert!(got == n + arcs * (ARC_ROWS as usize - 1));
    assert!(rows(&Figure::Ellipse { x: 0.0, y: 0.0, w: 1.0, h: 1.0 }) == 1);
    kani::cover!(arcs == MOST, "four arcs");
    kani::cover!(got == 0, "an empty path");
}

/// `draws` of every path of up to four segments is true exactly when, at some place, a `move` comes before a segment that is neither a `move` nor a `close`.
#[kani::proof]
#[kani::unwind(6)]
fn a_path_draws_exactly_when_a_drawn_segment_follows_a_move() {
    let (kinds, n) = any_kinds();
    let kinds = kinds.get(..n).unwrap_or_default();
    let mut expected = false;
    for (i, first) in kinds.iter().enumerate() {
        for later in kinds.get(i + 1..).unwrap_or_default() {
            expected |= (*first == 0) & !matches!(*later, 0 | 5);
        }
    }
    let got = draws(&path(kinds));
    assert!(got == expected);
    kani::cover!(got, "a path that draws");
    kani::cover!(!got & (n == 2) & (kinds.first() == Some(&1)) & (kinds.get(1) == Some(&0)), "a line before the only move");
    kani::cover!(!got & (n == MOST), "four segments that draw nothing");
}

/// `draws` of an ellipse of **any** two sides is true exactly when both are above nought and below infinity: a side that is nought, negative, infinite or no number
/// draws nothing.
#[kani::proof]
fn an_ellipse_draws_exactly_when_both_sides_are_above_nought_and_below_infinity() {
    let w: f64 = kani::any();
    let h: f64 = kani::any();
    let got = draws(&Figure::Ellipse { x: 0.0, y: 0.0, w, h });
    let side = |s: f64| (s > 0.0) & (s < f64::INFINITY);
    assert!(got == (side(w) & side(h)));
    kani::cover!(got, "an ellipse that draws");
    kani::cover!(!got & w.is_nan(), "a side that is no number");
    kani::cover!(!got & (w == f64::INFINITY), "an infinite side");
}
