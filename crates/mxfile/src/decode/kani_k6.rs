//! Kani proofs of group K6 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! The decode of a compressed page, each step over **every** input of its size:
//! - **The tables.** `b64_value`, `hex_digit`, `percent_byte`, `utf8_len`, `b64_length_ok` and `b64_quad` are each exactly their table, for every byte, pair of bytes,
//!   count and group: the Base64 alphabet of RFC 4648, the hexadecimal digits in either case, the leading ones of a UTF-8 lead byte, and the bits of a group of values.
//! - **The forgiving Base64 decode** (step 1), on the bytes after the trim (`base64_forgiving_bytes`; `trim_js` asks Unicode's table of blanks, which is out of
//!   reach on symbolic text): `Ok` exactly where WHATWG's forgiving-base64 decode succeeds, written as the standard writes its steps (remove the white space, then one or
//!   two `=` at the end of a length that is a multiple of four, then fail a length that leaves one over four or a character outside the alphabet); the output is three
//!   quarters of the values, made in the reserve set aside before the walk (no reallocation), and its bytes are the values' bits, eight at a time.
//! - **The URI decode** (step 3), on the bytes before the check that they are UTF-8 (`uri_decode_bytes`; the lengths of `String::from_utf8` are out of reach): `Ok`
//!   exactly where ECMAScript's Decode succeeds, written as a reader of tokens with a count of continuations still owed; each `%` is consumed with exactly two
//!   hexadecimal digits, so the output is the input less two bytes for each `%`, never more than the input, and made in the reserve set aside before the walk; and on
//!   an escape, its byte is Decode's.
//!
//! Every input byte is symbolic (all 256 values) unless a harness fixes some (the place of the `%` of an escape), so a harness over `N` bytes holds for every text of
//! `N` bytes; a text that is shorter once its white space is removed is one of them. The decoders' loops run at most once per byte, so a harness's bound is its size
//! and one or two.
//!
//! Out of reach (each tried in two forms, task): the URI decode of six and of nine bytes, which ran past ten minutes over every text and past the 20 GB of
//! the gate over texts of escapes; and the bytes of eight Base64 bytes, whose second form (eight characters of the alphabet) took 270 s alone, past the time
//! `cargo xtask kani` gives a harness among others. The answer and the size of eight Base64 bytes are proved; their bytes, for four and six.

use super::{StepError, b64_length_ok, b64_quad, b64_value, base64_forgiving_bytes, escape_at, hex_digit, percent_byte, uri_decode_bytes, utf8_len};

/// The Base64 alphabet of RFC 4648 (its table 1), in the order of the values.
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// The hexadecimal digits in the order of their values, in lower case.
const LOWER: &[u8; 16] = b"0123456789abcdef";

/// The hexadecimal digits in the order of their values, in upper case.
const UPPER: &[u8; 16] = b"0123456789ABCDEF";

// ------------------------------------------------------------------------------------------------------------------------------------------------------------ the tables

/// `b64_value` of **every** byte is the byte's place in the alphabet, and every character of the alphabet has its place: so the bytes outside the alphabet, and only
/// they, have no value.
#[kani::proof]
fn a_base64_byte_is_its_place_in_the_alphabet_and_any_other_byte_has_no_value() {
    let c: u8 = kani::any();
    let got = b64_value(c);
    if let Some(v) = got {
        assert!(ALPHABET.get(usize::from(v)) == Some(&c));
    }
    let place: usize = kani::any();
    kani::assume(place < ALPHABET.len());
    assert!(b64_value(ALPHABET[place]) == u8::try_from(place).ok());
    kani::cover!(got.is_none(), "a byte outside the alphabet");
    kani::cover!(got == Some(0), "the first character");
    kani::cover!(got == Some(63), "the last character");
}

/// `b64_quad` of **every** group of four bytes and every count: a group of 2, 3 or 4 values makes 1, 2 or 3 bytes (three quarters of the count), each the next eight
/// bits of the values' six (the low six of each byte of the group, RFC 4648's layout), the bytes not made are 0, an empty group makes none, and no other count is a group.
#[kani::proof]
fn a_group_of_base64_values_makes_the_bytes_of_its_bits_and_no_other_count_is_a_group() {
    let q: [u8; 4] = kani::any();
    let n: usize = kani::any();
    let got = b64_quad(q, n);
    let [a, b, c, d] = q.map(|v| v & 0x3F);
    let bits = [(a << 2) | (b >> 4), ((b & 0x0F) << 4) | (c >> 2), ((c & 0x03) << 6) | d];
    let group = matches!(n, 0 | 2 | 3 | 4);
    assert!(got.is_some() == group);
    if let Some((made, count)) = got {
        assert!(count == 3 * n / 4);
        for (i, (byte, bit)) in made.iter().zip(bits).enumerate() {
            assert!(*byte == if i < count { bit } else { 0 });
        }
    }
    kani::cover!(got.is_some_and(|(_, count)| count == 3), "a whole group");
    kani::cover!(got.is_some_and(|(_, count)| count == 1), "a group of two values");
    kani::cover!(got.is_none(), "a count that is no group");
}

/// `b64_length_ok` of **every** count of values is its remainder's entry in the table of WHATWG's step 3: only a count that leaves one over four cannot be a text.
#[kani::proof]
fn a_count_of_base64_values_can_be_a_text_unless_it_leaves_one_over_four() {
    const TABLE: [bool; 4] = [true, false, true, true];
    let n: usize = kani::any();
    let ok = b64_length_ok(n);
    assert!(ok == TABLE[n & 3]);
    kani::cover!(!ok, "a count that leaves one over four");
    kani::cover!(ok & (n > 4), "a longer count that can be a text");
}

/// `hex_digit` of **every** byte is the byte's place among the digits, in lower or in upper case, and every digit of either case has its place: so the bytes that are
/// no digit, and only they, have no value.
#[kani::proof]
fn a_hexadecimal_digit_is_its_place_in_either_case_and_any_other_byte_has_no_value() {
    let c: u8 = kani::any();
    let got = hex_digit(c);
    if let Some(v) = got {
        let v = usize::from(v);
        assert!(LOWER.get(v) == Some(&c) || UPPER.get(v) == Some(&c));
    }
    let place: usize = kani::any();
    kani::assume(place < 16);
    let value = u8::try_from(place).ok();
    assert!(hex_digit(LOWER[place]) == value);
    assert!(hex_digit(UPPER[place]) == value);
    kani::cover!(got.is_none(), "a byte that is no digit");
    kani::cover!(got == Some(15), "the last digit");
}

/// `percent_byte` of **every** two bytes is the byte their digits' values write (the first the high four bits), and nothing when either is no digit; and every byte is
/// written by its two digits, in either case and in a mix of them.
#[kani::proof]
fn two_hexadecimal_digits_write_the_byte_of_their_values_and_every_byte_is_written_by_its_digits() {
    let (a, b): (u8, u8) = (kani::any(), kani::any());
    let got = percent_byte(a, b);
    match (hex_digit(a), hex_digit(b)) {
        (Some(high), Some(low)) => {
            assert!(got == Some(high * 16 + low));
        }
        _ => {
            assert!(got.is_none());
        }
    }
    let byte: u8 = kani::any();
    let (high, low) = (usize::from(byte >> 4), usize::from(byte & 0x0F));
    assert!(percent_byte(UPPER[high], UPPER[low]) == Some(byte));
    assert!(percent_byte(LOWER[high], LOWER[low]) == Some(byte));
    assert!(percent_byte(LOWER[high], UPPER[low]) == Some(byte));
    kani::cover!(got.is_none(), "two bytes that write nothing");
    kani::cover!(got == Some(0xFF), "the last byte");
}

/// `utf8_len` of **every** byte is its count of leading ones, the length of the UTF-8 sequence it leads (one for none), and nothing for a continuation (one leading
/// one) or a lead of more than four.
#[kani::proof]
fn a_utf8_lead_byte_has_its_count_of_leading_ones_and_a_continuation_or_more_than_four_has_none() {
    let lead: u8 = kani::any();
    let want = match lead.leading_ones() {
        0 => Some(1),
        ones @ 2..=4 => usize::try_from(ones).ok(),
        _ => None,
    };
    let got = utf8_len(lead);
    assert!(got == want);
    kani::cover!(got == Some(1), "a byte of ASCII");
    kani::cover!(got == Some(4), "the lead of four bytes");
    kani::cover!(got.is_none(), "a continuation or a lead of more than four");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------ Base64

/// Why WHATWG's forgiving-base64 decode fails a text.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Refusal {
    /// Its step 3: the length left leaves one over four.
    OneOverFour,
    /// Its step 4: a character that is not of the alphabet (an `=` left among the values included).
    Character,
}

/// What WHATWG's forgiving-base64 decode says of `raw`: the count of its values, or why it fails. Its steps as the standard writes them, and not as the decoder walks:
/// (1) remove ASCII white space; (2) when the length is then a multiple of four, remove one or two `=` at the end; (3) a length that leaves one over four fails; (4) a
/// character that is not ASCII alphanumeric, `+` or `/` fails. Each character left is then a value.
fn forgiving<const N: usize>(raw: &[u8; N]) -> Result<usize, Refusal> {
    let mut kept = [0u8; N];
    let mut len = 0usize;
    for &c in raw {
        if !c.is_ascii_whitespace() {
            if let Some(slot) = kept.get_mut(len) {
                *slot = c;
            }
            len += 1;
        }
    }
    if len % 4 == 0 {
        for _ in 0..2 {
            if len.checked_sub(1).and_then(|last| kept.get(last)) == Some(&b'=') {
                len -= 1;
            }
        }
    }
    if len % 4 == 1 {
        return Err(Refusal::OneOverFour);
    }
    if kept.iter().take(len).all(|c| c.is_ascii_alphanumeric() || *c == b'+' || *c == b'/') { Ok(len) } else { Err(Refusal::Character) }
}

/// `base64_forgiving_bytes` of **every** `N` bytes: `Ok` exactly where [`forgiving`] gives a count of values, never `OutOfMemory`; the output is three quarters of the
/// values (`⌊3 · values / 4⌋`), and its capacity is still the reserve set aside before the walk (`N / 4 · 3 + 3`), so it was never grown. → the bytes, the decode and
/// the rule's answer, for the harness's covers.
fn decodes_by_the_forgiving_rule<const N: usize>() -> ([u8; N], Result<Vec<u8>, StepError>, Result<usize, Refusal>) {
    let raw: [u8; N] = kani::any();
    let got = base64_forgiving_bytes(&raw);
    let rule = forgiving(&raw);
    assert!(got.is_ok() == rule.is_ok());
    assert!(!matches!(got, Err(StepError::OutOfMemory)));
    if let (Ok(out), Ok(values)) = (&got, rule) {
        assert!(out.len() == 3 * values / 4);
        assert!(out.capacity() == N / 4 * 3 + 3);
    }
    let blank_first = raw[0] == b'\n';
    let last_two = (raw[N - 2] == b'=', raw[N - 1] == b'=');
    kani::cover!(rule == Ok(N), "a text of values only");
    kani::cover!(got.is_ok() & (last_two == (true, true)), "a text with two `=`");
    kani::cover!(got.is_ok() & (last_two == (false, true)), "a text with one `=`");
    kani::cover!(got.is_ok() & blank_first, "a text with a blank");
    kani::cover!(got.is_err() & (rule == Err(Refusal::OneOverFour)), "a length that leaves one over four");
    kani::cover!(got.is_err() & (rule == Err(Refusal::Character)), "a character outside the alphabet");
    kani::cover!(got.is_err() & (raw[0] == b'=') & (raw[1] == b'A'), "a value after an `=`");
    (raw, got, rule)
}

/// A text of four bytes (one group): see [`decodes_by_the_forgiving_rule`].
#[kani::proof]
#[kani::unwind(6)]
fn a_base64_text_of_four_bytes_is_read_by_the_forgiving_rule_within_its_reserve() {
    let (_, got, _) = decodes_by_the_forgiving_rule::<4>();
    kani::cover!(got.as_ref().is_ok_and(|out| out.len() == 3), "a whole group");
}

/// A text of six bytes (a group and a part): see [`decodes_by_the_forgiving_rule`].
#[kani::proof]
#[kani::unwind(8)]
fn a_base64_text_of_six_bytes_is_read_by_the_forgiving_rule_within_its_reserve() {
    let (_, got, _) = decodes_by_the_forgiving_rule::<6>();
    kani::cover!(got.as_ref().is_ok_and(|out| out.len() == 4), "a group and three quarters of a part");
}

/// A text of eight bytes (two groups): see [`decodes_by_the_forgiving_rule`].
#[kani::proof]
#[kani::unwind(10)]
fn a_base64_text_of_eight_bytes_is_read_by_the_forgiving_rule_within_its_reserve() {
    let (raw, got, _) = decodes_by_the_forgiving_rule::<8>();
    kani::cover!(got.as_ref().is_ok_and(|out| out.len() == 6), "two whole groups");
    kani::cover!(got.is_ok() & (raw[6] == b' ') & (raw[7] == b'='), "a blank between the values and an `=`");
}

/// `base64_forgiving_bytes` of **every** `N` bytes it reads: byte `j` of the output is the bits `8j` to `8j + 8` of the values (six bits each, the first value's
/// first), the layout of RFC 4648 written as a window of two values over the bits and not as the decoder's groups. A value is `b64_value` of a byte that has one
/// (its table is proved above). → the decode, for the harness's covers.
fn decodes_to_the_bits_of_its_values<const N: usize>() -> Result<Vec<u8>, StepError> {
    let raw: [u8; N] = kani::any();
    let got = base64_forgiving_bytes(&raw);
    let mut values = [0u8; N];
    let mut count = 0usize;
    for c in raw {
        if let Some(v) = b64_value(c) {
            if let Some(slot) = values.get_mut(count) {
                *slot = v;
            }
            count += 1;
        }
    }
    if let Ok(out) = &got {
        for (j, byte) in out.iter().enumerate() {
            let (at, shift) = (8 * j / 6, 8 * j % 6);
            let window = u16::from(values.get(at).copied().unwrap_or(0)) << 6 | u16::from(values.get(at + 1).copied().unwrap_or(0));
            assert!(at + 1 < count);
            assert!(u16::from(*byte) == (window >> (4 - shift)) & 0xFF);
        }
    }
    kani::cover!(got.as_ref().is_ok_and(|out| out.len() == 2), "a part of three values");
    kani::cover!(got.as_ref().is_ok_and(|out| out.first() == Some(&0xFF)), "a first byte of all ones");
    got
}

/// The bytes of a text of four bytes: see [`decodes_to_the_bits_of_its_values`].
#[kani::proof]
#[kani::unwind(6)]
fn the_bytes_of_a_base64_text_of_four_bytes_are_the_bits_of_its_values() {
    let got = decodes_to_the_bits_of_its_values::<4>();
    kani::cover!(got.as_ref().is_ok_and(|out| out.len() == 3), "a whole group");
}

/// The bytes of a text of six bytes: see [`decodes_to_the_bits_of_its_values`].
#[kani::proof]
#[kani::unwind(8)]
fn the_bytes_of_a_base64_text_of_six_bytes_are_the_bits_of_its_values() {
    let got = decodes_to_the_bits_of_its_values::<6>();
    kani::cover!(got.as_ref().is_ok_and(|out| out.len() == 4), "a group and a part");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------ URI

/// `escape_at` of **every** four bytes and **every** place (past the end, and where two digits would run past it, included): the byte that `%` and the two digits after
/// it write, and nothing when the place holds no `%`, a digit is not one, or the escape is cut by the end. It never reads past the bytes nor overflows its place.
#[kani::proof]
fn an_escape_is_a_percent_sign_and_two_hexadecimal_digits_within_the_bytes_at_any_place() {
    let bytes: [u8; 4] = kani::any();
    let at: usize = kani::any();
    let got = escape_at(&bytes, at);
    let inside = at.checked_add(2).is_some_and(|end| end < bytes.len());
    let want = if inside && bytes[at] == b'%' { percent_byte(bytes[at + 1], bytes[at + 2]) } else { None };
    assert!(got == want);
    kani::cover!(got.is_some() & (at == 1), "the last place an escape fits");
    kani::cover!(got.is_none() & (at == 2) & (bytes[2] == b'%'), "an escape cut by the end");
    kani::cover!(got.is_none() & (at == usize::MAX), "the last place there is");
}

/// What ECMAScript's Decode (the work of `decodeURIComponent`) makes of `raw` before its check that the bytes are UTF-8: the bytes and their count, or `None` where it
/// fails. Written as a reader of tokens with a count of continuations still owed, and not as the decoder's walk of a sequence inside the walk of the text: a byte that is
/// not `%` is itself, and fails while a continuation is owed; a `%` must be followed by two hexadecimal digits, which write a byte; an escaped byte with no leading one is
/// itself; an escaped lead with two to four leading ones owes that many less one continuations; an escaped continuation (one leading one) pays one owed, and fails when
/// none is owed; a byte of five leading ones or more fails; and the end fails while one is owed.
fn decoded<const N: usize>(raw: &[u8; N]) -> Option<([u8; N], usize)> {
    let mut out = [0u8; N];
    let (mut len, mut owed, mut at) = (0usize, 0u32, 0usize);
    while let Some(&first) = raw.get(at) {
        let byte = if first == b'%' {
            let (Some(high), Some(low)) = (raw.get(at + 1).copied().and_then(hex_digit), raw.get(at + 2).copied().and_then(hex_digit)) else {
                return None;
            };
            at += 3;
            let byte = high * 16 + low;
            match (owed, byte.leading_ones()) {
                (0, 0) => {}
                (0, ones @ 2..=4) => owed = ones - 1,
                (1.., 1) => owed -= 1,
                _ => return None,
            }
            byte
        } else {
            if owed > 0 {
                return None;
            }
            at += 1;
            first
        };
        if let Some(slot) = out.get_mut(len) {
            *slot = byte;
        }
        len += 1;
    }
    (owed == 0).then_some((out, len))
}

/// `uri_decode_bytes` of **every** `N` bytes, its answer and its size: `Ok` exactly where [`decoded`] gives bytes, and as many; never `OutOfMemory`; each `%` is
/// consumed with exactly two digits, so the output is the input less two bytes for each `%` (never more than the input), and its capacity is still the reserve set
/// aside before the walk (`N`), so it was never grown. The bytes themselves are compared on an escape below: with the `%` anywhere, the walk's places are unknown
/// and reading its bytes back ran past the time of a harness. → the bytes and the decode, for the harness's covers.
fn decodes_by_the_rule_of_decode_uri_component<const N: usize>() -> ([u8; N], Result<Vec<u8>, StepError>) {
    let raw: [u8; N] = kani::any();
    let got = uri_decode_bytes(&raw);
    let want = decoded(&raw);
    assert!(got.is_ok() == want.is_some());
    assert!(!matches!(got, Err(StepError::OutOfMemory)));
    let signs = raw.iter().filter(|b| **b == b'%').count();
    if let (Ok(out), Some((_, len))) = (&got, &want) {
        assert!(out.len() == *len);
        assert!(out.len() <= N);
        assert!(out.len() + 2 * signs == N);
        assert!(out.capacity() == N);
    }
    let escaped = raw[0] == b'%';
    kani::cover!(got.is_ok() & (signs == 0), "a text with no escape");
    kani::cover!(got.is_ok() & escaped, "a text that begins with an escape");
    kani::cover!(got.is_err() & (raw[N - 1] == b'%'), "an escape cut by the end");
    kani::cover!(got.is_err() & escaped & (raw[1] == b'8') & (raw[2] == b'0'), "a continuation that no lead owes");
    kani::cover!(got.is_err() & escaped & (raw[1] == b'F') & (raw[2] == b'8'), "a lead of five leading ones");
    kani::cover!(got.is_err() & escaped & (raw[1] == b'C') & (raw[2] == b'3') & (signs == 1), "a lead and no escape after it");
    (raw, got)
}

/// A text of three bytes (an escape at most): see [`decodes_by_the_rule_of_decode_uri_component`].
#[kani::proof]
#[kani::unwind(4)]
fn a_uri_text_of_three_bytes_is_decoded_by_the_rule_of_decode_within_its_size() {
    let (_, got) = decodes_by_the_rule_of_decode_uri_component::<3>();
    kani::cover!(got.as_ref().is_ok_and(|out| out.len() == 1), "one escape");
}

/// `uri_decode_bytes` of **every** text of escapes, a `%` at the start of each three bytes and **every** two bytes after it (the digits of either case and every
/// other byte): `Ok` exactly where [`decoded`] gives bytes, and those bytes, one for each escape, made in the reserve set aside before the walk. The `%` in known
/// places, the walk's places are known and its bytes can be read back. → the bytes and the decode, for the harness's covers.
fn escapes_decode_as_decode_uri_component<const N: usize>() -> ([u8; N], Result<Vec<u8>, StepError>) {
    let mut raw: [u8; N] = kani::any();
    let mut at = 0;
    while let Some(sign) = raw.get_mut(at) {
        *sign = b'%';
        at += 3;
    }
    let got = uri_decode_bytes(&raw);
    let want = decoded(&raw);
    assert!(got.is_ok() == want.is_some());
    assert!(!matches!(got, Err(StepError::OutOfMemory)));
    if let (Ok(out), Some((bytes, len))) = (&got, &want) {
        assert!(out.len() == *len);
        assert!(out.len() == N / 3);
        assert!(out.capacity() == N);
        for (i, byte) in out.iter().enumerate() {
            assert!(bytes.get(i) == Some(byte));
        }
    }
    kani::cover!(got.as_ref().is_ok_and(|out| out.first() == Some(&b'A')), "an escape of ASCII");
    kani::cover!(got.is_err() & (raw[1] == b'G'), "a byte that is no digit");
    kani::cover!(got.is_err() & (raw[1] == b'8'), "a continuation that no lead owes");
    (raw, got)
}

/// One escape: see [`escapes_decode_as_decode_uri_component`].
#[kani::proof]
#[kani::unwind(5)]
fn one_escape_decodes_to_the_byte_of_decode_uri_component() {
    let (raw, got) = escapes_decode_as_decode_uri_component::<3>();
    kani::cover!(got.is_err() & (raw[1] == b'C') & (raw[2] == b'3'), "a lead with nothing after it");
}
