//! Kani proofs of where a number ends in the text of a formula.

use super::{exponent_start, number_len};

/// Where a scan by the grammar of R16 (`digits [. digits] [E [sign] digits]`) has got to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum At {
    Digits,
    Fraction,
    /// An E, and no digit of its exponent.
    Letter,
    /// An E and a sign, and no digit of its exponent.
    Sign,
    Exponent,
}

/// The place after `at` and the byte `byte`; `None` when the grammar has no such number.
fn step(at: At, byte: u8) -> Option<At> {
    match (at, byte) {
        (At::Digits, b'0'..=b'9') => Some(At::Digits),
        (At::Digits, b'.') => Some(At::Fraction),
        (At::Fraction, b'0'..=b'9') => Some(At::Fraction),
        (At::Digits | At::Fraction, b'e' | b'E') => Some(At::Letter),
        (At::Letter, b'+' | b'-') => Some(At::Sign),
        (At::Letter | At::Sign | At::Exponent, b'0'..=b'9') => Some(At::Exponent),
        _ => None,
    }
}

/// Every text of up to six bytes: the number is the longest start of it that the grammar takes, and "only digits" is said exactly
/// when that start has no point and no exponent.
#[kani::proof]
#[kani::unwind(8)]
fn a_number_is_the_longest_start_of_the_text_that_the_grammar_takes() {
    let held: [u8; 6] = kani::any();
    let count: usize = kani::any();
    kani::assume(count <= held.len());
    let Some(bytes) = held.get(..count) else { return };

    let (mut at, mut longest, mut plain) = (Some(At::Digits), 0, true);
    for (n, byte) in bytes.iter().enumerate() {
        at = at.and_then(|at| step(at, *byte));
        if matches!(at, Some(At::Digits | At::Fraction | At::Exponent)) {
            longest = n + 1;
            plain = matches!(at, Some(At::Digits));
        }
    }

    let (len, whole) = number_len(bytes);
    assert!(len == longest);
    assert!(whole == plain);
    kani::cover!(whole & (len == 6), "digits to the end of the text");
    kani::cover!(whole & (len == 1) & (count == 6), "a digit and something else");
    kani::cover!(!whole & (len == 2) & (count == 2), "a point last, or an exponent with no digit before it");
    kani::cover!(!whole & (len == 6) & (at == Some(At::Exponent)), "an exponent to the end of the text");
    kani::cover!((len == 1) & (at == Some(At::Sign)), "an E and a sign with no digit after them");
    kani::cover!(len == 0, "no number");
}

/// Every text of four bytes and every place in it or past it: an exponent starts at `end` when an E is there and a digit is right
/// after it, or after one sign, and the place given is that digit's.
#[kani::proof]
#[kani::unwind(6)]
fn an_exponent_is_an_e_with_a_digit_right_after_it_or_after_one_sign() {
    let bytes: [u8; 4] = kani::any();
    let end: usize = kani::any();
    let after = |n: usize| end.checked_add(n).and_then(|at| bytes.get(at)).copied();
    let letter = matches!(after(0), Some(b'e' | b'E'));
    let digit = |n: usize| after(n).is_some_and(|byte| byte.is_ascii_digit());
    let wanted = if letter && digit(1) {
        Some(end + 1)
    } else if letter && matches!(after(1), Some(b'+' | b'-')) && digit(2) {
        Some(end + 2)
    } else {
        None
    };
    let found = exponent_start(&bytes, end);
    assert!(found == wanted);
    kani::cover!((found == Some(1)) & (end == 0), "a digit right after the E");
    kani::cover!((found == Some(3)) & (end == 1), "a digit after a sign, the last byte of the text");
    kani::cover!(found.is_none() & letter, "an E and no digit");
    kani::cover!(found.is_none() & (end == usize::MAX), "a place past every text");
}
