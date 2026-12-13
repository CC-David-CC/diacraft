//! The four ranges a new Color by Value item of ranges starts with (`docs/editing-commands.md`).
//!
//! * The span runs from the smaller of 0 and the smallest number the field holds on the shapes to the larger of 0 and the largest, **each end rounded away from 0 to its
//!   first significant digit** (63 gives 70, 250 gives 300, 1234 gives 2000, -33 gives -40; 0.9, 40 and -30 stay as they are). Four rows split it into four equal parts, the highest first.
//!   A field whose values are all below 0 has the top 0 (-40, -12 and -5 give -40 to 0). The census read all of this. A field that holds no
//!   number but 0, or no number at all, has the span 0 to 100 (DiaCraft's rule, not read).
//! * The work is done in decimal digits and never in binary floating point, which would turn 0.07 into 0.08 (rounding up at its first digit), 0.3 into
//!   0.30000000000000004 and three quarters of 0.3 into 0.22499999999999998. Each bound is the shortest decimal text of the exact quarter: 0.225, 0.45 and 0.675 for 0.9; 22.5, 5 and
//!   -12.5 for -30 to 40.
//! * Hostile input, AGENTS.md: a value that is no finite number is passed over (`diacraft_calc::parse_decimal` says which), and so is a text of more than
//!   [`MOST_CHARS`] characters. An end is kept between 10^-15 and 10^15 in size, so the sums fit in 128 bits and no text is long: a larger number gives 10^15, and a smaller one, which is
//!   not 0, gives 10^-15.

use diacraft_calc::parse_decimal;

/// The largest place an end is kept at, and the smallest.
const HIGHEST_PLACE: i32 = 15;
const LOWEST_PLACE: i32 = -15;
/// The longest text of a value that is looked at.
const MOST_CHARS: usize = 4_096;
/// The sums are in units of 10^-17: the smallest end, 10^-15, is 100 of them, so a quarter of any span is a whole number of them.
const UNIT_PLACE: i32 = 17;
/// One whole in those units.
const WHOLE: i128 = 100_000_000_000_000_000;

/// The size of a number that is not 0: the place of its first significant digit (2 for 250, -1 for 0.9) and its significant digits, the first not 0 and the last not 0. The derived
/// order, place first and then the digits, puts the larger size last.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Size {
    place: i32,
    digits: Vec<u8>,
}

/// The sign (true for a number below 0) and size of the number a text holds; `None` for a text that is no finite number and for 0.
fn read(text: &str) -> Option<(bool, Size)> {
    if text.len() > MOST_CHARS {
        return None;
    }
    parse_decimal(text)?;
    let t = text.trim_matches(|c: char| c.is_ascii_whitespace());
    let (negative, t) = match t.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    let (mantissa, exponent) = match t.find(['e', 'E']) {
        Some(at) => (t.get(..at)?, t.get(at.checked_add(1)?..)?),
        None => (t, ""),
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let all: Vec<u8> = whole.bytes().chain(fraction.bytes()).map(|b| b.wrapping_sub(b'0')).collect();
    let first = all.iter().position(|d| *d != 0)?;
    let mut digits: Vec<u8> = all.get(first..)?.to_vec();
    while digits.last() == Some(&0) {
        digits.pop();
    }
    // The first digit stands `whole.len() - 1 - first` places above the units; the exponent moves it further.
    let place = i32::try_from(whole.len()).ok()?.checked_sub(1)?.checked_sub(i32::try_from(first).ok()?)?.saturating_add(exponent_of(exponent));
    Some((negative, Size { place, digits }))
}

/// The value of the exponent text of a number, a sign and digits or none, held between -100000 and 100000: a shift of that many places is past the ends that are kept.
fn exponent_of(text: &str) -> i32 {
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let magnitude = digits.bytes().fold(0_i32, |sum, b| sum.saturating_mul(10).saturating_add(i32::from(b.wrapping_sub(b'0'))).min(100_000));
    if negative { -magnitude } else { magnitude }
}

/// 10 to the power `place`, in units of 10^-17; `None` outside the places the ends are kept at.
fn power(place: i32) -> Option<i128> {
    let exponent = u32::try_from(place.checked_add(UNIT_PLACE)?).ok()?;
    10_i128.checked_pow(exponent)
}

/// The end `size` gives, rounded away from 0 at its first significant digit, in units of 10^-17: a size of one significant digit stays as it is, and one of more goes up by one at that
/// digit (63 to 70, 91 to 100).
fn end_of(size: &Size) -> Option<i128> {
    let first = *size.digits.first()?;
    let (digit, place) = match (size.digits.len() > 1, first) {
        (false, _) => (first, size.place),
        (true, 9) => (1, size.place.saturating_add(1)),
        (true, _) => (first.saturating_add(1), size.place),
    };
    let (digit, place) = if place > HIGHEST_PLACE {
        (1, HIGHEST_PLACE)
    } else if place < LOWEST_PLACE {
        (1, LOWEST_PLACE)
    } else {
        (digit, place)
    };
    i128::from(digit).checked_mul(power(place)?)
}

/// The text of a number held in units of 10^-17: its shortest decimal, with no sign for 0.
fn text_of(units: i128) -> String {
    let magnitude = units.unsigned_abs();
    let one = WHOLE.unsigned_abs();
    let (whole, part) = (magnitude / one, magnitude % one);
    let mut out = String::new();
    if units < 0 {
        out.push('-');
    }
    out.push_str(&whole.to_string());
    if part != 0 {
        out.push('.');
        out.push_str(format!("{part:017}").trim_end_matches('0'));
    }
    out
}

/// The four ranges of a field whose values on the shapes are `values`, the highest first, each as the text of its bottom (Value 1) and its top (Value 2).
pub(crate) fn offered(values: &[String]) -> Vec<(String, String)> {
    let (mut largest, mut smallest): (Option<Size>, Option<Size>) = (None, None);
    for value in values {
        let Some((negative, size)) = read(value) else { continue };
        let held = if negative { &mut smallest } else { &mut largest };
        if held.as_ref().is_none_or(|before| size > *before) {
            *held = Some(size);
        }
    }
    let end = |size: Option<&Size>| size.map_or(Some(0), end_of);
    let (top, bottom) = match (end(largest.as_ref()), end(smallest.as_ref())) {
        (Some(top), Some(below)) => (top, below.saturating_neg()),
        _ => (0, 0),
    };
    // A field that holds no number but 0 has the span 0 to 100.
    let (top, bottom) = if top == 0 && bottom == 0 { (WHOLE.saturating_mul(100), 0) } else { (top, bottom) };
    let quarter = top.saturating_sub(bottom) / 4;
    let at = |k: i128| bottom.saturating_add(quarter.saturating_mul(k));
    (0..4_i128).rev().map(|k| (text_of(at(k)), text_of(at(k + 1)))).collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    /// The four ranges of `values`, each as "bottom to top".
    fn rows(values: &[&str]) -> Vec<String> {
        let values: Vec<String> = values.iter().map(|v| (*v).to_owned()).collect();
        offered(&values).into_iter().map(|(from, to)| format!("{from} to {to}")).collect()
    }

    const NONE: [&str; 4] = ["75 to 100", "50 to 75", "25 to 50", "0 to 25"];

    #[test]
    fn the_four_ranges_of_the_readings_split_the_span_in_decimal_digits() {
        assert_eq!(rows(&["5", "12", "250"]), ["225 to 300", "150 to 225", "75 to 150", "0 to 75"]);
        assert_eq!(rows(&["0.2", "0.5", "0.9"]), ["0.675 to 0.9", "0.45 to 0.675", "0.225 to 0.45", "0 to 0.225"]);
        assert_eq!(rows(&["-30", "10", "40"]), ["22.5 to 40", "5 to 22.5", "-12.5 to 5", "-30 to -12.5"]);
        assert_eq!(rows(&["21", "42", "63"]), ["52.5 to 70", "35 to 52.5", "17.5 to 35", "0 to 17.5"]);
    }

    #[test]
    fn the_four_sets_of_the_second_reading_a_negative_bottom_all_below_zero_four_digits_and_one_value() {
        assert_eq!(rows(&["-33", "10", "47"]), ["27.5 to 50", "5 to 27.5", "-17.5 to 5", "-40 to -17.5"]);
        assert_eq!(rows(&["-40", "-12", "-5"]), ["-10 to 0", "-20 to -10", "-30 to -20", "-40 to -30"]);
        assert_eq!(rows(&["5", "7", "1234"]), ["1500 to 2000", "1000 to 1500", "500 to 1000", "0 to 500"]);
        assert_eq!(rows(&["7", "7", "7"]), ["5.25 to 7", "3.5 to 5.25", "1.75 to 3.5", "0 to 1.75"]);
    }

    #[test]
    fn no_number_but_0_has_the_span_0_to_100_and_a_value_that_is_no_finite_number_is_passed_over() {
        assert_eq!(rows(&["0", "0"]), NONE);
        assert_eq!(rows(&[]), NONE);
        assert_eq!(rows(&["x", "", "inf", "NaN", "1e999", "0x10"]), NONE, "a value that is no finite number is passed over");
    }

    #[test]
    fn a_value_at_one_significant_digit_stays_and_binary_floating_point_has_no_say() {
        assert_eq!(rows(&["0.1", "0.2", "0.3"]), ["0.225 to 0.3", "0.15 to 0.225", "0.075 to 0.15", "0 to 0.075"]);
        assert_eq!(rows(&["0.01", "0.07"]), ["0.0525 to 0.07", "0.035 to 0.0525", "0.0175 to 0.035", "0 to 0.0175"]);
        assert_eq!(rows(&["0.7"])[0], "0.525 to 0.7");
        // A digit past the first goes up by one at the first, and 9 goes up to the next place.
        assert_eq!(rows(&["0.071"])[0], "0.06 to 0.08");
        assert_eq!(rows(&["91"])[0], "75 to 100");
        assert_eq!(rows(&["-91"]), ["-25 to 0", "-50 to -25", "-75 to -50", "-100 to -75"]);
        assert_eq!(rows(&["1234.5", "-0.0345"]), ["1499.99 to 2000", "999.98 to 1499.99", "499.97 to 999.98", "-0.04 to 499.97"]);
    }

    #[test]
    fn exponents_signs_blanks_and_points_are_read_as_a_number_is() {
        assert_eq!(rows(&["1.5e2", " 40 ", "+3"])[0], "150 to 200");
        assert_eq!(rows(&[".5", "5."]), ["3.75 to 5", "2.5 to 3.75", "1.25 to 2.5", "0 to 1.25"]);
        assert_eq!(rows(&["25E-1"])[0], "2.25 to 3");
        assert_eq!(rows(&["0.007"])[0], "0.00525 to 0.007");
        assert_eq!(rows(&["-0"]), NONE);
    }

    #[test]
    fn a_hostile_value_keeps_the_ends_between_ten_to_the_15_and_ten_to_the_minus_15() {
        assert_eq!(rows(&["1e300"])[0], "750000000000000 to 1000000000000000");
        assert_eq!(rows(&["1e-300"])[3], "0 to 0.00000000000000025");
        assert_eq!(rows(&["-1e300", "1e300"])[0], "500000000000000 to 1000000000000000");
        assert_eq!(rows(&["9.5e14"])[0], "750000000000000 to 1000000000000000", "it rounds up to 10^15, the end that is kept");
        assert_eq!(rows(&["9e14"])[0], "675000000000000 to 900000000000000", "a first digit alone stays");
        let long = format!("{}1", "0".repeat(5_000));
        assert_eq!(rows(&[long.as_str()]), NONE, "a text of 5000 characters is passed over");
        assert_eq!(rows(&["1e99999999999999999999"]), NONE, "an exponent past a double is no number");
    }
}
