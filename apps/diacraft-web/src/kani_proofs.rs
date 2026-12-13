//! Kani proof harnesses for the web build's stencil fetches: the check of a download against the index (`stencils::verdict`).
//! Run with `cargo xtask kani` (`docs/development.md`, Proofs).
//!
//! **Not proved here:** `stencils::is_stencil_file` (`str::contains("..")`, the two-way searcher, ran past 300 s for every text of three bytes in an earlier batch); `address`
//! (`format!`); `assets::hex32`, which the harness takes by a model of the two texts it gives it; `stencils::Queue` (eight calls of `want`, `start` and `done` on
//! any of five stencils ran past 600 s, and so did one call from any queue of up to five stencils that keeps its rules). Their unit tests hold them.

use diacraft_engine::stencil::store::{Want, Why};

use crate::stencils::verdict;

/// A SHA-256 as the index writes it.
const SHA: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";

fn want(id: &'static str, bytes: u64, sha256: &'static str) -> Want {
    Want { id, title: id, name: id, bytes, sha256 }
}

/// The digest [`SHA`] stands for.
const EXPECTED: [u8; 32] = [
    0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77,
    0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff,
];

/// `assets::hex32` for the two texts the harness below gives it, by what its unit tests hold: [`SHA`] is [`EXPECTED`], and a text that is not 64 hexadecimal digits
/// is none. Any other text fails the harness, so the stub is sound where it is used. The real `hex32`, which runs `str::from_utf8` and `u8::from_str_radix` on
/// the 32 pairs of digits, ran past 300 s.
fn hex32_of_the_harness(text: &str) -> Option<[u8; 32]> {
    if text == SHA {
        Some(EXPECTED)
    } else {
        assert!(text == "not a digest");
        None
    }
}

/// `verdict` for **every** size the index says, count of bytes fetched and SHA-256 the browser gives or not: right exactly when the count is the size and the SHA-256 is
/// absent or the index's; anything else is "from another version, or damaged". An index whose SHA-256 `hex32` cannot read never takes a digest.
#[kani::proof]
#[kani::unwind(66)]
#[kani::stub(crate::assets::hex32, hex32_of_the_harness)]
fn a_fetched_stencil_is_taken_exactly_when_its_size_and_sha256_are_the_indexs() {
    let (bytes, got): (u64, usize) = (kani::any(), kani::any());
    let digest: Option<[u8; 32]> = kani::any();
    let expected = EXPECTED;
    let size_right = u64::try_from(got).is_ok_and(|got| got == bytes);
    let answer = verdict(&want("a", bytes, SHA), got, digest);
    assert!(answer.is_ok() == (size_right && digest.is_none_or(|d| d == expected)));
    if let Err(why) = answer {
        assert!(matches!(why, Why::OtherVersion));
    }
    let broken = verdict(&want("a", bytes, "not a digest"), got, digest);
    assert!(broken.is_ok() == (size_right && digest.is_none()));
    kani::cover!(size_right & digest.is_some_and(|d| d == expected), "the file of the index");
    kani::cover!(size_right & digest.is_some_and(|d| d != expected), "another file of the same size");
    kani::cover!(!size_right, "another size");
}
