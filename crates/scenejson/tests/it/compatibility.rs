use super::support::*;
use diacraft_scenejson::{Form, Limits, read, sniff};
use serde_json::json;
#[test]
fn public_envelopes_and_escaped_keys() {
    for (kind, version) in [("excalidraw", Some(1)), ("excalidraw", Some(2)), ("excalidraw/clipboard", None), ("excalidraw/clipboard", Some(2))] {
        let mut v = json!({"type":kind,"elements":[rect("a",0.,0.,96.,96.)]});
        if let Some(n) = version {
            v["version"] = json!(n);
        }
        let bytes = serde_json::to_vec(&v).unwrap();
        assert_eq!(read(&bytes, &Limits::default()).unwrap().doc.pages.get(0).unwrap().shapes.len(), 1);
        let text = String::from_utf8(bytes).unwrap().replace("\"type\"", "\"t\\u0079pe\"").replace("\"elements\"", "\"elem\\u0065nts\"");
        assert!(read(text.as_bytes(), &Limits::default()).is_ok());
    }
}
#[test]
fn unknown_fields_are_borrowed_and_camera_is_ignored() {
    let bytes = encoded(&[rect("a", 0., 0., 96., 96.)]);
    let expected = read(&bytes, &Limits::default()).unwrap();
    let mut v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    v["appState"] = json!({"zoom":{"value":1000000},"scrollX":1e10,"scrollY":-1e10});
    v["unknown"] = json!("x".repeat(100_000));
    v["x".repeat(4096)] = json!({"nested":[1,2,3]});
    let actual = read(&serde_json::to_vec(&v).unwrap(), &Limits::default()).unwrap();
    assert_eq!(actual.doc, expected.doc);
}
#[test]
fn conflicting_discriminators_stay_owned_by_scene_reader() {
    let bytes = br#"{"type":"excalidraw","type":"different","version":2,"elements":[]}"#;
    assert_eq!(sniff(bytes), Some(Form::Scene));
    assert_eq!(read(bytes, &Limits::default()).err().unwrap().class, "scenejson_malformed");
}
#[test]
fn oversized_recognized_prefix_keeps_reader_ownership() {
    let mut bytes = br#"{"type":"excalidraw","version":2,"elements":[]}"#.to_vec();
    bytes.resize((64 << 20) + 1, b' ');
    assert_eq!(sniff(&bytes), Some(Form::Scene));
    let e = read(&bytes, &Limits::default()).err().unwrap();
    assert_eq!(e.class, "scenejson_too_large");
    assert!(e.words.contains("byte limit"));
}
