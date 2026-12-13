//! The summary fields and the custom properties of a drawing in its property parts: which element a field
//! reads when a part holds more than one of its name, the parts a save makes when the file has none, and a part it may not replace.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{CustomProp, Document, Format, RawAttrs};
use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{OD, PK, PageSpec, Pkg, VsdxBuilder, cell, shape};
use diacraft_vsdx::{OriginalBytes, WriteOptions, Written, write_with};

use crate::read_ok;

const CT_CUSTOM: &str = "application/vnd.openxmlformats-officedocument.custom-properties+xml";
const NS_CORE: &str = "http://schemas.openxmlformats.org/package/2006/metadata/core-properties";
const NS_DC: &str = "http://purl.org/dc/elements/1.1/";
const NS_APP: &str = "http://schemas.openxmlformats.org/officeDocument/2006/extended-properties";

fn options() -> WriteOptions {
    WriteOptions { now: Some(1_700_000_000), ..WriteOptions::default() }
}

fn parts(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let pkg = Package::read(bytes, &Limits::default()).unwrap();
    pkg.parts().map(|p| (p.to_owned(), pkg.part(p).unwrap().to_vec())).collect()
}

fn drawing() -> VsdxBuilder {
    VsdxBuilder::new().page(PageSpec::new(1, "A").shapes(&shape(1, &cell("PinX", "1"))))
}

fn core(fields: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><cp:coreProperties xmlns:cp="{NS_CORE}" xmlns:dc="{NS_DC}">{fields}</cp:coreProperties>"#
    )
}

/// `doc` saved into `original`, which it was read from as `baseline`.
fn save(doc: &Document, original: &[u8], baseline: &Document, options: &WriteOptions) -> Written {
    write_with(doc, Some(&OriginalBytes { bytes: original, baseline: Some(baseline) }), options).unwrap_or_else(|e| panic!("{e}"))
}

/// A field reads the element of its own namespace before an unqualified one of the same name, and an element of another vocabulary is no field: it is kept, and a save that
/// sets the field leaves it as it was.
#[test]
fn a_field_reads_its_own_namespace_first_and_another_vocabularys_element_is_kept() {
    let fields = r#"<keywords>legacy</keywords><cp:keywords>real</cp:keywords><x:category xmlns:x="urn:example:other">other</x:category>"#;
    let original = drawing().core(&core(fields)).build();
    let (doc, _) = read_ok(&original);
    assert_eq!(doc.props.keywords.as_deref(), Some("real"), "the core namespace's element");
    assert_eq!(doc.props.category, None, "an element of another namespace is no field");
    let baseline = doc.clone();
    let mut edited = doc.clone();
    Arc::make_mut(&mut edited.props).category = Some(Arc::from("Plans"));
    let written = save(&edited, &original, &baseline, &options());
    let (back, _) = read_ok(&written.bytes);
    assert_eq!((back.props.category.as_deref(), back.props.keywords.as_deref()), (Some("Plans"), Some("real")));
    let text = String::from_utf8(parts(&written.bytes)["/docProps/core.xml"].clone()).unwrap();
    assert!(text.contains("urn:example:other") && text.contains(">other</x:category>"), "{text}");
    assert!(text.contains("<keywords>legacy</keywords>"), "{text}");
}

/// The same for the extended properties: a `Company` in another default namespace is not the drawing's company.
#[test]
fn an_extended_field_reads_the_element_in_its_own_namespace() {
    let app = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Properties xmlns="{NS_APP}"><Company xmlns="urn:example:other">Elsewhere</Company><Company>Local Works</Company></Properties>"#
    );
    let (doc, _) = read_ok(&drawing().app(&app).build());
    assert_eq!(doc.props.company.as_deref(), Some("Local Works"));
}

/// **A field's look-up reads each declaration of the root a bounded number of times**, however many elements of the field's name in other namespaces come first: a part of
/// 20,000 declarations and 20,000 such elements is read in work of their sum, not of their product.
#[test]
fn finding_a_field_among_many_foreign_elements_reads_each_declaration_a_bounded_number_of_times() {
    const N: usize = 20_000;
    let mut declarations = String::new();
    let mut fields = String::new();
    for n in 0..N {
        declarations.push_str(&format!(r#" xmlns:p{n}="urn:example:{n}""#));
        fields.push_str(&format!("<p{n}:keywords>{n}</p{n}:keywords>"));
    }
    let part = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><cp:coreProperties xmlns:cp="{NS_CORE}" xmlns:dc="{NS_DC}"{declarations}>{fields}<cp:keywords>real</cp:keywords></cp:coreProperties>"#
    );
    let original = drawing().core(&part).build();
    diacraft_vsdx::work::reset();
    let (doc, _) = read_ok(&original);
    let read = diacraft_vsdx::work::declarations_read();
    assert_eq!(doc.props.keywords.as_deref(), Some("real"));
    assert!(read > 0, "the read counts on this thread");
    let bound = 64 * (2 * N as u64);
    assert!(read <= bound, "{read} declarations read, more than {bound}");
}

/// **A save makes the property part a changed field needs when the file has none**, under a name of its own when the package holds a part of the usual name that is no such part
/// (here the usual parts are left with no relationship): the extended properties for the manager and the company, the core properties for the title.
#[test]
fn a_save_makes_the_property_part_a_changed_field_needs_beside_a_part_of_its_usual_name() {
    let original = drawing()
        .pkg()
        .without_rels_of_type("/", &format!("{OD}extended-properties"))
        .without_rels_of_type("/", &format!("{PK}core-properties"))
        .build();
    let before = parts(&original);
    let (doc, _) = read_ok(&original);
    let baseline = doc.clone();
    let mut edited = doc.clone();
    let props = Arc::make_mut(&mut edited.props);
    props.manager = Some(Arc::from("M. Lead"));
    props.company = Some(Arc::from("Local Works"));
    edited.title = Arc::from("Road plan");
    let written = save(&edited, &original, &baseline, &options());
    let after = parts(&written.bytes);
    for name in ["/docProps/app.xml", "/docProps/core.xml"] {
        assert_eq!(after.get(name), before.get(name), "{name}, a part no relationship reaches, is kept as it was");
    }
    let (back, _) = read_ok(&written.bytes);
    assert_eq!((back.props.manager.as_deref(), back.props.company.as_deref()), (Some("M. Lead"), Some("Local Works")));
    assert_eq!(&*back.title, "Road plan");
    let properties: Vec<&String> = after.keys().filter(|name| name.starts_with("/docProps/")).collect();
    assert_eq!(properties.len(), 4, "one new part of each kind beside the two kept: {properties:?}");
}

/// A recalculation asked of a file with no custom properties part makes one, and a part that has its usual name and is no such part stays as it was.
#[test]
fn a_recalculation_makes_its_custom_part_beside_a_part_of_the_usual_name() {
    let other = b"<other/>".to_vec();
    let original = drawing().with(Pkg::new().part("/docProps/custom.xml", "application/xml", &other)).build();
    let (doc, _) = read_ok(&original);
    let baseline = doc.clone();
    let mut edited = doc.clone();
    edited.title = Arc::from("Recalculated");
    let written = save(&edited, &original, &baseline, &WriteOptions { recalc_document: true, ..options() });
    assert_eq!(parts(&written.bytes).get("/docProps/custom.xml"), Some(&other), "the part of the usual name is kept");
    let (back, _) = read_ok(&written.bytes);
    assert!(back.props.custom.iter().any(|p| &*p.name == "RecalcDocument"), "{:?}", back.props.custom);
}

/// **A custom properties part the model holds as bytes is not replaced** by a list: a save that would write one is refused in words, and the file is not touched.
#[test]
fn a_custom_part_held_as_bytes_is_not_replaced_by_a_list() {
    let custom = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/custom-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes"><!-- kept --><property fmtid="{D5CDD505-2E9C-101B-9397-08002B2CF9AE}" pid="2" name="A"><vt:lpwstr>a</vt:lpwstr></property></Properties>"#.to_string();
    let extra =
        Pkg::new().part("/docProps/custom.xml", CT_CUSTOM, &custom).rel("/", "rId9", &format!("{OD}custom-properties"), "docProps/custom.xml");
    let original = drawing().with(extra).build();
    let (doc, _) = read_ok(&original);
    assert!(doc.props.custom.is_empty(), "a part with a comment is no list: {:?}", doc.props.custom);
    let baseline = doc.clone();
    let mut edited = doc.clone();
    Arc::make_mut(&mut edited.props).custom.push(CustomProp {
        format: Format::Vsdx,
        name: Arc::from("Project"),
        value_type: Arc::from("vt:lpwstr"),
        value: Arc::from("Road"),
        raw: RawAttrs::from_pairs([("fmtid", "{D5CDD505-2E9C-101B-9397-08002B2CF9AE}"), ("pid", "3")]),
    });
    let refused = write_with(&edited, Some(&OriginalBytes { bytes: &original, baseline: Some(&baseline) }), &options()).unwrap_err();
    assert!(refused.to_string().contains("opaque custom properties"), "{refused}");
}

const NS_CUSTOM: &str = "http://schemas.openxmlformats.org/officeDocument/2006/custom-properties";
const NOW_TEXT: &str = "2023-11-14T22:13:20Z";
const SIGNATURE_ORIGIN: &str = "http://schemas.openxmlformats.org/package/2006/relationships/digital-signature/origin";

fn project() -> CustomProp {
    CustomProp {
        format: Format::Vsdx,
        name: Arc::from("Project"),
        value_type: Arc::from("vt:lpwstr"),
        value: Arc::from("Road"),
        raw: RawAttrs::from_pairs([("fmtid", "{D5CDD505-2E9C-101B-9397-08002B2CF9AE}"), ("pid", "2")]),
    }
}

fn custom_part(list: &[(&str, &str)]) -> String {
    let rows: String = list
        .iter()
        .enumerate()
        .map(|(n, (name, value))| {
            format!(
                r#"<property fmtid="{{D5CDD505-2E9C-101B-9397-08002B2CF9AE}}" pid="{}" name="{name}"><vt:lpwstr>{value}</vt:lpwstr></property>"#,
                n + 2
            )
        })
        .collect();
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Properties xmlns="{NS_CUSTOM}" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes">{rows}</Properties>"#
    )
}

/// The relationships of the package that name a custom properties part.
fn custom_relationships(bytes: &[u8]) -> Vec<String> {
    let pkg = Package::read(bytes, &Limits::default()).unwrap();
    pkg.rels("/").unwrap().items.iter().filter(|r| r.ty == format!("{OD}custom-properties")).map(|r| r.target_raw.clone()).collect()
}

/// **A save that makes the custom properties part, and asks for a recalculation, finds the part it made**: the file holds one custom part, with the property and the request for
/// the recalculation in it, and one relationship to it. (A lookup that read only the file's own relationships made a second part, a free name over, with the request alone.)
#[test]
fn a_save_that_makes_the_custom_part_finds_it_for_the_recalculation() {
    let original = drawing().build();
    let (doc, _) = read_ok(&original);
    assert!(custom_relationships(&original).is_empty(), "the file starts with none");
    let baseline = doc.clone();
    let mut edited = doc.clone();
    Arc::make_mut(&mut edited.props).custom.push(project());
    let written = save(&edited, &original, &baseline, &WriteOptions { recalc_document: true, ..options() });
    let after = parts(&written.bytes);
    let custom: Vec<&String> = after.keys().filter(|name| name.starts_with("/docProps/custom")).collect();
    assert_eq!(custom, ["/docProps/custom.xml"], "one custom part");
    assert_eq!(custom_relationships(&written.bytes), ["docProps/custom.xml"], "and one relationship to it");
    let (back, _) = read_ok(&written.bytes);
    let names: Vec<&str> = back.props.custom.iter().map(|p| &*p.name).collect();
    assert_eq!(names, ["Project", "RecalcDocument"], "the property and the request, once each");
}

/// A save that makes the part of the extended properties for a manager, and the custom part for a property, in one go: each is made once, and a recalculation asked for is in the
/// custom part that was made.
#[test]
fn a_save_that_makes_several_property_parts_makes_each_once() {
    let original = drawing().pkg().without_rels_of_type("/", &format!("{OD}extended-properties")).build();
    let (doc, _) = read_ok(&original);
    let baseline = doc.clone();
    let mut edited = doc.clone();
    let props = Arc::make_mut(&mut edited.props);
    props.manager = Some(Arc::from("M. Lead"));
    props.custom.push(project());
    let written = save(&edited, &original, &baseline, &WriteOptions { recalc_document: true, ..options() });
    let after = parts(&written.bytes);
    let in_docprops: Vec<&String> = after.keys().filter(|name| name.starts_with("/docProps/")).collect();
    assert_eq!(in_docprops.iter().filter(|name| name.contains("custom")).count(), 1, "{in_docprops:?}");
    assert_eq!(custom_relationships(&written.bytes).len(), 1);
    let (back, _) = read_ok(&written.bytes);
    assert_eq!(back.props.manager.as_deref(), Some("M. Lead"));
    assert_eq!(back.props.custom.iter().filter(|p| &*p.name == "RecalcDocument").count(), 1, "{:?}", back.props.custom);
    assert!(back.props.custom.iter().any(|p| &*p.name == "Project"));
}

/// A saved file with a stale thumbnail, a signature, and a core part with a time of modification.
fn signed_drawing(custom: Option<&str>) -> Vec<u8> {
    let core = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><dc:title>Plan</dc:title><dcterms:modified xsi:type="dcterms:W3CDTF">2002-02-03T04:05:06Z</dcterms:modified></cp:coreProperties>"#;
    let mut extra = Pkg::new()
        .part("/docProps/thumbnail.emf", "image/x-emf", [3u8, 3, 3, 3])
        .rel("/", "rId10", &format!("{PK}thumbnail"), "docProps/thumbnail.emf")
        .part("/_xmlsignatures/origin.sigs", "application/vnd.openxmlformats-package.digital-signature-origin", [4u8])
        .rel("/", "rId12", SIGNATURE_ORIGIN, "_xmlsignatures/origin.sigs");
    if let Some(custom) = custom {
        extra = extra.part("/docProps/custom.xml", CT_CUSTOM, custom).rel("/", "rId9", &format!("{OD}custom-properties"), "docProps/custom.xml");
    }
    drawing().core(core).with(extra).build()
}

/// What a save that edits a drawing does besides: the time of modification is the save's, the thumbnail (stale) goes, and a signature that no longer holds is said.
fn assert_stamped_as_an_edit(written: &Written) {
    let after = parts(&written.bytes);
    let core = String::from_utf8(after["/docProps/core.xml"].clone()).unwrap();
    assert!(core.contains(NOW_TEXT), "the time of modification is the save's: {core}");
    assert!(!after.contains_key("/docProps/thumbnail.emf"), "the thumbnail is stale after an edit");
    assert!(written.warnings.iter().any(|w| w.contains("signature no longer holds")), "{:?}", written.warnings);
}

/// **A custom property added is an edit before the save decides what an edit does**: the only change is one added property, and the save stamps the time of modification, takes the
/// stale thumbnail out and says the signature no longer holds, as it does for any edit.
#[test]
fn a_custom_property_added_alone_is_an_edit_the_save_stamps() {
    let original = signed_drawing(None);
    let (doc, _) = read_ok(&original);
    let baseline = doc.clone();
    let mut edited = doc.clone();
    Arc::make_mut(&mut edited.props).custom.push(project());
    let written = save(&edited, &original, &baseline, &options());
    assert_stamped_as_an_edit(&written);
    let (back, _) = read_ok(&written.bytes);
    assert_eq!(back.props.custom.len(), 1, "{:?}", back.props.custom);
}

/// The same for the last property taken away: the empty list is written, and the save is an edit.
#[test]
fn the_custom_list_cleared_alone_is_an_edit_the_save_stamps() {
    let original = signed_drawing(Some(&custom_part(&[("Project", "Road")])));
    let (doc, _) = read_ok(&original);
    assert_eq!(doc.props.custom.len(), 1, "the file lists one property");
    let baseline = doc.clone();
    let mut edited = doc.clone();
    Arc::make_mut(&mut edited.props).custom.clear();
    let written = save(&edited, &original, &baseline, &options());
    assert_stamped_as_an_edit(&written);
    let (back, _) = read_ok(&written.bytes);
    assert!(back.props.custom.is_empty(), "{:?}", back.props.custom);
}

/// A save with no change at all is no edit: the time of modification, the thumbnail and the signature stay as the file has them.
#[test]
fn a_save_that_changes_no_property_is_no_edit() {
    let original = signed_drawing(Some(&custom_part(&[("Project", "Road")])));
    let (doc, _) = read_ok(&original);
    let baseline = doc.clone();
    let written = save(&doc, &original, &baseline, &options());
    let after = parts(&written.bytes);
    let core = String::from_utf8(after["/docProps/core.xml"].clone()).unwrap();
    assert!(!core.contains(NOW_TEXT) && core.contains("2002-02-03T04:05:06Z"), "{core}");
    assert!(after.contains_key("/docProps/thumbnail.emf"));
    assert!(written.warnings.iter().all(|w| !w.contains("signature no longer holds")), "{:?}", written.warnings);
}
