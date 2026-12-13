//! The namespace that builds made before the first public release wrote, `urn:io.github.one_bit.diacraft:extension`, is **another program's** to the whole-model codec
//! (the owner's ruling of 2026-12-05: no compatibility with older DiaCraft before 1.0.0). The content stamp still spells DiaCraft's namespace that way (the format's 3.17), so that
//! no stored stamp moves. Every input is written by hand; the XML goes through the real reader at the native limits.
use diacraft_container::Limits;
use diacraft_container::xml::{El, parse_with};
use diacraft_doc::Document;
use diacraft_sheetxml::model::{Budget, MemBlobs, URN, content_stamp, decode_page, encode_page};

use super::model_util::*;

/// The namespace those builds wrote.
const OLD: &str = "urn:io.github.one_bit.diacraft:extension";

fn parsed(xml: &str) -> El {
    parse_with(xml.as_bytes(), &native_limits()).unwrap()
}

const SHAPE: &str = "<diacraft:shape id=\"1\"><diacraft:sheet><diacraft:Cell N=\"PinX\" V=\"1\"/></diacraft:sheet></diacraft:shape>";

#[test]
fn a_page_in_the_namespace_of_the_builds_before_the_first_release_is_no_page() {
    let xml = format!("<diacraft:page xmlns:diacraft=\"{OLD}\">{SHAPE}</diacraft:page>");
    let page = decode_page(&parsed(&xml), &MemBlobs::new(), &mut Budget::for_open(&Limits::default()), &mut Vec::new());
    assert!(page.is_err(), "the root is not in DiaCraft's namespace");
}

#[test]
fn an_element_of_that_namespace_inside_a_page_is_kept_as_another_programs() {
    let xml = format!("<diacraft:page xmlns:diacraft=\"{URN}\">{SHAPE}<k:later xmlns:k=\"{OLD}\" v=\"1\"/></diacraft:page>");
    let mut notes = Vec::new();
    let page = decode_page(&parsed(&xml), &MemBlobs::new(), &mut Budget::for_open(&Limits::default()), &mut notes).unwrap();
    let out = String::from_utf8(bytes_of_el(&encode_page(&page, &mut MemBlobs::new()).unwrap())).unwrap();
    assert!(out.contains(&format!("xmlns:k=\"{OLD}\"")), "the declaration is written back as the file had it: {out}");
}

/// The stamp is fed DiaCraft's namespace as version 1.0 wrote it (5.5 of the format: a later version keeps every stamp already stored). The figure is the blank drawing's from before
/// the namespace moved: the blank drawing as it was before a change put a cell in the root of a new one, with the page's scale cells in decimal inches as before
/// `model_vectors` pins those stamps too.
#[test]
fn the_content_stamp_of_a_blank_drawing_is_still_the_one_stored_since_the_first_version() {
    let decimal = diacraft_testkit::fixtures::with_decimal_inch_scale(Document::new_blank());
    let doc = diacraft_testkit::fixtures::without_root_factor(decimal);
    let stamp = content_stamp(&doc, &mut Budget::for_open(&Limits::default())).unwrap();
    assert_eq!(stamp.text(), "00ebc460d282d097");
}
