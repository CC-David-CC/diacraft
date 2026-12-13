//! The rest of shapes being moved on a page tab, for every pair of times: when the page shows, and that no frame is asked for after it.

use std::time::Duration;

use super::{TRANSFER_DWELL, dwell_left, rested};

/// While the rest lasts, what is left of it is more than nothing and no more than the dwell; once the dwell has passed nothing is left, so the window asks for no more frames
/// for it. A clock that went back counts as no time passed.
#[kani::proof]
fn what_is_left_of_a_rest_is_within_the_dwell_and_nothing_once_it_has_passed() {
    let (since, now) = (Duration::from_nanos(kani::any()), Duration::from_nanos(kani::any()));
    let passed = now.saturating_sub(since);
    match dwell_left(since, now) {
        Some(left) => {
            assert!(!left.is_zero() && left <= TRANSFER_DWELL);
            assert!(passed < TRANSFER_DWELL);
        }
        None => {
            assert!(passed >= TRANSFER_DWELL);
        }
    }
}

/// A rest is on the tab the shapes are over: it keeps its start on the same tab, and starts again on another tab or after none.
#[kani::proof]
fn a_rest_keeps_its_start_on_the_same_tab_and_starts_again_on_another() {
    let prior: Option<(u32, Duration)> = if kani::any() { Some((kani::any(), Duration::from_nanos(kani::any()))) } else { None };
    let over: Option<u32> = if kani::any() { Some(kani::any()) } else { None };
    let now = Duration::from_nanos(kani::any());
    let next = rested(prior, over, now);
    assert!(next.map(|(page, _)| page) == over);
    if let Some((page, start)) = next {
        match prior {
            Some((was, since)) if was == page => {
                assert!(start == since);
            }
            _ => {
                assert!(start == now);
            }
        }
    }
}
