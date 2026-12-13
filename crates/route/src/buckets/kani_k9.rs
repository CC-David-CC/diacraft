//! Kani proofs of group K9 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! The bucket a coordinate falls in, [`bucket_of`], for **every** number (NaN, the infinities, the zeros and the subnormals included):
//! - NaN, and a cell that is NaN, not above 0 or not finite, is bucket 0;
//! - for four fixed cells, among them a millionth and a million, a number beyond the limit, the infinities included, is the outermost bucket on its side;
//! - with any cell the buckets are made with (`cell_for` keeps it between a millionth and a million), no bucket is past 2^41 either way, so that the
//!   spans the buckets take (`x1 - x0`, plain subtraction) never overflow;
//! - for three fixed cells, a million among them, the bucket never goes down as the number goes up (so a box's first bucket is never past its last).
//!
//! **Not proved here:** the order and the outermost buckets for any cell at all. Two divisions by one symbolic divisor are a shape the earlier batches
//! found out of reach, and so was the outermost bucket for any cell (it ran past the time a harness is given). Nor the order for a millionth, whose
//! significand fills all 53 bits: with any two numbers, and with a number and the next one up, it ran past 600 s.

use super::bucket_of;
use crate::geom::MAX_COORD;

/// The smallest and the largest cell `cell_for` makes.
const SMALLEST_CELL: f64 = 1.0e-6;
const LARGEST_CELL: f64 = 1.0e6;

/// NaN, or a cell that is NaN, not above 0 or not finite, with anything beside it, is bucket 0.
#[kani::proof]
fn a_nan_or_a_cell_of_no_size_is_the_middle_bucket() {
    let (v, cell): (f64, f64) = (kani::any(), kani::any());
    kani::assume(v.is_nan() | cell.is_nan() | (cell <= 0.0) | cell.is_infinite());
    assert!(bucket_of(v, cell) == 0);
    kani::cover!(!v.is_nan() & (cell == 0.0), "a number on a cell of no size");
}

/// For a fixed cell: any number beyond the limit, the infinities included, is in the bucket of the limit on its side, and so is its negative on the other.
fn past_the_limit_is_the_outermost_bucket(cell: f64) {
    let v: f64 = kani::any();
    kani::assume(v > MAX_COORD);
    assert!(bucket_of(v, cell) == bucket_of(MAX_COORD, cell));
    assert!(bucket_of(-v, cell) == bucket_of(-MAX_COORD, cell));
    kani::cover!(v.is_infinite(), "an infinity");
}

/// The outermost buckets for one fixed cell.
macro_rules! outermost_with {
    ($cell:expr, $name:ident) => {
        #[kani::proof]
        fn $name() {
            past_the_limit_is_the_outermost_bucket($cell);
        }
    };
}

outermost_with!(1.0, a_number_past_the_limit_is_the_outermost_bucket_on_its_side_with_a_cell_of_1);
outermost_with!(0.75, a_number_past_the_limit_is_the_outermost_bucket_on_its_side_with_a_cell_of_three_quarters);
outermost_with!(SMALLEST_CELL, a_number_past_the_limit_is_the_outermost_bucket_on_its_side_with_the_smallest_cell);
outermost_with!(LARGEST_CELL, a_number_past_the_limit_is_the_outermost_bucket_on_its_side_with_the_largest_cell);

/// For any number and any cell the buckets are made with: the bucket is within 2^41 of 0 either way (the limit over the smallest cell is 10^12, below
/// 2^40), so the difference of two buckets and that difference plus one never overflow.
#[kani::proof]
fn with_a_cell_the_buckets_are_made_with_no_bucket_is_past_2_to_the_41() {
    let (v, cell): (f64, f64) = (kani::any(), kani::any());
    kani::assume((cell >= SMALLEST_CELL) & (cell <= LARGEST_CELL));
    let b = bucket_of(v, cell);
    assert!(b.unsigned_abs() <= 1 << 41);
    kani::cover!(b.unsigned_abs() > 1 << 39, "a bucket far out");
}

/// For a fixed cell and any two numbers, the larger number's bucket is never before the smaller's (NaN, which is in no order, aside).
fn the_bucket_never_goes_down_as_the_number_goes_up(cell: f64) {
    let (a, b): (f64, f64) = (kani::any(), kani::any());
    kani::assume(a <= b);
    assert!(bucket_of(a, cell) <= bucket_of(b, cell));
    kani::cover!((a < 0.0) & (b > 0.0), "numbers on either side of 0");
}

/// The order for one fixed cell.
macro_rules! ordered_with {
    ($cell:expr, $name:ident) => {
        #[kani::proof]
        fn $name() {
            the_bucket_never_goes_down_as_the_number_goes_up($cell);
        }
    };
}

ordered_with!(1.0, the_bucket_never_goes_down_as_the_number_goes_up_with_a_cell_of_1);
ordered_with!(0.75, the_bucket_never_goes_down_as_the_number_goes_up_with_a_cell_of_three_quarters);
ordered_with!(LARGEST_CELL, the_bucket_never_goes_down_as_the_number_goes_up_with_the_largest_cell);
