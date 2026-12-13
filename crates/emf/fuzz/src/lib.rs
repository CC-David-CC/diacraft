//! The law of the fuzz target `emf_write` (CLIP.EMF): bytes become a recipe of the calls the walk of a page makes on the EMF writer, and the
//! writer is held to its contract on them.
//!
//! **The input.** The first byte picks the area (from a hundredth of an inch to past 200 inches a side) and the byte cap (the largest, or one
//! a picture soon reaches). Then each call takes a byte for its kind and a few for its arguments: paths of up to 24 elements whose numbers
//! come from a table that holds the bad ones (not a number, infinite, past the coordinates a file takes), paints solid at the alphas that
//! choose a rule or gradients with stops out of order, lines with every cap, join and dash pattern (offsets, odd, long, zero and negative
//! entries), clips that nest past the cap, pictures mirrored and turned, and text runs whose glyphs are or are not one for one.
//!
//! **The properties.** The writer never panics and never hangs. It refuses a picture whole, in words, or gives bytes that are whole records
//! of whole words, start with the header and end with `EMR_EOF`, whose header counts them, within the cap; and DiaCraft's own reader reads
//! them with no record skipped, none cut short and no cap reached. The same recipe gives the same answer twice.

use std::sync::{Arc, OnceLock};

use diacraft_color::Rgba;
use diacraft_emf::{EmfArea, EmfOptions, EmfTarget, ExportError, TextMode};
use diacraft_fonts::Face;
use diacraft_fonts::synth::SynthFont;
use diacraft_metafile::Detail;
use diacraft_render::{Gradient, GradientKind, GradientStop, Paint, Pixmap, Target, TextRun, TextSource};
use diacraft_text::PlacedGlyph;
use kurbo::{Affine, BezPath, Cap, Join, Point, Stroke};

/// The numbers of the recipe, in inches, the bad ones among them.
const NUMBERS: [f64; 16] = [0.0, 0.25, 1.0, -1.0, 0.5, 1.0e-9, 1.0e3, 1.0e7, 1.0e9, -1.0e12, f64::NAN, f64::INFINITY, 0.75, 0.1, 2.0, 0.333];
/// The areas' sides, in inches.
const SIDES: [f64; 8] = [0.01, 1.0, 2.5, 0.5, 11.0, 200.0, 201.0, 3.0];
/// The byte caps.
const CAPS: [usize; 4] = [diacraft_emf::limits::MAX_BYTES, 500, 4_096, 65_536];
/// The text of the runs, and the face's characters.
const TEXT: &str = "Ab\tç✓A𝐁";
const FACE_CHARS: &str = "Abç✓𝐁";

/// The bytes of a recipe, read one at a time; past the end each is 0.
struct Bytes<'a> {
    data: &'a [u8],
    at: usize,
}

impl Bytes<'_> {
    fn byte(&mut self) -> u8 {
        let b = self.data.get(self.at).copied().unwrap_or(0);
        self.at = self.at.saturating_add(1);
        b
    }

    fn done(&self) -> bool {
        self.at >= self.data.len()
    }

    fn num(&mut self) -> f64 {
        let b = self.byte();
        NUMBERS[usize::from(b) % NUMBERS.len()] * if b >= 128 { 1.0 } else { 0.9 }
    }

    fn point(&mut self) -> Point {
        Point::new(self.num(), self.num())
    }

    fn color(&mut self) -> Rgba {
        let b = self.byte();
        let a = [255, 0, 128, 1, 254, 255, 255, 77][usize::from(b) % 8];
        Rgba { r: b.wrapping_mul(37), g: b.wrapping_mul(91), b: b.wrapping_mul(13), a }
    }

    fn path(&mut self) -> BezPath {
        let n = usize::from(self.byte()) % 25;
        let mut p = BezPath::new();
        p.move_to(self.point());
        for _ in 0..n {
            match self.byte() % 6 {
                0 | 1 => p.line_to(self.point()),
                2 => p.quad_to(self.point(), self.point()),
                3 => p.curve_to(self.point(), self.point(), self.point()),
                4 => p.close_path(),
                _ => p.move_to(self.point()),
            }
        }
        p
    }

    fn paint(&mut self) -> Paint {
        let b = self.byte();
        if !b.is_multiple_of(4) {
            return Paint::Solid(self.color());
        }
        let stops = (0..usize::from(self.byte()) % 5).map(|_| GradientStop { offset: self.num(), color: self.color() }).collect();
        let kind = if b.is_multiple_of(8) {
            GradientKind::Linear { start: self.point(), end: self.point() }
        } else {
            GradientKind::Radial { center: self.point(), radius: self.num() }
        };
        Paint::Gradient(Gradient { kind, stops })
    }

    fn stroke(&mut self) -> Stroke {
        let b = self.byte();
        let caps = [Cap::Butt, Cap::Round, Cap::Square];
        let mut s = Stroke::new(self.num().abs() / 10.0)
            .with_start_cap(caps[usize::from(b) % 3])
            .with_end_cap(caps[usize::from(b / 3) % 3])
            .with_join([Join::Miter, Join::Round, Join::Bevel][usize::from(b / 9) % 3])
            .with_miter_limit(self.num());
        let dashes = usize::from(self.byte()) % 20;
        if dashes > 0 {
            let pattern: Vec<f64> = (0..dashes).map(|_| self.num() / 20.0).collect();
            s = s.with_dashes(if b.is_multiple_of(2) { 0.0 } else { self.num() / 10.0 }, pattern);
        }
        s
    }

    fn affine(&mut self) -> Affine {
        Affine::new([self.num() / 10.0, self.num() / 10.0, self.num() / 10.0, self.num() / 10.0, self.num(), self.num()])
    }
}

/// The face of the text runs, made once.
fn face() -> &'static Face {
    static FACE: OnceLock<Face> = OnceLock::new();
    FACE.get_or_init(|| Face::with_table_watch(SynthFont::new("Quillsans").chars(FACE_CHARS, 600).build(), |_| {}).unwrap_or_else(Face::null))
}

/// A text run of `TEXT`, its glyphs placed, swapped or wrong as the recipe says.
fn text_run(t: &mut EmfTarget, b: &mut Bytes<'_>) {
    let face = face();
    let mut byte_at: Vec<usize> = TEXT.char_indices().map(|(i, _)| i).collect();
    byte_at.push(TEXT.len());
    let how = b.byte();
    let mut glyphs: Vec<PlacedGlyph> = TEXT
        .chars()
        .enumerate()
        .map(|(i, c)| PlacedGlyph {
            gid: face.glyph_for(c),
            x: i as f64 * 0.1,
            y: if how.is_multiple_of(7) { i as f64 * 0.01 } else { 0.0 },
            advance: 0.1,
            chars: i..i + 1,
            drawn: Some(c),
        })
        .collect();
    if how.is_multiple_of(5) {
        glyphs.reverse();
    }
    if how.is_multiple_of(11)
        && let Some(g) = glyphs.get_mut(1)
    {
        g.chars = 0..3;
    }
    let size = b.num() / 4.0;
    let to_paper = b.affine();
    let color = b.color();
    let run = TextRun {
        face,
        size,
        x_scale: if how.is_multiple_of(13) { 1.5 } else { 1.0 },
        color,
        glyphs: &glyphs,
        source: TextSource { text: TEXT, byte_at: &byte_at },
        to_paper,
        embolden: 0.0,
        slant: 0.0,
    };
    let _ = t.text_run(&run); // Either answer is right; the bytes are checked at the end.
}

/// A picture of up to 4 by 4 pixels, opaque or not.
fn picture(b: &mut Bytes<'_>) -> Arc<Pixmap> {
    let (w, h) = (u16::from(b.byte() % 4) + 1, u16::from(b.byte() % 4) + 1);
    let mut p = Pixmap::new(w, h);
    let seed = b.byte();
    for (i, px) in p.data_as_u8_slice_mut().as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let a = if seed.is_multiple_of(2) { 255 } else { (i as u8).wrapping_mul(seed) };
        let c = (i as u8).wrapping_mul(29).min(a);
        px.copy_from_slice(&[c, c / 2, c / 3, a]);
    }
    Arc::new(p)
}

/// Plays the recipe on a writer: the answer of `finish`, or of the writer's making.
pub fn play(data: &[u8]) -> (Result<Vec<u8>, ExportError>, usize) {
    let mut b = Bytes { data, at: 0 };
    let head = b.byte();
    let (w, h) = (SIDES[usize::from(head) % 8], SIDES[usize::from(head / 8) % 8]);
    let cap = CAPS[usize::from(head / 64) % 4];
    let mode = b.byte();
    let text = if mode.is_multiple_of(4) { TextMode::AsOutlines } else { TextMode::AsText };
    // Bit 2 of the same byte writes the GDI records alone; the file is EMF+ Dual otherwise. Bits 3 and 4 pick its logical DPI
    // 0 among them.
    let dual = mode & 4 == 0;
    let logical_dpi = [96, 120, 144, 0][usize::from(mode >> 3) % 4];
    let area = EmfArea { left: 0.0, bottom: 0.0, right: w, top: h };
    let mut t = match EmfTarget::new(&area, &EmfOptions { paper: None, text, max_bytes: cap, dual, logical_dpi }) {
        Ok(t) => t,
        Err(e) => return (Err(e), cap),
    };
    let mut marks = Vec::new();
    for _ in 0..200 {
        if b.done() {
            break;
        }
        match b.byte() % 12 {
            0 | 1 => {
                let (p, paint, eo) = (b.path(), b.paint(), b.byte().is_multiple_of(2));
                t.fill(&p, &paint, eo);
            }
            2 | 3 => {
                let (p, s, paint) = (b.path(), b.stroke(), b.paint());
                t.stroke(&p, &s, &paint);
            }
            4 => {
                // A fill and its line on one path.
                let (p, s) = (b.path(), b.stroke());
                let c = b.color();
                t.fill(&p, &Paint::Solid(Rgba { a: 255, ..c }), false);
                t.stroke(&p, &s, &Paint::Solid(c));
            }
            5 => {
                let p = b.path();
                t.push_clip(&p);
            }
            6 => t.pop_clip(),
            7 => {
                let (p, paint, eo, m) = (b.path(), b.paint(), b.byte().is_multiple_of(2), b.affine());
                t.fill_with_paint_transform(&p, &paint, eo, m);
            }
            8 => {
                let (img, place) = (picture(&mut b), b.affine());
                t.image(&img, place);
            }
            9 => text_run(&mut t, &mut b),
            10 => marks.push(t.mark()),
            _ => {
                let to = marks.pop().unwrap_or(0);
                t.rewind(to);
            }
        }
    }
    (t.finish(), cap)
}

/// The type and size of each record, or `None` when the bytes are not whole records.
fn records(bytes: &[u8]) -> Option<Vec<(u32, usize)>> {
    let mut out = Vec::new();
    let mut at = 0usize;
    while at < bytes.len() {
        let ty = u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?);
        let size = u32::from_le_bytes(bytes.get(at + 4..at + 8)?.try_into().ok()?) as usize;
        if size < 8 || !size.is_multiple_of(4) {
            return None;
        }
        out.push((ty, size));
        at = at.checked_add(size)?;
    }
    (at == bytes.len()).then_some(out)
}

/// Plays the recipe twice and holds the writer to its contract. Panics on a breach (the fuzzer's finding).
pub fn check(data: &[u8]) {
    let (first, cap) = play(data);
    let (second, _) = play(data);
    assert_eq!(first, second, "the same recipe gives the same answer");
    let bytes = match first {
        Ok(bytes) => bytes,
        Err(ExportError::TooLarge(words)) => {
            assert!(!words.is_empty());
            return;
        }
        Err(e) => {
            assert!(diacraft_emf::is_nothing_drawn(&e), "{e:?}");
            return;
        }
    };
    assert!(bytes.len() <= cap, "{} bytes past the cap {cap}", bytes.len());
    let recs = records(&bytes).expect("whole records of whole words");
    assert_eq!(recs.first().map(|r| r.0), Some(1), "the header first");
    assert_eq!(recs.last().map(|r| r.0), Some(14), "EMR_EOF last");
    assert!(recs.len() > 2);
    let word = |at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    assert_eq!(word(48) as usize, bytes.len(), "the header's bytes");
    assert_eq!(word(52) as usize, recs.len(), "the header's records");
    // No `EMR_EXTCREATEPEN` (95) and no `EMR_SETMITERLIMIT` (58) since the owner's ruling Q47 (a): a line that needs a geometric pen is its
    // filled outline, `EMR_POLYGON16`, `EMR_POLYPOLYGON16` (91) or their 32-bit forms (3, 8).
    let allowed = [
        1, 2, 3, 4, 5, 6, 8, 9, 10, 11, 12, 14, 17, 18, 19, 21, 22, 24, 27, 33, 34, 36, 37, 38, 39, 40, 59, 60, 61, 62, 67, 70, 75, 81, 82, 84, 85,
        86, 87, 91, 114,
    ];
    assert!(recs.iter().all(|r| allowed.contains(&r.0)), "only the records the writer writes");
    let dual = plus_records(&bytes, &recs);
    let pic = diacraft_metafile::parse(&bytes).expect("the reader takes it");
    for d in [Detail::RecordSkipped, Detail::CutShort, Detail::CapReached, Detail::BitmapUndecodable, Detail::GdiFallback, Detail::EmfPlusMisplaced] {
        assert_eq!(pic.report.count(d), 0, "{d:?}: {:?}", pic.report.entries());
    }
    // A Dual file is read as its EMF+ half, never by the fallback.
    assert_eq!(pic.kind == diacraft_metafile::Kind::EmfPlus, dual, "{:?}", pic.kind);
}

/// The EMF+ records the writer writes.
const PLUS_ALLOWED: [u16; 17] =
    [0x4001, 0x4002, 0x4004, 0x4008, 0x4014, 0x4015, 0x401E, 0x401F, 0x4021, 0x4022, 0x4025, 0x4026, 0x402A, 0x4030, 0x4032, 0x4033, 0x4034];

/// Holds the comments of a file to section I: each carries EMF+ records, at most 65,536 bytes, whole records of whole words of the
/// types the writer writes; a Dual file's first comment, right after the header, is the EMF+ header alone, and its last record before
/// `EMR_EOF` is the EMF+ end. Answers whether the file is Dual.
fn plus_records(bytes: &[u8], recs: &[(u32, usize)]) -> bool {
    let u16_at = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
    let u32_at = |at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    let mut at = 0usize;
    let mut first_plus: Option<(usize, u16, usize)> = None;
    let mut last_plus: Option<(usize, u16)> = None;
    for (i, &(ty, size)) in recs.iter().enumerate() {
        if ty == 70 {
            assert!(size <= diacraft_emf::limits::MAX_COMMENT_BYTES, "a comment of {size} bytes");
            assert_eq!(u32_at(at + 8) as usize, size - 12, "the comment's data size");
            assert_eq!(u32_at(at + 12), 0x2B46_4D45, "a comment carries EMF+ records only");
            let mut p = at + 16;
            let mut n = 0usize;
            while p < at + size {
                let (t, s, d) = (u16_at(p), u32_at(p + 4) as usize, u32_at(p + 8) as usize);
                assert!(s >= 12 && s.is_multiple_of(4) && d + 12 <= s && p + s <= at + size, "a whole EMF+ record of whole words");
                assert!(PLUS_ALLOWED.contains(&t), "EMF+ record {t:#06x}");
                if first_plus.is_none() {
                    first_plus = Some((i, t, 0));
                }
                last_plus = Some((i, t));
                n += 1;
                p += s;
            }
            assert_eq!(p, at + size);
            if let Some((fi, ft, _)) = first_plus
                && fi == i
            {
                first_plus = Some((fi, ft, n));
            }
        }
        at += size;
    }
    let Some((i, t, n)) = first_plus else {
        return false;
    };
    assert_eq!((i, t, n), (1, 0x4001, 1), "the EMF+ header alone, right after the EMF header");
    assert_eq!(last_plus.map(|l| (l.0 + 2, l.1)), Some((recs.len(), 0x4002)), "the EMF+ end just before EMR_EOF");
    true
}
