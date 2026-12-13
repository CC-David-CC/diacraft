//! `stencil.copy`: the master menu's Copy. Copy puts on the
//! session's clipboard what a drop of each master would make, so that a Paste places it (DiaCraft's own, provisional). The drawing
//! is not changed.

use diacraft_doc::{Document, Owner};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::edit::{drop_shape, num};
use crate::stencil_open::{master_named, masters_named, refusal, with_stencil};
use crate::{Snapshot, blank_session, check_session, run, session_with_history, snapshot};

/// What a copy must leave alone: everything but the journal, which records the call.
fn drawing(s: &Session) -> Snapshot {
    Snapshot { journal: Vec::new(), ..snapshot(s) }
}

fn copy(s: &mut Session, masters: Value) -> Value {
    run(s, "stencil.copy", json!({ "masters": masters, "page": 1 }))
}

fn paste(s: &mut Session) -> Vec<u32> {
    let answer = run(s, "edit.paste", json!({ "page": 1 }));
    assert_eq!(check_session(s), Ok(()));
    answer["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

fn shapes(doc: &Document) -> usize {
    doc.page(1).unwrap().shapes.len()
}

fn master_of(doc: &Document, id: u32) -> Option<String> {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let shape = doc.shape(&at).unwrap();
    shape.master.and_then(|m| doc.master(m)).and_then(|m| m.name.as_deref().map(str::to_owned))
}

#[test]
fn a_copy_leaves_the_drawing_alone_and_a_paste_places_what_a_drop_makes() {
    let mut s = session_with_history();
    let before = drawing(&s);
    let answer = copy(&mut s, json!([{ "master": "rectangle" }]));
    assert_eq!(answer["copied"], 1, "{answer}");
    assert_eq!(answer["page"], 1);
    assert_eq!(drawing(&s), before, "no shape, no master, no undo step, no new revision");
    assert_eq!(check_session(&s), Ok(()));

    let pasted = paste(&mut s);
    assert_eq!(pasted.len(), 1);
    let doc = s.document().unwrap();
    assert_eq!(master_of(doc, pasted[0]).as_deref(), Some("Rectangle"), "an instance of the master, as a drop makes");
    // The size is the size a drop of the master has on this page.
    let mut direct = blank_session();
    let dropped = drop_shape(&mut direct, "rectangle", 4.0, 4.0);
    let d = direct.document().unwrap();
    for cell in ["Width", "Height"] {
        assert!((num(doc, pasted[0], cell) - num(d, dropped, cell)).abs() < 1.0e-9, "{cell}");
    }
}

#[test]
fn a_second_paste_of_the_same_copy_is_a_step_on() {
    let mut s = blank_session();
    copy(&mut s, json!([{ "master": "rectangle" }]));
    let (first, second) = (paste(&mut s)[0], paste(&mut s)[0]);
    let doc = s.document().unwrap();
    assert_eq!(shapes(doc), 2);
    assert_ne!(first, second);
    assert!(num(doc, second, "PinX") > num(doc, first, "PinX") && num(doc, second, "PinY") < num(doc, first, "PinY"));
}

#[test]
fn several_masters_are_copied_a_step_apart_in_the_order_given() {
    let mut s = blank_session();
    let answer = copy(&mut s, json!([{ "master": "rectangle" }, { "master": "ellipse" }]));
    assert_eq!(answer["copied"], 2);
    let ids = paste(&mut s);
    assert_eq!(ids.len(), 2);
    let doc = s.document().unwrap();
    assert_eq!(master_of(doc, ids[0]).as_deref(), Some("Rectangle"));
    assert_eq!(master_of(doc, ids[1]).as_deref(), Some("Ellipse"));
    assert!(num(doc, ids[1], "PinX") > num(doc, ids[0], "PinX") && num(doc, ids[1], "PinY") < num(doc, ids[0], "PinY"), "right and down");
}

#[test]
fn a_stencil_files_master_is_pasted_with_what_it_needs() {
    let (mut s, _dir) = with_stencil();
    assert!(master_named(s.document().unwrap(), "Process").is_none());
    copy(&mut s, json!([{ "stencil": "file-1", "master": "1" }]));
    assert!(master_named(s.document().unwrap(), "Process").is_none(), "the copy brought nothing into the drawing");

    let ids = paste(&mut s);
    assert_eq!(ids.len(), 1);
    let doc = s.document().unwrap();
    assert_eq!(masters_named(doc, "Process"), 1, "the paste brought the master in once");
    assert_eq!(master_of(doc, ids[0]).as_deref(), Some("Process"));
    assert!(doc.colors.iter().any(|c| c.rgb.to_string().to_ascii_uppercase().ends_with("3366CC")), "with the colour it uses: {:?}", doc.colors);
    assert!(doc.fonts.iter().any(|f| &*f.name_u == "Segoe Script"), "with the face it uses: {:?}", doc.fonts);
}

#[test]
fn a_copy_from_a_built_in_stencil_by_name_takes_that_stencils_master() {
    let mut s = blank_session();
    copy(&mut s, json!([{ "stencil": "flowchart", "master": "Decision" }]));
    let ids = paste(&mut s);
    assert_eq!(master_of(s.document().unwrap(), ids[0]).as_deref(), Some("Decision"));
}

#[test]
fn a_bundled_stencils_master_is_copied_from_the_open_stencil() {
    const BUNDLED: &str = "residential-electrical-clipart";
    let mut s = blank_session();
    run(&mut s, "stencil.open", json!({ "id": BUNDLED }));
    let listed = run(&mut s, "stencil.list", json!({}));
    let entry = listed["stencils"].as_array().unwrap().iter().find(|e| e["id"] == BUNDLED).expect("the stencil is listed");
    let master = entry["masters"][0]["id"].clone();
    copy(&mut s, json!([{ "stencil": BUNDLED, "master": master }]));
    assert_eq!(paste(&mut s).len(), 1);
}

#[test]
fn a_refused_copy_changes_nothing_and_keeps_the_copy_before_it() {
    let mut s = blank_session();
    copy(&mut s, json!([{ "master": "rectangle" }]));
    for (params, words) in [
        (json!({ "masters": [] }), "at least one"),
        (json!({}), "masters"),
        (json!({ "masters": [{ "master": "no-such-master" }] }), "no-such-master"),
        (json!({ "masters": [{ "master": "rectangle" }, { "master": "no-such-master" }] }), "no-such-master"),
        (json!({ "masters": [{ "stencil": "file-9", "master": "1" }] }), "file-9"),
        (json!({ "masters": [{ "stencil": "basic" }] }), "master"),
        (json!({ "masters": (0..257).map(|_| json!({ "master": "rectangle" })).collect::<Vec<_>>() }), "256"),
        (json!({ "masters": [{ "master": "rectangle" }], "page": 99 }), "99"),
    ] {
        let said = refusal(&mut s, "stencil.copy", params.clone());
        assert!(said.contains(words), "{params}: {said}");
    }
    let ids = paste(&mut s);
    assert_eq!(ids.len(), 1, "the earlier copy is still the clipboard");
}

#[test]
fn a_master_that_places_no_shape_of_its_own_is_refused_in_words() {
    let mut s = blank_session();
    // A report master runs a report where it is dropped and places a table only when something matches: on the empty page of a copy, nothing.
    let said = refusal(&mut s, "stencil.copy", json!({ "masters": [{ "master": "Door schedule" }] }));
    assert!(said.contains("Door schedule") && said.contains("no shape"), "{said}");
}

#[test]
fn a_copy_without_a_drawing_is_refused() {
    let mut s = Session::isolated();
    assert!(s.execute("stencil.copy", &json!({ "masters": [{ "master": "rectangle" }] })).is_err());
}

#[test]
fn the_copy_is_a_copy_like_any_other_for_the_system_clipboard() {
    let mut s = blank_session();
    let serial = s.copy_serial();
    copy(&mut s, json!([{ "master": "rectangle" }]));
    assert_ne!(s.copy_serial(), serial, "a window sees there is a new copy to give the system clipboard");
    let held = s.clipboard_fragment().unwrap().expect("the session holds the copy");
    assert!(held.not_carried.is_none(), "{:?}", held.not_carried);
    // Another session reads the bytes and pastes the shape.
    let mut other = blank_session();
    other.receive_clipboard(diacraft_engine::ClipboardOffer::Shapes(&held.fragment)).unwrap();
    assert_eq!(paste(&mut other).len(), 1);
}

#[test]
fn an_existing_shape_in_the_middle_of_the_page_is_not_touched_by_a_copy() {
    let mut s = blank_session();
    let other = drop_shape(&mut s, "ellipse", 5.5, 4.25);
    let before = drawing(&s);
    copy(&mut s, json!([{ "master": "rectangle" }]));
    assert_eq!(drawing(&s), before);
    assert!(s.document().unwrap().find_shape(Owner::Page(1), other).is_some());
}
