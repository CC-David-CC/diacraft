//! The drawing's title and properties in `meta.xml`: edited and saved into the file, `meta.xml` is written from
//! the model with the time of the save and DiaCraft's generator; the category, the company and the manager ride in DiaCraft's document file and in three user-defined fields, and
//! the document file's are read first.

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_odg::{Limits, OriginalPackage, WriteOptions, read, write_with};

use crate::carry::{repack, written};
use crate::drawing::{Drawing, meta_with};
use crate::write_core::{open_bytes, part};

/// A new drawing with a category, a company and a manager.
fn with_summary() -> Document {
    let mut doc = Document::new_blank();
    let props = Arc::make_mut(&mut doc.props);
    props.category = Some(Arc::from("Plans"));
    props.company = Some(Arc::from("Local Works"));
    props.manager = Some(Arc::from("M. Lead"));
    doc
}

/// **DiaCraft's document file is read first**: the category, the company and the manager are written in it and as three user-defined fields of `meta.xml`, which LibreOffice shows as
/// custom properties, and when a copy in `meta.xml` says another text the document file's stands. No copy is read as a custom property.
#[test]
fn the_document_files_summary_fields_win_over_their_user_defined_copies() {
    let bytes = written(&with_summary());
    let meta = part(&bytes, "meta.xml");
    for (name, value) in [("DiaCraft.category", "Plans"), ("DiaCraft.company", "Local Works"), ("DiaCraft.manager", "M. Lead")] {
        assert!(meta.contains(&format!("meta:name=\"{name}\"")) && meta.contains(&format!(">{value}</meta:user-defined>")), "{meta}");
    }
    let changed = repack(&bytes, "meta.xml", |text| text.replace(">Local Works<", ">Elsewhere<"));
    let (doc, _) = read(&changed, &Limits::default()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(doc.props.company.as_deref(), Some("Local Works"), "DiaCraft's document file is read first");
    assert_eq!((doc.props.category.as_deref(), doc.props.manager.as_deref()), (Some("Plans"), Some("M. Lead")));
    assert!(doc.props.custom.iter().all(|c| !c.name.starts_with("DiaCraft.")), "{:?}", doc.props.custom);
}

/// With no document file, a user-defined field written as DiaCraft writes a summary field's copy is read as that field; one with an attribute more, or with no marker (as another
/// program may write it), is a custom property of its name.
#[test]
fn a_summary_copy_is_read_as_its_field_only_as_diacraft_writes_it() {
    let field =
        |attrs: &str| format!(r#"<meta:user-defined meta:name="DiaCraft.company" meta:value-type="string"{attrs}>Local Works</meta:user-defined>"#);
    for (attrs, summary) in
        [(r#" diacraft:summary-property="company""#, true), (r#" diacraft:summary-property="company" meta:extra="1""#, false), ("", false)]
    {
        let mut drawing = Drawing::a4().page("");
        drawing.meta = Some(meta_with("Other/1.0", &field(attrs)));
        let (doc, _) = drawing.read();
        let custom: Vec<&str> = doc.props.custom.iter().map(|c| &*c.name).collect();
        if summary {
            assert_eq!((doc.props.company.as_deref(), custom.len()), (Some("Local Works"), 0), "{attrs}");
        } else {
            assert_eq!((doc.props.company.as_deref(), custom), (None, vec!["DiaCraft.company"]), "{attrs}");
        }
    }
}

/// A title edited and saved into the file stamps `meta.xml` with the time of the save and DiaCraft's generator, not the times and the program the file had.
#[test]
fn a_title_edited_and_saved_into_the_file_stamps_the_time_of_the_save() {
    let mut drawing = Drawing::a4().page("");
    drawing.meta = Some(meta_with("Other/1.0", "<dc:title>Old</dc:title><dc:date>2020-01-02T03:04:05</dc:date>"));
    let open = open_bytes(drawing.bytes());
    let mut doc = open.doc.clone();
    doc.title = Arc::from("New");
    let options = WriteOptions { modified: Some(Arc::from("2031-04-05T06:07:08Z")), ..WriteOptions::default() };
    let written = write_with(&doc, Some(&OriginalPackage { bytes: &open.bytes, index: &open.index }), &options).unwrap_or_else(|e| panic!("{e}"));
    assert!(written.edited);
    let meta = part(&written.bytes, "meta.xml");
    assert!(meta.contains("<dc:title>New</dc:title>"), "{meta}");
    assert!(meta.contains("<dc:date>2031-04-05T06:07:08Z</dc:date>"), "the time of the save: {meta}");
    assert!(!meta.contains("2020-01-02T03:04:05") && !meta.contains("Other/1.0"), "neither the file's time nor its program: {meta}");
}
