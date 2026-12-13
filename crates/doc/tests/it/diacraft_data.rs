//! DiaCraft's own data: the `Data` element of the solution part named `DiaCraft`, where the
//! options no specification gives a bit for are kept. `Document::diacraft` holds the element as read; these are the ways to read and change one
//! child of it without touching the rest.

use std::sync::Arc;

use diacraft_doc::{DIACRAFT_URN, DIACRAFT_VERSION, Document, RawAttrs, RawElement, RawNode};

fn data(version: &str, children: Vec<RawNode>) -> Arc<RawElement> {
    Arc::new(RawElement { name: Arc::from("dc:Data"), attrs: RawAttrs::from_pairs([("xmlns:dc", DIACRAFT_URN), ("dc:version", version)]), children })
}

fn child(name: &str, attrs: &[(&str, &str)]) -> RawNode {
    RawNode::Element(RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children: Vec::new() })
}

fn names(doc: &Document) -> Vec<String> {
    doc.diacraft
        .as_ref()
        .map(|d| {
            d.children
                .iter()
                .filter_map(|c| match c {
                    RawNode::Element(e) => Some(e.name.to_string()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn a_document_has_no_diacraft_data_until_something_is_set() {
    let mut doc = Document::new_blank();
    assert!(doc.diacraft.is_none() && doc.diacraft_child("snap").is_none());
    // Taking out what is not there makes nothing.
    assert!(doc.set_diacraft_child("snap", None));
    assert!(doc.diacraft.is_none());
}

#[test]
fn a_child_set_makes_the_data_element_in_the_urn_with_the_version() {
    let mut doc = Document::new_blank();
    assert!(doc.set_diacraft_child("snap", Some(&[("alignment_box", "1"), ("glue", "0")])));
    let d = doc.diacraft.as_ref().unwrap();
    assert_eq!(&*d.name, "dc:Data");
    assert_eq!(d.attrs.get("xmlns:dc"), Some(DIACRAFT_URN));
    assert_eq!(d.attrs.get("dc:version"), Some(DIACRAFT_VERSION));
    let c = doc.diacraft_child("snap").unwrap();
    assert_eq!(&*c.name, "dc:snap");
    assert_eq!(c.attrs.iter().collect::<Vec<_>>(), [("alignment_box", "1"), ("glue", "0")]);
}

#[test]
fn a_child_is_replaced_where_it_is_and_the_others_are_not_touched() {
    let mut doc = Document::new_blank();
    doc.diacraft = Some(data("1", vec![child("dc:other", &[("a", "1")]), child("dc:snap", &[("old", "1")]), RawNode::Comment(Arc::from(" kept "))]));
    assert!(doc.set_diacraft_child("snap", Some(&[("new", "2")])));
    assert_eq!(names(&doc), ["dc:other", "dc:snap"]);
    assert_eq!(doc.diacraft_child("snap").unwrap().attrs.get("new"), Some("2"));
    assert_eq!(doc.diacraft_child("snap").unwrap().attrs.get("old"), None);
    let d = doc.diacraft.as_ref().unwrap();
    assert!(matches!(d.children.get(2), Some(RawNode::Comment(c)) if &**c == " kept "));
    assert_eq!(d.children.first(), Some(&child("dc:other", &[("a", "1")])));
}

#[test]
fn a_child_taken_out_leaves_the_data_and_what_else_it_holds() {
    let mut doc = Document::new_blank();
    doc.diacraft = Some(data("1", vec![child("dc:snap", &[("x", "1")]), child("dc:other", &[])]));
    assert!(doc.set_diacraft_child("snap", None));
    assert_eq!(names(&doc), ["dc:other"]);
    assert!(doc.diacraft_child("snap").is_none());
}

#[test]
fn the_prefix_of_the_data_element_is_the_one_a_new_child_takes() {
    let mut doc = Document::new_blank();
    doc.diacraft = Some(Arc::new(RawElement {
        name: Arc::from("x:Data"),
        attrs: RawAttrs::from_pairs([("xmlns:x", DIACRAFT_URN), ("x:version", "1")]),
        children: Vec::new(),
    }));
    assert!(doc.set_diacraft_child("snap", Some(&[("a", "1")])));
    assert_eq!(names(&doc), ["x:snap"]);
    // And a Data in the default namespace takes a child with no prefix.
    let mut doc = Document::new_blank();
    doc.diacraft = Some(Arc::new(RawElement {
        name: Arc::from("Data"),
        attrs: RawAttrs::from_pairs([("xmlns", DIACRAFT_URN), ("version", "1")]),
        children: Vec::new(),
    }));
    assert!(doc.set_diacraft_child("snap", Some(&[("a", "1")])));
    assert_eq!(names(&doc), ["snap"]);
    assert!(doc.diacraft_child("snap").is_some());
}

#[test]
fn data_of_another_version_is_kept_and_not_interpreted_or_changed() {
    // An unknown `dc:version` must be kept and not interpreted, and a save by an older build must not lose it.
    let mut doc = Document::new_blank();
    doc.diacraft = Some(data("2", vec![child("dc:snap", &[("alignment_box", "1")])]));
    let before = doc.diacraft.clone();
    assert!(doc.diacraft_child("snap").is_none(), "not interpreted");
    assert!(!doc.set_diacraft_child("snap", Some(&[("alignment_box", "0")])), "not changed");
    assert!(!doc.set_diacraft_child("snap", None));
    assert_eq!(doc.diacraft, before);
}

#[test]
fn a_set_that_changes_nothing_leaves_the_element_the_same_allocation() {
    let mut doc = Document::new_blank();
    doc.set_diacraft_child("snap", Some(&[("a", "1")]));
    let before = doc.diacraft.clone().unwrap();
    doc.set_diacraft_child("snap", Some(&[("a", "1")]));
    assert!(Arc::ptr_eq(&before, doc.diacraft.as_ref().unwrap()));
}

#[test]
fn data_with_only_blanks_left_in_it_is_no_data() {
    // A file may indent its children, and the blanks between them are not content.
    let mut doc = Document::new_blank();
    doc.diacraft = Some(data("1", vec![RawNode::Text(Arc::from("\n  ")), child("dc:snap", &[("a", "1")]), RawNode::Text(Arc::from("\n"))]));
    assert!(doc.set_diacraft_child("snap", None));
    assert!(doc.diacraft.is_none(), "{:?}", doc.diacraft);
    // Text that is not blank stays: the data is not empty.
    doc.diacraft = Some(data("1", vec![RawNode::Text(Arc::from("note")), child("dc:snap", &[("a", "1")])]));
    assert!(doc.set_diacraft_child("snap", None));
    assert!(doc.diacraft.is_some());
}

#[test]
fn the_last_child_taken_out_takes_the_data_element_out_and_a_set_of_nothing_leaves_it() {
    let mut doc = Document::new_blank();
    assert!(doc.set_diacraft_child("snap", Some(&[("a", "1")])));
    assert!(doc.set_diacraft_child("snap", None));
    assert!(doc.diacraft.is_none(), "data with nothing in it is none");
    // Data that was empty to begin with, and a take-out of what is not there, are not touched.
    doc.diacraft = Some(data("1", Vec::new()));
    let before = doc.diacraft.clone();
    assert!(doc.set_diacraft_child("snap", None));
    assert_eq!(doc.diacraft, before);
}

#[test]
fn the_namespace_is_the_domain_s() {
    assert_eq!(DIACRAFT_URN, "urn:app.diacraft:extension");
}
