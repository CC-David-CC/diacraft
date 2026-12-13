//! The page a scene is fitted to, and where the corners of its drawn bounds land on it.
use super::*;

/// For **every** square of drawn bounds within 2,000,000 of the origin (the same numbers on both axes): a page is made exactly when the bounds and
/// their margins fit the page limit, its sides are at least the margins and at most the limit, and both corners of the bounds land on the page,
/// inside its margins.
#[kani::proof]
fn the_drawn_bounds_land_on_their_page_inside_its_margins() {
    let lo: f64 = kani::any();
    let hi: f64 = kani::any();
    kani::assume(lo.is_finite() && hi.is_finite() && lo <= hi && lo.abs() <= 2_000_000.0 && hi.abs() <= 2_000_000.0);
    let bounds = Bounds { min: Point { x: lo, y: lo }, max: Point { x: hi, y: hi } };
    match PageTransform::for_bounds(bounds, &Limits::default()) {
        Err(e) => {
            assert!(e.kind == crate::ErrorKind::InvalidNumber);
            assert!(hi - lo > 999_000.0);
        }
        Ok(place) => {
            assert!(hi - lo < 1_000_000.0);
            let (w, h) = place.page_inches();
            assert!(w == h);
            assert!(w >= 0.5 && w <= 1_000_000.0 / 96.0);
            for corner in [bounds.min, bounds.max] {
                let p = place.map(corner);
                assert!(p.is_ok());
                // A quarter of an inch is the 24 px margin; the slack is for the rounding of one division.
                if let Ok(p) = p {
                    assert!(p.x >= 0.25 - 1e-9 && p.x <= w - 0.25 + 1e-9);
                    assert!(p.y >= 0.25 - 1e-9 && p.y <= h - 0.25 + 1e-9);
                }
            }
        }
    }
    kani::cover!((hi - lo > 999_900.0) & (hi - lo < 999_950.0), "bounds just inside the page limit");
}
