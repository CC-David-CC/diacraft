use super::support::*;
use diacraft_scenejson::{Limits, read};
use serde_json::{Value, json};
use std::sync::Arc;
#[path = "../../../testkit/src/scenejson_media.rs"]
mod inputs;
pub use inputs::{b64, jpeg, png};
pub fn image(id: &str, file: &str) -> Value {
    let mut e = rect(id, 0., 0., 96., 96.);
    e["type"] = json!("image");
    e["fileId"] = json!(file);
    e
}
pub fn scene(elements: &[Value], bytes: &[u8], mime: &str) -> Vec<u8> {
    serde_json::to_vec(&json!({"type":"excalidraw","version":2,"elements":elements,"files":{"pic":{"id":"pic","mimeType":mime,"dataURL":format!("data:{mime};base64,{}",b64(bytes))}}})).unwrap()
}
pub fn media(r: &diacraft_scenejson::Read, at: usize) -> &Arc<diacraft_doc::Media> {
    r.doc.pages.get(0).unwrap().shapes.get(at).unwrap().foreign.as_ref().unwrap().picture.as_ref().unwrap()
}
#[test]
fn png_and_jpeg_import() {
    for (mime, bytes) in [("image/png", png()), ("image/jpeg", jpeg())] {
        let r = read(&scene(&[image("a", "pic")], &bytes, mime), &Limits::default()).unwrap();
        assert_eq!(media(&r, 0).bytes.as_ref(), bytes);
        assert_eq!(media(&r, 0).content_type.as_ref(), mime);
    }
}
#[test]
fn reused_media_shares_one_allocation() {
    let e = (0..2000).map(|i| image(&format!("i{i}"), "pic")).collect::<Vec<_>>();
    let r = read(&scene(&e, &png(), "image/png"), &Limits::default()).unwrap();
    for i in 1..2000 {
        assert!(Arc::ptr_eq(media(&r, 0), media(&r, i)));
    }
}
#[test]
fn unreferenced_payload_is_not_decoded() {
    let r = read(&scene(&[rect("a", 0., 0., 1., 1.)], b"damaged payload", "image/png"), &Limits::default()).unwrap();
    assert!(!r.report.notes.contains_key("scenejson_image_unavailable"));
}
#[test]
fn mime_mismatch_uses_actual_bytes() {
    let r = read(&scene(&[image("a", "pic")], &png(), "image/jpeg"), &Limits::default()).unwrap();
    assert_eq!(media(&r, 0).content_type.as_ref(), "image/png");
    assert_eq!(r.report.notes["scenejson_image_mime_mismatch"].count, 1);
}
#[test]
fn unsupported_crop_is_reported() {
    let mut e = image("a", "pic");
    e["crop"] = json!({"x":1,"y":0,"width":1,"height":1});
    e["scale"] = json!([-1, 1]);
    e["angle"] = json!(0.5);
    let r = read(&scene(&[e], &png(), "image/png"), &Limits::default()).unwrap();
    assert_eq!(r.report.notes["scenejson_image_crop_approximated"].count, 1);
    assert_eq!(number(&r.doc, 1, "FlipX"), 1.);
    assert_eq!(number(&r.doc, 1, "Angle"), -0.5);
}
#[test]
fn missing_and_remote_media_remain_inert() {
    for file in ["missing", "https://example.invalid/a.png"] {
        let r = read(&scene(&[image("a", file)], &png(), "image/png"), &Limits::default()).unwrap();
        assert_eq!(r.report.notes["scenejson_image_unavailable"].count, 1);
        assert!(r.doc.pages.get(0).unwrap().shapes.get(0).unwrap().foreign.is_none());
    }
}

#[test]
fn a_damaged_png_without_ihdr_is_a_placeholder_not_a_pixel_refusal() {
    let mut bytes = png();
    bytes[12..16].copy_from_slice(b"JUNK");
    bytes[16..20].copy_from_slice(&100_000u32.to_be_bytes());
    bytes[20..24].copy_from_slice(&100_000u32.to_be_bytes());
    let r = read(&scene(&[image("a", "pic")], &bytes, "image/png"), &Limits::default()).unwrap();
    assert_eq!(r.report.notes.get("scenejson_image_unavailable").map(|v| v.count), Some(1));
}

#[test]
fn thin_jpeg_scratch_is_admitted_before_decoding() {
    let mut data = jpeg();
    let at = data.windows(2).position(|v| v == [255, 192]).unwrap();
    data[at + 7..at + 9].copy_from_slice(&16384u16.to_be_bytes());
    let limits = Limits { max_live_bytes: 1 << 20, ..Default::default() };
    let error = read(&scene(&[image("a", "pic")], &data, "image/jpeg"), &limits).unwrap_err();
    assert!(error.words.contains("memory"), "{error}");
}
#[test]
fn jpeg_scans_are_funded_before_decoding() {
    let mut data = jpeg();
    for _ in 0..200 {
        data.extend([255, 218]);
    }
    let limits = Limits { max_work: 100_000, ..Default::default() };
    let error = read(&scene(&[image("a", "pic")], &data, "image/jpeg"), &limits).unwrap_err();
    assert!(error.words.contains("limit"), "{error}");
}
