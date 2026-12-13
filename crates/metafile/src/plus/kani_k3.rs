//! Kani proofs of group K3 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! Two pieces of the EMF+ reader that take sizes and counts from the file.
//! - `Cursor`, over the optional data of a pen or a brush, for **every** place, length and size: an offset it gives starts bytes that end
//!   within its length (so it is below the length unless nothing is asked), it moves by exactly what it gave and otherwise stays, it never
//!   moves back, and no sum overflows; `take_if` takes only when its bit is set, and then as `take`.
//! - `merge_positions`, for **every** list of up to four code units and every count of up to four positions: it reads nothing past either
//!   list and keeps the position of the first unit of each character the standard library's decoder makes of the units (the second of a
//!   surrogate pair is dropped), then one for each position past the units. When there are as many positions as units, as in the reader,
//!   there is exactly one position per character. The positions are distinct values that tell which was kept: the code only copies them.

use super::{Cursor, merge_positions};
use crate::kani_proofs::{MOST_UNITS, char_starts};

/// `take`: `Some` exactly when the `n` bytes from the cursor's place end within its length, and then that place, past which it moves by
/// exactly `n`; on a refusal it stays. Its length never changes.
#[kani::proof]
fn a_cursor_gives_the_place_of_bytes_that_end_within_its_length_and_never_moves_back() {
    let (at, len, n): (usize, usize, usize) = (kani::any(), kani::any(), kani::any());
    let mut c = Cursor { at, len };
    let got = c.take(n);
    assert!(c.len == len);
    assert!(c.at >= at);
    match got {
        Some(o) => {
            assert!(o == at);
            assert!(n <= len && o <= len - n);
            assert!(n == 0 || o < len);
            assert!(c.at == o + n);
        }
        None => {
            assert!(c.at == at);
            assert!(at.checked_add(n).is_none_or(|end| end > len));
        }
    }
    kani::cover!(got.is_some() & (c.at == len), "the last bytes taken");
    kani::cover!(at.checked_add(n).is_none(), "a size past the largest number");
    kani::cover!(got.is_some() & (n == 0) & (at == len), "nothing taken at the end");
}

/// `take_if`: with the bit clear, `Some(None)` and the cursor stays; with it set, what `take` gives from the same cursor.
#[kani::proof]
fn take_if_takes_only_when_its_bit_is_set_and_then_as_take() {
    let (at, len, n): (usize, usize, usize) = (kani::any(), kani::any(), kani::any());
    let (flags, bit): (u32, u32) = (kani::any(), kani::any());
    let mut c = Cursor { at, len };
    let got = c.take_if(flags, bit, n);
    if flags & bit == 0 {
        assert!(got == Some(None));
        assert!(c.at == at);
    } else {
        let mut d = Cursor { at, len };
        assert!(got == d.take(n).map(Some));
        assert!(c.at == d.at);
    }
}

/// Positions that tell which one was kept: each holds its own place twice over.
const POSITIONS: [[f64; 2]; MOST_UNITS] = [[0.0, 0.5], [1.0, 1.5], [2.0, 2.5], [3.0, 3.5]];

#[kani::proof]
#[kani::unwind(6)]
fn each_character_keeps_the_position_of_its_first_unit_and_a_surrogate_pair_one_position() {
    let all: [u16; MOST_UNITS] = kani::any();
    let units = &all[..kani::any_where(|n: &usize| *n <= MOST_UNITS)];
    let positions = kani::any_where(|n: &usize| *n <= MOST_UNITS);
    let out = merge_positions(units, &POSITIONS[..positions]);
    let (starts, pairs, count) = char_starts(units, positions);
    assert!(out.len() == count);
    for (j, got) in out.iter().enumerate() {
        let want = POSITIONS[starts[j]];
        assert!(got[0].to_bits() == want[0].to_bits());
        assert!(got[1].to_bits() == want[1].to_bits());
    }
    if positions == units.len() {
        assert!(out.len() == char::decode_utf16(units.iter().copied()).count());
    }
    kani::cover!(pairs[..count].contains(&true) & (out.len() < positions), "a surrogate pair");
    kani::cover!(positions < units.len(), "fewer positions than units");
    kani::cover!(positions > units.len(), "more positions than units");
}
