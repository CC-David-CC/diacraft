//! Part 1: **a master that no `Master` attribute names and a `USE` does**. A data graphic's definition is named only that way, by
//! its `UniqueID` in braces, and a style master by its name in quotes when no page draws its style. A save keeps such a master, gives a new one its part and its relationship, and keeps the row a
//! page has to it (no row is added for a master the page never had one to).
//!
//! The written package is walked through its relationships, as a reader finds its parts, and read back. Every input is built in code.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Master, RowKey, Shape, ShapeList, Value};
use diacraft_opc::{Package, TargetMode};
use diacraft_testkit::package::{MasterSpec, PageSpec, VIS, VsdxBuilder, shape, shape_with};
use diacraft_vsdx::{OriginalBytes, WriteOptions, write_with};

use crate::model_writer::NOW;
use crate::read_ok;

/// The definition's `UniqueID`, its letters capitals, as a master holds it.
const GUID: &str = "{ABCDEF01-2345-6789-ABCD-EF0123456789}";
/// The two ways a formula names the definition, each in other letter case than the master holds.
const NAMING: [&str; 2] = ["USE({abcdef01-2345-6789-abcd-ef0123456789})", "USE(\"data GRAPHIC\")"];

fn options() -> WriteOptions {
    WriteOptions { now: Some(NOW), ..WriteOptions::default() }
}

/// The save into `original`, the file the drawing was read from (the splice writer).
fn splice(doc: &Document, original: &[u8]) -> Vec<u8> {
    let original = OriginalBytes { bytes: original, baseline: None };
    write_with(doc, Some(&original), &options()).unwrap_or_else(|e| panic!("{e}")).bytes
}

/// The save of a drawing with no file to splice into (the model writer).
fn from_model(doc: &Document) -> Vec<u8> {
    write_with(doc, None, &options()).unwrap_or_else(|e| panic!("{e}")).bytes
}

/// Master 2, the definition: hidden, of `MasterType` 2, with its `UniqueID`.
fn definition() -> MasterSpec {
    MasterSpec::new(2, "Data Graphic").attrs(&format!(" UniqueID=\"{GUID}\" Hidden=\"1\" MasterType=\"2\"")).shapes(&shape(5, ""))
}

/// A page shape whose `User` row names a master by `formula`.
fn naming_shape(id: u32, formula: &str) -> String {
    let formula = formula.replace('"', "&quot;");
    shape(id, &format!("<Section N=\"User\"><Row N=\"visDGDisplayFormat\"><Cell N=\"Value\" V=\"254\" F=\"{formula}\"/></Row></Section>"))
}

/// A page with these shapes and a `master` relationship to the part of each of the masters at these places (0 is the first master of the package).
fn page_with_rows(shapes: &str, to: &[usize]) -> PageSpec {
    to.iter().enumerate().fold(PageSpec::new(1, "P").shapes(shapes), |page, (n, place)| {
        page.rel(&format!("rId{}", n + 1), &format!("{VIS}master"), &format!("../masters/master{}.xml", place + 1))
    })
}

/// The first internal target of `source` whose type ends in `/kind`, every one of them.
fn targets(pkg: &Package, source: &str, kind: &str) -> Vec<String> {
    let ending = format!("/{kind}");
    pkg.rels(source)
        .unwrap()
        .items
        .iter()
        .filter(|r| r.ty.ends_with(&ending) && r.mode != TargetMode::External)
        .filter_map(|r| r.target.clone())
        .collect()
}

/// The parts the masters index leads to, and the parts the first page's `master` rows lead to, each found from the root of the package.
fn index_and_page_rows(bytes: &[u8]) -> (Vec<String>, Vec<String>) {
    let pkg = Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    let document = targets(&pkg, "/", "document").remove(0);
    let masters: Vec<String> = targets(&pkg, &document, "masters").iter().flat_map(|index| targets(&pkg, index, "master")).collect();
    for part in &masters {
        assert!(pkg.part(part).is_some(), "the index leads to {part}, which the package lacks");
    }
    let pages = targets(&pkg, &document, "pages").remove(0);
    let page = targets(&pkg, &pages, "page").remove(0);
    (masters, targets(&pkg, &page, "master"))
}

/// The `ID`s of the masters the first page's rows lead to, in order.
fn rows_of_page(bytes: &[u8]) -> Vec<u32> {
    let (back, _) = read_ok(bytes);
    let mut ids: Vec<u32> = index_and_page_rows(bytes)
        .1
        .iter()
        .map(|part| {
            let master = back.masters.iter().find(|m| m.part_name.as_deref() == Some(part.as_str()));
            master.unwrap_or_else(|| panic!("the page leads to {part}, which is no master's part")).id
        })
        .collect();
    ids.sort_unstable();
    ids
}

/// The formula of the `User.visDGDisplayFormat` row of shape 1 of page 1.
fn naming_formula(doc: &Document) -> Option<String> {
    let page = doc.pages.get(0)?;
    let found = page.shapes.iter().find(|s| s.id == 1)?;
    let row = found.sheet.sections.iter().find(|s| s.name.as_str() == "User")?.row(&RowKey::name("visDGDisplayFormat"))?;
    row.cells.get("Value")?.formula.text().map(str::to_owned)
}

/// An edit of page 1: shape 1 is moved, and the shapes whose `ID`s are in `gone` are taken out.
fn edit(doc: &mut Document, gone: &[u32]) {
    let mut page = (**doc.pages.get(0).unwrap()).clone();
    let shapes: Vec<Arc<Shape>> = page
        .shapes
        .iter()
        .filter(|s| !gone.contains(&s.id))
        .map(|s| {
            let mut shape = (**s).clone();
            if shape.id == 1 {
                let mut sheet = (*shape.sheet).clone();
                sheet.set_cell(&CellAddr::direct("PinX"), Cell::constant(Value::from_text("3"))).unwrap();
                shape.sheet = Arc::new(sheet);
            }
            Arc::new(shape)
        })
        .collect();
    page.shapes = ShapeList::from_vec(shapes);
    doc.pages.set(0, Arc::new(page)).unwrap();
}

/// The master is there after a save by either writer, with its `UniqueID`, its shapes and the formula that names it as they were.
#[test]
fn a_master_only_a_use_names_is_kept_by_both_writers() {
    for formula in NAMING {
        let original = VsdxBuilder::new().master(definition()).page(PageSpec::new(1, "P").shapes(&naming_shape(1, formula))).build();
        let (mut doc, _) = read_ok(&original);
        edit(&mut doc, &[]);
        for (writer, bytes) in [("splice", splice(&doc, &original)), ("model", from_model(&doc))] {
            let (back, _) = read_ok(&bytes);
            let master = back.master(2).unwrap_or_else(|| panic!("{writer}, {formula}: the master is gone"));
            assert_eq!((master.unique_id.as_deref(), master.shapes.len()), (Some(GUID), 1), "{writer}, {formula}");
            assert_eq!(naming_formula(&back).as_deref(), Some(formula), "{writer}");
            assert_eq!(index_and_page_rows(&bytes).0.len(), 1, "{writer}, {formula}: the index leads to its part");
        }
    }
}

/// A drawing read from a file, with and without a masters part of its own, is given a master that only a `USE` names: the save writes its row, its part and the relationships that lead to it.
#[test]
fn a_master_given_to_a_drawing_read_from_a_file_gets_its_part_and_its_relationship() {
    let page = || PageSpec::new(1, "P").shapes(&naming_shape(1, "USE({99999999-0000-4000-8000-000000000001})"));
    let with_none = VsdxBuilder::new().without_masters_part().page(page()).build();
    let with_one = VsdxBuilder::new().master(definition()).page(page()).build();
    for (original, before) in [(with_none, 0), (with_one, 1)] {
        let (mut doc, _) = read_ok(&original);
        let mut top = Shape::new(5);
        let mut sheet = (*top.sheet).clone();
        sheet.set_cell(&CellAddr::direct("Width"), Cell::constant(Value::from_text("1"))).unwrap();
        top.sheet = Arc::new(sheet);
        let mut added = Master {
            id: 7,
            name: Some(Arc::from("Added")),
            name_u: Some(Arc::from("Added")),
            unique_id: Some(Arc::from("{99999999-0000-4000-8000-000000000001}")),
            ..Master::default()
        };
        added.shapes.push(Arc::new(top));
        doc.add_master(added).unwrap();
        edit(&mut doc, &[]);
        for (writer, bytes) in [("splice", splice(&doc, &original)), ("model", from_model(&doc))] {
            let (back, _) = read_ok(&bytes);
            let master = back.master(7).unwrap_or_else(|| panic!("{writer}, {before} masters before: the new master is gone"));
            assert_eq!(master.shapes.len(), 1, "{writer}, {before}: with its shape");
            assert_eq!(back.masters.len(), before + 1, "{writer}, {before}");
            assert_eq!(index_and_page_rows(&bytes).0.len(), before + 1, "{writer}, {before}: the index leads to each part");
        }
    }
}

/// A page's row to a master it names only by `USE` is the file's, and an edit of the page keeps it. A row to a master nothing on the page names goes, as before.
#[test]
fn an_edit_keeps_the_pages_row_to_a_master_the_page_names_by_use() {
    for formula in NAMING {
        let original = VsdxBuilder::new()
            .master(definition())
            .master(MasterSpec::new(3, "Named by nothing").shapes(&shape(5, "")))
            .page(page_with_rows(&naming_shape(1, formula), &[0, 1]))
            .build();
        let (mut doc, _) = read_ok(&original);
        assert_eq!(rows_of_page(&original), [2, 3], "the file's rows");
        edit(&mut doc, &[]);
        assert_eq!(rows_of_page(&from_model(&doc)), [2], "model, {formula}");
        // The splice writer takes a row out only for a master whose last instance left the page.
        assert_eq!(rows_of_page(&splice(&doc, &original)), [2, 3], "splice, {formula}");
    }
}

/// The last instance of a master leaves the page, and the page still names the master by `USE`: its row stays. The row of another master whose last instance left goes.
#[test]
fn a_pages_row_stays_when_the_last_instance_goes_and_a_use_still_names_the_master() {
    for formula in NAMING {
        let shapes = format!("{}{}{}", naming_shape(1, formula), shape_with(2, " Master=\"2\"", ""), shape_with(3, " Master=\"3\"", ""));
        let original = VsdxBuilder::new()
            .master(definition())
            .master(MasterSpec::new(3, "Box").shapes(&shape(5, "")))
            .page(page_with_rows(&shapes, &[0, 1]))
            .build();
        let (mut doc, _) = read_ok(&original);
        edit(&mut doc, &[2, 3]);
        for (writer, bytes) in [("splice", splice(&doc, &original)), ("model", from_model(&doc))] {
            assert_eq!(rows_of_page(&bytes), [2], "{writer}, {formula}");
            assert_eq!(index_and_page_rows(&bytes).0.len(), 2, "{writer}, {formula}: both masters stay in the drawing");
        }
    }
}
