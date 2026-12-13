//! Kani proofs of group K4 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! A WMF's records' places are the callers'. These harnesses prove, for **every** byte of a record of a few words, that a point (`yx`) and a
//! rectangle (`rect`) are read only inside the record, in the order the format stores them.
//!
//! The places these functions are given are the callers' constants (6 and 14 bytes into a record); the harnesses take every place an address can
//! add the last offset to.
//!
//! Out of reach here, each after its one smaller retry: `header` (the header taken only where its nine words are read, with the placeable
//! record's box and units as they stand) ran past 600 seconds on 32 bytes and on 28 with the kissat solver; `points` (a count's points read
//! inside the record) ran out of memory on 24 bytes and on 14. Both build `f64` values from symbolic integers and compare them, and `points`
//! builds a vector of a symbolic length and reads it at a symbolic index.
use super::*;

/// The 16-bit little-endian number at `at` of the whole array.
fn word_at(b: &[u8], at: usize) -> i16 {
    i16::from_le_bytes([b[at], b[at + 1]])
}

/// `yx` for **every** record of up to 24 bytes (cut to every length) and every place: `Some` exactly when the two 16-bit numbers lie in the
/// record, and then the point is the second as x and the first as y.
#[kani::proof]
fn a_wmf_point_is_read_inside_the_record_y_first() {
    let bytes: [u8; 24] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= bytes.len());
    let at: usize = kani::any();
    kani::assume(at <= usize::MAX - 4);
    let got = yx(Bytes(&bytes[..len]), at);
    assert!(got.is_some() == (at + 4 <= len));
    if let Some(p) = got {
        assert!(p == [f64::from(word_at(&bytes, at + 2)), f64::from(word_at(&bytes, at))]);
        kani::cover!(at + 4 == len, "a point that ends the record");
    } else {
        kani::cover!(at < len, "a point cut short");
    }
}

/// `rect` for **every** record of up to 24 bytes (cut to every length) and every place: `Some` exactly when the four 16-bit numbers lie in the
/// record, and then the rectangle is left, top, right, bottom from the numbers stored bottom, right, top, left.
#[kani::proof]
fn a_wmf_rectangle_is_read_inside_the_record_last_number_first() {
    let bytes: [u8; 24] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= bytes.len());
    let at: usize = kani::any();
    kani::assume(at <= usize::MAX - 8);
    let got = rect(Bytes(&bytes[..len]), at);
    assert!(got.is_some() == (at + 8 <= len));
    if let Some(r) = got {
        let want = [word_at(&bytes, at + 6), word_at(&bytes, at + 4), word_at(&bytes, at + 2), word_at(&bytes, at)].map(f64::from);
        assert!(r == want);
        kani::cover!(at + 8 == len, "a rectangle that ends the record");
    } else {
        kani::cover!(at < len, "a rectangle cut short");
    }
}
