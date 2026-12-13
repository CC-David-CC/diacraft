use super::support::*;
use diacraft_scenejson::{Limits, read};
use serde_json::json;
#[test]
fn opacity_and_strokes_map_to_cells() {
    let mut e = rect("a", 0., 0., 96., 48.);
    e["opacity"] = json!(40);
    e["strokeWidth"] = json!(3);
    e["strokeStyle"] = json!("dashed");
    e["backgroundColor"] = json!("#abcdef");
    let r = read(&encoded(&[e]), &Limits::default()).unwrap();
    assert_eq!(number(&r.doc, 1, "FillPattern"), 1.);
    assert_eq!(number(&r.doc, 1, "LinePattern"), 2.);
    assert_eq!(number(&r.doc, 1, "LineColorTrans"), 0.6);
    // A dashed line is half a pixel wider than its stroke width of 3.
    assert!((number(&r.doc, 1, "LineWeight") - 3.5 / 96.).abs() < 1e-8);
}
#[test]
fn rough_and_patterned_fills_are_counted() {
    let mut e = rect("a", 0., 0., 96., 48.);
    e["roughness"] = json!(1);
    e["fillStyle"] = json!("hachure");
    let r = read(&encoded(&[e]), &Limits::default()).unwrap();
    assert_eq!(r.report.notes["scenejson_sketch_approximated"].count, 1);
    assert_eq!(r.report.notes["scenejson_fill_approximated"].count, 1);
}
#[test]
fn unsafe_link_scheme_is_reported() {
    let mut e = rect("a", 0., 0., 96., 48.);
    e["link"] = json!("javascript:bad()");
    let r = read(&encoded(&[e]), &Limits::default()).unwrap();
    assert_eq!(r.report.notes["scenejson_link_dropped"].count, 1);
    assert!(!r.doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.sections.iter().any(|s| s.name.as_str() == "Hyperlink"));
}

#[test]
fn rounded_boxes_report_the_circular_corner_approximation() {
    for kind in ["rectangle", "diamond"] {
        let mut e = rect("a", 0., 0., 96., 96.);
        e["type"] = serde_json::json!(kind);
        e["roughness"] = serde_json::json!(0);
        e["roundness"] = serde_json::json!({"type":3});
        let r = diacraft_scenejson::read(&encoded(&[e]), &diacraft_scenejson::Limits::default()).unwrap();
        assert_eq!(r.report.notes.get("scenejson_corner_approximated").map(|n| n.count), Some(1));
    }
}
