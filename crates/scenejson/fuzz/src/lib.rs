//! Original generated recipes; no exported corpus is committed.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::panic)] // Fuzz invariants deliberately fail the harness.
use diacraft_scenejson::{Limits, ReadWork, read_counted};
use serde_json::json;
const SEED: &[u8] = br#"{"type":"excalidraw","version":2,"elements":[{"id":"a","type":"rectangle","x":0,"y":0,"width":96,"height":96}]}"#;
fn limits() -> Limits {
    Limits {
        max_file_bytes: 8192,
        max_elements: 64,
        max_points_each: 64,
        max_points_total: 512,
        max_live_bytes: 16 << 20,
        max_work: 2_000_000,
        ..Default::default()
    }
}
fn check(bytes: &[u8]) {
    let l = limits();
    let mut w = ReadWork::default();
    let a = read_counted(bytes, &l, &mut w);
    let mut z = ReadWork::default();
    let b = read_counted(bytes, &l, &mut z);
    assert_eq!(w, z);
    assert!(w.total <= l.max_work);
    assert!(w.peak_live_bytes <= l.max_live_bytes);
    match (a, b) {
        (Ok(a), Ok(b)) => {
            assert_eq!(a.doc, b.doc);
            assert_eq!(a.report, b.report);
            assert!(a.doc.check_limits().is_ok());
        }
        (Err(a), Err(b)) => {
            assert_eq!(a, b);
            assert!(a.class.starts_with("scenejson_"));
            assert!(!a.words.is_empty());
        }
        _ => panic!("nondeterministic admission"),
    }
}
pub fn seed_document() -> diacraft_doc::Document {
    diacraft_scenejson::read(SEED, &limits()).unwrap().doc
}
pub fn exercise_read(data: &[u8]) {
    check(data);
    if let Some((&mode, rest)) = data.split_first() {
        let mut seed = SEED.to_vec();
        let at = usize::from(mode) % seed.len();
        let amount = rest.len().min(4096);
        seed.splice(at..at, rest.iter().take(amount).copied());
        check(&seed);
    } else {
        check(SEED);
    }
}
pub fn exercise_relationships(data: &[u8]) {
    let n = data.len().min(24);
    let mut elements = Vec::new();
    for (i, &v) in data.iter().take(n).enumerate() {
        let id = format!("i{i}");
        let target = format!("i{}", usize::from(v) % n.max(1));
        let kind = match v % 6 {
            0 => "rectangle",
            1 => "text",
            2 => "arrow",
            3 => "freedraw",
            4 => "frame",
            _ => "unknown",
        };
        let mut e =
            json!({"id":id,"type":kind,"x":i*8,"y":v,"width":96,"height":96,"text":"λ generated","points":[[0,0],[48,96],[96,0]],"isDeleted":v==255});
        if v & 8 != 0 {
            e["groupIds"] = json!([format!("g{}", v % 4), format!("g{}", (v / 4) % 4)]);
        }
        if kind == "text" {
            e["containerId"] = json!(target);
        }
        if kind == "arrow" {
            e["endBinding"] = json!({"elementId":target,"fixedPoint":[0.5,0.5],"mode":"orbit"});
        }
        if v & 16 != 0 {
            e["boundElements"] = json!([{"id":target,"type":"text"}]);
        }
        if v & 32 != 0 {
            e["frameId"] = json!(target);
        }
        elements.push(e);
    }
    let bytes = serde_json::to_vec(&json!({"type":"excalidraw","version":2,"elements":elements})).unwrap();
    check(&bytes);
}
