//! The shape data sets of a drawing ride in an `.odg`, in an item of DiaCraft's document file, since OpenDocument has no place for them
//! Every element and attribute of comes back, so a VSDX file saved as an `.odg` and back writes the part it had.

use std::sync::Arc;

use diacraft_doc::{Document, RawAttrs, SetField, ShapeDataSet, ShapeDataSets};
use diacraft_odg::{Limits, OriginalPackage, ReadReport, WriteOptions, Written, read, write_with};

use crate::carry::written;
use crate::model_write::blank;

fn field(row: &str, kind: &str, lang: &str) -> SetField {
    SetField::new(row, |cell| match cell {
        "Label" => row.to_owned(),
        "Type" => kind.to_owned(),
        "Invisible" | "Ask" => "0".to_owned(),
        "LangID" => lang.to_owned(),
        _ => String::new(),
    })
}

/// The sets, with an attribute the model has no field for on the set, a field's cell and the log.
fn sets() -> ShapeDataSets {
    let mut owner = field("Owner", "", "");
    owner.cells[0].kept.raw = RawAttrs::from_pairs([("extra", "1")]);
    let mut sets = ShapeDataSets::default();
    sets.add(ShapeDataSet { name: Arc::from("Asset"), fields: vec![owner, field("Cost", "2", "1033")], ..ShapeDataSet::default() }).unwrap();
    sets.kept.raw = RawAttrs::from_pairs([("foreign", "x")]);
    sets
}

fn with_sets() -> Document {
    let mut doc = blank(1);
    doc.shape_data_sets = Arc::new(sets());
    doc
}

fn open(bytes: &[u8]) -> (Document, ReadReport) {
    read(bytes, &Limits::default()).unwrap_or_else(|e| panic!("the file did not open: {e}"))
}

fn splice(doc: &Document, bytes: &[u8], report: &ReadReport) -> Written {
    write_with(doc, Some(&OriginalPackage { bytes, index: &report.index }), &WriteOptions::default())
        .unwrap_or_else(|e| panic!("the writer refused: {e} ({})", e.class()))
}

#[test]
fn a_new_drawing_saved_as_an_odg_keeps_its_sets() {
    let doc = with_sets();
    let (back, report) = open(&written(&doc));
    assert_eq!(back.shape_data_sets, doc.shape_data_sets);
    assert_eq!(report.carry.left_out, 0, "{:?}", report.warnings);
}

#[test]
fn the_save_says_that_it_carries_data_of_the_drawing() {
    let saved = write_with(&with_sets(), None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    let said = saved.notes.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n");
    assert!(said.contains("document data"), "{said}");
}

#[test]
fn a_drawing_with_no_set_carries_nothing_for_it() {
    let (back, _) = open(&written(&blank(1)));
    assert!(back.shape_data_sets.is_empty());
}

#[test]
fn a_set_added_to_an_odg_is_saved_into_it_and_a_save_with_no_change_keeps_the_sets() {
    let first = written(&with_sets());
    let (base, report) = open(&first);
    // Unchanged.
    let same = splice(&base, &first, &report);
    assert_eq!(open(&same.bytes).0.shape_data_sets, base.shape_data_sets);
    // Changed: a second set.
    let mut doc = base.clone();
    Arc::make_mut(&mut doc.shape_data_sets)
        .add(ShapeDataSet { name: Arc::from("Pump"), fields: vec![field("Flow", "2", "1033")], ..ShapeDataSet::default() })
        .unwrap();
    let saved = splice(&doc, &first, &report);
    assert_eq!(open(&saved.bytes).0.shape_data_sets, doc.shape_data_sets);
}

#[test]
fn the_last_set_deleted_leaves_the_empty_list_in_the_file() {
    let first = written(&with_sets());
    let (base, report) = open(&first);
    let mut doc = base.clone();
    Arc::make_mut(&mut doc.shape_data_sets).sets.clear();
    let saved = splice(&doc, &first, &report);
    let (back, _) = open(&saved.bytes);
    assert!(back.shape_data_sets.sets.is_empty() && !back.shape_data_sets.is_empty());
    assert_eq!(back.shape_data_sets, doc.shape_data_sets);
}

#[test]
fn sets_taken_out_of_the_drawing_are_taken_out_of_the_file() {
    let first = written(&with_sets());
    let (base, report) = open(&first);
    let mut doc = base.clone();
    doc.shape_data_sets = Arc::new(ShapeDataSets::default());
    let saved = splice(&doc, &first, &report);
    assert!(open(&saved.bytes).0.shape_data_sets.is_empty());
}
