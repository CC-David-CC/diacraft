//! Glow and soft edges, and the report rows of what is not drawn (`shape-effects.md`; the FX, GLOW and SOFT rows).
//!
//! The looks are DiaCraft's own project rules, so the tests compare alpha and colour at places named in points, with the
//! tolerances their vectors give. Most draw with no paper, so a pixel's alpha is what the shape and its effects put there.

use diacraft_doc::Document;
use diacraft_render::limits::MAX_SILHOUETTE_ELEMENTS;
use diacraft_render::print::{PrintColor, plan_job};
use diacraft_render::{Parallel, Rendered, Renderer, SkipKind, View};
use diacraft_testkit::build::{DocBuilder, ShapeBuilder};

use crate::pictures::{foreign, picture, png_of};
use crate::support::*;

/// Points to inches.
pub(crate) fn pt(v: f64) -> f64 {
    v / 72.0
}

pub(crate) fn in_points(v: f64) -> String {
    pt(v).to_string()
}

/// Ten pixels to the point: fine enough that a sample is within a twentieth of a point of the place named.
pub(crate) const FINE: f64 = 720.0;

/// A black square of 72 pt with its lower-left corner at (0.5, 0.5): its right edge is at x = 1.5 and the middle of that edge at y = 1.
pub(crate) fn square() -> ShapeBuilder {
    rect(1, 0.5, 0.5, 1.0, 1.0).cell("FillForegnd", "#000000").cell("LinePattern", "0")
}

/// The same square with a fill nothing of which shows: its silhouette is still the square, so only the effects put ink anywhere.
fn unseen_square() -> ShapeBuilder {
    square().cell("FillForegndTrans", "1")
}

pub(crate) fn glow(sb: ShapeBuilder, size_pt: f64, colour: &str, trans: &str) -> ShapeBuilder {
    sb.cell("GlowSize", &in_points(size_pt)).cell("GlowColor", colour).cell("GlowColorTrans", trans)
}

pub(crate) fn soft(sb: ShapeBuilder, size_pt: f64) -> ShapeBuilder {
    sb.cell("SoftEdgesSize", &in_points(size_pt))
}

pub(crate) fn shadow(sb: ShapeBuilder, colour: &str) -> ShapeBuilder {
    sb.cell("ShdwPattern", "1")
        .cell("ShapeShdwType", "1")
        .cell("ShapeShdwOffsetX", "0.1")
        .cell("ShapeShdwOffsetY", "-0.1")
        .cell("ShdwForegnd", colour)
}

/// A page of 2 by 2 inches.
fn doc_of(builder: DocBuilder, shapes: Vec<ShapeBuilder>) -> Document {
    let mut p = page(2.0, 2.0);
    for s in shapes {
        p = p.shape(s);
    }
    builder.page(1, p).build()
}

pub(crate) fn doc(shapes: Vec<ShapeBuilder>) -> Document {
    doc_of(base(), shapes)
}

pub(crate) fn bare_with(renderer: &mut Renderer, doc: &Document, ppi: f64) -> Pic {
    renderer.set_paper(None);
    let view = View::fit_page(doc, 1, ppi).expect("the page has a size");
    let r = renderer.render(doc, 1, &view);
    let page_h = f64::from(view.height) / ppi;
    Pic { r, ppi, page_h }
}

pub(crate) fn bare(doc: &Document, ppi: f64) -> Pic {
    bare_with(&mut Renderer::new(), doc, ppi)
}

pub(crate) fn one(shape: ShapeBuilder) -> Pic {
    bare(&doc(vec![shape]), FINE)
}

pub(crate) fn alpha_at(pic: &Pic, x: f64, y: f64) -> f64 {
    f64::from(pic.at(x, y)[3]) / 255.0
}

/// The alpha `out` points to the right of the square's right edge, at the middle of that edge: for 0 the first pixel outside, else the mean of
/// the pixels either side of the place.
fn beyond(pic: &Pic, out: f64) -> f64 {
    let (x, half) = (1.5 + pt(out), 0.5 / pic.ppi);
    if out == 0.0 {
        return alpha_at(pic, x + half, 1.0);
    }
    (alpha_at(pic, x - half, 1.0) + alpha_at(pic, x + half, 1.0)) / 2.0
}

/// The alpha `within` points inside the right edge: for 0 the first pixel inside.
fn inside(pic: &Pic, within: f64) -> f64 {
    let (x, half) = (1.5 - pt(within), 0.5 / pic.ppi);
    if within == 0.0 {
        return alpha_at(pic, x - half, 1.0);
    }
    (alpha_at(pic, x - half, 1.0) + alpha_at(pic, x + half, 1.0)) / 2.0
}

#[track_caller]
pub(crate) fn near(got: f64, want: f64, tolerance: f64, what: &str) {
    assert!((got - want).abs() <= tolerance, "{what}: {got:.4}, wanted {want} within {tolerance}");
}

#[track_caller]
pub(crate) fn same_pixels(a: &Pic, b: &Pic, what: &str) {
    assert_eq!((a.r.width, a.r.height), (b.r.width, b.r.height));
    let different = a.r.rgba_premul.iter().zip(&b.r.rgba_premul).filter(|(x, y)| x != y).count();
    assert_eq!(different, 0, "{what}: {different} bytes differ");
}

/// The first sheet of a print of `document` as the Print view's preview draws it: in colour, then in black and white.
pub(crate) fn previewed(document: &Document) -> (Rendered, Rendered) {
    let sheet = plan_job(document, &[1]).expect("plans").sheet(0).map(|(_, s)| s.clone()).expect("a sheet");
    let mut renderer = Renderer::new();
    let colour = renderer.render_sheet(document, &sheet, 72.0);
    renderer.set_print_color(PrintColor::Grayscale);
    (colour, renderer.render_sheet(document, &sheet, 72.0))
}

/// Every pixel as the grey of its luma, alpha kept.
pub(crate) fn greys_of(rgba: &[u8]) -> Vec<u8> {
    let grey = |p: &[u8; 4]| {
        let y = diacraft_color::luma(p[0], p[1], p[2]);
        [y, y, y, p[3]]
    };
    rgba.as_chunks::<4>().0.iter().flat_map(grey).collect()
}

/// The kinds of the report, each with its count.
pub(crate) fn rows(pic: &Pic) -> Vec<(SkipKind, usize)> {
    pic.r.skipped.iter().map(|s| (s.kind, s.count)).collect()
}

#[test]
fn a_glow_fades_from_the_edge_to_nothing_one_size_out() {
    // A 72 pt square, GlowSize 4 pt, black at transparency 0.6.
    let pic = one(glow(unseen_square(), 4.0, "#000000", "0.6"));
    near(beyond(&pic, 0.0), 0.39, 0.02, "at the edge");
    near(beyond(&pic, 2.0), 0.20, 0.02, "2 pt out");
    assert!(beyond(&pic, 4.0) < 0.01, "4 pt out: {}", beyond(&pic, 4.0));
    // The glow is outside the silhouette only, though nothing of the fill hides it.
    assert_eq!(inside(&pic, 0.0), 0.0, "the first pixel inside");
    assert_eq!(alpha_at(&pic, 1.0, 1.0), 0.0, "the middle");
    assert_eq!(rows(&pic), [], "what is drawn is not reported");
}

#[test]
fn soft_edges_fade_the_shape_inward_over_their_size() {
    // A black 72 pt square with SoftEdgesSize 8 pt.
    let pic = one(soft(square(), 8.0));
    near(inside(&pic, 0.0), 0.02, 0.02, "at the edge");
    near(inside(&pic, 4.0), 0.5, 0.03, "4 pt in");
    near(inside(&pic, 8.0), 0.98, 0.02, "8 pt in");
    near(alpha_at(&pic, 1.0, 1.0), 1.0, 0.005, "the middle");
    assert_eq!(beyond(&pic, 0.0), 0.0, "nothing is painted past the edge");
    let p = pic.at(1.5 - pt(4.0), 1.0);
    assert!(p[0] < 3 && p[1] < 3 && p[2] < 3, "it is the shape's own black that fades: {p:?}");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_bevel_or_a_3d_turn_hides_the_soft_edges_and_says_nothing_of_them() {
    // The second half.
    let hard = one(square());
    // A parallel turn with no angle, or a perspective one with no field of view, is drawn as the flat shape it is: it still hides the soft edges,
    // and there is nothing to say of it. A bevel with no width or height is the flat shape too.
    type Said = &'static [(SkipKind, usize)];
    let cases: [(&str, &str, Said); 4] =
        [("BevelTopType", "1", &[]), ("BevelBottomType", "1", &[]), ("RotationType", "1", &[]), ("RotationType", "2", &[])];
    for (cell, value, said) in cases {
        let pic = one(soft(square(), 10.0).cell(cell, value));
        near(inside(&pic, 0.0), 1.0, 0.005, cell);
        same_pixels(&pic, &hard, cell);
        assert_eq!(rows(&pic), said, "{cell} {value}: no row for the soft edges, one for what is not drawn that hides them");
    }
    let pic = one(soft(square(), 10.0).cell("BevelTopType", "0"));
    near(inside(&pic, 5.0), 0.5, 0.03, "with the type 0 the soft edge is drawn");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_bevel_with_no_size_is_the_flat_shape_and_gives_no_row() {
    // The bevel is drawn now (`bevels.rs`); one with no width and height has nothing to draw.
    let pic = one(square().cell("BevelTopType", "5"));
    same_pixels(&pic, &one(square()), "flat");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_bevel_of_no_size_and_a_3d_turn_of_nothing_say_nothing_and_the_reflection_under_them_is_drawn() {
    let pic = one(square().cell("ReflectionSize", "0.4").cell("RotationType", "2").cell("BevelBottomType", "3"));
    assert!(alpha_at(&pic, 1.0, 0.45) > 0.8, "the reflection is below the square");
    let mut kinds = rows(&pic);
    kinds.sort_by_key(|(kind, _)| format!("{kind:?}"));
    assert_eq!(kinds, [], "a perspective turn with no field of view is the flat shape, and a bevel with no size is none: nothing to say");
}

#[test]
fn an_effect_that_is_not_active_draws_nothing_and_is_not_reported() {
    // And the zero of every size.
    let plain = one(square());
    let quiet = square()
        .cell("GlowSize", "0")
        .cell("GlowColor", "#FF0000")
        .cell("SoftEdgesSize", "0")
        .cell("ReflectionSize", "0")
        .cell("BevelTopType", "0")
        .cell("BevelBottomType", "0")
        .cell("BevelTopWidth", &in_points(6.0))
        .cell("BevelLightingType", "1")
        .cell("BevelMaterialType", "2")
        .cell("RotationType", "0")
        .cell("SketchEnabled", "0");
    let pic = one(quiet);
    same_pixels(&pic, &plain, "nothing is active");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_sketch_stands_alone() {
    // While a sketch is active no other set draws, the shadow among them, and that is no skip. This sketch moves
    // nothing (no change is held), so the square is as it was; `sketch_draw.rs` has the ones that do.
    let both = |sketch: &str| one(shadow(glow(square(), 5.0, "#FF0000", "0"), "#0000FF").cell("SketchEnabled", sketch));
    let sketched = both("1");
    same_pixels(&sketched, &one(square()), "neither glow nor shadow");
    assert_eq!(rows(&sketched), []);
    let plain = both("0");
    assert!(beyond(&plain, 1.0) > 0.9, "the glow and the shadow are both there: {}", beyond(&plain, 1.0));
    assert_eq!(rows(&plain), []);
}

#[test]
fn the_glow_is_over_the_shadow_and_under_the_shape() {
    // Back to front shadow, glow, shape. The shadow covers x 0.6 to 1.6; half a point right of the edge the glow is all but whole.
    let pic = one(shadow(glow(square(), 6.0, "#FF0000", "0"), "#0000FF"));
    let p = pic.at(1.5 + pt(0.5), 1.0);
    assert!(p[0] > 200 && p[2] < 55 && p[3] > 250, "red over blue: {p:?}");
    let q = pic.at(1.5 - pt(1.0), 1.0);
    assert!(q[0] < 3 && q[2] < 3 && q[3] == 255, "the shape is in front: {q:?}");
    let r = pic.at(1.5 + pt(6.5), 1.0);
    assert!(r[2] > 200 && r[0] < 30, "past the glow's reach the shadow shows: {r:?}");
}

#[test]
fn the_glow_size_is_in_inches_and_is_cut_at_150_points() {
    // 0.0694444 in is 5 pt, so the band is half gone 2.5 pt out.
    let pic = one(unseen_square().cell("GlowSize", "0.0694444").cell("GlowColor", "#000000").cell("GlowColorTrans", "0"));
    near(beyond(&pic, 2.5), 0.5, 0.03, "half a size out");
    // 3 inches is past the range: 150 pt is drawn, so the band is half gone 75 pt out, on a page with room for it at a point a pixel.
    let sb = rect(1, 2.5, 2.5, 1.0, 1.0).cell("FillForegndTrans", "1").cell("LinePattern", "0");
    let p = page(6.0, 6.0).shape(sb.cell("GlowSize", "3").cell("GlowColor", "#000000").cell("GlowColorTrans", "0"));
    let pic = bare(&base().page(1, p).build(), 72.0);
    near(alpha_at(&pic, 3.5 + pt(75.5), 3.0), 0.5, 0.04, "75 pt out");
    assert_eq!(rows(&pic), []);
}

#[test]
fn the_glow_takes_its_colour_and_a_root_colour_of_1_is_white() {
    let pic = one(glow(unseen_square(), 3.0, "#336699", "0"));
    let p = pic.at(1.5 + 0.5 / FINE, 1.0);
    let straight = |c: u8| f64::from(c) * 255.0 / f64::from(p[3]);
    near(straight(p[0]), f64::from(0x33_u8), 4.0, "red");
    near(straight(p[1]), f64::from(0x66_u8), 4.0, "green");
    near(straight(p[2]), f64::from(0x99_u8), 4.0, "blue");
    let rooted = base().root(|r| r.cell("GlowColor", "1").cell("GlowColorTrans", "0"));
    let pic = bare(&doc_of(rooted, vec![unseen_square().cell("GlowSize", &in_points(3.0))]), FINE);
    let p = pic.at(1.5 + 0.5 / FINE, 1.0);
    assert!(p[3] > 240 && p[0] > 240 && p[1] > 240 && p[2] > 240, "white, not black: {p:?}");
}

#[test]
fn the_glow_transparency_is_a_transparency_and_at_1_there_is_no_band_and_no_row() {
    let at_edge = |trans: &str| one(glow(unseen_square(), 8.0, "#000000", trans));
    let (full, quarter) = (at_edge("0"), at_edge("0.25"));
    near(beyond(&quarter, 0.0) / beyond(&full, 0.0), 0.75, 0.02, "a quarter transparent");
    let none = at_edge("1");
    assert!(none.r.rgba_premul.iter().all(|b| *b == 0), "no band");
    assert_eq!(rows(&none), []);
}

#[test]
fn the_soft_edge_size_is_in_inches() {
    let sharp = one(square().cell("SoftEdgesSize", "0"));
    near(inside(&sharp, 0.0), 1.0, 0.005, "sharp");
    assert_eq!(rows(&sharp), []);
    let pic = one(square().cell("SoftEdgesSize", "0.0694444"));
    near(inside(&pic, 2.5), 0.5, 0.03, "half way into 5 pt");
}

#[test]
fn a_text_block_with_effects_draws_nothing_for_them() {
    // No fill and no line is an empty silhouette; the text is outside it.
    let text = || rect(1, 0.5, 0.5, 1.0, 1.0).cell("FillPattern", "0").cell("LinePattern", "0").text("Block of text");
    let plain = one(text());
    assert!(plain.r.rgba_premul.iter().any(|b| *b != 0), "the text is there");
    let pic = one(soft(glow(shadow(text(), "#0000FF"), 8.0, "#FF0000", "0"), 8.0));
    same_pixels(&pic, &plain, "the text alone");
    assert_eq!(rows(&pic), []);
}

#[test]
fn soft_edges_leave_the_text_whole() {
    // The fill, picture and line fade; the text does not. Soft edges of 100 pt on a 72 pt square fade the whole fill away
    // (a part narrower than the size goes). At 144 pixels to the inch, where a size of 100 pt is within the bound of a blur's spread.
    let text = || rect(1, 0.5, 0.5, 1.0, 1.0).cell("FillForegnd", "#FFFFFF").cell("LinePattern", "0").text("MMMM");
    let at_144 = |shape: ShapeBuilder| bare(&doc(vec![shape]), 144.0);
    let pic = at_144(soft(text(), 100.0));
    let alone = at_144(text().cell("FillPattern", "0"));
    same_pixels(&pic, &alone, "only the text is left");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_line_glows_along_its_stroke() {
    // A 1-D silhouette is the stroke with its ends.
    let line = || {
        with_geometry(shape_at(1, 0.5, 1.0, 1.0, 0.0), &[("MoveTo", &[("X", 0.0), ("Y", 0.0)]), ("LineTo", &[("X", 1.0), ("Y", 0.0)])])
            .cell("LinePattern", "1")
            .cell("LineWeight", &in_points(2.0))
            .cell("LineColor", "#000000")
    };
    let pic = one(glow(line(), 6.0, "#FF0000", "0"));
    // The stroke reaches 1 pt each side; the glow grows it by 3 pt and is half gone there, 4 pt from the line.
    let p = pic.at(1.0, 1.0 + pt(1.5));
    assert!(p[0] > 230 && p[1] < 20 && p[3] > 230, "red just outside the stroke: {p:?}");
    near(alpha_at(&pic, 1.0, 1.0 + pt(4.05)), 0.5, 0.04, "half way out");
    assert_eq!(alpha_at(&pic, 1.0, 1.0 + pt(9.0)), 0.0);
    assert!(pic.is_dark(1.0, 1.0), "the line is in front");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_picture_glows_and_fades_as_a_filled_shape_does() {
    // The picture's visible part is part of the silhouette, whatever its alpha.
    let black = || picture(0.5, 0.5, 1.0, 1.0, foreign("Bitmap", "image/png", png_of(4, 4, |_, _| [0, 0, 0, 255])));
    let pic = one(soft(black(), 8.0));
    near(inside(&pic, 4.0), 0.5, 0.03, "the picture fades");
    near(inside(&pic, 0.0), 0.02, 0.02, "to nothing at the edge");
    let pic = one(glow(black(), 6.0, "#FF0000", "0"));
    near(beyond(&pic, 3.0), 0.5, 0.04, "and glows");
    assert!(pic.is_dark(1.0, 1.0), "the picture is in front");
    assert_eq!(rows(&pic), []);
}

#[test]
fn the_frame_is_the_same_on_one_thread_and_on_several() {
    // A glow and soft edges that cross the bands a frame is rasterised in.
    let mut shapes = Vec::new();
    for i in 0..12_u32 {
        let (x, y) = (0.1 + f64::from(i % 3) * 0.6, 0.1 + f64::from(i / 3) * 0.45);
        let sb = rect(i + 1, x, y, 0.4, 0.3).cell("FillForegnd", "#3366CC").cell("LineWeight", "0.02");
        shapes.push(match i % 3 {
            0 => glow(sb, 7.0, "#FF8800", "0.3"),
            1 => soft(sb, 9.0),
            _ => shadow(soft(glow(sb, 5.0, "#00AA00", "0"), 4.0), "#888888"),
        });
    }
    let doc = doc(shapes);
    let mut single = Renderer::new();
    single.set_parallel(Parallel::SINGLE);
    let one_thread = bare_with(&mut single, &doc, 200.0);
    let mut shared = Renderer::new();
    shared.set_parallel(Parallel::eager(4));
    let several = bare_with(&mut shared, &doc, 200.0);
    same_pixels(&one_thread, &several, "bands");
    assert_eq!(rows(&one_thread), []);
    assert_eq!(rows(&several), []);
}

#[test]
fn glows_past_the_frames_pixel_budget_are_left_out_and_reported() {
    // 90 shapes of 3 inches, each with a glow of 20 pt, at 200 pixels to the inch: far more layer pixels than one frame holds.
    let shapes: Vec<_> = (1..=90).map(|i| glow(rect(i, 0.5, 0.5, 3.0, 3.0).cell("FillForegnd", "#FF0000"), 20.0, "#0000FF", "0")).collect();
    let mut p = page(4.0, 4.0);
    for s in shapes {
        p = p.shape(s);
    }
    let pic = bare_with(&mut untimed(), &base().page(1, p).build(), 200.0);
    let left_out = pic.r.count(SkipKind::Glow);
    assert!((1..90).contains(&left_out), "some of the 90, not none and not all: {left_out}, {:?}", pic.r.skipped);
    assert!(pic.is_red(2.0, 2.0), "every shape is still drawn");
}

#[test]
fn hostile_effect_cells_do_not_stop_the_frame() {
    for value in ["1.#INF", "-1", "1e300", "-1e300", "NaN", "not a number", "1e-300"] {
        let sb = square()
            .cell("GlowSize", value)
            .cell("GlowColorTrans", value)
            .cell("SoftEdgesSize", value)
            .cell("ReflectionSize", value)
            .cell("BevelTopType", value)
            .cell("RotationType", value);
        let pic = bare(&doc(vec![sb]), 100.0);
        assert!(!pic.r.rgba_premul.is_empty(), "{value}");
    }
}

#[test]
fn a_group_made_with_group_draws_no_glow_or_soft_edge_of_its_own_and_says_so() {
    // The effect commands write a group's own sheet, and a group made with Group has no geometry of its own. Its members' outline is
    // not taken for it.
    let group =
        || shape_at(10, 0.5, 0.5, 1.0, 1.0).group().child(rect(11, 0.0, 0.0, 1.0, 1.0).cell("FillForegnd", "#000000").cell("LinePattern", "0"));
    let plain = one(group());
    near(alpha_at(&plain, 1.0, 1.0), 1.0, 0.005, "the member is drawn");
    for (shape, kind) in [(glow(group(), 4.0, "#000000", "0"), SkipKind::Glow), (soft(group(), 8.0), SkipKind::SoftEdges)] {
        let pic = one(shape);
        same_pixels(&pic, &plain, "nothing is drawn for the group's own effect");
        assert_eq!(rows(&pic), [(kind, 1)]);
    }
    // A sketch stands alone, and a bevel hides the soft edges: then there is nothing of them to say.
    assert_eq!(rows(&one(glow(group(), 4.0, "#000000", "0").cell("SketchEnabled", "1"))), []);
    assert_eq!(rows(&one(soft(group(), 8.0).cell("BevelTopType", "1"))), []);
}

/// A square of 72 pt as [`square`] is, whose lower side is cut into `n` pieces.
pub(crate) fn of_many_pieces(n: usize) -> ShapeBuilder {
    let mut rows = vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)])];
    rows.extend((1..=n).map(|i| ("LineTo", vec![("X", i as f64 / n as f64), ("Y", 0.0)])));
    rows.extend([(1.0, 1.0), (0.0, 1.0), (0.0, 0.0)].map(|(x, y)| ("LineTo", vec![("X", x), ("Y", y)])));
    geometry_of(shape_at(1, 0.5, 0.5, 1.0, 1.0), rows).cell("FillForegnd", "#000000").cell("LinePattern", "0")
}

#[test]
fn an_outline_of_too_many_pieces_gets_no_glow_or_soft_edges_and_says_so() {
    // The silhouette is stroked and, for soft edges, united and shrunk: its pieces are bounded before any of that is done.
    let big = || of_many_pieces(MAX_SILHOUETTE_ELEMENTS + 100);
    let at_72 = |shape: ShapeBuilder| bare(&doc(vec![shape]), 72.0);
    let plain = at_72(big());
    for (shape, kind) in [(glow(big(), 4.0, "#000000", "0"), SkipKind::Glow), (soft(big(), 8.0), SkipKind::SoftEdges)] {
        let pic = at_72(shape);
        same_pixels(&pic, &plain, "drawn plain");
        assert_eq!(rows(&pic), [(kind, 1)]);
    }
}

#[test]
fn a_picture_whose_clipping_path_has_too_many_pieces_gets_no_glow_and_says_so() {
    // A picture's part of the silhouette is its clipping path cut to its image, which is bounded the same way.
    let clipped = || {
        of_many_pieces(MAX_SILHOUETTE_ELEMENTS + 100)
            .cell("FillPattern", "0")
            .cell("ClippingPath", "Geometry1.Path")
            .cell("ImgWidth", "0.5")
            .foreign(foreign("Bitmap", "image/png", png_of(4, 4, |_, _| [0, 0, 0, 255])))
    };
    let at_72 = |shape: ShapeBuilder| bare(&doc(vec![shape]), 72.0);
    let pic = at_72(glow(clipped(), 4.0, "#FF0000", "0"));
    same_pixels(&pic, &at_72(clipped()), "drawn plain");
    assert_eq!(rows(&pic), [(SkipKind::Glow, 1)]);
}

#[test]
fn a_layer_of_more_than_half_of_what_a_frames_soft_layers_hold_is_left_out_and_said_so() {
    // A masked layer holds its mask and its blur beside what is kept while it is made, so one layer is held to half of the frame's budget.
    // A square that fills a page of 2 by 2 inches is 17.6 million pixels at 2,100 pixels to the inch.
    let big = rect(1, 0.0, 0.0, 2.0, 2.0).cell("FillForegnd", "#000000").cell("LinePattern", "0");
    let pic = bare(&doc(vec![soft(big, 4.0)]), 2100.0);
    assert_eq!(rows(&pic), [(SkipKind::SoftEdges, 1)]);
    assert!(alpha_at(&pic, 0.001, 1.0) > 0.99, "drawn with a hard edge");
}
