//! Proofs of what the recovery store reads from disk: the byte of an `active` marker and the name of a slot's folder.

use super::{Checkpoint, PREFIX, slot_name};

/// A marker's byte names a pair only when it is `0` or `1`; the pair's own byte names it again, and its other pair is never itself and leads back to it.
#[kani::proof]
fn a_marker_byte_names_a_pair_only_when_it_is_zero_or_one() {
    let byte: u8 = kani::any();
    match Checkpoint::of_byte(byte) {
        Some(pair) => {
            assert!(byte == b'0' || byte == b'1');
            assert!(pair.byte() == byte);
            assert!(pair.alternate() != pair);
            assert!(pair.alternate().alternate() == pair);
        }
        None => {
            assert!(byte != b'0' && byte != b'1');
        }
    }
    kani::cover!(Checkpoint::of_byte(byte).is_some(), "a marker that names a pair");
}

/// The longest name the harness tries: the prefix and four characters.
const N: usize = 13;

/// A name the store takes as a slot's folder is the prefix and then one or more digits and hyphens, so it holds no dot, slash, backslash or colon and
/// can name no folder outside the store's root. Every ASCII name of up to 13 characters is tried.
#[kani::proof]
#[kani::unwind(15)]
fn a_slot_name_names_no_folder_outside_the_root() {
    let bytes: [u8; N] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= N);
    for byte in bytes {
        kani::assume(byte.is_ascii());
    }
    let Ok(name) = core::str::from_utf8(&bytes[..len]) else { panic!("ASCII is UTF-8") };
    let taken = slot_name(name);
    if taken {
        assert!(len > PREFIX.len());
        for (at, byte) in bytes[..len].iter().enumerate() {
            assert!(*byte != b'.' && *byte != b'/' && *byte != b'\\' && *byte != b':');
            if at >= PREFIX.len() {
                assert!(byte.is_ascii_digit() || *byte == b'-');
            }
        }
    }
    // `&` and not `&&`: a branch on `taken` after the first cover makes the compiler copy it, once for each way, and the copy for a name refused can never be met.
    kani::cover!(taken, "a slot's name");
    kani::cover!(!taken & (len == N), "a name of full length refused");
}
