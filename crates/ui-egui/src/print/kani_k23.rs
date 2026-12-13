//! Kani proofs of group K23 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! Custom Print's spinners (`spin`), for **every** Pages, to and count a `u32` holds, either spinner and either button: the `clamp`s in it never panic (the count is held to one
//! page at least first), the range that comes back runs forwards within the pages, and from a range that did, a press moves the turned number one page its way, or leaves it at
//! the end it is at, and moves the other number only as far as keeps the range running forwards.

use super::{Spinner, spin};

/// Either spinner.
fn any_spinner() -> Spinner {
    if kani::any() { Spinner::From } else { Spinner::To }
}

/// For any numbers before, any count and any press: Pages and to are from 1 to the count (1 for no pages), and Pages is never past to.
#[kani::proof]
fn a_spinner_press_gives_a_range_that_runs_forwards_within_the_pages() {
    let (from, to, count): (u32, u32, u32) = (kani::any(), kani::any(), kani::any());
    let (which, up) = (any_spinner(), kani::any());
    let (f, t) = spin((from, to), count, which, up);
    assert!(1 <= f && f <= t && t <= count.max(1));
    kani::cover!(from > to, "a range that ran backwards before");
    kani::cover!((count == u32::MAX) & up & (to == u32::MAX), "a press past the last page there is");
    kani::cover!(count == 0, "no pages");
}

/// From a range that runs forwards within the pages: the turned number goes one page up or down, or stays where it is at the first or the last page (a press past an end changes
/// nothing); the other number stays, unless the range would run backwards, and then it is the turned number.
#[kani::proof]
fn a_spinner_press_moves_its_number_one_page_and_the_other_only_to_keep_the_range_forwards() {
    let (from, to, count): (u32, u32, u32) = (kani::any(), kani::any(), kani::any());
    kani::assume(1 <= from && from <= to && to <= count);
    let (which, up) = (any_spinner(), kani::any());
    let (f, t) = spin((from, to), count, which, up);
    let (moved, was, other, other_was) = match which {
        Spinner::From => (f, from, t, to),
        Spinner::To => (t, to, f, from),
    };
    let at_end = if up { was == count } else { was == 1 };
    if at_end {
        assert!(moved == was);
    } else if up {
        assert!(moved == was + 1);
    } else {
        assert!(moved == was - 1);
    }
    let backwards = match which {
        Spinner::From => moved > other_was,
        Spinner::To => moved < other_was,
    };
    assert!(other == if backwards { moved } else { other_was });
    if at_end {
        assert!((f, t) == (from, to));
    }
    kani::cover!(backwards, "the other number taken along");
    kani::cover!(at_end & (count > 1), "a press past an end of several pages");
    kani::cover!(!backwards & !at_end & (from < to), "only the turned number moves");
}
