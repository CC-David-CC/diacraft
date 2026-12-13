//! Kani proofs of group K5 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! The bitmaps of raw pixels an EMF+ file holds (the caps of a bitmap): `raw_bitmap` takes the reader's `Canvas`, whose table of named clips
//! is a hash map (out of Kani's reach), so its guard is the function `raw_layout`, and the copy loop's slices are restated here from the loop,
//! for every input the guard passes. The guard's refusals are told apart by the lengths of their words, which differ (a comparison of the words
//! themselves would be a search of a length that is not known).

use super::{RawLayout, raw_layout};
use crate::limits::{MAX_BITMAP_PIXELS, MAX_BITMAP_SIDE};

/// The words of each refusal of `raw_layout`, by their lengths.
const NO_SIZE: usize = "a bitmap of no size".len();
const BOTTOM_UP: usize = "a bottom-up bitmap".len();
const PAST_CAP: usize = "a bitmap past the size cap".len();
const NO_FORMAT: usize = "a bitmap of a pixel format this crate does not read".len();
const NOT_THERE: usize = "a bitmap whose pixels are not all there".len();

/// `raw_layout`, the guard of `raw_bitmap`, for **any** width, height, stride, pixel format and length of the data: a negative width or
/// height is a bitmap of no size and a negative stride a bottom-up one; then a width or a height that is 0 or past 16,384, or more than 40
/// million pixels, is past the size cap, the one refusal reported as a cap; then the four formats are read, four bytes a pixel (32 bits with
/// alpha, premultiplied, without) or three (24 bits), and any other is refused; and then the pixels are read exactly when a row of the stride
/// holds the pixels of a row and the rows of the stride lie within the data. What is read is the bitmap's own size, bytes and stride. Nothing
/// overflows for any input.
#[kani::proof]
fn a_raw_bitmaps_guard_reads_it_exactly_when_its_size_format_stride_and_data_allow() {
    let (w, h, stride): (i32, i32, i32) = (kani::any(), kani::any(), kani::any());
    let format: u32 = kani::any();
    let len: usize = kani::any();
    let got = raw_layout(w, h, stride, format, len);
    let side = |v: i32| v >= 1 && v as u32 <= MAX_BITMAP_SIDE;
    let bytes = match format {
        0x0026_200A | 0x000E_200B | 0x0002_2009 => Some(4usize),
        0x0002_1808 => Some(3usize),
        _ => None,
    };
    let refused = |words: usize, cap: bool| matches!(got, Err((why, c)) if why.len() == words && c == cap);
    if w < 0 || h < 0 {
        assert!(refused(NO_SIZE, false));
    } else if stride < 0 {
        assert!(refused(BOTTOM_UP, false));
    } else if !(side(w) && side(h) && u64::from(w as u32) * u64::from(h as u32) <= MAX_BITMAP_PIXELS) {
        assert!(refused(PAST_CAP, true));
    } else if let Some(b) = bytes {
        let (width, rows, stride_bytes) = (w as usize, h as usize, stride as usize);
        if stride_bytes >= width * b && stride_bytes.checked_mul(rows).is_some_and(|n| n <= len) {
            assert!(matches!(got, Ok(RawLayout { w: lw, h: lh, width: wd, rows: r, bytes: by, stride: s })
                if lw == w as u32 && lh == h as u32 && wd == width && r == rows && by == b && s == stride_bytes));
        } else {
            assert!(refused(NOT_THERE, false));
        }
    } else {
        assert!(refused(NO_FORMAT, false));
    }
    kani::cover!(got.is_ok() & (bytes == Some(3)), "24 bits read");
    kani::cover!(got.is_ok() & (w == 16_384) & (h == 2_441), "the widest bitmap, under 40 million pixels");
    kani::cover!(refused(PAST_CAP, true) & (w == 0), "no width, reported as the cap");
    kani::cover!(refused(PAST_CAP, true) & side(w) & side(h), "each side within the cap, the pixels past it");
    kani::cover!(refused(NOT_THERE, false) & (i64::from(stride) >= i64::from(w) * 4), "a stride that holds a row, with the data short");
}

/// The rows the copy loop of `raw_bitmap` takes, for every input its guard passes with a height of at most `max_h`, and any row `y`: the
/// output, width × rows × 4 bytes, is counted without overflow; the row's pixels in the data, `y × stride` up to `y × stride + width ×
/// bytes`, lie inside the data; its place in the output, `y × width × 4` up to `(y + 1) × width × 4`, is `width` pixels of 4 bytes inside the
/// output, and the last row's place ends it. Nothing the loop counts overflows. The expressions are the loop's.
fn rows_lie_inside_their_data_and_output(max_h: i32) {
    let (w, h, stride): (i32, i32, i32) = (kani::any(), kani::any(), kani::any());
    kani::assume(h <= max_h);
    let format: u32 = kani::any();
    let len: usize = kani::any();
    let Ok(RawLayout { width, rows, bytes, stride, .. }) = raw_layout(w, h, stride, format, len) else { return };
    let total = width * rows * 4;
    let y: usize = kani::any_where(|y| *y < rows);
    let start = y * stride;
    let end = start + width * bytes;
    assert!(end <= len);
    let (from, to) = (y * width * 4, (y + 1) * width * 4);
    assert!(to <= total && to - from == width * 4);
    if y + 1 == rows {
        assert!(to == total);
    }
    kani::cover!((y + 1 == rows) & (end == len), "the last row ends the data");
    kani::cover!((y + 1 == rows) & (rows > 2) & (stride > width * bytes), "the last of several rows, the stride padded");
    kani::cover!((bytes == 3) & (y > 0), "24 bits, a row past the first");
}

/// [`rows_lie_inside_their_data_and_output`] for a height of up to 8. The same harness for any height ran past CBMC's 600 seconds: the
/// products of a row number and a stride, both of any size, are too hard for the solver.
#[kani::proof]
fn every_row_of_a_raw_bitmap_up_to_8_rows_lies_inside_its_data_and_its_output() {
    rows_lie_inside_their_data_and_output(8);
}
