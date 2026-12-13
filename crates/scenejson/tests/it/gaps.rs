//! Rules of about what the source editor draws: the spellings older files use, the roughness default, a part of an ellipse, wider dashes,
//! bar ends and a label found through its owner's list.
use super::support::*;
use diacraft_doc::{Row, Shape};
use diacraft_scenejson::{Limits, Read, read};
use serde_json::{Value, json};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

fn opened(elements: &[Value]) -> Read {
    read(&encoded(elements), &Limits::default()).unwrap()
}
fn counted(r: &Read, class: &str) -> u64 {
    r.report.notes.get(&format!("scenejson_{class}")).map_or(0, |n| n.count)
}
fn shape(r: &Read, id: u32) -> &Shape {
    r.doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == id).unwrap()
}
fn near(got: f64, want: f64) {
    assert!((got - want).abs() < 1e-8, "{got} is not {want}");
}
/// `element` with `fields` laid over it.
fn with(mut element: Value, fields: Value) -> Value {
    for (key, value) in fields.as_object().unwrap() {
        element[key] = value.clone();
    }
    element
}

// The old `strokeSharpness`.

fn rounding(r: &Read) -> Option<f64> {
    shape(r, 1).sheet.cells.get("Rounding").map(|c| c.value.as_ref().unwrap().number().unwrap())
}

#[test]
fn an_old_round_sharpness_rounds_rectangles_and_diamonds() {
    // A quarter of the measured side: the rectangle's shorter side, and half the diamond's width. 25 px in both.
    for (kind, width, height) in [("rectangle", 400., 100.), ("diamond", 200., 300.)] {
        for fields in [json!({"type":kind,"strokeSharpness":"round"}), json!({"type":kind,"strokeSharpness":"round","roundness":null})] {
            let r = opened(&[with(rect("a", 0., 0., width, height), fields.clone())]);
            near(rounding(&r).unwrap_or_else(|| panic!("no Rounding: {fields}")), 25. / 96.);
            assert_eq!(counted(&r, "corner_approximated"), 1, "{fields}");
        }
    }
}

#[test]
fn only_the_word_round_rounds_and_a_roundness_object_wins() {
    for sharpness in [json!("sharp"), json!(null), json!(1), json!("")] {
        let r = opened(&[with(rect("a", 0., 0., 400., 100.), json!({ "strokeSharpness": sharpness.clone() }))]);
        assert_eq!(rounding(&r), None, "{sharpness}");
    }
    // Type 3 gives 32 px here, where the old word would give 75 px.
    let r = opened(&[with(rect("a", 0., 0., 400., 300.), json!({"strokeSharpness":"round","roundness":{"type":3}}))]);
    near(rounding(&r).unwrap(), 32. / 96.);
}

#[test]
fn an_old_round_line_or_arrow_is_a_curve() {
    for kind in ["line", "arrow", "draw"] {
        let e = with(rect("a", 0., 0., 96., 48.), json!({"type":kind,"points":[[0,0],[48,48],[96,0]],"strokeSharpness":"round"}));
        assert_eq!(counted(&opened(&[e]), "curve_approximated"), 1, "{kind}");
    }
}

// The old `font`.

fn words(fields: Value) -> Value {
    with(with(rect("a", 0., 0., 96., 48.), json!({"type":"text","text":"Words"})), fields)
}
/// A cell of the first row of a section of the first shape.
fn row_value<'a>(r: &'a Read, section: &str, name: &str) -> Option<&'a diacraft_doc::Value> {
    let s = shape(r, 1).sheet.sections.iter().find(|s| s.name.as_str() == section).unwrap();
    s.rows.first().unwrap().cells.get(name).map(|c| c.value.as_ref().unwrap())
}
fn points(r: &Read) -> f64 {
    row_value(r, "Character", "Size").unwrap().number().unwrap() * 72.
}
fn face(r: &Read) -> Option<&str> {
    row_value(r, "Character", "Font").map(diacraft_doc::Value::text)
}

#[test]
fn an_old_font_property_gives_the_size_and_the_family() {
    for (font, family, size, line_height) in [
        ("20px Virgil", "Virgil", 15., 1.25),
        ("36px Helvetica", "Helvetica", 27., 1.15),
        ("16px Cascadia", "Cascadia", 12., 1.2),
        ("28px Lilita One", "Lilita One", 21., 1.15),
    ] {
        let r = opened(&[words(json!({ "font": font }))]);
        assert_eq!(face(&r), Some(family), "{font}");
        assert!((points(&r) - size).abs() < 1e-7, "{font}: {}", points(&r));
        near(row_value(&r, "Paragraph", "SpLine").unwrap().number().unwrap(), -line_height);
        assert!(r.doc.fonts.iter().any(|f| f.name_u.as_ref() == family), "{font}");
        assert_eq!(counted(&r, "font_substituted"), 0, "{font}");
        assert_eq!(counted(&r, "style_defaulted"), 0, "{font}");
    }
}

#[test]
fn the_old_font_property_stands_for_the_size_and_family_fields() {
    let r = opened(&[words(json!({"font":"36px Cascadia","fontSize":20,"fontFamily":1}))]);
    assert_eq!(face(&r), Some("Cascadia"));
    assert!((points(&r) - 27.).abs() < 1e-7);
}

#[test]
fn an_old_font_naming_another_family_keeps_its_size_and_is_counted() {
    let r = opened(&[words(json!({"font":"24px Comic Sans MS"}))]);
    assert_eq!(face(&r), None);
    assert!((points(&r) - 18.).abs() < 1e-7);
    assert_eq!(counted(&r, "font_substituted"), 1);
}

#[test]
fn an_unreadable_old_font_is_counted_and_the_other_fields_hold() {
    for font in [json!("Virgil"), json!("big Virgil"), json!("20pt Virgil"), json!("20px"), json!(20)] {
        let r = opened(&[words(json!({"font":font.clone(),"fontSize":24,"fontFamily":2}))]);
        assert_eq!(face(&r), Some("Helvetica"), "{font}");
        assert!((points(&r) - 18.).abs() < 1e-7, "{font}");
        assert_eq!(counted(&r, "style_defaulted"), 1, "{font}");
    }
    // Only a text has a font.
    let r = opened(&[with(rect("a", 0., 0., 96., 48.), json!({"font":"junk"}))]);
    assert_eq!(counted(&r, "style_defaulted"), 0);
}

// Roughness.

#[test]
fn a_missing_roughness_is_one_and_the_sketch_look_is_counted() {
    let r = opened(&[rect("a", 0., 0., 96., 48.)]);
    assert_eq!(counted(&r, "sketch_approximated"), 1);
    assert_eq!(counted(&r, "style_defaulted"), 0);
    let clean = opened(&[with(rect("a", 0., 0., 96., 48.), json!({"roughness":0}))]);
    assert_eq!(counted(&clean, "sketch_approximated"), 0);
}

// A part of an ellipse.

fn ellipse(width: f64, height: f64, arc: Value) -> Read {
    let fields = json!({"type":"ellipse","arc":arc,"roughness":0,"backgroundColor":"#a5d8ff"});
    opened(&[with(rect("a", 0., 0., width, height), fields)])
}
fn rows(r: &Read) -> &[std::sync::Arc<Row>] {
    &shape(r, 1).sheet.sections.iter().find(|g| g.name.as_str() == "Geometry").unwrap().rows
}
fn row_types(r: &Read) -> Vec<&str> {
    rows(r).iter().map(|row| row.row_type.as_deref().unwrap()).collect()
}
fn row_number(row: &Row, name: &str) -> f64 {
    row.cells.get(name).unwrap().value.as_ref().unwrap().number().unwrap()
}
/// The point two cells of row `at` name, as shares of the box, y upward.
fn share(r: &Read, at: usize, x: &str, y: &str) -> (f64, f64) {
    let row = rows(r).get(at).unwrap();
    (row_number(row, x) / number(&r.doc, 1, "Width"), row_number(row, y) / number(&r.doc, 1, "Height"))
}
fn at(got: (f64, f64), want: (f64, f64)) {
    assert!((got.0 - want.0).abs() < 1e-6 && (got.1 - want.1).abs() < 1e-6, "{got:?} is not {want:?}");
}

#[test]
fn an_arc_draws_the_wedge_between_the_centre_and_the_arc() {
    // A quarter turn clockwise from three o'clock ends at six o'clock.
    let r = ellipse(96., 96., json!({"start":0,"sweep":FRAC_PI_2}));
    assert_eq!(row_types(&r), ["MoveTo", "LineTo", "EllipticalArcTo", "LineTo"]);
    let half_side = FRAC_PI_4.cos() * 0.5;
    at(share(&r, 0, "X", "Y"), (0.5, 0.5));
    at(share(&r, 1, "X", "Y"), (1.0, 0.5));
    at(share(&r, 2, "X", "Y"), (0.5, 0.0));
    at(share(&r, 2, "A", "B"), (0.5 + half_side, 0.5 - half_side));
    at(share(&r, 3, "X", "Y"), (0.5, 0.5));
    near(row_number(rows(&r).get(2).unwrap(), "C"), 0.);
    near(row_number(rows(&r).get(2).unwrap(), "D"), 1.);
    assert_eq!(number(&r.doc, 1, "FillPattern"), 1.);
    assert_eq!(counted(&r, "style_defaulted"), 0);
}

#[test]
fn an_arc_past_half_a_turn_is_two_arcs() {
    // Three quarters of a turn from nine o'clock ends at six o'clock.
    let r = ellipse(96., 96., json!({"start":PI,"sweep":3.0 * FRAC_PI_2}));
    assert_eq!(row_types(&r), ["MoveTo", "LineTo", "EllipticalArcTo", "EllipticalArcTo", "LineTo"]);
    let half_side = FRAC_PI_4.cos() * 0.5;
    at(share(&r, 1, "X", "Y"), (0.0, 0.5));
    at(share(&r, 2, "X", "Y"), (0.5 + half_side, 0.5 + half_side));
    at(share(&r, 3, "X", "Y"), (0.5, 0.0));
}

#[test]
fn the_angles_of_an_arc_are_seen_from_the_centre() {
    // On a box twice as wide as high, the ray at 45 degrees meets the ellipse 44.72 px right of and below the centre.
    let r = ellipse(200., 100., json!({"start":0,"sweep":FRAC_PI_4}));
    let reach = 2000_f64.sqrt();
    at(share(&r, 2, "X", "Y"), (0.5 + reach / 200., 0.5 - reach / 100.));
    near(row_number(rows(&r).get(2).unwrap(), "D"), 2.);
}

#[test]
fn a_wedge_keeps_its_shape_when_calculated_again() {
    let mut r = ellipse(200., 100., json!({"start":1,"sweep":4}));
    let before = rows(&r).to_vec();
    let done = diacraft_calc::commit(&mut r.doc, &Default::default(), Default::default());
    assert_eq!(done.skipped, 0);
    for (was, now) in before.iter().zip(rows(&r)) {
        for name in ["X", "Y"] {
            assert!((row_number(was, name) - row_number(now, name)).abs() < 1e-8);
        }
    }
}

#[test]
fn no_arc_or_a_whole_turn_is_the_whole_ellipse() {
    for arc in [json!(null), json!({"start":0,"sweep":TAU}), json!({"start":1,"sweep":7})] {
        let r = ellipse(96., 96., arc.clone());
        assert_eq!(row_types(&r), ["Ellipse"], "{arc}");
        assert_eq!(counted(&r, "style_defaulted"), 0, "{arc}");
    }
}

#[test]
fn an_unreadable_arc_is_the_whole_ellipse_and_is_counted() {
    for arc in [
        json!({"start":0,"sweep":0}),
        json!({"start":0,"sweep":-1}),
        json!({"start":0}),
        json!({"sweep":1}),
        json!({"start":"0","sweep":1}),
        json!("half"),
        json!([0, 1]),
    ] {
        let r = ellipse(96., 96., arc.clone());
        assert_eq!(row_types(&r), ["Ellipse"], "{arc}");
        assert_eq!(counted(&r, "style_defaulted"), 1, "{arc}");
    }
}

// Dashes.

#[test]
fn a_dashed_or_dotted_line_is_half_a_pixel_wider() {
    for (fields, pixels) in [
        (json!({"strokeStyle":"solid","strokeWidth":2}), 2.),
        (json!({"strokeStyle":"dashed","strokeWidth":2}), 2.5),
        (json!({"strokeStyle":"dotted","strokeWidth":4}), 4.5),
        (json!({"strokeStyle":"dashed"}), 2.5),
        (json!({"strokeStyle":"wavy","strokeWidth":2}), 2.),
    ] {
        let r = opened(&[with(rect("a", 0., 0., 96., 48.), fields.clone())]);
        near(number(&r.doc, 1, "LineWeight"), pixels / 96.);
        near(page_number(&r.doc, "PageWidth"), (96. + pixels + 48.) / 96.);
    }
    // A freehand stroke is a filled outline, with a width of its own.
    let stroke = with(rect("a", 0., 0., 96., 48.), json!({"type":"freedraw","points":[[0,0],[96,48]],"strokeStyle":"dashed","strokeWidth":2}));
    near(number(&opened(&[stroke]).doc, 1, "LineWeight"), 8.5 / 96.);
}

// Bar ends.

fn arrow(fields: Value) -> Value {
    with(with(rect("owner", 0., 0., 200., 0.), json!({"type":"arrow","points":[[0,0],[200,0]]})), fields)
}

#[test]
fn a_bar_end_is_counted_as_approximate() {
    let r = opened(&[arrow(json!({"startArrowhead":"bar","endArrowhead":null}))]);
    assert_eq!(number(&r.doc, 1, "BeginArrow"), 24.);
    assert_eq!(counted(&r, "arrow_approximated"), 1);
    let both = opened(&[arrow(json!({"startArrowhead":"bar","endArrowhead":"bar"}))]);
    assert_eq!(counted(&both, "arrow_approximated"), 2);
    // The cardinality end drawn with the same code is the editor's own.
    let one = opened(&[arrow(json!({"startArrowhead":"cardinality_one","endArrowhead":null}))]);
    assert_eq!(counted(&one, "arrow_approximated"), 0);
}

// A label with no `containerId`.

fn label(fields: Value) -> Value {
    with(with(rect("label", 36., 36., 24., 24.), json!({"type":"text","text":"label"})), fields)
}
fn listing(id: &str, kind: &str, x: f64) -> Value {
    let fields = json!({"type":kind,"points":[[0,0],[96,96]],"boundElements":[{"id":"label","type":"text"}]});
    with(rect(id, x, 0., 96., 96.), fields)
}
/// The pin formula of the shape made from element number `id`.
fn pin(r: &Read, id: u32) -> Option<&str> {
    shape(r, id).sheet.cells.get("PinX").unwrap().formula.text()
}

#[test]
fn a_label_without_a_container_id_follows_the_shape_that_lists_it() {
    for fields in [json!({}), json!({"containerId":null})] {
        for kind in ["rectangle", "ellipse", "diamond", "arrow"] {
            let r = opened(&[listing("a", kind, 0.), label(fields.clone())]);
            assert!(pin(&r, 2).is_some_and(|f| f.contains("Sheet.1!")), "{kind} {fields}: {:?}", pin(&r, 2));
            assert_eq!(counted(&r, "label_approximated"), 1, "{kind}");
            assert_eq!(counted(&r, "label_inconsistent"), 0, "{kind}");
            assert_eq!(counted(&r, "label_detached"), 0, "{kind}");
        }
    }
}

#[test]
fn a_label_listed_twice_goes_to_the_first_shape_that_can_hold_it() {
    let r = opened(&[listing("l", "line", 0.), listing("b", "rectangle", 200.), listing("c", "rectangle", 400.), label(json!({}))]);
    assert!(pin(&r, 4).is_some_and(|f| f.contains("Sheet.2!")), "{:?}", pin(&r, 4));
    assert_eq!(counted(&r, "label_owner_conflict"), 1);
}

#[test]
fn a_line_never_takes_a_label_by_listing_it() {
    let r = opened(&[listing("a", "line", 0.), label(json!({}))]);
    assert_eq!(pin(&r, 2), None);
    assert_eq!(counted(&r, "label_inconsistent"), 1);
    assert_eq!(counted(&r, "label_approximated"), 0);
}
