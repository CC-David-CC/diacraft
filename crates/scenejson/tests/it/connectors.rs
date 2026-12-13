use super::support::*;
use diacraft_scenejson::{Limits, read};
use serde_json::{Value, json};
fn arrow() -> Value {
    let mut e = rect("wire", 0., 0., 192., 96.);
    e["type"] = json!("arrow");
    e["points"] = json!([[0, 0], [96, 0], [192, 96]]);
    e["endBinding"] = json!({"elementId":"target","focus":0.,"gap":5.});
    e
}
fn target() -> Value {
    rect("target", 240., 48., 96., 96.)
}
#[test]
fn later_target_resolves() {
    let r = read(&encoded(&[arrow(), target()]), &Limits::default()).unwrap();
    assert_eq!(r.doc.pages.get(0).unwrap().shapes.get(0).unwrap().kind, diacraft_doc::ShapeType::Shape);
    let c = r.doc.pages.get(0).unwrap().connects.iter().next().expect("missing native glue");
    assert_eq!((c.from_sheet, c.to_sheet), (1, 2));
    assert_eq!(c.from_cell.as_deref(), Some("EndX"));
    assert_eq!(r.report.notes["scenejson_binding_approximated"].count, 1);
    assert!((number(&r.doc, 1, "EndX") - (2.25 + 1. / 96.)).abs() < 1e-9);
    assert!((number(&r.doc, 1, "EndY") - (0.75 + 1. / 96.)).abs() < 1e-9);
}
#[test]
fn both_binding_variants_attach() {
    for binding in [json!({"elementId":"target","focus":0.3,"gap":9}), json!({"elementId":"target","fixedPoint":[0.2,1.0],"mode":"orbit"})] {
        let mut a = arrow();
        a["endBinding"] = binding;
        let r = read(&encoded(&[a, target()]), &Limits::default()).unwrap();
        assert_eq!(r.doc.pages.get(0).unwrap().connects.len(), 1);
        assert_eq!(r.report.notes["scenejson_binding_approximated"].count, 1);
    }
}
#[test]
fn initial_waypoints_are_unchanged() {
    let mut a = arrow();
    a["endBinding"] = Value::Null;
    let r = read(&encoded(&[a]), &Limits::default()).unwrap();
    let s = &r.doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet;
    let geom = s.sections.iter().find(|s| s.name.as_str() == "Geometry").unwrap();
    assert_eq!(geom.rows.len(), 3);
    let x = cell(s, "PinX") - cell(s, "Width") * 0.5 * cell(s, "Angle").cos();
    let y = cell(s, "PinY") - cell(s, "Width") * 0.5 * cell(s, "Angle").sin();
    let row = geom.rows.get(1).unwrap();
    let lx = row.cells.get("X").unwrap().value.as_ref().unwrap().number().unwrap();
    let ly = row.cells.get("Y").unwrap().value.as_ref().unwrap().number().unwrap();
    let angle = cell(s, "Angle");
    assert!((x + lx * angle.cos() - ly * angle.sin() - (1.25 + 1. / 96.)).abs() < 1e-8);
    assert!((y + lx * angle.sin() + ly * angle.cos() - (1.25 + 1. / 96.)).abs() < 1e-8);
    assert_eq!(cell(s, "ConFixedCode"), 3.);
}
#[test]
fn missing_target_keeps_free_end() {
    let r = read(&encoded(&[arrow(), rect("target-similar", 0., 0., 48., 48.)]), &Limits::default()).unwrap();
    assert!(r.doc.pages.get(0).unwrap().connects.is_empty());
    assert_eq!(r.report.notes["scenejson_binding_unresolved"].count, 1);
    assert!((number(&r.doc, 1, "EndX") - (2.25 + 1. / 96.)).abs() < 1e-9);
    assert!((number(&r.doc, 1, "EndY") - (0.25 + 1. / 96.)).abs() < 1e-9);
}
#[test]
fn curved_route_reports_polyline() {
    let mut a = arrow();
    a["endBinding"] = Value::Null;
    a["roundness"] = json!({"type":2});
    let r = read(&encoded(&[a]), &Limits::default()).unwrap();
    assert_eq!(r.report.notes["scenejson_curve_approximated"].count, 1);
    assert_eq!(
        r.doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").unwrap().rows.len(),
        3
    );
}
#[test]
fn rotated_group_target_keeps_endpoint_through_recalculation() {
    let mut a = arrow();
    let mut t = target();
    a["groupIds"] = json!(["g"]);
    t["groupIds"] = json!(["other"]);
    t["angle"] = json!(0.4);
    let mut r = read(&encoded(&[a, t]), &Limits::default()).unwrap();
    let reference = r.doc.find_shape(diacraft_doc::Owner::Page(1), 1).unwrap();
    let before = (cell(&r.doc.shape(&reference).unwrap().sheet, "EndX"), cell(&r.doc.shape(&reference).unwrap().sheet, "EndY"));
    let done = diacraft_calc::commit(&mut r.doc, &Default::default(), Default::default());
    assert!(!done.budget_exhausted && !done.memory_exhausted);
    assert_eq!(done.skipped, 0);
    let s = &r.doc.shape(&reference).unwrap().sheet;
    assert!((cell(s, "EndX") - before.0).abs() < 1e-8);
    assert!((cell(s, "EndY") - before.1).abs() < 1e-8);
}

#[test]
fn unsupported_deleted_and_degenerate_targets_leave_ends_free() {
    for variant in ["deleted", "unknown", "degenerate"] {
        let mut t = target();
        match variant {
            "deleted" => t["isDeleted"] = json!(true),
            "unknown" => t["type"] = json!("unknown"),
            _ => t["width"] = json!(0),
        }
        let r = read(&encoded(&[arrow(), t]), &Limits::default()).unwrap();
        assert_eq!(r.doc.pages.get(0).unwrap().connects.len(), 0, "{variant}");
        assert_eq!(r.report.notes["scenejson_binding_unresolved"].count, 1, "{variant}");
    }
}

#[test]
fn rotated_negative_points_use_saved_path_centre() {
    let mut a = arrow();
    a["endBinding"] = Value::Null;
    a["points"] = json!([[0., 0.], [-96., 96.]]);
    a["angle"] = json!(std::f64::consts::FRAC_PI_2);
    let r = read(&encoded(&[a, rect("anchor", -192., -192., 1., 1.)]), &Limits::default()).unwrap();
    assert!((number(&r.doc, 1, "BeginX") - (2.25 + 1. / 96.)).abs() < 1e-8);
}
#[test]
fn public_cardinality_marks_map_to_native_ends() {
    for (name, code) in [
        ("cardinality_one", 24.),
        ("cardinality_exactly_one", 25.),
        ("cardinality_many", 27.),
        ("cardinality_one_or_many", 28.),
        ("cardinality_zero_or_one", 30.),
        ("cardinality_zero_or_many", 29.),
    ] {
        let mut a = arrow();
        a["endBinding"] = Value::Null;
        a["endArrowhead"] = json!(name);
        let r = read(&encoded(&[a]), &Limits::default()).unwrap();
        assert_eq!(number(&r.doc, 1, "EndArrow"), code, "{name}");
    }
}
