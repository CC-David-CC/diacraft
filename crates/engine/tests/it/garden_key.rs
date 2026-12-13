//! The Planting Key (and "The planting key" of the garden and panel design): one entry for each variety of
//! the page with a picture of its crop, built again after an edit that changes a plant, in the step of the edit.
//!
//! The key reads the plants of its page through the garden rules (`draw::garden::varieties_of`), and the rules run on the same edits. The plants are synthetic: DiaCraft's own artwork
//! test files hold one crop each, and what is tested here is what the key does with any plant.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_doc::{
    Cell, CellAddr, CellName, Document, Links, Master, Owner, Resolver, Row, RowKey, Section, Shape, ShapeList, ShapeRef, ShapeType, Sheet, SheetRef,
    Text, TextPart, Value as DocValue,
};
use diacraft_engine::Session;
use diacraft_engine::draw::garden::MAX_VARIETIES;
use diacraft_geom::Polyline;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::{run, snapshot};

// ----------------------------------------------------------------------------------------------------------------- plants

/// The master of the Planting Key tile in Garden Planning, whose drop builds the key.
const KEY_MASTER: &str = "garden-planning.planting-key";
const RED: &str = "#cc2233";
const GREEN: &str = "#228833";
const ORANGE: &str = "#ee8811";
const TINT_A: [u8; 3] = [112, 146, 86];
const TINT_B: [u8; 3] = [150, 60, 40];

/// A cell holding `text` as a constant, with no unit.
fn constant(text: &str) -> Cell {
    Cell::constant(DocValue::from_text(text))
}

fn text_value(text: &str) -> Cell {
    Cell::constant(DocValue::from_text(text)).with_unit("STR")
}

fn num(n: f64) -> Cell {
    Cell::constant(DocValue::from_text(&format!("{n}")))
}

fn len(n: f64) -> Cell {
    num(n).with_unit("IN")
}

fn cells(list: Vec<(&str, Cell)>) -> diacraft_doc::Cells {
    list.into_iter().map(|(name, cell)| (CellName::new(name), cell)).collect()
}

fn named_row(name: &str, list: Vec<(&str, Cell)>) -> Arc<Row> {
    Arc::new(Row { name: Some(Arc::from(name)), cells: cells(list), ..Row::default() })
}

fn ix_row(ix: u32, row_type: &str, list: Vec<(&str, Cell)>) -> Arc<Row> {
    Arc::new(Row { ix: Some(ix), row_type: Some(Arc::from(row_type)), cells: cells(list), ..Row::default() })
}

/// An outline in shares of the shape's box: the points, closed by going back to the first.
type Ring = Vec<(f64, f64)>;

fn square(x0: f64, y0: f64, x1: f64, y1: f64) -> Ring {
    vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
}

/// A geometry section in the compact form of the artwork, for a member of `w` by `h`: a `RelMoveTo` and one `PolylineTo` whose points are shares of the box.
fn art_section(ix: u32, ring: &Ring, (w, h): (f64, f64)) -> Arc<Section> {
    let first = ring[0];
    let mut a = String::from("POLYLINE(0,0");
    for p in &ring[1..] {
        a.push_str(&format!(",{},{}", p.0, p.1));
    }
    a.push(')');
    let share = |side: &str, k: f64, size: f64| Cell::with_formula(&format!("{side}*{k}"), Some(DocValue::from_text(&format!("{}", k * size))));
    let mut section =
        Section { cells: cells(vec![("NoFill", num(0.0)), ("NoLine", num(1.0)), ("NoShow", num(0.0))]), ..Section::new("Geometry", Some(ix)) };
    section.append_row(ix_row(1, "RelMoveTo", vec![("X", num(first.0)), ("Y", num(first.1))]));
    section.append_row(ix_row(
        2,
        "PolylineTo",
        vec![
            ("X", share("Width", first.0, w)),
            ("Y", share("Height", first.1, h)),
            ("A", Cell::constant(DocValue::from_text(&a)).with_unit("POLYLINE")),
        ],
    ));
    Arc::new(section)
}

/// The cells of a member of `w` by `h` inches whose centre is at (`x`, `y`) of its group's frame.
fn member_cells(x: f64, y: f64, w: f64, h: f64) -> Vec<(&'static str, Cell)> {
    vec![("PinX", len(x)), ("PinY", len(y)), ("Width", len(w)), ("Height", len(h)), ("LocPinX", len(w * 0.5)), ("LocPinY", len(h * 0.5))]
}

fn shape_of(id: u32, name: &str, list: Vec<(&str, Cell)>, sections: Vec<Arc<Section>>, text: Option<&str>) -> Shape {
    let sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, cells: cells(list), sections, ..Sheet::default() };
    let text = text.map(|t| Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(t))], ..Default::default() }));
    let name: Arc<str> = Arc::from(name);
    Shape { kind: ShapeType::Shape, name: Some(Arc::clone(&name)), name_u: Some(name), sheet: Arc::new(sheet), text, ..Shape::new(id) }
}

/// One area of one colour: its colour, the box it is drawn in (centre and size, in inches of the plant's own frame) and its outlines.
struct Area {
    fill: Cell,
    frame: (f64, f64, f64, f64),
    rings: Vec<Ring>,
}

fn area(fill: &str, rings: Vec<Ring>) -> Area {
    Area { fill: constant(fill), frame: (0.5, 0.7, 0.6, 0.6), rings }
}

struct Plant {
    variety: String,
    spacing: f64,
    sown: Option<String>,
    germ: (String, String),
    tint: [u8; 3],
    art: Vec<Area>,
}

fn plant(variety: &str, art: Vec<Area>) -> Plant {
    Plant {
        variety: variety.to_owned(),
        spacing: 6.0,
        sown: Some("2027-05-01".to_owned()),
        germ: ("7".to_owned(), "10".to_owned()),
        tint: TINT_A,
        art,
    }
}

fn two_colours() -> Vec<Area> {
    vec![area(RED, vec![square(0.0, 0.0, 1.0, 1.0)]), area(GREEN, vec![vec![(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)]])]
}

fn hex(tint: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", tint[0], tint[1], tint[2])
}

/// The user rows and the Shape Data of a plant.
fn plant_sections(p: &Plant) -> Vec<Arc<Section>> {
    let mut user = Section::new("User", None);
    user.append_row(named_row("DiaCraftPart", vec![("Value", text_value("plant"))]));
    user.append_row(named_row("Block", vec![("Value", num(0.0))]));
    user.append_row(named_row("Tint", vec![("Value", constant(&hex(p.tint)))]));
    let mut data = Section::new("Property", None);
    let row = |label: &str, kind: u32, value: Cell| vec![("Label", text_value(label)), ("Type", num(f64::from(kind))), ("Value", value)];
    data.append_row(named_row("Variety", row("Variety", 0, text_value(&p.variety))));
    data.append_row(named_row("Spacing", row("Spacing", 2, len(p.spacing))));
    let sown = match &p.sown {
        Some(day) => Cell::constant(DocValue::from_text(&format!("{day}T00:00:00"))).with_unit("DATE"),
        None => num(0.0),
    };
    data.append_row(named_row("Sown", row("Sowing date", 5, sown)));
    data.append_row(named_row("GermMin", row("Germination from (days)", 2, constant(&p.germ.0))));
    data.append_row(named_row("GermMax", row("Germination to (days)", 2, constant(&p.germ.1))));
    vec![Arc::new(user), Arc::new(data)]
}

/// The members of a plant: the footprint behind, one member for each area of one colour, and the dates in front.
fn plant_members(id: u32, p: &Plant) -> Vec<Arc<Shape>> {
    let ellipse = {
        let mut s =
            Section { cells: cells(vec![("NoFill", num(1.0)), ("NoLine", num(0.0)), ("NoShow", num(0.0))]), ..Section::new("Geometry", Some(0)) };
        s.append_row(ix_row(
            1,
            "Ellipse",
            vec![("X", len(0.5)), ("Y", len(0.5)), ("A", len(1.0)), ("B", len(0.5)), ("C", len(0.5)), ("D", len(1.0))],
        ));
        Arc::new(s)
    };
    let mut list = member_cells(0.5, 0.5, 1.0, 1.0);
    list.extend([("FillPattern", num(0.0)), ("LinePattern", num(2.0))]);
    let mut members = vec![Arc::new(shape_of(id + 1, "Footprint", list, vec![ellipse], None))];
    for (n, a) in p.art.iter().enumerate() {
        let n = u32::try_from(n).unwrap();
        let (x, y, w, h) = a.frame;
        let mut list = member_cells(x, y, w, h);
        list.extend([("FillPattern", num(1.0)), ("LinePattern", num(0.0)), ("FillForegnd", a.fill.clone())]);
        let sections = a.rings.iter().enumerate().map(|(k, r)| art_section(u32::try_from(k).unwrap(), r, (w, h))).collect();
        members.push(Arc::new(shape_of(id + 2 + n, &format!("Art {}", n + 1), list, sections, None)));
    }
    let dates = {
        let mut s =
            Section { cells: cells(vec![("NoFill", num(1.0)), ("NoLine", num(1.0)), ("NoShow", num(0.0))]), ..Section::new("Geometry", Some(0)) };
        for (k, (t, x, y)) in
            [("RelMoveTo", 0.0, 0.0), ("RelLineTo", 1.0, 0.0), ("RelLineTo", 1.0, 1.0), ("RelLineTo", 0.0, 1.0), ("RelLineTo", 0.0, 0.0)]
                .into_iter()
                .enumerate()
        {
            s.append_row(ix_row(u32::try_from(k + 1).unwrap(), t, vec![("X", num(x)), ("Y", num(y))]));
        }
        Arc::new(s)
    };
    let last = id + 2 + u32::try_from(p.art.len()).unwrap();
    members.push(Arc::new(shape_of(last, "Dates", member_cells(0.5, 0.2, 1.0, 0.4), vec![dates], Some("May 8–11"))));
    members
}

/// A plant as a local group on the page, centred at (`x`, `y`): the ids `id`, `id + 1`, ...
fn plant_shape(id: u32, (x, y): (f64, f64), p: &Plant) -> Shape {
    let mut list = member_cells(x, y, 1.0, 1.0);
    list.extend([("FillPattern", num(0.0)), ("LinePattern", num(0.0)), ("LockAspect", num(1.0)), ("LockRotate", num(1.0))]);
    let sheet = Sheet { cells: cells(list), sections: plant_sections(p), ..Sheet::default() };
    let name: Arc<str> = Arc::from(format!("Plant.{id}").as_str());
    Shape {
        kind: ShapeType::Group,
        name: Some(Arc::clone(&name)),
        name_u: Some(name),
        sheet: Arc::new(sheet),
        children: ShapeList::from_vec(plant_members(id, p)),
        ..Shape::new(id)
    }
}

/// The plants placed in a row of the page, with ids 100, 200, ...: far apart enough for their members.
fn shapes_of(plants: &[Plant]) -> Vec<Shape> {
    plants
        .iter()
        .enumerate()
        .map(|(k, p)| {
            let k = u32::try_from(k).unwrap();
            plant_shape(100 * (k + 1), (1.0 + 0.1 * f64::from(k % 40), 1.0 + 0.1 * f64::from(k / 40)), p)
        })
        .collect()
}

fn session_with(shapes: Vec<Shape>) -> Session {
    let mut doc: Document = diacraft_engine::snap::blank_drawing();
    let page = doc.pages.get_mut(0).map(Arc::make_mut).unwrap();
    for shape in shapes {
        page.push_shape(Arc::new(shape));
    }
    Session::with_test_document(doc).unwrap()
}

fn cell_text(res: &Resolver<'_>, at: &ShapeRef, section: &str, row: &str) -> Option<String> {
    let addr = CellAddr::in_row(section, None, RowKey::name(row), "Value");
    let cell = res.resolve(&SheetRef::Shape(at.clone()), &addr)?.value.cell?;
    Some(cell.value.as_ref()?.text().to_owned())
}

/// The `User.Tint` of the shape `id` of page 1, as a lower-case `#rrggbb`.
fn tint_of(s: &mut Session, id: u32) -> String {
    let answer = run(s, "sheet.cell", json!({"id": id, "page": 1, "cell": "User.Tint"}));
    answer["value"].as_str().unwrap_or_else(|| panic!("no colour: {answer}")).to_lowercase()
}

// ----------------------------------------------------------------------------------------------------------------- reading the key

fn drop_key(s: &mut Session, x: f64, y: f64) -> u32 {
    let dropped = run(s, "shape.drop", json!({"master": KEY_MASTER, "page": 1, "x": x, "y": y}));
    assert_eq!(dropped["built"], "planting-key", "{dropped}");
    u32::try_from(dropped["id"].as_u64().unwrap()).unwrap()
}

fn page_shape(s: &Session, id: u32) -> Arc<Shape> {
    let doc = s.document().unwrap();
    doc.page(1).unwrap().shapes.iter().find(|sh| sh.id == id).cloned().unwrap_or_else(|| panic!("no shape {id}"))
}

fn n(shape: &Shape, cell: &str) -> f64 {
    shape.sheet.cell(cell).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.0)
}

/// Whether the shape holds a finite number in `cell`; a missing cell fails rather than reads as zero.
fn finite(shape: &Shape, cell: &str) -> bool {
    shape.sheet.cell(cell).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).is_some_and(f64::is_finite)
}

fn value_of(shape: &Shape, cell: &str) -> Option<String> {
    shape.sheet.cell(cell).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

fn words(shape: &Shape) -> String {
    shape
        .text
        .as_ref()
        .map_or_else(String::new, |t| t.parts.iter().filter_map(|p| if let TextPart::Chars(c) = p { Some(c.as_ref()) } else { None }).collect())
}

/// The members of the key, but its frame.
fn members(key: &Shape) -> Vec<Arc<Shape>> {
    key.children.iter().skip(1).cloned().collect()
}

/// The text boxes of the key, from the top.
fn entries(key: &Shape) -> Vec<Arc<Shape>> {
    members(key).into_iter().filter(|m| words(m).chars().count() > 1).collect()
}

/// The members of the picture of the entry whose middle is at height `cy` of the key's frame.
fn picture_at(key: &Shape, cy: f64) -> Vec<Arc<Shape>> {
    let k = n(key, "Width") / 2.5;
    let in_picture = |m: &Arc<Shape>| words(m).chars().count() <= 1 && (n(m, "PinY") - cy).abs() < 0.01 * k && n(m, "PinX") < 0.55 * k;
    members(key).into_iter().filter(in_picture).collect()
}

/// The rows' points of a picture member's section, from its `PolylineTo`, as shares of the member's box.
fn outline(shape: &Shape, section: usize) -> Vec<(f64, f64)> {
    let geometry: Vec<&Arc<Section>> = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").collect();
    let rows = &geometry[section].rows;
    let first = rows.iter().find(|r| r.row_type.as_deref() == Some("RelMoveTo")).expect("a RelMoveTo");
    let line = rows.iter().find(|r| r.row_type.as_deref() == Some("PolylineTo")).expect("a PolylineTo");
    let at = |r: &Row, c: &str| r.cells.get(c).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap();
    let a = line.cells.get("A").and_then(|c| c.value.as_ref()).unwrap().text();
    let poly = Polyline::from_text(a).unwrap_or_else(|e| panic!("{a}: {e:?}"));
    assert!(poly.x_is_share && poly.y_is_share, "points are shares of the box");
    let mut out = vec![(at(first, "X"), at(first, "Y"))];
    out.extend(poly.points);
    // The end of the row, in the member's own units.
    out.push((at(line, "X") / n(shape, "Width"), at(line, "Y") / n(shape, "Height")));
    out
}

fn near(a: &[(f64, f64)], b: &[(f64, f64)]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| (p.0 - q.0).abs() < 2e-4 && (p.1 - q.1).abs() < 2e-4)
}

// ----------------------------------------------------------------------------------------------------------------- the tests

/// The `Style` and the colour, in lower case, of the characters of an entry's name: its first character row.
fn name_style(entry: &Shape) -> (String, String) {
    let rows = &entry.sheet.sections.iter().find(|s| s.name.as_str() == "Character").unwrap().rows;
    let get = |c: &str| rows[0].cells.get(c).and_then(|c| c.value.as_ref()).map(|v| v.text().to_lowercase()).unwrap();
    (get("Style"), get("Color"))
}

fn radish_and_lettuce() -> Session {
    let radish = plant("Cherry Bell Radish", two_colours());
    let mut lettuce = plant("Bibb Lettuce", vec![area(ORANGE, vec![square(0.0, 0.25, 1.0, 0.75)])]);
    lettuce.spacing = 12.0;
    lettuce.germ = ("7".to_owned(), "18".to_owned());
    lettuce.tint = TINT_B;
    let again = plant("Cherry Bell Radish", two_colours());
    session_with(shapes_of(&[radish, lettuce, again]))
}

#[test]
fn the_key_has_one_entry_for_each_variety_with_its_picture() {
    let mut s = radish_and_lettuce();
    let id = drop_key(&mut s, 8.0, 6.0);
    let key = page_shape(&s, id);

    // The size: two entries of 0.6 inch, 2.5 inches wide, and the drop point is its centre.
    assert!((n(&key, "Width") - 2.5).abs() < 1e-9, "{}", n(&key, "Width"));
    assert!((n(&key, "Height") - 1.2).abs() < 1e-9, "{}", n(&key, "Height"));
    assert!((n(&key, "PinX") - 8.0).abs() < 1e-9);
    assert!((n(&key, "PinY") - 6.6).abs() < 1e-9, "the pin is the top edge, so the key grows downward");
    assert_eq!(value_of(&key, "LockRotate").as_deref(), Some("1"));

    let said: Vec<String> = entries(&key).iter().map(|m| words(m)).collect();
    assert_eq!(said.len(), 2, "one entry for each variety, not for each plant: {said:?}");
    assert!(said[0].starts_with("Cherry Bell Radish"), "{said:?}");
    for part in ["6 in centers", "7–10 days", "sown May 1, 2027", "expected May 8–11"] {
        assert!(said[0].contains(part), "{part}: {said:?}");
    }
    assert!(said[1].starts_with("Bibb Lettuce"), "{said:?}");
    for part in ["12 in centers", "7–18 days", "expected May 8–19"] {
        assert!(said[1].contains(part), "{part}: {said:?}");
    }
    for entry in entries(&key) {
        assert_eq!(value_of(&entry, "LockTextEdit").as_deref(), Some("1"), "the words are the rule's");
    }

    // The name is bold in the variety's tint. The radish holds the files' default tint, so the rules gave its variety the first of the 12 colours (point 3). The lettuce
    // holds a tint of its own, which it keeps.
    let radish_tint = tint_of(&mut s, 100);
    assert_eq!(radish_tint, "#b22234");
    assert_ne!(radish_tint, hex(TINT_A), "not the files' default");
    let names: Vec<(String, String)> = entries(&key).iter().map(|entry| name_style(entry)).collect();
    assert_eq!(names, [("1".to_owned(), radish_tint), ("1".to_owned(), hex(TINT_B))]);

    // The radish's picture is its two areas, in its own art's colours and not in the tint, from the back to the front, in a box of 0.45 inch.
    let top = picture_at(&key, 0.9);
    let colours: Vec<Option<String>> = top.iter().map(|m| value_of(m, "FillForegnd").map(|c| c.to_lowercase())).collect();
    assert_eq!(colours, [Some(RED.to_owned()), Some(GREEN.to_owned())]);
    for m in &top {
        assert!((n(m, "Width") - 0.45).abs() < 1e-9 && (n(m, "Height") - 0.45).abs() < 1e-9);
        assert!((n(m, "PinX") - 0.3).abs() < 1e-9 && (n(m, "PinY") - 0.9).abs() < 1e-9, "{} {}", n(m, "PinX"), n(m, "PinY"));
        assert_eq!(value_of(m, "FillPattern").as_deref(), Some("1"));
        assert_eq!(value_of(m, "LinePattern").as_deref(), Some("0"));
    }
    assert!(near(&outline(&top[0], 0), &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)]), "{:?}", outline(&top[0], 0));
    assert!(near(&outline(&top[1], 0), &[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 0.0)]), "{:?}", outline(&top[1], 0));

    // The lettuce's art is wide and low: it keeps its shape in the box.
    let low = picture_at(&key, 0.3);
    assert_eq!(low.len(), 1);
    assert!(near(&outline(&low[0], 0), &[(0.0, 0.25), (1.0, 0.25), (1.0, 0.75), (0.0, 0.75), (0.0, 0.25)]), "{:?}", outline(&low[0], 0));

    // The footprint and the dates are no part of a picture, and the frame covers the whole key.
    assert_eq!(members(&key).len(), 2 + 1 + 1 + 1, "two pictures of 2 and 1 members, and a text for each");
    let frame = &key.children.iter().next().unwrap();
    assert!((n(frame, "Width") - 2.5).abs() < 1e-9 && (n(frame, "Height") - 1.2).abs() < 1e-9);
}

#[test]
fn the_key_follows_a_changed_date_spacing_and_name() {
    let mut s = radish_and_lettuce();
    let id = drop_key(&mut s, 8.0, 6.0);
    let before = snapshot(&s);

    run(&mut s, "shapedata.set", json!({"id": 100, "row": "Sown", "value": "2027-05-04"}));
    let key = page_shape(&s, id);
    let said = words(&entries(&key)[0]);
    assert!(said.contains("sown May 4, 2027") && said.contains("expected May 11–14"), "{said}");
    let lettuce = words(&entries(&key)[1]);
    assert!(lettuce.contains("expected May 8–19"), "the other variety keeps its window: {lettuce}");
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "one step with the edit");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo takes back the date and the key");
    run(&mut s, "edit.redo", json!({}));

    run(&mut s, "shapedata.set", json!({"id": 200, "row": "Spacing", "value": "15 cm"}));
    let said = words(&entries(&page_shape(&s, id))[1]);
    assert!(said.contains("15 cm centers"), "{said}");

    run(&mut s, "shapedata.set", json!({"id": 200, "row": "Variety", "value": "Little Gem"}));
    let said = words(&entries(&page_shape(&s, id))[1]);
    assert!(said.starts_with("Little Gem"), "{said}");

    // A plant that goes takes its entry with it, and a variety that has another plant keeps its entry.
    run(&mut s, "shape.delete", json!({"ids": [200]}));
    let key = page_shape(&s, id);
    assert_eq!(entries(&key).len(), 1);
    assert!((n(&key, "Height") - 0.6).abs() < 1e-9);
    run(&mut s, "shape.delete", json!({"ids": [100]}));
    assert_eq!(entries(&page_shape(&s, id)).len(), 1, "the other radish keeps the entry");
    run(&mut s, "shape.delete", json!({"ids": [300]}));
    let key = page_shape(&s, id);
    let said: Vec<String> = entries(&key).iter().map(|m| words(m)).collect();
    assert_eq!(said, ["No plants on this page"]);
}

#[test]
fn an_edit_that_leaves_what_the_key_says_writes_nothing_in_it() {
    let mut s = radish_and_lettuce();
    let id = drop_key(&mut s, 8.0, 6.0);
    let before = page_shape(&s, id);
    run(&mut s, "shape.move", json!({"ids": [100], "dx": 0.5, "dy": 0.25}));
    assert!(Arc::ptr_eq(&before, &page_shape(&s, id)), "a plant that moved says the same: the key is as it was");
    run(&mut s, "shape.drop", json!({"master": "square", "page": 1, "x": 2, "y": 7}));
    assert!(Arc::ptr_eq(&before, &page_shape(&s, id)), "a shape that is no plant is no business of the key");
}

#[test]
fn a_plant_brought_to_the_front_moves_its_entry() {
    let mut s = radish_and_lettuce();
    let id = drop_key(&mut s, 8.0, 6.0);
    // The first radish (100) goes in front of the lettuce and the other radish: the lettuce is now the first plant of the page.
    run(&mut s, "shape.order", json!({"ids": [100], "to": "front"}));
    let said: Vec<String> = entries(&page_shape(&s, id)).iter().map(|m| words(m)).collect();
    assert!(said[0].starts_with("Bibb Lettuce") && said[1].starts_with("Cherry Bell Radish"), "{said:?}");
}

/// A key reads the chunks of the page that an edit wrote, and a page of many shapes holds several: an edit far from the key still builds it.
#[test]
fn a_plant_among_hundreds_of_shapes_is_followed_wherever_it_is() {
    let filler = |id: u32| shape_of(id, "Box", member_cells(9.0, 7.0, 0.2, 0.2), Vec::new(), None);
    let mut shapes: Vec<Shape> = (1..=70).map(filler).collect();
    shapes.push(plant_shape(1_000, (2.0, 2.0), &plant("Carrot", two_colours())));
    shapes.extend((71..=200).map(filler));
    shapes.push(plant_shape(2_000, (3.0, 3.0), &plant("Beet", two_colours())));
    shapes.extend((201..=300).map(filler));
    let mut s = session_with(shapes);
    let id = drop_key(&mut s, 8.0, 6.0);
    let said =
        |s: &Session| entries(&page_shape(s, id)).iter().map(|m| words(m).split('\n').next().unwrap_or_default().to_owned()).collect::<Vec<_>>();
    assert_eq!(said(&s), ["Carrot", "Beet"]);
    run(&mut s, "shapedata.set", json!({"id": 1_000, "row": "Variety", "value": "Parsnip"}));
    assert_eq!(said(&s), ["Parsnip", "Beet"]);
    let before = page_shape(&s, id);
    run(&mut s, "shape.move", json!({"ids": [150], "dx": 0.5, "dy": 0.0}));
    run(&mut s, "shape.delete", json!({"ids": [5]}));
    assert!(Arc::ptr_eq(&before, &page_shape(&s, id)), "shapes that are no plant leave the key as it is");
    run(&mut s, "shape.delete", json!({"ids": [2_000]}));
    assert_eq!(said(&s), ["Parsnip"]);
}

#[test]
fn a_variety_whose_plant_has_no_art_gets_a_ring_with_its_letter() {
    let mut bare = plant("parsley", Vec::new());
    bare.tint = TINT_B;
    let mut s = session_with(shapes_of(&[bare]));
    let id = drop_key(&mut s, 8.0, 6.0);
    let key = page_shape(&s, id);
    let ring = picture_at(&key, 0.3);
    assert_eq!(ring.len(), 1, "one ring");
    let ring = &ring[0];
    assert_eq!(words(ring), "P", "the first letter of the name");
    assert!((n(ring, "Width") - 0.45).abs() < 1e-9 && (n(ring, "Height") - 0.45).abs() < 1e-9);
    assert_eq!(value_of(ring, "LineColor").map(|c| c.to_lowercase()), Some(hex(TINT_B)), "in the variety's tint");
    assert_eq!(value_of(ring, "LockTextEdit").as_deref(), Some("1"));
    let geometry = ring.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").unwrap();
    assert_eq!(geometry.rows.iter().filter_map(|r| r.row_type.as_deref()).collect::<Vec<_>>(), ["Ellipse"]);
    // The rest of the entry is as for any other variety.
    let said = words(&entries(&key)[0]);
    assert!(said.starts_with("parsley") && said.contains("6 in centers") && said.contains("expected May 8–11"), "{said}");
}

/// A plant as a stencil file holds it: a master of one group, its id 5, with its members.
fn plant_stencil(p: &Plant) -> Vec<u8> {
    let mut group = plant_shape(5, (0.5, 0.5), p);
    group.name = Some(Arc::from("Crop"));
    group.name_u = Some(Arc::from("Crop"));
    let mut doc: Document = diacraft_engine::snap::blank_drawing();
    let mut master = Master {
        id: 2,
        name: Some(Arc::from("Crop")),
        name_u: Some(Arc::from("Crop")),
        unique_id: Some(Arc::from("{0D0B0900-0000-4000-8000-000000000001}")),
        pattern_flags: None,
        rel_id: None,
        icon: None,
        sheet: Arc::new(Sheet::default()),
        shapes: ShapeList::from_vec(vec![Arc::new(group)]),
        connects: Default::default(),
        raw: Default::default(),
        passthrough: Default::default(),
        ext: Default::default(),
        part_name: None,
    };
    master.raw.push("BaseID", "{0D0B0900-0000-4000-8000-000000000001}");
    doc.add_master(master).unwrap();
    doc.title = "Test Crops".into();
    let options =
        diacraft_native::WriteOptions { kind: diacraft_native::Kind::Stencil, written_by: "DiaCraft test".to_owned(), ..Default::default() };
    diacraft_native::write(&doc, &diacraft_native::State::default(), None, &options).unwrap().bytes
}

struct Dir(PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-engine-gpkey-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_picture_comes_from_the_plant_when_the_master_is_missing() {
    let dir = Dir::new();
    let path = dir.0.join("crops.diacraft-stencil");
    std::fs::write(&path, plant_stencil(&plant("Cherry Bell Radish", two_colours()))).unwrap();
    let mut s = Session::with_test_document(diacraft_engine::snap::blank_drawing()).unwrap();
    let opened = run(&mut s, "stencil.open", json!({"path": path.to_str().unwrap()}));
    let master = opened["masters"][0]["id"].clone();
    let dropped = run(&mut s, "shape.drop", json!({"stencil": opened["id"], "master": master, "page": 1, "x": 3, "y": 3}));
    let plant_id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();

    // The plant's members hold no colour and no size of their own: they show their master's, and so does the key.
    let held = page_shape(&s, plant_id);
    assert!(held.children.iter().all(|m| m.sheet.cell("FillForegnd").is_none() && m.sheet.cell("Width").is_none()), "the cells are the master's");
    let id = drop_key(&mut s, 8.0, 6.0);
    let key = page_shape(&s, id);
    let colours: Vec<Option<String>> = picture_at(&key, 0.3).iter().map(|m| value_of(m, "FillForegnd").map(|c| c.to_lowercase())).collect();
    assert_eq!(colours, [Some(RED.to_owned()), Some(GREEN.to_owned())], "the master's art through the plant");

    // With the master gone, a plant that holds art of its own keeps it in the key.
    let mut stray = plant_shape(100, (2.0, 2.0), &plant("Beet", vec![area(ORANGE, vec![square(0.0, 0.0, 1.0, 1.0)])]));
    stray.master = Some(999);
    let mut s = session_with(vec![stray]);
    let id = drop_key(&mut s, 8.0, 6.0);
    let key = page_shape(&s, id);
    let colours: Vec<Option<String>> = picture_at(&key, 0.3).iter().map(|m| value_of(m, "FillForegnd").map(|c| c.to_lowercase())).collect();
    assert_eq!(colours, [Some(ORANGE.to_owned())]);

    // With the master gone and no art of its own, the entry is a ring with its letter.
    let mut bare = plant_shape(100, (2.0, 2.0), &plant("Cherry Bell Radish", Vec::new()));
    bare.master = Some(999);
    let mut s = session_with(vec![bare]);
    let id = drop_key(&mut s, 8.0, 6.0);
    let key = page_shape(&s, id);
    let ring = picture_at(&key, 0.3);
    assert_eq!(ring.len(), 1);
    assert_eq!(words(&ring[0]), "C");
}

#[test]
fn a_drop_over_too_many_varieties_says_so() {
    let plants: Vec<Plant> = (1..=66).map(|k| plant(&format!("Variety {k:02}"), Vec::new())).collect();
    let mut s = session_with(shapes_of(&plants));
    let dropped = run(&mut s, "shape.drop", json!({"master": KEY_MASTER, "page": 1, "x": 8, "y": 6}));
    let notes: Vec<&str> = dropped["follow_notes"].as_array().map_or_else(Vec::new, |a| a.iter().filter_map(Value::as_str).collect());
    // The rules and the key each stop at 64 varieties, and each says so (the design's "Limits and hostile input": a notice says when a limit stopped a rule).
    // A person is not told of "rules": the first note says what the plants past the 64th do not get.
    assert_eq!(
        notes,
        [
            "Only the first 64 varieties of a page share spacing, sowing date, germination days and colour.",
            "The Planting Key lists the first 64 of 66 varieties."
        ],
        "{dropped}"
    );
}

#[test]
fn a_page_of_too_many_keys_keeps_sixteen_up_to_date_and_says_so() {
    let mut s = session_with(shapes_of(&[plant("Carrot", Vec::new())]));
    let keys: Vec<u32> = (0..17).map(|k| drop_key(&mut s, 1.0 + 0.1 * f64::from(k), 6.0)).collect();
    let renamed = run(&mut s, "shapedata.set", json!({"id": 100, "row": "Variety", "value": "Beet"}));
    let notes: Vec<&str> = renamed["follow_notes"].as_array().map_or_else(Vec::new, |a| a.iter().filter_map(Value::as_str).collect());
    assert_eq!(notes, ["Only the first 16 Planting Keys of a page are kept up to date."], "{renamed}");
    assert!(words(&entries(&page_shape(&s, keys[15]))[0]).starts_with("Beet"));
    assert!(words(&entries(&page_shape(&s, keys[16]))[0]).starts_with("Carrot"));
}

/// The `ID` of the page's first top-level shape whose `row` of `section` holds `word`: an `.odg` gives shapes new `ID`s.
fn found(s: &Session, section: &str, row: &str, word: &str) -> u32 {
    let doc = s.document().unwrap();
    let res = Resolver::new(doc);
    let shapes = &doc.page(1).unwrap().shapes;
    let at = (0..u32::try_from(shapes.len()).unwrap())
        .find(|i| cell_text(&res, &ShapeRef::top(Owner::Page(1), *i), section, row).is_some_and(|t| t == word))
        .unwrap_or_else(|| panic!("no shape with {section}.{row} {word}"));
    shapes.get(usize::try_from(at).unwrap()).unwrap().id
}

#[test]
fn the_key_comes_back_from_a_save_and_still_follows_the_plants() {
    let dir = Dir::new();
    for name in ["garden.diacraft", "garden.vsdx", "garden.odg"] {
        let mut s = radish_and_lettuce();
        let id = drop_key(&mut s, 8.0, 6.0);
        let said: Vec<String> = entries(&page_shape(&s, id)).iter().map(|m| words(m)).collect();
        let path = dir.0.join(name).to_str().unwrap().to_owned();
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path": path}));
        let id = found(&s, "User", "DiaCraftPart", "planting-key");
        let key = page_shape(&s, id);
        assert_eq!(entries(&key).iter().map(|m| words(m)).collect::<Vec<_>>(), said, "{name}");
        assert_eq!(picture_at(&key, 0.9).len(), 2, "{name}: the pictures came back");
        let lettuce = found(&s, "Property", "Variety", "Bibb Lettuce");
        run(&mut s, "shapedata.set", json!({"id": lettuce, "row": "Variety", "value": "Little Gem"}));
        let key = page_shape(&s, id);
        assert!(words(&entries(&key)[1]).starts_with("Little Gem"), "{name}: the rule still builds it");
        assert_eq!(key.children.len(), 6, "{name}: and holds no member twice");
        assert_eq!(picture_at(&key, 0.9).len(), 2, "{name}: and the pictures are made from the plants as they came back");
    }
}

/// The height on the page of the key's top edge, which a key grows downward from.
fn top_of(key: &Shape) -> f64 {
    n(key, "PinY") - n(key, "LocPinY") + n(key, "Height")
}

/// An `.odg` holds the frame of a group as numbers, but for a centred pin, so the pin of a key is a number too, and a rebuild writes it with the height. The key then keeps its top
/// edge where it is, in a drawing that came back from the file.
#[test]
fn a_key_that_came_back_from_an_odg_grows_downward_from_its_top() {
    let dir = Dir::new();
    let mut s = radish_and_lettuce();
    let id = drop_key(&mut s, 8.0, 6.0);
    let left_of = |key: &Shape| n(key, "PinX") - n(key, "LocPinX");
    let was_top = top_of(&page_shape(&s, id));
    let was_left = left_of(&page_shape(&s, id));
    let path = dir.0.join("garden.odg").to_str().unwrap().to_owned();
    let saved = run(&mut s, "file.save_as", json!({"path": path}));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let id = found(&s, "User", "DiaCraftPart", "planting-key");
    let back = page_shape(&s, id);
    assert!((top_of(&back) - was_top).abs() < 1e-3 && (left_of(&back) - was_left).abs() < 1e-3, "it stands where it stood");
    assert!((n(&back, "Width") - 2.5).abs() < 1e-3 && (n(&back, "Height") - 1.2).abs() < 1e-3, "at its size");
    // One of the radishes becomes a carrot: three varieties.
    let radish = found(&s, "Property", "Variety", "Cherry Bell Radish");
    run(&mut s, "shapedata.set", json!({"id": radish, "row": "Variety", "value": "Carrot"}));
    let grown = page_shape(&s, id);
    assert!((n(&grown, "Height") - 1.8).abs() < 1e-3, "{}", n(&grown, "Height"));
    assert!((top_of(&grown) - was_top).abs() < 1e-3, "top {} and not {was_top}", top_of(&grown));
    assert!((left_of(&grown) - was_left).abs() < 1e-3, "left {} and not {was_left}", left_of(&grown));
    assert!((n(&grown, "LocPinY") - n(&grown, "Height")).abs() < 1e-9, "the pin is the top edge");
    // (An `.odg` renumbers the plants of this test, which have `ID`s of their own: that is the one class the save may name.)
    let classes = saved["checked"]["classes"].as_array().unwrap();
    assert!(classes.iter().all(|c| c["class"] == "shape-numbers"), "the save loses no formula: {saved}");
}

#[test]
fn a_key_a_person_resized_keeps_its_top_when_it_grows() {
    let mut s = radish_and_lettuce();
    let id = drop_key(&mut s, 8.0, 6.0);
    // The key is 2.5 wide and 1.2 high with its top at 6.6. Its lower-left corner is pulled down: the top stays at 6.6.
    run(&mut s, "shape.resize", json!({"id": id, "x": 6.75, "y": 4.6, "width": 2.5, "height": 2.0}));
    assert!((top_of(&page_shape(&s, id)) - 6.6).abs() < 1e-9, "{}", top_of(&page_shape(&s, id)));
    run(&mut s, "shapedata.set", json!({"id": 300, "row": "Variety", "value": "Carrot"}));
    let grown = page_shape(&s, id);
    assert!((n(&grown, "Height") - 1.8).abs() < 1e-9, "{}", n(&grown, "Height"));
    assert!((top_of(&grown) - 6.6).abs() < 1e-9, "{}", top_of(&grown));
}

#[test]
fn a_colour_that_is_a_formula_is_the_colour_it_works_out_to() {
    let mut a = area(RED, vec![square(0.0, 0.0, 1.0, 1.0)]);
    a.fill = Cell::with_formula("RGB(238,136,17)", None);
    let mut s = session_with(shapes_of(&[plant("Carrot", vec![a])]));
    let id = drop_key(&mut s, 8.0, 6.0);
    let key = page_shape(&s, id);
    assert_eq!(value_of(&picture_at(&key, 0.3)[0], "FillForegnd").map(|c| c.to_lowercase()), Some(ORANGE.to_owned()));
}

#[test]
fn a_key_of_64_varieties_stays_within_its_limits() {
    let plants: Vec<Plant> = (1..=70)
        .map(|k| {
            let mut p = plant(&format!("Variety {k:02}"), two_colours());
            // One crop drawn with a very long outline: its member is cut to the points the key allows.
            if k == 1 {
                let ring: Ring = (0..6_000)
                    .map(|i| {
                        let t = f64::from(i) / 6_000.0 * std::f64::consts::TAU;
                        (0.5 + 0.5 * t.cos(), 0.5 + 0.5 * t.sin())
                    })
                    .collect();
                p.art = vec![area(RED, vec![ring])];
            }
            p
        })
        .collect();
    let mut s = session_with(shapes_of(&plants));
    let id = drop_key(&mut s, 8.0, 6.0);
    let key = page_shape(&s, id);
    let said: Vec<String> = entries(&key).iter().map(|m| words(m)).collect();
    assert_eq!(said.len(), MAX_VARIETIES + 1, "64 entries and the rest in words");
    assert!(said[0].starts_with("Variety 01"));
    assert!(said[MAX_VARIETIES - 1].starts_with("Variety 64"));
    assert_eq!(said[MAX_VARIETIES], "and 6 more");
    assert!((n(&key, "Height") - (0.6 * MAX_VARIETIES as f64 + 0.25)).abs() < 1e-9, "{}", n(&key, "Height"));
    assert_eq!(key.children.len(), 1 + 1 + 63 * 2 + MAX_VARIETIES + 1, "a frame, the pictures, a text for each and the words about the rest");
    let long = &picture_at(&key, n(&key, "Height") - 0.3)[0];
    let points = outline(long, 0);
    assert!(points.len() <= 2_001, "{}", points.len());
    assert!(points.len() > 500, "and it is still a circle: {}", points.len());

    // An edit of a plant past the 64th says that only the first 64 varieties share their data: the key lists no more.
    let edited = 6500;
    let position = s.document().unwrap().pages.get(0).unwrap().shapes.iter().position(|sh| sh.id == edited).unwrap();
    assert!(position >= MAX_VARIETIES, "the edited plant is past the first {MAX_VARIETIES}: at {position}");
    let renamed = run(&mut s, "shapedata.set", json!({"id": edited, "row": "Variety", "value": "Variety 01 again"}));
    let notes: Vec<&str> = renamed["follow_notes"].as_array().map_or_else(Vec::new, |a| a.iter().filter_map(Value::as_str).collect());
    assert!(notes.contains(&"Only the first 64 varieties of a page share spacing, sowing date, germination days and colour."), "{renamed}");
}

#[test]
fn the_key_keeps_its_place_and_its_id() {
    let mut s = radish_and_lettuce();
    let id = drop_key(&mut s, 8.0, 6.0);
    run(&mut s, "shape.move", json!({"ids": [id], "dx": -1, "dy": 0.5}));
    let moved = page_shape(&s, id);
    let (x, y) = (n(&moved, "PinX"), n(&moved, "PinY"));
    assert!((x - 7.0).abs() < 1e-9 && (y - 7.1).abs() < 1e-9, "{x} {y}");

    // A third variety: the key keeps its pin, so its top stays where it was, and grows downward.
    run(&mut s, "shapedata.set", json!({"id": 300, "row": "Variety", "value": "Carrot"}));
    let grown = page_shape(&s, id);
    assert_eq!(grown.id, id);
    assert!((n(&grown, "PinX") - x).abs() < 1e-9 && (n(&grown, "PinY") - y).abs() < 1e-9);
    assert!((n(&grown, "Height") - 1.8).abs() < 1e-9);
    assert_eq!(value_of(&grown, "LockRotate").as_deref(), Some("1"));
    let doc = s.document().unwrap();
    assert_eq!(doc.page(1).unwrap().shapes.iter().filter(|sh| sh.id == id).count(), 1);
    let mut ids: Vec<u32> = Vec::new();
    for sh in doc.page(1).unwrap().shapes.iter() {
        ids.push(sh.id);
        ids.extend(sh.children.iter().map(|c| c.id));
    }
    let total = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), total, "every ID of the page is its own");

    // And the next drop takes an ID the key has not used.
    let next = run(&mut s, "shape.drop", json!({"master": "square", "page": 1, "x": 1, "y": 1}));
    assert!(next["id"].as_u64().unwrap() > u64::from(*ids.last().unwrap()), "{next}");
}

#[test]
fn the_window_of_days_is_written_for_each_case() {
    let mut s = session_with(shapes_of(&[plant("Carrot", Vec::new())]));
    let id = drop_key(&mut s, 8.0, 6.0);
    let set = |s: &mut Session, row: &str, value: &str| {
        run(s, "shapedata.set", json!({"id": 100, "row": row, "value": value}));
        words(&entries(&page_shape(s, id))[0])
    };
    // A range over a month, then over a year.
    let said = set(&mut s, "Sown", "2027-04-21");
    assert!(said.contains("expected Apr 28–May 1"), "{said}");
    set(&mut s, "GermMax", "14");
    let said = words(&entries(&page_shape(&s, id))[0]);
    assert!(said.contains("expected Apr 28–May 5"), "{said}");
    let said = set(&mut s, "Sown", "2027-12-21");
    assert!(said.contains("expected Dec 28, 2027–Jan 4, 2028"), "{said}");
    assert!(said.contains("sown December 21, 2027"), "the whole month's name: {said}");
    // One day only.
    set(&mut s, "GermMin", "14");
    let said = words(&entries(&page_shape(&s, id))[0]);
    assert!(said.contains("expected Jan 4"), "{said}");

    // A sowing date that was never set.
    let said = set(&mut s, "Sown", "");
    assert!(said.contains("sowing date not set") && !said.contains("expected"), "{said}");
    // Days that are no window.
    set(&mut s, "Sown", "2027-05-01");
    let said = set(&mut s, "GermMin", "15");
    assert!(said.contains("check the germination days") && !said.contains("expected"), "{said}");
    // The germination days of a crop with none: 0 and 0.
    set(&mut s, "GermMin", "0");
    let said = set(&mut s, "GermMax", "0");
    assert!(said.contains("germination days not set") && !said.contains("expected"), "{said}");
    // No spacing.
    let said = set(&mut s, "Spacing", "0 in");
    assert!(said.contains("spacing not set") && !said.contains("centers"), "{said}");
}

/// Five plants, one for each way the days are read: not set, wrong, a sowing date missing, one past what a date holds, and a window.
fn five_ways_of_days() -> Vec<Plant> {
    let of = |name: &str, sown: Option<&str>, from: &str, to: &str| {
        let mut p = plant(name, Vec::new());
        p.sown = sown.map(str::to_owned);
        p.germ = (from.to_owned(), to.to_owned());
        p
    };
    let may = Some("2027-05-01");
    vec![
        of("Not set", may, "0", "0"),
        of("Wrong", may, "10", "7"),
        of("No date", None, "7", "10"),
        of("Past a date", Some("9999-12-30"), "7", "10"),
        of("Window", may, "7", "10"),
    ]
}

#[test]
fn each_way_of_the_days_says_its_words() {
    let mut s = session_with(shapes_of(&five_ways_of_days()));
    let id = drop_key(&mut s, 8.0, 6.0);
    let said: Vec<String> = entries(&page_shape(&s, id)).iter().map(|m| words(m)).collect();
    assert_eq!(said.len(), 5, "{said:?}");
    let has = |k: usize, part: &str| assert!(said[k].contains(part), "{k}: {part}: {said:?}");
    let lacks = |k: usize, part: &str| assert!(!said[k].contains(part), "{k}: no {part}: {said:?}");

    has(0, "germination days not set");
    has(0, "sown May 1, 2027");
    lacks(0, "expected");
    lacks(0, "check");

    has(1, "check the germination days");
    has(1, "sown May 1, 2027");
    lacks(1, "expected");
    lacks(1, "not set");

    has(2, "7–10 days");
    has(2, "sowing date not set");
    lacks(2, "expected");
    lacks(2, "check");

    has(3, "7–10 days");
    has(3, "check the germination days");
    lacks(3, "expected");
    lacks(3, "sowing date not set");

    has(4, "7–10 days");
    has(4, "expected May 8–11");
}

#[test]
fn the_months_are_the_language_of_the_key_with_the_day_first() {
    let mut s = session_with(shapes_of(&[plant("Carrot", Vec::new())]));
    let id = drop_key(&mut s, 8.0, 6.0);
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Language", "value": "Français"}));
    let said = words(&entries(&page_shape(&s, id))[0]);
    assert!(said.contains("sown 1 mai 2027"), "{said}");
    assert!(said.contains("expected 8–11 mai"), "{said}");
    run(&mut s, "shapedata.set", json!({"id": 100, "row": "Sown", "value": "2027-04-21"}));
    run(&mut s, "shapedata.set", json!({"id": 100, "row": "GermMax", "value": "14"}));
    let said = words(&entries(&page_shape(&s, id))[0]);
    assert!(said.contains("expected 28 avr–5 mai"), "{said}");
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Language", "value": "English"}));
    let said = words(&entries(&page_shape(&s, id))[0]);
    assert!(said.contains("expected Apr 28–May 5"), "{said}");
}

#[test]
fn the_french_key_writes_june_and_july_in_full() {
    let mut june = plant("June Crop", Vec::new());
    june.sown = Some("2027-06-03".to_owned());
    let mut july = plant("July Crop", Vec::new());
    july.sown = Some("2027-07-03".to_owned());
    let mut s = session_with(shapes_of(&[june, july]));
    let id = drop_key(&mut s, 8.0, 6.0);
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Language", "value": "Français"}));
    let said: Vec<String> = entries(&page_shape(&s, id)).iter().map(|m| words(m)).collect();
    assert!(said[0].contains("expected 10–13 juin"), "{said:?}");
    assert!(said[1].contains("expected 10–13 juil"), "{said:?}");
}

#[test]
fn a_key_on_a_scaled_page_is_its_size_on_paper() {
    let mut s = radish_and_lettuce();
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": 12.0}));
    let id = drop_key(&mut s, 8.0, 6.0);
    let key = page_shape(&s, id);
    assert!((n(&key, "Width") - 30.0).abs() < 1e-6, "2.5 paper inches are 30 drawing inches: {}", n(&key, "Width"));
    assert!((n(&key, "Height") - 14.4).abs() < 1e-6);
    let picture = picture_at(&key, 10.8);
    assert_eq!(picture.len(), 2);
    assert!((n(&picture[0], "Width") - 5.4).abs() < 1e-6);
    // Letters are points on paper and do not scale with the page.
    let size = entries(&key)[0].sheet.sections.iter().find(|s| s.name.as_str() == "Character").unwrap().rows[0].cells.get("Size").unwrap().clone();
    assert!((size.value.unwrap().number().unwrap() - 8.0 / 72.0).abs() < 1e-9);
}

/// Text that a file might hold in a plant's row, from any program.
fn hostile_text() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(String::new()),
        Just("NaN".to_owned()),
        Just("inf".to_owned()),
        Just("-1e400".to_owned()),
        Just("9999999999".to_owned()),
        Just("3651".to_owned()),
        Just("POLYLINE(0,0".to_owned()),
        Just("POLYLINE(1,1,1e308,1e308,-1e308,0)".to_owned()),
        "\\PC{0,40}",
        Just("x".repeat(5_000)),
        Just("a\nb\tc\u{0}d\u{2028}e".to_owned()),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, ..ProptestConfig::default() })]

    /// No cell of a plant makes the key panic, and an edit beside it always keeps the drawing whole.
    #[test]
    fn a_key_with_hostile_cells_never_panics(
        name in hostile_text(),
        spacing in prop_oneof![Just(f64::NAN), Just(f64::INFINITY), Just(-1.0), Just(0.0), Just(1e300), -1e6f64..1e6],
        germ in (hostile_text(), hostile_text()),
        sown in prop_oneof![Just(None), Just(Some("9999-12-30".to_owned())), Just(Some("2027-05-01".to_owned())), hostile_text().prop_map(Some)],
        points in prop::collection::vec((prop_oneof![Just(f64::NAN), Just(f64::INFINITY), Just(1e308), -10f64..10.0], -10f64..10.0), 0..12),
        constructor in hostile_text(),
        size in prop_oneof![Just(f64::NAN), Just(0.0), Just(-3.0), Just(1e200), 0.001f64..100.0],
        fill in hostile_text(),
    ) {
        let mut p = plant(&name, Vec::new());
        p.spacing = spacing;
        p.germ = germ;
        p.sown = sown;
        let mut made = plant_shape(100, (2.0, 2.0), &p);
        let mut ring: Ring = points;
        ring.push((0.0, 0.0));
        let mut art = shape_of(110, "Art 1", member_cells(size, size, size, size), vec![art_section(0, &ring, (size, size))], None);
        Arc::make_mut(&mut art.sheet).cells.insert(CellName::new("FillForegnd"), constant(&fill));
        Arc::make_mut(&mut art.sheet).cells.insert(CellName::new("FillPattern"), num(1.0));
        let mut broken = art.clone();
        broken.id = 111;
        {
            let sheet = Arc::make_mut(&mut broken.sheet);
            let section = Arc::make_mut(&mut sheet.sections[0]);
            let row = Arc::make_mut(&mut section.rows[1]);
            row.cells.insert(CellName::new("A"), Cell::constant(DocValue::from_text(&constructor)).with_unit("POLYLINE"));
        }
        made.children = ShapeList::from_vec(vec![Arc::new(art), Arc::new(broken)]);
        let mut s = session_with(vec![made, plant_shape(200, (4.0, 4.0), &plant("Beet", two_colours()))]);
        let dropped = s.execute("shape.drop", &json!({"master": KEY_MASTER, "page": 1, "x": 8, "y": 6}));
        prop_assert!(dropped.is_ok(), "{dropped:?}");
        let moved = s.execute("shape.move", &json!({"ids": [200], "dx": 0.1, "dy": 0}));
        prop_assert!(moved.is_ok(), "{moved:?}");
        let id = u32::try_from(dropped.unwrap()["id"].as_u64().unwrap()).unwrap();
        let key = page_shape(&s, id);
        prop_assert!(key.children.len() >= 3 && key.children.len() < 1_000);
        prop_assert!(finite(&key, "Height") && finite(&key, "Width"));
        for member in key.children.iter() {
            prop_assert!(words(member).chars().count() < 600, "{}", words(member));
            for cell in ["PinX", "PinY", "Width", "Height"] {
                prop_assert!(finite(member, cell), "{cell} is missing or not finite");
            }
        }
    }
}
