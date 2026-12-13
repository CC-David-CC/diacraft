//! **In the readers of the edit commands**: a `THEMEVAL` call that a shape takes from its master answers with
//! the shape's own Quick Style cells in the ShapeSheet view (`sheet.cell`), in what the formatting controls say (`shape.formatting`) and in the reader the commands
//! use (`draw::worked::Worked`), as in the picture (`crates/render/tests/it/theme_bare.rs`). A call that gets no answer leaves the value the master saved: it is
//! not read as a cell that holds nothing.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, RowKey, SectionKey, ShapeRef, SheetRef, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::worked::Worked;
use diacraft_geom::GeomRow;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::theme::ThemeXml;
use serde_json::json;

use crate::{blank_session, run};

const FIVE: [&str; 5] = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];

/// Accent 1 `#204060`, accent 2 `#604020`; line entry 2 is a `phClr` with `shade` 87000, 1 point.
fn theme() -> ThemeXml {
    let mut x = ThemeXml::default();
    x.colours[5] = "604020";
    x
}

fn call(formula: &str, cached: &str) -> Cell {
    Cell::with_formula(formula, Some(Value::from_text(cached)))
}

/// Master 1: one shape (`ID` 5) whose `LineColor` is the bare call, saved with the master's own `#1d3c5a` (accent 1), and with `extra` more.
fn master(extra: impl FnOnce(ShapeBuilder) -> ShapeBuilder) -> MasterBuilder {
    let shape = FIVE.iter().fold(ShapeBuilder::new(5), |s, n| s.cell(n, "65534"));
    let shape = shape
        .cell("Width", "2")
        .cell("Height", "1")
        .cell("LocPinX", "1")
        .cell("LocPinY", "0.5")
        .cell("QuickStyleLineColor", "2")
        .cell("QuickStyleLineMatrix", "2")
        .cell("LinePattern", "1")
        .set(CellAddr::direct("LineColor"), call("THEMEVAL()", "#1d3c5a"));
    FIVE.iter().fold(MasterBuilder::new(), |m, n| m.cell(n, "40")).shape(extra(shape))
}

/// An instance (`ID` 1) on accent 2.
fn instance() -> ShapeBuilder {
    ShapeBuilder::new(1).master(1).cell("PinX", "3").cell("PinY", "3").cell("QuickStyleLineColor", "3")
}

fn built(master: MasterBuilder) -> Document {
    let page = FIVE.iter().fold(PageBuilder::new(), |p, n| p.cell(n, "40")).shape(instance());
    let mut doc = DocBuilder::new().master(1, master).page(1, page).build();
    doc.themes.push(theme().part());
    doc
}

fn session(doc: Document) -> Session {
    let mut s = blank_session();
    s.edit("test: a themed master", |d| {
        d.masters = doc.masters.clone();
        for part in doc.themes.iter() {
            d.themes.push(Arc::clone(part));
        }
        let into = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let sheet = Arc::make_mut(&mut into.sheet);
        for name in FIVE {
            sheet.set_cell(&CellAddr::direct(name), Cell::constant(Value::from_text("40"))).unwrap();
        }
        for shape in doc.pages.get(0).unwrap().shapes.iter() {
            into.shapes.push(Arc::clone(shape));
        }
        Ok(())
    })
    .unwrap();
    s
}

fn page_id(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().id
}

#[test]
fn the_shapesheet_view_shows_what_the_instances_call_answers() {
    let mut s = session(built(master(|s| s)));
    let page = page_id(&s);
    let cell = run(&mut s, "sheet.cell", json!({"id": 1, "page": page, "cell": "LineColor"}));
    assert_eq!(cell["value"].as_str().map(str::to_ascii_lowercase).as_deref(), Some("#5a3c1d"), "{cell}");
}

#[test]
fn the_formatting_controls_show_the_instances_theme_line() {
    let mut s = session(built(master(|s| s)));
    let page = page_id(&s);
    let look = run(&mut s, "shape.formatting", json!({"ids": [1], "page": page}))["shapes"][0].clone();
    assert_eq!(look["line"].as_str().map(str::to_ascii_lowercase).as_deref(), Some("#5a3c1d"), "{look}");
}

fn shape_sheet() -> SheetRef {
    SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0))
}

fn user(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

#[test]
fn the_commands_reader_gives_the_instances_answer_for_a_number_a_text_and_a_geometry_row() {
    // `LineWeight` saved by the master as 0.5 answers 1 point on the instance, and so does the `X` of a geometry row.
    let doc = built(master(|s| {
        s.set(CellAddr::direct("LineWeight"), call("THEMEVAL(\"LineWeight\",0.5)", "0.5"))
            .set(user("Line"), call("THEMEVAL(\"LineColor\")", "#000000"))
            .row_type("Geometry", Some(0), RowKey::Ix(1), "LineTo")
            .set(CellAddr::in_row("Geometry", Some(0), RowKey::Ix(1), "X"), call("THEMEVAL(\"LineWeight\",0.5)", "0.5"))
            .row_cell("Geometry", Some(0), RowKey::Ix(1), "Y", "0")
    }));
    let res = Resolver::new(&doc);
    let worked = Worked::new(&doc);
    let weight = worked.number_at(&res, &shape_sheet(), &CellAddr::direct("LineWeight")).unwrap();
    assert!((weight - 1.0 / 72.0).abs() < 1e-9, "{weight}");
    let found = res.resolve(&shape_sheet(), &user("Line")).unwrap();
    assert_eq!(worked.text_of(&shape_sheet(), &user("Line"), &found).map(|t| t.to_ascii_lowercase()).as_deref(), Some("#5a3c1d"));
    let key = SectionKey::new("Geometry", Some(0));
    let rows = res.effective_rows(&shape_sheet(), &key).unwrap();
    let (geom, _) = worked.geom_rows(&shape_sheet(), &key, &rows);
    assert!(matches!(geom.as_slice(), [GeomRow::LineTo { x, .. }] if (x - 1.0 / 72.0).abs() < 1e-9), "{geom:?}");
}

#[test]
fn a_call_that_gets_no_answer_keeps_what_the_master_saved_in_the_commands_reader() {
    // `THEMEVAL("nosuch")` is `#VALUE!`: the instance holds the value its master saved, as a number, as a text and as a geometry row.
    let failing = "THEMEVAL(\"nosuch\")";
    let doc = built(master(|s| {
        s.set(CellAddr::direct("LineWeight"), call(failing, "0.25"))
            .set(user("Name"), call(failing, "kept words"))
            .row_type("Geometry", Some(0), RowKey::Ix(1), "LineTo")
            .set(CellAddr::in_row("Geometry", Some(0), RowKey::Ix(1), "X"), call(failing, "1.5"))
            .row_cell("Geometry", Some(0), RowKey::Ix(1), "Y", "0")
    }));
    let res = Resolver::new(&doc);
    let worked = Worked::new(&doc);
    assert_eq!(worked.number_at(&res, &shape_sheet(), &CellAddr::direct("LineWeight")), Some(0.25));
    let found = res.resolve(&shape_sheet(), &user("Name")).unwrap();
    assert_eq!(worked.text_of(&shape_sheet(), &user("Name"), &found).as_deref(), Some("kept words"));
    let key = SectionKey::new("Geometry", Some(0));
    let rows = res.effective_rows(&shape_sheet(), &key).unwrap();
    let (geom, _) = worked.geom_rows(&shape_sheet(), &key, &rows);
    assert!(matches!(geom.as_slice(), [GeomRow::LineTo { x, .. }] if *x == 1.5), "{geom:?}");
}
