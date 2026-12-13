//! The inner shadow (`shape-effects.md`): inside the shape's silhouette, the part outside the silhouette moved by the
//! shadow's offsets. The look is DiaCraft's own project rule. Most draws have no paper, so a pixel's alpha is what the shape puts there.

use diacraft_render::limits::MAX_SILHOUETTE_ELEMENTS;
use diacraft_render::{Parallel, Renderer, SkipKind};
use diacraft_testkit::build::ShapeBuilder;

use crate::effects::{alpha_at, bare, bare_with, doc, greys_of, in_points, near, of_many_pieces, one, previewed, pt, rows, same_pixels, soft};
use crate::support::*;

/// An inner shadow in `colour`, its offsets in points right and down.
fn inner(sb: ShapeBuilder, colour: &str, right_pt: f64, down_pt: f64) -> ShapeBuilder {
    sb.cell("ShdwPattern", "1")
        .cell("ShapeShdwType", "3")
        .cell("ShapeShdwOffsetX", &in_points(right_pt))
        .cell("ShapeShdwOffsetY", &in_points(-down_pt))
        .cell("ShdwForegnd", colour)
        .cell("ShdwForegndTrans", "0")
}

/// A white square of 72 pt with its lower-left corner at (0.5, 0.5) and no line.
fn white_square() -> ShapeBuilder {
    rect(1, 0.5, 0.5, 1.0, 1.0).cell("FillForegnd", "#FFFFFF").cell("LinePattern", "0")
}

/// The pixel `x` points right of the white square's left edge and `y` points below its top edge.
fn at(pic: &Pic, x: f64, y: f64) -> [u8; 4] {
    pic.at(0.5 + pt(x), 1.5 - pt(y))
}

fn is_black(p: [u8; 4]) -> bool {
    p[3] == 255 && p[0] < 3 && p[1] < 3 && p[2] < 3
}

fn is_white(p: [u8; 4]) -> bool {
    p[3] == 255 && p[0] > 252 && p[1] > 252 && p[2] > 252
}

#[test]
fn an_inner_shadow_shades_the_sides_away_from_its_offset_inside_the_shape_only() {
    // Black, transparency 0, blur 0, 4 pt right and 4 pt down.
    let pic = one(inner(white_square(), "#000000", 4.0, 4.0));
    for (x, y) in [(0.2, 36.0), (2.0, 36.0), (3.8, 36.0), (36.0, 0.2), (36.0, 2.0), (36.0, 3.8), (2.0, 70.0), (70.0, 2.0), (2.0, 2.0)] {
        assert!(is_black(at(&pic, x, y)), "in the band at {x}, {y}: {:?}", at(&pic, x, y));
    }
    for (x, y) in [(4.2, 36.0), (36.0, 4.2), (36.0, 36.0), (70.0, 36.0), (36.0, 70.0), (70.0, 70.0)] {
        assert!(is_white(at(&pic, x, y)), "outside the band at {x}, {y}: {:?}", at(&pic, x, y));
    }
    // Nothing outside the square: it covers pixels 360 up to 1080 of the frame, both ways.
    let width = pic.r.width as usize;
    let outside = pic
        .r
        .rgba_premul
        .chunks(4)
        .enumerate()
        .filter(|(i, p)| p[3] > 0 && !((360..1080).contains(&(i % width)) && (360..1080).contains(&(i / width))))
        .count();
    assert_eq!(outside, 0, "nothing outside the shape");
    assert_eq!(rows(&pic), [], "what is drawn is not reported");
}

#[test]
fn the_inner_shadow_has_the_shadows_colour_and_transparency() {
    // The shadow's colour at alpha 1 less `ShdwForegndTrans`.
    let pic = one(inner(white_square(), "#0000FF", 8.0, 0.0).cell("ShdwForegndTrans", "0.5"));
    let p = at(&pic, 4.0, 36.0);
    assert!(p[3] == 255 && p[2] > 250 && (124..=131).contains(&p[0]) && (124..=131).contains(&p[1]), "half blue over white: {p:?}");
    assert!(is_white(at(&pic, 36.0, 36.0)));
    let none = one(inner(white_square(), "#0000FF", 8.0, 0.0).cell("ShdwForegndTrans", "1"));
    same_pixels(&none, &one(white_square()), "a see-through shadow shows nothing");
    assert_eq!(rows(&none), []);
}

#[test]
fn the_inner_shadow_blur_is_a_gaussian_of_the_cell_over_one_and_a_half() {
    // A blur of 6 pt is a deviation of 4 pt. 8 pt right: the shade is half 8 pt in, 84 percent 4 pt in and 16 percent 12 pt in.
    let pic = one(inner(white_square(), "#000000", 8.0, 0.0).cell("ShapeShdwBlur", &in_points(6.0)));
    let shade = |x: f64| 1.0 - f64::from(at(&pic, x, 36.0)[0]) / 255.0;
    near(shade(4.0), 0.8413, 0.03, "one deviation within");
    near(shade(8.0), 0.5, 0.03, "on the moved edge");
    near(shade(12.0), 0.1587, 0.03, "one deviation past");
    assert!(shade(30.0) < 0.01);
    assert_eq!(alpha_at(&pic, 0.5 - pt(1.0), 1.0), 0.0, "nothing outside the shape");
    assert_eq!(rows(&pic), []);
}

#[test]
fn the_scale_factor_scales_the_moved_silhouette_about_its_centre() {
    // At half size and no offset, a frame 18 pt wide is shaded. About the pin, which is the lower-left corner, only the top and the right
    // would be.
    let pic = one(inner(white_square(), "#000000", 0.0, 0.0).cell("ShapeShdwScaleFactor", "0.5"));
    for (x, y) in [(9.0, 42.0), (36.0, 9.0), (63.0, 36.0), (36.0, 63.0)] {
        assert!(is_black(at(&pic, x, y)), "in the frame at {x}, {y}: {:?}", at(&pic, x, y));
    }
    for (x, y) in [(36.0, 36.0), (19.0, 36.0), (36.0, 53.0)] {
        assert!(is_white(at(&pic, x, y)), "inside it at {x}, {y}: {:?}", at(&pic, x, y));
    }
    // A scale of 0 has nothing to see.
    let none = one(inner(white_square(), "#000000", 4.0, 4.0).cell("ShapeShdwScaleFactor", "0"));
    same_pixels(&none, &one(white_square()), "scale 0");
    assert_eq!(rows(&none), []);
}

#[test]
fn the_inner_shadow_lies_over_the_fill_and_under_the_line_and_the_text() {
    // A red line of 6 pt: the silhouette reaches 3 pt past the square, so with 12 pt to the right the shade runs from there to 9 pt in.
    let framed = white_square().cell("LinePattern", "1").cell("LineColor", "#FF0000").cell("LineWeight", &in_points(6.0));
    let pic = one(inner(framed, "#000000", 12.0, 0.0));
    let line = at(&pic, 1.0, 36.0);
    assert!(line[0] > 252 && line[1] < 3 && line[2] < 3, "the line is over the shade: {line:?}");
    assert!(is_black(at(&pic, 6.0, 36.0)), "the shade is over the fill: {:?}", at(&pic, 6.0, 36.0));
    assert!(is_white(at(&pic, 12.0, 36.0)));
    assert_eq!(rows(&pic), []);
    // The text over a shadow that covers all of a white fill: red everywhere but in the letters, which stay black.
    let words = || white_square().row_cell("Character", None, diacraft_doc::RowKey::Ix(0), "Size", "0.3").text("MM");
    let pic = one(inner(words(), "#FF0000", 144.0, 0.0));
    let dark = |p: &Pic| p.r.rgba_premul.chunks(4).filter(|c| c[3] == 255 && c[0] < 40 && c[1] < 40 && c[2] < 40).count();
    let plain = one(words());
    assert!(dark(&plain) > 100, "the letters are there");
    assert!(dark(&pic) * 10 >= dark(&plain) * 9, "and stay over the shade: {} of {}", dark(&pic), dark(&plain));
    assert!(at(&pic, 4.0, 4.0)[0] > 250 && at(&pic, 4.0, 4.0)[1] < 3, "the fill is shaded");
}

#[test]
fn soft_edges_fade_the_inner_shadow_with_the_fill_it_lies_on() {
    // The whole square shaded black (the moved silhouette is far to the right); 4 pt inside the left edge soft edges of 8 pt are at half.
    let pic = one(inner(soft(white_square(), 8.0), "#000000", 144.0, 0.0));
    let p = at(&pic, 4.0, 36.0);
    near(f64::from(p[3]) / 255.0, 0.5, 0.04, "faded");
    assert!(p[0] < 3, "and shaded: {p:?}");
    assert!(is_black(at(&pic, 36.0, 36.0)));
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_shape_with_no_fill_and_no_line_has_no_inner_shadow_and_no_row() {
    // Its silhouette is empty.
    let words = || white_square().cell("FillPattern", "0").text("Words");
    let pic = one(inner(words(), "#000000", 4.0, 4.0));
    same_pixels(&pic, &one(words()), "the text alone");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_sketch_stops_the_inner_shadow() {
    let pic = one(inner(white_square(), "#000000", 4.0, 4.0).cell("SketchEnabled", "1"));
    same_pixels(&pic, &one(white_square()), "no inner shadow under a sketch");
    assert_eq!(rows(&pic), []);
}

#[test]
fn an_outline_of_too_many_pieces_gets_no_inner_shadow_and_says_so() {
    let big = || of_many_pieces(MAX_SILHOUETTE_ELEMENTS + 100);
    let at_72 = |shape: ShapeBuilder| bare(&doc(vec![shape]), 72.0);
    let pic = at_72(inner(big(), "#FF0000", 4.0, 4.0));
    same_pixels(&pic, &at_72(big()), "drawn plain, with no shadow at all");
    assert_eq!(rows(&pic), [(SkipKind::ShadowInner, 1)]);
}

#[test]
fn an_inner_shadow_blur_past_the_spread_bound_is_drawn_narrower_and_said_so() {
    let pic = one(inner(white_square(), "#000000", 4.0, 4.0).cell("ShapeShdwBlur", "10"));
    assert_eq!(rows(&pic), [(SkipKind::ShadowInner, 1)]);
    assert!(at(&pic, 1.0, 36.0)[0] < 245, "it is drawn, narrower: {:?}", at(&pic, 1.0, 36.0));
}

#[test]
fn inner_shadows_past_the_frames_pixel_budget_are_left_out_and_reported() {
    // 90 shapes of 3.5 inches at 200 pixels to the inch: far more layer pixels than one frame holds.
    let mut p = page(4.0, 4.0);
    for i in 1..=90 {
        p = p.shape(inner(rect(i, 0.25, 0.25, 3.5, 3.5).cell("FillForegnd", "#FF0000").cell("LinePattern", "0"), "#000000", 4.0, 4.0));
    }
    let pic = bare_with(&mut untimed(), &base().page(1, p).build(), 200.0);
    let left_out = pic.r.count(SkipKind::ShadowInner);
    assert!((1..90).contains(&left_out), "some of the 90, not none and not all: {left_out}, {:?}", pic.r.skipped);
    assert!(pic.is_red(2.0, 2.0), "every shape is still drawn");
}

#[test]
fn hostile_inner_shadow_cells_do_not_stop_the_frame() {
    for value in ["1.#INF", "-1", "1e300", "-1e300", "NaN", "not a number", "1e-300", "1e18"] {
        for cell in ["ShapeShdwScaleFactor", "ShapeShdwOffsetX", "ShapeShdwOffsetY", "ShapeShdwBlur", "ShdwForegndTrans"] {
            let sb = inner(white_square(), "#000000", 4.0, 4.0).cell(cell, value);
            let pic = bare(&doc(vec![sb]), 100.0);
            assert!(!pic.r.rgba_premul.is_empty(), "{cell} {value}");
            assert!(pic.r.count(SkipKind::Recovered) == 0, "{cell} {value}: {:?}", pic.r.skipped);
            assert_eq!(alpha_at(&pic, 0.4, 1.0), 0.0, "{cell} {value}: nothing outside the shape");
        }
    }
}

#[test]
fn a_black_and_white_preview_draws_the_inner_shadow_in_greys() {
    // The preview is pixels: the colour sheet is drawn and each pixel turned. The printed PDF is given grey paints (`diacraft-pdf`'s `effects` tests).
    let (colour, grey) = previewed(&doc(vec![inner(white_square(), "#FF0000", 4.0, 4.0)]));
    let (without, _) = previewed(&doc(vec![white_square()]));
    assert_ne!(colour.rgba_premul, without.rgba_premul, "the inner shadow is on the sheet");
    assert_eq!(grey.rgba_premul, greys_of(&colour.rgba_premul));
    assert_eq!(grey.count(SkipKind::ShadowInner), 0, "{:?}", grey.skipped);
}

#[test]
fn inner_shadows_are_the_same_on_one_thread_and_on_several() {
    let mut shapes = Vec::new();
    for i in 0..9_u32 {
        let (x, y) = (0.1 + f64::from(i % 3) * 0.6, 0.1 + f64::from(i / 3) * 0.65);
        let sb = rect(i + 1, x, y, 0.4, 0.5).cell("FillForegnd", "#3366CC").cell("LineWeight", "0.02");
        shapes.push(match i % 3 {
            0 => inner(sb, "#000000", 4.0, 4.0),
            1 => inner(sb, "#000000", -6.0, 2.0).cell("ShapeShdwBlur", &in_points(5.0)),
            _ => inner(soft(sb, 4.0), "#880000", 3.0, 3.0).cell("ShapeShdwBlur", &in_points(2.0)),
        });
    }
    let document = doc(shapes);
    let mut single = Renderer::new();
    single.set_parallel(Parallel::SINGLE);
    let one_thread = bare_with(&mut single, &document, 200.0);
    let mut shared = Renderer::new();
    shared.set_parallel(Parallel::eager(4));
    let several = bare_with(&mut shared, &document, 200.0);
    same_pixels(&one_thread, &several, "bands");
    assert_eq!(rows(&one_thread), []);
    assert_eq!(rows(&several), []);
}
