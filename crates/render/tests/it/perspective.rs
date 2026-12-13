//! A 3-D turn seen in perspective, text on a turned face and the lift from the ground (`shape-effects.md` the perspective half
//!
//! The looks are DiaCraft's own. The eye is on the view axis through the shape's pin, at the distance from which the sphere about the pin that
//! holds the shape's frame and its depth fills the field of view; a point of the solid is turned about the pin and seen at `eye / (eye - z)`
//! times its turned x and y. The tests write that rule out from first principles for the points they name. Every picture is drawn with no paper
//! at 200 to the inch.

use std::f64::consts::FRAC_1_SQRT_2;

use diacraft_doc::RowKey;
use diacraft_render::SkipKind;
use diacraft_testkit::build::ShapeBuilder;
use kurbo::Rect;

use crate::effects::{in_points, near, one, pt, rows, same_pixels};
use crate::support::*;
use crate::three_d::{PX, boxed, centred, deep, degrees, drawn, ink, turned};

/// A field of view of `fov` degrees on a shape whose `RotationType` is 2.
fn seen_in(sb: ShapeBuilder, fov: f64) -> ShapeBuilder {
    sb.cell("Perspective", &degrees(fov))
}

/// A black square of 1 inch with its pin in the middle, at (2, 2) on the page of 4 by 4 inches.
fn square_at_pin() -> ShapeBuilder {
    centred(2.0, 2.0, 1.0, 1.0)
}

/// Where the point `(u, v, z)` of a shape, in inches from its pin with z toward the viewer, is seen, from the pin, when the shape is turned `turn`
/// degrees about the vertical axis and seen in a field of view of `fov` degrees. `reach` is the farthest its frame goes from the pin and `depth`
/// the deepest its solid goes from the plane it lies in.
fn pinhole(turn: f64, fov: f64, (reach, depth): (f64, f64), (u, v, z): (f64, f64, f64)) -> (f64, f64) {
    let eye = reach.hypot(depth) / (fov.to_radians() / 2.0).sin();
    let (s, c) = turn.to_radians().sin_cos();
    let (x, z) = (c * u + s * z, -s * u + c * z);
    let scale = eye / (eye - z);
    (x * scale, v * scale)
}

/// The height, in inches, of what is more than half there in the column of pixels at `x`.
fn column(pic: &Pic, x: f64) -> f64 {
    let (w, h) = (pic.r.width as usize, pic.r.height as usize);
    let px = ((x * pic.ppi).floor() as usize).min(w - 1);
    (0..h).filter(|y| pic.r.rgba_premul[(y * w + px) * 4 + 3] > 127).count() as f64 / pic.ppi
}

#[test]
fn a_field_of_view_of_nothing_is_the_parallel_drawing() {
    // RotationType 2 and Perspective 0 give the parallel drawing, with or without a depth, and say nothing of it.
    for depth in [0.0, 20.0] {
        let at = |kind: &str| drawn(turned(deep(centred(2.0, 2.0, 2.0, 1.0), depth), kind, 60.0, 0.0, 0.0));
        let (perspective, parallel) = (at("2"), at("1"));
        same_pixels(&perspective, &parallel, &format!("depth {depth}"));
        assert_eq!(rows(&perspective), [], "depth {depth}");
    }
    let flat = drawn(turned(centred(2.0, 2.0, 2.0, 1.0), "2", 60.0, 0.0, 0.0));
    boxed(ink(&flat), Rect::new(1.5, 1.5, 2.5, 2.5), PX, "1 in by 1 in about its pin");
}

#[test]
fn a_perspective_value_beside_another_type_is_not_a_perspective() {
    // A non-zero value with a type that is not 2 is kept and drawn as 0.
    let at = |kind: &str| drawn(seen_in(turned(centred(2.0, 2.0, 2.0, 1.0), kind, 60.0, 0.0, 0.0), 60.0));
    let parallel = drawn(turned(centred(2.0, 2.0, 2.0, 1.0), "1", 60.0, 0.0, 0.0));
    same_pixels(&at("1"), &parallel, "type 1 with a field of view");
    assert_eq!(rows(&at("1")), []);
}

#[test]
fn the_near_side_of_a_turned_shape_is_larger_in_perspective() {
    // A 1 in square turned 30 degrees about the vertical axis, in a field of view of 60 degrees: its left edge comes toward the eye.
    let reach = 0.5_f64.hypot(0.5);
    let pic = drawn(seen_in(turned(square_at_pin(), "2", 30.0, 0.0, 0.0), 60.0));
    let seen = |u: f64, v: f64| {
        let (x, y) = pinhole(30.0, 60.0, (reach, 0.0), (u, v, 0.0));
        (2.0 + x, 2.0 + y)
    };
    let (left_top, right_top) = (seen(-0.5, 0.5), seen(0.5, 0.5));
    let (left_bottom, right_bottom) = (seen(-0.5, -0.5), seen(0.5, -0.5));
    let want = Rect::new(left_top.0, left_bottom.1, right_top.0, left_top.1);
    boxed(ink(&pic), want, PX, "the square in perspective");
    assert!(right_top.0 > right_bottom.0 - 1.0e-9 && (left_top.1 - 2.0) > (right_top.1 - 2.0) * 1.3, "the left edge is the taller");
    // Its top and bottom edges are straight lines to the right edge: the height at a column is the line's.
    for fraction in [0.1, 0.5, 0.9] {
        let x = left_top.0 + (right_top.0 - left_top.0) * fraction;
        let height = 2.0 * (left_top.1 + (right_top.1 - left_top.1) * fraction - 2.0);
        near(column(&pic, x), height, 0.012, &format!("height {fraction} of the way across"));
    }
    assert_eq!(rows(&pic), [], "what is drawn is not reported");
}

#[test]
fn a_wider_field_of_view_is_stronger() {
    let left_height = |fov: f64| {
        let pic = drawn(seen_in(turned(square_at_pin(), "2", 30.0, 0.0, 0.0), fov));
        column(&pic, ink(&pic).x0 + 0.02)
    };
    let (narrow, middle, wide) = (left_height(20.0), left_height(60.0), left_height(100.0));
    assert!(narrow < middle && middle < wide, "{narrow} {middle} {wide}");
    assert!(narrow > 0.98 && narrow < 1.2, "a narrow field is nearly parallel: {narrow}");
}

#[test]
fn a_perspective_with_nothing_turned_nothing_deep_and_nothing_lifted_is_the_flat_drawing() {
    let flat = one(square_at_pin_page());
    let pic = one(seen_in(turned(square_at_pin_page(), "2", 0.0, 0.0, 0.0), 60.0));
    same_pixels(&pic, &flat, "nothing to see");
    assert_eq!(rows(&pic), []);
}

/// The square at the middle of the page of 2 by 2 inches, for the tests that draw with `one`.
fn square_at_pin_page() -> ShapeBuilder {
    crate::three_d::mid_square()
}

/// A black square of 1 inch whose left edge is 1 inch to the right of its pin, which is at (1, 2) on the page of 4 by 4 inches, with a green
/// extrusion `depth` points deep.
fn beside(depth: f64) -> ShapeBuilder {
    let sb = geometry_of(shape_at(1, 1.0, 2.0, 1.0, 1.0), rect_rows(1.0, 1.0))
        .cell("LocPinX", "-1")
        .cell("LocPinY", "0.5")
        .cell("FillForegnd", "#000000")
        .cell("LinePattern", "0");
    deep(sb, depth)
}

/// Whether the pixel at `(x, y)` is a face of the green depth colour, lit by where it faces.
fn green_at(pic: &Pic, x: f64, y: f64) -> bool {
    let p = pic.at(x, y);
    p[3] > 250 && p[1] > 80 && p[0] < 6 && p[2] < 6
}

fn black_at(pic: &Pic, x: f64, y: f64) -> bool {
    let p = pic.at(x, y);
    p[3] > 250 && p[0] < 6 && p[1] < 6 && p[2] < 6
}

fn empty_at(pic: &Pic, x: f64, y: f64) -> bool {
    pic.at(x, y)[3] < 6
}

#[test]
fn a_deep_shape_beside_the_eyes_axis_shows_the_wall_that_faces_it() {
    // Face on, in a field of view of 45 degrees. The eye is over the pin, 1 inch to the left of the shape, so it sees the shape's left wall; the
    // back is farther away and so smaller: its left edge is at eye / (eye + depth) of the face's.
    let depth = pt(20.0);
    let eye = 2.0_f64.hypot(0.5).hypot(depth) / (45.0_f64.to_radians() / 2.0).sin();
    let back_left = 1.0 + eye / (eye + depth);
    let pic = drawn(seen_in(turned(beside(20.0), "2", 0.0, 0.0, 0.0), 45.0));
    assert!(green_at(&pic, (back_left + 2.0) / 2.0, 2.0), "the middle of the left wall");
    assert!(green_at(&pic, back_left + 0.01, 2.0) && green_at(&pic, 2.0 - 0.01, 2.0), "from the back's edge to the face's");
    assert!(empty_at(&pic, back_left - 0.03, 2.0), "nothing beyond the back's edge");
    assert!(black_at(&pic, 2.5, 2.0), "the face is the shape's own fill");
    // The top is at the eye's height or above it: no top wall.
    assert!(empty_at(&pic, 2.5, 2.52), "no wall above");
    assert_eq!(rows(&pic), []);
    // With no depth there is no wall.
    let flat = drawn(seen_in(turned(beside(0.0), "2", 0.0, 0.0, 0.0), 45.0));
    assert!(!green_at(&flat, (back_left + 2.0) / 2.0, 2.0));
}

#[test]
fn the_lift_from_the_ground_moves_the_turned_face() {
    // The face stands 12 pt above the ground plane that the pin is on, and the turn about the pin takes it
    // sin 30 x 12 pt = 6 pt to the right.
    let at = |sb: ShapeBuilder| turned(sb, "1", 30.0, 0.0, 0.0);
    let plain = ink(&drawn(at(square_at_pin())));
    let lifted = drawn(at(square_at_pin()).cell("DistanceFromGround", &in_points(12.0)));
    let moved = ink(&lifted);
    near(moved.x0 - plain.x0, pt(6.0), 0.004, "the left edge moved");
    near(moved.x1 - plain.x1, pt(6.0), 0.004, "the right edge moved");
    near(moved.y0 - plain.y0, 0.0, 0.004, "and no higher");
    assert_eq!(rows(&lifted), [], "the lift is drawn");
    // Face on, a parallel view shows nothing of it.
    let face_on = drawn(turned(square_at_pin(), "1", 0.0, 0.0, 0.0).cell("DistanceFromGround", &in_points(12.0)));
    same_pixels(&face_on, &drawn(square_at_pin()), "face on");
    assert_eq!(rows(&face_on), []);
    // An oblique view toward the top right (RotationType 4) shows a lifted face moved away from that corner, by half the lift along the diagonal.
    let oblique = drawn(turned(square_at_pin(), "4", 0.0, 0.0, 0.0).cell("DistanceFromGround", &in_points(12.0)));
    let by = pt(12.0) * FRAC_1_SQRT_2 / 2.0;
    let plain = ink(&drawn(square_at_pin()));
    near(ink(&oblique).x0 - plain.x0, -by, 0.004, "oblique, left edge");
    near(ink(&oblique).y1 - plain.y1, -by, 0.004, "oblique, top edge");
    assert_eq!(rows(&oblique), []);
}

#[test]
fn a_lift_brings_a_shape_nearer_the_eye_in_perspective() {
    // No turn: the face at height h is seen at eye / (eye - h) times its size.
    let eye = 0.5_f64.hypot(0.5) / (45.0_f64.to_radians() / 2.0).sin();
    let scale = eye / (eye - pt(20.0));
    let pic = drawn(seen_in(turned(square_at_pin(), "2", 0.0, 0.0, 0.0), 45.0).cell("DistanceFromGround", &in_points(20.0)));
    boxed(ink(&pic), Rect::new(2.0 - 0.5 * scale, 2.0 - 0.5 * scale, 2.0 + 0.5 * scale, 2.0 + 0.5 * scale), PX, "larger, about the pin");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_lift_past_the_eye_is_drawn_flat_and_said() {
    // The eye is 1.41 inches from the pin: a lift of 100 pt (1.39 inches) puts the face almost in it.
    let flat = drawn(square_at_pin());
    let pic = drawn(seen_in(turned(square_at_pin(), "2", 0.0, 0.0, 0.0), 60.0).cell("DistanceFromGround", &in_points(100.0)));
    same_pixels(&pic, &flat, "drawn flat");
    assert_eq!(rows(&pic), [(SkipKind::Rotation3d, 1)]);
}

#[test]
fn a_field_of_view_past_120_degrees_is_drawn_as_120_and_said() {
    let at = |fov: f64| drawn(seen_in(turned(square_at_pin(), "2", 30.0, 0.0, 0.0), fov));
    let (wide, widest) = (at(120.0), at(150.0));
    same_pixels(&widest, &wide, "150 as 120");
    assert_eq!(rows(&wide), []);
    assert_eq!(rows(&widest), [(SkipKind::Rotation3d, 1)]);
}

/// A 2 by 1 inch box with no fill and no line, its pin in the middle at (2, 2), showing two wide letters in black.
fn words() -> ShapeBuilder {
    centred(2.0, 2.0, 2.0, 1.0).cell("FillPattern", "0").text("WW").row_cell("Character", None, RowKey::Ix(0), "Size", "0.5").row_cell(
        "Character",
        None,
        RowKey::Ix(0),
        "Color",
        "#000000",
    )
}

/// The same, with its text block on the right half of the box: one inch square, its middle half an inch to the right of the pin.
fn words_on_the_right() -> ShapeBuilder {
    words()
        .cell("TxtPinX", "1.5")
        .cell("TxtPinY", "0.5")
        .cell("TxtLocPinX", "0.5")
        .cell("TxtLocPinY", "0.5")
        .cell("TxtWidth", "1")
        .cell("TxtHeight", "1")
}

#[test]
fn text_is_turned_with_its_face_unless_it_is_kept_flat() {
    // KeepTextFlat true and RotationXAngle 60 degrees: the text at its unturned size; false: narrowed to half its width.
    let flat = ink(&drawn(words()));
    assert!(flat.width() > 0.5, "the letters are drawn: {flat:?}");
    let at = |keep: &str| drawn(turned(words(), "1", 60.0, 0.0, 0.0).cell("KeepTextFlat", keep));
    let (follows, kept) = (at("0"), at("1"));
    let (follows_ink, kept_ink) = (ink(&follows), ink(&kept));
    near(follows_ink.width(), flat.width() / 2.0, 0.012, "narrowed to half its width");
    near(follows_ink.height(), flat.height(), 0.012, "as high as before");
    near(kept_ink.width(), flat.width(), 0.012, "kept at its size");
    near(kept_ink.height(), flat.height(), 0.012, "kept as high");
    near(kept_ink.center().x, flat.center().x, 0.012, "kept in its place: the block's middle is on the pin");
    assert_eq!(rows(&follows), [], "no row for the text");
    assert_eq!(rows(&kept), []);
}

#[test]
fn text_kept_flat_goes_to_where_the_middle_of_its_block_is_seen() {
    // The block's middle is half an inch right of the pin: turned 60 degrees about the vertical axis that place is a quarter of an inch.
    let flat = ink(&drawn(words_on_the_right()));
    let at = |keep: &str| ink(&drawn(turned(words_on_the_right(), "1", 60.0, 0.0, 0.0).cell("KeepTextFlat", keep)));
    let (follows, kept) = (at("0"), at("1"));
    near(follows.width(), flat.width() / 2.0, 0.012, "narrowed");
    near(follows.center().x, 2.0 + (flat.center().x - 2.0) / 2.0, 0.012, "turned about the pin");
    near(kept.width(), flat.width(), 0.012, "not narrowed");
    near(kept.center().x, flat.center().x - 0.25, 0.012, "moved by what the middle of its block moves");
}

#[test]
fn text_in_perspective_follows_the_face_or_stays_flat() {
    let flat = ink(&drawn(words()));
    // The box is 2 by 1 inches about the pin: its farthest corner is 1.118 inches from it.
    let reach = 1.0_f64.hypot(0.5);
    let on_the_face = |x: f64| 2.0 + pinhole(30.0, 60.0, (reach, 0.0), (x - 2.0, 0.0, 0.0)).0;
    let at = |keep: &str| ink(&drawn(seen_in(turned(words(), "2", 30.0, 0.0, 0.0), 60.0).cell("KeepTextFlat", keep)));
    let follows = at("0");
    near(follows.x0, on_the_face(flat.x0), 0.012, "the left of the letters on the face");
    near(follows.x1, on_the_face(flat.x1), 0.012, "the right of the letters on the face");
    assert!(follows.height() > flat.height(), "the letters on the near side are larger: {follows:?} {flat:?}");
    let kept = at("1");
    near(kept.x0, flat.x0, 0.012, "flat, left");
    near(kept.x1, flat.x1, 0.012, "flat, right");
    near(kept.height(), flat.height(), 0.012, "flat, height");
}

#[test]
fn the_fill_and_the_line_follow_the_projected_face_and_not_a_straight_map_of_it() {
    // A black square with a 4 pt red line, 30 degrees about the vertical axis in a field of view of 60 degrees. The straight map that fits the face
    // best at its middle puts the left edge at -0.433 inches from the pin; the face puts it at -0.526.
    let reach = 0.5_f64.hypot(0.5);
    let left = pinhole(30.0, 60.0, (reach, 0.0), (-0.5, 0.0, 0.0)).0;
    assert!((left + 0.526).abs() < 0.001, "{left}");
    let sb = seen_in(turned(square_at_pin(), "2", 30.0, 0.0, 0.0), 60.0)
        .cell("LinePattern", "1")
        .cell("LineWeight", &in_points(4.0))
        .cell("LineColor", "#FF0000");
    let pic = drawn(sb);
    let red = |x: f64| {
        let p = pic.at(2.0 + x, 2.0);
        p[3] > 250 && p[0] > 250 && p[1] < 6 && p[2] < 6
    };
    assert!(red(left + 0.015), "the line on the left edge of the face");
    assert!(black_at(&pic, 2.0 + left + 0.07, 2.0), "the fill reaches the line");
    assert!(empty_at(&pic, 2.0 + left - 0.045, 2.0), "nothing outside the line");
    // The right edge is the far one: 0.5 cos 30 / (1 + 0.25 / 1.414) = 0.368 from the pin, and the flat square's 0.5 is empty.
    let right = pinhole(30.0, 60.0, (reach, 0.0), (0.5, 0.0, 0.0)).0;
    assert!((right - 0.368).abs() < 0.001, "{right}");
    assert!(empty_at(&pic, 2.0 + right + 0.045, 2.0), "nothing past the far edge, where the flat square's edge is");
}

#[test]
fn the_reflection_copies_the_turned_text() {
    let pic = drawn(turned(words(), "1", 60.0, 0.0, 0.0).cell("ReflectionSize", "0.5").cell("ReflectionTrans", "0"));
    let flat = ink(&drawn(words()));
    // Below the box, which ends at y = 1.5, is the copy, faded out by y = 1. Its letters are as narrow as the turned text: half the flat width.
    let dark_between =
        |x0: f64, x1: f64| (0..100).any(|i| (0..200).any(|j| pic.at(x0 + (x1 - x0) * f64::from(i) / 99.0, 1.5 - 0.0025 * f64::from(j))[3] > 20));
    assert!(dark_between(1.9, 2.1), "a copy under the box, in the middle");
    let (inner, outer) = (flat.width() / 4.0 + 0.08, flat.width() / 2.0 - 0.05);
    assert!(!dark_between(2.0 + inner, 2.0 + outer) && !dark_between(2.0 - outer, 2.0 - inner), "no wider than the turned letters");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_picture_on_a_face_seen_in_perspective_is_placed_by_a_straight_map_and_said() {
    use crate::pictures::{foreign, picture, png_of};
    let png = png_of(8, 8, |x, y| if (x + y) % 2 == 0 { [255, 0, 0, 255] } else { [0, 0, 255, 255] });
    let sb = |kind: &str| {
        let shape = picture(1.5, 1.5, 1.0, 1.0, foreign("Image", "image/png", png.clone())).cell("LocPinX", "0.5").cell("LocPinY", "0.5");
        let shape = shape.cell("PinX", "2").cell("PinY", "2");
        let shape = turned(shape, kind, 30.0, 0.0, 0.0);
        if kind == "2" { seen_in(shape, 60.0) } else { shape }
    };
    let parallel = drawn(sb("1"));
    assert_eq!(rows(&parallel), [], "a parallel view puts it where the face is");
    let perspective = drawn(sb("2"));
    assert_eq!(rows(&perspective), [(SkipKind::Rotation3d, 1)], "the straight map of the face's middle places it");
    assert!(ink(&perspective).width() > 0.5, "and it is drawn");
}

#[test]
fn hostile_perspective_cells_do_not_stop_the_frame() {
    for value in ["1.#INF", "-1", "1e300", "-1e300", "NaN", "not a number", "1e-300", "0", "1e-9", "3.14159", "6.28"] {
        for depth in ["0", "0.5", "1e9"] {
            let sb = square_at_pin()
                .cell("RotationType", "2")
                .cell("Perspective", value)
                .cell("RotationXAngle", value)
                .cell("RotationYAngle", value)
                .cell("RotationZAngle", value)
                .cell("BevelDepthSize", depth)
                .cell("DistanceFromGround", value)
                .cell("KeepTextFlat", value)
                .text("A");
            let pic = drawn(sb);
            assert!(!pic.r.rgba_premul.is_empty(), "{value} {depth}");
        }
    }
    // A turn that puts a part of the solid at the eye.
    let sb = deep(turned(square_at_pin(), "2", 80.0, 80.0, 80.0), 400.0);
    assert!(!drawn(seen_in(sb, 120.0)).r.rgba_premul.is_empty());
}
