use super::support::*;
use diacraft_scenejson::{Limits, ReadWork, read, read_counted};
use serde_json::{Value, json};
fn stroke() -> Value {
    let mut e = rect("stroke", 0., 0., 96., 96.);
    e["type"] = json!("freedraw");
    e["points"] = json!([[0, 0], [48, 96], [96, 0]]);
    e["opacity"] = json!(50);
    e
}
#[test]
fn stroke_remains_vector_and_resizes() {
    let mut r = read(&encoded(&[stroke()]), &Limits::default()).unwrap();
    let s = r.doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    assert!(s.foreign.is_none());
    let g = s.sheet.sections.iter().find(|g| g.name.as_str() == "Geometry").unwrap();
    assert_eq!(g.rows.len(), 3);
    assert_eq!(cell(&s.sheet, "LineColorTrans"), 0.5);
    let reference = r.doc.find_shape(diacraft_doc::Owner::Page(1), 1).unwrap();
    r.doc
        .write_cell(
            &diacraft_doc::SheetRef::Shape(reference.clone()),
            &diacraft_doc::CellAddr::direct("Width"),
            diacraft_doc::CellEdit::Value(diacraft_doc::Value::from_text("2")),
            diacraft_doc::WriteOrigin::Automation,
        )
        .unwrap();
    let c = diacraft_calc::commit(&mut r.doc, &Default::default(), Default::default());
    assert_eq!(c.skipped, 0);
    let s = &r.doc.shape(&reference).unwrap().sheet;
    let g = s.sections.iter().find(|g| g.name.as_str() == "Geometry").unwrap();
    assert_eq!(g.rows.last().unwrap().cells.get("X").unwrap().value.as_ref().unwrap().number(), Some(2.));
}
#[test]
fn polygon_stays_closed_and_filled() {
    let mut e = stroke();
    e["type"] = json!("line");
    e["points"] = json!([[0, 0], [96, 0], [48, 96], [0, 0]]);
    e["backgroundColor"] = json!("#abcdef");
    let r = read(&encoded(&[e]), &Limits::default()).unwrap();
    let s = r.doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    assert_eq!(s.sheet.sections.iter().find(|g| g.name.as_str() == "Geometry").unwrap().rows.len(), 4);
    assert_eq!(cell(&s.sheet, "FillPattern"), 1.);
    assert!(!s.sheet.cells.contains_key("BeginX"));
}
#[test]
fn pressure_difference_is_counted() {
    let mut e = stroke();
    e["pressures"] = json!([0.1, 0.9, 0.1]);
    let r = read(&encoded(&[e]), &Limits::default()).unwrap();
    assert_eq!(r.report.notes["scenejson_pressure_approximated"].count, 1);
}
#[test]
fn total_points_cap_is_enforced() {
    let l = Limits { max_points_total: 5, ..Default::default() };
    let mut e = stroke();
    e["id"] = json!("second");
    let err = read(&encoded(&[stroke(), e]), &l).err().unwrap();
    assert!(err.to_string().contains("limit"));
}
#[test]
fn point_boundary_and_linear_work() {
    for n in [1, 10, 100, 20_000, 20_001] {
        let mut e = stroke();
        e["points"] = json!((0..n).map(|i| [i % 96, i % 48]).collect::<Vec<_>>());
        let mut w = ReadWork::default();
        let r = read_counted(&encoded(&[e]), &Limits::default(), &mut w);
        if n <= 20_000 {
            assert!(r.is_ok(), "{n}: {:?}", r.err());
            assert!(w.total < 100_000 + n as u64 * 1000);
        } else {
            assert!(r.err().unwrap().to_string().contains("limit"));
        }
    }
}
