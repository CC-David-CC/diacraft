//! DiaCraft EMF: a part of a page written as an Enhanced Metafile (CLIP.EMF), so that a copy of shapes pastes into
//! Windows programs as a vector picture at its true size.
//!
//! [`export_area`] draws the part of a page through the same walk the window uses (`diacraft_render`), onto a writer that implements the
//! renderer's `Target` ([`EmfTarget`]), so the picture shows what the copy's PNG, SVG and PDF show, and the list of what was left
//! out or drawn by a stand-in is theirs too ([`Exported::skipped`]).
//!
//! **EMF+ Dual** (owner ruling 2026-11-30, Q42 (c)): with [`EmfOptions::dual`] on, the default and always on the
//! clipboard, EMF+ records in comments go beside the GDI records and draw the same picture, so that a reader of EMF+ draws each line with
//! its exact caps and joins and each see-through fill blended, and a reader of plain EMF draws the GDI records below, which are the whole
//! picture. What EMF+ does not carry (text, pictures, gradients) is GDI in GetDC sections that both readers draw (`dual`, `plus`). With
//! `dual` off the file is the GDI records alone.
//!
//! **What the GDI records hold.** Plain EMF records: no gradient record, no shape records. Logical units are twips (1/1440
//! inch), but for the text records of a run above 12 pt (below), with the origin at the area's top-left corner, mapped to a reference device
//! of 96 pixels to the inch, so the frame is the area's size and the same copy makes the same bytes on every machine.
//! Fills are path brackets painted with solid brushes. A line
//! whose caps and join are all round and that has no dashes is GDI's own shape records—`EMR_POLYGON16`, `EMR_POLYLINE16`/`EMR_POLYLINE` and
//! `EMR_POLYBEZIER16`—drawn with a LOGPEN (`EMR_CREATEPEN`) (as amend them). Every other
//! line, a flat or square cap, a mitre or bevel join or a dash pattern, needs a geometric pen, which the reference diagramming program's
//! Ungroup drops: it is its filled outline, made by kurbo's stroker and the path library's union and written as one `EMR_POLYGON16` or
//! `EMR_POLYPOLYGON16` with `NULL_PEN`, a dashed line's dashes all in one (owner ruling 2026-11-30, Q47 (a)); no
//! `EMR_EXTCREATEPEN` and no `EMR_SETMITERLIMIT` is written. A see-through fill is opaque pieces, each its colour mixed over what lies under it
//! (as amends it, `scene`: some programs drop a clipped `EMR_ALPHABLEND`); a see-through or gradient line is its
//! outline filled the same way; a gradient is bands of solid colour under the path's clip; a picture is a bitmap
//! And text is text where a GDI font can say it, else outlines. A run of text above 12 pt is in units of a whole
//! number of twips between two viewport extent records, so that no font is more than 240 units high: the reference diagramming program's Ungroup
//! reads none higher. Each text record's `Bounds` is its own piece's cell in device pixels, whatever the units, since that Ungroup
//! places the text by it.
//!
//! **Caps** ([`limits`]): every one lies inside DiaCraft's own reader's, is checked before the bytes it would add are made, and
//! refuses the picture whole, with words ([`Refusal`]). A part of a picture is never given.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod dual;
mod gradient;
pub mod limits;
mod num;
mod path;
mod picture;
mod plus;
mod records;
mod scene;
mod target;
mod text;

use std::fmt;

use diacraft_color::Rgba;
use diacraft_doc::Document;
use diacraft_render::export::draw_page_within;
use diacraft_render::{Limits, Renderer};
use kurbo::Affine;

pub use crate::target::EmfTarget;
pub use diacraft_render::export::{ExportError, Exported, TextMode};

use crate::limits::{MAX_BYTES, MAX_INCHES, PIXELS_PER_INCH, TWIPS_PER_INCH};

/// What [`export_area`] is asked.
#[derive(Clone, Debug, PartialEq)]
pub struct EmfOptions {
    /// The colour of the paper, drawn first; `None` leaves the area transparent.
    pub paper: Option<Rgba>,
    pub text: TextMode,
    /// The most bytes of the file: past it the picture is refused ([`ExportError::TooLarge`]). At most [`limits::MAX_BYTES`], which is the
    /// default.
    pub max_bytes: usize,
    /// EMF+ records beside the GDI records: the file is EMF+ Dual. On by default; off, the file is the GDI records alone, byte for
    /// byte as before.
    pub dual: bool,
    /// The dots to the inch of the display the picture is made for, written in a Dual file's EMF+ header (owner ruling Q44 (b)):
    /// on Windows 96 times the window's scale, else 96, the default (0 is 96). Nothing in the file is measured in it, so the picture's size
    /// does not change with it.
    pub logical_dpi: u32,
}

impl Default for EmfOptions {
    fn default() -> EmfOptions {
        EmfOptions { paper: Some(Rgba::WHITE), text: TextMode::AsText, max_bytes: MAX_BYTES, dual: true, logical_dpi: PIXELS_PER_INCH }
    }
}

/// The part of the paper a picture covers: its corners in inches from the page's lower-left corner, and its size in whole pixels at
/// 96 to the inch, the size of the copy's PNG.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmfArea {
    pub left: f64,
    pub bottom: f64,
    pub right: f64,
    pub top: f64,
}

impl EmfArea {
    /// The width and height in whole pixels: inches times 96, less 10⁻⁶, rounded up and at least 1 (the PNG's own size). `None` when a side is
    /// not a number.
    pub fn pixels(&self) -> Option<(f64, f64)> {
        let ppi = f64::from(PIXELS_PER_INCH);
        let (w, h) = ((self.right - self.left) * ppi, (self.top - self.bottom) * ppi);
        if !(w.is_finite() && h.is_finite()) {
            return None;
        }
        Some(((w - 1.0e-6).ceil().max(1.0), (h - 1.0e-6).ceil().max(1.0)))
    }

    /// Paper inches (y up) to twips (y down) from the area's top-left corner.
    pub fn to_twips(&self) -> Affine {
        Affine::new([TWIPS_PER_INCH, 0.0, 0.0, -TWIPS_PER_INCH, -self.left * TWIPS_PER_INCH, self.top * TWIPS_PER_INCH])
    }
}

/// Why a picture was refused: a cap of it would pass. [`Refusal::words`] are the spec's.
#[derive(Clone, Debug, PartialEq)]
pub enum Refusal {
    /// The file would pass this many bytes.
    Bytes(usize),
    Records,
    Points,
    Saves,
    Clips,
    ClipPoints,
    /// More clips in force at once than a Dual file holds ([`limits::MAX_DUAL_CLIPS`]).
    DualSaves,
    /// More points of the clips in force than a Dual file holds ([`limits::MAX_DUAL_CLIP_POINTS`]).
    DualClipPoints,
    /// The reader of the file would spend more than its caps on it (`limits::READER_POINTS`, `limits::READER_WORK`).
    Reader,
    PictureSide,
    PicturePixels,
    /// The area's width and height in inches.
    Area(f64, f64),
}

impl Refusal {
    /// The words.
    pub fn words(&self) -> String {
        match self {
            Refusal::Bytes(cap) => format!("the EMF picture would pass {cap} bytes"),
            Refusal::Records => format!("the EMF picture would hold more than {} records", grouped(u64::from(limits::MAX_RECORDS))),
            Refusal::Points => format!("the EMF picture would hold more than {} points", grouped(limits::MAX_POINTS)),
            Refusal::Saves => format!("the EMF picture would nest more than {} clips", limits::MAX_SAVES),
            Refusal::Clips => format!("the EMF picture would hold more than {} clips", grouped(limits::MAX_CLIPS)),
            Refusal::ClipPoints => format!("a clip of the EMF picture would hold more than {} points", grouped(limits::MAX_CLIP_POINTS)),
            Refusal::DualSaves => format!("the EMF picture would nest more than {} clips", limits::MAX_DUAL_CLIPS),
            Refusal::DualClipPoints => format!("a clip of the EMF picture would hold more than {} points", grouped(limits::MAX_DUAL_CLIP_POINTS)),
            Refusal::Reader => format!(
                "the EMF picture would take a reader more than {} points or {} units of work",
                grouped(limits::READER_POINTS),
                grouped(limits::READER_WORK)
            ),
            Refusal::PictureSide => "a picture in the copy is too large for an EMF".to_owned(),
            Refusal::PicturePixels => "the pictures in the copy are too large for an EMF".to_owned(),
            Refusal::Area(w, h) => format!("{} by {} inches are past the {MAX_INCHES} of an EMF picture", inches(*w), inches(*h)),
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.words())
    }
}

/// `n` with a comma between each three digits, as the spec writes its caps.
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Inches with at most two decimals and no trailing zeros.
fn inches(v: f64) -> String {
    let s = format!("{v:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    s.to_owned()
}

/// The words of a picture that draws nothing, which is no EMF: see [`is_nothing_drawn`].
const NOTHING_DRAWN: &str = "nothing is drawn, so there is no EMF picture";

/// Whether `e` says the picture draws nothing (no painting record between the prologue and the end), rather than that it failed.
pub fn is_nothing_drawn(e: &ExportError) -> bool {
    matches!(e, ExportError::Encode(why) if why == NOTHING_DRAWN)
}

/// Writes the part `area` of `page` as an EMF, drawn within `limits`.
///
/// The renderer is the caller's: it holds the fonts the text is laid out in. Its paper colour and limits are put back as they were. Never
/// panics: a bug in drawing is an [`ExportError::Bug`], a cap passed an [`ExportError::TooLarge`] in the words, and nothing is
/// written.
pub fn export_area(
    renderer: &mut Renderer,
    doc: &Document,
    page: u32,
    area: &EmfArea,
    options: &EmfOptions,
    limits: Limits,
) -> Result<Exported, ExportError> {
    if doc.page(page).is_none() {
        return Err(ExportError::NoSuchPage(page));
    }
    let mut target = EmfTarget::new(area, options)?;
    let (width, height) = target.pixels();
    let skipped = draw_page_within(renderer, doc, page, options.paper, &mut target, limits)?;
    let bytes = target.finish()?;
    Ok(Exported { bytes, width, height, skipped })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn the_words_of_the_caps_are_the_spec_s() {
        assert_eq!(Refusal::Bytes(500).words(), "the EMF picture would pass 500 bytes");
        assert_eq!(Refusal::Records.words(), "the EMF picture would hold more than 1,000,000 records");
        assert_eq!(Refusal::Points.words(), "the EMF picture would hold more than 4,000,000 points");
        assert_eq!(Refusal::Saves.words(), "the EMF picture would nest more than 64 clips");
        assert_eq!(Refusal::Clips.words(), "the EMF picture would hold more than 100,000 clips");
        assert_eq!(Refusal::ClipPoints.words(), "a clip of the EMF picture would hold more than 250,000 points");
        assert_eq!(Refusal::DualSaves.words(), "the EMF picture would nest more than 31 clips");
        assert_eq!(Refusal::DualClipPoints.words(), "a clip of the EMF picture would hold more than 125,000 points");
        assert_eq!(Refusal::Reader.words(), "the EMF picture would take a reader more than 8,000,000 points or 40,000,000 units of work");
        assert_eq!(Refusal::Area(201.0, 1.0).words(), "201 by 1 inches are past the 200 of an EMF picture");
        assert_eq!(Refusal::Area(200.5, 0.25).words(), "200.5 by 0.25 inches are past the 200 of an EMF picture");
    }

    #[test]
    fn an_area_has_the_png_s_pixels() {
        let a = EmfArea { left: 0.0, bottom: 0.0, right: 2.0, top: 1.0 };
        assert_eq!(a.pixels(), Some((192.0, 96.0)));
        let b = EmfArea { left: 0.0, bottom: 0.0, right: 2.0 + 1.0e-9, top: 0.001 };
        assert_eq!(b.pixels(), Some((192.0, 1.0)));
        assert_eq!(EmfArea { left: f64::NAN, bottom: 0.0, right: 1.0, top: 1.0 }.pixels(), None);
    }
}

#[cfg(kani)]
mod kani_proofs;
