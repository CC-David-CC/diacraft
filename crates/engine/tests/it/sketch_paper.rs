//! The Sketch Paper background design (and the paper's half; `docs/editing-commands.md`, "Page designs"). A warm
//! off-white sheet with 140 faint fibres and 160 fine specks, drawn by code from a fixed seed, in three shapes. Its shapes hold `SketchEnabled` 0 of their own, so neither a theme nor the
//! drawing's styles sketch the texture. Through `Session::execute`, as the control channel, the CLI and MCP call it.

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Owner, Resolver, Shape, ShapeType, SheetRef, Value, WriteOrigin};
use diacraft_engine::{EngineError, Session};
use diacraft_render::{Renderer, View};
use serde_json::json;

use crate::native_common::Dir;
use crate::{blank_session, run, snapshot};

const ID: &str = "sketch-paper";
const PAPER: &str = "#efe9dc";
const FIBRE: &str = "#d9cfbc";
/// One logical unit of the 400 by 300 design page on Letter landscape (11 by 8.5 inches): `MIN(11/400, 8.5/300)`.
const UNIT: f64 = 0.0275;
const PPI: f64 = 150.0;

fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

fn apply(s: &mut Session, design: &str, page: u32) -> u32 {
    let said = run(s, "page.design_background", json!({"design": design, "page": page}));
    u32::try_from(said["background_page"].as_u64().unwrap_or_else(|| panic!("no background_page in {said}"))).unwrap()
}

/// What `User.DiaCraftDecor` of a shape says.
fn mark(shape: &Shape) -> String {
    shape
        .sheet
        .sections
        .iter()
        .find(|s| s.name.as_str() == "User")
        .and_then(|s| s.rows.iter().find(|r| r.name.as_deref() == Some("DiaCraftDecor")))
        .and_then(|r| r.cells.get("Value"))
        .and_then(|c| c.value.as_ref())
        .map_or_else(String::new, |v| v.text().to_owned())
}

/// The design's group on a design page, and its members in drawing order.
fn group_of(s: &Session, back: u32) -> (Shape, Vec<Shape>) {
    let shapes = &doc(s).page(back).unwrap().shapes;
    assert_eq!(shapes.iter().count(), 1, "one group on page {back}");
    let group = shapes.iter().next().unwrap().as_ref().clone();
    assert_eq!(group.kind, ShapeType::Group);
    let members = group.children.iter().map(|m| m.as_ref().clone()).collect();
    (group, members)
}

/// The ground, the fibres and the specks.
fn three(s: &Session, back: u32) -> [Shape; 3] {
    let (_, members) = group_of(s, back);
    let marks: Vec<String> = members.iter().map(mark).collect();
    assert_eq!(marks, [format!("ground:background:{ID}"), format!("background:{ID}"), format!("background:{ID}")], "ground, fibres, specks");
    members.try_into().unwrap()
}

fn number(shape: &Shape, name: &str) -> f64 {
    shape
        .sheet
        .cell(name)
        .and_then(|c| c.value.as_ref())
        .and_then(Value::number)
        .unwrap_or_else(|| panic!("shape {} has no number in {name}", shape.id))
}

fn text(shape: &Shape, name: &str) -> String {
    shape.sheet.cell(name).and_then(|c| c.value.as_ref()).map_or_else(String::new, |v| v.text().to_lowercase())
}

/// The `Geometry` sections of a shape, each a list of rows: the type and the cells' numbers and formulas.
type Rows = Vec<(String, Vec<(String, f64, String)>)>;

fn geometry(shape: &Shape) -> Vec<Rows> {
    shape
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Geometry")
        .map(|section| {
            section
                .rows
                .iter()
                .map(|row| {
                    let cells = row
                        .cells
                        .iter()
                        .map(|(name, cell)| {
                            let n = cell.value.as_ref().and_then(Value::number).unwrap();
                            (name.as_str().to_owned(), n, cell.formula.text().unwrap_or_default().to_owned())
                        })
                        .collect();
                    (row.row_type.as_deref().unwrap_or_default().to_owned(), cells)
                })
                .collect()
        })
        .collect()
}

fn cell_of(row: &[(String, f64, String)], name: &str) -> f64 {
    row.iter().find(|(n, ..)| n == name).unwrap_or_else(|| panic!("no {name} in {row:?}")).1
}

#[test]
fn hd_v12_the_backgrounds_gallery_holds_25_designs_and_the_last_is_the_sketch_paper() {
    let mut s = Session::isolated();
    let said = run(&mut s, "page.designs", json!({}));
    let list = said["backgrounds"].as_array().unwrap();
    assert_eq!(list.len(), 25);
    let last = &list[24];
    assert_eq!((last["id"].as_str(), last["name"].as_str()), (Some(ID), Some("Sketch Paper")), "{last}");
    assert_eq!(last["inks"], json!(["#EFE9DC", "#D9CFBC"]));
    // It was drawn from no design board, so it names none.
    assert_eq!((&last["board"], &last["row"], &last["column"]), (&json!(null), &json!(null), &json!(null)), "{last}");
    assert_eq!(list[23]["id"], "tidal-fold", "the 24 board designs keep their places");
    assert_eq!(said["borders"].as_array().unwrap().len(), 24, "the borders are not changed");
}

#[test]
fn hd_v12_the_paper_is_a_ground_140_fibres_in_one_section_and_160_specks() {
    let mut s = blank_session();
    let before = snapshot(&s).undo_steps;
    let back = apply(&mut s, ID, 1);
    assert_eq!(snapshot(&s).undo_steps, before + 1, "one undo step");
    let [ground, fibres, specks] = three(&s, back);

    assert_eq!((number(&ground, "FillPattern"), text(&ground, "FillForegnd")), (1.0, PAPER.to_owned()), "a solid warm paper ground");
    assert_eq!(number(&ground, "LinePattern"), 0.0);

    // The fibres: one section of 280 rows, a move and an arc for each, drawn as lines only.
    let sections = geometry(&fibres);
    assert_eq!(sections.len(), 1, "one Geometry section");
    let rows = &sections[0];
    assert_eq!(rows.len(), 280);
    for pair in rows.chunks(2) {
        assert_eq!((pair[0].0.as_str(), pair[1].0.as_str()), ("MoveTo", "ArcTo"));
    }
    assert_eq!((number(&fibres, "FillPattern"), number(&fibres, "LinePattern")), (0.0, 1.0), "no fill");
    assert_eq!(text(&fibres, "LineColor"), FIBRE);
    assert!((number(&fibres, "LineColorTrans") - 0.4).abs() < 1.0e-9);
    assert!((number(&fibres, "LineWeight") - 0.35 * UNIT).abs() < 1.0e-9, "{}", number(&fibres, "LineWeight"));

    // The specks: 160 `Ellipse` rows, one to a section (a section with an ellipse holds no other row), filled and not stroked.
    let sections = geometry(&specks);
    assert_eq!(sections.len(), 160);
    for rows in &sections {
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].0, "Ellipse");
    }
    assert_eq!((number(&specks, "FillPattern"), number(&specks, "LinePattern")), (1.0, 0.0), "no line");
    assert_eq!(text(&specks, "FillForegnd"), FIBRE);
    assert!((number(&specks, "FillForegndTrans") - 0.25).abs() < 1.0e-9);
}

#[test]
fn the_fibres_are_3_to_9_units_long_curve_by_a_fifth_at_most_and_lie_all_over_the_page() {
    let mut s = blank_session();
    let back = apply(&mut s, ID, 1);
    let [_, fibres, specks] = three(&s, back);
    let (width, height) = (11.0, 8.5);
    let mut quarters = [0_usize; 4];
    let quarter = |x: f64, y: f64| usize::from(x > width / 2.0) + 2 * usize::from(y > height / 2.0);
    let (mut lengths, mut bows, mut ways) = (Vec::new(), Vec::new(), [false; 4]);
    for pair in geometry(&fibres)[0].chunks(2) {
        let (move_to, arc) = (&pair[0].1, &pair[1].1);
        let from = (cell_of(move_to, "X"), cell_of(move_to, "Y"));
        let to = (cell_of(arc, "X"), cell_of(arc, "Y"));
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let length = dx.hypot(dy) / UNIT;
        let bow = cell_of(arc, "A") / UNIT;
        assert!((2.99..=9.01).contains(&length), "a fibre {length} units long");
        assert!(bow.abs() <= length / 5.0 + 0.01, "bowed {bow} units on a length of {length}");
        for p in [from, to] {
            assert!((0.0..=width).contains(&p.0) && (0.0..=height).contains(&p.1), "an end off the page: {p:?}");
        }
        quarters[quarter((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0)] += 1;
        ways[usize::from(dx > 0.0) + 2 * usize::from(dy > 0.0)] = true;
        lengths.push(length);
        bows.push(bow);
    }
    assert!(quarters.iter().all(|n| *n >= 20), "evenly scattered: {quarters:?}");
    assert_eq!(ways, [true; 4], "fibres lie at every angle");
    assert!(lengths.iter().any(|l| *l < 4.0) && lengths.iter().any(|l| *l > 8.0), "lengths spread from 3 to 9");
    assert!(bows.iter().any(|b| *b > 0.2) && bows.iter().any(|b| *b < -0.2), "curved to both sides");

    let mut quarters = [0_usize; 4];
    let mut radii = Vec::new();
    let mut places = std::collections::BTreeSet::new();
    for rows in geometry(&specks) {
        let row = &rows[0].1;
        let (x, y) = (cell_of(row, "X"), cell_of(row, "Y"));
        let radius = (cell_of(row, "A") - x) / UNIT;
        assert!((0.249..=0.601).contains(&radius), "a speck of radius {radius}");
        assert!((cell_of(row, "B") - y).abs() < 1.0e-9 && (cell_of(row, "C") - x).abs() < 1.0e-9, "its axes lie along the page's: {row:?}");
        assert!(((cell_of(row, "D") - y) / UNIT - radius).abs() < 1.0e-6, "a circle: {row:?}");
        assert!((0.0..=width).contains(&x) && (0.0..=height).contains(&y));
        quarters[quarter(x, y)] += 1;
        radii.push(radius);
        places.insert(((x * 1.0e6) as i64, (y * 1.0e6) as i64));
    }
    assert!(quarters.iter().all(|n| *n >= 25), "evenly scattered: {quarters:?}");
    assert!(radii.iter().any(|r| *r < 0.3) && radii.iter().any(|r| *r > 0.55), "radii spread from 0.25 to 0.6");
    assert_eq!(places.len(), 160, "no two specks in one place");
}

#[test]
fn every_length_of_the_paper_follows_the_page() {
    let mut s = blank_session();
    let back = apply(&mut s, ID, 1);
    for shape in three(&s, back) {
        for (rows, row_type_cells) in geometry(&shape).into_iter().enumerate() {
            for (row_type, cells) in row_type_cells {
                for (name, _, formula) in cells {
                    assert!(
                        formula.contains("Width") || formula.contains("Height") || formula.contains("ThePage!") || formula.is_empty(),
                        "shape {} section {rows} {row_type} {name}: {formula}",
                        shape.id
                    );
                }
            }
        }
    }
    // A new page size draws the paper again: a fibre's end stays at the same share of the width and its length grows with the unit.
    let [_, fibres, _] = three(&s, back);
    let before = geometry(&fibres)[0][0].1.clone();
    run(&mut s, "page.size", json!({"width": 22.0, "height": 17.0, "page": 1}));
    let [_, fibres, specks] = three(&s, back);
    let after = geometry(&fibres)[0][0].1.clone();
    assert!((cell_of(&after, "X") - 2.0 * cell_of(&before, "X")).abs() < 1.0e-6, "{before:?} {after:?}");
    assert!((number(&fibres, "LineWeight") - 2.0 * 0.35 * UNIT).abs() < 1.0e-9);
    let speck = &geometry(&specks)[0][0].1;
    let radius = (cell_of(speck, "A") - cell_of(speck, "X")) / (2.0 * UNIT);
    assert!((0.249..=0.601).contains(&radius), "the unit doubled: {radius}");
}

#[test]
fn hd_v12_a_second_application_and_another_page_make_the_same_cells() {
    let mut s = blank_session();
    let back = apply(&mut s, ID, 1);
    let first = three(&s, back).map(|shape| shape.sheet);
    apply(&mut s, "brackish-lintel", 1);
    let back = apply(&mut s, ID, 1);
    assert_eq!(three(&s, back).map(|shape| shape.sheet), first, "the same paper after the second application");
    let second = u32::try_from(run(&mut s, "page.add", json!({}))["id"].as_u64().unwrap()).unwrap();
    let other = apply(&mut s, ID, second);
    assert_ne!(other, back);
    assert_eq!(three(&s, other).map(|shape| shape.sheet), first, "the same paper on another page of the same size");
    let mut again = blank_session();
    let back = apply(&mut again, ID, 1);
    assert_eq!(three(&again, back).map(|shape| shape.sheet), first, "and in another drawing");
}

/// The `SketchEnabled` a shape holds of its own.
fn own_sketch(shape: &Shape) -> Option<String> {
    shape.sheet.cell("SketchEnabled").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

/// The `SketchEnabled` that reaches a shape of a page.
fn sketch_that_reaches(s: &Session, page: u32, id: u32) -> Option<f64> {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(page), id)?;
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::direct("SketchEnabled"))?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(Value::number)
}

/// Writes the cells of the sketch on the root style, which is what the drawing's switch does.
fn sketch_the_root_style(s: &mut Session) {
    s.edit("test: the root style sketches", |d: &mut Document| {
        for (name, value) in [("SketchEnabled", "1"), ("SketchAmount", "25"), ("SketchLineChange", "1"), ("SketchFillChange", "1")] {
            let cell = Cell::constant(Value::from_text(value));
            d.write_cell(&SheetRef::Style(0), &CellAddr::direct(name), CellEdit::Cell(cell), WriteOrigin::Drawing)
                .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })?;
        }
        Ok(())
    })
    .unwrap();
}

fn pixels(s: &Session, page: u32) -> Vec<u8> {
    let d = doc(s);
    let view = View::fit_page(d, page, PPI).unwrap();
    let mut renderer = Renderer::new();
    renderer.render(d, page, &view).rgba_premul
}

#[test]
fn hd_v6_every_shape_of_the_paper_holds_sketch_enabled_0_and_the_styles_leave_it_plain() {
    let mut s = blank_session();
    crate::edit::drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let back = apply(&mut s, ID, 1);
    let (group, members) = group_of(&s, back);
    for shape in std::iter::once(&group).chain(&members) {
        assert_eq!(own_sketch(shape).as_deref(), Some("0"), "{}: its own 0", mark(shape));
    }
    let (paper_before, page_before) = (pixels(&s, back), pixels(&s, 1));
    sketch_the_root_style(&mut s);
    for shape in std::iter::once(&group).chain(&members) {
        assert_eq!(sketch_that_reaches(&s, back, shape.id), Some(0.0), "{}: the style does not reach it", mark(shape));
    }
    assert!(pixels(&s, back) == paper_before, "the paper is drawn plain");
    // The check of the instrument: a shape that holds no sketch cell does follow the style.
    assert!(pixels(&s, 1) != page_before, "the rectangle over the paper is sketched");
}

#[test]
fn a_drawing_with_sketch_paper_comes_back_from_a_diacraft_drawing_and_a_vsdx_one() {
    for name in ["paper.diacraft", "paper.vsdx"] {
        let dir = Dir::new();
        let mut s = blank_session();
        let back = apply(&mut s, ID, 1);
        let before = three(&s, back).map(|shape| (geometry(&shape), own_sketch(&shape)));
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": dir.path(name) }));
        let first = doc(&again).first_foreground_page().unwrap().id;
        let reopened = doc(&again).page(first).unwrap().back_page.unwrap_or_else(|| panic!("{name}: no background"));
        assert_eq!(diacraft_engine::draw::decor::shown(doc(&again), first).background.as_deref(), Some(ID), "{name}");
        let after = three(&again, reopened).map(|shape| (geometry(&shape), own_sketch(&shape)));
        for (was, is) in before.iter().zip(&after) {
            assert_eq!(is.1, was.1, "{name}: SketchEnabled is kept");
            assert_eq!(is.0.len(), was.0.len(), "{name}: the sections");
            for (a, b) in was.0.iter().flatten().zip(is.0.iter().flatten()) {
                assert_eq!(a.0, b.0, "{name}: the row types");
                for (x, y) in a.1.iter().zip(&b.1) {
                    assert!(x.0 == y.0 && (x.1 - y.1).abs() < 1.0e-9, "{name}: {x:?} {y:?}");
                }
            }
        }
    }
}
