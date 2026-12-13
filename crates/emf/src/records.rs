//! The bytes of the file: records laid end to end, each a whole number of 4-byte words, little-endian, held to the byte, record and
//! point caps as they are written.
//!
//! **An EMF+ Dual file** is held to a second count beside them: the points a player of EMF+ reads (its path objects, and the GDI
//! records of GetDC sections), and what DiaCraft's own reader spends when it plays that half (its EMF+ records, every EMF record's words, and
//! the GDI records of the sections).

use crate::Refusal;
use crate::limits::{MAX_POINTS, MAX_RECORDS, READER_POINTS, READER_RECORDS, READER_WORK};
use crate::num::padded;

/// Record types (MS-EMF §2.1.1), the ones the writer writes and no others.
pub(crate) mod ty {
    pub const HEADER: u32 = 1;
    pub const POLYBEZIER: u32 = 2;
    pub const POLYGON: u32 = 3;
    pub const POLYLINE: u32 = 4;
    pub const POLYBEZIERTO: u32 = 5;
    pub const POLYLINETO: u32 = 6;
    pub const POLYPOLYGON: u32 = 8;
    pub const SETWINDOWEXTEX: u32 = 9;
    pub const SETWINDOWORGEX: u32 = 10;
    pub const SETVIEWPORTEXTEX: u32 = 11;
    pub const SETVIEWPORTORGEX: u32 = 12;
    pub const EOF: u32 = 14;
    pub const SETMAPMODE: u32 = 17;
    pub const SETBKMODE: u32 = 18;
    pub const SETPOLYFILLMODE: u32 = 19;
    pub const SETSTRETCHBLTMODE: u32 = 21;
    pub const SETTEXTALIGN: u32 = 22;
    pub const SETTEXTCOLOR: u32 = 24;
    pub const MOVETOEX: u32 = 27;
    pub const SAVEDC: u32 = 33;
    pub const RESTOREDC: u32 = 34;
    pub const MODIFYWORLDTRANSFORM: u32 = 36;
    pub const SELECTOBJECT: u32 = 37;
    pub const CREATEPEN: u32 = 38;
    pub const CREATEBRUSHINDIRECT: u32 = 39;
    pub const DELETEOBJECT: u32 = 40;
    pub const BEGINPATH: u32 = 59;
    pub const ENDPATH: u32 = 60;
    pub const CLOSEFIGURE: u32 = 61;
    pub const FILLPATH: u32 = 62;
    pub const SELECTCLIPPATH: u32 = 67;
    pub const COMMENT: u32 = 70;
    pub const EXTSELECTCLIPRGN: u32 = 75;
    pub const STRETCHDIBITS: u32 = 81;
    pub const EXTCREATEFONTINDIRECTW: u32 = 82;
    pub const EXTTEXTOUTW: u32 = 84;
    pub const POLYBEZIER16: u32 = 85;
    pub const POLYGON16: u32 = 86;
    pub const POLYLINE16: u32 = 87;
    pub const POLYPOLYGON16: u32 = 91;
    pub const ALPHABLEND: u32 = 114;
}

/// The bytes written so far, and what they may still grow to.
pub(crate) struct Out {
    bytes: Vec<u8>,
    records: u32,
    points: u64,
    /// What the reader will spend on what is written so far (`READER_POINTS`, `READER_WORK`).
    reader_points: u64,
    reader_work: u64,
    /// The EMF+ half of a Dual file: whether the file is Dual, whether a GetDC section is open, the points a player of EMF+ reads, and what the
    /// reader spends on that half (its points, its work, and its records, EMF and EMF+ together).
    dual: bool,
    pub(crate) section: bool,
    plus_points: u64,
    plus_reader_points: u64,
    plus_reader_work: u64,
    reader_records: u64,
    cap: usize,
    /// The first cap passed: from then on nothing more is written, and the file is refused.
    pub(crate) refused: Option<Refusal>,
}

/// A record being written: its fields go in with the methods, and [`Out::end`] pads it to its size.
pub(crate) struct Rec<'a> {
    bytes: &'a mut Vec<u8>,
    end: usize,
}

impl Rec<'_> {
    pub(crate) fn u32(&mut self, v: u32) -> &mut Self {
        self.bytes.extend_from_slice(&v.to_le_bytes());
        self
    }

    pub(crate) fn i32(&mut self, v: i32) -> &mut Self {
        self.bytes.extend_from_slice(&v.to_le_bytes());
        self
    }

    pub(crate) fn u16(&mut self, v: u16) -> &mut Self {
        self.bytes.extend_from_slice(&v.to_le_bytes());
        self
    }

    pub(crate) fn f32(&mut self, v: f32) -> &mut Self {
        self.bytes.extend_from_slice(&v.to_le_bytes());
        self
    }

    pub(crate) fn bytes(&mut self, v: &[u8]) -> &mut Self {
        self.bytes.extend_from_slice(v);
        self
    }

    pub(crate) fn zeros(&mut self, n: usize) -> &mut Self {
        self.bytes.resize(self.bytes.len().saturating_add(n), 0);
        self
    }
}

impl Drop for Rec<'_> {
    /// The record ends exactly at its size: short fields are padded with zeros, and nothing past the size is kept.
    fn drop(&mut self) {
        self.bytes.resize(self.end, 0);
    }
}

impl Out {
    pub(crate) fn new(cap: usize) -> Out {
        Out {
            bytes: Vec::new(),
            records: 0,
            points: 0,
            reader_points: 0,
            reader_work: 0,
            dual: false,
            section: false,
            plus_points: 0,
            plus_reader_points: 0,
            plus_reader_work: 0,
            reader_records: 0,
            cap,
            refused: None,
        }
    }

    /// The bytes of an EMF+ Dual file: held to the second count as well.
    pub(crate) fn new_dual(cap: usize) -> Out {
        Out { dual: true, ..Out::new(cap) }
    }

    pub(crate) fn len(&self) -> usize {
        self.bytes.len()
    }

    pub(crate) fn records(&self) -> u32 {
        self.records
    }

    pub(crate) fn ok(&self) -> bool {
        self.refused.is_none()
    }

    /// Notes the first cap passed.
    pub(crate) fn refuse(&mut self, why: Refusal) {
        self.refused.get_or_insert(why);
    }

    /// Charges `n` points, or refuses the file if they pass [`MAX_POINTS`]. In a GetDC section they count toward the EMF+ half too.
    pub(crate) fn charge_points(&mut self, n: u64) -> bool {
        if !self.ok() {
            return false;
        }
        match self.points.checked_add(n) {
            Some(total) if total <= MAX_POINTS => self.points = total,
            _ => {
                self.refuse(Refusal::Points);
                return false;
            }
        }
        if self.dual && self.section { self.charge_plus_points(n) } else { true }
    }

    /// Charges `n` points of an EMF+ path object (or of a GDI record in a GetDC section) to the second count, or refuses the
    /// file past [`MAX_POINTS`], in the words of the points cap.
    pub(crate) fn charge_plus_points(&mut self, n: u64) -> bool {
        if !self.ok() {
            return false;
        }
        match self.plus_points.checked_add(n) {
            Some(total) if total <= MAX_POINTS => {
                self.plus_points = total;
                true
            }
            _ => {
                self.refuse(Refusal::Points);
                false
            }
        }
    }

    /// Charges what the reader spends on the EMF+ half, `points` and `work`, or refuses the file past the reader's caps.
    pub(crate) fn charge_plus_reader(&mut self, points: u64, work: u64) -> bool {
        if !self.ok() {
            return false;
        }
        match (self.plus_reader_points.checked_add(points), self.plus_reader_work.checked_add(work)) {
            (Some(p), Some(w)) if p <= READER_POINTS && w <= READER_WORK => {
                (self.plus_reader_points, self.plus_reader_work) = (p, w);
                true
            }
            _ => {
                self.refuse(Refusal::Reader);
                false
            }
        }
    }

    /// Charges one EMF+ record of `size` bytes: the reader counts it among its records and works through its words.
    pub(crate) fn charge_plus_record(&mut self, size: usize) -> bool {
        if !self.ok() {
            return false;
        }
        match self.reader_records.checked_add(1) {
            Some(n) if n <= READER_RECORDS => self.reader_records = n,
            _ => {
                self.refuse(Refusal::Reader);
                return false;
            }
        }
        self.charge_plus_reader(0, (size / 4) as u64 + 1)
    }

    /// Charges what the reader will spend, `points` and `work`, or refuses the file if it passes the reader's caps. In a GetDC section a
    /// reader of the EMF+ half spends them too.
    pub(crate) fn charge_reader(&mut self, points: u64, work: u64) -> bool {
        if !self.ok() {
            return false;
        }
        match (self.reader_points.checked_add(points), self.reader_work.checked_add(work)) {
            (Some(p), Some(w)) if p <= READER_POINTS && w <= READER_WORK => (self.reader_points, self.reader_work) = (p, w),
            _ => {
                self.refuse(Refusal::Reader);
                return false;
            }
        }
        if self.dual && self.section { self.charge_plus_reader(points, work) } else { true }
    }

    /// The points still to be charged.
    pub(crate) fn points_left(&self) -> u64 {
        MAX_POINTS.saturating_sub(self.points)
    }

    /// The points still to be charged to the EMF+ half's count.
    pub(crate) fn plus_points_left(&self) -> u64 {
        MAX_POINTS.saturating_sub(self.plus_points)
    }

    /// Starts a record of type `ty` whose fields take `fields` bytes after its type and size, or `None` (and the file refused) when it would
    /// pass a cap. The record is padded to whole words.
    pub(crate) fn rec(&mut self, ty: u32, fields: usize) -> Option<Rec<'_>> {
        if !self.ok() {
            return None;
        }
        let Some(size) = fields.checked_add(8).and_then(padded) else {
            self.refuse(Refusal::Bytes(self.cap));
            return None;
        };
        if self.records >= MAX_RECORDS {
            self.refuse(Refusal::Records);
            return None;
        }
        // The reader works through every word of every record, whichever half it plays.
        if !self.charge_reader(0, (size / 4) as u64 + 1) {
            return None;
        }
        if self.dual {
            let words = (size / 4) as u64 + 1;
            if !self.section && !self.charge_plus_reader(0, words) {
                return None;
            }
            match self.reader_records.checked_add(1) {
                Some(n) if n <= READER_RECORDS => self.reader_records = n,
                _ => {
                    self.refuse(Refusal::Reader);
                    return None;
                }
            }
        }
        let Some(end) = self.bytes.len().checked_add(size).filter(|end| *end <= self.cap) else {
            self.refuse(Refusal::Bytes(self.cap));
            return None;
        };
        // Grow by doubling, but never past the cap: the writer's memory stays below it.
        if end > self.bytes.capacity() {
            let want = end.max(self.bytes.capacity().saturating_mul(2)).min(self.cap).max(end);
            self.bytes.reserve_exact(want.saturating_sub(self.bytes.len()));
        }
        self.records += 1;
        self.bytes.extend_from_slice(&ty.to_le_bytes());
        // `padded` keeps the size within a `u32`.
        self.bytes.extend_from_slice(&u32::try_from(size).unwrap_or(u32::MAX).to_le_bytes());
        Some(Rec { bytes: &mut self.bytes, end })
    }

    /// A record of plain 32-bit fields.
    pub(crate) fn simple(&mut self, ty: u32, fields: &[u32]) {
        if let Some(mut r) = self.rec(ty, fields.len().saturating_mul(4)) {
            for f in fields {
                r.u32(*f);
            }
        }
    }

    /// Overwrites the `u32` at `at` (a header field), if it is there.
    pub(crate) fn patch(&mut self, at: usize, v: u32) {
        if let Some(slot) = at.checked_add(4).and_then(|end| self.bytes.get_mut(at..end)) {
            slot.copy_from_slice(&v.to_le_bytes());
        }
    }

    pub(crate) fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn a_record_is_padded_to_words_and_held_to_the_byte_cap() {
        let mut out = Out::new(40);
        out.rec(99, 5).unwrap().bytes(&[1, 2, 3, 4, 5]);
        assert_eq!(out.len(), 16);
        assert_eq!(&out.bytes[4..8], &16u32.to_le_bytes());
        assert_eq!(&out.bytes[8..16], &[1, 2, 3, 4, 5, 0, 0, 0]);
        out.simple(7, &[1, 2, 3, 4]);
        assert_eq!(out.len(), 40);
        out.simple(8, &[]);
        assert_eq!(out.refused, Some(Refusal::Bytes(40)));
        assert_eq!(out.len(), 40, "nothing past the cap is written");
        assert_eq!(out.records(), 2);
    }

    #[test]
    fn a_short_record_is_padded_and_a_long_one_cut_to_its_size() {
        let mut out = Out::new(1_000);
        out.rec(1, 8).unwrap().u32(5);
        out.rec(2, 4).unwrap().u32(6).u32(7);
        assert_eq!(out.bytes, [1, 0, 0, 0, 16, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 12, 0, 0, 0, 6, 0, 0, 0]);
    }

    #[test]
    fn points_are_charged_to_their_cap() {
        let mut out = Out::new(1_000);
        assert!(out.charge_points(MAX_POINTS));
        assert!(!out.charge_points(1));
        assert_eq!(out.refused, Some(Refusal::Points));
    }
}

#[cfg(kani)]
mod kani_k10;
