//! Kani proofs of group K2 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! The end record of the central directory and the plan read through it, the offsets every later read of an archive trusts:
//! [`find_end_record`] for **every** file of 22, 26, 30 and 40 bytes and every file shorter than an end record, and [`locate`] for every file
//! of 30 bytes with an end record's signature at place 4 and for every number of one ZIP64 layout of 106 bytes. Each harness reads the bytes
//! the APPNOTE's way (4.3.14 to 4.3.16), byte by byte at fixed places, so that what it states is not the parent's cursor said again; and it
//! compares bytes one by one, since a comparison of two slices is a `memcmp`, a loop of its own.
//!
//! The harnesses of [`locate`] work out what they cover with a `matches!` before the first cover. With a `matches!` of one plan in two covers, the compiler copies the
//! first cover, once for each way through the match, and the copy on the way where the match is already known to fail can never be met: the run counted a cover that
//! no input reaches where every one written was met.
//!
//! **Not proved here:** the cap of 65,536 places the scan looks at in a file of more than 65,557 bytes (a file that long cannot be symbolic;
//! in the files here every place a record fits at is in the window, and the count is exact, which the unit tests hold at the cap); the rows
//! and the extra fields (group K1).

use std::mem::ManuallyDrop;

use super::{EndRecord, find_end_record, locate};
use crate::ContainerError;
use crate::work::Work;

/// An end record's bytes: its signature, four counts of 2 bytes, the directory's size and offset of 4 bytes each, and the comment's length.
const END: usize = 22;
/// The ZIP64 end record's locator: its signature, the disk of the ZIP64 record, the record's offset and the number of disks.
const LOCATOR: usize = 20;
/// The ZIP64 end record's fixed part, up to the offset of the directory.
const END64: usize = 56;
/// The fewest bytes a row of the directory takes.
const ROW: u128 = 46;
/// The "look elsewhere" values of the plain end record.
const LOOK16: u16 = 0xFFFF;
const LOOK32: u32 = 0xFFFF_FFFF;

/// The words of a refusal, which say nothing a harness asks: never a number written out (the format trap).
fn no_text(_: std::fmt::Arguments<'_>) -> String {
    String::new()
}

fn le16(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn le32(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

fn le64(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3], bytes[at + 4], bytes[at + 5], bytes[at + 6], bytes[at + 7]])
}

/// Whether a signature `PK` and the two bytes `kind` stand at `at`: `[5, 6]` an end record, `[6, 6]` a ZIP64 end record, `[6, 7]` its locator,
/// `[3, 4]` a local header.
fn stands(bytes: &[u8], at: usize, kind: [u8; 2]) -> bool {
    (bytes[at] == b'P') & (bytes[at + 1] == b'K') & (bytes[at + 2] == kind[0]) & (bytes[at + 3] == kind[1])
}

/// What a harness of `find_end_record` saw: the file's length, the record found (its place, and the bytes after its comment), and one place
/// of the file, any place an end record fits at, with whether its signature stands there and where a record there would end.
struct Seen {
    len: usize,
    found: Option<(usize, usize)>,
    place: usize,
    signed: bool,
    ends: usize,
}

/// `find_end_record` for **every** file of `N` bytes (at least 22, so that every place an end record fits at is in the window the scan looks at):
/// - what it finds is an end record: its signature stands there, and the record, its comment and the bytes said to follow it are the file;
/// - a record whose comment ends the file wins over one whose comment ends inside it, and of each kind the last wins,
///   stated for any place of the file, so for all of them;
/// - none is found exactly when no record there ends at or before the end of the file;
/// - the scan counts one for each place it looks at, from the last down: all `N - 21` of them, unless a record that ends the file stops it.
fn end_record_of<const N: usize>() -> Seen {
    let bytes: [u8; N] = kani::any();
    let mut work = Work::default();
    let found = find_end_record(&bytes, &mut work).map(|EndRecord { at, after }| (at, after));
    let place: usize = kani::any();
    kani::assume(place <= N - END);
    let signed = stands(&bytes, place, [5, 6]);
    let ends = place + END + usize::from(le16(&bytes, place + 20));
    match found {
        Some((at, after)) => {
            assert!(at + END <= N);
            assert!(stands(&bytes, at, [5, 6]));
            assert!(at + END + usize::from(le16(&bytes, at + 20)) + after == N);
            if signed & (ends == N) {
                assert!((after == 0) & (place <= at));
            }
            if after > 0 {
                assert!(!(signed & (ends == N)));
                if signed & (ends < N) {
                    assert!(place <= at);
                }
            }
            let looked = if after == 0 { N - 21 - at } else { N - 21 };
            assert!(work.end_scan == looked as u64);
        }
        None => {
            assert!(!(signed & (ends <= N)));
            assert!(work.end_scan == (N - 21) as u64);
        }
    }
    Seen { len: N, found, place, signed, ends }
}

/// Covers for every length: a record that ends the file, and none.
fn one_that_ends_the_file_or_none(seen: &Seen) {
    kani::cover!(matches!(seen.found, Some((_, 0))), "a record that ends the file");
    kani::cover!(seen.found.is_none(), "no record");
}

/// Covers from 26 bytes: a record that only fits, with bytes after its comment.
fn one_that_only_fits(seen: &Seen) {
    kani::cover!(matches!(seen.found, Some((_, after)) if after > 0), "a record that only fits");
}

/// Covers from 30 bytes, where two records fit one after the other: the choice between them.
fn two_records(seen: &Seen) {
    if let Some((at, after)) = seen.found {
        let other_ends_the_file = seen.signed & (seen.ends == seen.len);
        let other_only_fits = seen.signed & (seen.ends < seen.len);
        kani::cover!((after == 0) & other_only_fits & (seen.place > at), "a record that ends the file wins over a later one that only fits");
        kani::cover!((after == 0) & other_ends_the_file & (seen.place < at), "of two records that end the file, the later wins");
        kani::cover!((after > 0) & other_only_fits & (seen.place < at), "of two records that only fit, the later wins");
    }
}

macro_rules! end_record_law {
    ($($name:ident: $n:literal, unwind $unwind:literal, [$($covers:ident),*];)*) => {
        $(
            #[kani::proof]
            #[kani::unwind($unwind)]
            fn $name() {
                let seen = end_record_of::<$n>();
                $($covers(&seen);)*
            }
        )*
    };
}

// The scan's loop runs `N - 21` times; the unwind is that and a margin, and never below the 4-byte comparison of the signature.
end_record_law! {
    the_end_record_of_any_22_bytes_is_the_last_that_ends_the_file_or_else_the_last_that_fits: 22, unwind 6, [one_that_ends_the_file_or_none];
    the_end_record_of_any_26_bytes_is_the_last_that_ends_the_file_or_else_the_last_that_fits: 26, unwind 8, [one_that_ends_the_file_or_none, one_that_only_fits];
    the_end_record_of_any_30_bytes_is_the_last_that_ends_the_file_or_else_the_last_that_fits: 30, unwind 12, [one_that_ends_the_file_or_none, one_that_only_fits, two_records];
    the_end_record_of_any_40_bytes_is_the_last_that_ends_the_file_or_else_the_last_that_fits: 40, unwind 22, [one_that_ends_the_file_or_none, one_that_only_fits, two_records];
}

/// `find_end_record` for **every** file of fewer than 22 bytes: none, and no place looked at. The unwind bounds the scan's loop on the path a
/// longer file would take, which the assumption rules out but which the solver is given before it sees that.
#[kani::proof]
#[kani::unwind(2)]
fn a_file_shorter_than_an_end_record_has_none_and_costs_no_scan() {
    let bytes: [u8; 21] = kani::any();
    let len: usize = kani::any();
    kani::assume(len < END);
    let mut work = Work::default();
    assert!(find_end_record(&bytes[..len], &mut work).is_none());
    assert!(work.end_scan == 0);
}

/// Why `locate` refuses, by the harness's own reading of the bytes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Why {
    /// No end record fits, and the file does not start with a local header: not an archive at all.
    NotZip,
    /// No end record fits, in a file that starts with a local header: an archive cut short.
    NoRecord,
    /// The locator's offset puts the ZIP64 end record where its 56 bytes do not end before the locator.
    NotBeforeLocator,
    /// No ZIP64 end record stands where the locator says.
    NoZip64Record,
    /// The ZIP64 end record says it has fewer than the 44 bytes after its size field that it must have.
    ShortZip64Record,
    /// The disk numbers do not say one disk.
    NotSingleDisk,
    /// The directory does not end at or before the end record (the ZIP64 one, when it was read).
    PastTheRecord,
    /// The count's rows, at 46 bytes each at least, do not fit in the directory's size.
    CountTooLarge,
}

/// What `locate` must give, by the harness's own reading of the bytes: the plan's numbers, or why it refuses.
struct Want {
    count: u64,
    start: u64,
    end: u64,
    after: usize,
    end_record: usize,
    comment: usize,
    zip64_record: Option<usize>,
}

/// The plan of the archive whose end record is the one at `at` (with `after` bytes after its comment), read the APPNOTE's way (4.3.14 to
/// 4.3.16): the ZIP64 end record is read when a field of the plain record says "look elsewhere" and its locator stands right before the plain
/// record, and then only the fields the plain record leaves to it are taken from it, and its own disk numbers say whether there is one disk.
fn wanted(bytes: &[u8], at: usize, after: usize) -> Result<Want, Why> {
    let (disk, directory_disk, on_disk, total) = (le16(bytes, at + 4), le16(bytes, at + 6), le16(bytes, at + 8), le16(bytes, at + 10));
    let (size32, start32) = (le32(bytes, at + 12), le32(bytes, at + 16));
    let comment = usize::from(le16(bytes, at + 20));
    let look = (disk == LOOK16) | (directory_disk == LOOK16) | (on_disk == LOOK16) | (total == LOOK16) | (size32 == LOOK32) | (start32 == LOOK32);
    let (mut count, mut size, mut start) = (u64::from(total), u64::from(size32), u64::from(start32));
    let mut single = (disk == 0) & (directory_disk == 0) & (on_disk == total);
    let mut boundary = at as u64;
    let mut zip64_record = None;
    if look && at >= LOCATOR && stands(bytes, at - LOCATOR, [6, 7]) {
        let locator = at - LOCATOR;
        let record = le64(bytes, locator + 8);
        if u128::from(record) + END64 as u128 > locator as u128 {
            return Err(Why::NotBeforeLocator);
        }
        let r = record as usize;
        if !stands(bytes, r, [6, 6]) {
            return Err(Why::NoZip64Record);
        }
        if le64(bytes, r + 4) < 44 {
            return Err(Why::ShortZip64Record);
        }
        if total == LOOK16 {
            count = le64(bytes, r + 32);
        }
        if size32 == LOOK32 {
            size = le64(bytes, r + 40);
        }
        if start32 == LOOK32 {
            start = le64(bytes, r + 48);
        }
        single = (le32(bytes, r + 16) == 0) & (le32(bytes, r + 20) == 0) & (le64(bytes, r + 24) == le64(bytes, r + 32));
        boundary = record;
        zip64_record = Some(r);
    }
    if !single {
        return Err(Why::NotSingleDisk);
    }
    let end = u128::from(start) + u128::from(size);
    if end > u128::from(boundary) {
        return Err(Why::PastTheRecord);
    }
    if u128::from(count) * ROW > u128::from(size) {
        return Err(Why::CountTooLarge);
    }
    Ok(Want { count, start, end: end as u64, after, end_record: at, comment, zip64_record })
}

/// `locate` on `bytes`, held to what the harness reads in them:
/// - with no end record, `not_zip`, or `zip_corrupt` for a file that starts with a local header;
/// - else the plan of [`wanted`], number for number, or a `zip_corrupt` refusal exactly when it gives a reason (refusals only as stated);
/// - a plan's offsets are in order inside the file: `start ≤ end ≤` the ZIP64 record when it was read `≤` the plain record `< N`, the count's
///   rows fit in the directory, the plain record and its comment end inside the file, and the ZIP64 record ends before its locator.
///
/// No overflow and no panic for any of the bytes, since Kani checks both. The result is never dropped: a refusal's drop is a match over every
/// kind of error the crate has, which says nothing here.
fn locate_law(bytes: &[u8]) -> Result<Want, Why> {
    let n = bytes.len();
    let mut work = Work::default();
    let got = ManuallyDrop::new(locate(bytes, &mut work));
    let Some(EndRecord { at, after }) = find_end_record(bytes, &mut Work::default()) else {
        let why = if stands(bytes, 0, [3, 4]) { Why::NoRecord } else { Why::NotZip };
        match (&*got, why) {
            (Err(ContainerError::NotZip), Why::NotZip) | (Err(ContainerError::ZipCorrupt { .. }), Why::NoRecord) => {}
            _ => kani::assert(false, "a file with no end record is not an archive, or an archive cut short when it starts with a local header"),
        }
        return Err(why);
    };
    let want = wanted(bytes, at, after);
    match (&*got, &want) {
        (Ok(plan), Ok(want)) => {
            assert!(plan.count == want.count);
            assert!(plan.start as u64 == want.start);
            assert!(plan.end as u64 == want.end);
            assert!(plan.after == want.after);
            assert!(plan.end_record == want.end_record);
            assert!(plan.comment == want.comment);
            assert!(plan.zip64_record == want.zip64_record);
            let boundary = plan.zip64_record.unwrap_or(plan.end_record);
            assert!((plan.start <= plan.end) & (plan.end <= boundary) & (boundary <= plan.end_record) & (plan.end_record < n));
            assert!(u128::from(plan.count) * ROW <= (plan.end - plan.start) as u128);
            assert!(plan.end_record + END + plan.comment + plan.after == n);
            if let Some(record) = plan.zip64_record {
                assert!(record + END64 <= plan.end_record - LOCATOR);
            }
        }
        (Err(ContainerError::ZipCorrupt { .. }), Err(_)) => {}
        _ => kani::assert(false, "locate plans exactly when the record's fields allow it, and every refusal of a record is zip_corrupt"),
    }
    want
}

/// `locate` for **every** file of 30 bytes with an end record's signature at place 4: its 18 bytes of fields, the comment's length among them,
/// and the other 8 bytes are any. So the record found may be that one (it ends the file when its comment is 4 bytes and only fits, with bytes
/// after its comment, when the comment is shorter), one that a signature at place 8 makes (it ends the file when its comment is empty, and then
/// wins), one that a signature at place 0 makes (its disk numbers are the fixed signature's bytes, so it is refused), or none; the locator
/// cannot stand before any of them, so this is the plain record's path, with every disk number, count, size and offset. (With the signature at
/// place 8, every record found in front of it has the signature's bytes among its disk numbers, and no plan through a record that only fits is
/// there to cover.)
#[kani::proof]
#[kani::stub(std::fmt::format, no_text)]
#[kani::unwind(10)]
fn a_plain_end_record_plans_a_directory_in_order_inside_the_file_or_is_refused_as_stated() {
    let mut bytes: [u8; 30] = kani::any();
    bytes[4] = b'P';
    bytes[5] = b'K';
    bytes[6] = 5;
    bytes[7] = 6;
    let got = locate_law(&bytes);
    let some_bytes = matches!(&got, Ok(want) if want.end > want.start);
    let only_fits = matches!(&got, Ok(want) if want.after > 0);
    kani::cover!(some_bytes, "a plan with a directory of some bytes");
    kani::cover!(only_fits, "a plan through a record that only fits");
    kani::cover!(got.as_ref().err() == Some(&Why::NotZip), "not an archive");
    kani::cover!(got.as_ref().err() == Some(&Why::NoRecord), "an archive with no end record");
    kani::cover!(got.as_ref().err() == Some(&Why::NotSingleDisk), "not one disk");
    kani::cover!(got.as_ref().err() == Some(&Why::PastTheRecord), "a directory past the record");
    kani::cover!(got.as_ref().err() == Some(&Why::CountTooLarge), "a count whose rows do not fit");
}

/// `locate` for **every** number of one ZIP64 layout of 106 bytes: 8 bytes of directory, any; a ZIP64 end record (8 to 64) and its locator (64
/// to 84), their signatures in place and every other byte of them any; and a plain end record (84 to 106) with its signature in place, no
/// comment and every field any. The plain record ends the file, so the scan stops at once and the window stays concrete. The locator's offset
/// is any, so the ZIP64 record may be the one at 8, one that the directory's bytes make in front of it, or none where the locator says. The
/// unwind is the one the comparisons of four numbers need; the scan's loop goes round once, as the last place decides, which Kani proves in
/// holding the loop to the bound. (Let run over all 85 places, the scan took the proof 603 s and 9.4 GB.)
#[kani::proof]
#[kani::stub(std::fmt::format, no_text)]
#[kani::unwind(6)]
fn a_zip64_end_record_plans_a_directory_before_it_or_is_refused_as_stated() {
    let mut bytes: [u8; 106] = kani::any();
    for (at, kind) in [(8, [6, 6]), (64, [6, 7]), (84, [5, 6])] {
        bytes[at] = b'P';
        bytes[at + 1] = b'K';
        bytes[at + 2] = kind[0];
        bytes[at + 3] = kind[1];
    }
    bytes[104] = 0;
    bytes[105] = 0;
    let got = locate_law(&bytes);
    let through_the_zip64_record = matches!(&got, Ok(want) if want.zip64_record == Some(8));
    let own_count = matches!(&got, Ok(want) if want.zip64_record.is_some() & (want.count == u64::from(le16(&bytes, 94))));
    let plain_plan = matches!(&got, Ok(want) if want.zip64_record.is_none() & (want.count > 0));
    kani::cover!(through_the_zip64_record, "a plan through the ZIP64 record");
    kani::cover!(own_count, "a count the plain record gives for itself stands");
    kani::cover!(plain_plan, "a plain plan of a row");
    kani::cover!(got.as_ref().err() == Some(&Why::NotBeforeLocator), "a ZIP64 record said to be past its locator");
    kani::cover!(got.as_ref().err() == Some(&Why::NoZip64Record), "no ZIP64 record where the locator says");
    kani::cover!(got.as_ref().err() == Some(&Why::ShortZip64Record), "a ZIP64 record too short to be one");
    kani::cover!(got.as_ref().err() == Some(&Why::NotSingleDisk), "not one disk, by the ZIP64 record");
    kani::cover!(got.as_ref().err() == Some(&Why::PastTheRecord), "a directory past the ZIP64 record");
    kani::cover!(got.as_ref().err() == Some(&Why::CountTooLarge), "a count whose rows do not fit");
}
