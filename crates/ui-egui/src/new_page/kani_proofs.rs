//! Kani proof harness for the New page of the File view: the width of the template search box (`search_box_width`). Run with `cargo xtask kani`
//! (`docs/development.md`, Proofs).

use super::{SEARCH_BUTTON, SEARCH_MIN_W, SEARCH_W, search_box_width};

/// `search_box_width` for a row of **any** finite width and gap: the box is never narrower than 80 points, never wider than 330 and never a NaN, even where the
/// row's sum overflows. A row with a point to spare beyond the widest box, the button and a gap of 0 to 64 points gives the widest box; a row with a
/// point less than the narrowest box and the button gives the narrowest. The point covers the rounding of the two subtractions for rows within a million points.
#[kani::proof]
fn the_search_box_is_eighty_to_three_hundred_and_thirty_points_wide_and_never_a_nan() {
    let (available, spacing): (f32, f32) = (kani::any(), kani::any());
    kani::assume(available.is_finite() && spacing.is_finite());
    let width = search_box_width(available, spacing);
    assert!(!width.is_nan());
    assert!((SEARCH_MIN_W..=SEARCH_W).contains(&width));
    let ordinary = (0.0..=64.0).contains(&spacing) && (-1.0e6..=1.0e6).contains(&available);
    if ordinary && available >= SEARCH_W + SEARCH_BUTTON + spacing + 1.0 {
        assert!(width == SEARCH_W);
    }
    if ordinary && available <= SEARCH_MIN_W + SEARCH_BUTTON - 1.0 {
        assert!(width == SEARCH_MIN_W);
    }
    kani::cover!(width > SEARCH_MIN_W && width < SEARCH_W, "a row with room for a box between the narrowest and the widest");
    kani::cover!(width == SEARCH_MIN_W && available < 0.0, "a row of no room");
    kani::cover!(width == SEARCH_W && spacing < -f32::MAX / 2.0, "a gap far below 0, which leaves more room than the widest box");
}
