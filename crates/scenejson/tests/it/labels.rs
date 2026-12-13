use super::support::*;
use diacraft_scenejson::{Limits, read};
use serde_json::{Value, json};
fn label(owner: &str) -> Value {
    let mut t = rect("label", 36., 36., 24., 24.);
    t["type"] = json!("text");
    t["text"] = json!("λ label");
    t["containerId"] = json!(owner);
    t
}
fn stable(elements: &[Value]) -> diacraft_scenejson::Read {
    let mut r = read(&encoded(elements), &Limits::default()).unwrap();
    let before = (number(&r.doc, 1, "PinX"), number(&r.doc, 1, "PinY"));
    let c = diacraft_calc::commit(&mut r.doc, &Default::default(), Default::default());
    assert_eq!(c.skipped, 0);
    assert!((number(&r.doc, 1, "PinX") - before.0).abs() < 1e-8);
    assert!((number(&r.doc, 1, "PinY") - before.1).abs() < 1e-8);
    r
}
#[test]
fn one_owner_one_visible_label() {
    let r = stable(&[label("owner"), rect("owner", 0., 0., 96., 96.)]);
    let s = r.doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    assert!(s.sheet.cells.get("PinX").unwrap().formula.text().is_some());
    assert_eq!(r.doc.pages.get(0).unwrap().shapes.iter().filter(|s| s.text.is_some()).count(), 1);
}
#[test]
fn orphan_keeps_saved_position() {
    let r = stable(&[label("missing")]);
    assert_eq!(r.report.notes["scenejson_label_detached"].count, 1);
}
#[test]
fn inconsistent_reverse_reference_warns() {
    let mut o = rect("owner", 0., 0., 96., 96.);
    o["boundElements"] = json!([{"id":"label","type":"text"}]);
    let r = stable(&[label("missing"), o]);
    assert_eq!(r.report.notes["scenejson_label_inconsistent"].count, 1);
}
#[test]
fn arrow_label_follows_route() {
    let mut a = rect("owner", 0., 0., 96., 96.);
    a["type"] = json!("arrow");
    a["points"] = json!([[0, 0], [96, 0], [96, 96]]);
    let mut t = label("owner");
    t["x"] = json!(84);
    t["y"] = json!(36);
    t["labelPosition"] = json!(0.75);
    let r = stable(&[t, a]);
    assert!(r.doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.cells.get("PinX").unwrap().formula.text().unwrap().contains("POINTALONGPATH"));
}
#[test]
fn zero_length_route_detaches() {
    let mut a = rect("owner", 0., 0., 0., 0.);
    a["type"] = json!("arrow");
    a["points"] = json!([[0, 0], [0, 0]]);
    let r = stable(&[label("owner"), a]);
    assert_eq!(r.report.notes["scenejson_label_detached"].count, 1);
}

#[test]
fn closest_tie_uses_earliest_segment() {
    let mut a = rect("owner", 0., 0., 96., 96.);
    a["type"] = json!("arrow");
    a["points"] = json!([[0, 0], [96, 0], [96, 96]]);
    let r = stable(&[label("owner"), a]);
    let f = r.doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.cells.get("PinX").unwrap().formula.text().unwrap();
    assert!((path_place(f).0 - 0.25).abs() < 1e-9, "{f}");
}
/// The share along the path and the offset across it that a label's pin formula holds.
fn path_place(formula: &str) -> (f64, f64) {
    let mut parts = formula.split_once("Geometry1.Path,").unwrap().1.split([',', ')']);
    (parts.next().unwrap().parse().unwrap(), parts.next().unwrap().parse().unwrap())
}
#[test]
fn perpendicular_offset_is_part_of_path_formula() {
    let mut a = rect("owner", 0., 0., 96., 0.);
    a["type"] = json!("arrow");
    a["points"] = json!([[0, 0], [96, 0]]);
    let r = stable(&[label("owner"), a]);
    let f = r.doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.cells.get("PinX").unwrap().formula.text().unwrap();
    let (along, across) = path_place(f);
    assert!((along - 0.5).abs() < 1e-9 && (across + 0.5).abs() < 1e-9, "{f}");
}

#[test]
fn a_corner_label_uses_the_evaluators_outgoing_tangent() {
    let mut a = rect("owner", 0., 0., 96., 96.);
    a["type"] = json!("arrow");
    a["points"] = json!([[0, 0], [96, 0], [96, 96]]);
    a["labelPosition"] = json!(0.5);
    let mut t = label("owner");
    t["x"] = json!(108);
    t["y"] = json!(-36);
    stable(&[t, a]);
}
#[test]
fn a_tiny_owner_keeps_the_label_as_finite_free_text() {
    for width in [1e-310, 1e-15] {
        let r = stable(&[label("owner"), rect("owner", 0., 0., width, 96.)]);
        assert_eq!(r.report.notes.get("scenejson_label_detached").map(|v| v.count), Some(1));
        assert!(r.doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.cells.get("PinX").unwrap().formula.text().is_none());
    }
}

#[test]
fn stale_reverse_claims_do_not_conflict_without_visible_text() {
    for state in ["missing", "deleted", "nontext"] {
        let mut a = rect("a", 0., 0., 96., 96.);
        let mut b = rect("b", 192., 0., 96., 96.);
        for owner in [&mut a, &mut b] {
            owner["boundElements"] = json!([{"id":"label","type":"text"}]);
        }
        let mut items = vec![a, b];
        if state != "missing" {
            let mut t = label("a");
            if state == "deleted" {
                t["isDeleted"] = json!(true);
            } else {
                t["type"] = json!("rectangle");
            }
            items.push(t);
        }
        let r = read(&encoded(&items), &Limits::default()).unwrap();
        assert_eq!(r.report.notes["scenejson_label_inconsistent"].count, 2);
    }
}
