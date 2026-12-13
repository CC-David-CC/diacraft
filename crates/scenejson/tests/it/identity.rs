use super::support::*;
use diacraft_scenejson::{Limits, read};
#[test]
fn empty_scene_uses_native_defaults() {
    let r = read(&encoded(&[]), &Limits::default()).unwrap();
    assert_eq!(r.doc, diacraft_doc::Document::new_blank());
}
#[test]
fn element_budget_is_charged_before_deleted_record_is_skipped() {
    let mut gone = rect("r", 0.0, 0.0, 96.0, 48.0);
    gone["isDeleted"] = true.into();
    let limits = Limits { max_elements: 0, ..Default::default() };
    assert!(read(&encoded(&[gone]), &limits).unwrap_err().to_string().contains("limit"));
}

#[test]
fn lowered_id_limit_does_not_shorten_format_type_names() {
    let limits = Limits { max_id_bytes: 1, ..Default::default() };
    let r = read(&encoded(&[rect("r", 0.0, 0.0, 96.0, 48.0)]), &limits).unwrap();
    assert_eq!(r.doc.pages.get(0).unwrap().shapes.len(), 1);
}
