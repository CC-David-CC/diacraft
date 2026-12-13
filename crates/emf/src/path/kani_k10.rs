//! Kani proofs of group K10 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! **The exact geometry of a line's outline**: twice the signed area of a figure of whole twips ([`area2`], which picks the
//! direction every figure of an outline is written in) and whether three points lie on one straight line ([`collinear`], which drops the
//! points that add nothing). Both work in `i128` on `i32` points.

use super::*;

/// `area2` of a figure of `$n` points, each coordinate any `i32`: no product, difference or sum overflows (Kani checks each), and the area
/// is at most `$n` × 2^63 either way, as each term of the shoelace sum is at most 2^63; so `a.abs()` in [`fixed`] never meets `i128::MIN`.
macro_rules! area_of {
    ($name:ident, $n:literal) => {
        #[kani::proof]
        #[kani::unwind(6)]
        fn $name() {
            let f: [[i32; 2]; $n] = kani::any();
            let a = area2(&f);
            assert!(a.unsigned_abs() <= $n as u128 * (1u128 << 63));
            kani::cover!(a > 0, "a figure that runs clockwise on the page");
            kani::cover!(a < 0, "a figure that runs counterclockwise");
        }
    };
}

area_of!(twice_the_area_of_three_points_never_overflows, 3);
area_of!(twice_the_area_of_four_points_never_overflows, 4);

/// `area2` of fewer than three points is nought: no point, one point (its own neighbour) and two points (there and back), each coordinate any
/// `i32`, with no overflow.
#[kani::proof]
#[kani::unwind(4)]
fn fewer_than_three_points_have_no_area() {
    let f: [[i32; 2]; 2] = kani::any();
    assert!(area2(&f[..0]) == 0);
    assert!(area2(&f[..1]) == 0);
    assert!(area2(&f[..2]) == 0);
}

/// `collinear` of any three `i32` points: no difference or product overflows (Kani checks each), and a point repeated next to another, or
/// three points that share their x or their y, lie on one line.
#[kani::proof]
fn three_points_are_on_one_line_when_one_repeats_or_they_share_an_axis_and_nothing_overflows() {
    let (a, b, c): ([i32; 2], [i32; 2], [i32; 2]) = (kani::any(), kani::any(), kani::any());
    let on = collinear(a, b, c);
    let same = |p: [i32; 2], q: [i32; 2]| p[0] == q[0] && p[1] == q[1];
    if same(a, b) || same(b, c) {
        assert!(on);
    }
    if (a[0] == b[0] && b[0] == c[0]) || (a[1] == b[1] && b[1] == c[1]) {
        assert!(on);
    }
    kani::cover!(on & !same(a, b) & !same(b, c) & (a[0] != b[0]) & (a[1] != b[1]), "three points on a slanted line");
    kani::cover!(!on, "a corner");
}

/// `collinear` of a corner square to the axes: `a` beside `b` along x, `c` beside `b` along y, neither repeated. It is never a straight
/// line, so [`reduced`] never drops the corner of a rectangle, whatever its size.
#[kani::proof]
fn a_square_corner_is_no_straight_line() {
    let b: [i32; 2] = kani::any();
    let (ax, cy): (i32, i32) = (kani::any(), kani::any());
    kani::assume(ax != b[0] && cy != b[1]);
    assert!(!collinear([ax, b[1]], b, [b[0], cy]));
}
