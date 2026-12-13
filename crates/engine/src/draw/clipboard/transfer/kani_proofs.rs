//! The two numbers of a transfer to a page of another drawing scale: the ratio of the scales and the move of one coordinate.
//!
//! The inputs are what the code is given: a page's drawing units to the paper inch are a number above 0 (`units_per_inch` gives 1 for any other), and so is the ratio a coordinate is
//! moved by. A NaN put in is no case: Kani counts an operation that gives one as a failure.

use super::*;

/// A ratio is a number above 0 whatever the two scales are, or none. That one scale gives exactly 1 is a unit test: a proof of `x / x == 1` for every
/// `x` ran past ten minutes.
#[kani::proof]
fn a_ratio_of_two_drawing_scales_is_a_number_above_zero_or_none() {
    let (from, to): (f64, f64) = (kani::any(), kani::any());
    kani::assume(from.is_finite() && from > 0.0 && to.is_finite() && to > 0.0);
    if let Some(k) = ratio(from, to) {
        assert!(k.is_finite() && k > 0.0);
    }
}

/// A coordinate moves by a number, never by an infinity, wherever it is and whatever the ratio; one within the limit is moved by nothing at a ratio of 1.
#[kani::proof]
fn a_coordinate_kept_on_paper_moves_by_a_number_and_by_nothing_at_one() {
    let (v, k): (f64, f64) = (kani::any(), kani::any());
    kani::assume(v.is_finite() && k.is_finite() && k > 0.0);
    if let Some(d) = shift_on_paper(v, k) {
        assert!(d.is_finite());
    }
    if v.abs() <= MAX_COORD {
        assert!(shift_on_paper(v, 1.0) == Some(0.0));
    }
}
