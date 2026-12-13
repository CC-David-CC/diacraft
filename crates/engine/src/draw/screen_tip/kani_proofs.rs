//! The cut of a tip read back: a start of the cell's text that ends on a character boundary, never past the limit, and no shorter than the limit needs.

use super::cut;

/// The bytes of the text a harness cuts. A character takes at most four, so five bytes put a cut inside a character of every length, and a limit
/// from nothing to one past the text puts it before, inside and after each.
const BYTES: usize = 5;

#[kani::proof]
#[kani::unwind(8)]
fn a_cut_keeps_the_longest_start_that_fits_and_says_whether_it_left_anything_out() {
    let bytes: [u8; BYTES] = kani::any();
    let Ok(held) = core::str::from_utf8(&bytes) else { return };
    let max: usize = kani::any();
    kani::assume(max <= BYTES + 1);
    let (kept, truncated) = cut(held, max);
    // A start of the text itself (the same first byte), within the limit, ending where a character does.
    assert!(core::ptr::eq(kept.as_ptr(), held.as_ptr()));
    assert!(kept.len() <= held.len());
    assert!(kept.len() <= max);
    assert!(held.is_char_boundary(kept.len()));
    assert_eq!(truncated, kept.len() < held.len());
    // The longest such start: the character after it does not fit.
    if truncated {
        let next = held.get(kept.len()..).and_then(|rest| rest.chars().next());
        assert!(next.is_some_and(|c| kept.len() + c.len_utf8() > max));
    }
    // `&` and not `&&`: a branch on `truncated` between two covers makes the compiler copy the first of them, once for each way, and one copy can never be met.
    kani::cover!(truncated & kept.is_empty(), "nothing fits");
    kani::cover!(truncated & (kept.len() + 1 < max), "the cut falls before a character of several bytes");
    kani::cover!(!truncated & (held.len() == max), "the text fits exactly");
}
