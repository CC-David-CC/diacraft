//! Proofs of what the Save page's box of minutes takes.

use super::{MOST_RECOVERY_MINUTES, minutes_of};

/// The longest text the harness types: four characters reach `0120`, and `1000` past the top of the range.
const N: usize = 4;

/// Whether an ASCII byte is a blank that `str::trim` takes off: a space, or a tab, line feed, vertical tab, form feed or carriage return.
fn blank(byte: u8) -> bool {
    byte == b' ' || (0x09..=0x0d).contains(&byte)
}

/// Every ASCII text of up to four characters typed in the box gives a number only when, with the blanks at its ends taken off, it is digits that write a
/// number from 1 to 120, and then it gives that number; any other text gives none, which `parse_minutes` refuses in words. The box never panics.
/// (`minutes_of`, not `parse_minutes`: the refusal's `format!` is beyond what Kani checks in time.)
#[kani::proof]
#[kani::unwind(10)]
fn the_box_of_minutes_takes_exactly_the_whole_numbers_from_1_to_120() {
    let bytes: [u8; N] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= N);
    for byte in bytes {
        kani::assume(byte.is_ascii());
    }
    let Ok(text) = core::str::from_utf8(&bytes[..len]) else { panic!("ASCII is UTF-8") };
    // What the box should take, worked out on the bytes.
    let (mut start, mut end) = (0, len);
    while start < end && blank(bytes[start]) {
        start += 1;
    }
    while end > start && blank(bytes[end - 1]) {
        end -= 1;
    }
    let mut value: u32 = 0;
    let mut digits = start < end;
    for byte in &bytes[start..end] {
        if byte.is_ascii_digit() {
            value = value * 10 + u32::from(byte - b'0');
        } else {
            digits = false;
        }
    }
    let expected = (digits && (1..=u32::from(MOST_RECOVERY_MINUTES)).contains(&value)).then_some(value);
    assert!(minutes_of(text).map(u32::from) == expected);
    kani::cover!(expected == Some(120), "the most minutes");
    kani::cover!(expected == Some(1), "the fewest minutes");
    kani::cover!(digits && value == 121, "one minute past the most, refused");
    kani::cover!(expected.is_some() && start > 0, "a number with a blank before it");
}
