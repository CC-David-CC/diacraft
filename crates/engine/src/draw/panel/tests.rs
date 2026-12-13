#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! What a session cannot set up: a drawing that already holds what the rules forbid (a file made elsewhere), and the finding of the shapes an edit changed.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Cells, Document, Row, Section, Shape, ShapeList, Sheet, Value};

use super::*;
use crate::draw::shape_frame;

fn cells(list: Vec<(&str, Cell)>) -> Cells {
    list.into_iter().map(|(name, cell)| (CellName::new(name), cell)).collect()
}

fn number(n: f64) -> Cell {
    Cell::constant(Value::from_text(&n.to_string()))
}

fn text(t: &str) -> Cell {
    Cell::constant(Value::from_text(t)).with_unit("STR")
}

fn row(name: &str, value: Cell) -> Arc<Row> {
    Arc::new(Row { name: Some(Arc::from(name)), cells: cells(vec![("Value", value)]), ..Row::default() })
}

/// A box pinned at its middle at `pin` with the marker `word`.
fn part(id: u32, word: &str, pin: (f64, f64), size: (f64, f64), spaces: Option<u32>) -> Arc<Shape> {
    let mut user = Section::new("User", None);
    user.append_row(row("DiaCraftPart", text(word)));
    if let Some(n) = spaces {
        user.append_row(row("Spaces", number(f64::from(n))));
    }
    let mut property = Section::new("Property", None);
    property.append_row(row("Circuit", text(&format!("C{id}"))));
    let sheet = Sheet {
        cells: cells(vec![
            ("PinX", number(pin.0)),
            ("PinY", number(pin.1)),
            ("Width", number(size.0)),
            ("Height", number(size.1)),
            ("LocPinX", number(size.0 / 2.0)),
            ("LocPinY", number(size.1 / 2.0)),
        ]),
        sections: vec![Arc::new(user), Arc::new(property)],
        ..Sheet::default()
    };
    Arc::new(Shape { sheet: Arc::new(sheet), ..Shape::new(id) })
}

const E: (f64, f64) = (4.0, 5.0);

fn space(n: u32) -> (f64, f64) {
    let grid = enclosure::Grid { id: 1, left: E.0 - 1.7, bottom: E.1 - 2.16, width: 3.4, height: 4.32, spaces: 12 };
    grid.middle(n)
}

fn drawing(shapes: Vec<Arc<Shape>>) -> Document {
    let mut doc = Document::new_blank();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    for shape in shapes {
        page.push_shape(shape);
    }
    doc
}

fn pin(doc: &Document, id: u32) -> (f64, f64) {
    let frame = shape_frame(doc, doc.pages.get(0).unwrap().id, id).unwrap();
    (frame.pin_x, frame.pin_y)
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9
}

/// Sets the `Load` of shape `at` (its place in the list), which changes the part and nothing of where it is.
fn rename_load(doc: &mut Document, at: usize) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
    let sheet = Arc::make_mut(&mut shape.sheet);
    let property = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Property").unwrap();
    Arc::make_mut(property).append_row(row("Load", text("Sockets")));
}

#[test]
fn of_two_parts_that_were_there_the_first_keeps_the_space_and_the_other_is_put_anew() {
    let before = drawing(vec![
        part(1, "enclosure-12", E, (3.4, 4.32), Some(12)),
        part(2, "breaker-1", space(1), (1.08, 0.48), None),
        part(3, "breaker-1", space(1), (1.08, 0.48), None),
    ]);
    let mut after = before.clone();
    rename_load(&mut after, 1);
    let followed = follow(&mut after, &before, &|_| 0).unwrap();
    assert!(near(pin(&after, 2), space(1)), "the first stays");
    assert!(near(pin(&after, 3), space(3)), "the other goes to the nearest free one: {:?}", pin(&after, 3));
    assert_eq!(followed.notes, ["Space 1 is taken by C2. The breaker went to space 3."]);
    assert!(followed.ids.is_empty());
}

#[test]
fn an_edit_that_changes_no_part_is_followed_by_nothing() {
    let before = drawing(vec![
        part(1, "enclosure-12", E, (3.4, 4.32), Some(12)),
        part(2, "breaker-1", space(1), (1.08, 0.48), None),
        part(3, "breaker-1", space(1), (1.08, 0.48), None),
    ]);
    // A shape that is no part comes: the parts that share a space are left as they are.
    let mut after = before.clone();
    Arc::make_mut(after.pages.get_mut(0).unwrap()).push_shape(Arc::new(Shape::new(4)));
    let kept = after.clone();
    let followed = follow(&mut after, &before, &|_| 0).unwrap();
    assert!(followed.notes.is_empty());
    assert_eq!(after, kept);
}

#[test]
fn the_shapes_an_edit_changed_are_found_without_the_others() {
    let shapes: Vec<Arc<Shape>> = (1..=300).map(|id| Arc::new(Shape::new(id))).collect();
    let was = ShapeList::from_vec(shapes);
    // One replaced.
    let mut now = was.clone();
    *now.get_mut(100).unwrap() = Arc::new(Shape::new(101));
    let (new, old) = differing(&now, &was);
    assert_eq!((new.len(), old.len()), (1, 1));
    assert_eq!((new[0].0, new[0].1.id), (100, 101));
    // One taken out of the middle: the chunks after it shift, and only the one that went is found.
    let mut now = was.clone();
    now.remove(7).unwrap();
    let (new, old) = differing(&now, &was);
    assert_eq!((new.len(), old.len()), (0, 1));
    assert_eq!(old[0].1.id, 8);
    // Nothing changed.
    let (new, old) = differing(&was, &was);
    assert!(new.is_empty() && old.is_empty());
}
