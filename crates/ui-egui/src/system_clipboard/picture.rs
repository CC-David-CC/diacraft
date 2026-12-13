//! The picture formats of a copy: what a copy offers other programs beside the shapes, in each
//! system's order, each made when it is asked for, from the pictures of the copy (`ClipboardPicture`).
//!
//! Our rule. *Order*, after the shapes and the web page's copy of them: on Windows `image/svg+xml`, `CF_ENHMETAFILE` (the EMF after the SVG
//! and before the bitmaps), `PNG`, `CF_DIBV5` and `HTML Format`; on macOS PDF, SVG, PNG, TIFF and HTML; on X11 and Wayland SVG, PNG and HTML;
//! the labels' text comes last, when the copy is text alone (the item 6: a copy that holds shapes or a picture offers no plain text). *Bytes*: each format is at most 64 MiB on Windows
//! and 16 MiB on macOS, X11 and Wayland (what a Wayland or macOS paste is given), counted in the format's own bytes: a PNG or a TIFF is not held to the
//! bytes of the bitmap it is made from, which a `CF_DIBV5` holds as they are. A picture past a bound is left out and said. A bitmap past its pixels is
//! not offered at all, and the HTML then holds the labels alone. *HTML* holds the PNG as a data URI, 96 pixels to the inch, and the labels, one line each.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use diacraft_clipboard::{CustomFormat, Format, Item, MAX_OFFER_BYTES, RenderBudget};
use diacraft_engine::draw::{ClipboardPicture, PictureBudget, Raster};
use diacraft_engine::external::mark_page_picture;

use super::offer::Platform;

/// The most bytes of one picture format on macOS, X11 and Wayland: a paste there is given no more.
const NARROW_CAP: usize = 16 * 1024 * 1024;

/// The most bytes of one picture format on `platform`.
pub fn picture_cap(platform: Platform) -> usize {
    match platform {
        Platform::Windows => MAX_OFFER_BYTES,
        Platform::Mac | Platform::Unix => NARROW_CAP,
    }
}

/// The name of a picture format of a copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Pdf,
    Svg,
    /// An enhanced metafile, on Windows alone.
    Emf,
    Png,
    Dib,
    Tiff,
    Html,
}

impl Kind {
    fn format(self) -> Option<Format> {
        let named = |windows: &str, mac: &str, mime: &str| CustomFormat::new(windows, mac, mime).ok().map(Format::Custom);
        match self {
            // `CFSTR_MIME_SVG_XML`'s string is not yet observed (clipboard-interop O-7): the MIME name is what it is expected to be.
            Kind::Svg => named("image/svg+xml", "public.svg-image", "image/svg+xml"),
            Kind::Pdf => named("Portable Document Format", "com.adobe.pdf", "application/pdf"),
            Kind::Tiff => named("TIFF", "public.tiff", "image/tiff"),
            Kind::Html => named("HTML Format", "public.html", "text/html"),
            Kind::Emf => Some(Format::Emf),
            Kind::Png => Some(Format::Png),
            Kind::Dib => Some(Format::DibV5),
        }
    }

    fn bitmap(self) -> bool {
        matches!(self, Kind::Png | Kind::Dib | Kind::Tiff)
    }
}

/// The picture formats of `platform`, best first.
fn order(platform: Platform) -> &'static [Kind] {
    match platform {
        Platform::Windows => &[Kind::Svg, Kind::Emf, Kind::Png, Kind::Dib, Kind::Html],
        Platform::Mac => &[Kind::Pdf, Kind::Svg, Kind::Png, Kind::Tiff, Kind::Html],
        Platform::Unix => &[Kind::Svg, Kind::Png, Kind::Html],
    }
}

/// The budget of a picture made for a format of the clipboard.
fn budget(given: &RenderBudget, cap: usize) -> PictureBudget {
    PictureBudget { deadline: given.deadline, max_bytes: given.max_bytes.min(cap) }
}

/// Adds the picture formats of `picture` to `item`, each made when it is asked for; the notes say what is left out. With `alone` (Copy Page as Picture) the SVG
/// is marked as a picture of a page, so that DiaCraft's own paste does not make shapes of it.
pub(super) fn offer(item: &mut Item, picture: &ClipboardPicture, labels: &str, platform: Platform, alone: bool, notes: &mut Vec<String>) {
    let bitmaps = picture.check_raster();
    if let Err(why) = &bitmaps {
        notes.push(format!("The picture is not offered as a bitmap: {why}"));
    }
    let cap = picture_cap(platform);
    let bitmaps = bitmaps.is_ok();
    for kind in order(platform) {
        let Some(format) = kind.format() else { continue };
        if kind.bitmap() && !bitmaps || *kind == Kind::Html && !bitmaps && labels.is_empty() {
            continue;
        }
        let (picture, kind, labels) = (picture.clone(), *kind, labels.to_owned());
        let windows = platform == Platform::Windows;
        let made = move |given: &RenderBudget| -> Result<Vec<u8>, String> {
            let b = budget(given, cap);
            let said = |why: diacraft_engine::draw::PictureError| why.to_string();
            match kind {
                Kind::Svg => picture.svg(&b).map(|svg| if alone { mark_page_picture(&svg).unwrap_or(svg) } else { svg }).map_err(said),
                Kind::Pdf => picture.pdf(&b).map_err(said),
                // A refusal is said in the writer's own words, which the status bar puts after "The EMF picture was left out:".
                Kind::Emf => picture.emf(&b).map_err(|why| match why {
                    diacraft_engine::draw::PictureError::TooLarge(words) => words,
                    other => other.to_string(),
                }),
                Kind::Png => picture.png(&b).map(|png| png.to_vec()).map_err(said),
                Kind::Dib => dib_v5(&*picture.raster(&b).map_err(said)?, b.max_bytes),
                // The TIFF's own bytes are held to the cap, not the pixels it is made from.
                Kind::Tiff => tiff_rgba(&*picture.bitmap(&b).map_err(said)?, b.max_bytes),
                Kind::Html => {
                    // The picture when it can be made, and the document it makes fits; else the labels alone.
                    let png = if bitmaps {
                        picture.png(&b).and_then(|png| picture.bitmap(&b).map(|r| (png, r.width, r.height)))
                    } else {
                        Err(diacraft_engine::draw::PictureError::Nothing)
                    };
                    match png {
                        // A PNG within its own cap may not fit as base64: the picture is left out, and the labels travel without it.
                        Ok((png, width, height)) => match html_document(Some((&png, width, height)), &labels, windows, b.max_bytes) {
                            Err(_) if !labels.is_empty() => html_document(None, &labels, windows, b.max_bytes),
                            document => document,
                        },
                        Err(why) if labels.is_empty() => Err(why.to_string()),
                        Err(_) => html_document(None, &labels, windows, b.max_bytes),
                    }
                }
            }
        };
        if let Err(why) = item.promise(format, made) {
            notes.push(format!("A picture could not be put on the system clipboard: {why}"));
        }
    }
}

/// `text` as HTML character data, stopping at `most` bytes: the signs HTML reads escaped, the lines broken, no other control character. `None` when the
/// escaped text would be longer than `most`.
fn escaped(text: &str, most: usize) -> Option<String> {
    fn add(out: &mut String, piece: &str, most: usize) -> bool {
        if out.len().saturating_add(piece.len()) > most {
            return false;
        }
        out.push_str(piece);
        true
    }
    let mut out = String::with_capacity(text.len().min(most));
    for c in text.chars() {
        let piece = match c {
            '&' => "&amp;",
            '<' => "&lt;",
            '>' => "&gt;",
            '"' => "&quot;",
            '\'' => "&#39;",
            '\n' => "<br>",
            c if c.is_control() && c != '\t' => continue,
            c => {
                let mut buf = [0u8; 4];
                if !add(&mut out, c.encode_utf8(&mut buf), most) {
                    return None;
                }
                continue;
            }
        };
        if !add(&mut out, piece, most) {
            return None;
        }
    }
    Some(out)
}

/// The document of a copy's HTML: the picture (a PNG, its size in pixels), the labels, or both; refused with neither, and past `max_bytes` before it is built.
/// On Windows it is a CF_HTML block ([`cf_html`]); elsewhere an HTML document in UTF-8 that says so.
pub fn html_document(png: Option<(&[u8], u32, u32)>, labels: &str, windows: bool, max_bytes: usize) -> Result<Vec<u8>, String> {
    let too_large = || format!("the HTML would be past the {max_bytes} bytes the clipboard takes");
    if png.is_none() && labels.is_empty() {
        return Err("there is nothing to put in the HTML".to_owned());
    }
    // Four bytes of base64 for each three, or part of three.
    let encoded = png.map_or(0, |(bytes, ..)| bytes.len().div_ceil(3).saturating_mul(4));
    let text = if labels.is_empty() {
        String::new()
    } else {
        let Some(escaped) = escaped(labels, max_bytes.saturating_sub(encoded).saturating_sub("<p></p>".len())) else {
            return Err(too_large());
        };
        format!("<p>{escaped}</p>")
    };
    if encoded.saturating_add(text.len()) > max_bytes {
        return Err(too_large());
    }
    let mut fragment = String::with_capacity(encoded.saturating_add(text.len()).saturating_add(128));
    fragment.push_str("<div>");
    if let Some((bytes, width, height)) = png {
        fragment.push_str("<img src=\"data:image/png;base64,");
        STANDARD.encode_string(bytes, &mut fragment);
        fragment.push_str(&format!("\" width=\"{width}\" height=\"{height}\" alt=\"\">"));
    }
    fragment.push_str(&text);
    fragment.push_str("</div>");
    let document = if windows {
        cf_html(&fragment)
    } else {
        format!(
            "<html><head><meta http-equiv=\"content-type\" content=\"text/html; charset=utf-8\"></head><body>\n<!--StartFragment-->{fragment}<!--EndFragment-->\n</body></html>\n"
        )
        .into_bytes()
    };
    if document.len() > max_bytes { Err(too_large()) } else { Ok(document) }
}

/// `fragment` as Windows' `HTML Format` (CF_HTML): an ASCII header of the byte offsets of the document and of the fragment, in ten digits each, then the
/// document in UTF-8 with the fragment between its two comments (clipboard-interop).
pub fn cf_html(fragment: &str) -> Vec<u8> {
    const BEFORE: &str = "<html><body>\r\n<!--StartFragment-->";
    const AFTER: &str = "<!--EndFragment-->\r\n</body></html>";
    let header = |start: usize, end: usize, from: usize, to: usize| {
        format!("Version:0.9\r\nStartHTML:{start:010}\r\nEndHTML:{end:010}\r\nStartFragment:{from:010}\r\nEndFragment:{to:010}\r\n")
    };
    let start = header(0, 0, 0, 0).len();
    let from = start.saturating_add(BEFORE.len());
    let to = from.saturating_add(fragment.len());
    let end = to.saturating_add(AFTER.len());
    let mut out = header(start, end, from, to).into_bytes();
    out.reserve(end.saturating_sub(out.len()));
    for part in [BEFORE, fragment, AFTER] {
        out.extend_from_slice(part.as_bytes());
    }
    out
}

/// The bytes of the pixels of `raster`, or why they are not its pixels.
fn pixel_bytes(raster: &Raster) -> Result<usize, String> {
    let bytes = u64::from(raster.width)
        .checked_mul(u64::from(raster.height))
        .and_then(|pixels| pixels.checked_mul(4))
        .and_then(|bytes| usize::try_from(bytes).ok());
    match bytes {
        Some(bytes) if bytes > 0 && bytes == raster.rgba.len() => Ok(bytes),
        _ => Err("the pixels do not fill the picture".to_owned()),
    }
}

/// The size of a BITMAPV5HEADER.
const V5_HEADER: u32 = 124;
/// 96 pixels to the inch in pixels to the metre.
const PER_METRE: i32 = 3_780;

/// `raster` as Windows' `CF_DIBV5`: a BITMAPV5HEADER of 32-bit `BI_BITFIELDS` with its masks in it (blue, green, red, alpha, straight alpha) in sRGB, then
/// the rows from the bottom up. A clear pixel is clear white, so that a program that reads no alpha shows white paper. Refused past `max_bytes` before it is
/// built.
pub fn dib_v5(raster: &Raster, max_bytes: usize) -> Result<Vec<u8>, String> {
    let pixels = pixel_bytes(raster)?;
    let total = pixels.saturating_add(V5_HEADER as usize);
    if total > max_bytes {
        return Err(format!("the bitmap is {total} bytes, past the {max_bytes} the clipboard takes"));
    }
    let (width, height) = match (i32::try_from(raster.width), i32::try_from(raster.height), u32::try_from(pixels)) {
        (Ok(w), Ok(h), Ok(_)) => (w, h),
        _ => return Err("the bitmap is too large".to_owned()),
    };
    let size = u32::try_from(pixels).map_err(|_| "the bitmap is too large".to_owned())?;
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(&V5_HEADER.to_le_bytes());
    out.extend_from_slice(&width.to_le_bytes());
    out.extend_from_slice(&height.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // planes
    out.extend_from_slice(&32u16.to_le_bytes()); // bits a pixel
    out.extend_from_slice(&3u32.to_le_bytes()); // BI_BITFIELDS
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&PER_METRE.to_le_bytes());
    out.extend_from_slice(&PER_METRE.to_le_bytes());
    out.extend_from_slice(&[0; 8]); // no colour table
    for mask in [0x00FF_0000u32, 0x0000_FF00, 0x0000_00FF, 0xFF00_0000] {
        out.extend_from_slice(&mask.to_le_bytes());
    }
    out.extend_from_slice(&0x7352_4742u32.to_le_bytes()); // LCS_sRGB
    out.extend_from_slice(&[0; 36 + 12]); // the endpoints and gammas, unused for sRGB
    out.extend_from_slice(&4u32.to_le_bytes()); // LCS_GM_IMAGES
    out.extend_from_slice(&[0; 12]); // no profile, reserved
    let row = (raster.width as usize).saturating_mul(4);
    for line in raster.rgba.chunks_exact(row).rev() {
        for &[r, g, b, a] in line.as_chunks::<4>().0 {
            out.extend_from_slice(&if a == 0 { [255, 255, 255, 0] } else { [b, g, r, a] });
        }
    }
    Ok(out)
}

#[cfg(not(target_arch = "wasm32"))]
pub use mac_bitmap::tiff_rgba;

/// The browser build writes no TIFF: it has no system clipboard of its own that takes one.
#[cfg(target_arch = "wasm32")]
pub fn tiff_rgba(_raster: &Raster, _max_bytes: usize) -> Result<Vec<u8>, String> {
    Err("the browser build makes no TIFF".to_owned())
}

/// The Mac's bitmap.
#[cfg(not(target_arch = "wasm32"))]
mod mac_bitmap {
    use std::io::{self, Cursor, Seek, SeekFrom, Write};

    use diacraft_engine::draw::{PICTURE_PPI, Raster};
    use tiff::encoder::colortype::RGBA8;
    use tiff::encoder::{Compression, Rational, TiffEncoder};
    use tiff::tags::{ResolutionUnit, Tag};

    use super::pixel_bytes;

    /// A file in memory that takes at most `max` bytes.
    struct Capped {
        out: Cursor<Vec<u8>>,
        max: usize,
    }

    impl Write for Capped {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let end = usize::try_from(self.out.position()).ok().and_then(|at| at.checked_add(buf.len()));
            if end.is_none_or(|end| end > self.max) {
                return Err(io::Error::other("past the bytes the clipboard takes"));
            }
            self.out.write(buf)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl Seek for Capped {
        fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
            self.out.seek(pos)
        }
    }

    /// `raster` as a TIFF: 8-bit RGBA, alpha not premultiplied, LZW, 96 pixels to the inch. Refused past `max_bytes` as it is written.
    pub fn tiff_rgba(raster: &Raster, max_bytes: usize) -> Result<Vec<u8>, String> {
        pixel_bytes(raster)?;
        let mut file = Capped { out: Cursor::new(Vec::new()), max: max_bytes };
        let failed = |why: tiff::TiffError| format!("the TIFF could not be written within {max_bytes} bytes: {why}");
        {
            let mut encoder = TiffEncoder::new(&mut file).map_err(failed)?.with_compression(Compression::Lzw);
            let mut image = encoder.new_image::<RGBA8>(raster.width, raster.height).map_err(failed)?;
            let dpi = Rational { n: PICTURE_PPI as u32, d: 1 };
            image.resolution(ResolutionUnit::Inch, dpi);
            // The fourth sample is alpha, not premultiplied.
            image.encoder().write_tag(Tag::ExtraSamples, &[2u16][..]).map_err(failed)?;
            image.write_data(&raster.rgba).map_err(failed)?;
        }
        Ok(file.out.into_inner())
    }
}
