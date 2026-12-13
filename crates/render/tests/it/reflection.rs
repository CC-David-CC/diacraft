//! The reflection (`shape-effects.md`; the REFL and FX rows).
//!
//! The look is DiaCraft's own project rule, so the tests compare alpha and colour at places named in points. They draw with no
//! paper, so a pixel's alpha is what the shape and its effects put there.

use diacraft_render::limits::MAX_SILHOUETTE_ELEMENTS;
use diacraft_render::{Parallel, Renderer, SkipKind};
use diacraft_testkit::build::ShapeBuilder;

use crate::effects::{
    alpha_at, bare, bare_with, doc, glow, greys_of, in_points, near, of_many_pieces, one, previewed, pt, rows, same_pixels, shadow, soft,
};
use crate::pictures::{foreign, picture, png_of};
use crate::support::*;

/// A reflection with these numbers: `ReflectionSize`, `ReflectionTrans`, and the distance and the blur in points.
fn reflected(sb: ShapeBuilder, size: &str, trans: &str, dist_pt: f64, blur_pt: f64) -> ShapeBuilder {
    sb.cell("ReflectionSize", size)
        .cell("ReflectionTrans", trans)
        .cell("ReflectionDist", &in_points(dist_pt))
        .cell("ReflectionBlur", &in_points(blur_pt))
}

/// A black square of 72 pt whose lower-left corner is at (0.5, 1.0), with room below it for the whole of its reflection.
fn high_square() -> ShapeBuilder {
    rect(1, 0.5, 1.0, 1.0, 1.0).cell("FillForegnd", "#000000").cell("LinePattern", "0")
}

/// The alpha `t` points below the horizontal line at height `line` (inches), at `x`: for 0 the first pixel below, else the mean of the pixels either
/// side of the place.
fn below(pic: &Pic, x: f64, line: f64, t: f64) -> f64 {
    let (y, half) = (line - pt(t), 0.5 / pic.ppi);
    if t == 0.0 {
        return alpha_at(pic, x, y - half);
    }
    (alpha_at(pic, x, y - half) + alpha_at(pic, x, y + half)) / 2.0
}

/// A black shape of 100 pt high whose width steps from 24 pt to 48 pt at a height of 7 pt and to 72 pt at 21 pt, its bottom at y = 0.6: the width of
/// the reflection at a depth says which row of the shape it shows.
fn staircase() -> ShapeBuilder {
    let high = pt(100.0);
    let corners = [(24.0, 0.0), (24.0, 7.0), (48.0, 7.0), (48.0, 21.0), (72.0, 21.0), (72.0, 100.0), (0.0, 100.0), (0.0, 0.0)];
    let mut path = vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)])];
    path.extend(corners.map(|(x, y)| ("LineTo", vec![("X", pt(x)), ("Y", pt(y))])));
    geometry_of(shape_at(1, 0.5, 0.6, 1.0, high), path).cell("FillForegnd", "#000000").cell("LinePattern", "0")
}

#[test]
fn a_reflection_mirrors_the_rows_above_the_bottom_and_fades_to_nothing() {
    // Size 0.28, transparency 0.7, distance 0, a shape 100 pt high with its bottom on the line.
    let pic = one(reflected(staircase(), "0.28", "0.7", 0.0, 0.0));
    let x = |points: f64| 0.5 + pt(points);
    near(below(&pic, x(12.0), 0.6, 0.0), 0.3, 0.01, "at the line");
    near(below(&pic, x(12.0), 0.6, 14.0), 0.15, 0.01, "14 pt below");
    assert_eq!(below(&pic, x(12.0), 0.6, 28.5), 0.0, "nothing past 28 pt");
    // The row 14 pt above the bottom is 48 pt wide: it is what shows 14 pt below. A copy that is only moved down would be 72 pt wide there.
    near(below(&pic, x(36.0), 0.6, 14.0), 0.15, 0.01, "within the 48 pt of that row");
    assert_eq!(below(&pic, x(60.0), 0.6, 14.0), 0.0, "past the 48 pt of that row");
    // The row 3 pt above the bottom is 24 pt wide.
    assert_eq!(below(&pic, x(36.0), 0.6, 3.0), 0.0, "past the 24 pt of the lowest step");
    near(below(&pic, x(60.0), 0.6, 24.0), 0.3 * (1.0 - 24.0 / 28.0), 0.01, "the whole width, higher up");
    near(alpha_at(&pic, x(12.0), 0.6 + pt(3.0)), 1.0, 0.005, "the shape itself is as it was");
    assert_eq!(rows(&pic), [], "what is drawn is not reported");
}

#[test]
fn the_reflection_distance_moves_the_whole_reflection_down() {
    // With a distance of 10 pt, the same 10 pt lower.
    let pic = one(reflected(staircase(), "0.28", "0.7", 10.0, 0.0));
    let x = 0.5 + pt(12.0);
    assert_eq!(below(&pic, x, 0.6, 5.0), 0.0, "nothing in the gap");
    near(below(&pic, x, 0.6 - pt(10.0), 0.0), 0.3, 0.01, "at the moved line");
    near(below(&pic, x, 0.6, 24.0), 0.15, 0.01, "14 pt below the moved line");
    assert_eq!(below(&pic, x, 0.6, 38.5), 0.0, "nothing past 28 pt below the moved line");
    near(below(&pic, 0.5 + pt(36.0), 0.6, 24.0), 0.15, 0.01, "still the row 14 pt above the bottom");
    assert_eq!(below(&pic, 0.5 + pt(60.0), 0.6, 24.0), 0.0);
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_turned_shapes_reflection_mirrors_across_a_line_along_the_pages_axes() {
    // Angle 45 degrees. The square turns about its lower-left corner at (1.0, 0.6), which is the bottom of the turned box; the box is
    // 72 pt times the root of 2 high.
    let sb = rect(1, 1.0, 0.6, 1.0, 1.0).cell("FillForegnd", "#000000").cell("LinePattern", "0");
    let pic = one(reflected(sb.cell("Angle", &std::f64::consts::FRAC_PI_4.to_string()), "0.28", "0.7", 0.0, 0.0));
    let reach = 0.28 * 72.0 * std::f64::consts::SQRT_2;
    let want = 0.3 * (1.0 - 14.0 / reach);
    // 14 pt below the corner the mirrored diamond is 28 pt wide.
    for side in [-10.0, 10.0] {
        near(below(&pic, 1.0 + pt(side), 0.6, 14.0), want, 0.01, "inside the mirrored corner");
    }
    for side in [-18.0, 18.0] {
        assert_eq!(below(&pic, 1.0 + pt(side), 0.6, 14.0), 0.0, "outside it");
    }
    assert_eq!(rows(&pic), []);
}

/// Every pixel up to `depth` rows below the line at pixel row `line` is the pixel as far above it, at `alpha` of the depth. `box_px` is the height of
/// the shape's box in pixels; the size of the reflection is 1 and its transparency 0, so that fraction is the whole of the mask. Gives how many of
/// those pixels have ink.
#[track_caller]
fn mirrored_rows(pic: &Pic, line: usize, depth: usize, box_px: f64) -> usize {
    let width = pic.r.width as usize;
    let alpha = |col: usize, row: usize| i32::from(pic.r.rgba_premul[(row * width + col) * 4 + 3]);
    let mut inked = 0;
    for d in 0..depth {
        let mask = 1.0 - (d as f64 + 0.5) / box_px;
        for col in 0..width {
            let (got, above) = (alpha(col, line + d), alpha(col, line - 1 - d));
            let want = (f64::from(above) * mask).round() as i32;
            assert!((got - want).abs() <= 6, "column {col}, depth {d}: {got}, wanted {want} from {above}");
            inked += usize::from(got > 40);
        }
    }
    inked
}

#[test]
fn the_text_is_reflected_though_nothing_else_of_a_text_block_is() {
    // Text is in the mirrored drawing. A text block's reflection draws its text.
    let words = || {
        rect(1, 0.5, 0.5, 1.0, 1.0)
            .cell("FillPattern", "0")
            .cell("LinePattern", "0")
            .cell("VerticalAlign", "2")
            .row_cell("Character", None, diacraft_doc::RowKey::Ix(0), "Size", "0.3")
            .text("Agm")
    };
    let plain = bare(&doc(vec![words()]), 144.0);
    let pic = bare(&doc(vec![reflected(words(), "1", "0", 0.0, 0.0)]), 144.0);
    // The line is 0.5 in above the page's foot, 216 pixels down; the box is 144 pixels high.
    assert!(mirrored_rows(&pic, 216, 72, 144.0) > 100, "the words' mirror image is there");
    let foot = |p: &Pic| p.r.rgba_premul[216 * p.r.width as usize * 4..].iter().filter(|b| **b != 0).count();
    assert_eq!(foot(&plain), 0, "without a reflection nothing is below the line");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_picture_and_a_line_are_reflected_with_their_own_colours() {
    // The fill, picture and line are in the mirrored drawing. A picture red above and blue below, 0.9 in high with its bottom at y = 1.
    let two = png_of(2, 2, |_, y| if y == 0 { [255, 0, 0, 255] } else { [0, 0, 255, 255] });
    let pic = one(reflected(picture(0.5, 1.0, 1.0, 0.9, foreign("Bitmap", "image/png", two)), "1", "0", 0.0, 0.0));
    let at = |t: f64| pic.at(1.0, 1.0 - pt(t));
    let near_line = at(5.0);
    assert!(near_line[2] > 180 && near_line[0] < 20, "the picture's lower part is nearest the line: {near_line:?}");
    let far = at(55.0);
    assert!(far[0] > 20 && far[2] < 5, "its upper part is farther: {far:?}");
    assert_eq!(rows(&pic), []);
    // A shape with no fill and a red line of 6 pt: the sides of the line are mirrored, and the inside stays empty.
    let framed = high_square().cell("FillPattern", "0").cell("LinePattern", "1").cell("LineColor", "#FF0000").cell("LineWeight", &in_points(6.0));
    let pic = one(reflected(framed, "1", "0", 0.0, 0.0));
    let side = pic.at(0.5, 1.0 - pt(20.0));
    assert!(side[0] > 150 && side[1] < 20 && side[2] < 20, "the left side, red: {side:?}");
    near(f64::from(side[3]) / 255.0, 1.0 - 20.0 / 72.0, 0.02, "faded as its depth says");
    assert_eq!(alpha_at(&pic, 1.0, 1.0 - pt(20.0)), 0.0, "nothing inside the frame");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_reflection_blur_is_a_gaussian_of_the_cell_over_one_and_a_half() {
    // A blur of 3 pt is a deviation of 2 pt. 36 pt down, the mask is at half.
    let sharp = one(reflected(high_square(), "1", "0", 0.0, 0.0));
    near(alpha_at(&sharp, 1.5 - pt(0.5), 1.0 - pt(36.0)), 0.5, 0.01, "inside the sharp edge");
    assert_eq!(alpha_at(&sharp, 1.5 + pt(0.5), 1.0 - pt(36.0)), 0.0, "outside it");
    let blurred = one(reflected(high_square(), "1", "0", 0.0, 3.0));
    near(below(&blurred, 1.5, 1.0, 36.0), 0.25, 0.02, "half of it on the edge");
    near(below(&blurred, 1.5 + pt(2.0), 1.0, 36.0), 0.5 * 0.1587, 0.02, "one deviation out");
    near(below(&blurred, 1.5 - pt(12.0), 1.0, 36.0), 0.5, 0.01, "well inside");
    near(alpha_at(&blurred, 1.5 - pt(0.5), 1.0 + pt(36.0)), 1.0, 0.005, "the shape itself is sharp");
    assert_eq!(rows(&blurred), []);
}

#[test]
fn the_reflection_is_behind_the_shadow_the_glow_and_the_shape() {
    // From the back reflection, shadow, glow, shape. A shadow 7.2 pt straight down, a red glow of 6 pt, a whole reflection.
    let sb = shadow(glow(high_square(), 6.0, "#FF0000", "0"), "#0000FF").cell("ShapeShdwOffsetX", "0");
    let pic = one(reflected(sb, "1", "0", 0.0, 0.0));
    let at = |t: f64| pic.at(1.0, 1.0 - pt(t));
    let p = at(0.5);
    assert!(p[0] > 200 && p[2] < 55 && p[3] > 250, "the glow is over the shadow and the reflection: {p:?}");
    let q = at(6.5);
    assert!(q[2] > 240 && q[0] < 12 && q[3] == 255, "the shadow is over the reflection: {q:?}");
    let r = at(20.0);
    assert!(r[0] < 3 && r[2] < 3 && (170..=196).contains(&r[3]), "past the shadow the reflection shows: {r:?}");
    let s = pic.at(1.0, 1.0 + pt(1.0));
    assert!(s[0] < 3 && s[2] < 3 && s[3] == 255, "the shape is in front: {s:?}");
    assert_eq!(rows(&pic), []);
}

#[test]
fn the_reflection_of_soft_edges_has_them_too() {
    // The reflection mirrors the shape as it is seen. 36 pt down the mask is at half, and 4 pt inside the side the soft edge is at half.
    let pic = one(reflected(soft(high_square(), 8.0), "1", "0", 0.0, 0.0));
    near(below(&pic, 1.5 - pt(4.0), 1.0, 36.0), 0.25, 0.03, "both fades");
    near(below(&pic, 1.0, 1.0, 36.0), 0.5, 0.01, "the middle");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_reflection_that_shows_nothing_is_not_drawn_and_not_reported() {
    let plain = one(high_square());
    for (size, trans) in [("0", "0"), ("-1", "0"), ("0.5", "1")] {
        let pic = one(reflected(high_square(), size, trans, 0.0, 0.0));
        same_pixels(&pic, &plain, size);
        assert_eq!(rows(&pic), [], "size {size}, transparency {trans}");
    }
}

#[test]
fn a_sketch_stops_the_reflection_and_a_bevel_does_not() {
    // This sketch moves nothing (no change is held), and what it stops is no skip.
    let plain = one(high_square());
    let sketched = one(reflected(high_square(), "1", "0", 0.0, 0.0).cell("SketchEnabled", "1"));
    same_pixels(&sketched, &plain, "no reflection under a sketch");
    assert_eq!(rows(&sketched), []);
    let bevelled = one(reflected(high_square(), "1", "0", 0.0, 0.0).cell("BevelTopType", "1"));
    near(below(&bevelled, 1.0, 1.0, 36.0), 0.5, 0.01, "the reflection is there");
    assert_eq!(rows(&bevelled), [], "a bevel with no size is the flat shape");
}

#[test]
fn a_group_with_no_drawing_of_its_own_gives_one_row_for_its_reflection() {
    // A group made with Group has no outline of its own.
    let group =
        || shape_at(10, 0.5, 1.0, 1.0, 1.0).group().child(rect(11, 0.0, 0.0, 1.0, 1.0).cell("FillForegnd", "#000000").cell("LinePattern", "0"));
    let pic = one(reflected(group(), "1", "0", 0.0, 0.0));
    same_pixels(&pic, &one(group()), "nothing is drawn for the group's own reflection");
    assert_eq!(rows(&pic), [(SkipKind::Reflection, 1)]);
}

#[test]
fn an_outline_of_too_many_pieces_gets_no_reflection_and_says_so() {
    let big = || of_many_pieces(MAX_SILHOUETTE_ELEMENTS + 100);
    let at_72 = |shape: ShapeBuilder| bare(&doc(vec![shape]), 72.0);
    let pic = at_72(reflected(big(), "1", "0", 0.0, 0.0));
    same_pixels(&pic, &at_72(big()), "drawn plain");
    assert_eq!(rows(&pic), [(SkipKind::Reflection, 1)]);
}

#[test]
fn a_reflection_blur_past_the_spread_bound_is_drawn_narrower_and_said_so() {
    // A blur of 100 pt at 360 pixels to the inch is a deviation of 333 pixels, whose reach is far past the bound of 320.
    let pic = bare(&doc(vec![reflected(high_square(), "1", "0", 0.0, 100.0)]), 360.0);
    assert_eq!(rows(&pic), [(SkipKind::Reflection, 1)]);
    assert!(alpha_at(&pic, 1.0, 1.0 - pt(20.0)) > 0.05, "it is drawn, narrower");
}

#[test]
fn reflections_past_the_frames_pixel_budget_are_left_out_and_reported() {
    // 90 blurred reflections of shapes 3.5 by 1.9 inches at 200 pixels to the inch: more layer pixels than one frame holds.
    let mut p = page(4.0, 4.0);
    for i in 1..=90 {
        p = p.shape(reflected(rect(i, 0.25, 2.0, 3.5, 1.9).cell("FillForegnd", "#FF0000"), "1", "0", 0.0, 3.0));
    }
    let pic = bare_with(&mut untimed(), &base().page(1, p).build(), 200.0);
    let left_out = pic.r.count(SkipKind::Reflection);
    assert!((1..90).contains(&left_out), "some of the 90, not none and not all: {left_out}, {:?}", pic.r.skipped);
    assert!(pic.is_red(2.0, 3.0), "every shape is still drawn");
}

#[test]
fn hostile_reflection_cells_do_not_stop_the_frame() {
    for value in ["1.#INF", "-1", "1e300", "-1e300", "NaN", "not a number", "1e-300", "1e18"] {
        for cell in ["ReflectionSize", "ReflectionTrans", "ReflectionDist", "ReflectionBlur"] {
            let sb = reflected(high_square(), "1", "0", 0.0, 0.0).cell(cell, value);
            let pic = bare(&doc(vec![sb]), 100.0);
            assert!(!pic.r.rgba_premul.is_empty(), "{cell} {value}");
            assert!(pic.r.count(SkipKind::Recovered) == 0, "{cell} {value}: {:?}", pic.r.skipped);
        }
    }
    // A shape of no height has no reflection to draw, and one far outside any page is refused in words, not drawn and not a failure.
    for sb in [rect(1, 0.5, 1.0, 1.0, 0.0), rect(1, 0.5, 1.0e200, 1.0, 1.0), rect(1, 0.5, 1.0, 1.0e200, 1.0e200)] {
        let pic = bare(&doc(vec![reflected(sb, "1", "0", 0.0, 3.0)]), 100.0);
        assert!(pic.r.count(SkipKind::Recovered) == 0, "{:?}", pic.r.skipped);
    }
}

#[test]
fn a_black_and_white_preview_draws_the_reflection_in_greys() {
    // The preview is pixels: the colour sheet is drawn and each pixel turned. The printed PDF is given grey paints (`diacraft-pdf`'s `effects` tests).
    let red = || rect(1, 0.5, 1.0, 1.0, 1.0).cell("FillForegnd", "#FF0000").cell("LinePattern", "0");
    let (colour, grey) = previewed(&doc(vec![reflected(red(), "1", "0", 0.0, 0.0)]));
    let (without, _) = previewed(&doc(vec![red()]));
    assert_ne!(colour.rgba_premul, without.rgba_premul, "the reflection is on the sheet");
    assert_eq!(grey.rgba_premul, greys_of(&colour.rgba_premul));
    assert_eq!(grey.count(SkipKind::Reflection), 0, "{:?}", grey.skipped);
}

#[test]
fn a_reflection_is_the_same_on_one_thread_and_on_several() {
    let mut shapes = Vec::new();
    for i in 0..9_u32 {
        let (x, y) = (0.1 + f64::from(i % 3) * 0.6, 0.5 + f64::from(i / 3) * 0.45);
        let sb = rect(i + 1, x, y, 0.4, 0.3).cell("FillForegnd", "#3366CC").cell("LineWeight", "0.02");
        shapes.push(match i % 3 {
            0 => reflected(sb, "1", "0.3", 2.0, 0.0),
            1 => reflected(sb, "0.8", "0", 0.0, 4.0),
            _ => reflected(soft(sb.text("Ab"), 4.0), "1", "0", 0.0, 1.0),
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

#[test]
fn the_page_shows_a_reflection_when_only_it_is_in_view() {
    // The view holds the part of the page below the shape: the shape itself is above it.
    let document = doc(vec![reflected(high_square(), "1", "0", 0.0, 0.0)]);
    let whole = bare(&document, 72.0);
    let view = diacraft_render::View::fit_page(&document, 1, 72.0).expect("a view");
    let mut lower = view;
    lower.height = 60;
    lower.to_px = kurbo::Affine::translate((0.0, -84.0)) * view.to_px;
    let mut renderer = Renderer::new();
    renderer.set_paper(None);
    let part = renderer.render(&document, 1, &lower);
    let width = part.width as usize;
    let same = &whole.r.rgba_premul[84 * width * 4..144 * width * 4];
    assert!(part.rgba_premul.len() == same.len() && part.rgba_premul.iter().zip(same).all(|(a, b)| a.abs_diff(*b) <= 1), "that part of the page");
    assert!(part.rgba_premul.iter().any(|b| *b != 0));
}
