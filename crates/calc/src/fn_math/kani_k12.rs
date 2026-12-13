//! Kani proofs of group K12 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! **`BOUND`'s helpers (survey row 58).** [`nested_flags`], the sweep that tells which ranges lie inside another, ends for every list of up to
//! three ranges of any numbers, NaN and the infinities included: it compared a group's first range with itself, which is false for a range that
//! holds NaN, so it never moved on (the fix starts the group's walk after its first range). Both types of `BOUND` give the value or one of the
//! bounds, never a number of their own, for any value and ranges. For the value 0 and ranges as `BOUND` makes them (the two ends in order, so
//! no NaN), type 0 ([`bound_inclusive`]) gives the value when a range holds it and otherwise the closest bound, the earliest of equals; and type 1
//! ([`bound_exclusive`]) gives the value when no range holds it strictly and otherwise the closest bound of a range no other range holds, an end
//! before a begin on a tie. The sweep flags a range exactly when another range, not equal to it, holds it, for every number but NaN. That law
//! found two more faults, fixed with it: a range that began at a negative zero was missed by one from zero that held it (`total_cmp` sorts -0
//! first; `BOUND(0.5, 1, FALSE, -0, 1, FALSE, 0, 2)` gave 1, not 0), and a range ending at minus infinity was flagged with no range around it
//! (the largest end started at minus infinity).
//!
//! **Why the value is 0 in the two laws of the closest bound.** The distance to a bound is a float subtraction, and a harness that does the
//! code's arithmetic again makes the solver prove two circuits equal (the trap `kani_proofs.rs` names). From 0 the distance is the size of the
//! bound, exactly, so the laws are stated with compares only; the law "the value or one of the bounds" holds the other values.
//!
//! **The closest bound: one and two ranges.** With three ranges the law of type 0 was proved in 234 s and that of type 1 ran past 600 s,
//! two harnesses at a time in a gated batch, against the 300 s that `cargo xtask kani` gives a harness on a busy machine: the two are kept
//! for one and two ranges. The sweep, its flags and the law "the value or one of the bounds" are kept for three.
//!
//! **`CEILING` and `FLOOR`'s [`quotient`] (survey row 43).** For any finite number and divisor that is not zero it is never NaN, and it has the
//! sign of the quotient: positive operands, as `to_multiple` gives it, give no negative step count. Kani's NaN check is off for this crate
//! (`Cargo.toml`), so the NaN that `r - whole` makes for an infinite quotient (`1E308 / 1E-308`) is not a failure: the answer is the infinite
//! quotient, which the law allows. The row's "truncates toward zero" is not what `quotient` does: it gives the quotient, or the whole number
//! nearest it when the quotient is within a relative 1E-12 of it, and `to_multiple` takes the floor or the ceiling after it. That snap is not
//! proved here: stating it needs `round`, a subtraction and a product again on the result (the same trap).

use super::{bound_exclusive, bound_inclusive, nested_flags, quotient};

/// Whether `r` is `v` or one of the bounds of `ranges`, bit for bit (so a NaN counts as itself).
fn is_the_value_or_a_bound(r: f64, v: f64, ranges: &[(f64, f64)]) -> bool {
    let same = |x: f64| x.to_bits() == r.to_bits();
    same(v) | ranges.iter().any(|&(b, e)| same(b) | same(e))
}

/// The bound in place `i` of the ranges, in the order the two types of `BOUND` look at them: the begin, then the end, of each range in turn.
fn bound_at(ranges: &[(f64, f64)], i: usize) -> f64 {
    let (b, e) = ranges[i / 2];
    if i % 2 == 0 { b } else { e }
}

/// Whether range `i` lies inside another range that is not equal to it (`==`): the meaning [`nested_flags`] gives in `n log n`, said by
/// comparing each pair.
fn held_by_another(ranges: &[(f64, f64)], i: usize) -> bool {
    let (b, e) = ranges[i];
    ranges.iter().any(|&(ob, oe)| (ob, oe) != (b, e) && ob <= b && e <= oe)
}

/// Every loop of the sweep ends, for every list of `$n` ranges of any numbers, NaN and the infinities included, and it gives one flag a range.
/// Red before the fix: a range that holds NaN never moved the sweep on (the unwinding assertion of its loop).
macro_rules! sweep_ends {
    ($name:ident, $n:literal) => {
        #[kani::proof]
        #[kani::unwind(5)]
        fn $name() {
            let ranges: [(f64, f64); $n] = kani::any();
            let flags = nested_flags(&ranges);
            assert!(flags.len() == $n);
            kani::cover!(ranges[0].0.is_nan(), "a range that begins with NaN");
            kani::cover!(ranges[$n - 1].1.is_nan() & !ranges[$n - 1].0.is_nan(), "a range that ends with NaN");
        }
    };
}

sweep_ends!(bound_sweep_ends_for_any_one_range, 1);
sweep_ends!(bound_sweep_ends_for_any_two_ranges, 2);
sweep_ends!(bound_sweep_ends_for_any_three_ranges, 3);

/// Both types of `BOUND` end and give the value or one of the bounds, for any value and `$n` ranges of any numbers (NaN, the infinities and
/// either zero included), never a number of their own.
macro_rules! value_or_a_bound {
    ($name:ident, $n:literal) => {
        #[kani::proof]
        #[kani::unwind(5)]
        fn $name() {
            let ranges: [(f64, f64); $n] = kani::any();
            let v: f64 = kani::any();
            let inclusive = bound_inclusive(v, &ranges);
            let exclusive = bound_exclusive(v, &ranges);
            assert!(is_the_value_or_a_bound(inclusive, v, &ranges));
            assert!(is_the_value_or_a_bound(exclusive, v, &ranges));
            kani::cover!(inclusive.to_bits() != v.to_bits(), "type 0 moves the value to a bound");
            kani::cover!(exclusive.to_bits() != v.to_bits(), "type 1 moves the value to a bound");
            kani::cover!(ranges[0].0.is_nan() & (inclusive.to_bits() != v.to_bits()), "type 0 gives a bound of a range that begins with NaN");
        }
    };
}

value_or_a_bound!(bound_gives_the_value_or_one_of_its_bounds_for_one_range, 1);
value_or_a_bound!(bound_gives_the_value_or_one_of_its_bounds_for_two_ranges, 2);
value_or_a_bound!(bound_gives_the_value_or_one_of_its_bounds_for_three_ranges, 3);

/// Type 0 for the value 0 and `$n` ranges as `BOUND` makes them (each begin at most its end, which leaves out NaN; the infinities and both zeros
/// in): the value when a range holds it, ends included; otherwise the closest bound, and the earliest of equals in the order begin, end of each
/// range in turn.
macro_rules! inclusive_closest {
    ($name:ident, $n:literal) => {
        #[kani::proof]
        #[kani::unwind(8)]
        fn $name() {
            let ranges: [(f64, f64); $n] = kani::any();
            for &(b, e) in &ranges {
                kani::assume(b <= e);
            }
            let r = bound_inclusive(0.0, &ranges);
            if ranges.iter().any(|&(b, e)| b <= 0.0 && 0.0 <= e) {
                assert!(r.to_bits() == 0.0f64.to_bits());
            } else {
                let size = r.abs();
                let mut first_of_its_size = None;
                for i in 0..2 * $n {
                    let bound = bound_at(&ranges, i);
                    assert!(size <= bound.abs());
                    if first_of_its_size.is_none() && bound.abs() == size {
                        first_of_its_size = Some(bound);
                    }
                }
                assert!(first_of_its_size.is_some_and(|bound| bound.to_bits() == r.to_bits()));
                kani::cover!(r == ranges[$n - 1].1, "the last end");
                kani::cover!(r == ranges[0].0, "the first begin");
                // One range has no tie outside it (`-e <= 0 <= e`), so with one range any path covers this.
                kani::cover!(
                    ($n == 1) | ((bound_at(&ranges, 2 * $n - 1).abs() == size) & (r.to_bits() != ranges[$n - 1].1.to_bits())),
                    "a tie: the earlier"
                );
            }
        }
    };
}

inclusive_closest!(bound_type_0_gives_the_value_or_the_closest_bound_the_earliest_of_equals_for_one_range, 1);
inclusive_closest!(bound_type_0_gives_the_value_or_the_closest_bound_the_earliest_of_equals_for_two_ranges, 2);

/// The sweep flags a range exactly when another range, not equal to it, holds it ([`held_by_another`]), for `$n` ranges of any numbers but NaN
/// (the infinities and both zeros in, a zero of either sign being one number as `==` and `<=` read it), the ends in either order. An equal range
/// does not count, so of two equal ranges with nothing around them neither is flagged.
macro_rules! flags_exactly {
    ($name:ident, $n:literal) => {
        #[kani::proof]
        #[kani::unwind(5)]
        fn $name() {
            let ranges: [(f64, f64); $n] = kani::any();
            for &(b, e) in &ranges {
                kani::assume(!b.is_nan() & !e.is_nan());
            }
            let flags = nested_flags(&ranges);
            for i in 0..$n {
                assert!(flags[i] == held_by_another(&ranges, i));
            }
            // One range is never held, so with one range any path covers these two.
            kani::cover!(($n == 1) | flags[$n - 1], "a range held by another");
            kani::cover!(($n == 1) | ((ranges[0] == ranges[$n - 1]) & !flags[0]), "two equal ranges and neither held");
        }
    };
}

flags_exactly!(a_range_is_flagged_exactly_when_another_range_not_equal_to_it_holds_it_one_range, 1);
flags_exactly!(a_range_is_flagged_exactly_when_another_range_not_equal_to_it_holds_it_two_ranges, 2);
flags_exactly!(a_range_is_flagged_exactly_when_another_range_not_equal_to_it_holds_it_three_ranges, 3);

/// Type 1 for the value 0 and `$n` ranges as `BOUND` makes them (each begin at most its end, which leaves out NaN; the infinities and both
/// zeros in): the value when no range holds it strictly (a value on a bound is outside); otherwise the closest bound of a range no other range
/// holds ([`held_by_another`]), the earliest end of the closest if one is an end, else the earliest begin.
macro_rules! exclusive_closest {
    ($name:ident, $n:literal) => {
        #[kani::proof]
        #[kani::unwind(8)]
        fn $name() {
            let ranges: [(f64, f64); $n] = kani::any();
            for &(b, e) in &ranges {
                kani::assume(b <= e);
            }
            let r = bound_exclusive(0.0, &ranges);
            if !ranges.iter().any(|&(b, e)| b < 0.0 && 0.0 < e) {
                assert!(r.to_bits() == 0.0f64.to_bits());
            } else {
                let size = r.abs();
                let (mut first_end, mut first_begin) = (None, None);
                for i in 0..2 * $n {
                    if held_by_another(&ranges, i / 2) {
                        continue;
                    }
                    let bound = bound_at(&ranges, i);
                    assert!(size <= bound.abs());
                    if bound.abs() == size {
                        let first = if i % 2 == 1 { &mut first_end } else { &mut first_begin };
                        if first.is_none() {
                            *first = Some(bound);
                        }
                    }
                }
                assert!(first_end.or(first_begin).is_some_and(|bound| bound.to_bits() == r.to_bits()));
                kani::cover!(first_end.is_some() & first_begin.is_some(), "an end and a begin at the same distance: the end");
                // One range is never held, so with one range any path covers this.
                kani::cover!(($n == 1) | held_by_another(&ranges, 0), "a bound of a held range left out");
            }
        }
    };
}

exclusive_closest!(bound_type_1_gives_the_value_or_the_closest_bound_of_a_range_none_holds_for_one_range, 1);
exclusive_closest!(bound_type_1_gives_the_value_or_the_closest_bound_of_a_range_none_holds_for_two_ranges, 2);

/// `quotient` for **every** finite number and divisor that is not zero: never NaN, 0 for a zero number, and of the sign of the quotient (no
/// negative step count from the positive operands `to_multiple` gives it). An infinite quotient is the infinite answer.
#[kani::proof]
fn a_quotient_of_finite_numbers_by_a_divisor_not_zero_is_never_nan_and_has_their_sign() {
    let (n, m): (f64, f64) = kani::any();
    kani::assume(n.is_finite() & m.is_finite() & (m != 0.0));
    let q = quotient(n, m);
    assert!(!q.is_nan());
    if n == 0.0 {
        assert!(q == 0.0);
    } else if (n > 0.0) == (m > 0.0) {
        assert!(q >= 0.0);
    } else {
        assert!(q <= 0.0);
    }
    kani::cover!(q.is_infinite(), "a quotient past the largest number is infinite, not NaN");
    kani::cover!((n == 0.3) & (m == 0.1) & (q == 3.0), "0.3 / 0.1, a hair below 3, is snapped to 3");
    kani::cover!((q > 0.0) & (q < 1.0), "a fraction is kept");
}
