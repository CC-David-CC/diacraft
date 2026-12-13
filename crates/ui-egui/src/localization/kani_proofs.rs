//! Proofs of the bound on the language setting (`is_tag`): the settings file is a person's text, and the window reads the setting each frame.
//! Harnesses: `a_tag_is_letters_digits_and_four_joiners`, `a_tag_is_at_most_the_bound`.

use super::{MOST_TAG_BYTES, is_tag};

/// Whether a byte may stand in a tag, written apart from `is_tag`'s own test.
fn joiner_or_alphanumeric(b: u8) -> bool {
    b.is_ascii_digit() | b.is_ascii_uppercase() | b.is_ascii_lowercase() | (b == b'-') | (b == b'_') | (b == b'.') | (b == b'@')
}

/// `is_tag` for **any** bytes, up to eight of them: a tag exactly when there is at least one byte and every byte is an ASCII letter or digit, `-`, `_`, `.`
/// or `@`. No input panics.
#[kani::proof]
#[kani::unwind(10)]
fn a_tag_is_letters_digits_and_four_joiners() {
    let bytes: [u8; 8] = kani::any();
    let len: usize = kani::any_where(|&n: &usize| n <= 8);
    let mut every = true;
    let mut i = 0;
    while i < len {
        every &= joiner_or_alphanumeric(bytes[i]);
        i += 1;
    }
    let tag = is_tag(&bytes[..len]);
    assert!(tag == ((len > 0) & every));
    kani::cover!(tag & (len == 8), "a tag of eight bytes");
    kani::cover!(!tag & (len > 0), "bytes that are no tag");
    kani::cover!(tag & (bytes[0] == b'@'), "a tag that starts with a joiner");
}

/// `is_tag` for letters of **any** number up to one past the bound: a tag of one to [`MOST_TAG_BYTES`] bytes, and never one byte longer, so the setting the
/// window reads each frame is a short text.
#[kani::proof]
#[kani::unwind(131)]
fn a_tag_is_at_most_the_bound() {
    let letters = [b'a'; MOST_TAG_BYTES + 1];
    let len: usize = kani::any_where(|&n: &usize| n <= MOST_TAG_BYTES + 1);
    let tag = is_tag(&letters[..len]);
    assert!(tag == ((len >= 1) & (len <= MOST_TAG_BYTES)));
    kani::cover!(tag & (len == MOST_TAG_BYTES), "the longest tag");
    kani::cover!(!tag & (len == MOST_TAG_BYTES + 1), "one byte too many");
    kani::cover!(!tag & (len == 0), "no byte");
}
