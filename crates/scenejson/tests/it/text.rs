use super::support::*;
use diacraft_scenejson::{Limits, read};
use serde_json::json;
fn label() -> serde_json::Value {
    let mut e = rect("t", 0., 0., 96., 48.);
    e["type"] = json!("text");
    e["text"] = json!("Hello\n世界");
    e
}
#[test]
fn unicode_breaks_and_pose_survive() {
    let r = read(&encoded(&[label()]), &Limits::default()).unwrap();
    let s = r.doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    assert!(format!("{:?}", s.text).contains("世界"));
    assert_eq!(number(&r.doc, 1, "VerticalAlign"), 0.);
    assert_eq!(number(&r.doc, 1, "PinX"), 0.75);
}
#[test]
fn source_units_become_points() {
    let mut e = label();
    e["fontSize"] = json!(20);
    let r = read(&encoded(&[e]), &Limits::default()).unwrap();
    let sheet = &r.doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet;
    let section = sheet.sections.iter().find(|s| s.name.as_str() == "Character").unwrap();
    let c = section.rows.first().unwrap().cells.get("Size").unwrap();
    assert!((c.value.as_ref().unwrap().number().unwrap() * 72. - 15.).abs() < 1e-7);
}
#[test]
fn invalid_style_gets_reported_default() {
    let mut e = label();
    e["fontSize"] = json!(-5);
    e["opacity"] = json!("oops");
    let r = read(&encoded(&[e]), &Limits::default()).unwrap();
    assert_eq!(number(&r.doc, 1, "LineColorTrans"), 0.);
    assert_eq!(r.report.notes["scenejson_style_defaulted"].count, 2);
}
#[test]
fn camera_does_not_change_geometry() {
    let data = encoded(&[label()]);
    let mut root: serde_json::Value = serde_json::from_slice(&data).unwrap();
    root["appState"] = json!({"zoom":{"value":9},"scrollX":-9999,"scrollY":123});
    let a = read(&data, &Limits::default()).unwrap();
    let b = read(&serde_json::to_vec(&root).unwrap(), &Limits::default()).unwrap();
    assert_eq!(a.doc, b.doc);
}
#[test]
fn defaults_are_counted_once_per_source_value() {
    let mut e = label();
    e["fontFamily"] = json!(999);
    e["strokeColor"] = json!("invalid");
    let r = read(&encoded(&[e]), &Limits::default()).unwrap();
    assert_eq!(r.report.notes["scenejson_font_substituted"].count, 1);
    assert_eq!(r.report.notes["scenejson_style_defaulted"].count, 1);
}
#[test]
fn supported_text_cells_survive_reevaluation() {
    let mut r = read(&encoded(&[label()]), &Limits::default()).unwrap();
    let before = r.doc.pages.clone();
    let report = diacraft_calc::commit(&mut r.doc, &Default::default(), Default::default());
    assert!(!report.budget_exhausted && !report.memory_exhausted);
    assert_eq!(r.doc.pages, before);
}
