//! Paste as Hyperlink's side of the engine (
//! vector V11): `edit.paste_hyperlink` makes one text shape with one hyperlink in one undo step, the address Paste as Hyperlink takes from text, and a copy
//! that names its drawing's file in the shapes format (fragment version 2); version 1 is refused. Numbers are paper inches on the fixtures' US landscape
//! page (11 by 8.5 in).

use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_doc::{Owner, Resolver, TextPart};
use diacraft_engine::draw::links::address_in;
use diacraft_engine::draw::shown_parts_with;
use diacraft_engine::{ClipboardOffer, Session, find_command, native_fragment, param_keys};
use serde_json::{Value, json};

use crate::edit::{doc, num, paste_step};
use crate::{blank_session, run, snapshot};

/// A folder of its own under the temporary folder, removed when it goes.
struct Dir(std::path::PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!("diacraft-engine-hyperlink-{}-{}", std::process::id(), n));
            match std::fs::create_dir(&dir) {
                Ok(()) => break Dir(dir),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("a scratch folder: {e}"),
            }
        }
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn ids(answer: &Value) -> Vec<u32> {
    answer["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

fn words(s: &Session, id: u32) -> String {
    let d = doc(s);
    let res = Resolver::new(d);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    shown_parts_with(&res, &at).iter().filter_map(|p| if let TextPart::Chars(t) = p { Some(t.to_string()) } else { None }).collect()
}

fn links(s: &mut Session, id: u32) -> Vec<Value> {
    run(s, "hyperlink.list", json!({"id": id}))["links"].as_array().unwrap().clone()
}

fn drop_rectangles(s: &mut Session) {
    for x in [2.0, 5.0] {
        run(s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 6.0}));
    }
}

/// The clipboard's text `  https://example.org/a  ` gives one new text shape showing the address, with one Hyperlink row whose address and
/// description are that text trimmed, in one undo step; a rectangle that was there is unchanged.
#[test]
fn an_address_makes_one_text_shape_with_one_link_in_one_undo_step() {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 6.0}));
    let before = snapshot(&s);
    let rectangle = doc(&s).page(1).unwrap().shapes.get(0).unwrap().clone();
    let address = address_in("  https://example.org/a  ").expect("an address");
    assert_eq!(address, "https://example.org/a", "the spaces at its ends are trimmed");
    let made = ids(&run(&mut s, "edit.paste_hyperlink", json!({"address": address})));
    assert_eq!(made.len(), 1, "one new shape");
    let id = made[0];
    assert_ne!(id, rectangle.id);
    assert_eq!(words(&s, id), "https://example.org/a");
    let listed = links(&mut s, id);
    assert_eq!(listed.len(), 1, "one Hyperlink row: {listed:?}");
    assert_eq!(listed[0]["address"], json!("https://example.org/a"));
    assert_eq!(listed[0]["description"], json!("https://example.org/a"), "the description is the address");
    assert_eq!(listed[0]["sub_address"], json!(""), "no sub-address");
    let page = doc(&s).page(1).unwrap();
    assert_eq!(page.shapes.len(), 2);
    assert_eq!(page.shapes.get(0).unwrap(), &rectangle, "the rectangle is unchanged: no link is added to it");
    assert!(links(&mut s, rectangle.id).is_empty());
    let history = s.history().unwrap();
    assert_eq!(history.undo_len(), before.undo_steps + 1, "one undo step");
    assert_eq!(history.next_undo_label(), Some("Paste as Hyperlink"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document(), before.document.as_ref(), "one undo takes it all back");
}

/// Text that is not one web, FTP, mail or file address gives none; an address is taken with the blanks at its ends trimmed.
#[test]
fn only_one_address_is_an_address() {
    for (text, want) in [
        ("  https://example.org/a  ", Some("https://example.org/a")),
        ("http://example.org", Some("http://example.org")),
        ("HTTPS://EXAMPLE.ORG/A?b=c#d", Some("HTTPS://EXAMPLE.ORG/A?b=c#d")),
        ("ftp://files.example.org/x.zip", Some("ftp://files.example.org/x.zip")),
        ("mailto:someone@example.org", Some("mailto:someone@example.org")),
        ("file:///home/a/plan.diacraft", Some("file:///home/a/plan.diacraft")),
        ("\nhttps://example.org/line\n", Some("https://example.org/line")),
        ("two words", None),
        ("https://example.org/a b", None),
        ("https://example.org/a\nhttps://example.org/b", None),
        ("https://", None),
        ("https:///path", None),
        ("http:example.org", None),
        ("mailto:", None),
        ("file:", None),
        ("file:///", None),
        ("javascript:alert(1)", None),
        ("ms-msdt:/id", None),
        ("/home/a/plan.diacraft", None),
        (r"C:\plan.diacraft", None),
        ("example.org", None),
        ("https://exa\u{200b}mple.org", None),
        ("https://example.org/\u{7}", None),
        ("", None),
        ("   ", None),
    ] {
        assert_eq!(address_in(text), want, "{text:?}");
    }
    let long = format!("https://example.org/{}", "a".repeat(4_096));
    assert_eq!(address_in(&long), None, "past 4,096 characters");
}

/// The link goes where it is asked; with no place, to the middle of the page, 3% of the page's width further right and down for each link to the same address.
#[test]
fn a_link_goes_where_asked_or_to_the_middle_a_step_further_each_time() {
    let mut s = blank_session();
    let pin = |s: &Session, id: u32| (num(doc(s), id, "PinX"), num(doc(s), id, "PinY"));
    let at = ids(&run(&mut s, "edit.paste_hyperlink", json!({"address": "https://example.org/a", "x": 3.0, "y": 2.0})))[0];
    assert_eq!(pin(&s, at), (3.0, 2.0));
    let first = ids(&run(&mut s, "edit.paste_hyperlink", json!({"address": "https://example.org/b"})))[0];
    assert_eq!(pin(&s, first), (5.5, 4.25), "the middle of the page");
    let second = ids(&run(&mut s, "edit.paste_hyperlink", json!({"address": "https://example.org/b"})))[0];
    let step = paste_step(doc(&s), 1);
    let at_step = pin(&s, second);
    assert!((at_step.0 - (5.5 + step)).abs() < 1e-9 && (at_step.1 - (4.25 - step)).abs() < 1e-9, "a step right and down: {at_step:?}");
    let other = ids(&run(&mut s, "edit.paste_hyperlink", json!({"address": "mailto:a@example.org", "description": "Write to us"})))[0];
    assert_eq!(pin(&s, other), (5.5, 4.25), "another address starts again");
    assert_eq!(words(&s, other), "Write to us", "the shape shows the description");
    assert_eq!(links(&mut s, other)[0]["address"], json!("mailto:a@example.org"));
}

/// The command's params doc names the keys it takes.
#[test]
fn the_params_doc_names_the_keys() {
    let keys = param_keys(find_command("edit.paste_hyperlink").unwrap().params).unwrap();
    assert_eq!(keys, ["address", "description", "page", "x", "y"]);
}

/// A link the engine refuses changes nothing and says why.
#[test]
fn a_link_that_is_refused_changes_nothing() {
    let mut s = blank_session();
    let before = snapshot(&s);
    for params in [
        json!({}),
        json!({"address": ""}),
        json!({"address": "   "}),
        json!({"address": "https://example.org/\u{7}"}),
        json!({"address": "https://example.org/", "description": "two\u{0}parts"}),
        json!({"address": "https://example.org/", "x": 1.0}),
        json!({"address": "https://example.org/", "page": 9}),
        json!({"address": 5}),
    ] {
        let refused = s.execute("edit.paste_hyperlink", &params).expect_err("refused").to_string();
        assert!(!refused.is_empty(), "{params}");
        assert_eq!(snapshot(&s).document, before.document, "{params}: nothing changes");
        assert_eq!(s.history().unwrap().undo_len(), before.undo_steps, "{params}: no undo step");
    }
}

/// A copy of two rectangles from a drawing never saved names no file; once the drawing is saved, a copy and a cut name its
/// absolute path, and a paste in another drawing keeps it.
#[test]
fn a_copy_names_the_file_of_a_saved_drawing_and_none_for_one_never_saved() {
    let dir = Dir::new();
    let mut s = blank_session();
    drop_rectangles(&mut s);
    run(&mut s, "edit.copy", json!({"ids": [1, 2]}));
    let unsaved = s.clipboard_fragment().unwrap().unwrap().fragment;
    assert_eq!(native_fragment::source_of(&unsaved).unwrap(), None, "a drawing never saved names no file");
    let path = dir.path("plan.diacraft");
    run(&mut s, "file.save_as", json!({"path": path}));
    run(&mut s, "edit.copy", json!({"ids": [1, 2]}));
    let saved = s.clipboard_fragment().unwrap().unwrap().fragment;
    assert_eq!(native_fragment::source_of(&saved).unwrap().as_deref(), Some(path.as_str()), "the fragment names the file");
    assert_eq!(s.clipboard().unwrap().source(), Some(path.as_str()));
    run(&mut s, "edit.cut", json!({"ids": [2]}));
    let cut = s.clipboard_fragment().unwrap().unwrap().fragment;
    assert_eq!(native_fragment::source_of(&cut).unwrap().as_deref(), Some(path.as_str()), "a cut too");
    // Another drawing that takes the copy keeps what it names, and still pastes the shapes.
    let mut other = blank_session();
    other.receive_clipboard(ClipboardOffer::Shapes(&saved)).unwrap();
    assert_eq!(other.clipboard().unwrap().source(), Some(path.as_str()));
    assert_eq!(ids(&run(&mut other, "edit.paste", json!({}))).len(), 2);
}

/// CRC-32 (IEEE 802.3), the checksum the fragment's header holds.
pub(crate) fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0_u32;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

/// The meta block and the package of the fragment `bytes`, and a fragment of `version` made of them.
fn split(bytes: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let meta = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    (bytes[24..24 + meta].to_vec(), bytes[24 + meta..].to_vec())
}

fn build(version: u16, meta: &[u8], package: &[u8]) -> Vec<u8> {
    let mut body = meta.to_vec();
    body.extend_from_slice(package);
    let mut out = native_fragment::MAGIC.to_vec();
    out.extend_from_slice(&version.to_le_bytes());
    out.extend_from_slice(&0_u16.to_le_bytes());
    out.extend_from_slice(&u32::try_from(meta.len()).unwrap().to_le_bytes());
    out.extend_from_slice(&u32::try_from(package.len()).unwrap().to_le_bytes());
    out.extend_from_slice(&crc32(&body).to_le_bytes());
    out.extend_from_slice(&body);
    out
}

/// A version-2 fragment of two rectangles with a path length of 0 pastes both. A version-1 one (which only builds of 0.2.6 before its release wrote),
/// a version-3 one (refused in words that a newer DiaCraft copied it) and one whose path length passes its meta block are refused, and none changes anything.
#[test]
fn an_older_a_newer_or_a_hostile_fragment_changes_nothing() {
    let mut source = blank_session();
    drop_rectangles(&mut source);
    run(&mut source, "edit.copy", json!({"ids": [1, 2]}));
    let two = source.clipboard_fragment().unwrap().unwrap().fragment;
    let (meta, package) = split(&two);
    assert_eq!(&meta[meta.len() - 4..], &[0, 0, 0, 0], "a drawing never saved: a path length of 0");
    let mut s = blank_session();
    s.receive_clipboard(ClipboardOffer::Shapes(&two)).unwrap_or_else(|e| panic!("version 2 with no path: {e}"));
    assert_eq!(s.clipboard().unwrap().source(), None);
    assert_eq!(ids(&run(&mut s, "edit.paste", json!({}))).len(), 2, "both rectangles");
    let one = build(1, &meta[..meta.len() - 4], &package);
    let three = build(3, &meta, &package);
    let mut past = meta[..meta.len() - 4].to_vec();
    past.extend_from_slice(&1_000_u32.to_le_bytes());
    past.extend_from_slice(b"/home/a/plan.diacraft");
    let hostile = build(2, &past, &package);
    for (what, bytes, says) in [("version 1", &one, "version"), ("version 3", &three, "newer DiaCraft"), ("a path past its block", &hostile, "path")]
    {
        let mut s = blank_session();
        let before = snapshot(&s);
        let refused = s.receive_clipboard(ClipboardOffer::Shapes(bytes)).expect_err(what).to_string();
        assert!(refused.contains(says), "{what}: {refused}");
        assert_eq!(snapshot(&s), before, "{what}: nothing changes");
        assert!(s.clipboard().is_none(), "{what}: the session's copy is as it was");
    }
}
