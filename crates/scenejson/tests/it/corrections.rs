//! The format corrections: its test vectors and the rules they come from.
use super::support::*;
use diacraft_doc::{Section, Shape};
use diacraft_scenejson::{Form, Limits, Read, read, sniff};
use serde_json::{Value, json};

fn opened(elements: &[Value]) -> Read {
    read(&encoded(elements), &Limits::default()).unwrap()
}
fn counted(r: &Read, class: &str) -> u64 {
    r.report.notes.get(&format!("scenejson_{class}")).map_or(0, |n| n.count)
}
fn shape(r: &Read, id: u32) -> &Shape {
    r.doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == id).unwrap()
}
/// The text of a cell of shape `id`.
fn word(r: &Read, id: u32, name: &str) -> String {
    shape(r, id).sheet.cells.get(name).unwrap().value.as_ref().unwrap().text().to_owned()
}
fn near(got: f64, want: f64) {
    assert!((got - want).abs() < 1e-8, "{got} is not {want}");
}
fn geometry(s: &Shape) -> &Section {
    s.sheet.sections.iter().find(|g| g.name.as_str() == "Geometry").unwrap()
}
fn geometry_cell(s: &Shape, name: &str) -> f64 {
    geometry(s).cells.get(name).unwrap().value.as_ref().unwrap().number().unwrap()
}
/// A cell of the first row of a section of shape `id`.
fn row_cell<'a>(r: &'a Read, id: u32, section: &str, name: &str) -> &'a diacraft_doc::Value {
    let s = shape(r, id).sheet.sections.iter().find(|s| s.name.as_str() == section).unwrap();
    s.rows.first().unwrap().cells.get(name).unwrap().value.as_ref().unwrap()
}
fn rect_with(fields: Value) -> Value {
    let mut e = rect("a", 0., 0., 96., 48.);
    for (key, value) in fields.as_object().unwrap() {
        e[key] = value.clone();
    }
    e
}

// Colours.

#[test]
fn v5_every_css_stroke_colour_is_read() {
    for (given, want, clear) in [
        ("#bbb", "#BBBBBB", 0.),
        ("#ff000080", "#FF0000", 1. - 128. / 255.),
        ("red", "#FF0000", 0.),
        ("rgb(0, 128, 255)", "#0080FF", 0.),
        ("#f008", "#FF0000", 1. - 136. / 255.),
        ("#ABCDEF", "#ABCDEF", 0.),
        ("CornflowerBlue", "#6495ED", 0.),
        ("rgba(0, 128, 255, 0.5)", "#0080FF", 1. - 128. / 255.),
        ("rgb(0 128 255 / 50%)", "#0080FF", 1. - 128. / 255.),
        ("rgba(0, 128, 255, 50%)", "#0080FF", 1. - 128. / 255.),
        ("hsl(0, 100%, 50%)", "#FF0000", 0.),
        ("hsla(120, 100%, 25%, 0.5)", "#008000", 1. - 128. / 255.),
    ] {
        let r = opened(&[rect_with(json!({ "strokeColor": given }))]);
        assert_eq!(word(&r, 1, "LineColor"), want, "{given}");
        near(number(&r.doc, 1, "LineColorTrans"), clear);
        assert_eq!(number(&r.doc, 1, "LinePattern"), 1., "{given}");
        assert_eq!(counted(&r, "style_defaulted"), 0, "{given}");
    }
}

#[test]
fn v5_a_colour_with_no_alpha_left_is_transparent() {
    for given in ["#ffffff00", "#fff0", "transparent", "rgba(10, 20, 30, 0)"] {
        let r = opened(&[rect_with(json!({ "backgroundColor": given }))]);
        assert_eq!(number(&r.doc, 1, "FillPattern"), 0., "{given}");
        assert_eq!(geometry_cell(shape(&r, 1), "NoFill"), 1., "{given}");
        assert_eq!(counted(&r, "style_defaulted"), 0, "{given}");
        let r = opened(&[rect_with(json!({ "strokeColor": given }))]);
        assert_eq!(number(&r.doc, 1, "LinePattern"), 0., "{given}");
        near(number(&r.doc, 1, "LineColorTrans"), 1.);
    }
}

#[test]
fn an_alpha_multiplies_the_opacity() {
    let r = opened(&[rect_with(json!({"strokeColor":"#ff000080","backgroundColor":"rgb(0 255 0 / 50%)","opacity":50}))]);
    near(number(&r.doc, 1, "LineColorTrans"), 1. - 0.5 * 128. / 255.);
    near(number(&r.doc, 1, "FillForegndTrans"), 1. - 0.5 * 128. / 255.);
    assert_eq!(word(&r, 1, "FillForegnd"), "#00FF00");
    assert_eq!(number(&r.doc, 1, "FillPattern"), 1.);
}

#[test]
fn a_missing_or_empty_colour_takes_the_editors_default() {
    for fields in [json!({}), json!({"strokeColor":""}), json!({"strokeColor":null,"backgroundColor":""})] {
        let r = opened(&[rect_with(fields.clone())]);
        assert_eq!(word(&r, 1, "LineColor"), "#1E1E1E", "{fields}");
        assert_eq!(number(&r.doc, 1, "FillPattern"), 0., "{fields}");
        assert_eq!(counted(&r, "style_defaulted"), 0, "{fields}");
    }
}

#[test]
fn an_unreadable_colour_takes_the_default_and_is_counted() {
    for given in [json!("bluish"), json!("#12345"), json!("rgb(1,2)"), json!("url(#a)"), json!(7), json!([1, 2, 3])] {
        let r = opened(&[rect_with(json!({ "strokeColor": given.clone() }))]);
        assert_eq!(word(&r, 1, "LineColor"), "#1E1E1E", "{given}");
        assert_eq!(counted(&r, "style_defaulted"), 1, "{given}");
    }
}

fn paged(colour: &str) -> Read {
    let scene = json!({"type":"excalidraw","version":2,"elements":[rect("a",0.,0.,96.,48.)],"appState":{"viewBackgroundColor":colour}});
    read(&serde_json::to_vec(&scene).unwrap(), &Limits::default()).unwrap()
}
fn back_fill(r: &Read) -> (String, f64) {
    let page = r.doc.pages.get(0).unwrap();
    let back = r.doc.background_chain(page.id)[0];
    let sheet = &back.shapes.get(0).unwrap().sheet;
    let clear = sheet.cells.get("FillForegndTrans").and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.);
    (sheet.cells.get("FillForegnd").unwrap().value.as_ref().unwrap().text().to_owned(), clear)
}

#[test]
fn v21_a_page_colour_of_any_form() {
    for white in ["#fff", "#ffffff", "white", "rgb(255, 255, 255)", "#ffff"] {
        let r = paged(white);
        assert_eq!(r.doc.pages.len(), 1, "{white}");
        assert_eq!(counted(&r, "style_defaulted"), 0, "{white}");
    }
    for (given, want) in [("#ffc9c9", "#FFC9C9"), ("red", "#FF0000"), ("hsl(0, 100%, 50%)", "#FF0000")] {
        let r = paged(given);
        assert_eq!(r.doc.pages.len(), 2, "{given}");
        assert_eq!(back_fill(&r), (want.to_owned(), 0.), "{given}");
    }
    let (colour, clear) = back_fill(&paged("#ffc9c980"));
    assert_eq!(colour, "#FFC9C9");
    near(clear, 1. - 128. / 255.);
    for none in ["transparent", "#ffc9c900"] {
        let r = paged(none);
        assert_eq!(r.doc.pages.len(), 1, "{none}");
        assert_eq!(counted(&r, "page_background_approximated"), 1, "{none}");
    }
}

// Stroke width.

#[test]
fn v6_a_missing_or_zero_stroke_width_is_two_pixels() {
    let mut zero = rect("b", 200., 0., 96., 48.);
    zero["strokeWidth"] = json!(0);
    let r = opened(&[rect("a", 0., 0., 96., 48.), zero]);
    near(number(&r.doc, 1, "LineWeight"), 2. / 96.);
    near(number(&r.doc, 2, "LineWeight"), 2. / 96.);
    assert_eq!(counted(&r, "style_defaulted"), 0);
    let bad = opened(&[rect_with(json!({"strokeWidth":-3}))]);
    near(number(&bad.doc, 1, "LineWeight"), 2. / 96.);
    assert_eq!(counted(&bad, "style_defaulted"), 1);
}

#[test]
fn the_page_is_fitted_to_the_default_stroke() {
    let r = opened(&[rect("a", 0., 0., 96., 48.)]);
    near(page_number(&r.doc, "PageWidth"), (96. + 2. + 48.) / 96.);
    near(page_number(&r.doc, "PageHeight"), (48. + 2. + 48.) / 96.);
}

// Text defaults.

fn text_element(fields: Value) -> Value {
    let mut e = rect_with(fields);
    e["type"] = json!("text");
    e["text"] = json!("Words");
    e
}

#[test]
fn v12_the_line_height_is_the_familys_own() {
    let r = opened(&[text_element(json!({"fontSize":20,"fontFamily":2}))]);
    assert!((row_cell(&r, 1, "Character", "Size").number().unwrap() * 72. - 15.).abs() < 1e-7);
    assert_eq!(row_cell(&r, 1, "Character", "Font").text(), "Helvetica");
    near(row_cell(&r, 1, "Paragraph", "SpLine").number().unwrap(), -1.15);
    for (family, want) in [(1, 1.25), (2, 1.15), (3, 1.2), (5, 1.25), (6, 1.25), (7, 1.15), (8, 1.25), (9, 1.15), (10, 1.25), (4, 1.25), (999, 1.25)]
    {
        let r = opened(&[text_element(json!({ "fontFamily": family }))]);
        near(row_cell(&r, 1, "Paragraph", "SpLine").number().unwrap(), -want);
    }
    let given = opened(&[text_element(json!({"fontFamily":2,"lineHeight":2}))]);
    near(row_cell(&given, 1, "Paragraph", "SpLine").number().unwrap(), -2.);
}

#[test]
fn a_missing_font_family_is_family_five() {
    for fields in [json!({}), json!({"fontFamily":null})] {
        let r = opened(&[text_element(fields.clone())]);
        assert_eq!(row_cell(&r, 1, "Character", "Font").text(), "Excalifont", "{fields}");
        near(row_cell(&r, 1, "Paragraph", "SpLine").number().unwrap(), -1.25);
        assert_eq!(counted(&r, "font_substituted"), 0, "{fields}");
        assert!(r.doc.fonts.iter().any(|f| f.name_u.as_ref() == "Excalifont"));
    }
}

// Bound text.

fn label_in(owner: &str, x: f64, y: f64) -> Value {
    let mut t = rect("label", x, y, 20., 20.);
    t["type"] = json!("text");
    t["text"] = json!("label");
    t["containerId"] = json!(owner);
    t
}
fn long_path(kind: &str) -> Value {
    let mut a = rect("owner", 0., 0., 200., 0.);
    a["type"] = json!(kind);
    a["points"] = json!([[0, 0], [200, 0]]);
    a["boundElements"] = json!([{"id":"label","type":"text"}]);
    a
}
fn pin_formula(r: &Read, id: u32) -> Option<String> {
    shape(r, id).sheet.cells.get("PinX").unwrap().formula.text().map(str::to_owned)
}
/// The share of the path the label's pin follows. The pin itself lies at the saved place whatever the share is.
fn share_along(r: &Read, id: u32) -> f64 {
    let formula = pin_formula(r, id).unwrap();
    formula.split_once("Geometry1.Path,").unwrap().1.split(',').next().unwrap().parse().unwrap()
}

#[test]
fn v13_a_label_position_is_the_share_along_the_arrow() {
    let mut t = label_in("owner", 40., -10.);
    t["labelPosition"] = json!(0.25);
    let r = opened(&[long_path("arrow"), t]);
    near(number(&r.doc, 2, "PinX") - number(&r.doc, 1, "BeginX"), 50. / 96.);
    near(share_along(&r, 2), 0.25);
    // Saved at 150 pixels, the label still follows the point 50 pixels along.
    let mut moved = label_in("owner", 140., -10.);
    moved["labelPosition"] = json!(0.25);
    near(share_along(&opened(&[long_path("arrow"), moved]), 2), 0.25);
}

#[test]
fn a_label_position_on_the_arrow_is_not_read() {
    let mut arrow = long_path("arrow");
    arrow["labelPosition"] = json!(0.9);
    // The saved place of the label is 50 pixels along.
    let r = opened(&[arrow, label_in("owner", 40., -10.)]);
    near(share_along(&r, 2), 0.25);
}

#[test]
fn bound_text_never_takes_a_line() {
    let r = opened(&[long_path("line"), label_in("owner", 40., -10.)]);
    assert_eq!(pin_formula(&r, 2), None);
    assert_eq!(counted(&r, "label_detached"), 1);
    assert_eq!(counted(&r, "label_approximated"), 0);
}

// Legacy names.

#[test]
fn v19_a_draw_element_is_a_line() {
    let r = opened(&[json!({"id":"d","type":"draw","x":0,"y":0,"width":10,"height":0,"points":[[0,0],[10,0]]})]);
    near(number(&r.doc, 1, "Width"), 10. / 96.);
    assert!(shape(&r, 1).sheet.cells.contains_key("BeginX"));
}

#[test]
fn v8_the_old_crows_foot_names_are_the_cardinality_ends() {
    for (name, code) in [("crowfoot_one", 24.), ("crowfoot_many", 27.), ("crowfoot_one_or_many", 28.), ("dot", 10.)] {
        let mut a = long_path("arrow");
        a["startArrowhead"] = json!(name);
        let r = opened(&[a]);
        assert_eq!(number(&r.doc, 1, "BeginArrow"), code, "{name}");
        assert_eq!(number(&r.doc, 1, "EndArrow"), 1., "an arrow with no endArrowhead key: {name}");
        assert_eq!(counted(&r, "arrow_approximated"), 0, "{name}");
    }
}

// Bindings.

#[test]
fn v9_only_an_arrows_bindings_glue() {
    let mut line = long_path("line");
    line["endBinding"] = json!({"elementId":"r","fixedPoint":[1,0.5001],"mode":"orbit"});
    line["startBinding"] = json!({"elementId":"r","focus":0,"gap":1});
    let r = opened(&[rect("r", 220., -48., 96., 96.), line.clone()]);
    assert!(r.doc.pages.get(0).unwrap().connects.is_empty());
    assert!(!shape(&r, 1).sheet.sections.iter().any(|s| s.name.as_str() == "Connection"));
    assert_eq!(counted(&r, "binding_approximated"), 0);
    assert_eq!(counted(&r, "binding_unresolved"), 0);
    line["type"] = json!("arrow");
    let r = opened(&[rect("r", 220., -48., 96., 96.), line]);
    assert_eq!(r.doc.pages.get(0).unwrap().connects.len(), 2, "the same bindings on an arrow glue");
}

// Freehand.

fn stroke(points: Value, fields: Value) -> Value {
    let mut e = rect_with(fields);
    e["type"] = json!("freedraw");
    e["points"] = points;
    e
}

#[test]
fn v10_a_freehand_stroke_is_four_and_a_quarter_stroke_widths() {
    let points = json!([[0, 0], [40, 10], [80, 0]]);
    let r = opened(&[stroke(points.clone(), json!({"strokeWidth":1,"simulatePressure":true}))]);
    near(number(&r.doc, 1, "LineWeight"), 4.25 / 96.);
    near(number(&r.doc, 1, "LineCap"), 0.);
    let constant = stroke(points.clone(), json!({"strokeWidth":1,"strokeOptions":{"variability":"constant","streamline":0.5}}));
    near(number(&opened(&[constant]).doc, 1, "LineWeight"), 1.4 / 96.);
    for options in [json!({"variability":"variable"}), json!(null), json!("constant"), json!({}), json!({"variability":3})] {
        let r = opened(&[stroke(points.clone(), json!({"strokeWidth":2,"strokeOptions":options.clone()}))]);
        near(number(&r.doc, 1, "LineWeight"), 8.5 / 96.);
    }
    near(number(&opened(&[stroke(points, json!({}))]).doc, 1, "LineWeight"), 8.5 / 96.);
}

#[test]
fn a_pen_tap_is_a_disc_of_the_stroke_diameter() {
    let r = opened(&[stroke(json!([[0, 0]]), json!({"strokeWidth":4,"width":0,"height":0}))]);
    near(number(&r.doc, 1, "Width"), 17. / 96.);
    near(number(&r.doc, 1, "Height"), 17. / 96.);
    assert_eq!(number(&r.doc, 1, "FillPattern"), 1.);
    near(page_number(&r.doc, "PageWidth"), (17. + 48.) / 96.);
}

const LOOP_FILL: &str = "#a5d8ff";

#[test]
fn v11_a_stroke_ending_near_its_start_is_closed_and_filled() {
    let near_loop = json!([[0, 0], [50, 0], [50, 50], [4, 5]]);
    for kind in ["freedraw", "line"] {
        let mut e = stroke(near_loop.clone(), json!({ "backgroundColor": LOOP_FILL }));
        e["type"] = json!(kind);
        let r = opened(&[e]);
        let s = shape(&r, 1);
        assert_eq!(number(&r.doc, 1, "FillPattern"), 1., "{kind}");
        assert_eq!(geometry_cell(s, "NoFill"), 0., "{kind}");
        assert!(!s.sheet.cells.contains_key("BeginX"), "{kind}");
        let rows = &geometry(s).rows;
        assert_eq!(rows.len(), 5, "the path returns to its start: {kind}");
        for name in ["X", "Y"] {
            let at = |i: usize| rows.get(i).unwrap().cells.get(name).unwrap().value.as_ref().unwrap().number().unwrap();
            near(at(4), at(0));
        }
    }
}

#[test]
fn a_stroke_that_does_not_close_stays_open_and_unfilled() {
    // The ends of the first are 9 pixels apart, exactly 8 pixels in the second, which closes, and the third has only two points.
    let mut line = stroke(json!([[0, 0], [10, 0], [0, 9]]), json!({ "backgroundColor": LOOP_FILL }));
    line["type"] = json!("line");
    let r = opened(&[line.clone()]);
    assert_eq!(number(&r.doc, 1, "FillPattern"), 0.);
    assert!(shape(&r, 1).sheet.cells.contains_key("BeginX"));
    line["points"] = json!([[0, 0], [10, 0], [0, 8]]);
    assert!(!shape(&opened(&[line.clone()]), 1).sheet.cells.contains_key("BeginX"));
    line["points"] = json!([[0, 0], [6, 0]]);
    assert!(shape(&opened(&[line]), 1).sheet.cells.contains_key("BeginX"));
}

#[test]
fn a_loop_with_no_fill_colour_stays_open() {
    let near_loop = json!([[0, 0], [50, 0], [50, 50], [4, 5]]);
    for fields in [json!({}), json!({"backgroundColor":"transparent"}), json!({"backgroundColor":"#ffffff00"})] {
        let mut line = stroke(near_loop.clone(), fields.clone());
        line["type"] = json!("line");
        assert!(shape(&opened(&[line]), 1).sheet.cells.contains_key("BeginX"), "{fields}");
        let r = opened(&[stroke(near_loop.clone(), fields.clone())]);
        assert_eq!(number(&r.doc, 1, "FillPattern"), 0., "{fields}");
        assert_eq!(geometry(shape(&r, 1)).rows.len(), 4, "{fields}");
    }
    // An arrow is never filled.
    let mut arrow = stroke(near_loop, json!({ "backgroundColor": LOOP_FILL }));
    arrow["type"] = json!("arrow");
    assert_eq!(number(&opened(&[arrow]).doc, 1, "FillPattern"), 0.);
}

// Frames.

fn frame(kind: &str, fields: Value) -> Value {
    let mut e = rect_with(fields);
    e["type"] = json!(kind);
    e
}

#[test]
fn v15_a_frame_is_drawn_in_the_fixed_frame_style() {
    let odd = json!({"name":null,"strokeColor":"#ff0000","strokeWidth":7,"strokeStyle":"dotted","backgroundColor":"#00ff00","roughness":2,"fillStyle":"hachure"});
    for (fields, kind) in [(json!({"name":null,"strokeColor":"#bbb"}), "frame"), (odd.clone(), "frame"), (odd, "magicframe")] {
        let r = opened(&[frame(kind, fields)]);
        assert_eq!(word(&r, 1, "LineColor"), "#BBBBBB");
        near(number(&r.doc, 1, "LineWeight"), 2. / 96.);
        assert_eq!(number(&r.doc, 1, "LinePattern"), 1.);
        assert_eq!(number(&r.doc, 1, "FillPattern"), 0.);
        assert_eq!(geometry_cell(shape(&r, 1), "NoFill"), 1.);
        for note in ["sketch_approximated", "fill_approximated", "style_defaulted"] {
            assert_eq!(counted(&r, note), 0, "{note}");
        }
    }
}

#[test]
fn a_frame_always_has_corners_of_eight_pixels() {
    for kind in ["frame", "magicframe"] {
        let odd = json!({"name":null,"roundness":{"type":3,"value":40}});
        let r = opened(&[frame(kind, odd)]);
        near(number(&r.doc, 1, "Rounding"), 8. / 96.);
    }
}

#[test]
fn a_frame_name_sits_above_its_top_left_corner() {
    for (kind, name) in [("frame", json!("Mine")), ("magicframe", json!(null))] {
        let r = opened(&[frame(kind, json!({"name":name}))]);
        let height = number(&r.doc, 1, "Height");
        // The block's left edge is the frame's left edge: the pin and the locpin share their x.
        near(number(&r.doc, 1, "TxtPinX") - number(&r.doc, 1, "TxtLocPinX"), 0.);
        // The block's bottom edge is the frame's top edge: the pin and the locpin differ by the block's height.
        near(number(&r.doc, 1, "TxtPinY") - number(&r.doc, 1, "TxtLocPinY"), height);
        assert_eq!(row_cell(&r, 1, "Paragraph", "HorzAlign").number(), Some(0.), "{kind}");
    }
}

#[test]
fn a_frame_without_a_name_says_its_kind() {
    for (kind, want) in [("frame", "Frame"), ("magicframe", "AI Frame")] {
        let r = opened(&[frame(kind, json!({"name":null}))]);
        assert_eq!(format!("{:?}", shape(&r, 1).text.as_ref().unwrap().parts), format!("[Chars({want:?})]"));
        let named = opened(&[frame(kind, json!({"name":"Mine"}))]);
        assert!(format!("{:?}", shape(&named, 1).text).contains("Mine"));
    }
}

// Clipboard.

#[test]
fn v2_the_programming_interfaces_clipboard_is_clipboard_data() {
    let bytes = br#"{"type":"excalidraw-api/clipboard","elements":[]}"#;
    assert_eq!(sniff(bytes), Some(Form::Clipboard));
    assert_eq!(read(bytes, &Limits::default()).unwrap().report.form, Form::Clipboard);
}

// Rounded corners.

fn rounding(kind: &str, width: f64, height: f64, roundness: Value) -> Option<f64> {
    let mut e = rect("a", 0., 0., width, height);
    e["type"] = json!(kind);
    e["roundness"] = roundness;
    let r = opened(&[e]);
    shape(&r, 1).sheet.cells.get("Rounding").map(|c| c.value.as_ref().unwrap().number().unwrap())
}

#[test]
fn v7_rounded_rectangles_take_the_editors_radius() {
    for (width, height, roundness, pixels) in [
        (200., 100., json!({"type":3}), 25.),
        (400., 300., json!({"type":3}), 32.),
        (400., 300., json!({"type":2}), 75.),
        (400., 300., json!({"type":1}), 75.),
        (400., 300., json!({"type":3,"value":10}), 10.),
        (128., 300., json!({"type":3}), 32.),
        (36., 300., json!({"type":3,"value":10}), 9.),
    ] {
        let got = rounding("rectangle", width, height, roundness.clone()).unwrap_or_else(|| panic!("no Rounding: {roundness}"));
        near(got, pixels / 96.);
    }
}

#[test]
fn a_rounded_diamond_is_measured_on_half_its_width() {
    near(rounding("diamond", 200., 300., json!({"type":2})).unwrap(), 25. / 96.);
    near(rounding("diamond", 400., 100., json!({"type":3})).unwrap(), 32. / 96.);
}

#[test]
fn only_a_roundness_object_rounds_rectangles_and_diamonds() {
    for (kind, roundness) in
        [("rectangle", json!(null)), ("rectangle", json!({"type":9})), ("rectangle", json!("round")), ("ellipse", json!({"type":3}))]
    {
        assert_eq!(rounding(kind, 200., 100., roundness.clone()), None, "{kind} {roundness}");
    }
    let r = opened(&[rect_with(json!({"roundness":{"type":3}}))]);
    assert_eq!(counted(&r, "corner_approximated"), 1);
    assert_eq!(counted(&r, "curve_approximated"), 0);
}
