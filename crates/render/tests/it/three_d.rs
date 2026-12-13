//! The 3-D solid of a turned shape: the turn, the extrusion and the parallel and oblique projections (`shape-effects.md`).
//!
//! Every test draws with no paper, so a pixel's alpha is what the shape puts there, and measures boxes in paper inches. The sense of the
//! angles is DiaCraft's own reading of "counterclockwise" (a right-handed turn with x right, y up and z toward the viewer).

use std::f64::consts::{FRAC_PI_6, SQRT_2};

use diacraft_render::SkipKind;
use diacraft_testkit::build::ShapeBuilder;
use kurbo::Rect;

use crate::effects::{alpha_at, doc, in_points, near, of_many_pieces, one, pt, rows, same_pixels};
use crate::support::*;

/// The box of the pixels that are more than half there, in paper inches.
pub(crate) fn ink(pic: &Pic) -> Rect {
    let (w, h) = (pic.r.width as usize, pic.r.height as usize);
    let mut found: Option<(usize, usize, usize, usize)> = None;
    for y in 0..h {
        for x in 0..w {
            if pic.r.rgba_premul[(y * w + x) * 4 + 3] > 127 {
                let (x0, y0, x1, y1) = found.unwrap_or((x, y, x, y));
                found = Some((x0.min(x), y0.min(y), x1.max(x), y1.max(y)));
            }
        }
    }
    let (x0, y0, x1, y1) = found.expect("something is drawn");
    Rect::new(x0 as f64 / pic.ppi, pic.page_h - (y1 + 1) as f64 / pic.ppi, (x1 + 1) as f64 / pic.ppi, pic.page_h - y0 as f64 / pic.ppi)
}

/// `got` is `want` to within `slack` inches on every side.
#[track_caller]
pub(crate) fn boxed(got: Rect, want: Rect, slack: f64, what: &str) {
    near(got.x0, want.x0, slack, &format!("{what}: left of {got:?}"));
    near(got.x1, want.x1, slack, &format!("{what}: right of {got:?}"));
    near(got.y0, want.y0, slack, &format!("{what}: bottom of {got:?}"));
    near(got.y1, want.y1, slack, &format!("{what}: top of {got:?}"));
}

/// A black shape with its pin at the middle of its box, which is `w` by `h` inches, at `(x, y)`.
pub(crate) fn centred(x: f64, y: f64, w: f64, h: f64) -> ShapeBuilder {
    geometry_of(shape_at(1, x, y, w, h), rect_rows(w, h))
        .cell("LocPinX", &(w / 2.0).to_string())
        .cell("LocPinY", &(h / 2.0).to_string())
        .cell("FillForegnd", "#000000")
        .cell("LinePattern", "0")
}

/// A 72 pt square about the middle of the page of 2 by 2 inches.
pub(crate) fn mid_square() -> ShapeBuilder {
    centred(1.0, 1.0, 1.0, 1.0)
}

pub(crate) fn degrees(v: f64) -> String {
    v.to_radians().to_string()
}

pub(crate) fn turned(sb: ShapeBuilder, kind: &str, x: f64, y: f64, z: f64) -> ShapeBuilder {
    sb.cell("RotationType", kind).cell("RotationXAngle", &degrees(x)).cell("RotationYAngle", &degrees(y)).cell("RotationZAngle", &degrees(z))
}

/// An extrusion `depth` points deep in green.
pub(crate) fn deep(sb: ShapeBuilder, depth: f64) -> ShapeBuilder {
    sb.cell("BevelDepthSize", &in_points(depth)).cell("BevelDepthColor", "#00FF00")
}

/// Whether the pixel at the place `(x, y)` points from the middle of the page of 2 by 2 inches is opaque and green, lit as it may be: a face of the
/// depth colour, which the light darkens by where it faces.
pub(crate) fn is_green(pic: &Pic, x: f64, y: f64) -> bool {
    let p = pic.at(1.0 + pt(x), 1.0 + pt(y));
    p[3] > 250 && p[1] > 80 && p[0] < 6 && p[2] < 6
}

/// The green of the opaque pixel at the place `(x, y)` points from the middle of the page.
fn green(pic: &Pic, x: f64, y: f64) -> f64 {
    let p = pic.at(1.0 + pt(x), 1.0 + pt(y));
    assert!(p[3] > 250 && p[0] < 6 && p[2] < 6, "a green face at ({x}, {y}): {p:?}");
    f64::from(p[1])
}

pub(crate) fn is_black(pic: &Pic, x: f64, y: f64) -> bool {
    let p = pic.at(1.0 + pt(x), 1.0 + pt(y));
    p[3] > 250 && p[0] < 6 && p[1] < 6 && p[2] < 6
}

pub(crate) fn clear(pic: &Pic, x: f64, y: f64) -> bool {
    pic.at(1.0 + pt(x), 1.0 + pt(y))[3] < 6
}

/// The slack of a box read off pixels at 200 to the inch: a pixel.
pub(crate) const PX: f64 = 0.006;

pub(crate) fn drawn(sb: ShapeBuilder) -> Pic {
    let mut p = page(4.0, 4.0);
    p = p.shape(sb);
    crate::effects::bare(&base().page(1, p).build(), 200.0)
}

#[test]
fn a_60_degree_turn_about_the_vertical_axis_halves_the_width_about_the_pin() {
    // A 2 in by 1 in rectangle, parallel, RotationXAngle 60 degrees, no depth: 1 in by 1 in, centred on its pin.
    let pic = drawn(turned(centred(2.0, 2.0, 2.0, 1.0), "1", 60.0, 0.0, 0.0));
    boxed(ink(&pic), Rect::new(1.5, 1.5, 2.5, 2.5), PX, "turned about the vertical axis");
    assert_eq!(rows(&pic), [], "what is drawn is not reported");
}

#[test]
fn a_60_degree_turn_about_the_horizontal_axis_halves_the_height_about_the_pin() {
    // RotationYAngle 60 degrees instead: 2 in by 0.5 in.
    let pic = drawn(turned(centred(2.0, 2.0, 2.0, 1.0), "1", 0.0, 60.0, 0.0));
    boxed(ink(&pic), Rect::new(1.0, 1.75, 3.0, 2.25), PX, "turned about the horizontal axis");
    assert_eq!(rows(&pic), []);
}

#[test]
fn the_vertical_axis_turns_first_then_the_horizontal_then_the_view() {
    // The order. X then Y, 60 degrees each, takes (x, y) to (x cos 60, y cos 60 + x sin^2 60): 1 by 2 inches. The other order gives
    // 1.75 by 0.5 inches.
    let pic = drawn(turned(centred(2.0, 2.0, 2.0, 1.0), "1", 60.0, 60.0, 0.0));
    boxed(ink(&pic), Rect::new(1.5, 1.0, 2.5, 3.0), PX, "vertical then horizontal");
    // Z comes last: the 2 by 0.5 that Y 60 leaves is stood on end. Z first would give 1 by 1.
    let pic = drawn(turned(centred(2.0, 2.0, 2.0, 1.0), "1", 0.0, 60.0, 90.0));
    boxed(ink(&pic), Rect::new(1.75, 1.0, 2.25, 3.0), PX, "horizontal then view");
}

#[test]
fn a_turn_about_the_view_axis_is_counterclockwise() {
    // A right triangle with its right angle at the lower left: a quarter turn puts the right angle at the lower right.
    let rows_of = vec![
        ("MoveTo", vec![("X", 0.0), ("Y", 0.0)]),
        ("LineTo", vec![("X", 2.0), ("Y", 0.0)]),
        ("LineTo", vec![("X", 0.0), ("Y", 1.0)]),
        ("LineTo", vec![("X", 0.0), ("Y", 0.0)]),
    ];
    let sb = geometry_of(shape_at(1, 2.0, 2.0, 2.0, 1.0), rows_of)
        .cell("LocPinX", "1")
        .cell("LocPinY", "0.5")
        .cell("FillForegnd", "#000000")
        .cell("LinePattern", "0");
    let pic = drawn(turned(sb, "1", 0.0, 0.0, 90.0));
    boxed(ink(&pic), Rect::new(1.5, 1.0, 2.5, 3.0), PX, "a quarter turn");
    assert!(alpha_at(&pic, 2.4, 1.2) > 0.9, "the right angle is at the lower right");
    assert!(alpha_at(&pic, 1.6, 2.8) < 0.1, "the upper left is empty");
}

#[test]
fn a_turned_extrusion_shows_a_wall_beside_the_face() {
    // The depth half: a 72 pt square, BevelTopType 0, BevelDepthSize 20 pt. RotationType 0 draws it flat, with no row.
    let flat = one(deep(mid_square(), 20.0).cell("RotationType", "0").cell("RotationXAngle", &degrees(30.0)));
    same_pixels(&flat, &one(mid_square()), "no turn, no depth to see");
    assert_eq!(rows(&flat), []);
    // Turned 30 degrees about the vertical axis: a wall 10 pt wide (20 pt x sin 30) on the left of the face, which is 72 cos 30 wide.
    let pic = one(turned(deep(mid_square(), 20.0), "1", 30.0, 0.0, 0.0));
    let half = 36.0 * FRAC_PI_6.cos();
    boxed(ink(&pic), Rect::new(1.0 - pt(half + 10.0), 0.5, 1.0 + pt(half), 1.5), pt(0.3), "the face and the wall");
    assert!(is_green(&pic, -half - 5.0, 0.0), "the middle of the wall");
    assert!(is_green(&pic, -half - 9.5, 30.0) && is_green(&pic, -half - 0.5, -30.0), "its whole width and height");
    assert!(is_black(&pic, -half + 0.5, 0.0) && is_black(&pic, half - 0.5, 0.0), "the face is the shape's own fill");
    assert!(clear(&pic, half + 1.0, 0.0) && clear(&pic, -half - 11.0, 0.0), "no wall on the other side");
    assert_eq!(rows(&pic), []);
}

#[test]
fn the_other_way_round_shows_the_other_wall_and_the_horizontal_axis_the_top_or_bottom() {
    let half = 36.0 * FRAC_PI_6.cos();
    let right = one(turned(deep(mid_square(), 20.0), "1", -30.0, 0.0, 0.0));
    assert!(is_green(&right, half + 5.0, 0.0) && clear(&right, -half - 1.0, 0.0), "a negative X turn shows the right wall");
    let top = one(turned(deep(mid_square(), 20.0), "1", 0.0, 30.0, 0.0));
    assert!(is_green(&top, 0.0, half + 5.0) && clear(&top, 0.0, -half - 1.0), "a positive Y turn shows the top wall");
    let bottom = one(turned(deep(mid_square(), 20.0), "1", 0.0, -30.0, 0.0));
    assert!(is_green(&bottom, 0.0, -half - 5.0) && clear(&bottom, 0.0, half + 1.0), "a negative Y turn shows the bottom wall");
}

#[test]
fn an_oblique_view_shears_the_depth_toward_its_corner_at_45_degrees_and_half_length() {
    // RotationType 3 to 6: top left, top right, bottom left, bottom right. The face stays as it is, and the back shows
    // 20 / 2 pt toward the corner along the diagonal: 7.07 pt each way.
    let shift = 10.0 / SQRT_2;
    for (kind, sx, sy) in [("3", -1.0, 1.0), ("4", 1.0, 1.0), ("5", -1.0, -1.0), ("6", 1.0, -1.0)] {
        let pic = one(turned(deep(mid_square(), 20.0), kind, 0.0, 0.0, 0.0));
        let (x0, x1) = if sx < 0.0 { (-36.0 - shift, 36.0) } else { (-36.0, 36.0 + shift) };
        let (y0, y1) = if sy < 0.0 { (-36.0 - shift, 36.0) } else { (-36.0, 36.0 + shift) };
        boxed(ink(&pic), Rect::new(1.0 + pt(x0), 1.0 + pt(y0), 1.0 + pt(x1), 1.0 + pt(y1)), pt(0.3), kind);
        assert!(is_green(&pic, sx * 39.0, 0.0) && is_green(&pic, 0.0, sy * 39.0), "{kind}: a wall along the two sides toward the corner");
        assert!(clear(&pic, -sx * 37.5, 0.0) && clear(&pic, 0.0, -sy * 37.5), "{kind}: none along the other two");
        assert!(is_black(&pic, -35.0, -35.0) && is_black(&pic, 35.0, 35.0), "{kind}: the face is where it was");
        assert_eq!(rows(&pic), [], "{kind}");
    }
}

#[test]
fn the_oblique_shear_is_taken_after_the_turn() {
    // Turned to face the other way round, the face is seen from behind: the back, in the depth colour, with the sheared face hidden.
    let pic = one(turned(deep(mid_square(), 20.0), "4", 180.0, 0.0, 0.0));
    assert!(is_green(&pic, 0.0, 0.0), "the back is what is seen");
}

#[test]
fn a_plane_with_no_depth_turned_past_a_right_angle_shows_its_own_paint_from_behind() {
    let sb = turned(mid_square(), "1", 180.0, 0.0, 0.0);
    let pic = one(sb);
    assert!(is_black(&pic, 0.0, 0.0));
    boxed(ink(&pic), Rect::new(0.5, 0.5, 1.5, 1.5), pt(0.3), "mirrored, the same box");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_flat_shape_seen_edge_on_leaves_nothing() {
    let pic = one(turned(mid_square(), "1", 90.0, 0.0, 0.0));
    assert!(pic.r.rgba_premul.iter().all(|b| *b == 0), "a plane seen edge on");
}

#[test]
fn a_turn_of_nothing_is_the_flat_drawing_and_says_nothing() {
    let flat = one(mid_square());
    for kind in ["1", "3", "4", "5", "6"] {
        let pic = one(turned(mid_square(), kind, 0.0, 0.0, 0.0));
        same_pixels(&pic, &flat, kind);
        assert_eq!(rows(&pic), [], "{kind}");
    }
    // A whole turn is the same.
    let pic = one(turned(mid_square(), "1", 360.0, 0.0, 0.0));
    same_pixels(&pic, &flat, "360 degrees");
}

#[test]
fn the_bevel_heights_count_in_the_depth() {
    // A top and a bottom bevel of 6 and 4 pt over a depth of 10 pt: 20 pt of solid. The face stands 6 pt toward the viewer, so the turn
    // takes it 3 pt to the right, and the back is 14 pt behind the shape's plane. The bevels slope in from the shape's outline, which stands at the
    // plane.
    let sb = turned(deep(mid_square(), 10.0), "1", 30.0, 0.0, 0.0)
        .cell("BevelTopType", "1")
        .cell("BevelTopHeight", &in_points(6.0))
        .cell("BevelTopWidth", &in_points(6.0))
        .cell("BevelBottomType", "1")
        .cell("BevelBottomHeight", &in_points(4.0))
        .cell("BevelBottomWidth", &in_points(4.0));
    let pic = one(sb);
    let half = 36.0 * FRAC_PI_6.cos();
    // The rounded rims bulge past the outline in the turned view: the top bevel's, which turns toward the viewer, reaches 31.98 pt on the right (31.18 + 6 sin 30 - 5.2 (1 - cos 30)
    // at its widest), and the bottom bevel's, 36.72 on the left (36.18 + 4 sin 30 - 3.46 (1 - cos 30)): a quarter round of height h and width w stands out of the outline by
    // h sin(a) - w (1 - cos a) for a turn a.
    boxed(ink(&pic), Rect::new(1.0 - pt(36.72), 0.5, 1.0 + pt(31.98), 1.5), pt(0.3), "the solid with its heights");
    assert!(is_green(&pic, -half - 3.0, 0.0), "a wall");
    assert_eq!(rows(&pic), [], "the bevels are drawn, with the light of 0");
}

#[test]
fn an_unknown_type_stays_flat_and_is_said() {
    let flat = one(mid_square());
    for kind in ["7", "-1"] {
        let pic = one(turned(deep(mid_square(), 20.0), kind, 30.0, 0.0, 0.0));
        same_pixels(&pic, &flat, kind);
        assert_eq!(rows(&pic), [(SkipKind::Rotation3d, 1)], "{kind}");
    }
}

#[test]
fn text_and_the_lift_of_a_turn_are_drawn_and_say_nothing() {
    // The text is drawn with the face (`perspective.rs`), the lift as the cell says.
    let text = turned(mid_square(), "1", 30.0, 0.0, 0.0).text("A");
    assert_eq!(drawn(text).r.count(SkipKind::Rotation3d), 0, "its text is turned with it");
    let lifted = turned(mid_square(), "1", 30.0, 0.0, 0.0).cell("DistanceFromGround", &in_points(12.0));
    assert_eq!(rows(&drawn(lifted)), []);
    // An oblique view seen face on leaves the face where it is, and the text with it: nothing to say.
    let oblique = turned(deep(mid_square(), 20.0), "4", 0.0, 0.0, 0.0).text("A");
    assert_eq!(drawn(oblique).r.count(SkipKind::Rotation3d), 0, "the face has not moved");
    // Flat on, nothing of the lift is seen.
    let lifted = turned(mid_square(), "1", 0.0, 0.0, 0.0).cell("DistanceFromGround", &in_points(12.0));
    assert_eq!(rows(&drawn(lifted)), []);
}

#[test]
fn a_contour_on_a_turned_shape_is_drawn_round_it() {
    let sb = turned(mid_square(), "1", 30.0, 0.0, 0.0).cell("BevelContourSize", &in_points(2.0)).cell("BevelContourColor", "#00FF00");
    let pic = one(sb);
    let half = 36.0 * FRAC_PI_6.cos();
    boxed(ink(&pic), Rect::new(1.0 - pt(half + 2.0), 1.0 - pt(38.0), 1.0 + pt(half + 2.0), 1.0 + pt(38.0)), pt(0.3), "the face and its band");
    assert!(is_green(&pic, half + 1.0, 0.0) && is_green(&pic, 0.0, 37.0), "the band is the contour's colour");
    assert_eq!(rows(&pic), []);
}

#[test]
fn the_line_is_on_the_face_and_the_wall_takes_it_in() {
    // A 4 pt red line: the face is the shape's paint, line and all, and the walls stand out to the line's outer edge.
    let sb = turned(deep(mid_square(), 20.0), "1", 30.0, 0.0, 0.0)
        .cell("LinePattern", "1")
        .cell("LineWeight", &in_points(4.0))
        .cell("LineColor", "#FF0000");
    let pic = one(sb);
    let half = 36.0 * FRAC_PI_6.cos();
    // The face's line: on its edge, 38 pt (36 + 2) cos 30 from the middle.
    let p = pic.at(1.0 + pt(half), 1.0);
    assert!(p[0] > 250 && p[1] < 6 && p[3] > 250, "the red line on the right edge: {p:?}");
    assert!(is_green(&pic, -38.0 * FRAC_PI_6.cos() - 5.0, 0.0), "the wall of the line's outer edge");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_shape_with_only_a_line_is_a_solid_of_its_line() {
    // The stroke is the front face. A line from (0.5, 1) to (1.5, 1), 4 pt, turned about the horizontal axis.
    let sb = geometry_of(shape_at(1, 0.5, 1.0, 1.0, 0.0), vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 1.0), ("Y", 0.0)])])
        .cell("FillPattern", "0")
        .cell("LineWeight", &in_points(4.0));
    let pic = one(turned(deep(sb, 20.0), "1", 0.0, 90.0, 0.0));
    // Seen from above, the face is edge on and the top wall of the line is what shows: 20 pt high.
    assert!(is_green(&pic, 0.0, 10.0), "the top of the line's solid");
    assert_eq!(rows(&pic), []);
}

#[test]
fn the_shadow_and_the_glow_are_of_the_solid() {
    // Turned 60 degrees about the vertical axis the square is 36 pt wide: its shadow 36 pt to the right ends at 54 pt, not at 72.
    let sb = turned(mid_square(), "1", 60.0, 0.0, 0.0)
        .cell("ShdwPattern", "1")
        .cell("ShapeShdwType", "1")
        .cell("ShapeShdwOffsetX", "0.5")
        .cell("ShapeShdwOffsetY", "0")
        .cell("ShdwForegnd", "#FF0000");
    let pic = one(sb);
    assert!(pic.at(1.0 + pt(30.0), 1.0)[0] > 250, "the shadow");
    assert!(clear(&pic, 57.0, 0.0), "no shadow of the flat square");
    assert_eq!(rows(&pic), []);
    // The glow is round the narrow solid.
    let sb = turned(mid_square(), "1", 60.0, 0.0, 0.0).cell("GlowSize", &in_points(8.0)).cell("GlowColor", "#0000FF").cell("GlowColorTrans", "0");
    let pic = one(sb);
    assert!(pic.at(1.0 + pt(20.0), 1.0)[2] > 100 && pic.at(1.0 + pt(20.0), 1.0)[3] > 100, "a glow beside the narrow face");
    assert!(clear(&pic, 36.0 + 4.0, 0.0), "none beside where the flat square ended");
    assert_eq!(rows(&pic), []);
}

#[test]
fn the_reflection_copies_the_solid() {
    let sb = turned(mid_square(), "1", 60.0, 0.0, 0.0).cell("ReflectionSize", "0.5").cell("ReflectionTrans", "0");
    let pic = one(sb);
    // The square is 36 pt wide and 72 high: below it the copy is as narrow.
    assert!(alpha_at(&pic, 1.0, 0.45) > 0.8, "the reflection is below");
    assert!(alpha_at(&pic, 1.0 + pt(30.0), 0.45) < 0.1, "as narrow as the solid");
}

#[test]
fn the_inner_shadow_is_on_the_turned_face() {
    let sb = turned(mid_square(), "1", 60.0, 0.0, 0.0)
        .cell("FillForegnd", "#FFFFFF")
        .cell("ShdwPattern", "1")
        .cell("ShapeShdwType", "3")
        .cell("ShapeShdwOffsetX", &in_points(4.0))
        .cell("ShapeShdwOffsetY", "0")
        .cell("ShdwForegnd", "#000000");
    let pic = one(sb);
    assert!(is_black(&pic, -18.0 + 2.0, 0.0), "a band inside the left edge of the narrow face");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_shape_far_off_the_view_whose_extrusion_reaches_into_it_is_drawn() {
    // The frame is 8 in from the page: only the 1584 pt extrusion, sheared toward the top right, comes into it.
    let sb = centred(-8.0, -8.0, 1.0, 1.0).cell("RotationType", "4").cell("BevelDepthSize", "22").cell("BevelDepthColor", "#00FF00");
    let pic = one(sb);
    assert!(is_green(&pic, -68.0, -68.0), "the wall reaches into the page");
}

#[test]
fn an_outline_of_too_many_pieces_is_drawn_flat_and_said() {
    let sb = turned(of_many_pieces(25_000), "1", 30.0, 0.0, 0.0);
    let pic = one(sb);
    assert_eq!(rows(&pic), [(SkipKind::Rotation3d, 1)]);
}

#[test]
fn hostile_3d_cells_do_not_stop_the_frame() {
    for value in ["1.#INF", "-1", "1e300", "-1e300", "NaN", "not a number", "1e-300", "0"] {
        for kind in ["1", "2", "3", "6"] {
            let sb = mid_square()
                .cell("RotationType", kind)
                .cell("RotationXAngle", value)
                .cell("RotationYAngle", value)
                .cell("RotationZAngle", value)
                .cell("BevelDepthSize", value)
                .cell("BevelTopType", value)
                .cell("BevelTopHeight", value)
                .cell("DistanceFromGround", value)
                .cell("Perspective", value)
                .cell("KeepTextFlat", value)
                .text("A")
                .cell("PinX", value);
            let pic = crate::effects::bare(&doc(vec![sb]), 100.0);
            assert!(!pic.r.rgba_premul.is_empty(), "{value} {kind}");
        }
    }
    // The largest turn and depth there are.
    let sb = turned(mid_square(), "4", 45.0, 45.0, 45.0).cell("BevelDepthSize", "1e9").cell("BevelDepthColor", "#00FF00");
    assert!(!crate::effects::bare(&doc(vec![sb]), 100.0).r.rgba_premul.is_empty());
}

#[test]
fn a_turned_shape_with_fill_patterns_and_a_gradient_is_drawn_on_its_face() {
    // The face takes the shape's own paint: a gradient runs with the face, left to right in the turned square.
    let sb = turned(mid_square(), "1", 60.0, 0.0, 0.0)
        .cell("FillPattern", "1")
        .cell("FillForegnd", "#FF0000")
        .cell("FillBkgnd", "#0000FF")
        .cell("FillGradientEnabled", "1")
        .cell("FillGradientAngle", "0")
        .cell("FillGradientDir", "0")
        .cell("RotateGradientWithShape", "1");
    let pic = one(sb);
    let (left, right) = (pic.at(1.0 - pt(16.0), 1.0), pic.at(1.0 + pt(16.0), 1.0));
    // The face is turned from the key light, which comes from the left, and shows 0.35 of its paint.
    assert!(left[0] > left[2] + 30 && right[2] > right[0] + 30, "red to blue across the narrow face: {left:?} {right:?}");
}

#[test]
fn the_walls_of_a_solid_are_lit_by_where_they_face() {
    // A wall shows the depth colour by the light on it. The key comes from the upper left, 45 degrees above the face, with 0.75 of the
    // light and 0.35 more on every face. Turned 30 degrees about the vertical axis, the left wall faces it: 0.940 of green 255.
    let half = 36.0 * FRAC_PI_6.cos();
    let at = |x: f64, y: f64, rx: f64, ry: f64| green(&one(turned(deep(mid_square(), 20.0), "1", rx, ry, 0.0)), x, y);
    near(at(-half - 5.0, 0.0, 30.0, 0.0), 240.0, 2.0, "the left wall");
    near(at(half + 5.0, 0.0, -30.0, 0.0), 89.0, 2.0, "the right wall, turned from the light");
    near(at(0.0, half + 5.0, 0.0, 30.0), 240.0, 2.0, "the top wall");
    near(at(0.0, -half - 5.0, 0.0, -30.0), 89.0, 2.0, "the bottom wall");
}

#[test]
fn an_oblique_view_lights_its_walls_by_where_they_face_and_leaves_its_front_face() {
    // The shear toward the top right shows the top and the right walls. The top one faces the light's side (0.725), the right one does not (0.35),
    // and the front, which is not turned, is the shape's own paint.
    let pic = one(turned(deep(mid_square(), 20.0).cell("FillForegnd", "#FFFFFF"), "4", 0.0, 0.0, 0.0));
    near(green(&pic, 0.0, 39.0), 185.0, 2.0, "the top wall");
    near(green(&pic, 39.0, 0.0), 89.0, 2.0, "the right wall");
    assert!(pic.is(1.0, 1.0, (255, 255, 255), 1), "the front face");
}

#[test]
fn the_back_of_a_solid_is_lit() {
    // Turned to face the other way round, the back is seen square on: 0.880 of the depth colour.
    let pic = one(turned(deep(mid_square(), 20.0), "4", 180.0, 0.0, 0.0));
    near(green(&pic, 0.0, 0.0), 224.0, 2.0, "the back");
}

#[test]
fn the_front_face_of_a_turned_solid_is_lit_with_no_bevel() {
    // A white square turned 30 degrees each way shows 0.622 of its white turned from the light and 0.997 turned toward it.
    let white = |x: f64| {
        let pic = one(turned(deep(mid_square(), 20.0).cell("FillForegnd", "#FFFFFF"), "1", x, 0.0, 0.0));
        f64::from(pic.at(1.0, 1.0)[0])
    };
    near(white(30.0), 158.6, 2.0, "turned from the light");
    near(white(-30.0), 254.2, 2.0, "turned toward it");
}

#[test]
fn the_light_cells_count_with_a_bevel_type_or_a_3d_turn() {
    // A turned shape with no bevel type is lit by its own light cells; with a type, even of no size, by its own.
    // Lighting 12 is flat: every face is its colour.
    let turned_right = |kind: &str| {
        let sb = turned(deep(mid_square(), 20.0), "1", -30.0, 0.0, 0.0).cell("BevelTopType", kind).cell("BevelLightingType", "12");
        green(&one(sb), 36.0 * FRAC_PI_6.cos() + 5.0, 0.0)
    };
    near(turned_right("0"), 255.0, 1.0, "a turn and no bevel type: the flat light");
    near(turned_right("1"), 255.0, 1.0, "a bevel type: the flat light");
}

#[test]
fn a_3d_turn_with_no_bevel_type_takes_its_material_cells() {
    // A turned shape with no bevel type takes its material from its own cells: the dark edge material halves a wall's light, where
    // the stand-in material leaves it as the rig has it.
    let wall = |material: &str| {
        let sb = turned(deep(mid_square(), 20.0), "1", 30.0, 0.0, 0.0).cell("BevelMaterialType", material);
        green(&one(sb), -36.0 * FRAC_PI_6.cos() - 5.0, 0.0)
    };
    near(wall("0"), 240.0, 2.0, "the stand-in material");
    near(wall("5"), 120.0, 2.0, "the dark edge material");
}

#[test]
fn leftover_light_and_material_with_no_turn_and_no_bevel_type_draw_nothing() {
    // A flat shape with no turn and no bevel type ignores the light and the material cells it holds.
    let plain = one(mid_square());
    let leftovers = one(mid_square().cell("BevelLightingType", "12").cell("BevelMaterialType", "5").cell("BevelLightingAngle", "90"));
    same_pixels(&leftovers, &plain, "no turn and no bevel type");
    assert_eq!(rows(&leftovers), []);
}

#[test]
fn the_walls_of_a_solid_seen_in_perspective_are_lit_too() {
    // Face on, a wall that faces left is lit 0.725 of the depth colour.
    let sb = geometry_of(shape_at(1, 1.0, 2.0, 1.0, 1.0), rect_rows(1.0, 1.0))
        .cell("LocPinX", "-1")
        .cell("LocPinY", "0.5")
        .cell("FillForegnd", "#000000")
        .cell("LinePattern", "0");
    let sb = turned(deep(sb, 20.0), "2", 0.0, 0.0, 0.0).cell("Perspective", &degrees(45.0));
    let pic = drawn(sb);
    let eye = 2.0_f64.hypot(0.5).hypot(pt(20.0)) / (45.0_f64.to_radians() / 2.0).sin();
    let back_left = 1.0 + eye / (eye + pt(20.0));
    let p = pic.at((back_left + 2.0) / 2.0, 2.0);
    assert!(p[3] > 250 && p[0] < 6 && p[2] < 6, "the wall: {p:?}");
    near(f64::from(p[1]), 185.0, 2.0, "lit");
}
