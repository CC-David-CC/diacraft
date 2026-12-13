//! The carry a new page origin makes (`page.size` with `origin_x` and `origin_y`): within the drawing's reach, or refused.

use super::{MAX_COORD, MAX_PAGE_INCHES, OriginRefused, origin_carry};

/// [`origin_carry`] of **any** origin, NaN and both infinities included, at **any** scale a page has (a finite number above 0, as `read::scale_ratio` gives):
/// an origin that is no number or lies past [`MAX_PAGE_INCHES`] is out of reach; one in reach is carried the opposite way at the scale when both carries lie
/// within [`MAX_COORD`] and refused when one does not. A carry given is always a finite number within [`MAX_COORD`].
#[kani::proof]
fn a_new_origin_is_carried_the_other_way_within_reach_or_refused() {
    let origin: (f64, f64) = (kani::any(), kani::any());
    let k: f64 = kani::any();
    kani::assume(k.is_finite() & (k > 0.0));
    let result = origin_carry(origin, k);
    let in_reach = |inch: f64| inch.is_finite() & (inch.abs() <= MAX_PAGE_INCHES);
    if !(in_reach(origin.0) & in_reach(origin.1)) {
        assert!(result == Err(OriginRefused::OutOfReach));
        kani::cover!(origin.0.is_nan(), "an origin that is no number");
        return;
    }
    let want = (-origin.0 * k, -origin.1 * k);
    match result {
        Ok(carry) => {
            assert!(carry.0.is_finite() & carry.1.is_finite());
            assert!((carry.0.abs() <= MAX_COORD) & (carry.1.abs() <= MAX_COORD));
            assert!((carry.0.to_bits() == want.0.to_bits()) & (carry.1.to_bits() == want.1.to_bits()));
        }
        Err(refused) => {
            assert!(refused == OriginRefused::TooFar);
            assert!((want.0.abs() > MAX_COORD) | (want.1.abs() > MAX_COORD));
        }
    }
    kani::cover!(result.is_ok() & (origin.0 != 0.0) & (k != 1.0), "an origin moved on a page at a scale");
    kani::cover!(result == Err(OriginRefused::TooFar), "an origin in reach whose carry passes the drawing's reach");
    kani::cover!(result.is_ok() & (origin.1 == MAX_PAGE_INCHES), "an origin at the edge of its reach");
}
