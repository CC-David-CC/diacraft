//! The order of the cells of a place is part of what `.diacraft` keeps, and is not part of the content
//! stamp, which is over the content as the writer of version 1.0 said it (cells by name; the format document's 3.17 and 5.5).

use std::sync::Arc;

use diacraft_container::Limits;
use diacraft_doc::{Cell, CellName, CellPlace, Cells, Document, Page, Shape, Sheet, Value};
use diacraft_sheetxml::model::{Budget, content_stamp};

use super::model_util::round_trip;

/// A drawing of one page and two shapes that hold the same cells, read in the orders `one` and `two`.
fn drawing(one: &[&str], two: &[&str]) -> Document {
    let shape = |id: u32, order: &[&str]| {
        let mut cells = Cells::new();
        for name in order {
            cells.insert_read(CellName::new(name), Cell::constant(Value::from_text("1")));
        }
        Shape { id, sheet: Arc::new(Sheet { cells, ..Sheet::default() }), ..Shape::default() }
    };
    let mut page = Page::new(1, "Page-1");
    page.push_shape(Arc::new(shape(1, one)));
    page.push_shape(Arc::new(shape(2, two)));
    let mut doc = Document::new_blank();
    doc.pages = std::iter::once(Arc::new(page)).collect();
    doc
}

fn written(doc: &Document, shape: u32) -> Vec<String> {
    let page = doc.pages.iter().next().unwrap();
    let found = page.shapes.iter().find(|s| s.id == shape).unwrap();
    found.sheet.cells.written_names(CellPlace::Sheet).iter().map(|n| n.as_str().to_owned()).collect()
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|n| (*n).to_owned()).collect()
}

#[test]
fn a_trip_keeps_each_places_order_and_shares_no_two_that_differ() {
    let one = ["Width", "LineWeight", "PinX"];
    let two = ["PinX", "Width", "LineWeight"];
    let back = round_trip(&drawing(&one, &two));
    assert_eq!(written(&back, 1), names(&one));
    assert_eq!(written(&back, 2), names(&two));
}

#[test]
fn the_content_stamp_does_not_see_the_order() {
    let stamp = |doc: &Document| content_stamp(doc, &mut Budget::for_open(&Limits::default())).unwrap().text();
    assert_eq!(stamp(&drawing(&["Width", "PinX"], &["Width", "PinX"])), stamp(&drawing(&["PinX", "Width"], &["Width", "PinX"])));
}
