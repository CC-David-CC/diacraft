//! Kani proofs of this crate: the harnesses are in the kani_k* child modules beside the functions they prove (see the module notes there).
//!
//! - `bytes/kani_k3.rs`: the reader of hostile bytes, `Bytes` (each read `Some` exactly when its bytes are there, little-endian, a single
//!   float that is not finite refused, no offset sum or count product that overflows).
//! - `limits/kani_k3.rs`: the budget of a picture, `Budget`, by induction (no cap is ever passed; a refusal empties its counter and keeps
//!   the first cap reached; asking spends nothing).
//! - `plus/kani_k3.rs`: the cursor over an EMF+ object's optional data (`Cursor::take`, `take_if`) and the positions of a string's
//!   characters (`merge_positions`).
//! - `emf/kani_k3.rs`: no harness yet; the advances of an EMF string's characters (`merge_pairs`) ran CBMC out of memory in 0.2.7.
//!
//! Beside the list, the model of the text harnesses: where each character of a list of UTF-16 code units starts.

/// The most code units and positions (or advances) the text harnesses draw.
pub(crate) const MOST_UNITS: usize = 4;

/// Where each character of `units` starts, as the standard library's decoder reads them (two surrogates in order are one character of two
/// units, a lone surrogate is one of its own), with whether it is such a pair; then one place for each place past the end of `units`. Only
/// the places below `places` are kept. Returns the places, the pair marks and how many there are.
pub(crate) fn char_starts(units: &[u16], places: usize) -> ([usize; MOST_UNITS], [bool; MOST_UNITS], usize) {
    let mut starts = [0; MOST_UNITS];
    let mut pairs = [false; MOST_UNITS];
    let mut count = 0;
    let mut at = 0;
    for c in char::decode_utf16(units.iter().copied()) {
        let width = c.map_or(1, char::len_utf16);
        if at < places {
            starts[count] = at;
            pairs[count] = width == 2;
            count += 1;
        }
        at += width;
    }
    while at < places {
        starts[count] = at;
        count += 1;
        at += 1;
    }
    (starts, pairs, count)
}
