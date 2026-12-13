use diacraft_engine::{drawiofile, import};
use serde_json::json;
#[test]
fn existing_import_json_and_words_are_unchanged() {
    let v = json!({"name":"a.drawio","notes":[{"class":"drawio_effect_dropped","count":2,"cases":[]}],"routed":0,"left_unrouted":0});
    let dto = import::Imported::from_json(&v).unwrap();
    assert_eq!(dto.to_json(), v);
    assert_eq!(import::words(&dto), drawiofile::words(&dto));
    assert_eq!(import::what_changed(&dto), ["2 hand-drawn, glass or comic looks are drawn plain."]);
}

/// What the card says of `count` scene notes of one class.
fn scene_sentence(class: &str, count: u64) -> String {
    let v = json!({"name":"a.excalidraw","notes":[{"class":format!("scenejson_{class}"),"count":count,"cases":[]}],"routed":0,"left_unrouted":0});
    import::what_changed(&import::Imported::from_json(&v).unwrap()).concat()
}

#[test]
fn a_count_of_one_is_said_in_the_singular() {
    assert_eq!(
        [scene_sentence("elements_missing", 1), scene_sentence("element_dropped", 1)],
        ["1 scene with no elements opened as an empty drawing.", "1 element of an unknown type left out."]
    );
    assert_eq!(scene_sentence("element_dropped", 2), "2 elements of an unknown type left out.");
}

#[test]
fn every_scene_class_has_words_for_one_and_for_more() {
    let classes = [
        "sketch_approximated",
        "fill_approximated",
        "style_defaulted",
        "font_substituted",
        "text_wrap_approximated",
        "text_sanitized",
        "link_dropped",
        "degenerate_shape",
        "group_flattened",
        "frame_clipping_approximated",
        "frame_coupling_approximated",
        "frame_membership_unresolved",
        "page_background_approximated",
        "image_opacity_approximated",
        "image_unavailable",
        "image_mime_mismatch",
        "image_crop_approximated",
        "freehand_approximated",
        "pressure_approximated",
        "label_approximated",
        "label_detached",
        "label_inconsistent",
        "binding_approximated",
        "binding_unresolved",
        "curve_approximated",
        "corner_approximated",
        "arrow_approximated",
        "element_approximated",
        "sticky_approximated",
        "element_dropped",
        "elements_missing",
        "id_repaired",
        "geometry_defaulted",
        "size_repaired",
        "path_repaired",
        "stroke_dropped",
        "label_position_clamped",
        "label_owner_conflict",
    ];
    for class in classes {
        let (one, two) = (scene_sentence(class, 1), scene_sentence(class, 2));
        assert!(!one.contains("no words for"), "{class}: {one}");
        assert_ne!(one.strip_prefix("1 "), two.strip_prefix("2 "), "{class} says one as it says two: {one}");
    }
}
