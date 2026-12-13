use super::support::*;
use diacraft_scenejson::{Limits, read};
#[test]
fn rectangle_has_expected_paper_pose() {
    let r = read(&encoded(&[rect("r", 0.0, 0.0, 96.0, 48.0)]), &Limits::default()).unwrap();
    assert!((page_number(&r.doc, "PageWidth") - 146. / 96.).abs() < 1e-9);
    assert!((page_number(&r.doc, "PageHeight") - 98. / 96.).abs() < 1e-9);
    assert!((number(&r.doc, 1, "PinX") - 73. / 96.).abs() < 1e-9);
    assert!((number(&r.doc, 1, "PinY") - 49. / 96.).abs() < 1e-9);
}
#[test]
fn rotated_negative_scene_fits_page() {
    let mut e = rect("r", -96.0, -48.0, 96.0, 48.0);
    e["angle"] = serde_json::json!(std::f64::consts::FRAC_PI_2);
    let r = read(&encoded(&[e]), &Limits::default()).unwrap();
    assert!((page_number(&r.doc, "PageWidth") - 98. / 96.).abs() < 1e-9);
    assert!((page_number(&r.doc, "PageHeight") - 146. / 96.).abs() < 1e-9);
    assert!((number(&r.doc, 1, "Angle") + std::f64::consts::FRAC_PI_2).abs() < 1e-9);
}
#[test]
fn size_edits_scale_geometry() {
    let r = read(&encoded(&[rect("r", 0.0, 0.0, 96.0, 48.0)]), &Limits::default()).unwrap();
    let shape = r.doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    let formulas: Vec<_> =
        shape.sheet.sections.iter().flat_map(|s| s.rows.iter()).flat_map(|r| r.cells.values()).filter_map(|c| c.formula.text()).collect();
    assert!(formulas.iter().any(|f| f.contains("Width")));
    assert!(formulas.iter().any(|f| f.contains("Height")));
    let mut doc = r.doc;
    use diacraft_doc::{CellAddr, CellEdit, Owner, ShapeRef, SheetRef, Value, WriteOrigin};
    doc.write_cell(
        &SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0)),
        &CellAddr::direct("Width"),
        CellEdit::Value(Value::from_text("2")),
        WriteOrigin::Automation,
    )
    .unwrap();
    let report = diacraft_calc::commit(&mut doc, &Default::default(), Default::default());
    assert!(!report.budget_exhausted && !report.memory_exhausted);
    assert_eq!(
        doc.pages
            .get(0)
            .unwrap()
            .shapes
            .get(0)
            .unwrap()
            .sheet
            .sections
            .first()
            .unwrap()
            .rows
            .get(1)
            .unwrap()
            .cells
            .get("X")
            .unwrap()
            .value
            .as_ref()
            .unwrap()
            .number()
            .unwrap(),
        2.0
    );
}

#[test]
fn degenerate_closed_shape_warns_and_has_finite_geometry() {
    let r = read(&encoded(&[rect("r", 0.0, 0.0, 0.0, 0.0)]), &Limits::default()).unwrap();
    assert_eq!(r.report.notes.get("scenejson_degenerate_shape").unwrap().count, 1);
    assert!((number(&r.doc, 1, "Width") - 1.0 / 96.0).abs() < 1e-9);
}

#[test]
fn warning_examples_remain_bounded_after_escaping() {
    let mut e = rect("r", 0.0, 0.0, 96.0, 48.0);
    e["type"] = serde_json::json!("🐙".repeat(60));
    let r = read(&encoded(&[e]), &Limits::default()).unwrap();
    let case = r.report.notes.get("scenejson_element_dropped").unwrap().cases.first().unwrap();
    assert!(case.chars().count() <= 120, "{}", case.chars().count());
}

#[test]
fn selection_helpers_do_not_draw_or_change_page_fit() {
    let visible = rect("r", 0., 0., 96., 48.);
    let mut helper = rect("helper", 10000., 10000., 1000., 1000.);
    helper["type"] = serde_json::json!("selection");
    let r = read(&encoded(&[visible.clone(), helper]), &Limits::default()).unwrap();
    let plain = read(&encoded(&[visible]), &Limits::default()).unwrap();
    assert_eq!(r.doc.pages.get(0).unwrap().shapes.len(), 1);
    for key in ["PageWidth", "PageHeight"] {
        assert_eq!(page_number(&r.doc, key), page_number(&plain.doc, key));
    }
    assert!(!r.report.notes.contains_key("scenejson_element_approximated"));
}
