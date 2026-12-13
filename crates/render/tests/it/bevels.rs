//! The bevel: twelve profiles, the contour band and the light on a bevel's faces (`shape-effects.md`).
//!
//! The looks are DiaCraft's own project rules, so the tests compare colours at places named in points. A square of 72 pt, filled with a mid grey of 128, takes the Three Point rig
//! on Matte: a face turned square to the viewer shows 0.88 of the grey (113), a face tilted toward the upper left key more, one tilted away less. Every test draws with no paper
//! and at ten pixels to the point.

use std::f64::consts::SQRT_2;

use diacraft_render::SkipKind;
use diacraft_testkit::build::ShapeBuilder;

use crate::effects::{alpha_at, in_points, near, one, pt, rows, same_pixels, square};
use crate::support::*;

/// The grey a face square to the viewer shows under the Three Point rig on Matte: 128 by 0.35 + 0.75 cos 45.
const FACE: f64 = 128.0 * 0.8803;

/// The grey square with a top bevel of type `kind`, `size` points wide and high, lit with the Three Point rig at angle 0 on Matte.
fn bevelled(kind: u32, size: f64) -> ShapeBuilder {
    square()
        .cell("FillForegnd", "#808080")
        .cell("BevelTopType", &kind.to_string())
        .cell("BevelTopWidth", &in_points(size))
        .cell("BevelTopHeight", &in_points(size))
        .cell("BevelLightingType", "1")
        .cell("BevelLightingAngle", "0")
        .cell("BevelMaterialType", "1")
}

/// The red of the pixel `x` and `y` points from the square's middle (the square's middle is at (1, 1) inches).
fn red_at(pic: &Pic, x: f64, y: f64) -> f64 {
    f64::from(pic.at(1.0 + pt(x), 1.0 + pt(y))[0])
}

/// The red `d` points inside the left edge, along the middle.
fn inside_left(pic: &Pic, d: f64) -> f64 {
    red_at(pic, -36.0 + d, 0.0)
}

#[test]
fn a_bevel_lights_its_face_flat_and_each_side_of_its_band_by_its_slope() {
    // The bevel half: a 72 pt square, BevelTopType 5 (one straight slope), width and height 6 pt, Three Point at angle 0, no turn.
    let pic = one(bevelled(5, 6.0));
    // More than 6 pt inside the edge the face is one flat colour: 0.88 of the fill, not the fill's own colour.
    for (x, y) in [(0.0, 0.0), (-28.0, 0.0), (28.0, 0.0), (0.0, 28.0), (0.0, -28.0), (-28.0, 28.0)] {
        near(red_at(&pic, x, y), FACE, 1.5, &format!("the face at ({x}, {y})"));
    }
    // The band is 6 pt wide, lighter along the top and the left, which face the light, than along the bottom and the right.
    let (left, top) = (red_at(&pic, -33.0, 0.0), red_at(&pic, 0.0, 33.0));
    let (right, bottom) = (red_at(&pic, 33.0, 0.0), red_at(&pic, 0.0, -33.0));
    near(left, 126.7, 2.0, "the left band");
    near(top, 126.7, 2.0, "the top band");
    near(right, 58.9, 3.0, "the right band");
    near(bottom, 58.9, 3.0, "the bottom band");
    assert!(left > FACE + 5.0 && top > FACE + 5.0 && right < FACE - 30.0 && bottom < FACE - 30.0);
    near(red_at(&pic, -30.5, 0.0), 126.7, 2.0, "still the band 5.5 pt in");
    near(red_at(&pic, -29.5, 0.0), FACE, 1.5, "the face 6.5 pt in");
    // The shape is as big as it was: a bevel is cut into the 72 pt, not added round it.
    assert!(alpha_at(&pic, 0.5 + pt(0.3), 1.0) > 0.99 && alpha_at(&pic, 1.5 - pt(0.3), 1.0) > 0.99, "the band reaches the edge");
    assert!(alpha_at(&pic, 0.5 - pt(0.5), 1.0) < 0.02 && alpha_at(&pic, 1.5 + pt(0.5), 1.0) < 0.02, "and no further");
    assert_eq!(rows(&pic), [], "lighting 1 and material 1 are what is drawn");
}

#[test]
fn leftover_light_and_material_with_both_types_0_draw_nothing_and_say_nothing() {
    // Both types 0, lighting 1 and material 2: no bevel.
    let plain = one(square().cell("FillForegnd", "#808080"));
    let leftovers = one(square()
        .cell("FillForegnd", "#808080")
        .cell("BevelTopType", "0")
        .cell("BevelBottomType", "0")
        .cell("BevelTopWidth", &in_points(6.0))
        .cell("BevelTopHeight", &in_points(6.0))
        .cell("BevelLightingType", "1")
        .cell("BevelMaterialType", "2"));
    same_pixels(&leftovers, &plain, "no bevel");
    assert_eq!(rows(&leftovers), []);
}

#[test]
fn light_and_material_of_0_draw_as_the_three_point_rig_and_matte() {
    // The owner's ruling (a): a bevel whose lighting and material are 0 looks as one whose are 1, and says nothing.
    let stand_in = one(bevelled(5, 6.0));
    let zero = one(bevelled(5, 6.0).cell("BevelLightingType", "0").cell("BevelMaterialType", "0"));
    same_pixels(&zero, &stand_in, "0 and 1");
    assert_eq!(rows(&zero), []);
}

#[test]
fn every_light_and_material_of_the_tables_is_drawn_and_says_nothing() {
    for lighting in 0..=15 {
        let pic = one(bevelled(5, 6.0).cell("BevelLightingType", &lighting.to_string()));
        assert_eq!(rows(&pic), [], "lighting {lighting}");
    }
    for material in 0..=11 {
        let pic = one(bevelled(5, 6.0).cell("BevelMaterialType", &material.to_string()));
        assert_eq!(rows(&pic), [], "material {material}");
    }
}

#[test]
fn a_light_or_a_material_of_a_number_there_is_none_of_is_said_once_and_drawn_as_0() {
    for (cell, value) in [("BevelLightingType", "16"), ("BevelMaterialType", "12"), ("BevelLightingType", "-1"), ("BevelMaterialType", "99")] {
        let pic = one(bevelled(5, 6.0).cell(cell, value));
        assert_eq!(rows(&pic), [(SkipKind::Bevel, 1)], "{cell} {value}");
        same_pixels(&pic, &one(bevelled(5, 6.0)), cell);
    }
}

#[test]
fn each_lighting_rig_lights_the_face_and_the_sides_of_a_band_by_its_own_shares() {
    // The Lights, on a grey of 128: the face, the left band (which faces an upper left key) and the right band of the straight 45 degree
    // slope. Neutral rigs 2 to 6 have one key each of their own, 12 is flat, 13 has a second key from the upper right, 14 glows, 15 is bright.
    for (lighting, face, left, right) in [
        (1, 112.7, 126.7, 58.9),
        (2, 111.9, 123.2, 68.9),
        (3, 115.7, 125.1, 79.8),
        (4, 100.7, 117.5, 36.1),
        (5, 110.8, 125.8, 53.4),
        (6, 102.5, 118.5, 41.5),
        (12, 128.0, 128.0, 128.0),
        (13, 128.9, 102.4, 102.4),
        (14, 129.6, 135.2, 108.0),
        (15, 125.8, 133.3, 97.1),
    ] {
        let pic = one(bevelled(5, 6.0).cell("BevelLightingType", &lighting.to_string()));
        near(red_at(&pic, 0.0, 0.0), face, 1.5, &format!("lighting {lighting}: the face"));
        near(red_at(&pic, -33.0, 0.0), left, 2.0, &format!("lighting {lighting}: the left band"));
        near(red_at(&pic, 33.0, 0.0), right, 2.0, &format!("lighting {lighting}: the right band"));
    }
    // The two keys of Two Point meet on the top, and neither reaches the bottom much.
    let two = one(bevelled(5, 6.0).cell("BevelLightingType", "13"));
    near(red_at(&two, 0.0, 33.0), 147.7, 2.0, "two point: the top band");
    near(red_at(&two, 0.0, -33.0), 57.1, 2.0, "two point: the bottom band");
}

#[test]
fn a_warm_or_a_cool_rig_tints_the_faces() {
    // Lighting 7 to 9 are warm and 10 and 11 cool, each with a key of 0.7 and an ambient share of 0.35: the face's share of grey 128 is 108.2 and
    // the tint takes from its green and blue (warm) or its red and green (cool).
    let colour = |lighting: &str| {
        let pic = one(bevelled(5, 6.0).cell("BevelLightingType", lighting));
        let p = pic.at(1.0, 1.0);
        [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])]
    };
    for lighting in ["7", "8", "9"] {
        let [r, g, b] = colour(lighting);
        near(r, 108.2, 1.5, &format!("{lighting} red"));
        near(g, 101.7, 1.5, &format!("{lighting} green"));
        near(b, 90.8, 1.5, &format!("{lighting} blue"));
    }
    for lighting in ["10", "11"] {
        let [r, g, b] = colour(lighting);
        near(r, 93.0, 1.5, &format!("{lighting} red"));
        near(g, 100.6, 1.5, &format!("{lighting} green"));
        near(b, 108.2, 1.5, &format!("{lighting} blue"));
    }
}

#[test]
fn the_lighting_angle_turns_the_key_light_clockwise_about_the_view() {
    // At 90 degrees the upper left key comes from the upper right, and at 180 from the lower right. The face keeps its share.
    let bands = |pic: &Pic| (red_at(pic, -33.0, 0.0), red_at(pic, 0.0, 33.0), red_at(pic, 33.0, 0.0), red_at(pic, 0.0, -33.0));
    let (bright, dim) = (126.7, 58.9);
    for (angle, left, top, right, bottom) in
        [("0", bright, bright, dim, dim), ("90", dim, bright, bright, dim), ("180", dim, dim, bright, bright), ("270", bright, dim, dim, bright)]
    {
        let pic = one(bevelled(5, 6.0).cell("BevelLightingAngle", angle));
        let (l, t, r, b) = bands(&pic);
        for (got, want, side) in [(l, left, "left"), (t, top, "top"), (r, right, "right"), (b, bottom, "bottom")] {
            near(got, want, 3.0, &format!("{angle} degrees: the {side} band"));
        }
        near(red_at(&pic, 0.0, 0.0), FACE, 1.5, "the face");
        assert_eq!(rows(&pic), []);
    }
    // A cell whose unit is degrees holds radians.
    let radians = one(bevelled(5, 6.0).cell_u("BevelLightingAngle", &std::f64::consts::PI.to_string(), "DEG"));
    same_pixels(&radians, &one(bevelled(5, 6.0).cell("BevelLightingAngle", "180")), "pi radians are 180 degrees");
    // A whole turn and more is what is left of it.
    same_pixels(&one(bevelled(5, 6.0).cell("BevelLightingAngle", "450")), &one(bevelled(5, 6.0).cell("BevelLightingAngle", "90")), "450 and 90");
}

#[test]
fn each_material_answers_the_light_in_its_own_way() {
    // The Materials on grey 128 face on, Three Point: matte 128 x 0.880; plastic 0.9 diffuse and a white highlight; metal 0.7 diffuse and
    // a highlight in its own colour; powder 0.95 and a faint one; flat no shading at all.
    for (material, face) in [("1", 112.7), ("3", 121.6), ("4", 95.6), ("9", 122.2), ("7", 128.0)] {
        let pic = one(bevelled(5, 6.0).cell("BevelMaterialType", material));
        near(red_at(&pic, 0.0, 0.0), face, 1.5, &format!("material {material}: the face"));
    }
    // Flat shades nothing: the bands are the fill's own colour too, and the light is not seen.
    let flat = one(bevelled(5, 6.0).cell("BevelMaterialType", "7").cell("BevelLightingType", "4"));
    for (x, y) in [(0.0, 0.0), (-33.0, 0.0), (33.0, 0.0), (0.0, 33.0), (0.0, -33.0)] {
        near(red_at(&flat, x, y), 128.0, 1.0, &format!("flat at ({x}, {y})"));
    }
    // Warm matte is matte with a warm tint.
    let p = one(bevelled(5, 6.0).cell("BevelMaterialType", "2")).at(1.0, 1.0);
    near(f64::from(p[0]), 112.7, 1.5, "warm matte red");
    near(f64::from(p[1]), 105.9, 1.5, "warm matte green");
    near(f64::from(p[2]), 94.7, 1.5, "warm matte blue");
}

#[test]
fn a_translucent_powder_and_a_clear_material_let_the_page_through() {
    for (material, opacity) in [("10", 0.7), ("11", 0.4)] {
        let pic = one(bevelled(5, 6.0).cell("BevelMaterialType", material));
        near(alpha_at(&pic, 1.0, 1.0), opacity, 0.02, &format!("material {material}: the face"));
        near(alpha_at(&pic, 0.5 + pt(3.0), 1.0), opacity, 0.03, &format!("material {material}: the band"));
    }
}

#[test]
fn a_dark_edge_material_darkens_the_faces_turned_toward_the_outline() {
    // The face is as matte's; the 45 degree band is darker by half of what it is turned: 126.7 x (1 - 0.5 x (1 - 0.707)) on the left.
    let pic = one(bevelled(5, 6.0).cell("BevelMaterialType", "5"));
    near(red_at(&pic, 0.0, 0.0), FACE, 1.5, "the face");
    near(red_at(&pic, -33.0, 0.0), 108.2, 2.0, "the left band");
    near(red_at(&pic, 33.0, 0.0), 50.2, 2.0, "the right band");
}

#[test]
fn a_soft_edge_material_fades_the_walls_and_nothing_else() {
    // A top bevel and a depth of 20 pt, turned to show the right wall: the face is whole, the wall half there.
    let sb = crate::three_d::turned(crate::three_d::deep(crate::three_d::mid_square(), 20.0), "1", -30.0, 0.0, 0.0)
        .cell("FillForegnd", "#808080")
        .cell("BevelTopType", "5")
        .cell("BevelTopWidth", &in_points(4.0))
        .cell("BevelTopHeight", &in_points(4.0))
        .cell("BevelMaterialType", "6");
    let pic = one(sb);
    near(alpha_at(&pic, 1.0, 1.0), 1.0, 0.01, "the face");
    near(alpha_at(&pic, 1.0 + pt(37.0), 1.0), 0.5, 0.03, "the wall");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_wireframe_material_strokes_the_edges_of_the_faces_and_fills_nothing() {
    let pic = one(bevelled(5, 12.0).cell("BevelMaterialType", "8"));
    // The middle of the face is empty, and so is the middle of a band.
    assert!(alpha_at(&pic, 1.0, 1.0) < 0.02, "no face: {}", alpha_at(&pic, 1.0, 1.0));
    assert!(alpha_at(&pic, 0.5 + pt(6.0), 1.0) < 0.02, "no band");
    // The edge of the face, 12 pt inside the outline, and the outline itself, are drawn in the shape's colour.
    for d in [12.0, 0.1] {
        let p = pic.at(0.5 + pt(d), 1.0);
        assert!(p[3] > 200 && f64::from(p[0]) > 90.0 && f64::from(p[0]) < 160.0, "the edge {d} pt in: {p:?}");
    }
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_gradient_on_a_lit_face_keeps_its_colours_in_the_light() {
    // The face is the shape's own paint, lit: a gradient from red to blue is dimmed as one, each stop by the same share.
    let sb = bevelled(5, 6.0)
        .cell("FillForegnd", "#FF0000")
        .cell("FillBkgnd", "#0000FF")
        .cell("FillPattern", "1")
        .cell("FillGradientEnabled", "1")
        .cell("FillGradientAngle", "0")
        .cell("FillGradientDir", "0");
    let pic = one(sb);
    let (left, right) = (pic.at(1.0 - pt(24.0), 1.0), pic.at(1.0 + pt(24.0), 1.0));
    assert!(left[0] > left[2] + 100 && right[2] > right[0] + 100, "red to blue: {left:?} {right:?}");
    // 255 x 0.88 = 224 is the most a channel shows.
    assert!(left[0] <= 226 && right[2] <= 226, "dimmed: {left:?} {right:?}");
}

#[test]
fn an_oblique_view_lights_its_front_face_as_it_is_seen() {
    // The front face of an oblique view is not turned: it is lit as one face on, not by the shear the view is built with.
    let pic = one(bevelled(5, 6.0)
        .cell("PinX", "1")
        .cell("PinY", "1")
        .cell("LocPinX", "0.5")
        .cell("LocPinY", "0.5")
        .cell("RotationType", "4")
        .cell("BevelDepthSize", &in_points(10.0)));
    near(red_at(&pic, 0.0, 0.0), FACE, 1.5, "the face");
    near(red_at(&pic, -33.0, 0.0), 126.7, 2.5, "the left band");
}

#[test]
fn each_of_the_twelve_bevel_types_draws_a_profile_of_its_own() {
    // Twelve 72 pt squares filled with grey 128, no turn, types 1 to 12, 12 pt wide and high, lit at angle 0 on Matte. The shade along the
    // horizontal line through the middle, at 0.5, 1.5, ... 11.5 pt inside the left edge.
    let samples: Vec<Vec<f64>> = (1..=12)
        .map(|kind| {
            let pic = one(bevelled(kind, 12.0));
            (0..12).map(|i| inside_left(&pic, 0.5 + f64::from(i))).collect()
        })
        .collect();
    for (i, own) in samples.iter().enumerate() {
        // The band shows: a sample differs from the face by more than 2 of 255.
        assert!(own.iter().any(|v| (v - FACE).abs() > 2.0), "type {} shows no band: {own:?}", i + 1);
        for (j, other) in samples.iter().enumerate().skip(i + 1) {
            let apart = own.iter().zip(other).any(|(a, b)| (a - b).abs() > 2.0);
            assert!(apart, "types {} and {} look alike: {own:?} {other:?}", i + 1, j + 1);
        }
    }
}

#[test]
fn the_convex_profile_is_steep_at_the_outer_edge_and_the_concave_one_at_the_face() {
    // A profile read from the face outward, not from the outer edge in, swaps them. Steep is darker here: it turns away from the key light.
    let (convex, concave) = (one(bevelled(1, 12.0)), one(bevelled(8, 12.0)));
    let (outer, inner) = (|pic: &Pic| inside_left(pic, 0.5), |pic: &Pic| inside_left(pic, 11.5));
    assert!(outer(&convex) < inner(&convex) - 3.0, "convex: {} then {}", outer(&convex), inner(&convex));
    assert!(outer(&concave) > inner(&concave) + 3.0, "concave: {} then {}", outer(&concave), inner(&concave));
}

#[test]
fn a_bevel_hides_the_soft_edges_and_says_nothing_of_them() {
    // BevelTopType 1 and SoftEdgesSize 10 pt: no soft edge drawn and no row; with BevelTopType 0 the soft edge shows.
    let sized = || bevelled(1, 6.0).cell("SoftEdgesSize", &in_points(10.0));
    let pic = one(sized());
    assert!(alpha_at(&pic, 0.5 + pt(0.4), 1.0) > 0.99, "the edge is not faded");
    assert_eq!(rows(&pic), []);
    same_pixels(&pic, &one(bevelled(1, 6.0)), "the same as the bevel alone");
    let soft = one(sized().cell("BevelTopType", "0"));
    assert!(alpha_at(&soft, 0.5 + pt(0.4), 1.0) < 0.7, "with no bevel the soft edge is drawn");
}

#[test]
fn a_bevel_of_no_width_or_no_height_draws_the_shape_as_it_was_and_says_nothing() {
    let plain = one(square().cell("FillForegnd", "#808080"));
    for (width, height) in [(0.0, 6.0), (6.0, 0.0), (0.0, 0.0)] {
        let pic = one(bevelled(5, 6.0).cell("BevelTopWidth", &in_points(width)).cell("BevelTopHeight", &in_points(height)));
        same_pixels(&pic, &plain, &format!("{width} by {height}"));
        assert_eq!(rows(&pic), [], "{width} by {height}");
    }
}

#[test]
fn a_bottom_bevel_is_hidden_face_on_and_shows_as_a_sloped_band_beyond_the_wall_when_turned() {
    // BevelBottomType 5, BevelTopType 0. Face on, the same pixels as with BevelBottomType 0, and no row.
    let bottom = |kind: &str| {
        square()
            .cell("PinX", "1")
            .cell("PinY", "1")
            .cell("LocPinX", "0.5")
            .cell("LocPinY", "0.5")
            .cell("FillForegnd", "#808080")
            .cell("BevelBottomType", kind)
            .cell("BevelBottomWidth", &in_points(6.0))
            .cell("BevelBottomHeight", &in_points(6.0))
            .cell("BevelDepthSize", &in_points(12.0))
    };
    let flat = one(bottom("0"));
    let face_on = one(bottom("5"));
    same_pixels(&face_on, &flat, "the bottom bevel lies behind the face");
    assert_eq!(rows(&face_on), []);
    // RotationType 1, RotationXAngle 60 degrees, width and height 6 pt, BevelDepthSize 12 pt: the back face's edge in view as a sloped band beyond the side wall.
    let turned = |kind: &str| {
        one(bottom(kind).cell("RotationType", "1").cell("RotationXAngle", &60.0_f64.to_radians().to_string()).cell("BevelDepthColor", "#00FF00"))
    };
    let (without, with) = (turned("0"), turned("5"));
    // The wall ends 36 cos 60 + 12 sin 60 = 28.4 pt from the middle; the bevel's foot at 18 pt back and 6 pt in reaches 15 + 15.6 = 30.6.
    assert!(without.is(1.0 - pt(27.5), 1.0, (0, 255, 0), 3), "the wall");
    assert!(alpha_at(&without, 1.0 - pt(29.5), 1.0) < 0.02, "and nothing beyond it");
    let p = with.at(1.0 - pt(29.5), 1.0);
    assert!(p[3] > 250 && p[1] < 200, "the sloped band, lit and in the shape's colour and not the wall's: {p:?}");
    assert!(alpha_at(&with, 1.0 - pt(31.5), 1.0) < 0.02, "it ends at 30.6");
    assert_eq!(rows(&with), []);
}

#[test]
fn a_top_and_a_bottom_bevel_of_different_sizes_are_both_drawn() {
    // Two parts, built one over the other: a top bevel of 6 pt and a bottom one of 4 pt over a 10 pt depth, turned 60 degrees.
    let sb = square()
        .cell("PinX", "1")
        .cell("PinY", "1")
        .cell("LocPinX", "0.5")
        .cell("LocPinY", "0.5")
        .cell("FillForegnd", "#808080")
        .cell("BevelTopType", "1")
        .cell("BevelTopWidth", &in_points(6.0))
        .cell("BevelTopHeight", &in_points(6.0))
        .cell("BevelBottomType", "5")
        .cell("BevelBottomWidth", &in_points(4.0))
        .cell("BevelBottomHeight", &in_points(4.0))
        .cell("BevelDepthSize", &in_points(10.0))
        .cell("BevelDepthColor", "#00FF00")
        .cell("RotationType", "1")
        .cell("RotationXAngle", &60.0_f64.to_radians().to_string());
    let pic = one(sb);
    // The wall is 10 pt deep: its far edge is 36 cos 60 + 10 sin 60 = 26.7 pt from the middle. The bottom bevel reaches 32 cos 60 + 14 sin 60 = 28.1 pt.
    assert!(pic.is(1.0 - pt(22.0), 1.0, (0, 255, 0), 3), "the wall");
    let p = pic.at(1.0 - pt(27.5), 1.0);
    assert!(p[3] > 250 && p[1] < 200, "the bottom bevel beyond the wall: {p:?}");
    assert!(alpha_at(&pic, 1.0 - pt(29.0), 1.0) < 0.02);
    assert_eq!(rows(&pic), []);
}

#[test]
fn the_contour_is_a_band_of_its_colour_round_the_bevelled_shape() {
    // Red, 3 pt, with a bevel: a band 3 pt wide outside the 72 pt square.
    let contoured =
        |kind: &str| bevelled(5, 6.0).cell("BevelTopType", kind).cell("BevelContourSize", &in_points(3.0)).cell("BevelContourColor", "#FF0000");
    let pic = one(contoured("5"));
    let p = pic.at(0.5 - pt(1.5), 1.0);
    assert!(p[3] > 250 && p[0] > 250 && p[1] < 6 && p[2] < 6, "the band is red: {p:?}");
    assert!(alpha_at(&pic, 0.5 - pt(3.6), 1.0) < 0.02, "it is 3 pt wide");
    assert!(pic.at(0.5 + pt(2.0), 1.0)[1] > 50, "the bevel's band is not red");
    // With both types 0 there is no contour, and nothing to say.
    let none = one(contoured("0"));
    assert!(alpha_at(&none, 0.5 - pt(1.5), 1.0) < 0.02, "a contour counts with a bevel");
    same_pixels(&none, &one(square().cell("FillForegnd", "#808080")), "nothing at all");
    assert_eq!(rows(&none), []);
    assert_eq!(rows(&pic), []);
}

#[test]
fn the_contour_follows_the_outline_of_a_turned_solid() {
    // A flat square turned 60 degrees about the vertical axis is 36 pt wide; a 2 pt contour makes it 40 and leaves it 72 high plus 4.
    let sb = square()
        .cell("PinX", "1")
        .cell("PinY", "1")
        .cell("LocPinX", "0.5")
        .cell("LocPinY", "0.5")
        .cell("RotationType", "1")
        .cell("RotationXAngle", &60.0_f64.to_radians().to_string())
        .cell("BevelContourSize", &in_points(2.0))
        .cell("BevelContourColor", "#00FF00");
    let pic = one(sb);
    assert!(pic.is(1.0 + pt(19.0), 1.0, (0, 255, 0), 3), "the band beside the narrow face");
    assert!(pic.is(1.0, 1.0 + pt(37.0), (0, 255, 0), 3), "and above it");
    assert!(alpha_at(&pic, 1.0 + pt(21.0), 1.0) < 0.02 && alpha_at(&pic, 1.0, 1.0 + pt(39.0)) < 0.02);
    assert!(pic.is(1.0, 1.0, (0, 0, 0), 3), "the face is the shape's own black");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_bevel_on_a_round_shape_is_drawn_whole() {
    // An ellipse: the band goes all the way round, and its light changes with the way the edge faces.
    let ellipse = vec![("Ellipse", vec![("X", 0.5), ("Y", 0.5), ("A", 1.0), ("B", 0.5), ("C", 0.5), ("D", 1.0)])];
    let sb = geometry_of(shape_at(1, 0.5, 0.5, 1.0, 1.0), ellipse)
        .cell("FillForegnd", "#808080")
        .cell("LinePattern", "0")
        .cell("BevelTopType", "5")
        .cell("BevelTopWidth", &in_points(8.0))
        .cell("BevelTopHeight", &in_points(8.0));
    let pic = one(sb);
    let (upper_left, lower_right) =
        (red_at(&pic, -36.0 / SQRT_2 + 3.0, 36.0 / SQRT_2 - 3.0), red_at(&pic, 36.0 / SQRT_2 - 3.0, -36.0 / SQRT_2 + 3.0));
    assert!(upper_left > lower_right + 40.0, "{upper_left} against {lower_right}");
    near(red_at(&pic, 0.0, 0.0), FACE, 1.5, "the face");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_profile_with_a_groove_draws_every_piece_of_it() {
    // Types 9 and 10 have V grooves whose pieces descend toward the face, steeply enough to have their normals turned the wrong way by `craft-effects`, which then leaves the
    // face out: the page shows through where it was. Every sample along the band is opaque.
    for kind in [9, 10] {
        let pic = one(bevelled(kind, 12.0));
        for i in 0..48 {
            let d = 0.125 + 0.25 * f64::from(i);
            assert!(alpha_at(&pic, 0.5 + pt(d), 1.0) > 0.99, "type {kind} has a gap {d} pt inside the left edge");
        }
    }
    // The riblet's first groove, from 0.5 to 0.6 of the width (6 to 7.2 pt), faces away from the key light: 0.46 of the grey.
    near(inside_left(&one(bevelled(10, 12.0)), 6.5), 58.9, 3.0, "the groove's descending piece");
}

#[test]
fn a_bevel_seen_in_perspective_is_drawn_with_its_light() {
    // `RotationType` 2 with a field of view of 45 degrees and the square straight on: the face and the band look as they do in a
    // parallel view, the band a little larger toward the eye. Nothing is said.
    let in_perspective = |sb: ShapeBuilder| {
        sb.cell("PinX", "1")
            .cell("PinY", "1")
            .cell("LocPinX", "0.5")
            .cell("LocPinY", "0.5")
            .cell("RotationType", "2")
            .cell("Perspective", &45.0_f64.to_radians().to_string())
    };
    let pic = one(in_perspective(bevelled(5, 6.0)));
    assert_eq!(rows(&pic), []);
    near(red_at(&pic, 0.0, 0.0), FACE, 1.5, "the face");
    near(red_at(&pic, -33.0, 0.0), 126.7, 2.5, "the left band");
    near(red_at(&pic, 33.0, 0.0), 58.9, 3.5, "the right band");
    // Turned 30 degrees about the vertical axis, with a depth: drawn, the face in the middle, and nothing said.
    let turned =
        one(in_perspective(bevelled(1, 6.0)).cell("RotationXAngle", &30.0_f64.to_radians().to_string()).cell("BevelDepthSize", &in_points(12.0)));
    assert_eq!(rows(&turned), []);
    assert!(alpha_at(&turned, 1.0, 1.0) > 0.99, "the face is drawn");
    // A positive turn shows the left wall, so the face turns 30 degrees to the right, away from the upper left key: 128 by 0.35 + 0.75 (0.707 cos 30
    // - 0.5 sin 30).
    near(red_at(&turned, 0.0, 0.0), 79.6, 3.0, "the face, turned away from the light");
}

#[test]
fn hostile_bevel_cells_do_not_stop_the_frame() {
    for value in ["1.#INF", "-1", "1e300", "-1e300", "NaN", "not a number", "1e-300", "0", "13", "2.5"] {
        let sb = bevelled(5, 6.0)
            .cell("BevelTopType", value)
            .cell("BevelTopWidth", value)
            .cell("BevelTopHeight", value)
            .cell("BevelBottomType", value)
            .cell("BevelBottomWidth", value)
            .cell("BevelBottomHeight", value)
            .cell("BevelContourSize", value)
            .cell("BevelDepthSize", value);
        let pic = one(sb);
        assert!(!pic.r.rgba_premul.is_empty(), "{value}");
    }
}
