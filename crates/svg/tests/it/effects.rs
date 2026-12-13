//! Glow, soft edges, reflection and the inner shadow in SVG: filters and masks, and no picture of the shape (`shape-effects.md`).

use diacraft_opc::xml::El;
use diacraft_svg::SvgOptions;

use crate::support::*;

fn square() -> diacraft_testkit::build::ShapeBuilder {
    rect(1, 1.0, 1.0, 1.0, 1.0).cell("FillForegnd", "#FF0000").cell("LinePattern", "0")
}

fn exported(sb: diacraft_testkit::build::ShapeBuilder) -> (Vec<diacraft_render::Skipped>, El) {
    let (out, root) = export(&one_page(vec![sb]), &SvgOptions::default());
    (out.skipped, root)
}

fn number(el: &El, name: &str) -> f64 {
    attr(el, name).parse().expect("a number")
}

/// The id a `url(#...)` reference names.
fn target(reference: &str) -> &str {
    reference.strip_prefix("url(#").and_then(|r| r.strip_suffix(')')).unwrap_or_else(|| panic!("not a reference: {reference}"))
}

fn by_id<'a>(root: &'a El, local: &str, id: &str) -> &'a El {
    named(root, local).into_iter().find(|e| e.attr("id") == Some(id)).unwrap_or_else(|| panic!("no <{local}> with id {id}"))
}

/// The one element that wears a mask.
fn masked(root: &El) -> &El {
    let found: Vec<_> = all(root).into_iter().filter(|e| e.attr("mask").is_some()).collect();
    assert_eq!(found.len(), 1, "one masked group");
    found[0]
}

#[test]
fn a_glow_is_a_blur_under_a_mask_that_keeps_it_outside_the_shape() {
    let sb = square().cell("GlowSize", "0.1").cell("GlowColor", "#0000FF").cell("GlowColorTrans", "0.25");
    let (skipped, root) = exported(sb);
    assert!(skipped.is_empty(), "{skipped:?}");
    assert!(named(&root, "image").is_empty(), "vectors, not a picture of the glow");
    // The blur: a deviation of a quarter of the size, in pixels at 96 to the inch.
    let blur = named(&root, "feGaussianBlur");
    assert_eq!(blur.len(), 1);
    assert!(close(number(blur[0], "stdDeviation"), 0.1 / 4.0 * 96.0), "{:?}", blur[0].attrs);
    // The mask: white where the glow shows, black on the square.
    let group = masked(&root);
    let mask = by_id(&root, "mask", target(attr(group, "mask")));
    let black: Vec<_> = named(mask, "path").into_iter().filter(|p| p.attr("fill") == Some("#000000")).collect();
    assert!(!black.is_empty(), "the silhouette is cut out of the mask");
    // The group carries the opacity, and the shape comes after the glow.
    assert!(close(number(group, "opacity"), 0.75), "{:?}", group.attrs);
    let in_order = all(&root);
    let group_at = in_order.iter().position(|e| std::ptr::eq(*e, group)).expect("in the tree");
    let shape_at = in_order.iter().rposition(|e| e.attr("fill") == Some("#ff0000")).expect("the shape");
    assert!(group_at < shape_at, "the glow is behind the shape");
}

#[test]
fn soft_edges_are_a_mask_of_the_shape_shrunk_and_blurred() {
    let sb = square().cell("SoftEdgesSize", "0.1");
    let (skipped, root) = exported(sb);
    assert!(skipped.is_empty(), "{skipped:?}");
    assert!(named(&root, "image").is_empty());
    let group = masked(&root);
    // The shape's own paint is inside the masked group.
    assert!(all(group).iter().any(|e| e.attr("fill") == Some("#ff0000")), "the fill is what fades");
    let mask = by_id(&root, "mask", target(attr(group, "mask")));
    let blur = named(&root, "feGaussianBlur");
    assert_eq!(blur.len(), 1);
    assert!(close(number(blur[0], "stdDeviation"), 0.1 / 4.0 * 96.0));
    // The silhouette in the mask is the square [96, 192] shrunk by half the size on each side (4.8 pixels), under the blur.
    let white: Vec<_> = named(mask, "path").into_iter().filter(|p| p.attr("fill") == Some("#ffffff")).collect();
    assert_eq!(white.len(), 1, "one silhouette");
    let (x0, y0, x1, y1) = bbox(attr(white[0], "d"));
    assert!(close(x0, 100.8) && close(x1, 187.2) && close(y1 - y0, 86.4), "{:?}", (x0, y0, x1, y1));
    assert!(all(mask).iter().any(|e| e.attr("filter").is_some()), "blurred inside the mask");
}

#[test]
fn a_shape_without_effects_has_no_mask_and_no_filter() {
    let (_, root) = exported(square());
    assert!(named(&root, "mask").is_empty() && named(&root, "filter").is_empty());
}

/// Where a gradient's or a group's `matrix(...)` takes the point `(x, y)`.
fn through(matrix: &str, x: f64, y: f64) -> (f64, f64) {
    let m = numbers(matrix);
    assert_eq!(m.len(), 6, "a matrix: {matrix}");
    (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5])
}

/// The two ends of the one gradient in a mask, as `(height in the file, opacity)`, the higher end first.
fn ramp(root: &El) -> [(f64, f64); 2] {
    assert_eq!(named(root, "mask").len(), 1, "one mask");
    let mask = named(root, "mask")[0];
    let painted: Vec<_> = all(mask).into_iter().filter(|e| e.attr("fill").is_some_and(|f| f.starts_with("url("))).collect();
    assert_eq!(painted.len(), 1, "one ramp");
    let gradient = by_id(root, "linearGradient", target(attr(painted[0], "fill")));
    let matrix = attr(gradient, "gradientTransform");
    let y = |a: &str, b: &str| through(matrix, number(gradient, a), number(gradient, b)).1;
    let stops = named(gradient, "stop");
    assert_eq!(stops.len(), 2);
    let opacity = |stop: &El| stop.attr("stop-opacity").map_or(1.0, |o| o.parse().expect("a number"));
    let end = |stop: &El| {
        assert_eq!(stop.attr("stop-color"), Some("#ffffff"), "white: the mask keeps as much as the ramp says");
        (if number(stop, "offset") < 0.5 { y("x1", "y1") } else { y("x2", "y2") }, opacity(stop))
    };
    let mut ends = [end(stops[0]), end(stops[1])];
    ends.sort_by(|a, b| a.0.total_cmp(&b.0));
    ends
}

#[test]
fn a_reflection_is_a_mirrored_group_under_a_linear_mask() {
    // Size 0.5, transparency 0.2, no blur, a shape 100 pt high. Its bottom is 2 in up a page of 4 in, so the mirror line is 192 down the file
    // and 50 pt below it is 66.67 farther.
    let high = 100.0 / 72.0;
    let reflected = || {
        let sb = rect(1, 1.0, 2.0, 1.0, high).cell("FillForegnd", "#FF0000").cell("LinePattern", "0");
        sb.cell("ReflectionSize", "0.5").cell("ReflectionTrans", "0.2").cell("ReflectionDist", "0")
    };
    let (skipped, root) = exported(reflected().cell("ReflectionBlur", "0"));
    assert!(skipped.is_empty(), "{skipped:?}");
    assert!(named(&root, "image").is_empty(), "vectors, not a picture of the reflection");
    assert!(named(&root, "filter").is_empty(), "no blur, no filter");
    let [(top, at_top), (foot, at_foot)] = ramp(&root);
    assert!(close(top, 192.0) && close(at_top, 0.8), "0.8 at the mirror line: {top} {at_top}");
    assert!(close(foot, 192.0 + 50.0 / 72.0 * 96.0) && close(at_foot, 0.0), "0 at 50 pt below: {foot} {at_foot}");
    // The copy is the shape's own paint, mirrored by the group's transform about that line.
    let group = masked(&root);
    let mirrored: Vec<_> = all(group).into_iter().filter(|e| e.attr("transform").is_some()).collect();
    assert_eq!(mirrored.len(), 1, "one mirrored group");
    let m = numbers(attr(mirrored[0], "transform"));
    assert!(close(m[0], 1.0) && close(m[1], 0.0) && close(m[2], 0.0) && close(m[3], -1.0), "{m:?}");
    assert!(close(m[4], 0.0) && close(m[5], 384.0), "about y = 192: {m:?}");
    assert!(all(mirrored[0]).iter().any(|e| e.attr("fill") == Some("#ff0000")), "the fill is in it");
    // Behind the shape: the shape's own paint comes after the whole group.
    let in_order = all(&root);
    let group_at = in_order.iter().position(|e| std::ptr::eq(*e, group)).expect("in the tree");
    let shape_at = in_order.iter().rposition(|e| e.attr("fill") == Some("#ff0000")).expect("the shape");
    assert!(group_at + all(group).len() <= shape_at, "after the reflection, not inside it");

    // With a blur of 3 pt, a deviation of 2 pt.
    let (skipped, root) = exported(reflected().cell("ReflectionBlur", &(3.0_f64 / 72.0).to_string()));
    assert!(skipped.is_empty(), "{skipped:?}");
    let blur = named(&root, "feGaussianBlur");
    assert_eq!(blur.len(), 1);
    assert!(close(number(blur[0], "stdDeviation"), 2.0 / 72.0 * 96.0), "{:?}", blur[0].attrs);
    // The blur is over the masked copy (mirrored, masked, then blurred).
    let filtered: Vec<_> = all(&root).into_iter().filter(|e| e.attr("filter").is_some()).collect();
    assert_eq!(filtered.len(), 1);
    assert!(all(filtered[0]).iter().any(|e| e.attr("mask").is_some()), "the masked group is inside the filtered one");
}

#[test]
fn an_inner_shadow_is_the_silhouette_under_a_mask_of_the_moved_one() {
    // In vectors: the shadow's colour in the shape's outline, kept only where the moved outline is not.
    let sb = || {
        square()
            .cell("ShdwPattern", "1")
            .cell("ShapeShdwType", "3")
            .cell("ShapeShdwOffsetX", "0.1")
            .cell("ShapeShdwOffsetY", "-0.1")
            .cell("ShdwForegnd", "#0000FF")
            .cell("ShdwForegndTrans", "0.25")
    };
    let (skipped, root) = exported(sb());
    assert!(skipped.is_empty(), "{skipped:?}");
    assert!(named(&root, "image").is_empty());
    assert!(named(&root, "filter").is_empty(), "no blur, no filter");
    let group = masked(&root);
    assert!(close(number(group, "opacity"), 0.75), "{:?}", group.attrs);
    let blue: Vec<_> = all(group).into_iter().filter(|e| e.attr("fill") == Some("#0000ff")).collect();
    assert_eq!(blue.len(), 1, "the outline in the shadow's colour");
    assert_eq!(bbox(attr(blue[0], "d")), (96.0, 192.0, 192.0, 288.0), "where the shape is");
    let mask = by_id(&root, "mask", target(attr(group, "mask")));
    let cut: Vec<_> = named(mask, "path").into_iter().filter(|p| p.attr("fill") == Some("#000000")).collect();
    assert_eq!(cut.len(), 1, "the moved outline is what is cut away");
    // 0.1 in right and down: 9.6 in the file.
    let (x0, y0, x1, y1) = bbox(attr(cut[0], "d"));
    assert!(close(x0, 105.6) && close(y0, 201.6) && close(x1, 201.6) && close(y1, 297.6), "{:?}", (x0, y0, x1, y1));
    // Over the fill: the shadow comes after the shape's own white or red.
    let in_order = all(&root);
    let fill_at = in_order.iter().position(|e| e.attr("fill") == Some("#ff0000")).expect("the fill");
    let group_at = in_order.iter().position(|e| std::ptr::eq(*e, group)).expect("in the tree");
    assert!(fill_at < group_at, "over the fill");

    // With a blur of 0.15 in, the moved outline is blurred by a deviation of 0.1 in inside the mask.
    let (skipped, root) = exported(sb().cell("ShapeShdwBlur", "0.15"));
    assert!(skipped.is_empty(), "{skipped:?}");
    let blur = named(&root, "feGaussianBlur");
    assert_eq!(blur.len(), 1);
    assert!(close(number(blur[0], "stdDeviation"), 9.6), "{:?}", blur[0].attrs);
    assert!(all(named(&root, "mask")[0]).iter().any(|e| e.attr("filter").is_some()), "blurred inside the mask");
}

#[test]
fn a_3d_turn_is_projected_paths_and_no_picture_or_filter() {
    // 3-D in SVG is projected paths. Turned 30 degrees about the vertical axis with a 20 pt extrusion.
    let sb = square()
        .cell("RotationType", "1")
        .cell("RotationXAngle", "0.5235987755982988")
        .cell("BevelDepthSize", "0.2777777777777778")
        .cell("BevelDepthColor", "#00FF00");
    let (skipped, root) = exported(sb);
    assert!(skipped.is_empty(), "{skipped:?}");
    for nothing in ["image", "mask", "filter", "feGaussianBlur"] {
        assert!(named(&root, nothing).is_empty(), "no <{nothing}>");
    }
    // Both are lit by where they face: the left wall 0.940 of the depth colour, the face, turned from the light, 0.622 of the red.
    let wall = all(&root).into_iter().find(|e| e.attr("fill") == Some("#00f000")).expect("the wall in the depth colour");
    let face = all(&root).into_iter().find(|e| e.attr("fill") == Some("#9f0000")).expect("the face in the shape's fill");
    // The square [96, 192] about its pin at 96: turned 30 degrees about x = 96 it is 96 cos 30 wide, and the wall, 20 pt sin 30 = 13.33 px,
    // stands to its left.
    let (x0, _, x1, _) = bbox(attr(face, "d"));
    assert!(close(x0, 96.0) && (x1 - (96.0 + 96.0 * 0.866_025_403_784_438_6)).abs() < 0.01, "{x0} {x1}");
    let (x0, _, x1, _) = bbox(attr(wall, "d"));
    assert!((x0 - (96.0 - 13.333_333)).abs() < 0.01 && (x1 - 96.0).abs() < 0.01, "{x0} {x1}");
    let in_order = all(&root);
    let at = |el: &El| in_order.iter().position(|e| std::ptr::eq(*e, el)).expect("in the tree");
    assert!(at(wall) < at(face), "the wall behind the face");
}

#[test]
fn a_3d_turn_in_perspective_is_projected_paths_too() {
    // With a field of view of 45 degrees: the right edge of the square comes toward the eye, so its wall shows. Plain paths, as in a
    // parallel view, and nothing is reported.
    let sb = square()
        .cell("RotationType", "2")
        .cell("Perspective", "0.7853981633974483")
        .cell("RotationXAngle", "-0.5235987755982988")
        .cell("BevelDepthSize", "0.2777777777777778")
        .cell("BevelDepthColor", "#00FF00");
    let (skipped, root) = exported(sb);
    assert!(skipped.is_empty(), "{skipped:?}");
    for nothing in ["image", "mask", "filter", "feGaussianBlur"] {
        assert!(named(&root, nothing).is_empty(), "no <{nothing}>");
    }
    let in_order = all(&root);
    // The right wall, turned from the light, shows 0.35 of the depth colour, and the face, turned toward it, 0.997 of the red.
    let wall = in_order.iter().position(|e| e.attr("fill") == Some("#005900")).expect("the wall in the depth colour");
    let face = in_order.iter().position(|e| e.attr("fill") == Some("#fe0000")).expect("the face in the shape's fill");
    assert!(wall < face, "the wall behind the face");
}

#[test]
fn text_on_a_turned_face_is_outlines_and_text_kept_flat_stays_text() {
    // The text is drawn with its face, so it is no longer a `<text>` element a viewer could select, but its outlines; kept flat it is
    // only moved to where its block's middle is seen, and stays text.
    let words = |keep: &str| {
        rect(1, 1.0, 1.0, 2.0, 1.0)
            .cell("FillPattern", "0")
            .cell("LinePattern", "0")
            .cell("RotationType", "1")
            .cell("RotationXAngle", "1.0471975511965976")
            .cell("KeepTextFlat", keep)
            .text("Turned")
    };
    let (skipped, root) = exported(words("0"));
    assert!(skipped.is_empty(), "{skipped:?}");
    assert!(named(&root, "text").is_empty(), "the turned letters are paths");
    assert!(!named(&root, "path").is_empty(), "and they are drawn");
    let (skipped, root) = exported(words("1"));
    assert!(skipped.is_empty(), "{skipped:?}");
    assert!(!named(&root, "text").is_empty(), "the flat letters are text");
}

#[test]
fn a_bevel_is_lit_paths_with_the_face_cut_to_its_clip_and_no_picture_or_filter() {
    // As built: a 6 pt bevel of the straight slope, seen face on: one face of the shape's paint, lit, in a clip, and a band on each side lit by its slope. Every one is a path.
    let sb = square()
        .cell("FillForegnd", "#808080")
        .cell("BevelTopType", "5")
        .cell("BevelTopWidth", "0.08333333333333333")
        .cell("BevelTopHeight", "0.08333333333333333");
    let (skipped, root) = exported(sb);
    assert!(skipped.is_empty(), "{skipped:?}");
    for nothing in ["image", "mask", "filter", "feGaussianBlur"] {
        assert!(named(&root, nothing).is_empty(), "no <{nothing}>");
    }
    assert!(!named(&root, "clipPath").is_empty(), "the face is cut to its own outline");
    let fills: std::collections::BTreeSet<String> = all(&root).into_iter().filter_map(|e| e.attr("fill").map(str::to_owned)).collect();
    assert!(fills.len() >= 3, "the lit face and two bands of different light: {fills:?}");
}
