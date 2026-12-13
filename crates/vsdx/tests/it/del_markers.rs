//! A deleted-member marker is not a shape: a `Shape` with `Del="1"` inside an instance says that a member of the master is
//! deleted on that instance. It is left out of every count of shapes, every lookup by ID and every check of IDs, and it is written back unchanged, at its place.
//!
//! The vector is the spec's, built in code: a master 2 whose group shape 5 holds members 6, 7 and 8, and a page holding an instance 10 of it whose `Shapes` hold member
//! 11 (`MasterShape` 6) and two markers for members 7 and 8.

use diacraft_doc::{CellAddr, Member, Owner, Resolver, ShapeRef, Value};
use diacraft_opc::{Limits as OpcLimits, Package};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};
use diacraft_vsdx::{OriginalBytes, write_with};

use crate::model_writer::{model_write, options, visit};
use crate::read_ok;

pub(crate) const MARKER_ID: u32 = u32::MAX;
pub(crate) const MARKER_7: &str = r#"<Shape ID="4294967295" MasterShape="7" Del="1"/>"#;
pub(crate) const MARKER_8: &str = r#"<Shape ID="4294967295" MasterShape="8" Del="1"/>"#;

fn member(id: u32, text: &str) -> String {
    format!(
        r#"<Shape ID="{id}" Type="Shape"><Cell N="PinX" V="0.5"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Text>{text}</Text></Shape>"#
    )
}

/// The spec's package.
pub(crate) fn v31() -> Vec<u8> {
    let master = format!(
        r#"<Shape ID="5" Type="Group"><Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="2"/><Cell N="Height" V="2"/><Shapes>{}{}{}</Shapes></Shape>"#,
        member(6, "Six"),
        member(7, "Seven"),
        member(8, "Eight")
    );
    let page = format!(
        r#"<Shape ID="10" Type="Group" Master="2"><Cell N="PinX" V="3"/><Cell N="PinY" V="3"/><Shapes><Shape ID="11" MasterShape="6"><Cell N="PinX" V="0.5"/></Shape>{MARKER_7}{MARKER_8}</Shapes></Shape>"#
    );
    VsdxBuilder::new().master(MasterSpec::new(2, "M").shapes(&master)).page(PageSpec::new(1, "P").shapes(&page)).build()
}

/// The first page part of a package, as text.
pub(crate) fn page_xml(bytes: &[u8]) -> String {
    let package = Package::read(bytes, &OpcLimits::default()).unwrap();
    let part = package.parts().find(|name| name.ends_with("/page1.xml")).unwrap().to_owned();
    String::from_utf8(package.part(&part).unwrap().to_vec()).unwrap()
}

/// Both markers are in the page part, after member 11 and in their order, and as they were: nothing was added to them.
fn assert_markers_kept(bytes: &[u8], how: &str) {
    let xml = page_xml(bytes);
    let member_at = xml.find(r#"ID="11""#).unwrap_or_else(|| panic!("{how}: no member 11 in {xml}"));
    let seven = xml.find(MARKER_7).unwrap_or_else(|| panic!("{how}: the marker of member 7 is not written back unchanged: {xml}"));
    let eight = xml.find(MARKER_8).unwrap_or_else(|| panic!("{how}: the marker of member 8 is not written back unchanged: {xml}"));
    assert!(member_at < seven && seven < eight, "{how}: the markers are not at their places: {xml}");
    assert_eq!(xml.matches(r#"Del="1""#).count(), 2, "{how}: {xml}");
}

#[test]
fn v31_a_marker_raises_no_warning_and_is_not_counted_as_a_shape() {
    let (doc, report) = read_ok(&v31());
    assert_eq!(report.warning_count("duplicate_shape_id"), 0, "two markers share an ID, and it is no warning");
    assert_eq!(report.warning_count("duplicate_shape_id_deleted"), 0);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    assert_eq!(report.stats.shapes_per_page, [2], "instance 10 and member 11");
    assert_eq!(report.stats.max_shapes_in_a_page, 2);
    assert_eq!(report.stats.shapes, 6, "four shapes of the master and two of the page");
    // The model keeps both markers, for the save only.
    let instance = doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    assert_eq!(instance.children.iter().filter(|s| s.del).count(), 2);
}

#[test]
fn v31_no_lookup_by_id_finds_a_marker_and_the_deleted_members_are_not_the_instances() {
    let (doc, _) = read_ok(&v31());
    assert_eq!(doc.find_shape(Owner::Page(1), MARKER_ID), None, "a marker is no shape to find");
    assert!(doc.find_shape(Owner::Page(1), 11).is_some());
    let res = Resolver::new(&doc);
    assert_eq!(res.find_shape(Owner::Page(1), MARKER_ID), None);
    // The instance shows member 11 and nothing of members 7 and 8, not even as members it left out.
    let members = res.effective_members(&ShapeRef::top(Owner::Page(1), 0)).unwrap();
    let local = ShapeRef::top(Owner::Page(1), 0).child(0);
    assert_eq!(members, [Member::Local(local)], "{members:?}");
}

#[test]
fn v31_a_marker_inherits_nothing_from_the_member_it_deletes() {
    let (doc, _) = read_ok(&v31());
    let res = Resolver::new(&doc);
    let marker = ShapeRef::top(Owner::Page(1), 0).child(1);
    assert!(doc.shape(&marker).unwrap().del);
    assert_eq!(res.master_step(&marker), Ok(None), "a marker stands for no master shape");
    let width = res.resolve(&diacraft_doc::SheetRef::Shape(marker), &CellAddr::direct("Width"));
    assert!(width.is_none_or(|r| r.value.cell.is_none()), "a marker holds no width of member 7");
}

#[test]
fn v31_a_save_with_no_edit_writes_both_markers_back_at_their_places() {
    let bytes = v31();
    let written = visit("v31", &bytes);
    assert_markers_kept(&written.bytes, "model write");
    let (doc, _) = read_ok(&bytes);
    let splice = write_with(&doc, Some(&OriginalBytes { bytes: &bytes, baseline: Some(&doc) }), &options(true)).unwrap();
    assert_markers_kept(&splice.bytes, "splice");
}

#[test]
fn v31_a_save_after_an_edit_of_member_11_writes_both_markers_back_at_their_places() {
    let bytes = v31();
    let (base, _) = read_ok(&bytes);
    let mut doc = base.clone();
    let at = doc.find_shape(Owner::Page(1), 11).unwrap();
    let edit = |doc: &mut diacraft_doc::Document| {
        doc.write_batch(vec![(
            diacraft_doc::SheetRef::Shape(at.clone()),
            diacraft_doc::CellWrite {
                addr: CellAddr::direct("FillForegnd"),
                edit: diacraft_doc::CellEdit::Value(Value::from_text("#ff0000")),
                origin: diacraft_doc::WriteOrigin::Drawing,
            },
        )])
        .unwrap();
    };
    edit(&mut doc);
    let splice = write_with(&doc, Some(&OriginalBytes { bytes: &bytes, baseline: Some(&base) }), &options(false)).unwrap();
    assert!(page_xml(&splice.bytes).contains("#ff0000"), "the edit is saved");
    assert_markers_kept(&splice.bytes, "splice after an edit");
    let model = model_write(&doc, false);
    assert_markers_kept(&model.bytes, "model write after an edit");
    // And what was written reads back with no warning.
    let (back, report) = read_ok(&model.bytes);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    assert_eq!(back.pages.get(0).unwrap().shapes.get(0).unwrap().children.iter().filter(|s| s.del).count(), 2);
}
