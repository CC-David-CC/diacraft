//! The namespace that builds made before the first public release wrote, `urn:io.github.one_bit.diacraft:extension`, is **not DiaCraft's** (the owner's ruling of
//! 2026-12-05: no compatibility with older DiaCraft before 1.0.0). Data in it is another program's: it is not read, and a save that changes nothing leaves it as it was.

use diacraft_doc::SnapWords;
use diacraft_odg::{Limits, OriginalPackage, WriteOptions, read, write_with};

use crate::docfile_cost::package_with;
use crate::flat::Flat;
use crate::write_core::{drawing_of, open_bytes};

const OLD: &str = "urn:io.github.one_bit.diacraft:extension";

#[test]
fn a_document_file_in_the_namespace_of_the_builds_before_the_first_release_is_not_read() {
    let file = format!(r#"<diacraft:document xmlns:diacraft="{OLD}" version="2"><diacraft:words glue="9"/></diacraft:document>"#);
    let (doc, report) = read(&package_with(&file), &Limits::default()).unwrap();
    assert_eq!(doc.snap_words(), SnapWords::default());
    assert_eq!(report.warning_counts.keys().copied().collect::<Vec<_>>(), ["diacraft_file_unreadable"], "{:?}", report.warnings);
}

#[test]
fn a_flat_drawing_whose_extension_is_in_that_namespace_has_no_diacraft_data_and_keeps_it_as_it_was() {
    let mut flat = Flat::of(&drawing_of(2));
    flat.tail = format!("<dc:Data xmlns:dc=\"{OLD}\" dc:version=\"1\"><dc:snap n=\"1\"/></dc:Data>");
    let original = flat.bytes();
    assert!(read(&original, &Limits::default()).unwrap().0.diacraft.is_none());
    let opened = open_bytes(original.clone());
    let saved = write_with(&opened.doc, Some(&OriginalPackage { bytes: &opened.bytes, index: &opened.index }), &WriteOptions::default()).unwrap();
    assert_eq!(saved.bytes, original);
}
