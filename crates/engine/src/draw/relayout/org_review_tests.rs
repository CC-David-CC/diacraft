//! What a change of family and of style costs and keeps on an org chart.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use diacraft_doc::{CellAddr, CellName, Document, Owner, Resolver, Row, RowKey, Section, SheetRef, Value as CellValue};
use serde_json::{Value, json};

use super::org::POSITIONS_READ;
use super::org_family;
use crate::Session;
use crate::draw::shape_corners;
use crate::stencil::hooks::Look;

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn session() -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({}));
    s
}

fn drop_at(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

/// The middle of shape `id` on page 1 and its width, in drawing units.
fn centre_and_width(doc: &Document, id: u32) -> ((f64, f64), f64) {
    let c = shape_corners(doc, 1, id).unwrap();
    let centre = (c.iter().map(|p| p.0).sum::<f64>() / 4.0, c.iter().map(|p| p.1).sum::<f64>() / 4.0);
    (centre, (c[1].0 - c[0].0).hypot(c[1].1 - c[0].1))
}

/// Every position keeps its centre, one whose local pin is not in the middle of its box too.
#[test]
fn a_card_with_its_pin_at_its_left_edge_keeps_its_centre_through_a_change_of_family_and_of_kind() {
    let mut s = session();
    let id = drop_at(&mut s, "orgchart.position", 4.25, 5.5);
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "LocPinX", "formula": "0 in"}));
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "LocPinY", "formula": "Height*1"}));
    let (before, width) = centre_and_width(doc(&s), id);
    run(&mut s, "orgchart.change_family", json!({"family": "round", "layout": false}));
    let (after, new_width) = centre_and_width(doc(&s), id);
    assert!((new_width - width).abs() > 1.0e-3, "the families' sizes differ, or this proves nothing: {width} and {new_width}");
    assert!((after.0 - before.0).abs() < 1.0e-6 && (after.1 - before.1).abs() < 1.0e-6, "the centre moved from {before:?} to {after:?}");
}

/// The org chart's positions are read once for the change, not again after each card's swap (500 positions of 10,000 shapes would be 5 million classifications).
#[test]
fn a_change_of_family_reads_the_positions_a_number_of_times_that_does_not_grow_with_the_chart() {
    let reads = |cards: u32, look: Look| {
        let mut s = session();
        for n in 0..cards {
            drop_at(&mut s, "orgchart.position", 1.5 + 2.0 * f64::from(n % 3), 2.0 + 1.5 * f64::from(n / 3));
        }
        let mut changed = doc(&s).clone();
        POSITIONS_READ.with(|c| c.set(0));
        let moved = org_family::change_family(&mut changed, 1, look, false, 10_000).unwrap();
        assert_eq!(moved.changed, usize::try_from(cards).unwrap(), "every card changed");
        POSITIONS_READ.with(std::cell::Cell::get)
    };
    for look in [Look::Round, Look::Compact] {
        assert_eq!(reads(5, look), reads(2, look), "{look:?}");
    }
}

/// The `Geometry` of a position's master is walked by a style's guard and hiding: a master past the rows a style reads is refused in words, with nothing changed.
#[test]
fn a_style_refuses_a_master_outline_of_more_rows_than_it_reads() {
    let mut s = session();
    let id = drop_at(&mut s, "orgchart.position", 4.25, 5.5);
    let master = {
        let d = doc(&s);
        let at = d.find_shape(Owner::Page(1), id).unwrap();
        d.shape(&at).unwrap().master.unwrap()
    };
    s.edit("test: a heavy master outline", move |d| {
        let place = d.masters.iter().position(|m| m.id == master).unwrap();
        let m = Arc::make_mut(d.masters.get_mut(place).unwrap());
        let mut top = (**m.shapes.get(0).unwrap()).clone();
        let mut section = Section::new("Geometry", Some(40));
        for n in 1..=5_000_u32 {
            let mut row = Row { ix: Some(n), row_type: Some(Arc::from("LineTo")), ..Row::default() };
            row.cells.insert(CellName::new("X"), diacraft_doc::Cell::constant(CellValue::from_text("0")));
            section.rows.push(Arc::new(row));
        }
        Arc::make_mut(&mut top.sheet).sections.push(Arc::new(section));
        m.shapes.set(0, Arc::new(top)).unwrap();
        Ok(())
    })
    .unwrap();
    let before = doc(&s).clone();
    let said = s.execute("orgchart.change_style", &json!({"style": "tide-ledger"})).map(|v| v.to_string()).map_err(|e| e.to_string());
    let words = said.expect_err("a style must refuse an outline it will not read whole");
    assert!(words.contains("rows") && words.contains("nothing was changed"), "{words}");
    assert_eq!(*doc(&s), before, "nothing changed");
}

fn character_size(d: &Document, id: u32) -> f64 {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let addr = CellAddr::in_row("Character", None, RowKey::Ix(0), "Size");
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &addr).unwrap();
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(CellValue::number).unwrap()
}

/// One size for both of a card's words, measured with the words that keep a size of a person's own. The Belt (Outline) card's title is the group's text and its name a
/// member's: a title of its own size that does not stand means the name takes the most size, as a card with a size of a person's own does.
#[test]
fn a_title_of_a_size_of_its_own_is_measured_with_the_name_of_a_belt_card() {
    let mut s = session();
    let id = drop_at(&mut s, "orgchart.position", 4.25, 5.5);
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Name", "value": "Alexandrina Bartholomew-Constantinopoulos the Third"}));
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Title", "value": "Vice President of Everything"}));
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Character.Size", "formula": "48 pt"}));
    let name = {
        let d = doc(&s);
        let at = d.find_shape(Owner::Page(1), id).unwrap();
        let parts = super::org_group::parts(d, &at);
        parts.name().unwrap().id
    };
    run(&mut s, "orgchart.change_style", json!({"style": "tide-ledger"}));
    let size = character_size(doc(&s), name) * 72.0;
    assert!((size - 8.25).abs() < 1.0e-3, "the name takes 8.25 pt beside a title of a person's own that does not stand: {size} pt");
}
