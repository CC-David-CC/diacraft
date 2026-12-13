//! The shadow of a line with marks at its ends in an SVG file: the shortened shaft and the marks, in the shadow's colour (the owner's ruling of 2026-12-08). The pages
//! here are 4 by 4 inches at 96 pixels to the inch, so paper inch `(x, y)` (y up) is at pixel `(96 x, 384 - 96 y)`.

use diacraft_opc::xml::El;
use diacraft_svg::SvgOptions;
use diacraft_testkit::build::ShapeBuilder;

use crate::support::*;

/// A line from `(x, y)` to `(x + dx, y + dy)`, `weight` heavy with a round cap, black, with `NoFill` on its geometry and a red solid fill in its cells.
fn line(x: f64, y: f64, dx: f64, dy: f64, weight: f64) -> ShapeBuilder {
    let rows = vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", dx), ("Y", dy)])];
    geom_flag(geometry_of(shape_at(1, x, y, dx, dy), rows), "NoFill", "1")
        .cell("FillPattern", "1")
        .cell("FillForegnd", "#FF0000")
        .cell("LineWeight", &weight.to_string())
        .cell("LineCap", "0")
        .cell("LineColor", "#000000")
}

/// The connector from (0.5, 2.5) to (3, 2.5) with the end `number` at size class 6, and an opaque grey shadow 0.8 inch below.
fn connector(weight: f64, number: i64) -> ShapeBuilder {
    shadowed(line(0.5, 2.5, 2.5, 0.0, weight).cell("EndArrow", &number.to_string()).cell("EndArrowSize", "6"), 0.0, -0.8)
}

fn shadowed(sb: ShapeBuilder, dx: f64, dy: f64) -> ShapeBuilder {
    sb.cell("ShdwPattern", "1")
        .cell("ShapeShdwType", "1")
        .cell("ShapeShdwOffsetX", &dx.to_string())
        .cell("ShapeShdwOffsetY", &dy.to_string())
        .cell("ShdwForegnd", "#808080")
}

/// The paths of the shadow, in the file's order: filled or stroked in its grey.
fn shadow_paths(root: &El) -> Vec<&El> {
    named(root, "path").into_iter().filter(|p| p.attr("fill") == Some("#808080") || p.attr("stroke") == Some("#808080")).collect()
}

fn filled(paths: &[&El]) -> usize {
    paths.iter().filter(|p| p.attr("fill") == Some("#808080")).count()
}

fn export_one(shape: ShapeBuilder) -> El {
    export(&one_page(vec![shape]), &SvgOptions::default()).1
}

#[test]
fn the_shadow_holds_the_shortened_shaft_and_the_mark() {
    // 0.2 heavy and number 4 at class 6: S is 0.45, the head 0.9 long and 0.45 either side, and the shaft stops 0.855 behind the tip, at x 2.145.
    let root = export_one(connector(0.2, 4));
    let shadow = shadow_paths(&root);
    assert_eq!(shadow.len(), 2, "the shaft and the head");
    assert_eq!(filled(&shadow), 1);
    let (x0, y0, x1, y1) = bbox(attr(shadow[0], "d"));
    assert!(close(x0, 48.0) && close(x1, 2.145 * 96.0) && close(y0, 220.8) && close(y1, 220.8), "the shaft: {:?}", (x0, y0, x1, y1));
    let (x0, y0, x1, y1) = bbox(attr(shadow[1], "d"));
    assert!(close(x0, 2.1 * 96.0) && close(x1, 288.0) && close(y0, 220.8 - 43.2) && close(y1, 220.8 + 43.2), "the head: {:?}", (x0, y0, x1, y1));
}

#[test]
fn a_hollow_marks_inside_and_outline_are_both_in_the_shadow_and_only_the_outline_with_no_fill() {
    // Number 21 is a hollow square, 0.75 S each way about the end.
    let shadow_of = |sb: ShapeBuilder| {
        let root = export_one(sb);
        let paths = shadow_paths(&root);
        (paths.len(), filled(&paths))
    };
    assert_eq!(shadow_of(connector(0.02, 21)), (3, 1), "the shaft, the inside and the outline");
    assert_eq!(shadow_of(connector(0.02, 21).cell("FillPattern", "0")), (2, 0), "the shaft and the outline");
}

#[test]
fn an_open_mark_casts_its_strokes_and_the_shaft_runs_to_the_vertex() {
    let root = export_one(connector(0.02, 3));
    let shadow = shadow_paths(&root);
    assert_eq!((shadow.len(), filled(&shadow)), (2, 0), "the shaft and the open head");
    let (_, _, x1, _) = bbox(attr(shadow[0], "d"));
    assert!(close(x1, 288.0), "an open mark does not shorten the line: {x1}");
}

#[test]
fn a_line_with_no_marks_writes_one_shadow_path_over_its_whole_length() {
    let root = export_one(connector(0.2, 0));
    let shadow = shadow_paths(&root);
    assert_eq!(shadow.len(), 1);
    let (x0, _, x1, _) = bbox(attr(shadow[0], "d"));
    assert!(close(x0, 48.0) && close(x1, 288.0), "{:?}", (x0, x1));
}

#[test]
fn a_blurred_shadow_holds_the_marks_inside_its_filter() {
    let root = export_one(connector(0.2, 4).cell("ShapeShdwBlur", "0.1"));
    let blurred: Vec<&El> = named(&root, "g").into_iter().filter(|g| g.attr("filter").is_some()).collect();
    assert_eq!(blurred.len(), 1, "one filtered group");
    assert_eq!(shadow_paths(blurred[0]).len(), 2, "the shaft and the head are in it");
}

#[test]
fn an_oblique_shadow_puts_a_marks_tip_where_the_lines_own_shadow_ends() {
    // A slanted line, turned and flipped shapes too: the shadow of the line with no mark ends where the tip of the head's shadow is.
    let oblique = |sb: ShapeBuilder, angle: f64, flip: &str| {
        shadowed(sb, 0.3, -0.2)
            .cell("ShapeShdwType", "2")
            .cell("ShapeShdwObliqueAngle", "0.6")
            .cell("ShapeShdwScaleFactor", "0.8")
            .cell("Angle", &angle.to_string())
            .cell("FlipX", flip)
    };
    for (angle, flip) in [(0.0, "0"), (std::f64::consts::FRAC_PI_2, "0"), (0.4, "1")] {
        let plain = export_one(oblique(line(1.5, 1.5, 1.0, 1.2, 0.04), angle, flip));
        let end = *points(attr(shadow_paths(&plain)[0], "d")).last().expect("the line has an end");
        let headed = export_one(oblique(line(1.5, 1.5, 1.0, 1.2, 0.04), angle, flip).cell("EndArrow", "4").cell("EndArrowSize", "6"));
        let shadow = shadow_paths(&headed);
        assert_eq!((shadow.len(), filled(&shadow)), (2, 1), "angle {angle}, flip {flip}");
        let head = points(attr(shadow[1], "d"));
        assert!(
            head.iter().any(|p| (p.0 - end.0).abs() < 0.01 && (p.1 - end.1).abs() < 0.01),
            "angle {angle}, flip {flip}: the tip {end:?} is a point of {head:?}"
        );
    }
}
