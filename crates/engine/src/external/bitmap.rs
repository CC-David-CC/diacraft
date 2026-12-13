//! Pasted pictures (ours). PNG, JPEG, BMP, EMF and WMF are kept as they are, judged by their bytes as Insert, Pictures judges them
//! (a size past the most is refused from the header, before anything is decoded). A metafile is also read whole by the
//! metafile reader, so that a broken one is refused here and not shown as a placeholder. A device-independent bitmap and a TIFF are decoded to straight RGBA
//! and kept as a PNG, so that they are drawn as pictures; a TIFF of a form this does not decode is kept as it is (it is drawn as a placeholder). A device-independent bitmap's
//! alpha is its alpha mask's; one whose alpha is nothing anywhere is opaque (many programs leave that byte clear). A BMP file is no such bitmap:
//! its fourth byte is alpha, and a paste of one whose every pixel is see-through says that it has no visible pixels.

use std::io::Cursor;
use std::sync::Arc;

use tiff::decoder::{Decoder, DecodingResult, Limits};
use tiff::tags::Tag;

use super::{Content, Kind, Picture, Read, content};
use crate::draw::pictures::{self, Format, MAX_PICTURE_BYTES, MAX_PICTURE_PIXELS};

/// A picture kept as its bytes are.
pub(super) fn as_is(kind: Kind, bytes: &[u8]) -> Result<Read, String> {
    let info = pictures::inspect(bytes).map_err(|problem| format!("the {} cannot be pasted: {}", kind.word(), problem.message))?;
    if matches!(info.format, Format::Emf | Format::Wmf) {
        let whole = (info.format != Format::Emf || emf_is_whole(bytes))
            && diacraft_metafile::parse(bytes).is_ok_and(|picture| picture.report.count(diacraft_metafile::Detail::CutShort) == 0);
        if !whole {
            return Err(format!("the {} is broken", kind.word()));
        }
    }
    let no_visible = info.format == Format::Bmp && pictures::has_no_visible_pixels(bytes);
    let Read::Content(mut external) = content(Content::Picture(Picture { bytes: Arc::from(bytes), info })) else { return Ok(Read::Nothing(None)) };
    // A BMP file whose every pixel is see-through is kept as it is and shows nothing, and the paste says so.
    if no_visible {
        external.notes.push(pictures::NO_VISIBLE_PIXELS_NOTE.to_owned());
    }
    Ok(Read::Content(external))
}

/// Whether an EMF's header record, and as many bytes as the header says the file has, are there: the reader draws what it can of one cut short.
fn emf_is_whole(bytes: &[u8]) -> bool {
    let word = |at: usize| bytes.get(at..at.checked_add(4)?).and_then(|b| <[u8; 4]>::try_from(b).ok()).map(u32::from_le_bytes);
    let (Some(record), Some(total)) = (word(4), word(48)) else { return false };
    record >= 88 && record <= total && usize::try_from(total).is_ok_and(|total| total <= bytes.len())
}

/// A packed device-independent bitmap (`CF_DIB`, `CF_DIBV5`).
pub(super) fn dib(bytes: &[u8]) -> Result<Read, String> {
    let bitmap = diacraft_metafile::packed_dib(bytes).map_err(|why| format!("the bitmap {why}"))?;
    let mut rgba = bitmap.rgba;
    if rgba.as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
        for pixel in rgba.as_chunks_mut::<4>().0 {
            pixel[3] = 255;
        }
    }
    png_of(bitmap.width, bitmap.height, &rgba)
}

/// A TIFF's first picture.
pub(super) fn tiff(bytes: &[u8]) -> Result<Read, String> {
    // The size is asked of the header first, as an inserted file's is.
    pictures::inspect(bytes).map_err(|problem| problem.message)?;
    match decoded_tiff(bytes) {
        Some(Decoded { width, height, rgba }) => png_of(width, height, &rgba),
        None => as_is(Kind::Tiff, bytes),
    }
}

struct Decoded {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

/// The pixels of a TIFF as straight RGBA, of the forms the decoder reads here: 8 or 16 bits a sample, grey or RGB, with or without alpha; `None` for any
/// other, and for one it cannot read.
fn decoded_tiff(bytes: &[u8]) -> Option<Decoded> {
    let mut limits = Limits::default();
    // Four 16-bit samples a pixel at the most pixels.
    limits.decoding_buffer_size = usize::try_from(MAX_PICTURE_PIXELS.checked_mul(8)?).ok()?;
    limits.intermediate_buffer_size = limits.decoding_buffer_size;
    limits.ifd_value_size = 1024 * 1024;
    let mut decoder = Decoder::new(Cursor::new(bytes)).ok()?.with_limits(limits);
    let (width, height) = decoder.dimensions().ok()?;
    let pixels = u64::from(width).checked_mul(u64::from(height)).filter(|p| *p > 0 && *p <= MAX_PICTURE_PIXELS)?;
    let color = decoder.colortype().ok()?;
    // Premultiplied ("associated") alpha is `ExtraSamples` 1.
    let extra = decoder.find_tag_unsigned_vec::<u16>(Tag::ExtraSamples).ok().flatten();
    let premultiplied = extra.is_some_and(|samples| samples.first() == Some(&1));
    let samples: Vec<u8> = match decoder.read_image().ok()? {
        DecodingResult::U8(samples) => samples,
        DecodingResult::U16(samples) => samples.iter().map(|s| s.to_be_bytes()[0]).collect(),
        _ => return None,
    };
    let channels = match color {
        tiff::ColorType::Gray(8 | 16) => 1,
        tiff::ColorType::GrayA(8 | 16) => 2,
        tiff::ColorType::RGB(8 | 16) => 3,
        tiff::ColorType::RGBA(8 | 16) => 4,
        _ => return None,
    };
    let pixels = usize::try_from(pixels).ok()?;
    if samples.len() < pixels.checked_mul(channels)? {
        return None;
    }
    let mut rgba = Vec::with_capacity(pixels.checked_mul(4)?);
    for pixel in samples.chunks_exact(channels).take(pixels) {
        let [r, g, b, a] = match pixel {
            [v] => [*v, *v, *v, 255],
            [v, a] => [*v, *v, *v, *a],
            [r, g, b] => [*r, *g, *b, 255],
            [r, g, b, a] => [*r, *g, *b, *a],
            _ => return None,
        };
        if premultiplied && a != 0 && a != 255 {
            let straight = |c: u8| u8::try_from((u32::from(c) * 255 + u32::from(a) / 2) / u32::from(a)).unwrap_or(255);
            rgba.extend_from_slice(&[straight(r), straight(g), straight(b), a]);
        } else {
            rgba.extend_from_slice(&[r, g, b, a]);
        }
    }
    Some(Decoded { width, height, rgba })
}

/// A PNG of `rgba`, within the most bytes of a picture.
fn png_of(width: u32, height: u32, rgba: &[u8]) -> Result<Read, String> {
    let failed = || "the picture could not be made a PNG".to_owned();
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        let mut writer = encoder.write_header().map_err(|_| failed())?;
        writer.write_image_data(rgba).map_err(|_| failed())?;
        writer.finish().map_err(|_| failed())?;
    }
    if out.len() as u64 > MAX_PICTURE_BYTES {
        return Err(format!("the picture is larger than the {} MiB a picture may be", MAX_PICTURE_BYTES / (1024 * 1024)));
    }
    as_is(Kind::Png, &out)
}
