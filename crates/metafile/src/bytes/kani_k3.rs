//! Kani proofs of group K3 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! The reader of hostile bytes, `Bytes`, which every EMF, WMF and EMF+ record is read through. For **every** input of up to 16 bytes (20 for
//! the rectangle and the point, 28 for the matrix, so that a whole one fits at more than one place) and **every** offset and count up to
//! `usize::MAX`: a read gives `Some` exactly when every byte it reads is there, the numbers are little-endian, a single float that is not
//! finite is `None`, and no sum or product of an offset overflows (`rect_i32` adds 4, 8 and 12 to its offset, `units` doubles its count).
//! The numbers are stated through integers (`le16`, `le32`) and the bits of a float, never through a second float circuit.

use super::Bytes;

/// The bytes most harnesses draw.
const LONGEST: usize = 16;

/// Any input of up to `N` bytes: the bytes, and how many of them the reader is given.
fn any_input<const N: usize>() -> ([u8; N], usize) {
    let bytes: [u8; N] = kani::any();
    let len = kani::any_where(|len: &usize| *len <= N);
    (bytes, len)
}

/// Whether `n` bytes from `off` all lie inside `len` bytes, said without a sum that could overflow.
fn there(off: usize, n: usize, len: usize) -> bool {
    off <= len && n <= len - off
}

/// The little-endian 16-bit number at `at`.
fn le16(b: &[u8], at: usize) -> u16 {
    u16::from(b[at]) | u16::from(b[at + 1]) << 8
}

/// The little-endian 32-bit number at `at`.
fn le32(b: &[u8], at: usize) -> u32 {
    u32::from(b[at]) | u32::from(b[at + 1]) << 8 | u32::from(b[at + 2]) << 16 | u32::from(b[at + 3]) << 24
}

/// `slice` and `sub`: `Some` exactly when the `n` bytes from `off` are all there, and then those very bytes (the same address and length),
/// for any offset and length, a sum past `usize::MAX` included.
#[kani::proof]
fn a_slice_is_given_exactly_when_all_its_bytes_are_there_and_is_those_bytes() {
    let (bytes, len) = any_input::<LONGEST>();
    let r = Bytes(&bytes[..len]);
    let (off, n): (usize, usize) = (kani::any(), kani::any());
    assert!(r.len() == len);
    let got = r.slice(off, n);
    assert!(got.is_some() == there(off, n, len));
    if let Some(s) = got {
        assert!(core::ptr::eq(s, &bytes[off..off + n]));
    }
    let sub = r.sub(off, n);
    assert!(sub.map(|b| b.0 as *const [u8]) == got.map(|s| s as *const [u8]));
    kani::cover!(got.is_some_and(|s| !s.is_empty()), "some bytes");
    kani::cover!(got.is_some() & (off == len), "nothing, at the end");
    kani::cover!(off.checked_add(n).is_none(), "an end past the largest number");
}

/// `u8`: the byte at `off` exactly when it is there.
#[kani::proof]
fn a_byte_is_given_exactly_when_it_is_there() {
    let (bytes, len) = any_input::<LONGEST>();
    let r = Bytes(&bytes[..len]);
    let off: usize = kani::any();
    let got = r.u8(off);
    assert!(got.is_some() == (off < len));
    if let Some(v) = got {
        assert!(v == bytes[off]);
    }
}

/// `u16` and `i16`: `Some` exactly when both bytes are there, and then the little-endian number (the signed one has the same bits).
#[kani::proof]
fn a_two_byte_number_is_given_exactly_when_both_bytes_are_there_and_is_little_endian() {
    let (bytes, len) = any_input::<LONGEST>();
    let r = Bytes(&bytes[..len]);
    let off: usize = kani::any();
    let (u, i) = (r.u16(off), r.i16(off));
    assert!(u.is_some() == there(off, 2, len));
    assert!(i.is_some() == u.is_some());
    if let (Some(u), Some(i)) = (u, i) {
        let v = le16(&bytes, off);
        assert!(u == v);
        assert!(i.cast_unsigned() == v);
    }
    kani::cover!(u.is_some() & (off.checked_add(2) == Some(len)), "the last two bytes");
}

/// `u32`, `i32` and `count`: `Some` exactly when the four bytes are there, and then the little-endian number (the signed one has the same
/// bits; a count is the number itself, which every `usize` of 32 bits or more holds).
#[kani::proof]
fn a_four_byte_number_and_a_count_are_given_exactly_when_the_four_bytes_are_there_and_are_little_endian() {
    let (bytes, len) = any_input::<LONGEST>();
    let r = Bytes(&bytes[..len]);
    let off: usize = kani::any();
    let (u, i, n) = (r.u32(off), r.i32(off), r.count(off));
    assert!(u.is_some() == there(off, 4, len));
    assert!(i.is_some() == u.is_some());
    assert!(n.is_some() == u.is_some());
    if let (Some(u), Some(i), Some(n)) = (u, i, n) {
        let v = le32(&bytes, off);
        assert!(u == v);
        assert!(i.cast_unsigned() == v);
        assert!(n as u64 == u64::from(v));
    }
    kani::cover!(u.is_some_and(|u| u > i32::MAX as u32), "a count past the largest i32");
}

/// `f32`: `Some` exactly when the four bytes are there and the float they hold is finite (its exponent is not all ones: neither an
/// infinity nor a NaN), and then the float with those bits.
#[kani::proof]
fn a_single_float_is_given_exactly_when_its_bytes_are_there_and_it_is_finite() {
    let (bytes, len) = any_input::<LONGEST>();
    let r = Bytes(&bytes[..len]);
    let off: usize = kani::any();
    let got = r.f32(off);
    let whole = there(off, 4, len);
    assert!(got.is_some() == (whole && (le32(&bytes, off) >> 23) & 0xFF != 0xFF));
    if let Some(v) = got {
        assert!(v.to_bits() == le32(&bytes, off));
    }
    kani::cover!(whole && got.is_none(), "an infinity or a NaN refused");
    kani::cover!(got.is_some_and(|v| v != 0.0), "a number");
}

/// `f64_i32` and `f64_f32`: the four-byte reads widened, `Some` exactly when the four-byte read is, and the wide float finite.
#[kani::proof]
fn the_wide_numbers_are_the_four_byte_numbers_widened() {
    let (bytes, len) = any_input::<LONGEST>();
    let r = Bytes(&bytes[..len]);
    let off: usize = kani::any();
    let (a, i) = (r.f64_i32(off), r.i32(off));
    assert!(a.is_some() == i.is_some());
    if let (Some(a), Some(i)) = (a, i) {
        assert!(a == f64::from(i));
    }
    let (b, f) = (r.f64_f32(off), r.f32(off));
    assert!(b.is_some() == f.is_some());
    if let (Some(b), Some(f)) = (b, f) {
        assert!(b.is_finite());
        assert!(b == f64::from(f));
    }
}

/// `rect_i32` and `point_i32` at **any** offset: `Some` exactly when the 16 or 8 bytes are there, and then the four or two 32-bit numbers
/// in order; the sums `off + 4`, `off + 8` and `off + 12` are only made once the read before them succeeded, so none overflows.
#[kani::proof]
fn a_rectangle_and_a_point_are_given_exactly_when_their_bytes_are_there_at_any_offset() {
    let (bytes, len) = any_input::<20>();
    let r = Bytes(&bytes[..len]);
    let off: usize = kani::any();
    let rect = r.rect_i32(off);
    assert!(rect.is_some() == there(off, 16, len));
    if let Some(v) = rect {
        assert!(Some(v[0]) == r.f64_i32(off));
        assert!(Some(v[1]) == r.f64_i32(off + 4));
        assert!(Some(v[2]) == r.f64_i32(off + 8));
        assert!(Some(v[3]) == r.f64_i32(off + 12));
    }
    let point = r.point_i32(off);
    assert!(point.is_some() == there(off, 8, len));
    if let Some(p) = point {
        assert!(Some(p[0]) == r.f64_i32(off));
        assert!(Some(p[1]) == r.f64_i32(off + 4));
    }
    kani::cover!(rect.is_some() & (off > 0), "a rectangle after other bytes");
    kani::cover!(point.is_some() & rect.is_none(), "a point where no rectangle fits");
}

/// `xform` at any offset: `Some` exactly when the 24 bytes are there and each of the six floats is finite, and then the six in order.
#[kani::proof]
#[kani::unwind(7)]
fn a_matrix_is_given_exactly_when_its_six_floats_are_there_and_finite() {
    let (bytes, len) = any_input::<28>();
    let r = Bytes(&bytes[..len]);
    let off: usize = kani::any();
    let m = r.xform(off);
    let whole = there(off, 24, len);
    let finite = |k: usize| (le32(&bytes, off + 4 * k) >> 23) & 0xFF != 0xFF;
    assert!(m.is_some() == (whole && finite(0) && finite(1) && finite(2) && finite(3) && finite(4) && finite(5)));
    if let Some(m) = m {
        for (k, v) in m.iter().enumerate() {
            assert!(Some(*v) == r.f64_f32(off + 4 * k));
        }
    }
    kani::cover!(m.is_some() & (off > 0), "a matrix after other bytes");
    kani::cover!(whole && m.is_none(), "a matrix with a float that is not finite");
}

/// `units` for any offset and count: `Some` exactly when the `2 × n` bytes are there (a count whose double passes `usize::MAX` is
/// `None`, not a wrapped product), and then `n` little-endian code units in order.
#[kani::proof]
#[kani::unwind(10)]
fn the_code_units_are_given_exactly_when_all_their_bytes_are_there_and_are_little_endian() {
    let (bytes, len) = any_input::<LONGEST>();
    let r = Bytes(&bytes[..len]);
    let (off, n): (usize, usize) = (kani::any(), kani::any());
    let got = r.units(off, n);
    assert!(got.is_some() == (n <= usize::MAX / 2 && there(off, 2 * n, len)));
    if let Some(v) = &got {
        assert!(v.len() == n);
        for (k, u) in v.iter().enumerate() {
            assert!(*u == le16(&bytes, off + 2 * k));
        }
    }
    kani::cover!(got.as_ref().is_some_and(|v| v.len() > 1), "more than one unit");
    kani::cover!(n > usize::MAX / 2, "a count whose double passes the largest number");
}
