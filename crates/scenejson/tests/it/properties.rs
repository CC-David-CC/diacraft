use super::support::*;
use diacraft_scenejson::{Limits, read};
use serde_json::json;
#[test]
fn zero_axis_vectors_keep_their_source_centre() {
    let mut e = rect("stroke", 0., 0., 0., 96.);
    e["type"] = json!("freedraw");
    e["points"] = json!([[0, 0], [0, 96]]);
    let mut r = read(&encoded(&[e]), &Limits::default()).unwrap();
    let c = diacraft_calc::commit(&mut r.doc, &Default::default(), Default::default());
    assert_eq!(c.skipped, 0);
    let s = &r.doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet;
    let g = s.sections.iter().find(|g| g.name.as_str() == "Geometry").unwrap();
    let x = g.rows.first().unwrap().cells.get("X").unwrap().value.as_ref().unwrap().number().unwrap();
    assert!((cell(s, "PinX") - cell(s, "LocPinX") + x - 28.25 / 96.).abs() < 1e-8);
}
#[test]
fn rounded_polygons_report_clean_approximation() {
    let mut e = rect("p", 0., 0., 96., 96.);
    e["type"] = json!("line");
    e["points"] = json!([[0, 0], [96, 0], [0, 96], [0, 0]]);
    e["roundness"] = json!({"type":2});
    let r = read(&encoded(&[e]), &Limits::default()).unwrap();
    assert_eq!(r.report.notes["scenejson_curve_approximated"].count, 1);
}
