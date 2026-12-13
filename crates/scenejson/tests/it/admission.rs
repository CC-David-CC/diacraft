use diacraft_scenejson::{Form, sniff};

#[test]
fn recognizes_reordered_and_escaped_type() {
    for bytes in [br#"{"elements":[],"type":"excalidraw","version":2}"#.as_slice(), br#"{"elements":[],"ty\u0070e":"excalidraw","version":2}"#] {
        assert_eq!(sniff(bytes), Some(Form::Scene));
    }
}

#[test]
fn recognizes_clipboard_and_leaves_other_json_unclaimed() {
    assert_eq!(sniff(br#"{"type":"excalidraw/clipboard","elements":[]}"#), Some(Form::Clipboard));
    assert_eq!(sniff(br#"{"type":"unrelated","elements":[]}"#), None);
    assert_eq!(sniff(br#"{"nested":{"type":"excalidraw"},"elements":[]}"#), None);
}

#[test]
fn duplicate_escaped_key_and_trailing_input_are_refused() {
    for bytes in [
        br#"{"type":"excalidraw","ty\u0070e":"excalidraw","version":2,"elements":[]}"#.as_slice(),
        br#"{"type":"excalidraw","version":2,"elements":[]}{}"#,
    ] {
        let error = diacraft_scenejson::inspect(bytes, &Default::default()).unwrap_err();
        assert!(error.to_string().contains("damaged"));
    }
}

#[test]
fn caps_before_string_decode() {
    let limits = diacraft_scenejson::Limits { max_file_bytes: 32, ..Default::default() };
    let error = diacraft_scenejson::inspect(br#"{"type":"excalidraw","version":2,"elements":[]}"#, &limits).unwrap_err();
    assert!(error.to_string().contains("input byte limit"));
}

#[test]
fn caller_depth_and_memory_limits_refuse_in_words() {
    let bytes = br#"{"type":"excalidraw","version":2,"elements":[{}]}"#;
    let limits = diacraft_scenejson::Limits { max_json_depth: 2, ..Default::default() };
    assert!(diacraft_scenejson::inspect(bytes, &limits).unwrap_err().to_string().contains("parsing or work limit"));
    let limits = diacraft_scenejson::Limits { max_live_bytes: 8, ..Default::default() };
    assert!(diacraft_scenejson::inspect(bytes, &limits).unwrap_err().to_string().contains("parsing memory"));
}

#[test]
fn input_byte_limit_counts_bom() {
    let json = br#"{"type":"excalidraw","version":2,"elements":[]}"#;
    let mut bytes = vec![0xef, 0xbb, 0xbf];
    bytes.extend_from_slice(json);
    let limits = diacraft_scenejson::Limits { max_file_bytes: json.len(), ..Default::default() };
    assert!(diacraft_scenejson::inspect(&bytes, &limits).unwrap_err().to_string().contains("input byte limit"));
}

#[test]
fn skips_unreferenced_files_before_elements() {
    let bytes = br#"{"files":{"unused":{"dataURL":"deliberately not an image"}},"elements":[],"version":2,"type":"excalidraw"}"#;
    assert_eq!(diacraft_scenejson::inspect(bytes, &Default::default()).unwrap(), Form::Scene);
}

#[test]
fn conflicting_discriminator_is_damaged_not_another_format() {
    let bytes = br#"{"type":"excalidraw","version":2,"elements":[],"type":"other"}"#;
    let error = diacraft_scenejson::inspect(bytes, &Default::default()).unwrap_err();
    assert!(error.to_string().contains("damaged"), "{error}");
}
#[test]
fn recognized_discriminator_claims_a_damaged_tail() {
    let bytes = br#"{"type":"excalidraw","version":2,"elements":["#;
    assert_eq!(diacraft_scenejson::sniff(bytes), Some(diacraft_scenejson::Form::Scene));
    let e = diacraft_scenejson::inspect(bytes, &Default::default()).unwrap_err();
    assert!(e.words.contains("damaged"), "{e}");
}
