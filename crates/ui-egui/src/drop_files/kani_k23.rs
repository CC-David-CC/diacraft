//! Kani proofs of group K23 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! Where a drop puts a picture (`drop_place`), for **any** view of the page: the harnesses stand `View::to_page` in by any page point (the stub below), and the
//! real `View::visible` takes the least and the most of two of them, as it does of the drawing area's corners. So what is proved holds for every zoom, centre, drawing area and
//! point let go, the window's and any other. No closure of `drop_place` was taken out of it: the stub reaches both through the function as it is.

use egui::{Pos2, Rect, pos2};

use super::drop_place;
use crate::canvas::view::View;

/// Any page point at all, NaN and the infinities included: an over-approximation of `View::to_page` for every view, area and point.
fn any_page_point(_view: &View, _area: Rect, _at: Pos2) -> (f64, f64) {
    (kani::any(), kani::any())
}

/// Any page point that is a finite number. **Assumption**: this is what `View::to_page` gives in the window, where the zoom is held to 1% and more, the centre to 100,000 inches
/// and the drawing area is a finite rectangle on a screen; then a screen point less the area's middle, over the zoom's points to an inch, plus the centre, is finite.
fn any_finite_page_point(_view: &View, _area: Rect, _at: Pos2) -> (f64, f64) {
    let p: (f64, f64) = (kani::any(), kani::any());
    kani::assume(p.0.is_finite() & p.1.is_finite());
    p
}

/// A drop with a point let go at, or with none (a drop on the desktop).
fn any_point() -> Option<Pos2> {
    if kani::any() { Some(pos2(kani::any(), kani::any())) } else { None }
}

/// The drawing area of the harnesses: its numbers matter only to the stub, which takes no notice of them.
const AREA: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(800.0, 600.0));

/// For a page of **any** size an `f64` holds, NaN, the infinities and sizes under nothing included, and any finite point the view gives: `drop_place` never panics (each `clamp`
/// is held to a most of nothing or more, which is never NaN).
#[kani::proof]
#[kani::stub(crate::canvas::view::View::to_page, any_finite_page_point)]
fn a_drop_never_panics_for_a_page_of_any_size() {
    let size: (f64, f64) = (kani::any(), kani::any());
    let (x, y) = drop_place(&View::default(), AREA, size, any_point());
    kani::cover!(size.0.is_nan() & (x == 0.0), "a page width that is no number gives its left edge");
    kani::cover!((size.1 < 0.0) & (y == 0.0), "a page height under nothing gives its bottom edge");
    kani::cover!(size.0.is_infinite() & (x > 0.0), "a page of no end");
}

/// For a page of any finite size of nothing or more, whatever page points the view gives (NaN and the infinities included): the picture's place is on the page, from 0 to the
/// page's width and height, with a point let go at or without one.
#[kani::proof]
#[kani::stub(crate::canvas::view::View::to_page, any_page_point)]
fn a_dropped_picture_is_placed_on_the_page_for_any_view() {
    let size: (f64, f64) = (kani::any(), kani::any());
    kani::assume(size.0.is_finite() & size.1.is_finite() & (size.0 >= 0.0) & (size.1 >= 0.0));
    let at = any_point();
    let (x, y) = drop_place(&View::default(), AREA, size, at);
    assert!((0.0 <= x) & (x <= size.0));
    assert!((0.0 <= y) & (y <= size.1));
    kani::cover!(at.is_some() & (x > 0.0) & (x < size.0), "a point let go inside the page");
    kani::cover!(at.is_none() & (x > 0.0) & (x < size.0), "the middle of the part shown");
    kani::cover!(at.is_none() & (y == size.1) & (size.1 > 0.0), "a page shown only below its top edge's height: held to it");
    kani::cover!((x == size.0 / 2.0) & (size.0 > 0.0), "half the page");
}
