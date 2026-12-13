use super::support::*;
use diacraft_doc::ShapeType;
use diacraft_scenejson::{Limits, read};
use serde_json::json;
use std::collections::BTreeMap;
fn world(shapes: &diacraft_doc::ShapeList, x: f64, y: f64, out: &mut BTreeMap<u32, (f64, f64, f64)>) {
    for shape in shapes {
        let s = &shape.sheet;
        let px = cell(s, "PinX") + x;
        let py = cell(s, "PinY") + y;
        if shape.kind == ShapeType::Group {
            world(&shape.children, px - cell(s, "LocPinX"), py - cell(s, "LocPinY"), out)
        } else {
            out.insert(shape.id, (px, py, cell(s, "Angle")));
        }
    }
}
fn positions(r: &diacraft_scenejson::Read) -> BTreeMap<u32, (f64, f64, f64)> {
    let mut out = BTreeMap::new();
    world(&r.doc.pages.get(0).unwrap().shapes, 0., 0., &mut out);
    out
}
fn grouped(id: &str, x: f64, groups: &[&str]) -> serde_json::Value {
    let mut e = rect(id, x, 0., 96., 48.);
    e["groupIds"] = json!(groups);
    e
}
#[test]
fn nested_contiguous_groups_keep_world_pose() {
    let mut a = grouped("a", -96., &["inner", "outer"]);
    a["angle"] = json!(0.4);
    let items = vec![a, grouped("b", 24., &["inner", "outer"]), grouped("c", 160., &["outer"])];
    let r = read(&encoded(&items), &Limits::default()).unwrap();
    let mut flat = items;
    for item in &mut flat {
        item.as_object_mut().unwrap().remove("groupIds");
    }
    let plain = read(&encoded(&flat), &Limits::default()).unwrap();
    let page = r.doc.pages.get(0).unwrap();
    assert_eq!(page.shapes.len(), 1);
    let outer = page.shapes.get(0).unwrap();
    assert_eq!(outer.kind, ShapeType::Group);
    assert_eq!(outer.children.get(0).unwrap().kind, ShapeType::Group);
    assert_eq!(outer.children.get(1).unwrap().id, 3);
    for (id, (x, y, a)) in positions(&plain) {
        let actual = positions(&r)[&id];
        assert!((actual.0 - x).abs() < 1e-8 && (actual.1 - y).abs() < 1e-8 && (actual.2 - a).abs() < 1e-8);
    }
}
#[test]
fn interleaved_group_is_flattened_without_reorder() {
    let r = read(&encoded(&[grouped("a", 0., &["g"]), grouped("b", 96., &[]), grouped("c", 192., &["g"])]), &Limits::default()).unwrap();
    assert_eq!(r.doc.pages.get(0).unwrap().shapes.iter().map(|s| s.id).collect::<Vec<_>>(), [1, 2, 3]);
    assert_eq!(r.report.notes["scenejson_group_flattened"].count, 1);
}
#[test]
fn cycles_refuse_in_words() {
    let e = match read(&encoded(&[grouped("a", 0., &["g", "h"]), grouped("b", 96., &["h", "g"])]), &Limits::default()) {
        Err(e) => e,
        Ok(_) => panic!("a group cycle was accepted"),
    };
    assert!(e.words.contains("cycle"), "{e}");
}
#[test]
fn deleted_members_do_not_hide_a_group_cycle() {
    let mut a = grouped("a", 0., &["g", "h"]);
    let mut b = grouped("b", 96., &["h", "g"]);
    a["isDeleted"] = json!(true);
    b["isDeleted"] = json!(true);
    let error = match read(&encoded(&[a, b]), &Limits::default()) {
        Err(e) => e,
        Ok(_) => panic!("a deleted cycle was accepted"),
    };
    assert!(error.words.contains("cycle"), "{error}");
}
#[test]
fn conflicting_parent_is_flattened_and_deleted_gaps_do_not_break_contiguity() {
    let r = read(&encoded(&[grouped("a", 0., &["g", "h"]), grouped("b", 96., &["g", "j"])]), &Limits::default()).unwrap();
    assert_eq!(r.report.notes["scenejson_group_flattened"].count, 1);
    let mut gap = grouped("deleted", 96., &[]);
    gap["isDeleted"] = json!(true);
    let r = read(&encoded(&[grouped("a", 0., &["g"]), gap, grouped("b", 192., &["g"])]), &Limits::default()).unwrap();
    assert_eq!(r.doc.pages.get(0).unwrap().shapes.len(), 1);
    assert!(!r.report.notes.contains_key("scenejson_group_flattened"));
}

#[test]
fn flattened_ancestors_cannot_duplicate_retained_groups() {
    for chains in [[vec!["B", "A", "P"], vec!["B", "A", "Q"]], [vec!["C", "B", "A", "P"], vec!["C", "B", "A", "Q"]]] {
        let items = [grouped("a", 0., &chains[0]), grouped("b", 192., &chains[1])];
        let r = read(&encoded(&items), &Limits::default()).unwrap();
        r.doc.validate().unwrap();
        let mut ids = std::collections::BTreeSet::new();
        fn unique(shapes: &diacraft_doc::ShapeList, ids: &mut std::collections::BTreeSet<u32>) {
            for shape in shapes {
                assert!(ids.insert(shape.id), "duplicate {}", shape.id);
                unique(&shape.children, ids);
            }
        }
        unique(&r.doc.pages.get(0).unwrap().shapes, &mut ids);
        assert_eq!(positions(&r).len(), 2);
    }
}
#[test]
fn completed_group_parents_still_count_toward_depth() {
    let limits = Limits { max_group_depth: 2, ..Default::default() };
    for items in [[grouped("a", 0., &["h", "j"]), grouped("b", 96., &["g", "h"])], [grouped("b", 96., &["g", "h"]), grouped("a", 0., &["h", "j"])]] {
        let error = read(&encoded(&items), &limits).unwrap_err();
        assert!(error.words.contains("limit"), "{error}");
    }
}

#[test]
fn flattening_conflicting_parents_preserves_consistent_descendants() {
    let a = grouped("a", 0., &["B", "A"]);
    let b = grouped("b", 96., &["C", "B", "A", "P"]);
    let c = grouped("c", 192., &["C", "B", "A", "P"]);
    fn groups(shapes: &diacraft_doc::ShapeList) -> usize {
        shapes.iter().map(|s| usize::from(s.kind == ShapeType::Group) + groups(&s.children)).sum()
    }
    for items in [[a.clone(), b.clone(), c.clone()], [b, c, a]] {
        let r = read(&encoded(&items), &Limits::default()).unwrap();
        r.doc.validate().unwrap();
        assert_eq!(groups(&r.doc.pages.get(0).unwrap().shapes), 2, "C and P must remain editable groups");
        assert_eq!(positions(&r).len(), 3);
        assert_eq!(r.report.notes["scenejson_group_flattened"].count, 2);
    }
}

#[test]
fn selection_helpers_cannot_change_visible_group_membership() {
    let mut helper = grouped("helper", 10000., &["g", "h"]);
    helper["type"] = json!("selection");
    let r = read(&encoded(&[grouped("a", 0., &["g"]), helper, grouped("b", 192., &["g"])]), &Limits::default()).unwrap();
    assert_eq!(r.doc.pages.get(0).unwrap().shapes.len(), 1);
    assert_eq!(r.doc.pages.get(0).unwrap().shapes.get(0).unwrap().kind, ShapeType::Group);
    assert!(!r.report.notes.contains_key("scenejson_group_flattened"));
}
