//! Kani proofs of group K7 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! What a drawing inside a picture is read through:
//! - **`chunk_bounds`**, for **every** file length, place and claimed length: `Some((data, end, next))` exactly when the header (8 bytes), the data and the CRC (4 bytes)
//!   end within the file, counted in 128-bit numbers where nothing wraps; then `data = at + 8 <= end = data + length < next = end + 4 <= len`. No addition wraps for any
//!   input. Kani's target has a 64-bit `usize`; the function adds only by `checked_add`, so the web build's 32-bit one refuses where a sum would wrap, but that build is
//!   not proved here.
//! - **The walk of a PNG's chunks** (`png_text`), on every 44 bytes after the signature, every byte free, with a cap of up to four chunks: it charges 12 bytes of the
//!   image to the read before it trusts a chunk's length, for each header it reads, and reads at most the cap's count of headers. What the walk does with a chunk of a
//!   diagram's keyword is out of this proof: `diagram_data` is stubbed to find none, so the walk goes on past every `tEXt` and `zTXt` as past any other chunk, and
//!   `std::fmt::format` (the words of a refusal) makes no text.
//! - **`reference`**, for every text of up to 8 bytes, every byte free: exactly the reference XML reads at the start of the text, written as a reader that finds the
//!   first `;` and reads what lies before it: one of the five entities, or `#` and decimal digits, or `#x` and hexadecimal digits, of a character XML holds
//!   (production 2 of XML 1.0); `None` for anything else. So the length it gives never passes the text, and its character is one XML holds.

use super::{SIGNATURE, chunk_bounds, png_text, reference};
use crate::Limits;
use crate::report::Reading;

// ------------------------------------------------------------------------------------------------------------------------------------------------------------ chunk_bounds

/// `chunk_bounds` of **every** length, place and claimed length is `Some` exactly when the chunk ends within the file, and then its three places are the header's end,
/// the data's end and the CRC's end, in that order, within the file.
#[kani::proof]
fn a_chunk_is_bounded_exactly_when_its_header_data_and_crc_end_within_the_file() {
    let len: usize = kani::any();
    let at: usize = kani::any();
    let length: u32 = kani::any();
    let got = chunk_bounds(len, at, length);
    let ends = at as u128 + 8 + u128::from(length) + 4;
    assert!(got.is_some() == (ends <= len as u128));
    if let Some((data, end, next)) = got {
        assert!(data as u128 == at as u128 + 8);
        assert!(end as u128 == data as u128 + u128::from(length));
        assert!(next as u128 == end as u128 + 4);
        assert!((at < data) & (data <= end) & (end < next) & (next <= len));
    }
    kani::cover!(got.is_none() & (at as u128 + 8 + u128::from(length) > usize::MAX as u128), "a sum past the largest usize");
    kani::cover!(got.is_some_and(|(data, end, _)| data == end), "a chunk of no data");
    kani::cover!(got.is_some_and(|(_, _, next)| next == len), "a chunk that ends the file");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------ the PNG walk

/// The bytes after the signature that the walk is given.
const AFTER: usize = 44;

/// The most chunks the harness's cap allows.
const MOST_CHUNKS: usize = 4;

/// The signature of a PNG, which the sniff has seen before the walk.
const PNG: [u8; SIGNATURE] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// No chunk holds a diagram: the stub of `diagram_data`, so that the walk goes on past every chunk.
fn no_diagram(_: &[u8]) -> Option<&[u8]> {
    None
}

/// No words: the stub of `std::fmt::format` for the refusal of work past its cap, which the harness never reaches but whose formatting is out of reach.
fn no_words(_: std::fmt::Arguments<'_>) -> String {
    String::new()
}

/// The walk of **every** 44 bytes after a PNG's signature, every byte free, with a cap of 0 to 4 chunks: it reads a header, charges its 12 bytes, and only then checks
/// the chunk's claimed length against the bytes left and its type; it reads at most the cap's count of headers; and it never finds a diagram where none is (stubbed).
/// The count of headers it should read is walked here by the steps of R44 in 128-bit numbers.
#[kani::proof]
#[kani::unwind(7)]
#[kani::stub(crate::embed::diagram_data, no_diagram)]
#[kani::stub(std::fmt::format, no_words)]
fn the_png_walk_charges_twelve_bytes_before_each_header_and_reads_at_most_its_cap_of_chunks() {
    let rest: [u8; AFTER] = kani::any();
    let mut bytes = [0u8; SIGNATURE + AFTER];
    bytes[..SIGNATURE].copy_from_slice(&PNG);
    bytes[SIGNATURE..].copy_from_slice(&rest);
    let cap: usize = kani::any();
    kani::assume(cap <= MOST_CHUNKS);
    let limits = Limits { max_png_chunks: cap, ..Limits::default() };
    let mut reading = Reading::new(&limits);
    let got = png_text(&bytes, &mut reading);
    // The steps of R44: a header of 8 bytes must be there to be read and charged; then the chunk must end within the file, the first must be `IHDR`, and an `IDAT` or
    // an `IEND` ends the walk.
    let mut headers = 0usize;
    let mut at = SIGNATURE;
    while headers < cap {
        let Some(header) = bytes.get(at..at + 8) else { break };
        headers += 1;
        let length = u128::from(u32::from_be_bytes([header[0], header[1], header[2], header[3]]));
        let kind = [header[4], header[5], header[6], header[7]];
        let next = at as u128 + 12 + length;
        if next > bytes.len() as u128 {
            break;
        }
        let first = headers == 1;
        if (first & (kind != *b"IHDR")) | (kind == *b"IDAT") | (kind == *b"IEND") {
            break;
        }
        at = next as usize;
    }
    assert!(got.is_err());
    assert!(headers <= cap);
    assert!(reading.report.work.image_bytes == 12 * headers as u64);
    kani::cover!(headers == MOST_CHUNKS, "the cap reached");
    kani::cover!((headers == 1) & (cap > 1), "a first chunk that is no IHDR, or one that does not fit");
    kani::cover!((headers == 3) & (cap == MOST_CHUNKS), "three chunks of no data and the end of the bytes");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------ reference

/// The five entities XML predefines, each with its name and the character it is.
const ENTITIES: [(&[u8], char); 5] =
    [(b"lt".as_slice(), '<'), (b"gt".as_slice(), '>'), (b"amp".as_slice(), '&'), (b"quot".as_slice(), '"'), (b"apos".as_slice(), '\'')];

/// Whether XML 1.0 holds the character of this number (production 2, `Char`).
fn xml_holds(n: u32) -> bool {
    matches!(n, 0x9 | 0xA | 0xD | 0x20..=0xD7FF | 0xE000..=0xFFFD | 0x1_0000..=0x10_FFFF)
}

/// The value of a digit in a radix of 10 or 16, either case.
fn digit(c: u8, radix: u32) -> Option<u32> {
    let value = match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        b'A'..=b'F' => c - b'A' + 10,
        _ => return None,
    };
    (u32::from(value) < radix).then_some(u32::from(value))
}

/// The reference at the start of `text`, read another way: everything between the `&` and the first `;` is the reference's body, which is one of the five entities'
/// names, or `#` and one or more decimal digits, or `#x` and one or more hexadecimal digits, of a character XML holds; the reference takes the bytes up to that `;`.
fn reference_law(text: &[u8]) -> Option<(char, usize)> {
    if text.first() != Some(&b'&') {
        return None;
    }
    let mut semicolon = None;
    for (i, c) in text.iter().enumerate().skip(1) {
        if *c == b';' {
            semicolon = Some(i);
            break;
        }
    }
    let semicolon = semicolon?;
    let body = text.get(1..semicolon)?;
    let used = semicolon + 1;
    for (name, c) in ENTITIES {
        if body.len() == name.len() && body.iter().zip(name).all(|(a, b)| a == b) {
            return Some((c, used));
        }
    }
    let (digits, radix) = match body {
        [b'#', b'x', digits @ ..] => (digits, 16),
        [b'#', digits @ ..] => (digits, 10),
        _ => return None,
    };
    if digits.is_empty() {
        return None;
    }
    let mut value = 0u32;
    for c in digits {
        value = value.checked_mul(radix)?.checked_add(digit(*c, radix)?)?;
    }
    if !xml_holds(value) {
        return None;
    }
    char::from_u32(value).map(|c| (c, used))
}

/// `reference` of **every** text of up to 8 bytes is the reference the law reads: the same character and the same length, or `None` for both; so the length never
/// passes the text, the reference ends at its `;`, and the character is one XML holds.
#[kani::proof]
#[kani::unwind(10)]
fn a_reference_is_read_exactly_to_its_semicolon_and_is_a_character_xml_holds() {
    let all: [u8; 8] = kani::any();
    let n: usize = kani::any();
    kani::assume(n <= all.len());
    let text = all.get(..n).unwrap_or_default();
    let got = reference(text);
    assert!(got == reference_law(text));
    if let Some((c, used)) = got {
        assert!((used >= 4) & (used <= n));
        assert!(text.get(used - 1) == Some(&b';'));
        assert!(xml_holds(u32::from(c)));
    }
    kani::cover!(got == Some(('&', 5)), "&amp;");
    kani::cover!(got.is_some_and(|(c, used)| (u32::from(c) == 0xFFFD) & (used == 8)), "&#xFFFD; or &#65533;");
    kani::cover!(got.is_none() & (all[0] == b'&') & (all[1] == b'#') & (n == 8), "a numeric reference refused");
}
