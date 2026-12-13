//! The order a place's cells are written in: the cells read keep their order, and a new one takes
//! the order of the rule.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, CellPlace, Cells, Passthrough, Placed, RawNode, RowKey, Sheet};

fn read(list: &[&str]) -> Cells {
    let mut cells = Cells::new();
    for name in list {
        cells.insert_read(CellName::new(name), Cell::default());
    }
    cells
}

fn made(list: &[&str]) -> Cells {
    list.iter().map(|n| (CellName::new(n), Cell::default())).collect()
}

fn written(cells: &Cells, place: CellPlace<'_>) -> Vec<String> {
    cells.written_names(place).iter().map(|n| n.as_str().to_owned()).collect()
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|n| (*n).to_owned()).collect()
}

#[test]
fn cells_read_are_written_in_the_order_they_were_read() {
    let cells = read(&["Width", "Angle", "PinX", "FillForegnd"]);
    assert_eq!(written(&cells, CellPlace::Sheet), names(&["Width", "Angle", "PinX", "FillForegnd"]));
    // Equality is of the cells, and not of the order.
    assert_eq!(cells, made(&["Angle", "FillForegnd", "PinX", "Width"]));
    assert!(!cells.same_read_order(&made(&["Angle", "FillForegnd", "PinX", "Width"])));
    assert!(cells.same_read_order(&read(&["Width", "Angle", "PinX", "FillForegnd"])));
    assert!(!cells.same_read_order(&read(&["Angle", "Width", "PinX", "FillForegnd"])));
}

#[test]
fn a_new_sheet_holds_the_ten_first_and_the_rest_in_the_order_of_the_index() {
    let cells = made(&[
        "LineColor",
        "FillForegnd",
        "Height",
        "ResizeMode",
        "Angle",
        "PinY",
        "TxtPinX",
        "Width",
        "PinX",
        "FlipY",
        "LocPinX",
        "FlipX",
        "LocPinY",
        "ZZ_own",
        "AA_own",
    ]);
    assert_eq!(
        written(&cells, CellPlace::Sheet),
        names(&[
            "PinX",
            "PinY",
            "Width",
            "Height",
            "LocPinX",
            "LocPinY",
            "Angle",
            "FlipX",
            "FlipY",
            "ResizeMode",
            "FillForegnd",
            "LineColor",
            "TxtPinX",
            "AA_own",
            "ZZ_own"
        ])
    );
}

#[test]
fn a_cell_new_to_a_sheet_goes_among_the_ten_or_after_the_cells_it_holds() {
    // V40.
    let mut cells = read(&["PinX", "PinY", "Width", "Height", "LineWeight"]);
    cells.insert(CellName::new("FillForegnd"), Cell::default());
    cells.insert(CellName::new("Angle"), Cell::default());
    assert_eq!(written(&cells, CellPlace::Sheet), names(&["PinX", "PinY", "Width", "Height", "Angle", "LineWeight", "FillForegnd"]));

    // A new one of the ten before the ten the sheet begins with, and a sheet that begins with another cell.
    let mut cells = read(&["Height", "LineWeight"]);
    cells.insert(CellName::new("PinX"), Cell::default());
    assert_eq!(written(&cells, CellPlace::Sheet), names(&["PinX", "Height", "LineWeight"]));
    let mut cells = read(&["LineWeight", "FillForegnd"]);
    cells.insert(CellName::new("Angle"), Cell::default());
    assert_eq!(written(&cells, CellPlace::Sheet), names(&["Angle", "LineWeight", "FillForegnd"]));

    // A cell the sheet held out of order stays where it was read, and a new one of the ten goes among the ten the sheet begins with.
    let mut cells = read(&["PinX", "PinY", "Width", "Height", "LineColor", "Angle"]);
    cells.insert(CellName::new("FlipX"), Cell::default());
    assert_eq!(written(&cells, CellPlace::Sheet), names(&["PinX", "PinY", "Width", "Height", "FlipX", "LineColor", "Angle"]));
}

#[test]
fn a_cell_taken_out_is_not_written_and_one_put_back_stands_where_it_stood() {
    let mut cells = read(&["Width", "LineWeight", "PinX"]);
    cells.remove("LineWeight");
    assert_eq!(written(&cells, CellPlace::Sheet), names(&["Width", "PinX"]));
    cells.insert(CellName::new("LineWeight"), Cell::default());
    assert_eq!(written(&cells, CellPlace::Sheet), names(&["Width", "LineWeight", "PinX"]));
    assert_eq!(cells.written_position("PinX", CellPlace::Sheet), Some(2));
}

#[test]
fn a_new_row_takes_the_order_of_its_section_and_a_cell_new_to_a_row_goes_after() {
    let property = made(&["Type", "Label", "Value", "SortKey", "Prompt", "Calendar", "Format", "LangID", "Mine"]);
    assert_eq!(
        written(&property, CellPlace::Row("Property")),
        names(&["Value", "Prompt", "Label", "Format", "SortKey", "Type", "LangID", "Calendar", "Mine"])
    );
    assert_eq!(written(&made(&["Prompt", "Value"]), CellPlace::Row("User")), names(&["Value", "Prompt"]));
    assert_eq!(written(&made(&["B", "Y", "A", "X", "E", "D", "C"]), CellPlace::Row("Geometry")), names(&["X", "Y", "A", "B", "C", "D", "E"]));
    assert_eq!(
        written(&made(&["Prompt", "AutoGen", "Type", "DirY", "DirX", "Y", "X"]), CellPlace::Row("Connection")),
        names(&["X", "Y", "DirX", "DirY", "Type", "AutoGen", "Prompt"])
    );
    // A section with no order of its own: by name. A section's own cells: by name.
    assert_eq!(written(&made(&["B", "A"]), CellPlace::Row("Tabs")), names(&["A", "B"]));
    assert_eq!(written(&made(&["NoShow", "NoFill", "NoLine"]), CellPlace::Section), names(&["NoFill", "NoLine", "NoShow"]));

    // V41, a row that holds `Label` and then `Value` keeps that order, and what is new goes after it.
    let mut row = read(&["Label", "Value"]);
    row.insert(CellName::new("Prompt"), Cell::default());
    assert_eq!(written(&row, CellPlace::Row("Property")), names(&["Label", "Value", "Prompt"]));
}

#[test]
fn a_sheet_written_by_set_cell_keeps_the_kept_nodes_by_the_places_the_cells_are_written_in() {
    // The node stood after the first cell, `Width`; a new cell of the ten goes before it and the node follows `Width` still.
    let mut sheet = Sheet { cells: read(&["Width", "LineWeight"]), ..Sheet::default() };
    sheet.passthrough = Passthrough::from_nodes(vec![Placed { after: 1, node: RawNode::Comment(Arc::from("here")) }]);
    sheet.set_cell(&CellAddr::direct("PinX"), Cell::default()).unwrap();
    assert_eq!(written(&sheet.cells, CellPlace::Sheet), names(&["PinX", "Width", "LineWeight"]));
    assert_eq!(sheet.passthrough.iter().map(|p| p.after).collect::<Vec<_>>(), vec![2]);

    // A new row cell of a section the row table orders.
    sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name("Size"), "Prompt"), Cell::default()).unwrap();
    sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name("Size"), "Value"), Cell::default()).unwrap();
    let row = sheet.section(&diacraft_doc::SectionKey::new("User", None)).unwrap().rows.first().unwrap().clone();
    assert_eq!(written(&row.cells, CellPlace::Row("User")), names(&["Value", "Prompt"]));
}
