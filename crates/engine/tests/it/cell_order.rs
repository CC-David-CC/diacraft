//! **A written VSDX keeps the order of the cells it read, and a cell new to a sheet takes the order of ** (
//! vectors). The reference application lays text out again when a master shape's cells come back in another order, so the order is content: it is part of each sheet and row
//! in the model, it travels through `.diacraft`, and both VSDX writers keep it (the one that writes the whole model and the one that patches the file a drawing came from).
//!
//! **Every file here is made by code**, from the spec: the VSDX files by the testkit's builder, and every read-back goes through the written bytes (the `Cell` elements of the part, in
//! the order they stand in).

use diacraft_container::xml::{El, parse};
use diacraft_engine::Session;
use diacraft_testkit::package::{DIR, MasterSpec, PageSpec, VsdxBuilder, cell, cell_f, shape, shape_with};
use serde_json::json;

use crate::native_common::{Dir, opened, pinned};
use crate::run;

/// The cells a new sheet or a new cell of these goes in first, in this order.
const FIRST_TEN: [&str; 10] = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY", "ResizeMode"];

// ------------------------------------------------------------------------------------------------------------------------ the written bytes

/// The bytes of the part `name`, a path below the drawing's own folder, of the package `bytes`.
fn part_bytes(bytes: &[u8], name: &str) -> Vec<u8> {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    let path = format!("{DIR}/{name}");
    package.part(&path).unwrap_or_else(|| panic!("no part {path} in {:?}", package.parts().collect::<Vec<_>>())).to_vec()
}

/// The part `name` as its XML tree.
fn tree(bytes: &[u8], name: &str) -> El {
    parse(&part_bytes(bytes, name)).unwrap()
}

/// The text of the part `name`.
fn part_text(bytes: &[u8], name: &str) -> String {
    String::from_utf8(part_bytes(bytes, name)).unwrap()
}

/// The shapes of the page or master part `name`, in order, groups' members left out.
fn shapes_of(bytes: &[u8], name: &str) -> Vec<El> {
    let root = tree(bytes, name);
    let shapes = root.elements().find(|e| e.is("Shapes")).unwrap_or_else(|| panic!("no Shapes in {name}"));
    shapes.elements().filter(|e| e.is("Shape")).cloned().collect()
}

/// The shape of `ID` `id` of the part `name`.
fn shape_el(bytes: &[u8], name: &str, id: u32) -> El {
    shapes_of(bytes, name).into_iter().find(|s| s.attr("ID") == Some(id.to_string().as_str())).unwrap_or_else(|| panic!("no shape {id} in {name}"))
}

/// The `N` of the `Cell` children of `el`, in the order they stand in.
fn cells(el: &El) -> Vec<String> {
    el.elements().filter(|e| e.is("Cell")).map(|e| e.attr("N").unwrap_or_default().to_owned()).collect()
}

/// The rows of the section `section` of the shape `el`, each as its `N` (or `IX`) and the `N` of its cells, in order.
fn rows(el: &El, section: &str) -> Vec<(String, Vec<String>)> {
    el.elements()
        .filter(|e| e.is("Section") && e.attr("N") == Some(section))
        .flat_map(|s| s.elements().filter(|r| r.is("Row")))
        .map(|row| (row.attr("N").or_else(|| row.attr("IX")).unwrap_or_default().to_owned(), cells(row)))
        .collect()
}

/// Each of `want` is held, in the order of `want` (a sheet may hold more cells than the file gave it: the writer completes a root style's).
fn assert_relative_order(held: &[String], want: &[&str], what: &str) {
    let got: Vec<&str> = held.iter().map(String::as_str).filter(|n| want.contains(n)).collect();
    assert_eq!(got, want, "{what}: {held:?}");
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|n| (*n).to_owned()).collect()
}

/// Whether `held` is made of names of `order`, each once, in the order of `order`.
fn in_order_of(held: &[String], order: &[&str]) -> bool {
    let mut left = order.iter();
    held.iter().all(|name| left.any(|o| *o == name))
}

// ------------------------------------------------------------------------------------------------------------------------ routes

/// `bytes` opened, saved as `.diacraft`, and opened in a new session: the route the reported defect took.
fn through_diacraft(dir: &Dir, bytes: &[u8]) -> Session {
    let mut first = opened(&dir.write("source.vsdx", bytes));
    run(&mut first, "file.save_as", json!({ "path": dir.path("held.diacraft") }));
    opened(&dir.path("held.diacraft"))
}

/// What `s` writes as a VSDX file called `name`.
fn saved(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    run(s, "file.save_as", json!({ "path": dir.path(name) }));
    dir.read(name)
}

// ------------------------------------------------------------------------------------------------------------------------ the files

/// The cells of the master's shape, in an order no sort gives.
const MASTER_ORDER: [&str; 13] = [
    "PinX",
    "PinY",
    "Width",
    "Height",
    "LocPinX",
    "LocPinY",
    "Angle",
    "FillForegnd",
    "LineWeight",
    "TxtWidth",
    "TxtHeight",
    "LeftMargin",
    "LayerMember",
];

fn master_shape() -> String {
    let value = |name: &str| match name {
        "PinX" => cell("PinX", "1"),
        "PinY" => cell("PinY", "1"),
        "Width" => cell("Width", "2"),
        "Height" => cell("Height", "1"),
        "LocPinX" => cell_f("LocPinX", "1", "Width*0.5"),
        "LocPinY" => cell_f("LocPinY", "0.5", "Height*0.5"),
        "Angle" => cell("Angle", "0"),
        "FillForegnd" => cell("FillForegnd", "#ffffff"),
        "LineWeight" => cell("LineWeight", "0.01"),
        "TxtWidth" => cell_f("TxtWidth", "2", "Width*1"),
        "TxtHeight" => cell_f("TxtHeight", "1", "Height*1"),
        "LeftMargin" => cell("LeftMargin", "0.05"),
        _ => cell("LayerMember", ""),
    };
    let own: String = MASTER_ORDER.iter().map(|n| value(n)).collect();
    let user = r#"<Section N="User"><Row N="Size"><Cell N="Value" V="3"/><Cell N="Prompt" V="How big"/></Row></Section>"#;
    shape(5, &format!("{own}{user}"))
}

/// One master and one page whose shape is an instance of it, with the page shape's cells as given.
fn instance_drawing(page_cells: &str) -> Vec<u8> {
    VsdxBuilder::new()
        .master(MasterSpec::new(1, "Odd").shapes(&master_shape()))
        .page(PageSpec::new(1, "Page-1").sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#).shapes(&shape_with(
            1,
            r#" Type="Shape" Master="1""#,
            page_cells,
        )))
        .build()
}

/// The page shape of V38: an `Angle` after the others, as a file may hold it.
const PAGE_ORDER: [&str; 7] = ["PinX", "PinY", "Width", "Height", "LineColor", "FillForegnd", "Angle"];

fn v38_page_cells() -> String {
    [
        cell("PinX", "4"),
        cell("PinY", "4"),
        cell("Width", "2"),
        cell("Height", "1"),
        cell("LineColor", "#000000"),
        cell("FillForegnd", "#ffffff"),
        cell("Angle", "0"),
    ]
    .concat()
}

/// A page with one shape of the cells `inner`.
fn one_shape(inner: &str) -> Vec<u8> {
    VsdxBuilder::new()
        .page(PageSpec::new(1, "Page-1").sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#).shapes(&shape_with(
            1,
            r#" Type="Shape""#,
            inner,
        )))
        .build()
}

/// A shape of `PinX`, `PinY`, `Width`, `Height`, `LineWeight`.
fn v40_drawing() -> Vec<u8> {
    one_shape(&[cell("PinX", "4"), cell("PinY", "4"), cell("Width", "2"), cell("Height", "1"), cell("LineWeight", "0.01")].concat())
}

/// The parts the tests read, below the drawing's own folder.
const PAGE_PART: &str = "pages/page1.xml";
const MASTER_PART: &str = "masters/master1.xml";
const DOCUMENT_PART: &str = "document.xml";
const PAGES_PART: &str = "pages/pages.xml";

#[test]
fn a_masters_cells_and_its_rows_cells_come_back_in_the_order_they_were_read_through_diacraft() {
    // V37.
    let dir = Dir::new();
    let mut s = through_diacraft(&dir, &instance_drawing(&[cell("PinX", "4"), cell("PinY", "4")].concat()));
    let out = saved(&mut s, &dir, "out.vsdx");

    let master = shape_el(&out, MASTER_PART, 5);
    assert_eq!(cells(&master), names(&MASTER_ORDER), "the master shape's cells");
    assert_eq!(rows(&master, "User"), vec![("Size".to_owned(), names(&["Value", "Prompt"]))], "the User row's cells");
}

#[test]
fn a_second_trip_through_diacraft_writes_the_master_part_byte_for_byte_as_the_first_did() {
    let dir = Dir::new();
    let mut first = through_diacraft(&dir, &instance_drawing(&[cell("PinX", "4"), cell("PinY", "4")].concat()));
    let one = saved(&mut first, &dir, "one.vsdx");
    assert_eq!(cells(&shape_el(&one, MASTER_PART, 5)), names(&MASTER_ORDER));

    let again = Dir::new();
    let mut second = through_diacraft(&again, &one);
    let two = saved(&mut second, &again, "two.vsdx");
    assert_eq!(part_text(&two, MASTER_PART), part_text(&one, MASTER_PART), "the master part");
}

#[test]
fn a_cell_written_to_a_page_shape_leaves_every_cell_where_it_stood() {
    // V38, saved through the model.
    let dir = Dir::new();
    let mut s = through_diacraft(&dir, &instance_drawing(&v38_page_cells()));
    run(&mut s, "sheet.set_cell", json!({"id": 1, "page": 1, "cell": "LineColor", "formula": "RGB(51,102,153)"}));
    let out = saved(&mut s, &dir, "out.vsdx");

    assert_eq!(cells(&shape_el(&out, PAGE_PART, 1)), names(&PAGE_ORDER), "the page shape: Angle still last, LineColor still fifth");
    assert_eq!(cells(&shape_el(&out, MASTER_PART, 5)), names(&MASTER_ORDER), "the master shape");

    // The same edit saved into the file it came from, which is patched and not written anew.
    let patched_dir = Dir::new();
    let mut p = opened(&patched_dir.write("source.vsdx", &instance_drawing(&v38_page_cells())));
    run(&mut p, "sheet.set_cell", json!({"id": 1, "page": 1, "cell": "LineColor", "formula": "RGB(51,102,153)"}));
    let patched = saved(&mut p, &patched_dir, "patched.vsdx");
    assert_eq!(cells(&shape_el(&patched, PAGE_PART, 1)), names(&PAGE_ORDER), "the patched page shape");
}

// ------------------------------------------------------------------------------------------------------------------------ V39

#[test]
fn a_new_shape_holds_the_ten_transform_cells_first() {
    // V39.
    let dir = Dir::new();
    let mut s = pinned();
    let id = run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2.0, 2.0], [4.0, 3.0]]}))["id"].as_u64().unwrap();
    let out = saved(&mut s, &dir, "new.vsdx");

    let held = cells(&shape_el(&out, PAGE_PART, u32::try_from(id).unwrap()));
    assert!(held.starts_with(&names(&FIRST_TEN[..6])), "the first six: {held:?}");
    let leading = held.iter().take_while(|n| FIRST_TEN.contains(&n.as_str())).count();
    assert!(in_order_of(&held[..leading], &FIRST_TEN), "the ten in their order: {held:?}");
    assert!(held[leading..].iter().all(|n| !FIRST_TEN.contains(&n.as_str())), "none of the ten after another cell: {held:?}");
    assert!(held.len() > leading, "the rectangle holds cells besides the ten: {held:?}");
}

// ------------------------------------------------------------------------------------------------------------------------ V40

#[test]
fn a_new_cell_goes_among_the_ten_or_after_the_cells_the_sheet_holds() {
    // `FillForegnd` and `Angle`, neither held before.
    let want = names(&["PinX", "PinY", "Width", "Height", "Angle", "LineWeight", "FillForegnd"]);
    let writes = json!({"id": 1, "page": 1, "writes": [{"cell": "FillForegnd", "formula": "RGB(1,2,3)"}, {"cell": "Angle", "formula": "30 deg"}]});

    let dir = Dir::new();
    let mut s = through_diacraft(&dir, &v40_drawing());
    run(&mut s, "sheet.set_cells", writes.clone());
    assert_eq!(cells(&shape_el(&saved(&mut s, &dir, "model.vsdx"), PAGE_PART, 1)), want, "written from the model");

    let patched_dir = Dir::new();
    let mut p = opened(&patched_dir.write("source.vsdx", &v40_drawing()));
    run(&mut p, "sheet.set_cells", writes);
    assert_eq!(cells(&shape_el(&saved(&mut p, &patched_dir, "patched.vsdx"), PAGE_PART, 1)), want, "patched into the file");
}

// ------------------------------------------------------------------------------------------------------------------------ V41

/// The order of a new row of the `Property` section, as most rows of a file hold it.
const PROPERTY_ORDER: [&str; 11] =
    ["Value", "Prompt", "Label", "Format", "SortKey", "Type", "Invisible", "Verify", "DataLinked", "LangID", "Calendar"];

#[test]
fn a_new_shape_data_row_takes_the_order_of_its_section() {
    // V41, a new row made by DiaCraft.
    let dir = Dir::new();
    let mut s = pinned();
    let id = run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2.0, 2.0], [4.0, 3.0]]}))["id"].as_u64().unwrap();
    run(
        &mut s,
        "shapedata.define",
        json!({"id": id, "page": 1, "fields": [{"label": "Cost", "type": "number", "value": 5, "sort_key": "a", "prompt": "What it costs"}]}),
    );
    let out = saved(&mut s, &dir, "new.vsdx");

    let held = rows(&shape_el(&out, PAGE_PART, u32::try_from(id).unwrap()), "Property");
    let (_, cells_held) = held.first().unwrap_or_else(|| panic!("no Property row"));
    assert!(in_order_of(cells_held, &PROPERTY_ORDER), "{cells_held:?}");
    assert!(cells_held.starts_with(&names(&["Value", "Prompt", "Label"])), "{cells_held:?}");
    assert!(cells_held.contains(&"Type".to_owned()) && cells_held.contains(&"SortKey".to_owned()), "{cells_held:?}");
}

#[test]
fn a_row_a_file_holds_in_another_order_keeps_it_when_its_value_is_written() {
    // V41, a `Property` row of `Label` and then `Value`.
    let property = r#"<Section N="Property"><Row N="Size"><Cell N="Label" V="Size"/><Cell N="Value" V="3"/></Row></Section>"#;
    let drawing = one_shape(&[cell("PinX", "4"), cell("PinY", "4"), cell("Width", "2"), cell("Height", "1"), property.to_owned()].concat());
    let want = vec![("Size".to_owned(), names(&["Label", "Value"]))];

    let dir = Dir::new();
    let mut s = through_diacraft(&dir, &drawing);
    run(&mut s, "shapedata.set", json!({"id": 1, "page": 1, "row": "Size", "value": "9"}));
    let held = rows(&shape_el(&saved(&mut s, &dir, "model.vsdx"), PAGE_PART, 1), "Property");
    assert_eq!(held, want, "written from the model");

    let patched_dir = Dir::new();
    let mut p = opened(&patched_dir.write("source.vsdx", &drawing));
    run(&mut p, "shapedata.set", json!({"id": 1, "page": 1, "row": "Size", "value": "9"}));
    let held = rows(&shape_el(&saved(&mut p, &patched_dir, "patched.vsdx"), PAGE_PART, 1), "Property");
    assert_eq!(held, want, "patched into the file");
}

// ------------------------------------------------------------------------------------------------------------------------ what a shared copy must not merge

/// A shape of the same cells with the same values, in the order `names` gives, and a `Geometry` row of `X` and `Y` in the order `row` gives.
fn ordered_shape(id: u32, order: [&str; 4], row: [&str; 2]) -> String {
    let value = |name: &str| match name {
        "PinX" => "4",
        "PinY" => "4",
        "Width" => "2",
        _ => "1",
    };
    let own: String = order.iter().map(|n| cell(n, value(n))).collect();
    let in_row: String = row.iter().map(|n| cell(n, if *n == "X" { "1" } else { "0" })).collect();
    shape_with(id, r#" Type="Shape""#, &format!("{own}<Section N=\"Geometry\" IX=\"0\"><Row T=\"MoveTo\" IX=\"1\">{in_row}</Row></Section>"))
}

#[test]
fn two_shapes_equal_but_for_the_order_of_their_cells_each_keep_their_own() {
    // The reader and `.diacraft` share equal sheets and sections: these are equal in every value and must not be one.
    let one = ["PinX", "PinY", "Width", "Height"];
    let other = ["Height", "Width", "PinY", "PinX"];
    let shapes = format!("{}{}{}", ordered_shape(1, one, ["X", "Y"]), ordered_shape(2, other, ["Y", "X"]), ordered_shape(3, one, ["X", "Y"]));
    let drawing = VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&shapes)).build();

    let dir = Dir::new();
    let mut s = through_diacraft(&dir, &drawing);
    let out = saved(&mut s, &dir, "out.vsdx");
    for (id, order, row) in [(1, one, ["X", "Y"]), (2, other, ["Y", "X"]), (3, one, ["X", "Y"])] {
        let shape = shape_el(&out, PAGE_PART, id);
        assert_eq!(cells(&shape), names(&order), "shape {id}");
        assert_eq!(rows(&shape, "Geometry"), vec![("1".to_owned(), names(&row))], "shape {id}'s path");
    }
}

#[test]
fn a_styles_and_a_pages_sheet_keep_their_order_too() {
    // Every sheet keeps its order: the page's, a style's and the document's, not only a shape's.
    let drawing = VsdxBuilder::new()
        .styles(concat!(
            r#"<StyleSheet ID="0" NameU="No Style" Name="No Style"><Cell N="LineWeight" V="0.01"/><Cell N="FillForegnd" V="1"/>"#,
            r#"<Cell N="EnableTextProps" V="1"/><Cell N="EnableFillProps" V="1"/><Cell N="EnableLineProps" V="1"/></StyleSheet>"#
        ))
        .page(
            PageSpec::new(1, "Page-1")
                .sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/><Cell N="PageScale" V="1"/><Cell N="DrawingScale" V="1"/>"#),
        )
        .build();
    let dir = Dir::new();
    let mut s = through_diacraft(&dir, &drawing);
    let out = saved(&mut s, &dir, "out.vsdx");

    let style = tree(&out, DOCUMENT_PART);
    let sheets = style.elements().find(|e| e.is("StyleSheets")).expect("StyleSheets");
    let root = sheets.elements().find(|e| e.attr("ID") == Some("0")).expect("the root style");
    assert_relative_order(&cells(root), &["LineWeight", "FillForegnd", "EnableTextProps", "EnableFillProps", "EnableLineProps"], "the root style");
    let pages = tree(&out, PAGES_PART);
    let page = pages.elements().find(|e| e.is("Page")).expect("a page");
    let sheet = page.elements().find(|e| e.is("PageSheet")).expect("its sheet");
    assert_relative_order(&cells(sheet), &["PageWidth", "PageHeight", "PageScale", "DrawingScale"], "the page's sheet");
}
