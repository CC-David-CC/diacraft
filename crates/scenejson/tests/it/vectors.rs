//! The test vectors of that no other test states whole.
use super::support::*;
use diacraft_scenejson::{Limits, read};
use serde_json::json;

/// A scene of the full envelope, with a source, no elements, a white page and no files, is an empty page and no background page.
#[test]
fn v1_the_full_envelope_with_nothing_in_it_is_an_empty_page() {
    let given =
        json!({"type":"excalidraw","version":2,"source":"https://example.org","elements":[],"appState":{"viewBackgroundColor":"#ffffff"},"files":{}});
    let r = read(&serde_json::to_vec(&given).unwrap(), &Limits::default()).unwrap();
    assert_eq!(r.doc, diacraft_doc::Document::new_blank());
    assert!(r.report.notes.is_empty(), "{:?}", r.report.notes);
}

/// A rectangle with `isDeleted` true is not drawn, and the page is the empty one.
#[test]
fn v20_a_deleted_element_is_not_drawn() {
    let mut gone = rect("r", 0.0, 0.0, 96.0, 48.0);
    gone["isDeleted"] = true.into();
    let r = read(&encoded(&[gone, rect("kept", 0.0, 0.0, 96.0, 48.0)]), &Limits::default()).unwrap();
    let shapes = &r.doc.pages.get(0).unwrap().shapes;
    assert_eq!(shapes.len(), 1);
    let alone = read(&encoded(&[rect("kept", 0.0, 0.0, 96.0, 48.0)]), &Limits::default()).unwrap();
    assert_eq!(number(&r.doc, 2, "PinX"), number(&alone.doc, 1, "PinX"), "the deleted element does not move the page fit");
    assert_eq!(page_number(&r.doc, "PageWidth"), page_number(&alone.doc, "PageWidth"));
}
