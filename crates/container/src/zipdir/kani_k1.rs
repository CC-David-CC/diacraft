//! Kani proofs of group K1 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! What they prove, for **every** value of the bytes they are given and **every** offset and length, up to `usize::MAX` (ranks 3 to 5 of the
//! survey; rank 6 is out of reach, below):
//!
//! * **The reads** (`Fields::take`, `u16`, `u32`, `u64`): each is `Ok` exactly when its bytes are inside the slice, reads them little-endian, and
//!   moves the cursor past them; a read that fails leaves the cursor where it was and is `zip_corrupt`; no start wraps or panics.
//! * **The extra field areas** (`extra_record`, `extra_fields`, `zip64_record`, `zip64_sizes`), held to a model walk by offsets ([`records`]):
//!   each record's body is the bytes its header counts, inside the area; the first ZIP64 record and the first Unicode path record are the ones
//!   given; each record walked is counted, and the walk ends after N / 4 records at most; the ZIP64 sizes are given exactly for 16 bytes or more.
//! * **The headers a copy reads again** (`local_header`, `local_fields`, `row_fields`): what is read is the bytes at the fixed places of the
//!   header, the name, the extra field and the comment lie one after the other inside the file, and the data starts after them with no wrap;
//!   a central row is read exactly when its fields fill the length the entry gives it.
//! * **The data descriptor** (`descriptor_len`): the length given is the one of a model of the two forms, the signed form tried first, so a
//!   descriptor is kept exactly when its bytes state this checksum and these sizes in the form announced and end at or before the limit.
//!
//! Bounds: areas of 4 and 8 bytes for the walks (one harness each), 12 for the reads; a local header of 30 bytes with 8 after it for
//! `local_header` (lengths at most 4) and 4 after it for `local_fields` (lengths at most 2), a row of 46 with 4 after it (lengths at most 2),
//! signatures in place and every other byte any; a descriptor of 24 bytes at offsets that are multiples of 4 or past 12. The first bounds of
//! `local_fields`, `row_fields` and the descriptor (every offset) ran past 300 s; these are the smaller retry. The model reads numbers byte by
//! byte (`le2`, `le4`, `le8`) and compares signatures as numbers, and parts of a slice by address and length (`core::ptr::eq`), so that no
//! comparison of slices (a `memcmp` loop) is needed.
//!
//! Out of reach of `cargo xtask kani`'s 300 s for each harness, and so not here: the walks of 12 bytes (`extra_fields` and `zip64_record`,
//! proved in 288 and 290 s, too near the limit); what a header written anew keeps (`row_extra_kept`, `local_extra_kept`, through `without`,
//! a `Vec` of a length the solver does not know): one record of 5 bytes proved in 381 and 438 s, 6 and 10 bytes past 300 s, two records of 9
//! bytes out of a 20 GB slot.

use core::ptr;

use super::{
    DESCRIPTOR_SIGNATURE, EXTRA_UNICODE_PATH, EXTRA_ZIP64, Fields, LOCAL_SIGNATURE, ROW_OFFSET_FIELD, ROW_SIGNATURE, descriptor_len, extra_fields,
    extra_record, local_fields, local_header, row_fields, zip64_record, zip64_sizes,
};
use crate::ContainerError;
use crate::work::Work;

/// The bytes the reads and the single record are given.
const AREA: usize = 12;

/// The number of two bytes at `at`, the first the low one. Called only where the bytes are there.
fn le2(bytes: &[u8], at: usize) -> u16 {
    u16::from(bytes[at]) | (u16::from(bytes[at + 1]) << 8)
}

/// The number of four bytes at `at`, little-endian.
fn le4(bytes: &[u8], at: usize) -> u32 {
    u32::from(le2(bytes, at)) | (u32::from(le2(bytes, at + 2)) << 16)
}

/// The number of eight bytes at `at`, little-endian.
fn le8(bytes: &[u8], at: usize) -> u64 {
    u64::from(le4(bytes, at)) | (u64::from(le4(bytes, at + 4)) << 32)
}

/// Whether the four bytes at `at` are there and are `signature`.
fn stands(bytes: &[u8], at: usize, signature: &[u8]) -> bool {
    at.checked_add(4).is_some_and(|end| end <= bytes.len()) && le4(bytes, at) == le4(signature, 0)
}

/// Whether two parts given are the same part of the same bytes, or both none.
fn same(a: Option<&[u8]>, b: Option<&[u8]>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => ptr::eq(a, b),
        _ => false,
    }
}

/// `Fields::take` of **any** count from **any** start in 12 bytes of any value: `Ok` exactly when the bytes from the start up to the count are
/// inside the slice, and then it is that part of the slice and the cursor is past it; otherwise `zip_corrupt`, with the cursor where it was. A
/// start and a count whose sum passes `usize::MAX` are refused, not wrapped.
#[kani::proof]
fn a_take_is_ok_exactly_when_its_bytes_are_there_and_moves_the_cursor_past_them_from_any_start() {
    let bytes: [u8; AREA] = kani::any();
    let at: usize = kani::any();
    let n: usize = kani::any();
    let mut f = Fields::new(&bytes, at);
    let taken = f.take(n);
    let there = at <= AREA && n <= AREA - at;
    assert!(taken.is_ok() == there);
    match taken {
        Ok(part) => {
            assert!(ptr::eq(part, &bytes[at..at + n]) && f.at == at + n);
        }
        Err(e) => {
            assert!(matches!(e, ContainerError::ZipCorrupt { .. }) && f.at == at);
        }
    }
    kani::cover!(there & (n > 0) & (at > 0), "bytes taken from inside the slice");
    kani::cover!(!there & (at < AREA), "a count that runs past the end");
    kani::cover!(at.checked_add(n).is_none(), "a start and a count whose sum passes the largest offset");
}

/// The fixed-width reads, one harness each: `Fields::$read` from **any** start in 12 bytes of any value is `Ok` exactly when its `$width` bytes are
/// there, is the number they make little-endian (put together byte by byte here), and moves the cursor by `$width`; otherwise `zip_corrupt`, with
/// the cursor where it was. So the conversion of the bytes taken to an array never fails.
macro_rules! read_law {
    ($($name:ident: $read:ident, $width:literal, $le:ident;)*) => {
        $(
            #[kani::proof]
            fn $name() {
                let bytes: [u8; AREA] = kani::any();
                let at: usize = kani::any();
                let mut f = Fields::new(&bytes, at);
                let read = f.$read();
                let there = at <= AREA && AREA - at >= $width;
                assert!(read.is_ok() == there);
                match read {
                    Ok(value) => {
                        assert!(value == $le(&bytes, at) && f.at == at + $width);
                    }
                    Err(e) => {
                        assert!(matches!(e, ContainerError::ZipCorrupt { .. }) && f.at == at);
                    }
                }
                kani::cover!(there & (at > 0), "a number read inside the bytes, not at their start");
                kani::cover!(!there & (at < AREA), "a number that starts inside the bytes and runs past them");
            }
        )*
    };
}

read_law! {
    a_u16_is_read_little_endian_exactly_when_its_two_bytes_are_there_from_any_start: u16, 2, le2;
    a_u32_is_read_little_endian_exactly_when_its_four_bytes_are_there_from_any_start: u32, 4, le4;
    a_u64_is_read_little_endian_exactly_when_its_eight_bytes_are_there_from_any_start: u64, 8, le8;
}

/// `extra_record` of an area of **any** length up to 12 bytes of any value: `Ok` exactly when the area holds a header of four bytes and the body
/// its size counts, and then the id is the header's first number, the body is the bytes after the header up to its size, and what follows is the
/// rest of the area; otherwise `zip_corrupt` (bytes too few to be a record, or a body that runs past the area).
#[kani::proof]
fn an_extra_record_is_its_id_and_a_body_inside_the_area_or_is_cut_short() {
    let bytes: [u8; AREA] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= AREA);
    let area = &bytes[..len];
    let whole = len >= 4 && 4 + usize::from(le2(area, 2)) <= len;
    let got = extra_record(area);
    assert!(got.is_ok() == whole);
    match got {
        Ok((id, body, after)) => {
            let end = 4 + usize::from(le2(area, 2));
            assert!(id == le2(area, 0) && ptr::eq(body, &area[4..end]) && ptr::eq(after, &area[end..]));
            kani::cover!(after.is_empty() & !body.is_empty(), "a record that fills the area");
            kani::cover!(!after.is_empty(), "a record with bytes after it");
        }
        Err(e) => {
            assert!(matches!(e, ContainerError::ZipCorrupt { .. }));
        }
    }
    kani::cover!((len >= 4) & !whole, "a body that runs past the area");
    kani::cover!((len > 0) & (len < 4), "bytes too few for a header");
}

/// A record of an extra field area as the model walk finds it: where its header starts, its id, and where its body ends.
#[derive(Clone, Copy, Default)]
struct Record {
    start: usize,
    id: u16,
    end: usize,
}

/// The most records an area of [`AREA`] bytes or fewer can hold: four bytes each at least.
const MOST: usize = AREA / 4;

/// The records of `area` (at most [`AREA`] bytes) in order, and how many there are, walked by offsets: a header of four bytes (the id, then the
/// size of the body), then the body; the walk ends where fewer than four bytes are left or a body would run past the area.
fn records(area: &[u8]) -> ([Record; MOST], usize) {
    let mut found = [Record::default(); MOST];
    let (mut n, mut at) = (0, 0);
    while at + 4 <= area.len() {
        let end = at + 4 + usize::from(le2(area, at + 2));
        if end > area.len() {
            break;
        }
        found[n] = Record { start: at, id: le2(area, at), end };
        n += 1;
        at = end;
    }
    (found, n)
}

/// The body of a record the model found.
fn body(area: &[u8], record: Record) -> &[u8] {
    &area[record.start + 4..record.end]
}

/// What a walk of an area met, for the covers of each size.
struct Walked {
    /// Records walked.
    n: usize,
    /// Of them, ZIP64 records and Unicode path records.
    zip64s: usize,
    unicodes: usize,
}

/// `extra_fields` of an area of `N` bytes of any value, with **any** count of records walked before: the bodies given are those of the first ZIP64
/// record and the first Unicode path record of the model walk (each one inside the area, at the place its header says), or none when it has
/// none; every record of the walk is counted once, and there are at most N / 4 of them.
fn the_first_bodies<const N: usize>() -> Walked {
    let area: [u8; N] = kani::any();
    let before: u64 = kani::any();
    let mut work = Work { extra_records: before, ..Work::default() };
    let (zip64, unicode) = extra_fields(&area, &mut work);
    let (found, n) = records(&area);
    assert!(n <= N / 4 && work.extra_records == before.saturating_add(n as u64));
    let first = |id: u16| found[..n].iter().find(|r| r.id == id).map(|&r| body(&area, r));
    assert!(same(zip64, first(EXTRA_ZIP64)) && same(unicode, first(EXTRA_UNICODE_PATH)));
    let count = |id: u16| found[..n].iter().filter(|r| r.id == id).count();
    Walked { n, zip64s: count(EXTRA_ZIP64), unicodes: count(EXTRA_UNICODE_PATH) }
}

/// [`the_first_bodies`] of 4 bytes: one record at most, with an empty body.
#[kani::proof]
#[kani::unwind(3)]
fn a_rows_extra_field_of_four_bytes_gives_its_first_zip64_and_unicode_path_bodies_and_counts_each_record() {
    let w = the_first_bodies::<4>();
    kani::cover!(w.zip64s == 1, "a ZIP64 record");
    kani::cover!(w.unicodes == 1, "a Unicode path record");
    kani::cover!(w.n == 0, "a body that runs past the area");
}

/// [`the_first_bodies`] of 8 bytes: two records at most.
#[kani::proof]
#[kani::unwind(4)]
fn a_rows_extra_field_of_eight_bytes_gives_its_first_zip64_and_unicode_path_bodies_and_counts_each_record() {
    let w = the_first_bodies::<8>();
    kani::cover!((w.zip64s == 1) & (w.unicodes == 1), "both records");
    kani::cover!(w.zip64s == 2, "a second ZIP64 record, which does not count");
    kani::cover!((w.n == 1) & (w.zip64s == 0) & (w.unicodes == 0), "a record of another id");
}

/// `zip64_record` of an area of `N` bytes of any value, with **any** count of records walked before: the body of the first ZIP64 record of the
/// model walk, or none when it has none; the records counted are those up to that one, or all of them. Returns the records of the walk and the
/// place of the first ZIP64 record among them.
fn the_first_zip64<const N: usize>() -> (usize, Option<usize>) {
    let area: [u8; N] = kani::any();
    let before: u64 = kani::any();
    let mut work = Work { local_extra_records: before, ..Work::default() };
    let got = zip64_record(&area, &mut work);
    let (found, n) = records(&area);
    let first = found[..n].iter().position(|r| r.id == EXTRA_ZIP64);
    let walked = first.map_or(n, |i| i + 1);
    assert!(work.local_extra_records == before.saturating_add(walked as u64));
    assert!(same(got, first.map(|i| body(&area, found[i]))));
    (n, first)
}

/// [`the_first_zip64`] of 4 bytes.
#[kani::proof]
#[kani::unwind(3)]
fn the_first_zip64_record_of_four_bytes_is_found_and_the_records_walked_to_it_are_counted() {
    let (n, first) = the_first_zip64::<4>();
    kani::cover!(first == Some(0), "the ZIP64 record");
    kani::cover!((n == 1) & first.is_none(), "a record of another id");
}

/// [`the_first_zip64`] of 8 bytes.
#[kani::proof]
#[kani::unwind(4)]
fn the_first_zip64_record_of_eight_bytes_is_found_and_the_records_walked_to_it_are_counted() {
    let (n, first) = the_first_zip64::<8>();
    kani::cover!(first == Some(1), "the ZIP64 record after one of another id");
    kani::cover!((n == 2) & first.is_none(), "two records of other ids");
}

/// `zip64_sizes` of a body of **any** length up to 20 bytes of any value: two numbers exactly when the body has 16 bytes or more, the first the
/// eight bytes at its start and the second the eight after them, little-endian; `None` for a body of fewer.
#[kani::proof]
fn zip64_sizes_are_two_little_endian_numbers_exactly_when_the_body_holds_sixteen_bytes() {
    let bytes: [u8; 20] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= 20);
    let got = zip64_sizes(&bytes[..len]);
    assert!(got.is_some() == (len >= 16));
    if let Some((size, compressed)) = got {
        assert!(size == le8(&bytes, 0) && compressed == le8(&bytes, 8));
    }
    kani::cover!(len == 16, "a body of the two sizes alone");
    kani::cover!(len > 16, "a body with more after the two sizes");
    kani::cover!((len >= 8) & (len < 16), "a body of one size");
}

/// The bytes of the file `local_header` reads: a header of 30 bytes and 8 after it.
const LOCAL_BYTES: usize = 30 + 8;

/// The bytes of the file `local_fields` reads: a header of 30 bytes and 4 after it (its first bound, 8 after, ran out of time).
const FIELDS_BYTES: usize = 30 + 4;

/// A file of `N` bytes whose local header (its signature in place) is at its start; the lengths of the header's name and extra field are at most
/// `most` each, and every other byte is any.
fn a_file_with_a_local_header<const N: usize>(most: u16) -> [u8; N] {
    let mut bytes: [u8; N] = kani::any();
    bytes[..4].copy_from_slice(LOCAL_SIGNATURE);
    kani::assume(le2(&bytes, 26) <= most && le2(&bytes, 28) <= most);
    bytes
}

/// `local_header` at **any** offset of a file with a local header at its start: `Ok` exactly when the header's 30 bytes are inside the file and
/// start with the signature, and then the data starts at the offset plus 30 plus the lengths of its name and extra field (written at 26 and 28),
/// with no wrap, and the extra field's length is the one written; otherwise `zip_corrupt`. An offset up to `usize::MAX` is refused, never wrapped.
/// The header is counted, refused or not.
#[kani::proof]
#[kani::unwind(6)]
fn a_local_header_at_any_offset_says_its_data_starts_after_its_thirty_bytes_its_name_and_its_extra_field() {
    let bytes = a_file_with_a_local_header::<LOCAL_BYTES>(4);
    let at: usize = kani::any();
    let before: u64 = kani::any();
    let mut work = Work { local_headers: before, ..Work::default() };
    let got = local_header(&bytes, at, &mut work);
    assert!(work.local_headers == before.saturating_add(1));
    let read = at <= LOCAL_BYTES - 30 && stands(&bytes, at, LOCAL_SIGNATURE);
    assert!(got.is_ok() == read);
    match got {
        Ok(header) => {
            let (name, extra) = (usize::from(le2(&bytes, at + 26)), usize::from(le2(&bytes, at + 28)));
            assert!(header.data == at + 30 + name + extra && header.extra_len == extra);
            kani::cover!((at == 0) & (name > 0) & (extra > 0), "the header at the start, with a name and an extra field");
            kani::cover!(at > 0, "a header found further on");
        }
        Err(e) => {
            assert!(matches!(e, ContainerError::ZipCorrupt { .. }));
        }
    }
    kani::cover!((at <= LOCAL_BYTES - 30) & !read, "no signature at the offset");
    kani::cover!(at.checked_add(30).is_none(), "an offset near the largest one");
}

/// `local_fields` at **any** offset of a file of [`FIELDS_BYTES`] with a local header at its start, its name and extra field at most 2 bytes each:
/// `Ok` exactly when the header's 30 bytes are inside the file and start with the signature, and its name and extra field end inside the file.
/// Then the flags, method, checksum and sizes are the numbers at their places in the header, the name is the bytes after the 30 and the extra
/// field the bytes after the name, one after the other, and the data starts after them, with no wrap.
#[kani::proof]
#[kani::unwind(6)]
fn a_local_headers_fields_are_its_bytes_and_its_name_and_extra_field_lie_one_after_the_other_inside_the_file() {
    let bytes = a_file_with_a_local_header::<FIELDS_BYTES>(2);
    let at: usize = kani::any();
    let got = local_fields(&bytes, at);
    let head = at <= FIELDS_BYTES - 30 && stands(&bytes, at, LOCAL_SIGNATURE);
    let lengths = |at: usize| (usize::from(le2(&bytes, at + 26)), usize::from(le2(&bytes, at + 28)));
    let ok = head && {
        let (name, extra) = lengths(at);
        at + 30 + name + extra <= FIELDS_BYTES
    };
    assert!(got.is_ok() == ok);
    match got {
        Ok(l) => {
            let (name, extra) = lengths(at);
            let (name_at, extra_at, data) = (at + 30, at + 30 + name, at + 30 + name + extra);
            assert!(ptr::eq(l.name, &bytes[name_at..extra_at]) && ptr::eq(l.extra, &bytes[extra_at..data]) && l.data == data);
            assert!(l.flags == le2(&bytes, at + 6) && l.method == le2(&bytes, at + 8));
            assert!(l.crc == le4(&bytes, at + 14) && l.compressed == le4(&bytes, at + 18) && l.size == le4(&bytes, at + 22));
            kani::cover!((at == 0) & (data == FIELDS_BYTES), "a name and an extra field that end the file");
            kani::cover!(at > 0, "a header found further on");
        }
        Err(e) => {
            assert!(matches!(e, ContainerError::ZipCorrupt { .. }));
        }
    }
    kani::cover!(head & !ok, "a name or an extra field that runs past the file");
    kani::cover!(at.checked_add(30).is_none(), "an offset near the largest one");
}

/// The bytes of a file whose central row (46 bytes, its signature in place) is at its start, with 4 bytes after it; the lengths of the row's
/// name, extra field and comment are at most 2 each, and every other byte is any (its first bound, 8 bytes after and lengths of 4, ran out of
/// time).
const ROW_BYTES: usize = 46 + 4;

/// `row_fields` at **any** offset and of **any** length in a file with a central row at its start: `Ok` exactly when the bytes from the offset up to
/// the length are inside the file, are 46 or more, start with the signature, and the lengths of the name, extra field and comment (written at 28,
/// 30 and 32) fill the length exactly. Then the row is those bytes; the name, extra field and comment lie one after the other after the 46, the
/// comment ending the row; the flags, method, checksum, sizes, disk and the offset of the local header are the numbers at their places, the last at
/// `ROW_OFFSET_FIELD`, the one a copy writes anew. Otherwise `zip_corrupt`: an offset and a length whose sum passes `usize::MAX` are refused.
#[kani::proof]
#[kani::unwind(6)]
fn a_central_row_is_read_again_exactly_when_its_name_extra_field_and_comment_fill_its_length_one_after_the_other() {
    let mut bytes: [u8; ROW_BYTES] = kani::any();
    bytes[..4].copy_from_slice(ROW_SIGNATURE);
    kani::assume(le2(&bytes, 28) <= 2 && le2(&bytes, 30) <= 2 && le2(&bytes, 32) <= 2);
    let at: usize = kani::any();
    let len: usize = kani::any();
    let got = row_fields(&bytes, at, len);
    let lengths = |at: usize| (usize::from(le2(&bytes, at + 28)), usize::from(le2(&bytes, at + 30)), usize::from(le2(&bytes, at + 32)));
    let fixed = at <= ROW_BYTES && len <= ROW_BYTES - at && len >= 46 && stands(&bytes, at, ROW_SIGNATURE);
    let ok = fixed && {
        let (name, extra, comment) = lengths(at);
        46 + name + extra + comment == len
    };
    assert!(got.is_ok() == ok);
    match got {
        Ok(r) => {
            let (name, extra, _) = lengths(at);
            let (name_at, extra_at, comment_at, end) = (at + 46, at + 46 + name, at + 46 + name + extra, at + len);
            assert!(ptr::eq(r.bytes, &bytes[at..end]) && ptr::eq(r.name, &bytes[name_at..extra_at]));
            assert!(ptr::eq(r.extra, &bytes[extra_at..comment_at]) && ptr::eq(r.comment, &bytes[comment_at..end]));
            assert!(r.flags == le2(&bytes, at + 8) && r.method == le2(&bytes, at + 10) && r.crc == le4(&bytes, at + 16));
            assert!(r.compressed32 == le4(&bytes, at + 20) && r.size32 == le4(&bytes, at + 24) && r.disk == le2(&bytes, at + 34));
            assert!(r.local32 == le4(&bytes, at + 42) && r.local32 == le4(r.bytes, ROW_OFFSET_FIELD));
            kani::cover!(
                (at == 0) & !r.name.is_empty() & !r.extra.is_empty() & !r.comment.is_empty(),
                "a row with a name, an extra field and a comment"
            );
            kani::cover!(at > 0, "a row found further on");
        }
        Err(e) => {
            assert!(matches!(e, ContainerError::ZipCorrupt { .. }));
        }
    }
    kani::cover!(fixed & !ok, "fields that do not fill the length the entry gives");
    kani::cover!(at.checked_add(len).is_none(), "an offset and a length whose sum passes the largest offset");
}

/// The model of one form of a data descriptor at `at`, whatever the limit: its length (12 or 20 bytes, and 4 more for the signed form; 8-byte
/// sizes when `wide`), when it is inside the bytes, starts with the signature in the signed form, and states `crc` and `sizes` (the compressed
/// size first) little-endian.
fn stated(bytes: &[u8], at: usize, crc: u32, sizes: (u64, u64), wide: bool, signed: bool) -> Option<usize> {
    let lead = if signed { 4 } else { 0 };
    let n = lead + if wide { 20 } else { 12 };
    at.checked_add(n).filter(|&end| end <= bytes.len())?;
    let p = at + lead;
    let written = if wide { (le8(bytes, p + 4), le8(bytes, p + 12)) } else { (u64::from(le4(bytes, p + 4)), u64::from(le4(bytes, p + 8))) };
    let signature = !signed || le4(bytes, at) == DESCRIPTOR_SIGNATURE;
    (signature && le4(bytes, p) == crc && written == sizes).then_some(n)
}

/// `descriptor_len` in 24 bytes of any value, at **any** offset a multiple of 4 or past 12 (where no descriptor fits, up to `usize::MAX`), with
/// **any** limit, checksum, sizes and form: the signed form of the model when it matches and ends at or before the limit, else the form without
/// the signature, else `None`. So a length given is 12 or 16 for 4-byte sizes and 20 or 24 for 8-byte ones, the descriptor ends inside the bytes
/// and at or before the limit, and no offset or limit wraps. (Its first bound, every offset, ran out of time.)
#[kani::proof]
#[kani::unwind(4)]
fn a_data_descriptor_is_kept_exactly_when_it_states_this_checksum_and_these_sizes_in_the_form_announced_the_signed_form_first() {
    let bytes: [u8; 24] = kani::any();
    let at: usize = kani::any();
    kani::assume(at % 4 == 0 || at > 24 - 12);
    let limit: usize = kani::any();
    let crc: u32 = kani::any();
    let compressed: u64 = kani::any();
    let size: u64 = kani::any();
    let wide: bool = kani::any();
    let got = descriptor_len(&bytes, at, limit, crc, compressed, size, wide);
    let signed = stated(&bytes, at, crc, (compressed, size), wide, true);
    let plain = stated(&bytes, at, crc, (compressed, size), wide, false);
    let within = |n: Option<usize>| n.filter(|&n| at + n <= limit);
    assert!(got == within(signed).or(within(plain)));
    if let Some(n) = got {
        assert!(if wide { n == 20 || n == 24 } else { n == 12 || n == 16 });
        assert!(at + n <= limit && at + n <= bytes.len());
    }
    kani::cover!(got == Some(16), "a signed descriptor of 4-byte sizes");
    kani::cover!(got == Some(24), "a signed descriptor of 8-byte sizes");
    kani::cover!(got == Some(12), "a descriptor of 4-byte sizes with no signature");
    kani::cover!(got == Some(20), "a descriptor of 8-byte sizes with no signature");
    kani::cover!(
        plain.is_some() & (got == plain) & stands(&bytes, at, &DESCRIPTOR_SIGNATURE.to_le_bytes()),
        "a checksum that reads as the signature"
    );
    kani::cover!(got.is_none() & plain.is_some(), "a descriptor that states this checksum and these sizes and ends past the limit");
}
