//! The pictures of the templates on the New screen: a small diagram of each template's kind, made of its own masters and drawn with no
//! words, shown in the window of the Quayside Folio frame ([`crate::template_art`]) on the template's tile and on its detail.
//!
//! **They are files, not drawn here.** `cargo xtask previews` makes each one from the template's recipe (`crates/engine/src/template/previews.txt`) with
//! DiaCraft's own renderer, once, when a recipe changes; the files are in `crates/ui-egui/previews/`, built into the program by the generated table
//! [`table`], and `cargo xtask previews --check` holds them to their recipes. A template with no picture keeps the frame's own diagram.
//!
//! **A file** is a palette PNG holding the picture at twice the tile's size ([`TWICE`]) on top, and at the tile's size ([`ONCE`]) under it at the left: the
//! layout the generator writes (`apps/diacraft-stencil-gen/src/previews/picture.rs`). The window decodes a file the first time the picture is shown at a size,
//! keeps the texture of that size for as long as the window runs, and shows the size that fits: the small picture at its own pixels on a tile at 100%, the
//! large one on a screen of more pixels or on the detail. A file that does not read, or is not of that layout, shows nothing, and the frame's own diagram is
//! shown instead.

mod table;

use std::collections::HashMap;
use std::io::Cursor;
use std::sync::{Arc, Mutex};

use egui::{ColorImage, Context, Id, Painter, Rect, TextureHandle, TextureOptions, pos2, vec2};

/// The picture at the tile's size, and at twice it, in pixels, as the generator draws them.
pub const ONCE: [usize; 2] = [112, 70];
pub const TWICE: [usize; 2] = [224, 140];
/// The side of a file: the larger picture's width, and the two pictures' heights.
pub const FILE: [usize; 2] = [TWICE[0], TWICE[1] + ONCE[1]];

/// The PNG of the picture of the template `id` (a `template.list` id), if it has one.
pub fn png(id: &str) -> Option<&'static [u8]> {
    table::PREVIEWS.iter().find(|(template, _, _)| *template == id).map(|(_, _, png)| *png)
}

/// The templates that have a picture, with their PNGs, in the order of the recipes.
pub fn all() -> impl Iterator<Item = (&'static str, &'static [u8])> {
    table::PREVIEWS.iter().map(|(template, _, png)| (*template, *png))
}

/// The two pictures of a file, the one at the tile's size first; `None` for bytes that are no PNG, or not of the generator's layout.
pub fn decode(bytes: &[u8]) -> Option<(ColorImage, ColorImage)> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    let side = [usize::try_from(reader.info().width).ok()?, usize::try_from(reader.info().height).ok()?];
    if side != FILE {
        return None;
    }
    let mut buf = vec![0_u8; reader.output_buffer_size().filter(|n| *n <= FILE[0] * FILE[1] * 4)?];
    let frame = reader.next_frame(&mut buf).ok()?;
    let data = buf.get(..frame.buffer_size())?;
    let rgb: Vec<u8> = match frame.color_type {
        png::ColorType::Rgb => data.to_vec(),
        png::ColorType::Rgba => data.as_chunks::<4>().0.iter().flat_map(|[r, g, b, _]| [*r, *g, *b]).collect(),
        _ => return None,
    };
    if rgb.len() != FILE[0] * FILE[1] * 3 {
        return None;
    }
    // The large picture is the file's first rows; the small one is the left part of the rows under it.
    let twice = rgb.get(..TWICE[0] * TWICE[1] * 3)?;
    let mut once = Vec::with_capacity(ONCE[0] * ONCE[1] * 3);
    for row in 0..ONCE[1] {
        let start = ((TWICE[1] + row) * FILE[0]) * 3;
        once.extend_from_slice(rgb.get(start..start + ONCE[0] * 3)?);
    }
    // Opaque pixels are their own premultiplied form.
    let opaque = |rgb: &[u8]| -> Vec<u8> { rgb.as_chunks::<3>().0.iter().flat_map(|[r, g, b]| [*r, *g, *b, 255]).collect() };
    Some((ColorImage::from_rgba_premultiplied(ONCE, &opaque(&once)), ColorImage::from_rgba_premultiplied(TWICE, &opaque(twice))))
}

/// A texture made of a picture, by template and size (`true` for twice the tile's size); `None` for a file that did not read, which is not read again.
type Kept = HashMap<(String, bool), Option<TextureHandle>>;

/// The textures the window made of the pictures, shared by the frames.
#[derive(Clone, Default)]
struct Loaded(Arc<Mutex<Kept>>);

/// The texture of the picture of `id` at the tile's size or at twice it, made the first time it is asked for.
fn texture(ctx: &Context, id: &str, twice: bool) -> Option<TextureHandle> {
    let loaded = ctx.data_mut(|d| d.get_temp_mut_or_default::<Loaded>(Id::unique("template_previews")).clone());
    let key = (id.to_owned(), twice);
    if let Some(kept) = loaded.0.lock().ok()?.get(&key) {
        return kept.clone();
    }
    // Decoded and made outside the lock of the context: making a texture takes it.
    let made = png(id).and_then(decode).map(|(once, large)| {
        let name = format!("template-picture-{id}-{}", if twice { 2 } else { 1 });
        ctx.load_texture(name, if twice { large } else { once }, TextureOptions::LINEAR)
    });
    loaded.0.lock().ok()?.insert(key, made.clone());
    made
}

/// The size a picture is shown at in `window` (points): the small picture at its own pixels when they nearly fill the window, else the large one at its own
/// pixels when they do, else the large one fitted into the window; and whether that is the large one.
pub fn shown_size(window: Rect, pixels_per_point: f32) -> (egui::Vec2, bool) {
    let aspect = ONCE[0] as f32 / ONCE[1] as f32;
    let fit = if window.width() / window.height().max(1.0e-3) > aspect {
        vec2(window.height() * aspect, window.height())
    } else {
        vec2(window.width(), window.width() / aspect)
    };
    let ppp = if pixels_per_point.is_finite() && pixels_per_point > 0.0 { pixels_per_point } else { 1.0 };
    let own = |px: [usize; 2]| vec2(px[0] as f32, px[1] as f32) / ppp;
    let nearly = |size: egui::Vec2| size.x <= fit.x + 0.5 && size.x >= fit.x * 0.9;
    if nearly(own(ONCE)) || own(ONCE).x > fit.x {
        return (if nearly(own(ONCE)) { own(ONCE) } else { fit }, false);
    }
    (if nearly(own(TWICE)) { own(TWICE) } else { fit }, true)
}

/// Paints the picture of the template `id` centred in the frame's `window`. → whether it did: `false` for a template with no picture or one whose file does
/// not read, and then nothing is painted.
pub fn paint(painter: &Painter, window: Rect, id: &str) -> bool {
    if png(id).is_none() || !window.is_finite() || window.width() <= 0.0 || window.height() <= 0.0 {
        return false;
    }
    let ppp = painter.pixels_per_point();
    let (size, twice) = shown_size(window, ppp);
    let Some(texture) = texture(painter.ctx(), id, twice) else { return false };
    // On whole pixels, so that a picture shown at its own pixels is not blurred.
    let corner = window.center() - size / 2.0;
    let corner = pos2((corner.x * ppp).round() / ppp, (corner.y * ppp).round() / ppp);
    painter.image(texture.id(), Rect::from_min_size(corner, size), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), crate::theme::folio::PICTURE);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All the pictures together are at most 600,000 bytes: the browser downloads them with the program (the owner's cap).
    #[test]
    fn the_pictures_together_are_within_the_cap() {
        let total: usize = all().map(|(_, png)| png.len()).sum();
        assert!(total <= 600_000, "the pictures of the templates take {total} bytes, past the cap of 600,000");
        assert!(all().count() > 0, "the table holds pictures");
    }

    /// Every picture reads, in the generator's layout, on the frame's paper, and is no blank paper; each is a template the catalogue lists, once.
    #[test]
    fn every_picture_reads_as_two_sizes_of_a_drawing_on_the_frames_paper() {
        let listed: Vec<&str> = diacraft_engine::template::templates().iter().map(|t| t.id).collect();
        let mut seen = std::collections::HashSet::new();
        for (id, bytes) in all() {
            assert!(listed.contains(&id), "{id} is not a template the catalogue lists");
            assert!(seen.insert(id), "{id} has two pictures");
            let (once, twice) = decode(bytes).unwrap_or_else(|| panic!("{id}: the picture does not read"));
            assert_eq!((once.size, twice.size), (ONCE, TWICE), "{id}");
            let paper = crate::theme::folio::PAPER;
            for image in [&once, &twice] {
                assert_eq!(image.pixels[0], paper, "{id}: the corner is the frame's paper");
                // A diagram of thin lines draws few pixels (a schematic, a checklist): more than one in a hundred is no blank sheet.
                let drawn = image.pixels.iter().filter(|p| **p != paper).count();
                assert!(drawn * 100 > image.pixels.len(), "{id}: only {drawn} pixels are drawn");
            }
        }
    }

    /// Every template the catalogue lists has its picture, but the Blank drawing, which keeps its plain page (the owner's ruling Q-PREVIEWS-GO (a), 2026-12-09).
    #[test]
    fn every_template_but_the_blank_drawing_has_a_picture() {
        let missing: Vec<&str> =
            diacraft_engine::template::templates().iter().map(|t| t.id).filter(|id| *id != "blank_drawing" && png(id).is_none()).collect();
        assert!(missing.is_empty(), "templates with no picture: {missing:?}");
        assert!(png("blank_drawing").is_none(), "the Blank drawing keeps its plain page");
    }

    #[test]
    fn bytes_that_are_no_picture_of_the_layout_read_as_none() {
        assert!(decode(b"not a picture").is_none());
        let mut bytes = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut bytes, 4, 4);
            encoder.set_color(png::ColorType::Rgb);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().unwrap();
            writer.write_image_data(&[200; 48]).unwrap();
        }
        assert!(decode(&bytes).is_none(), "a PNG of another size");
        assert!(png("no_such_template").is_none());
    }

    /// On a tile at 100% the small picture is shown at its own pixels, at 200% the large one at its own, and on the larger window of the detail, or at 125%,
    /// the large one fitted to the window.
    #[test]
    fn the_size_that_fits_is_shown() {
        let tile = Rect::from_min_size(pos2(0.0, 0.0), vec2(114.56, 72.96));
        assert_eq!(shown_size(tile, 1.0), (vec2(112.0, 70.0), false));
        assert_eq!(shown_size(tile, 2.0), (vec2(112.0, 70.0), true));
        let (size, twice) = shown_size(tile, 1.25);
        assert!(twice && (size.x - 114.56).abs() < 0.01, "{size:?}");
        let detail = Rect::from_min_size(pos2(0.0, 0.0), vec2(179.0, 114.0));
        let (size, twice) = shown_size(detail, 1.0);
        assert!(twice && (size.x - 179.0).abs() < 0.01 && (size.y - 179.0 / 1.6).abs() < 0.01, "{size:?}");
        let small = Rect::from_min_size(pos2(0.0, 0.0), vec2(40.0, 25.0));
        assert_eq!(shown_size(small, 1.0), (vec2(40.0, 25.0), false), "a window smaller than the small picture shows it fitted");
    }
}
