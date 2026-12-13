//! A damaged or unusual scene opens the way the source editor opens it: each repair is made and counted, and a file is refused only for what the editor cannot open either.
use super::support::*;
use diacraft_doc::Document;
use diacraft_scenejson::{Form, Limits, Read, inspect, read};
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn opened(elements: &[Value]) -> Read {
    read(&encoded(elements), &Limits::default()).unwrap()
}
fn counted(r: &Read, class: &str) -> u64 {
    r.report.notes.get(&format!("scenejson_{class}")).map_or(0, |n| n.count)
}
fn shapes(r: &Read) -> usize {
    r.doc.pages.get(0).unwrap().shapes.len()
}
fn scene_with(version: Value) -> Vec<u8> {
    serde_json::to_vec(&json!({"type":"excalidraw","version":version,"elements":[rect("a", 0., 0., 96., 48.)]})).unwrap()
}

#[test]
fn any_scene_version_or_none_opens() {
    for version in [json!(3), json!(99), json!(0), json!(-1), json!(1.5), json!("2.0"), json!(null)] {
        let bytes = scene_with(version.clone());
        assert_eq!(inspect(&bytes, &Limits::default()).unwrap(), Form::Scene, "{version}");
        assert_eq!(shapes(&read(&bytes, &Limits::default()).unwrap()), 1, "{version}");
    }
    let none = br#"{"type":"excalidraw","elements":[{"id":"a","type":"rectangle","x":0,"y":0,"width":96,"height":48}]}"#;
    assert_eq!(shapes(&read(none, &Limits::default()).unwrap()), 1);
}

#[test]
fn a_scene_without_elements_is_an_empty_drawing() {
    for bytes in [br#"{"type":"excalidraw"}"#.as_slice(), br#"{"type":"excalidraw","version":2,"elements":null}"#] {
        let r = read(bytes, &Limits::default()).unwrap();
        assert_eq!(r.doc, Document::new_blank());
        assert_eq!(counted(&r, "elements_missing"), 1);
    }
    for bytes in [
        br#"{"type":"excalidraw","version":2,"elements":5}"#.as_slice(),
        br#"{"type":"excalidraw","version":2,"elements":{}}"#,
        br#"{"type":"excalidraw","version":2,"elements":"none"}"#,
    ] {
        assert_eq!(read(bytes, &Limits::default()).unwrap_err().class, "scenejson_malformed");
    }
}

#[test]
fn a_repeated_id_gets_a_new_one() {
    let first = rect("r", 0., 0., 96., 48.);
    let second = rect("r", 200., 100., 96., 48.);
    let r = opened(&[first.clone(), second.clone()]);
    assert_eq!(shapes(&r), 2);
    assert_eq!(counted(&r, "id_repaired"), 1);
    let mut renamed = second;
    renamed["id"] = json!("another");
    assert_eq!(r.doc, opened(&[first, renamed]).doc, "the second element is drawn as if it had its own id");
}

#[test]
fn a_reference_to_a_repeated_id_goes_to_the_first_holder() {
    let mut label = rect("t", 10., 10., 20., 20.);
    label["type"] = json!("text");
    label["text"] = json!("x");
    label["containerId"] = json!("r");
    let r = opened(&[rect("r", 0., 0., 96., 96.), rect("r", 300., 0., 96., 96.), label]);
    let text = r.doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == 3).unwrap();
    assert!(text.sheet.cells.get("PinX").unwrap().formula.text().unwrap().contains("Sheet.1!"));
}

#[test]
fn a_new_id_is_never_the_id_of_a_later_element() {
    // The second `r` needs a new id; `~1` is the id of the third element, which is no repeat, so it keeps it, and the text that names `~1` follows it.
    let mut label = rect("t", 310., 10., 20., 20.);
    label["type"] = json!("text");
    label["text"] = json!("x");
    label["containerId"] = json!("~1");
    let r = opened(&[rect("r", 0., 0., 96., 96.), rect("r", 150., 0., 96., 96.), rect("~1", 300., 0., 96., 96.), label]);
    assert_eq!(shapes(&r), 4);
    assert_eq!(counted(&r, "id_repaired"), 1, "only the repeated id is repaired");
    let text = r.doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == 4).unwrap();
    assert!(
        text.sheet.cells.get("PinX").unwrap().formula.text().unwrap().contains("Sheet.3!"),
        "the label follows the element whose own id it names"
    );
}

#[test]
fn an_element_without_an_id_gets_one() {
    let mut anonymous = rect("x", 0., 0., 96., 48.);
    anonymous.as_object_mut().unwrap().remove("id");
    let mut empty = rect("", 200., 0., 96., 48.);
    empty["id"] = json!("");
    let r = opened(&[anonymous, empty]);
    assert_eq!(shapes(&r), 2);
    assert_eq!(counted(&r, "id_repaired"), 2);
}

#[test]
fn many_repeated_ids_stay_within_the_budgets() {
    let many: Vec<Value> = (0..5_000).map(|i| rect("same", f64::from(i), 0., 10., 10.)).collect();
    let r = opened(&many);
    assert_eq!(shapes(&r), 5_000);
    assert_eq!(counted(&r, "id_repaired"), 4_999);
    // A file that already uses the spelling of a new id does not make the repair loop.
    let tricky: Vec<Value> = ["~1", "~1", "~2", "~2", "~3", "~1"].iter().map(|id| rect(id, 0., 0., 10., 10.)).collect();
    let r = opened(&tricky);
    assert_eq!(shapes(&r), 6);
    let tight = Limits { max_work: 2_000, ..Default::default() };
    assert!(read(&encoded(&many), &tight).unwrap_err().words.contains("limit"));
}

#[test]
fn a_repeated_id_of_a_deleted_element_does_not_draw_it() {
    let mut gone = rect("r", 0., 0., 96., 48.);
    gone["isDeleted"] = true.into();
    let r = opened(&[rect("r", 0., 0., 96., 48.), gone]);
    assert_eq!(shapes(&r), 1);
}

#[test]
fn a_missing_position_or_size_is_zero() {
    let mut no_position = rect("a", 50., 70., 96., 48.);
    let object = no_position.as_object_mut().unwrap();
    object.remove("x");
    object.insert("y".to_owned(), Value::Null);
    let r = opened(&[no_position, rect("b", 200., 200., 96., 48.)]);
    assert_eq!(counted(&r, "geometry_defaulted"), 1);
    assert_eq!(r.doc, opened(&[rect("a", 0., 0., 96., 48.), rect("b", 200., 200., 96., 48.)]).doc);
    let mut no_height = rect("c", 0., 0., 96., 48.);
    no_height.as_object_mut().unwrap().remove("height");
    let r = opened(&[no_height]);
    assert_eq!(counted(&r, "geometry_defaulted"), 1);
    assert_eq!(counted(&r, "degenerate_shape"), 1);
    assert!((number(&r.doc, 1, "Width") - 1.0).abs() < 1e-9);
}

#[test]
fn negative_sizes_are_turned_positive() {
    let flipped = rect("b", 300., 100., -100., -50.);
    let plain = rect("b", 200., 50., 100., 50.);
    let r = opened(&[rect("a", 0., 0., 96., 48.), flipped]);
    assert_eq!(counted(&r, "size_repaired"), 1);
    assert_eq!(r.doc, opened(&[rect("a", 0., 0., 96., 48.), plain]).doc);
}

#[test]
fn a_line_with_fewer_than_two_points_gets_two_default_points() {
    let with_points = |kind: &str, points: Value| {
        let mut e = rect("l", 0., 0., 96., 48.);
        e["type"] = json!(kind);
        e["points"] = points;
        e
    };
    let default_points = json!([[0, 0], [96, 48]]);
    for kind in ["line", "arrow"] {
        let expected = opened(&[with_points(kind, default_points.clone())]);
        for points in [json!([]), json!([[5, 5]])] {
            let r = opened(&[with_points(kind, points.clone())]);
            assert_eq!(counted(&r, "path_repaired"), 1, "{kind} {points}");
            assert_eq!(r.doc, expected.doc, "{kind} {points}");
        }
        let mut absent = with_points(kind, json!([]));
        absent.as_object_mut().unwrap().remove("points");
        assert_eq!(opened(&[absent]).doc, expected.doc, "{kind} without a points field");
    }
}

#[test]
fn a_freehand_stroke_with_no_points_is_left_out() {
    let mut stroke = rect("s", 0., 0., 96., 48.);
    stroke["type"] = json!("freedraw");
    stroke["points"] = json!([]);
    let r = opened(&[stroke, rect("a", 0., 0., 96., 48.)]);
    assert_eq!(shapes(&r), 1);
    assert_eq!(counted(&r, "stroke_dropped"), 1);
}

#[test]
fn a_label_position_outside_zero_to_one_is_held_within_it() {
    let arrow = || {
        let mut a = rect("owner", 0., 0., 96., 96.);
        a["type"] = json!("arrow");
        a["points"] = json!([[0, 0], [96, 0], [96, 96]]);
        a
    };
    let label = |position: f64| {
        let mut t = rect("label", 84., 36., 24., 24.);
        t["type"] = json!("text");
        t["text"] = json!("λ");
        t["containerId"] = json!("owner");
        t["labelPosition"] = json!(position);
        t
    };
    for (given, held) in [(1.5, 1.0), (-3.0, 0.0), (1e9, 1.0)] {
        let r = opened(&[label(given), arrow()]);
        assert_eq!(counted(&r, "label_position_clamped"), 1, "{given}");
        assert_eq!(r.doc, opened(&[label(held), arrow()]).doc, "{given}");
    }
    assert_eq!(counted(&opened(&[label(0.5), arrow()]), "label_position_clamped"), 0);
}

#[test]
fn a_text_listed_by_two_owners_keeps_the_owner_it_names() {
    let mut a = rect("a", 0., 0., 96., 96.);
    let mut b = rect("b", 300., 0., 96., 96.);
    for owner in [&mut a, &mut b] {
        owner["boundElements"] = json!([{"id":"label","type":"text"}]);
    }
    let mut label = rect("label", 336., 36., 24., 24.);
    label["type"] = json!("text");
    label["text"] = json!("λ");
    label["containerId"] = json!("b");
    let r = opened(&[label, a, b]);
    assert_eq!(counted(&r, "label_owner_conflict"), 1);
    let text = r.doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == 1).unwrap();
    assert!(text.sheet.cells.get("PinX").unwrap().formula.text().unwrap().contains("Sheet.3!"), "the label follows b, the owner it names");
}

#[test]
fn an_unknown_element_type_is_dropped_and_counted() {
    let mut strange = rect("h", 5000., 5000., 500., 500.);
    strange["type"] = json!("hexagon");
    strange["text"] = json!("never drawn");
    let mut typeless = rect("t", 6000., 6000., 500., 500.);
    typeless.as_object_mut().unwrap().remove("type");
    let r = opened(&[rect("a", 0., 0., 96., 48.), strange, typeless]);
    assert_eq!(shapes(&r), 1);
    assert_eq!(counted(&r, "element_dropped"), 2);
    assert_eq!(counted(&r, "element_approximated"), 0);
    let plain = opened(&[rect("a", 0., 0., 96., 48.)]);
    for key in ["PageWidth", "PageHeight"] {
        assert_eq!(page_number(&r.doc, key), page_number(&plain.doc, key), "a dropped element does not change the page");
    }
}

#[test]
fn a_legacy_draw_element_is_read_as_a_line() {
    let make = |kind: &str| {
        let mut e = rect("d", 0., 0., 10., 0.);
        e["type"] = json!(kind);
        e["points"] = json!([[0, 0], [10, 0]]);
        e
    };
    let r = opened(&[make("draw")]);
    assert_eq!(shapes(&r), 1);
    assert_eq!(r.doc, opened(&[make("line")]).doc);
    assert_eq!(counted(&r, "element_dropped"), 0);
}

#[test]
fn a_sticky_note_is_a_filled_rectangle_and_its_label_stays_free() {
    let mut note = rect("s", 0., 0., 96., 96.);
    note["type"] = json!("stickynote");
    note["backgroundColor"] = json!("#ffec99");
    let mut label = rect("t", 10., 40., 70., 20.);
    label["type"] = json!("text");
    label["text"] = json!("remember");
    label["containerId"] = json!("s");
    let r = opened(&[note, label]);
    assert_eq!(shapes(&r), 2);
    let sticky = r.doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == 1).unwrap();
    assert!(sticky.text.is_none(), "the note carries no type name");
    assert_eq!(number(&r.doc, 1, "FillPattern"), 1.);
    assert_eq!(sticky.sheet.sections.iter().find(|g| g.name.as_str() == "Geometry").unwrap().rows.len(), 5);
    assert_eq!(counted(&r, "sticky_approximated"), 1);
    assert_eq!(counted(&r, "label_detached"), 1);
    assert_eq!(counted(&r, "element_approximated"), 0);
}

#[test]
fn a_locked_element_gets_every_lock_and_the_selection_lock() {
    let mut e = rect("a", 0., 0., 96., 48.);
    e["locked"] = json!(true);
    let r = opened(&[e]);
    for name in ["LockMoveX", "LockMoveY", "LockWidth", "LockHeight", "LockRotate", "LockDelete", "LockTextEdit", "LockSelect"] {
        assert_eq!(number(&r.doc, 1, name), 1., "{name}");
    }
    assert_eq!(counted(&r, "lock_approximated"), 0);
    let free = opened(&[rect("a", 0., 0., 96., 48.)]);
    assert!(!free.doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.cells.contains_key("LockSelect"));
}

#[test]
fn the_repairs_and_the_refusals_are_distinct() {
    // Not JSON, not an object, and coordinates beyond DiaCraft's own range are still refused.
    for bytes in
        [b"not json".as_slice(), b"[]", br#"{"type":"excalidraw","elements":[{"id":"a","type":"rectangle","x":1e12,"y":0,"width":1,"height":1}]}"#]
    {
        assert!(read(bytes, &Limits::default()).is_err());
    }
    let ids: BTreeSet<u32> =
        opened(&[rect("a", 0., 0., 1., 1.), rect("a", 0., 0., 1., 1.)]).doc.pages.get(0).unwrap().shapes.iter().map(|s| s.id).collect();
    assert_eq!(ids.len(), 2);
}
