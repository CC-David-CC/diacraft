//! (ours; on census, read 2026-12-12; the owner's ruling (a), census first):
//! where the two ends of a right-angle connector go when both are
//! glued to the whole of two boxes that lie on a slant from each other, apart on both axes, or apart on one and touching on the other.
//!
//! The census read a Dynamic connector glued to the whole of two 2 by 1 inch rectangles, A at (1, 9) and B at (9.25, 1.0625): its begin at the middle of A's **bottom** side and its
//! end at the middle of B's **left** side, a route of one bend. With the two places set as one Rotate Right leaves them, A at (9.59375, 8.65625) and B at (0.65625, 1.40625), it read
//! the begin at the middle of A's bottom side again and the end at the middle of B's right side. The pair nearest each other and LibreOffice's best route
//! both took A's right side and then its left, a route of two bends. Read a long, low slant, A at (6.75, 6.25) and B at (0.75, 4.75): the begin at the
//! middle of A's bottom side, (6.75, 5.75), and the end at the middle of B's right side, (1.75, 4.75). Read fresh connectors. A at (2, 8) and B at (9, 7), whose
//! boxes touch up and down: drawn from A to B, from (3, 8) on A's right side to (9, 7.5) on B's top; drawn from B to A, from (8, 7) on B's left side to (2, 7.5) on A's bottom.
//! A at (2, 8) and B at (6, 5.5): from (2, 7.5) on A's bottom to (5, 5.5) on B's left side. Read fresh connectors too. A at (6.75, 6.25) and B at (0.75, 4.75),
//! 0.5 in apart up and down: from (6.75, 5.75) on A's bottom to (1.75, 4.75) on B's right side, as after the turn. A at (2, 8) and B at (10, 6.75), 0.25 in apart up and down:
//! from (3, 8) on A's right side to (10, 7.25) on B's top. Read A at (2, 8) and B at (10, 6.625), 0.375 in apart up and down: from (3, 8) on A's right side to
//! (10, 7.125) on B's top; and A at (2, 8) and B at (4.5, 6.75), 0.25 in apart up and down and only 0.5 in across: from (3, 8) on A's right side to (4.5, 7.25) on B's top,
//! so the gap up and down decides, not its ratio to the gap across.
//!
//! **The rule.** The begin leaves its box by the top or the bottom side, the one that faces the other box, where the two boxes are apart up and down by more than three
//! eighths of an inch ([`SIDE_GAP`]), and by the left or the right side, the one that faces the other box, where they are apart up and down by that or less, or touch. The
//! end is at the middle of the side of its box that faces the begin's side across the other axis, so that the begin's first leg and the end's last meet in one bend. All
//! fourteen readings fit it. The readings put the edge somewhere in [0.375, 0.5) inches; the choice is 0.375 in, the page's default `AvenueSize` (the space Layout and
//! Routing keeps between shapes), as a fixed length; whether the edge follows that cell is not read. Four rules built before it failed: the side the line
//! between the middles leaves the begin's box by gave the long, low slant A's left side, the axis on which the middles are nearer gave the touching pair A's bottom, "up or
//! down wherever the boxes are apart up and down" gave the quarter-inch pair A's bottom, and an edge of a quarter inch gave the 0.375 in pair A's bottom.
//!
//! **Where it holds**, and nowhere else: a right-angle connector (not straight, curved or centre to centre); both ends glued to the whole of two shapes; each shape's box square to
//! the page with an area; the boxes apart on both axes, or apart on one and touching on the other (a pair that shares a stretch of an axis takes; a pair that
//! overlaps, or touches at a corner, keeps); each place a connection point of its shape where the shape has points, and on its box where it has none.
//! A connector of an `.odg` file, and every connector of a drawing that came from one, keeps, since LibreOffice places their ends whenever it loads the file. The
//! callers are in `glue.rs`.
//!
//! Our rule (on census, read 2026-12-12; the owner's ruling (a)): two boxes that share a stretch of one axis and are
//! apart on the other. The census read two 2 by 1 inch rectangles, A at (3, 6) and B at (6, 6.5), sharing y 6 to 6.5: the connector one straight leg through the middle of the
//! shared stretch, from (4, 6.25) on A's right side to (5, 6.25) on B's left side; with the two where one Rotate Right leaves them, A at (4.25, 7.25) and B at (4.75, 5.25),
//! sharing x 3.75 to 5.25, from (4.5, 6.75) on A's bottom side to (4.5, 5.75) on B's top side. The ends are on the sides that face each other, at the middle of the
//! shared stretch, on the box even where the shape has connection points (neither end the census read is at a rectangle's point), so the route is one straight leg. Boxes in
//! line (census) share the whole of a side, and their ends are the middles of the facing sides, as before. The same limits hold as.

use super::route::P;

/// Lengths closer than this are equal, as in `glue.rs`.
const NEAR: f64 = 1.0e-9;

/// A box on the page: its lower left and its upper right corner.
pub(crate) type Box2 = (P, P);

/// The box on the page of a shape whose four corners (in order round it) are `corners`, when it stands square to the page and has an area: each corner on a corner of the box of
/// the four. `None` for a box turned by other than a quarter turn, a line or a point, and corners that are not numbers.
pub(crate) fn square_box(corners: [P; 4]) -> Option<Box2> {
    if !corners.iter().all(|c| c.0.is_finite() && c.1.is_finite()) {
        return None;
    }
    let lo = corners.iter().fold((f64::INFINITY, f64::INFINITY), |m, c| (m.0.min(c.0), m.1.min(c.1)));
    let hi = corners.iter().fold((f64::NEG_INFINITY, f64::NEG_INFINITY), |m, c| (m.0.max(c.0), m.1.max(c.1)));
    let (w, h) = (hi.0 - lo.0, hi.1 - lo.1);
    if !(w.is_finite() && h.is_finite() && w > NEAR && h > NEAR) {
        return None;
    }
    // A corner within a millionth of the box's size of a corner of the box: a quarter turn's sine and cosine are not exact in floating point.
    let tolerance = w.max(h) * 1.0e-6;
    let on = |v: f64, a: f64, b: f64| (v - a).abs() <= tolerance || (v - b).abs() <= tolerance;
    corners.iter().all(|c| on(c.0, lo.0, hi.0) && on(c.1, lo.1, hi.1)).then_some((lo, hi))
}

/// The gap between the stretches `a0`..`a1` and `b0`..`b1` of one axis: more than [`NEAR`] where they are apart, within it of 0 where they touch, and less where they share a
/// stretch.
fn gap(a: (f64, f64), b: (f64, f64)) -> f64 {
    (b.0 - a.1).max(a.0 - b.1)
}

/// Whether the stretches `a0`..`a1` and `b0`..`b1` of one axis are apart: a gap between them, not a shared stretch or a touch.
fn apart(a: (f64, f64), b: (f64, f64)) -> bool {
    gap(a, b) > NEAR
}

/// Boxes apart up and down by this or less (drawing inches) are left by the side, as boxes that touch: census read 0.375 in left by the side
/// and half an inch left by the bottom, so the edge is a fit within [0.375, 0.5); 0.375 in is the page's default `AvenueSize`.
const SIDE_GAP: f64 = 0.375;

/// A gap this near [`SIDE_GAP`] is on it: a pin and a width read from cells do not subtract to it exactly.
const SIDE_GAP_TOLERANCE: f64 = 1.0e-6;

/// The places of the begin, on box `a`, and of the end, on box `b`, of a right-angle connector glued to the whole of both, when the boxes are apart on both
/// axes, or apart on one and touching on the other (see the module's words); `None` when they share a stretch of either axis or touch on both, or a number is not one.
pub(crate) fn slant_pair(a: Box2, b: Box2) -> Option<(P, P)> {
    let ((alo, ahi), (blo, bhi)) = (a, b);
    let (across, up) = (gap((alo.0, ahi.0), (blo.0, bhi.0)), gap((alo.1, ahi.1), (blo.1, bhi.1)));
    // Boxes that share a stretch of an axis, or touch at a corner, and numbers that are not ones: not this rule's.
    if !(across >= -NEAR && up >= -NEAR) || (across <= NEAR && up <= NEAR) {
        return None;
    }
    // Up or down where the boxes are apart up and down by more than three eighths of an inch; across where they are apart up and down by that or less, or touch.
    let upright = up > SIDE_GAP + SIDE_GAP_TOLERANCE;
    let ma = ((alo.0 + ahi.0) / 2.0, (alo.1 + ahi.1) / 2.0);
    let mb = ((blo.0 + bhi.0) / 2.0, (blo.1 + bhi.1) / 2.0);
    // The boxes apart or touching on each axis, and each with an area, make dx and dy no 0.
    let (dx, dy) = (mb.0 - ma.0, mb.1 - ma.1);
    let (begin, end) = if upright {
        ((ma.0, if dy > 0.0 { ahi.1 } else { alo.1 }), (if dx > 0.0 { blo.0 } else { bhi.0 }, mb.1))
    } else {
        ((if dx > 0.0 { ahi.0 } else { alo.0 }, ma.1), (mb.0, if dy > 0.0 { blo.1 } else { bhi.1 }))
    };
    [begin, end].iter().all(|p| p.0.is_finite() && p.1.is_finite()).then_some((begin, end))
}

/// The stretch that `a0`..`a1` and `b0`..`b1` of one axis share, when it is longer than [`NEAR`].
fn shared(a: (f64, f64), b: (f64, f64)) -> Option<(f64, f64)> {
    let (lo, hi) = (a.0.max(b.0), a.1.min(b.1));
    (hi - lo > NEAR).then_some((lo, hi))
}

/// The places of the begin, on box `a`, and of the end, on box `b`, of a right-angle connector glued to the whole of both, when the boxes share a stretch of
/// one axis and are apart on the other: each on the side of its box that faces the other, at the middle of the shared stretch (see the module's words). `None` for boxes apart on
/// both axes, boxes that overlap or touch, and numbers that are not ones.
pub(crate) fn shared_pair(a: Box2, b: Box2) -> Option<(P, P)> {
    let ((alo, ahi), (blo, bhi)) = (a, b);
    let (across, upright) = (((alo.0, ahi.0), (blo.0, bhi.0)), ((alo.1, ahi.1), (blo.1, bhi.1)));
    let (begin, end) = match (shared(across.0, across.1), shared(upright.0, upright.1)) {
        // Sharing x, apart on y: from the top or the bottom of `a` to the facing side of `b`, upright.
        (Some((lo, hi)), None) if apart(upright.0, upright.1) => {
            let x = (lo + hi) / 2.0;
            if blo.1 > ahi.1 { ((x, ahi.1), (x, blo.1)) } else { ((x, alo.1), (x, bhi.1)) }
        }
        // Sharing y, apart on x: from the left or the right of `a`, level.
        (None, Some((lo, hi))) if apart(across.0, across.1) => {
            let y = (lo + hi) / 2.0;
            if blo.0 > ahi.0 { ((ahi.0, y), (blo.0, y)) } else { ((alo.0, y), (bhi.0, y)) }
        }
        _ => return None,
    };
    [begin, end].iter().all(|p| p.0.is_finite() && p.1.is_finite()).then_some((begin, end))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    /// A box `w` by `h` whose middle is at (`x`, `y`).
    fn boxed(x: f64, y: f64, w: f64, h: f64) -> Box2 {
        ((x - w / 2.0, y - h / 2.0), (x + w / 2.0, y + h / 2.0))
    }

    #[test]
    fn the_census_pair_leaves_the_first_box_by_its_bottom_and_enters_the_second_from_its_left_and_after_the_turn_from_its_right() {
        let (a, b) = (boxed(1.0, 9.0, 2.0, 1.0), boxed(9.25, 1.0625, 2.0, 1.0));
        assert_eq!(slant_pair(a, b), Some(((1.0, 8.5), (8.25, 1.0625))));
        let (a, b) = (boxed(9.59375, 8.65625, 2.0, 1.0), boxed(0.65625, 1.40625, 2.0, 1.0));
        assert_eq!(slant_pair(a, b), Some(((9.59375, 8.15625), (1.65625, 1.40625))));
    }

    #[test]
    fn a_long_low_slant_and_a_tall_one_leave_up_or_down_as_the_census_read_the_low_one() {
        // After the turn: B far to the left and a little lower: A's bottom, B's right side.
        assert_eq!(slant_pair(boxed(6.75, 6.25, 2.0, 1.0), boxed(0.75, 4.75, 2.0, 1.0)), Some(((6.75, 5.75), (1.75, 4.75))));
        // Apart both ways: A's bottom, B's left side.
        assert_eq!(slant_pair(boxed(2.0, 8.0, 2.0, 1.0), boxed(6.0, 5.5, 2.0, 1.0)), Some(((2.0, 7.5), (5.0, 5.5))));
        // The same up and to the right.
        assert_eq!(slant_pair(boxed(0.0, 0.0, 2.0, 1.0), boxed(10.0, 1.5, 2.0, 1.0)), Some(((0.0, 0.5), (9.0, 1.5))));
        // A tall slant: A's bottom, B's left side.
        assert_eq!(slant_pair(boxed(0.0, 0.0, 2.0, 1.0), boxed(3.0, -8.0, 2.0, 1.0)), Some(((0.0, -0.5), (2.0, -8.0))));
    }

    #[test]
    fn boxes_three_eighths_of_an_inch_or_less_apart_up_and_down_leave_by_the_side_and_more_by_the_top_or_the_bottom() {
        // Half an inch apart up and down, A's bottom; a quarter inch, A's right side and B's top. 0.375 in, A's right side and B's top.
        assert_eq!(slant_pair(boxed(6.75, 6.25, 2.0, 1.0), boxed(0.75, 4.75, 2.0, 1.0)), Some(((6.75, 5.75), (1.75, 4.75))));
        assert_eq!(slant_pair(boxed(2.0, 8.0, 2.0, 1.0), boxed(10.0, 6.75, 2.0, 1.0)), Some(((3.0, 8.0), (10.0, 7.25))));
        assert_eq!(slant_pair(boxed(2.0, 8.0, 2.0, 1.0), boxed(10.0, 6.625, 2.0, 1.0)), Some(((3.0, 8.0), (10.0, 7.125))));
        // A quarter inch apart up and down and half an inch across: the side.
        assert_eq!(slant_pair(boxed(2.0, 8.0, 2.0, 1.0), boxed(4.5, 6.75, 2.0, 1.0)), Some(((3.0, 8.0), (4.5, 7.25))));
        // 0.4375 in apart: the bottom.
        assert_eq!(slant_pair(boxed(2.0, 8.0, 2.0, 1.0), boxed(10.0, 6.5625, 2.0, 1.0)), Some(((2.0, 7.5), (9.0, 6.5625))));
        // An eighth apart up and down and touching across: the side.
        assert_eq!(slant_pair(boxed(0.0, 0.0, 2.0, 1.0), boxed(2.0, -1.125, 2.0, 1.0)), Some(((1.0, 0.0), (2.0, -0.625))));
    }

    #[test]
    fn boxes_that_touch_up_and_down_leave_by_the_side_as_the_census_read_them_and_boxes_that_touch_across_up_or_down() {
        // A's bottom and B's top at y 7.5. From A to B: A's right side, B's top; from B to A: B's left side, A's bottom.
        let (a, b) = (boxed(2.0, 8.0, 2.0, 1.0), boxed(9.0, 7.0, 2.0, 1.0));
        assert_eq!(slant_pair(a, b), Some(((3.0, 8.0), (9.0, 7.5))));
        assert_eq!(slant_pair(b, a), Some(((8.0, 7.0), (2.0, 7.5))));
        // A's right side and B's left at x 1, B far below: A's bottom, B's left side.
        assert_eq!(slant_pair(boxed(0.0, 0.0, 2.0, 1.0), boxed(2.0, -6.0, 2.0, 1.0)), Some(((0.0, -0.5), (1.0, -6.0))));
    }

    #[test]
    fn each_quarter_of_the_page_takes_the_sides_that_face_it() {
        let a = boxed(0.0, 0.0, 2.0, 2.0);
        for (x, y, begin, end) in [
            (6.0, 4.0, (0.0, 1.0), (5.0, 4.0)),
            (-6.0, 4.0, (0.0, 1.0), (-5.0, 4.0)),
            (-6.0, -4.0, (0.0, -1.0), (-5.0, -4.0)),
            (6.0, -4.0, (0.0, -1.0), (5.0, -4.0)),
            (4.0, 6.0, (0.0, 1.0), (3.0, 6.0)),
            (-4.0, -6.0, (0.0, -1.0), (-3.0, -6.0)),
        ] {
            assert_eq!(slant_pair(a, boxed(x, y, 2.0, 2.0)), Some((begin, end)), "b at ({x}, {y})");
        }
    }

    #[test]
    fn middles_as_near_across_as_up_and_down_leave_by_the_top_or_the_bottom() {
        let a = boxed(0.0, 0.0, 2.0, 2.0);
        assert_eq!(slant_pair(a, boxed(5.0, 5.0, 2.0, 2.0)), Some(((0.0, 1.0), (4.0, 5.0))));
        assert_eq!(slant_pair(a, boxed(-5.0, -5.0, 2.0, 2.0)), Some(((0.0, -1.0), (-4.0, -5.0))));
    }

    #[test]
    fn boxes_that_share_a_stretch_of_either_axis_or_touch_at_a_corner_are_left_to_the_other_rules() {
        let a = boxed(0.0, 0.0, 2.0, 1.0);
        // Level, in line, overlapping across by a little, sharing a little up and down, touching at a corner, and overlapping.
        for b in [
            boxed(5.0, 0.0, 2.0, 1.0),
            boxed(0.0, -6.0, 2.0, 1.0),
            boxed(1.5, -6.0, 2.0, 1.0),
            boxed(6.0, 0.9, 2.0, 1.0),
            boxed(2.0, -1.0, 2.0, 1.0),
            boxed(1.0, 0.5, 2.0, 1.0),
        ] {
            assert_eq!(slant_pair(a, b), None, "{b:?}");
        }
        assert_eq!(slant_pair(a, ((f64::NAN, 0.0), (1.0, 1.0))), None);
    }

    #[test]
    fn boxes_that_share_a_stretch_of_one_axis_are_joined_through_its_middle_as_the_census_read_it() {
        assert_eq!(shared_pair(boxed(3.0, 6.0, 2.0, 1.0), boxed(6.0, 6.5, 2.0, 1.0)), Some(((4.0, 6.25), (5.0, 6.25))));
        assert_eq!(shared_pair(boxed(4.25, 7.25, 2.0, 1.0), boxed(4.75, 5.25, 2.0, 1.0)), Some(((4.5, 6.75), (4.5, 5.75))));
        // The other way round, and the mirrors.
        assert_eq!(shared_pair(boxed(6.0, 6.5, 2.0, 1.0), boxed(3.0, 6.0, 2.0, 1.0)), Some(((5.0, 6.25), (4.0, 6.25))));
        assert_eq!(shared_pair(boxed(4.75, 5.25, 2.0, 1.0), boxed(4.25, 7.25, 2.0, 1.0)), Some(((4.5, 5.75), (4.5, 6.75))));
        // Boxes in line share a whole side: the middles of the facing sides.
        assert_eq!(shared_pair(boxed(2.0, 8.0, 2.0, 1.0), boxed(5.0, 8.0, 2.0, 1.0)), Some(((3.0, 8.0), (4.0, 8.0))));
        // A small box beside a large one: the middle of the small one's side.
        assert_eq!(shared_pair(boxed(0.0, 0.0, 4.0, 4.0), boxed(5.0, 1.0, 2.0, 1.0)), Some(((2.0, 1.0), (4.0, 1.0))));
    }

    #[test]
    fn boxes_apart_on_both_axes_or_overlapping_or_touching_are_no_shared_pair() {
        let a = boxed(0.0, 0.0, 2.0, 1.0);
        for b in [boxed(5.0, -3.0, 2.0, 1.0), boxed(1.0, 0.2, 2.0, 1.0), boxed(2.0, 0.0, 2.0, 1.0), boxed(4.0, 1.0, 2.0, 1.0)] {
            assert_eq!(shared_pair(a, b), None, "{b:?}");
        }
        assert_eq!(shared_pair(a, ((f64::NAN, 0.0), (1.0, 1.0))), None);
    }

    #[test]
    fn a_box_square_to_the_page_is_its_corners_box_and_a_slanted_one_or_a_line_is_none() {
        assert_eq!(square_box([(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)]), Some(((0.0, 0.0), (2.0, 1.0))));
        // A quarter turn: the corners in another order, and a rounding error of a turn.
        assert_eq!(square_box([(2.0, 0.0), (2.0, 2.0), (1.0, 2.0), (1.0, 1.0e-12)]), Some(((1.0, 0.0), (2.0, 2.0))));
        assert_eq!(square_box([(1.0, 0.0), (2.0, 1.0), (1.0, 2.0), (0.0, 1.0)]), None, "turned an eighth");
        assert_eq!(square_box([(0.0, 0.0), (2.0, 0.0), (2.0, 0.0), (0.0, 0.0)]), None, "no height");
        assert_eq!(square_box([(0.0, 0.0), (f64::INFINITY, 0.0), (2.0, 1.0), (0.0, 1.0)]), None);
    }
}
