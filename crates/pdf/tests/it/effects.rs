//! Shape effects in a PDF and a print (the owner's ruling (a)): a blur is the effect's shape under a soft mask made
//! from a grey picture of the blur at 300 dots per inch on paper, cut to the effect's reach, the shape and its text staying vector; an effect
//! with no blur stays vector; and what is still left out says so.
//!
//! Pages here are 4 by 4 inches, so paper inch `(x, y)` (y up) is at point `(72 x, 288 - 72 y)`. The square the effects are drawn round is
//! paper `[1, 2]` by `[1, 2]`: points 72 to 144 across and 144 to 216 down, its right edge's middle at `(144, 180)`.

use std::process::Command;

use diacraft_doc::{Document, RowKey};
use diacraft_pdf::{PdfOptions, PrintOptions, export_page, export_sheets};
use diacraft_render::export::Exported;
use diacraft_render::print::{PrintColor, Sheet, plan_job};
use diacraft_render::{Renderer, SkipKind, View};
use diacraft_testkit::build::ShapeBuilder;
use kurbo::{Point, Rect};

use crate::readback::{PaintedPicture, Seen, read_page};
use crate::support::*;

/// A length in points as the inches a cell holds.
fn pt(v: f64) -> String {
    (v / 72.0).to_string()
}

/// A square of one inch, paper `[1, 2]` each way, filled and with no line.
fn square(colour: &str) -> ShapeBuilder {
    rect(1, 1.0, 1.0, 1.0, 1.0).cell("FillForegnd", colour).cell("LinePattern", "0")
}

fn glow(sb: ShapeBuilder, size_pt: f64, colour: &str, trans: &str) -> ShapeBuilder {
    sb.cell("GlowSize", &pt(size_pt)).cell("GlowColor", colour).cell("GlowColorTrans", trans)
}

fn soft(sb: ShapeBuilder, size_pt: f64) -> ShapeBuilder {
    sb.cell("SoftEdgesSize", &pt(size_pt))
}

/// A simple shadow 0.1 inch right and 0.1 down.
fn shadow(sb: ShapeBuilder, colour: &str, blur_pt: f64) -> ShapeBuilder {
    sb.cell("ShdwPattern", "1")
        .cell("ShapeShdwType", "1")
        .cell("ShapeShdwOffsetX", "0.1")
        .cell("ShapeShdwOffsetY", "-0.1")
        .cell("ShdwForegnd", colour)
        .cell("ShapeShdwBlur", &pt(blur_pt))
}

/// An inner shadow 4 points right and 4 down.
fn inner(sb: ShapeBuilder, colour: &str, blur_pt: f64) -> ShapeBuilder {
    shadow(sb, colour, blur_pt).cell("ShapeShdwType", "3").cell("ShapeShdwOffsetX", &pt(4.0)).cell("ShapeShdwOffsetY", &pt(-4.0))
}

fn reflected(sb: ShapeBuilder, size: &str, trans: &str, blur_pt: f64) -> ShapeBuilder {
    sb.cell("ReflectionSize", size).cell("ReflectionTrans", trans).cell("ReflectionDist", "0").cell("ReflectionBlur", &pt(blur_pt))
}

fn words(sb: ShapeBuilder, text: &str) -> ShapeBuilder {
    sb.text(text).row_cell("Character", None, RowKey::Ix(0), "Size", "0.2").row_cell("Character", None, RowKey::Ix(0), "Color", "#000000")
}

fn exported(shapes: Vec<ShapeBuilder>) -> (Exported, Seen) {
    export(&one_page(shapes), &plain())
}

/// The effect kinds a PDF used to leave out or draw hard-edged.
const EFFECT_KINDS: [SkipKind; 6] =
    [SkipKind::Glow, SkipKind::SoftEdges, SkipKind::Reflection, SkipKind::ShadowInner, SkipKind::BlurFlattened, SkipKind::ShadowApproximate];

fn no_effect_rows(out: &Exported) {
    for kind in EFFECT_KINDS {
        assert_eq!(out.count(kind), 0, "{kind:?}: {:?}", out.skipped);
    }
}

fn near(a: Rect, b: Rect, within: f64) -> bool {
    (a.x0 - b.x0).abs() <= within && (a.y0 - b.y0).abs() <= within && (a.x1 - b.x1).abs() <= within && (a.y1 - b.y1).abs() <= within
}

/// The picture's samples to the inch of paper, across and down.
fn dots_per_inch(picture: &PaintedPicture) -> (f64, f64) {
    (f64::from(picture.width) / picture.bbox.width() * 72.0, f64::from(picture.height) / picture.bbox.height() * 72.0)
}

fn at_300(picture: &PaintedPicture) {
    let (x, y) = dots_per_inch(picture);
    assert!((x - 300.0).abs() < 1.0 && (y - 300.0).abs() < 1.0, "{x} by {y} dots to the inch");
}

/// The one picture of the page's masks.
fn mask_picture(seen: &Seen) -> &PaintedPicture {
    let pictures = seen.mask_pictures();
    assert_eq!(pictures.len(), 1, "one picture of a blur, in a soft mask: {pictures:?}");
    assert!(pictures[0].grey, "a grey picture");
    assert!(pictures[0].alpha.is_none(), "no mask on the mask");
    pictures[0]
}

/// The square itself, as one vector fill of this colour at its own place.
fn has_the_square(seen: &Seen, rgb: [u8; 3]) {
    let square = Rect::new(72.0, 144.0, 144.0, 216.0);
    assert!(seen.with_colour(rgb).iter().any(|p| !p.stroked && near(p.bbox, square, 0.1)), "the square as a path: {:?}", seen.paths);
}

#[test]
fn a_glow_is_one_soft_mask_picture_cut_to_its_reach_and_the_square_stays_vector() {
    let (out, seen) = exported(vec![glow(square("#FF0000"), 6.0, "#0000FF", "0")]);
    no_effect_rows(&out);
    has_the_square(&seen, [255, 0, 0]);
    assert!(seen.pictures.is_empty(), "no picture is painted: the blur is a mask");
    let picture = mask_picture(&seen);
    // Grown by half the size and blurred by a quarter of it: it reaches 3 + 4.5 points past the square, and no farther.
    assert!(near(picture.bbox, Rect::new(64.5, 136.5, 151.5, 223.5), 0.5), "{:?}", picture.bbox);
    at_300(picture);
    // The glow's colour is painted under the mask, over the reach.
    let blue = seen.with_colour([0, 0, 255]);
    assert!(blue.iter().any(|p| !p.stroked && near(p.bbox, picture.bbox, 0.1)), "{blue:?}");
    // And it is cut to outside the square by a mask of paths, with no picture.
    assert!(seen.masks.iter().any(|m| m.inside.pictures.is_empty() && !m.inside.paths.is_empty()), "{:?}", seen.masks);
}

// In a PDF.
#[test]
fn a_glows_mask_holds_the_blurred_cover_and_its_group_the_opacity() {
    let (out, seen) = exported(vec![glow(square("#FF0000"), 4.0, "#000000", "0.6")]);
    no_effect_rows(&out);
    let picture = mask_picture(&seen);
    let cover = |x: f64| f64::from(picture.at(Point::new(x, 180.0))) / 255.0;
    assert!((cover(144.0) - 0.977).abs() < 0.03, "at the edge: {}", cover(144.0));
    assert!((cover(146.0) - 0.5).abs() < 0.04, "2 points out: {}", cover(146.0));
    assert!(cover(148.0) < 0.04, "4 points out: {}", cover(148.0));
    assert!(seen.opacities.iter().any(|a| (a - 0.4).abs() < 0.01), "1 less the transparency: {:?}", seen.opacities);
}

// In a PDF.
#[test]
fn soft_edges_are_the_vector_shape_under_a_picture_of_the_shrunk_blurred_silhouette() {
    let (out, seen) = exported(vec![soft(square("#000000"), 8.0)]);
    no_effect_rows(&out);
    has_the_square(&seen, [0, 0, 0]);
    assert!(seen.pictures.is_empty());
    let picture = mask_picture(&seen);
    // Shrunk by 4 points, blurred to 6 past that: 2 past the square.
    assert!(near(picture.bbox, Rect::new(70.0, 142.0, 146.0, 218.0), 0.5), "{:?}", picture.bbox);
    at_300(picture);
    let cover = |x: f64| f64::from(picture.at(Point::new(x, 180.0))) / 255.0;
    assert!(cover(143.9) < 0.05, "at the edge: {}", cover(143.9));
    assert!((cover(140.0) - 0.5).abs() < 0.04, "4 points in: {}", cover(140.0));
    assert!(cover(136.0) > 0.95, "8 points in: {}", cover(136.0));
}

// The PDF half.
#[test]
fn a_blurred_shadow_is_its_colour_under_a_soft_mask_picture_and_says_nothing() {
    let (out, seen) = exported(vec![shadow(square("#FF0000"), "#808080", 4.0)]);
    no_effect_rows(&out);
    has_the_square(&seen, [255, 0, 0]);
    let picture = mask_picture(&seen);
    at_300(picture);
    // The shadow is paper [1.1, 2.1] by [0.9, 1.9]: points 79.2 to 151.2 across, 151.2 to 223.2 down. Its blur reaches 8 points more.
    assert!(near(picture.bbox, Rect::new(71.2, 143.2, 159.2, 231.2), 2.5), "{:?}", picture.bbox);
    let edge = picture.at(Point::new(151.2, 187.2));
    assert!((i32::from(edge) - 128).abs() < 10, "half covered at the shadow's edge: {edge}");
    // The shadow comes before the shape that stands in front of it.
    let place = |rgb: [u8; 3]| seen.paths.iter().position(|p| p.rgba.is_some_and(|c| c[..3] == rgb && !p.stroked));
    assert!(place([128, 128, 128]).is_some() && place([128, 128, 128]) < place([255, 0, 0]), "{:?}", seen.paths);
}

#[test]
fn a_sharp_shadow_stays_vector() {
    let (out, seen) = exported(vec![shadow(square("#FF0000"), "#808080", 0.0)]);
    no_effect_rows(&out);
    assert!(seen.masks.is_empty() && seen.every_picture().is_empty(), "{:?}", seen.masks);
    assert_eq!(seen.with_colour([128, 128, 128]).len(), 1);
}

#[test]
fn a_blurred_inner_shadow_is_kept_where_a_picture_of_the_moved_square_does_not_cover() {
    let (out, seen) = exported(vec![inner(square("#FFFFFF"), "#000000", 3.0)]);
    no_effect_rows(&out);
    assert!(seen.pictures.is_empty());
    let picture = mask_picture(&seen);
    at_300(picture);
    // The mask keeps what the moved square does not cover: much just inside the left edge, nothing at the middle.
    assert!(picture.at(Point::new(73.0, 180.0)) > 215, "{}", picture.at(Point::new(73.0, 180.0)));
    assert!(picture.at(Point::new(108.0, 180.0)) < 8, "{}", picture.at(Point::new(108.0, 180.0)));
    assert!(seen.with_colour([0, 0, 0]).iter().any(|p| !p.stroked), "the shadow's colour, as a path");
}

#[test]
fn a_sharp_inner_shadow_is_all_vector() {
    let (out, seen) = exported(vec![inner(square("#FFFFFF"), "#000000", 0.0)]);
    no_effect_rows(&out);
    assert!(seen.every_picture().is_empty(), "no picture at all");
    assert!(!seen.masks.is_empty(), "cut by a mask of paths");
    assert!(seen.with_colour([0, 0, 0]).iter().any(|p| !p.stroked), "the shadow's colour, as a path");
}

#[test]
fn a_sharp_reflection_is_a_vector_copy_under_a_mask_from_an_axial_shading() {
    let (out, seen) = exported(vec![reflected(square("#FF0000"), "0.5", "0.5", 0.0)]);
    no_effect_rows(&out);
    assert!(seen.every_picture().is_empty(), "no picture at all");
    let red = seen.with_colour([255, 0, 0]);
    assert_eq!(red.len(), 2, "the square and its copy: {red:?}");
    // The copy is the square mirrored across its bottom edge, y 216.
    assert!(red.iter().any(|p| near(p.bbox, Rect::new(72.0, 216.0, 144.0, 288.0), 0.1)), "{red:?}");
    // The fade is a shading in a mask: painted with a pattern, not a colour.
    assert!(seen.masks.iter().any(|m| m.inside.paths.iter().any(|p| p.rgba.is_none())), "{:?}", seen.masks);
}

#[test]
fn a_blurred_reflection_is_one_picture_with_its_own_soft_mask_and_the_square_stays_vector() {
    let (out, seen) = exported(vec![reflected(square("#FF0000"), "0.5", "0.5", 3.0)]);
    no_effect_rows(&out);
    has_the_square(&seen, [255, 0, 0]);
    assert_eq!(seen.with_colour([255, 0, 0]).len(), 1, "the copy is in the picture, not a path");
    assert_eq!(seen.every_picture().len(), 1, "{:?}", seen.every_picture());
    let picture = &seen.pictures[0];
    at_300(picture);
    let alpha = picture.alpha.as_deref().expect("a soft mask of its own");
    assert!(!picture.grey);
    assert!(picture.bbox.y0 > 205.0 && picture.bbox.y1 < 290.0, "below the square: {:?}", picture.bbox);
    // 4 points below the line, opacity 0.5 faded over 36 points: about 0.44.
    let there = Point::new(108.0, 220.0);
    let a = f64::from(picture.sample(alpha, there)) / 255.0;
    assert!((a - 0.44).abs() < 0.05, "{a}");
    let x = ((there.x - picture.bbox.x0) / picture.bbox.width() * f64::from(picture.width)) as usize;
    let y = ((there.y - picture.bbox.y0) / picture.bbox.height() * f64::from(picture.height)) as usize;
    let rgb = &picture.samples[(y * picture.width as usize + x) * 3..][..3];
    assert!(rgb[0] > 240 && rgb[1] < 15 && rgb[2] < 15, "red: {rgb:?}");
}

#[test]
fn a_shapes_words_stay_text_once_beside_its_soft_edges_and_its_reflection() {
    let shape = words(reflected(soft(square("#FFFF00"), 4.0), "1", "0", 0.0), "Mirror");
    let (out, seen) = exported(vec![shape]);
    no_effect_rows(&out);
    assert_eq!(seen.text(), "Mirror", "the shape's words are text once: the reflection's are outlines");
    // The reflected letters are paths below the square.
    let black: Vec<_> = seen.with_colour([0, 0, 0]).into_iter().filter(|p| p.bbox.y0 >= 216.0).collect();
    assert!(!black.is_empty(), "the copy of the words: {:?}", seen.paths);
}

#[test]
fn a_group_with_no_outline_of_its_own_still_says_its_glow_is_left_out() {
    let group = glow(shape_at(1, 1.0, 1.0, 1.0, 1.0), 4.0, "#000000", "0").group().child(rect(2, 0.0, 0.0, 1.0, 1.0));
    let (out, _) = exported(vec![group]);
    assert_eq!(out.count(SkipKind::Glow), 1, "{:?}", out.skipped);
}

fn effects_page() -> Document {
    let at = |id: u32, x: f64| rect(id, x, 2.0, 0.8, 0.8).cell("FillForegnd", "#FF0000").cell("LinePattern", "0");
    base()
        .page(
            1,
            page(4.0, 4.0)
                .shape(reflected(soft(glow(at(1, 0.4), 6.0, "#0000FF", "0"), 3.0), "0.5", "0.3", 2.0))
                .shape(inner(at(2, 1.7), "#00FF00", 3.0))
                .shape(shadow(at(3, 3.0), "#00AA00", 4.0)),
        )
        .build()
}

fn sheets_of(doc: &Document) -> Vec<Sheet> {
    plan_job(doc, &[1]).expect("plans").sheets().map(|(_, s)| s.clone()).collect()
}

#[test]
fn a_print_draws_every_effect_in_colour_and_in_black_and_white() {
    let doc = effects_page();
    for color in [PrintColor::Color, PrintColor::Grayscale] {
        let options = PrintOptions { compress: false, color, ..PrintOptions::default() };
        let printed = export_sheets(&mut Renderer::new(), &doc, &sheets_of(&doc), &options).expect("prints");
        for kind in EFFECT_KINDS {
            assert!(printed.skipped.iter().all(|s| s.kind != kind), "{kind:?} in {color:?}: {:?}", printed.skipped);
        }
        let seen = read_page(&printed.bytes, 0);
        // The glow, the soft edges, the inner shadow and the blurred shadow are masks; the blurred reflection is a picture of its own.
        assert_eq!(seen.mask_pictures().len(), 4, "{color:?}: {:?}", seen.mask_pictures());
        assert_eq!(seen.pictures.len(), 1, "{color:?}");
        for picture in seen.every_picture() {
            at_300(picture);
        }
        if color == PrintColor::Grayscale {
            let grey = |c: &[u8]| c[0] == c[1] && c[1] == c[2];
            assert!(seen.paths.iter().all(|p| p.rgba.is_none_or(|c| grey(&c))), "{:?}", seen.paths);
            assert!(seen.pictures[0].samples.as_chunks::<3>().0.iter().all(|c| grey(c)), "the reflection in greys");
        }
    }
}

#[test]
fn a_print_at_half_scale_draws_its_blurs_at_300_dots_to_the_inch_of_the_paper() {
    let shape = shadow(square("#FF0000"), "#808080", 8.0);
    let doc = base().page(1, page(4.0, 4.0).cell("ScaleX", "0.5").cell("ScaleY", "0.5").shape(shape)).build();
    let options = PrintOptions { compress: false, ..PrintOptions::default() };
    let printed = export_sheets(&mut Renderer::new(), &doc, &sheets_of(&doc), &options).expect("prints");
    let seen = read_page(&printed.bytes, 0);
    let picture = mask_picture(&seen);
    at_300(picture);
    // Half the size on the paper: a shadow 36 points wide, its blur of 8 points drawn as 4.
    assert!((picture.bbox.width() - (36.0 + 2.0 * 8.0)).abs() < 5.0, "{:?}", picture.bbox);
}

#[test]
fn what_the_masks_cost_is_counted_against_a_prints_budget() {
    let shape = shadow(rect(1, 0.5, 0.5, 3.0, 3.0).cell("FillForegnd", "#FF0000"), "#808080", 8.0);
    let doc = base().page(1, page(4.0, 4.0).shape(shape)).build();
    let options = PrintOptions { max_bytes: 20_000, ..PrintOptions::default() };
    let refused = export_sheets(&mut Renderer::new(), &doc, &sheets_of(&doc), &options).expect_err("past the budget");
    assert!(refused.to_string().contains("a print may hold"), "{refused}");
}

#[test]
fn a_drawing_with_no_effect_writes_no_mask_and_the_same_bytes_whatever_its_idle_effect_cells_say() {
    let plain_square = square("#FF0000");
    let idle = square("#FF0000")
        .cell("GlowSize", "0")
        .cell("GlowColor", "#0000FF")
        .cell("SoftEdgesSize", "0")
        .cell("ReflectionSize", "0")
        .cell("ReflectionBlur", "0.1")
        .cell("ShapeShdwBlur", "0.1");
    let (a, seen) = exported(vec![plain_square]);
    let (b, _) = exported(vec![idle]);
    assert_eq!(a.bytes, b.bytes);
    assert!(seen.masks.is_empty() && seen.every_picture().is_empty());
    assert!(!a.bytes.windows(6).any(|w| w == b"/SMask"), "no soft mask in the file");
}

/// The bound a blur has: 320 samples past what it blurs.
#[test]
fn a_very_wide_blur_is_drawn_narrower_within_320_samples_and_said_so() {
    let doc = base().page(1, page(12.0, 12.0).shape(shadow(rect(1, 5.0, 5.0, 1.0, 1.0), "#808080", 100.0))).build();
    let (out, seen) = export(&doc, &plain());
    assert_eq!(out.count(SkipKind::ShadowApproximate), 1, "{:?}", out.skipped);
    let picture = mask_picture(&seen);
    // 300 samples of square and at most 320 of blur on each side (and the point or two of the rounding).
    assert!(picture.width > 900 && picture.width <= 962, "{}", picture.width);
}

#[test]
fn an_inner_shadow_moved_far_wider_than_its_shape_makes_a_picture_no_larger_than_its_layer() {
    let shape = inner(square("#FFFFFF"), "#000000", 3.0).cell("ShapeShdwScaleFactor", "1000");
    let (_, seen) = exported(vec![shape]);
    assert_eq!(seen.every_picture().len(), 1, "the moved shape's blur is drawn");
    for picture in seen.every_picture() {
        // The square and the blur's reach, 6 points, on each side: 84 points, 350 samples.
        assert!(picture.width <= 352 && picture.height <= 352, "{} by {}", picture.width, picture.height);
    }
}

#[test]
fn an_effect_whose_mask_would_take_more_samples_than_a_frame_allows_is_left_out_and_said_so() {
    // 18 inches square at 300 samples to the inch is 29 million: past the half of the frame's soft pixels one layer may take.
    let big = || rect(1, 1.0, 1.0, 18.0, 18.0);
    for (shape, kind) in [(soft(big(), 8.0), SkipKind::SoftEdges), (glow(big(), 8.0, "#000000", "0"), SkipKind::Glow)] {
        let doc = base().page(1, page(20.0, 20.0).shape(shape)).build();
        let (out, seen) = export(&doc, &plain());
        assert_eq!(out.count(kind), 1, "{kind:?}: {:?}", out.skipped);
        assert!(seen.every_picture().is_empty(), "{kind:?}");
    }
}

#[test]
fn the_masks_of_a_page_hold_no_more_samples_than_a_frames_soft_pixels() {
    // No lines: a line's mitre may reach half a width past what the walk counts of it.
    let at = |i: u32| rect(i + 1, 0.2 + f64::from(i % 10) * 0.05, 0.2 + f64::from(i / 10) * 0.05, 3.0, 3.0).cell("LinePattern", "0");
    let shapes: Vec<ShapeBuilder> = (0..60u32).map(|i| shadow(at(i), "#808080", 4.0)).collect();
    let (out, seen) = exported(shapes);
    let samples: u64 = seen.mask_pictures().iter().map(|p| p.pixels()).sum();
    assert!(samples > 16 * 1024 * 1024 && samples <= 32 * 1024 * 1024, "{samples}");
    assert!(out.count(SkipKind::ShadowApproximate) > 0, "the rest are hard-edged and said so: {:?}", out.skipped);
    assert_eq!(out.count(SkipKind::BlurFlattened), 0, "{:?}", out.skipped);
}

/// A P6 picture as `pdftoppm` writes it: its width, height and RGB samples.
fn ppm(bytes: &[u8]) -> (usize, usize, &[u8]) {
    let mut fields = Vec::new();
    let mut at = 0;
    while fields.len() < 4 {
        while bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        let start = at;
        while !bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        fields.push(std::str::from_utf8(&bytes[start..at]).expect("a header").to_owned());
    }
    assert_eq!((fields[0].as_str(), fields[3].as_str()), ("P6", "255"));
    (fields[1].parse().expect("a width"), fields[2].parse().expect("a height"), &bytes[at + 1..])
}

/// A drawing of one shape, and the places of it, in points, that are compared.
type Compared = (&'static str, ShapeBuilder, &'static [(f64, f64)]);

/// Another reader draws the PDF as the page is drawn: poppler, where the machine has it, against the canvas at the same 150 pixels to the
/// inch, at places in the soft parts of each effect.
#[test]
fn another_reader_draws_the_soft_parts_as_the_canvas_does() {
    if Command::new("pdftoppm").arg("-v").output().is_err() {
        eprintln!("SKIPPED: pdftoppm (poppler) is not on this machine");
        return;
    }
    let dir = std::env::temp_dir().join(format!("diacraft-effects-pdf-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a scratch folder");
    let black = || square("#3366CC");
    let cases: [Compared; 6] = [
        ("glow", glow(black(), 12.0, "#FF0000", "0.2"), &[(147.0, 180.0), (150.0, 180.0), (153.0, 180.0), (108.0, 138.0), (108.0, 180.0)]),
        ("soft", soft(black(), 12.0), &[(142.0, 180.0), (138.0, 180.0), (134.0, 180.0), (108.0, 148.0), (108.0, 180.0)]),
        ("shadow", shadow(black(), "#000000", 6.0), &[(147.0, 187.0), (151.0, 187.0), (155.0, 187.0), (112.0, 224.0)]),
        ("inner", inner(black(), "#000000", 4.0), &[(74.0, 180.0), (77.0, 180.0), (80.0, 180.0), (108.0, 148.0), (108.0, 190.0)]),
        ("reflection", reflected(black(), "0.8", "0.2", 0.0), &[(108.0, 220.0), (108.0, 240.0), (108.0, 260.0), (160.0, 230.0)]),
        ("blurred-reflection", reflected(black(), "0.8", "0.2", 5.0), &[(108.0, 224.0), (144.0, 230.0), (108.0, 255.0)]),
    ];
    let mut apart = Vec::new();
    for (name, shape, places) in cases {
        let doc = one_page(vec![shape]);
        let out = export_page(&mut Renderer::new(), &doc, 1, &PdfOptions::default()).expect("exports");
        let file = dir.join(format!("{name}.pdf"));
        std::fs::write(&file, &out.bytes).expect("written");
        let drawn = Command::new("pdftoppm").args(["-r", "150", "-singlefile"]).arg(&file).arg(dir.join(name)).status().expect("pdftoppm runs");
        assert!(drawn.success());
        let theirs = std::fs::read(dir.join(format!("{name}.ppm"))).expect("a picture");
        let (width, _, theirs) = ppm(&theirs);
        let view = View::fit_page(&doc, 1, 150.0).expect("a view");
        let ours = Renderer::new().render(&doc, 1, &view);
        assert_eq!(ours.width as usize, width, "{name}");
        for &(x, y) in places {
            let (px, py) = ((x * 150.0 / 72.0) as usize, (y * 150.0 / 72.0) as usize);
            let at = |samples: &[u8], step: usize| -> [i32; 3] {
                let i = (py * width + px) * step;
                [i32::from(samples[i]), i32::from(samples[i + 1]), i32::from(samples[i + 2])]
            };
            let (a, b) = (at(theirs, 3), at(&ours.rgba_premul, 4));
            if a.iter().zip(&b).any(|(a, b)| (a - b).abs() > 16) {
                apart.push(format!("{name} at ({x}, {y}): the reader {a:?}, the canvas {b:?}"));
            }
        }
    }
    // A scratch folder that cannot be removed is left for the system's own clean-up of its temporary folder.
    let _ = std::fs::remove_dir_all(&dir);
    assert!(apart.is_empty(), "{apart:#?}");
}

#[test]
fn a_3d_turn_is_vector_paths_in_a_pdf() {
    let sb = square("#ff0000")
        .cell("RotationType", "1")
        .cell("RotationXAngle", "0.5235987755982988")
        .cell("BevelDepthSize", "0.2777777777777778")
        .cell("BevelDepthColor", "#00FF00");
    let (out, seen) = exported(vec![sb]);
    assert!(out.skipped.is_empty(), "{:?}", out.skipped);
    assert!(seen.pictures.is_empty() && seen.masks.is_empty(), "plain paths");
    assert!(seen.paths.len() >= 2, "the face and the wall: {:?}", seen.paths.len());
}

#[test]
fn a_3d_turn_in_perspective_is_vector_paths_in_a_pdf() {
    // The right edge of the square comes toward the eye, in a field of view of 45 degrees, so the face and its wall are both there.
    let sb = square("#ff0000")
        .cell("RotationType", "2")
        .cell("Perspective", "0.7853981633974483")
        .cell("RotationXAngle", "-0.5235987755982988")
        .cell("BevelDepthSize", "0.2777777777777778")
        .cell("BevelDepthColor", "#00FF00");
    let (out, seen) = exported(vec![sb]);
    assert!(out.skipped.is_empty(), "{:?}", out.skipped);
    assert!(seen.pictures.is_empty() && seen.masks.is_empty(), "plain paths");
    assert!(seen.paths.len() >= 2, "the face and the wall: {:?}", seen.paths.len());
}

#[test]
fn a_bevel_is_vector_paths_in_a_pdf() {
    // As built: lit bands and a lit face, all paths, and nothing left out.
    let sb = square("#808080").cell("BevelTopType", "5").cell("BevelTopWidth", "0.08333333333333333").cell("BevelTopHeight", "0.08333333333333333");
    let (out, seen) = exported(vec![sb]);
    assert!(out.skipped.is_empty(), "{:?}", out.skipped);
    assert!(seen.pictures.is_empty() && seen.masks.is_empty(), "plain paths");
    assert!(seen.paths.len() >= 4, "the underlay, the bands and the face: {:?}", seen.paths.len());
}
