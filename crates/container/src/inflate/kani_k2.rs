//! Kani proofs of group K2 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! The guards of every stream the crate inflates (row 7 of the survey): [`grown`], the growth of the output buffer, never below what must fit
//! and never past the cap unless what must fit is more; [`ratio_exceeded`], the bomb check, exact for every number and so never wrapping, false
//! at or below the floor and never false again once true as the output grows; and [`zlib_header`], exactly RFC 1950's rule for the two bytes.
//! All inputs, no loops: each is proved for every value of its numbers.
//!
//! And the loop of [`head_of`], the body of `gzip_head` (row 73, optional), with a reader of the harness's own in place of the gzip decoder,
//! which is out of a proof's reach: at most the bytes wanted, the first ones read and in order, and a loop that ends.

use std::io::{ErrorKind, Read};

use super::{InflateError, grown, head_of, ratio_exceeded, zlib_header};

/// `grown` for **every** capacity, need and ceiling: at least what must fit and at most the larger of that and the ceiling, with no wrap
/// (Kani checks every operation); and which of the three it is: double the capacity when that holds what must fit within the ceiling, what must
/// fit when doubling does not hold it, and the ceiling when doubling would pass it and what must fit does not.
#[kani::proof]
fn a_buffer_grows_to_what_must_fit_at_least_and_past_the_cap_only_for_what_must_fit() {
    let (capacity, need, ceiling): (usize, usize, usize) = kani::any();
    let got = grown(capacity, need, ceiling);
    assert!(got >= need);
    assert!(got <= need.max(ceiling));
    if let Some(double) = capacity.checked_mul(2)
        && need <= double
        && double <= ceiling
    {
        assert!(got == double);
    }
    if capacity.saturating_mul(2) < need {
        assert!(got == need);
    }
    if (need <= ceiling) & (capacity.saturating_mul(2) > ceiling) {
        assert!(got == ceiling);
    }
    kani::cover!((got > need) & (got < ceiling), "doubled, within the cap");
    kani::cover!((got == ceiling) & (got > need), "held to the cap");
    kani::cover!((got == need) & (need > ceiling), "what must fit, past the cap");
    kani::cover!(capacity > usize::MAX / 2, "a capacity whose double does not fit");
}

/// `ratio_exceeded` for **every** output, input, floor and ratio: past the ratio exactly when the output is past the floor and past the ratio
/// times the input, as a product that cannot wrap (`u128`). So a product that does not fit in 64 bits is passed by no output, and an output at
/// or below the floor never is.
#[kani::proof]
fn the_ratio_is_passed_exactly_past_the_floor_and_past_the_ratio_times_the_input_with_no_wrap() {
    let (out, compressed, floor, ratio): (u64, u64, u64, u64) = kani::any();
    let got = ratio_exceeded(out, compressed, floor, ratio);
    assert!(got == ((out > floor) & (u128::from(out) > u128::from(ratio) * u128::from(compressed))));
    if out <= floor {
        assert!(!got);
    }
    kani::cover!(got, "past the ratio");
    kani::cover!(!got & (out > floor), "past the floor and within the ratio");
    kani::cover!(
        (out > floor) & (u128::from(ratio) * u128::from(compressed) > u128::from(u64::MAX)),
        "a product past 64 bits, which no output passes"
    );
}

/// `ratio_exceeded` is monotone in the output for **every** two outputs, input, floor and ratio: once a stream is past the ratio, more output
/// from the same input leaves it past, so the check after each chunk cannot let a bomb through by checking late.
#[kani::proof]
fn more_output_from_the_same_input_stays_past_the_ratio() {
    let (out, more, compressed, floor, ratio): (u64, u64, u64, u64, u64) = kani::any();
    kani::assume(more >= out);
    let first = ratio_exceeded(out, compressed, floor, ratio);
    let then = ratio_exceeded(more, compressed, floor, ratio);
    if first {
        assert!(then);
    }
    kani::cover!(!first & then, "passed by more output");
}

/// `zlib_header` for **every** two bytes: exactly RFC 1950's rule (2.2): the compression method, bits 0 to 3 of the first byte, is 8 (deflate),
/// and the two bytes read as one number, the first byte the more significant, are a multiple of 31. The headers the encoders write, a 32 KiB
/// window at each of the four levels, pass.
#[kani::proof]
fn a_zlib_header_is_the_deflate_method_and_a_multiple_of_31_first_byte_first() {
    let (cmf, flg): (u8, u8) = kani::any();
    let got = zlib_header(cmf, flg);
    assert!(got == ((cmf & 0x0F == 8) & (u16::from_be_bytes([cmf, flg]) % 31 == 0)));
    assert!(zlib_header(0x78, 0x01) & zlib_header(0x78, 0x5E) & zlib_header(0x78, 0x9C) & zlib_header(0x78, 0xDA));
    kani::cover!(got, "a header");
    kani::cover!((cmf & 0x0F == 8) & !got, "the deflate method, and a check that fails");
    kani::cover!((cmf & 0x0F != 8) & (u16::from_be_bytes([cmf, flg]) % 31 == 0), "a check that holds, and another method");
}

/// A reader of the harness: each read gives any count of bytes the buffer can take, the end (a count of none), a fault, or, at most
/// `interruptions` times, an interruption, as it picks. The bytes it gives are their own places in what it has given (0, 1, 2, ...), so that
/// a head that drops, repeats or moves one shows it. It counts its reads.
struct Model {
    interruptions: u8,
    given: usize,
    reads: usize,
}

impl Read for Model {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.reads += 1;
        let pick: u8 = kani::any();
        if (pick == 0) & (self.interruptions > 0) {
            self.interruptions -= 1;
            return Err(ErrorKind::Interrupted.into());
        }
        if pick == 1 {
            return Err(ErrorKind::InvalidData.into());
        }
        let n: usize = kani::any();
        kani::assume(n <= buf.len());
        for (k, byte) in buf.iter_mut().take(n).enumerate() {
            *byte = (self.given + k) as u8;
        }
        self.given += n;
        Ok(n)
    }
}

/// `head_of` for **every** run of a reader that keeps the `Read` contract and is interrupted at most once, for a count wanted of `W` bytes: the
/// head is the bytes read, in order and never more than wanted; it is refused (damaged) exactly when the first read that is not an interruption
/// is a fault; and the loop ends, after at most a read for each byte wanted, one for the interruption, and one that ends it (the unwind of a
/// loop that did not end would fail). One harness for each count: with the count symbolic (up to 4, two interruptions) CBMC ran out of the
/// slot's 20 GB alone (run 2).
fn head_law<const W: usize>() {
    let mut source = Model { interruptions: 1, given: 0, reads: 0 };
    let got = head_of(&mut source, W);
    assert!(source.reads <= W + 1 + 1);
    match &got {
        Ok(head) => {
            assert!(head.len() <= W);
            assert!(head.len() == source.given);
            for (place, &byte) in head.iter().enumerate() {
                assert!(byte == place as u8);
            }
        }
        Err(e) => {
            assert!(*e == InflateError::Damaged);
            assert!(source.given == 0);
        }
    }
    kani::cover!(matches!(&got, Ok(head) if head.len() == W), "every byte wanted");
    kani::cover!(matches!(&got, Ok(head) if head.len() < W) & (source.reads > 1), "a head that the reader's end cuts short");
    kani::cover!(matches!(&got, Ok(head) if !head.is_empty()) & (source.interruptions == 0), "a read after an interruption");
    kani::cover!(got.is_err(), "a reader that gives nothing but a fault");
}

macro_rules! head_law {
    ($($name:ident: $w:literal;)*) => {
        $(
            #[kani::proof]
            #[kani::unwind(6)]
            fn $name() {
                head_law::<$w>();
            }
        )*
    };
}

head_law! {
    a_head_is_the_first_bytes_read_never_more_than_wanted_and_its_loop_ends_for_1_byte_wanted: 1;
    a_head_is_the_first_bytes_read_never_more_than_wanted_and_its_loop_ends_for_2_bytes_wanted: 2;
    a_head_is_the_first_bytes_read_never_more_than_wanted_and_its_loop_ends_for_3_bytes_wanted: 3;
}
