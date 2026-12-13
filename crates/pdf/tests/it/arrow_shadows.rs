//! The shadow of a line with marks at its ends in a PDF file: the shortened shaft and the marks, in the shadow's colour (the owner's ruling of 2026-12-08). The pages
//! are 4 by 4 inches at 72 points to the inch, so paper inch `(x, y)` (y up) is at point `(72 x, 288 - 72 y)`.

use diacraft_render::SkipKind;
use diacraft_testkit::build::ShapeBuilder;
use kurbo::Point;

use crate::readback::Seen;
use crate::support::*;

/// A line from (0.5, 2.5) to (3, 2.5), 0.2 heavy with a round cap, black, with `NoFill` on its geometry, the end `number` at size class 6 and an opaque grey shadow 0.8
/// inch below it, at y 1.7.
fn connector(number: i64) -> ShapeBuilder {
    let line = geometry_of(shape_at(1, 0.5, 2.5, 2.5, 0.0), vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 2.5), ("Y", 0.0)])]);
    line.set(diacraft_doc::CellAddr::in_section("Geometry", Some(0), "NoFill"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("1")))
        .cell("FillPattern", "0")
        .cell("LineWeight", "0.2")
        .cell("LineCap", "0")
        .cell("LineColor", "#000000")
        .cell("EndArrow", &number.to_string())
        .cell("EndArrowSize", "6")
        .cell("ShdwPattern", "1")
        .cell("ShapeShdwType", "1")
        .cell("ShapeShdwOffsetX", "0")
        .cell("ShapeShdwOffsetY", "-0.8")
        .cell("ShdwForegnd", "#808080")
}

#[test]
fn the_shadow_holds_the_shortened_shaft_and_the_mark() {
    // Number 4 at class 6: S is 0.45, the head 0.9 long and 0.45 either side, and the shaft stops 0.855 behind the tip, at x 2.145.
    let (_, seen) = export(&one_page(vec![connector(4)]), &plain());
    let shadow = seen.with_colour([128, 128, 128]);
    assert_eq!(shadow.len(), 2, "the shaft and the head: {shadow:?}");
    let shaft = shadow[0];
    assert!(shaft.stroked && close(shaft.bbox.x0, 36.0) && close(shaft.bbox.x1, 2.145 * 72.0), "{:?}", shaft.bbox);
    let head = shadow[1];
    let y = 288.0 - 1.7 * 72.0;
    assert!(!head.stroked && close(head.bbox.x0, 2.1 * 72.0) && close(head.bbox.x1, 216.0), "{:?}", head.bbox);
    assert!(close(head.bbox.y0, y - 32.4) && close(head.bbox.y1, y + 32.4), "{:?}", head.bbox);
}

#[test]
fn a_line_with_no_marks_writes_one_shadow_path_over_its_whole_length() {
    let (_, seen) = export(&one_page(vec![connector(0)]), &plain());
    let shadow = seen.with_colour([128, 128, 128]);
    assert_eq!(shadow.len(), 1, "{shadow:?}");
    assert!(close(shadow[0].bbox.x0, 36.0) && close(shadow[0].bbox.x1, 216.0), "{:?}", shadow[0].bbox);
}

/// How much the one blur picture of the page covers paper `(x, y)`, from 0 to 255: nothing outside the box the picture is cut to.
fn covered(seen: &Seen, x: f64, y: f64) -> u8 {
    let pictures = seen.mask_pictures();
    assert_eq!(pictures.len(), 1, "one picture of the shadow's blur, in a soft mask: {pictures:?}");
    let at = Point::new(72.0 * x, 288.0 - 72.0 * y);
    if pictures[0].bbox.contains(at) { pictures[0].at(at) } else { 0 }
}

#[test]
fn a_blurred_shadows_soft_mask_holds_the_mark_and_stops_at_its_tip() {
    // A blur of 0.05 inch. (2.3, 1.98) is 0.28 off the line's shadow near the back of the head's, and (3.06, 1.7) is past the head's tip and inside the round cap a line
    // with no mark has there.
    let seen = |number: i64| {
        let (out, seen) = export(&one_page(vec![connector(number).cell("ShapeShdwBlur", "0.05")]), &plain());
        assert_eq!(out.count(SkipKind::BlurFlattened) + out.count(SkipKind::ShadowApproximate), 0, "{:?}", out.skipped);
        seen
    };
    let (headed, bare) = (seen(4), seen(0));
    assert!(covered(&headed, 2.3, 1.98) > 180, "the head's shadow is in the blur: {}", covered(&headed, 2.3, 1.98));
    assert!(covered(&bare, 2.3, 1.98) < 40, "a line with no mark casts nothing there: {}", covered(&bare, 2.3, 1.98));
    assert!(covered(&headed, 3.06, 1.7) < 40, "no shadow past the tip: {}", covered(&headed, 3.06, 1.7));
    assert!(covered(&bare, 3.06, 1.7) > 180, "a line with no mark casts its cap there: {}", covered(&bare, 3.06, 1.7));
}
