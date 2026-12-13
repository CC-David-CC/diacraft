//! The rules of a residential electrical panel: the spaces of an
//! enclosure, the nearest free space for a part on a taken one, the schematic symbols, the circuit directory and `panel.inspect`.
//!
//! The parts are synthetic: shapes that hold the marker, the rows and the connection points the design gives each part, which is what the stencil's masters hold.
//! The place of a space is worked out here from the design's grid and not from the engine's code, so that the tests hold the two to the same numbers.

use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellName, Master, Owner, Page, Resolver, Row, RowKey, Section, Shape, ShapeList, ShapeRef, ShapeType, Sheet, SheetRef, Text,
    TextPart, Value as CellValue,
};
use diacraft_engine::Session;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::stencil_open::Dir;
use crate::{blank_session, check_session, run, snapshot};

// ------------------------------------------------------------------------------------------------------------------ the grid

/// The width of the enclosure the stencil draws, in inches.
const WIDTH: f64 = 3.4;

fn rows_of(spaces: u32) -> u32 {
    spaces / 2
}

fn height_of(spaces: u32) -> f64 {
    1.2 + 0.52 * f64::from(rows_of(spaces))
}

/// The middle of space `n` of an enclosure of `spaces` spaces whose pin is at `at`: odd spaces on the left, numbered from the top.
fn space(at: (f64, f64), spaces: u32, n: u32) -> (f64, f64) {
    let left = at.0 - WIDTH / 2.0;
    let top = at.1 + height_of(spaces) / 2.0;
    let x = left + if n % 2 == 1 { 1.06 } else { 2.34 };
    (x, top - (1.06 + 0.52 * f64::from((n - 1) / 2)))
}

/// The middle of the two spaces `n` and `n + 2` a double-pole breaker takes.
fn pair(at: (f64, f64), spaces: u32, n: u32) -> (f64, f64) {
    let (a, b) = (space(at, spaces, n), space(at, spaces, n + 2));
    (a.0, (a.1 + b.1) / 2.0)
}

fn close(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6
}

// ------------------------------------------------------------------------------------------------------------------ the parts

fn text_cell(text: &str) -> Cell {
    Cell::constant(CellValue::from_text(text)).with_unit("STR")
}

fn number(n: f64) -> Cell {
    Cell::constant(CellValue::from_text(&n.to_string()))
}

fn length(n: f64) -> Cell {
    number(n).with_unit("IN")
}

fn formula(source: &str, value: f64) -> Cell {
    Cell::with_formula(source, Some(CellValue::from_text(&value.to_string()))).with_unit("IN")
}

fn cells(list: Vec<(&str, Cell)>) -> diacraft_doc::Cells {
    list.into_iter().map(|(name, cell)| (CellName::new(name), cell)).collect()
}

fn named_row(name: &str, cell: Cell) -> Arc<Row> {
    Arc::new(Row { name: Some(Arc::from(name)), cells: cells(vec![("Value", cell)]), ..Row::default() })
}

/// A part: a box of `size` pinned at its middle at `pin`, with the marker, its `User` rows, its Shape Data and a connection point in the middle of each side.
#[derive(Clone, Debug)]
struct Part {
    word: &'static str,
    pin: (f64, f64),
    size: (f64, f64),
    angle: f64,
    spaces: Option<f64>,
    circuit: Option<String>,
    load: Option<String>,
    conflict: Option<f64>,
    user_spaces_text: bool,
    text: Option<&'static str>,
}

impl Part {
    fn new(word: &'static str, pin: (f64, f64)) -> Part {
        let size = match word {
            "breaker-2" => (1.08, 1.0),
            "breaker-1" | "filler" => (1.08, 0.48),
            "symbol-1" | "symbol-2" => (1.2, 0.44),
            "load" => (0.94, 0.46),
            _ => (2.0, 3.0),
        };
        let breaker = matches!(word, "breaker-1" | "breaker-2");
        Part {
            word,
            pin,
            size,
            angle: 0.0,
            spaces: None,
            circuit: (breaker || word.starts_with("symbol")).then(String::new),
            load: breaker.then(String::new),
            conflict: (breaker || word == "filler").then_some(0.0),
            user_spaces_text: word.starts_with("symbol"),
            text: (word == "directory").then_some("Panel Directory"),
        }
    }

    fn named(mut self, circuit: &str) -> Part {
        self.circuit = Some(circuit.to_owned());
        self
    }

    fn feeding(mut self, load: &str) -> Part {
        self.load = Some(load.to_owned());
        self
    }

    fn sheet(&self) -> Sheet {
        let (w, h) = self.size;
        let mut user = Section::new("User", None);
        user.append_row(named_row("DiaCraftPart", text_cell(self.word)));
        if let Some(n) = self.spaces {
            user.append_row(named_row("Spaces", number(n)));
        }
        if self.user_spaces_text {
            user.append_row(named_row("Spaces", text_cell("")));
        }
        if let Some(n) = self.conflict {
            user.append_row(named_row("Conflict", number(n)));
        }
        let mut property = Section::new("Property", None);
        if let Some(name) = &self.circuit {
            property.append_row(Arc::new(Row {
                name: Some(Arc::from("Circuit")),
                cells: cells(vec![("Value", text_cell(name)), ("Type", number(0.0)), ("Label", text_cell("Circuit"))]),
                ..Row::default()
            }));
        }
        if let Some(name) = &self.load {
            property.append_row(Arc::new(Row {
                name: Some(Arc::from("Load")),
                cells: cells(vec![("Value", text_cell(name)), ("Type", number(0.0)), ("Label", text_cell("Load"))]),
                ..Row::default()
            }));
        }
        let mut outline = Section {
            cells: cells(vec![("NoFill", number(1.0)), ("NoLine", number(0.0)), ("NoShow", number(0.0))]),
            ..Section::new("Geometry", Some(0))
        };
        for (ix, (kind, x, y)) in
            (1_u32..).zip([("MoveTo", 0.0, 0.0), ("LineTo", w, 0.0), ("LineTo", w, h), ("LineTo", 0.0, h), ("LineTo", 0.0, 0.0)])
        {
            outline.append_row(Arc::new(Row {
                ix: Some(ix),
                row_type: Some(Arc::from(kind)),
                cells: cells(vec![("X", length(x)), ("Y", length(y))]),
                ..Row::default()
            }));
        }
        let mut points = Section::new("Connection", None);
        for (ix, (x, y, dx, dy)) in
            (0_u32..).zip([(0.0, h / 2.0, -1.0, 0.0), (w, h / 2.0, 1.0, 0.0), (w / 2.0, h, 0.0, 1.0), (w / 2.0, 0.0, 0.0, -1.0)])
        {
            points.append_row(Arc::new(Row {
                ix: Some(ix),
                cells: cells(vec![("X", length(x)), ("Y", length(y)), ("DirX", number(dx)), ("DirY", number(dy))]),
                ..Row::default()
            }));
        }
        let mut sheet_cells = vec![
            ("PinX", length(self.pin.0)),
            ("PinY", length(self.pin.1)),
            ("Width", length(w)),
            ("Height", length(h)),
            ("LocPinX", formula("Width*0.5", w * 0.5)),
            ("LocPinY", formula("Height*0.5", h * 0.5)),
            ("Angle", number(self.angle)),
        ];
        if self.conflict.is_some() {
            sheet_cells
                .push(("LineColor", Cell::with_formula("IF(User.Conflict=1,RGB(200,30,30),RGB(40,40,40))", Some(CellValue::from_text("#282828")))));
        }
        Sheet {
            cells: cells(sheet_cells),
            sections: vec![Arc::new(user), Arc::new(property), Arc::new(outline), Arc::new(points)],
            ..Sheet::default()
        }
    }

    fn shape(&self, id: u32) -> Shape {
        let mut shape = Shape { kind: ShapeType::Shape, sheet: Arc::new(self.sheet()), ..Shape::new(id) };
        if let Some(text) = self.text {
            shape.text =
                Some(Arc::new(diacraft_doc::Text { parts: vec![diacraft_doc::TextPart::Chars(Arc::from(text))], ..diacraft_doc::Text::default() }));
        }
        shape
    }
}

/// An enclosure of `spaces` spaces pinned at `at`, as the stencil draws it at 1:1.
fn enclosure_part(at: (f64, f64), spaces: u32) -> Part {
    let word = match spaces {
        8 => "enclosure-8",
        24 => "enclosure-24",
        _ => "enclosure-12",
    };
    let mut part = Part::new(word, at);
    part.size = (WIDTH, height_of(spaces));
    part.spaces = Some(f64::from(spaces));
    part
}

// ------------------------------------------------------------------------------------------------------------------ the session

fn page(s: &Session, id: u32) -> &Page {
    s.document().unwrap().page(id).unwrap()
}

fn next_id(page: &Page) -> u32 {
    page.shapes.iter().map(|s| s.id).max().unwrap_or(0) + 1
}

/// Puts the parts on page `on` in one edit, as a paste or a file's load does, and answers their ids. The follow rules run on the edit.
fn put_on(s: &mut Session, on: u32, parts: &[Part]) -> Vec<u32> {
    let first = next_id(page(s, on));
    s.edit("test: parts", |d| {
        let at = d.pages.iter().position(|p| p.id == on).unwrap();
        let page = Arc::make_mut(d.pages.get_mut(at).unwrap());
        for (n, part) in (0_u32..).zip(parts) {
            page.push_shape(Arc::new(part.shape(first + n)));
        }
        Ok(())
    })
    .unwrap();
    (first..).take(parts.len()).collect()
}

fn put(s: &mut Session, part: Part) -> u32 {
    put_on(s, 1, &[part])[0]
}

/// The pin of shape `id` of page 1.
fn pin(s: &Session, id: u32) -> (f64, f64) {
    pin_on(s, 1, id)
}

fn pin_on(s: &Session, on: u32, id: u32) -> (f64, f64) {
    let frame = diacraft_engine::draw::shape_frame(s.document().unwrap(), on, id).unwrap();
    (frame.pin_x, frame.pin_y)
}

fn at_of(s: &Session, on: u32, id: u32) -> ShapeRef {
    s.document().unwrap().find_shape(Owner::Page(on), id).unwrap()
}

/// The text a cell of the shape holds, found through its master.
fn cell_text(s: &Session, on: u32, id: u32, section: Option<&str>, row: Option<&str>, cell: &str) -> Option<String> {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(at_of(s, on, id));
    let addr = match (section, row) {
        (Some(section), Some(row)) => CellAddr::in_row(section, None, RowKey::name(row), cell),
        _ => CellAddr::direct(cell),
    };
    let found = Resolver::new(doc).resolve(&sheet, &addr)?;
    found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

fn conflict(s: &Session, id: u32) -> String {
    cell_text(s, 1, id, Some("User"), Some("Conflict"), "Value").unwrap_or_default()
}

fn shown(s: &Session, on: u32, id: u32) -> String {
    diacraft_engine::draw::shown_text_view(s.document().unwrap(), on, id).unwrap().chars
}

fn move_to(s: &mut Session, id: u32, to: (f64, f64)) -> Value {
    let from = pin(s, id);
    run(s, "shape.move", json!({"ids": [id], "dx": to.0 - from.0, "dy": to.1 - from.1}))
}

fn notes(answer: &Value) -> Vec<String> {
    answer["follow_notes"].as_array().map_or_else(Vec::new, |a| a.iter().map(|v| v.as_str().unwrap().to_owned()).collect())
}

/// What `command` answers, and the notes of the edit.
fn run_noted(s: &mut Session, command: &str, params: Value) -> Vec<String> {
    notes(&run(s, command, params))
}

fn inspect(s: &mut Session) -> Value {
    run(s, "panel.inspect", json!({}))
}

/// The spaces of the one enclosure of the drawing and the part in each.
fn used(s: &mut Session) -> Vec<(u64, u64)> {
    inspect(s)["enclosures"][0]["used"].as_array().unwrap().iter().map(|u| (u["space"].as_u64().unwrap(), u["part"].as_u64().unwrap())).collect()
}

fn free(s: &mut Session) -> Vec<u64> {
    inspect(s)["enclosures"][0]["free"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect()
}

/// The enclosure most tests use: 12 spaces, pinned at (4, 5).
const E: (f64, f64) = (4.0, 5.0);

fn panel(spaces: u32) -> (Session, u32) {
    let mut s = blank_session();
    let enclosure = put(&mut s, enclosure_part(E, spaces));
    (s, enclosure)
}

fn breaker(s: &mut Session, spaces: u32, n: u32, circuit: &str) -> u32 {
    put(s, Part::new("breaker-1", space(E, spaces, n)).named(circuit))
}

#[test]
fn a_part_snaps_to_the_space_under_its_pin() {
    let (mut s, _) = panel(12);
    let aim = space(E, 12, 3);
    let id = put(&mut s, Part::new("breaker-1", (aim.0 + 0.1, aim.1 - 0.1)));
    assert!(close(pin(&s, id), aim), "{:?} is not {aim:?}", pin(&s, id));
    assert_eq!(conflict(&s, id), "0");

    // A move that comes near another space puts it there.
    let to = space(E, 12, 8);
    move_to(&mut s, id, (to.0 - 0.3, to.1 + 0.2));
    assert!(close(pin(&s, id), to), "{:?} is not {to:?}", pin(&s, id));

    // Half a pitch out of every space's middle, and past the end of the columns, is no space.
    let top = space(E, 12, 1);
    for away in [(top.0, top.1 + 0.3), (top.0 - 0.7, top.1), (9.0, 1.0)] {
        move_to(&mut s, id, away);
        assert!(close(pin(&s, id), away), "{away:?}: {:?}", pin(&s, id));
        assert!(used(&mut s).is_empty(), "{away:?}");
    }

    // A turned part is aimed at nothing.
    let mut turned = Part::new("breaker-1", space(E, 12, 5));
    turned.angle = std::f64::consts::FRAC_PI_2;
    let turned = put(&mut s, turned);
    assert!(used(&mut s).iter().all(|(_, part)| *part != u64::from(turned)));

    // A filler is a part like a breaker.
    let filler = put(&mut s, Part::new("filler", (space(E, 12, 11).0 + 0.05, space(E, 12, 11).1)));
    assert!(close(pin(&s, filler), space(E, 12, 11)));
    assert_eq!(used(&mut s), [(11, u64::from(filler))]);

    // The 8- and the 24-space enclosures have the same grid, and a part of a drawing at another scale lands by the shares of the box.
    for spaces in [8, 24] {
        let (mut s, _) = panel(spaces);
        let to = space(E, spaces, spaces);
        let id = put(&mut s, Part::new("breaker-1", (to.0 + 0.1, to.1 + 0.1)));
        assert!(close(pin(&s, id), to), "{spaces}: {:?} {to:?}", pin(&s, id));
        assert_eq!(free(&mut s).len() as u32, spaces - 1);
    }
    let mut s = blank_session();
    let mut big = enclosure_part(E, 8);
    big.size = (WIDTH * 2.0, height_of(8) * 2.0);
    put(&mut s, big);
    // Space 4 of the box twice as large is twice as far from its middle.
    let at = space(E, 8, 4);
    let to = (E.0 + (at.0 - E.0) * 2.0, E.1 + (at.1 - E.1) * 2.0);
    let id = put(&mut s, Part::new("breaker-1", (to.0 + 0.2, to.1 - 0.2)));
    assert!(close(pin(&s, id), to), "{:?} {to:?}", pin(&s, id));
}

#[test]
fn a_double_pole_breaker_takes_two_spaces() {
    let (mut s, _) = panel(12);
    let aim = pair(E, 12, 5);
    let id = put(&mut s, Part::new("breaker-2", (aim.0 + 0.1, aim.1 + 0.05)).named("Studio"));
    assert!(close(pin(&s, id), aim), "{:?} is not {aim:?}", pin(&s, id));
    assert_eq!(used(&mut s), [(5, u64::from(id)), (7, u64::from(id))]);
    assert_eq!(free(&mut s), [1, 2, 3, 4, 6, 8, 9, 10, 11, 12]);
    // Near the middle of a single space, the pair is the one whose common middle is nearest: the top space takes 1 and 3.
    move_to(&mut s, id, (space(E, 12, 1).0, space(E, 12, 1).1 + 0.05));
    assert!(close(pin(&s, id), pair(E, 12, 1)), "{:?}", pin(&s, id));
    // Near the bottom of the right column, the pair is 10 and 12.
    move_to(&mut s, id, (space(E, 12, 12).0, space(E, 12, 12).1 - 0.05));
    assert!(close(pin(&s, id), pair(E, 12, 10)));
}

#[test]
fn a_part_on_a_taken_space_goes_to_the_nearest_free_one() {
    let (mut s, _) = panel(12);
    let held = breaker(&mut s, 12, 5, "Studio equipment");
    // Aimed at space 5, a little to the right and below: 7 is the nearest free place, closer than 6 across or 3 above.
    let at = space(E, 12, 5);
    let id = put(&mut s, Part::new("breaker-1", (at.0 + 0.5, at.1 - 0.05)));
    assert!(close(pin(&s, id), space(E, 12, 7)), "{:?} is not {:?}", pin(&s, id), space(E, 12, 7));
    assert!(close(pin(&s, held), at), "the holder stays");
    assert_eq!(conflict(&s, id), "0");
    assert_eq!(used(&mut s), [(5, u64::from(held)), (7, u64::from(id))]);
}

#[test]
fn two_places_at_one_distance_give_the_lower_number() {
    let (mut s, _) = panel(12);
    breaker(&mut s, 12, 5, "Studio equipment");
    // On the middle of space 5, spaces 3 and 7 are equally far: 3.
    let id = put(&mut s, Part::new("breaker-1", space(E, 12, 5)));
    assert!(close(pin(&s, id), space(E, 12, 3)), "{:?}", pin(&s, id));
    // Of two pairs equally near, the one whose lower space is lower.
    let (mut s, _) = panel(12);
    put(&mut s, Part::new("breaker-2", pair(E, 12, 5)));
    let id = put(&mut s, Part::new("breaker-2", pair(E, 12, 5)));
    assert!(close(pin(&s, id), pair(E, 12, 1)), "{:?}", pin(&s, id));
}

#[test]
fn a_double_pole_breaker_needs_two_adjacent_spaces_of_one_side() {
    let (mut s, _) = panel(8);
    breaker(&mut s, 8, 3, "A");
    breaker(&mut s, 8, 6, "B");
    // Aimed at 1 and 3 (3 taken): of the free pairs 5 and 7 below is nearer than 2 and 4 across.
    let first = put(&mut s, Part::new("breaker-2", pair(E, 8, 1)).named("C"));
    assert!(close(pin(&s, first), pair(E, 8, 5)), "{:?}", pin(&s, first));
    let second = put(&mut s, Part::new("breaker-2", pair(E, 8, 1)).named("D"));
    assert!(close(pin(&s, second), pair(E, 8, 2)), "{:?}", pin(&s, second));
    // Spaces 1 and 8 are left, one on each side: no pair fits, and the breaker stays where it was put.
    assert_eq!(free(&mut s), [1, 8]);
    let at = pair(E, 8, 1);
    let third = put(&mut s, Part::new("breaker-2", (at.0 + 0.05, at.1)));
    assert!(close(pin(&s, third), (at.0 + 0.05, at.1)));
    assert_eq!(conflict(&s, third), "1");
}

#[test]
fn a_part_with_no_free_space_stays_marked() {
    let (mut s, _) = panel(8);
    let held: Vec<u32> = (1..=8).map(|n| breaker(&mut s, 8, n, &format!("Circuit {n}"))).collect();
    let at = space(E, 8, 5);
    let put_at = (at.0 + 0.1, at.1 + 0.1);
    let before = snapshot(&s);
    let id = put(&mut s, Part::new("breaker-1", put_at));
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    assert!(close(pin(&s, id), put_at), "it stays where it was put: {:?}", pin(&s, id));
    assert_eq!(conflict(&s, id), "1");
    // The line is red by the formula of the part.
    assert_eq!(cell_text(&s, 1, id, None, None, "LineColor").unwrap().to_lowercase(), "#c81e1e");
    assert_eq!(used(&mut s).len(), 8);
    assert_eq!(inspect(&mut s)["conflicts"], json!([{"id": id, "space": 5, "taken_by": held[4]}]));

    // A space that becomes free does not take it by itself; a move onto it does, and the line is the ordinary one again.
    run(&mut s, "shape.delete", json!({"ids": [held[4]]}));
    assert_eq!(conflict(&s, id), "1");
    assert_eq!(free(&mut s), [5]);
    move_to(&mut s, id, at);
    assert!(close(pin(&s, id), at));
    assert_eq!(conflict(&s, id), "0");
    assert_eq!(cell_text(&s, 1, id, None, None, "LineColor").unwrap().to_lowercase(), "#282828");
}

#[test]
fn the_notice_names_the_space_and_where_it_went() {
    let (mut s, _) = panel(12);
    breaker(&mut s, 12, 5, "Studio equipment");
    let id = breaker(&mut s, 12, 7, "Porch");
    // Put a little up from space 7, so that it is aimed at 5: the nearest free place is the one it came from.
    let at = space(E, 12, 7);
    let said = notes(&move_to(&mut s, id, (at.0, at.1 + 0.3)));
    assert_eq!(said, ["Space 5 is taken by Studio equipment. The breaker stayed in space 7."]);
    assert!(close(pin(&s, id), at));

    // A new breaker that goes elsewhere: a duplicate put one row up is on space 5.
    let said = run_noted(&mut s, "shape.duplicate", json!({"ids": [id], "dx": 0.0, "dy": 0.52}));
    assert_eq!(said, ["Space 5 is taken by Studio equipment. The breaker went to space 3."]);

    // A filler holds, a breaker with no name holds, and a filler that is moved is called a filler.
    let (mut s, _) = panel(12);
    put(&mut s, Part::new("filler", space(E, 12, 1)));
    breaker(&mut s, 12, 2, "");
    let moved = breaker(&mut s, 12, 9, "");
    assert_eq!(notes(&move_to(&mut s, moved, space(E, 12, 1))), ["Space 1 is taken by a filler. The breaker went to space 3."]);
    assert_eq!(notes(&move_to(&mut s, moved, space(E, 12, 2))), ["Space 2 is taken by a breaker with no name. The breaker went to space 4."]);
    let at = space(E, 12, 6);
    let filler = put(&mut s, Part::new("filler", at));
    assert_eq!(notes(&move_to(&mut s, filler, (at.0, at.1 + 0.3))), ["Space 4 is taken by a breaker with no name. The filler stayed in space 6."]);

    // Two spaces for a double-pole breaker: the taken one is named, and the pair it went to.
    let (mut s, _) = panel(12);
    breaker(&mut s, 12, 5, "Studio equipment");
    let id = put(&mut s, Part::new("breaker-2", pair(E, 12, 9)));
    let to = pair(E, 12, 3);
    assert_eq!(notes(&move_to(&mut s, id, (to.0, to.1 - 0.1))), ["Space 5 is taken by Studio equipment. The breaker went to spaces 1 and 3."]);
    assert!(close(pin(&s, id), pair(E, 12, 1)), "{:?}", pin(&s, id));

    // No place at all.
    let (mut s, _) = panel(8);
    for n in 1..=8 {
        breaker(&mut s, 8, n, "Studio equipment");
    }
    let id = put(&mut s, Part::new("breaker-1", (9.5, 1.0)));
    assert_eq!(notes(&move_to(&mut s, id, space(E, 8, 5))), ["Space 5 is taken by Studio equipment, and no other space is free for this breaker."]);
}

#[test]
fn a_paste_handles_its_parts_in_the_pages_order() {
    let (mut s, _) = panel(12);
    let a = breaker(&mut s, 12, 1, "A");
    let b = breaker(&mut s, 12, 3, "B");
    run(&mut s, "edit.copy", json!({"ids": [a, b]}));
    let answer = run(&mut s, "edit.paste", json!({}));
    let ids: Vec<u32> = answer["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect();
    // The copies are a page step (3% of the page's width, 0.33 in here) right and down, past half a row: A' is aimed at space 3, which B
    // holds, and takes the nearest free place first, 5, so that B', aimed at 5, cannot have it.
    let (copy_a, copy_b) = (ids[0], ids[1]);
    assert!(copy_a < copy_b);
    assert!(close(pin(&s, copy_a), space(E, 12, 5)), "{:?}", pin(&s, copy_a));
    assert!(close(pin(&s, copy_b), space(E, 12, 7)), "{:?}", pin(&s, copy_b));
    assert_eq!(notes(&answer), ["Space 3 is taken by B. The breaker went to space 5.", "Space 5 is taken by A. The breaker went to space 7.",]);
    assert!(close(pin(&s, a), space(E, 12, 1)) && close(pin(&s, b), space(E, 12, 3)), "the parts that were there keep theirs");
    assert_eq!(used(&mut s).len(), 4);
}

#[test]
fn a_duplicate_of_an_installed_breaker_goes_to_a_free_space() {
    // A page step right and down, past half a row, aims the copy of space 1's breaker at space 3: a free one takes it, with nothing said.
    let (mut s, _) = panel(12);
    let a = breaker(&mut s, 12, 1, "Porch");
    let answer = run(&mut s, "shape.duplicate", json!({"ids": [a]}));
    let copy = u32::try_from(answer["ids"][0].as_u64().unwrap()).unwrap();
    assert!(close(pin(&s, copy), space(E, 12, 3)), "{:?}", pin(&s, copy));
    assert!(close(pin(&s, a), space(E, 12, 1)));
    assert!(notes(&answer).is_empty(), "{answer}");
    // A taken one sends it to the nearest free space, and says so.
    let (mut s, _) = panel(12);
    let a = breaker(&mut s, 12, 1, "Porch");
    breaker(&mut s, 12, 3, "Garage");
    let answer = run(&mut s, "shape.duplicate", json!({"ids": [a]}));
    let copy = u32::try_from(answer["ids"][0].as_u64().unwrap()).unwrap();
    assert!(close(pin(&s, copy), space(E, 12, 5)), "{:?}", pin(&s, copy));
    assert_eq!(notes(&answer), ["Space 3 is taken by Garage. The breaker went to space 5."]);
}

#[test]
fn the_move_and_the_correction_are_one_undo_step() {
    let (mut s, _) = panel(12);
    breaker(&mut s, 12, 1, "A");
    let b = breaker(&mut s, 12, 3, "B");
    let before = snapshot(&s);
    // Left to the right of space 1, a little above it: space 1 is taken, and 2 is the nearest free place.
    let to = space(E, 12, 1);
    move_to(&mut s, b, (to.0 + 0.5, to.1 + 0.2));
    assert!(close(pin(&s, b), space(E, 12, 2)), "{:?}", pin(&s, b));
    let after = snapshot(&s);
    assert_eq!(after.undo_steps, before.undo_steps + 1);
    assert_ne!(after.document, before.document);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo takes back the drag and the correction");

    // A correction that puts the drawing back as it was makes no step, and still says why.
    let unmoved = snapshot(&s);
    let at = space(E, 12, 3);
    let said = notes(&move_to(&mut s, b, (at.0, at.1 + 0.3)));
    assert_eq!(said, ["Space 1 is taken by A. The breaker stayed in space 3."]);
    let now = snapshot(&s);
    assert_eq!((now.document, now.undo_steps, now.revision), (unmoved.document, unmoved.undo_steps, unmoved.revision));
}

#[test]
fn a_nudge_inside_a_space_snaps_back_and_is_no_undo_step() {
    let (mut s, _) = panel(12);
    let id = breaker(&mut s, 12, 3, "B");
    let before = snapshot(&s);
    // Nudged within its own space: the rule puts it back on the middle, and nothing changed, so there is nothing to undo.
    let at = space(E, 12, 3);
    let said = notes(&move_to(&mut s, id, (at.0 + 0.1, at.1 + 0.05)));
    assert!(said.is_empty(), "{said:?}");
    assert!(close(pin(&s, id), at));
    let now = snapshot(&s);
    assert_eq!((now.document, now.undo_steps, now.revision), (before.document, before.undo_steps, before.revision));
}

#[test]
fn the_old_spaces_are_free_again() {
    let (mut s, _) = panel(12);
    let a = breaker(&mut s, 12, 1, "A");
    let double = put(&mut s, Part::new("breaker-2", pair(E, 12, 5)));
    assert_eq!(free(&mut s), [2, 3, 4, 6, 8, 9, 10, 11, 12]);
    move_to(&mut s, a, space(E, 12, 12));
    move_to(&mut s, double, pair(E, 12, 2));
    assert_eq!(free(&mut s), [1, 3, 5, 6, 7, 8, 9, 10, 11]);
    run(&mut s, "shape.delete", json!({"ids": [a]}));
    assert_eq!(free(&mut s), [1, 3, 5, 6, 7, 8, 9, 10, 11, 12]);
    // The space a part left takes the next part.
    let next = breaker(&mut s, 12, 1, "C");
    assert!(close(pin(&s, next), space(E, 12, 1)));
}

#[test]
fn a_moved_enclosure_carries_its_parts() {
    let (mut s, enclosure) = panel(12);
    let a = breaker(&mut s, 12, 1, "A");
    let double = put(&mut s, Part::new("breaker-2", pair(E, 12, 6)));
    let loose = put(&mut s, Part::new("breaker-1", (9.0, 1.5)));
    let before = snapshot(&s);
    let (a_at, d_at) = (pin(&s, a), pin(&s, double));
    run(&mut s, "shape.move", json!({"ids": [enclosure], "dx": 1.0, "dy": -0.5}));
    assert!(close(pin(&s, a), (a_at.0 + 1.0, a_at.1 - 0.5)), "{:?}", pin(&s, a));
    assert!(close(pin(&s, double), (d_at.0 + 1.0, d_at.1 - 0.5)), "{:?}", pin(&s, double));
    assert!(close(pin(&s, loose), (9.0, 1.5)), "a part in no space stays");
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);

    // The enclosure and a part moved together: the part is moved once, and the one the edit did not move comes with the enclosure.
    run(&mut s, "shape.move", json!({"ids": [enclosure, a], "dx": 1.0, "dy": 1.0}));
    assert!(close(pin(&s, a), (a_at.0 + 1.0, a_at.1 + 1.0)), "{:?}", pin(&s, a));
    assert!(close(pin(&s, double), (d_at.0 + 1.0, d_at.1 + 1.0)));
    let at = (E.0 + 1.0, E.1 + 1.0);
    assert!(close(pin(&s, a), space(at, 12, 1)));
    assert_eq!(used(&mut s).len(), 3);

    // An enclosure deleted leaves its parts where they are, with no space and no conflict.
    let where_they_were = (pin(&s, a), pin(&s, double));
    run(&mut s, "shape.delete", json!({"ids": [enclosure]}));
    assert!(close(pin(&s, a), where_they_were.0) && close(pin(&s, double), where_they_were.1));
    assert_eq!((conflict(&s, a), conflict(&s, double)), ("0".to_owned(), "0".to_owned()));
    assert_eq!(inspect(&mut s)["enclosures"], json!([]));
}

/// A drawing with a breaker "Kitchen" in space 1, its symbol and a load joined by a connector.
struct Circuit {
    s: Session,
    breaker: u32,
    symbol: u32,
    load: u32,
    connector: u32,
}

fn circuit() -> Circuit {
    let (mut s, _) = panel(12);
    let breaker = breaker(&mut s, 12, 1, "Kitchen");
    let symbol = put(&mut s, Part::new("symbol-1", (8.0, 6.0)).named("Kitchen"));
    let load = put(&mut s, Part::new("load", (8.0, 3.0)));
    let answer = run(&mut s, "connector.add", json!({"from": {"id": symbol, "point": 1}, "to": {"id": load, "point": 0}}));
    let connector = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    Circuit { s, breaker, symbol, load, connector }
}

fn glued(s: &Session, connector: u32) -> Vec<(u32, Option<String>)> {
    page(s, 1).connects.iter().filter(|c| c.from_sheet == connector).map(|c| (c.to_sheet, c.to_cell.as_deref().map(str::to_owned))).collect()
}

fn user_spaces(s: &Session, id: u32) -> String {
    cell_text(s, 1, id, Some("User"), Some("Spaces"), "Value").unwrap_or_default()
}

#[test]
fn a_moved_breaker_keeps_its_circuit_symbol_and_connection() {
    let mut c = circuit();
    assert_eq!(shown(&c.s, 1, c.symbol), "Space 1 \u{b7} Kitchen");
    assert_eq!(user_spaces(&c.s, c.symbol), "1");
    let ends = glued(&c.s, c.connector);
    assert_eq!(ends.len(), 2);

    let to = space(E, 12, 6);
    move_to(&mut c.s, c.breaker, (to.0 + 0.1, to.1));
    assert!(close(pin(&c.s, c.breaker), to));
    assert_eq!(shown(&c.s, 1, c.symbol), "Space 6 \u{b7} Kitchen");
    assert_eq!(user_spaces(&c.s, c.symbol), "6");
    assert_eq!(cell_text(&c.s, 1, c.breaker, Some("Property"), Some("Circuit"), "Value").as_deref(), Some("Kitchen"));
    assert_eq!(glued(&c.s, c.connector), ends, "the connection is as it was");

    // A part of the circuit that is moved with the rest of the panel keeps its connection too.
    move_to(&mut c.s, c.load, (9.0, 2.0));
    assert_eq!(glued(&c.s, c.connector), ends);
}

#[test]
fn a_renamed_circuit_renames_its_symbol() {
    let mut c = circuit();
    // A second symbol of the circuit on another page.
    run(&mut c.s, "page.add", json!({"name": "Schematic"}));
    let on = c.s.document().unwrap().pages.iter().map(|p| p.id).max().unwrap();
    let far = put_on(&mut c.s, on, &[Part::new("symbol-2", (3.0, 3.0)).named(" kitchen ")])[0];
    assert_eq!(shown(&c.s, on, far), "Space 1 \u{b7} kitchen");

    let before = snapshot(&c.s);
    run(&mut c.s, "shapedata.set", json!({"id": c.breaker, "page": 1, "row": "Circuit", "value": "Pantry"}));
    assert_eq!(snapshot(&c.s).undo_steps, before.undo_steps + 1);
    assert_eq!(cell_text(&c.s, 1, c.symbol, Some("Property"), Some("Circuit"), "Value").as_deref(), Some("Pantry"));
    assert_eq!(cell_text(&c.s, on, far, Some("Property"), Some("Circuit"), "Value").as_deref(), Some("Pantry"), "on any page");
    assert_eq!(shown(&c.s, 1, c.symbol), "Space 1 \u{b7} Pantry");
    assert_eq!(shown(&c.s, on, far), "Space 1 \u{b7} Pantry");
    run(&mut c.s, "edit.undo", json!({}));
    assert_eq!(snapshot(&c.s).document, before.document);

    // Another breaker still has the name: the symbols keep it, and the notice says so.
    let other = breaker(&mut c.s, 12, 3, "Kitchen");
    assert_eq!(shown(&c.s, 1, c.symbol), "Spaces 1 and 3 \u{b7} Kitchen (2 breakers)");
    let said = run_noted(&mut c.s, "shapedata.set", json!({"id": c.breaker, "page": 1, "row": "Circuit", "value": "Pantry"}));
    assert_eq!(said, ["Another breaker is still named Kitchen, so its symbols keep that name."]);
    assert_eq!(cell_text(&c.s, 1, c.symbol, Some("Property"), Some("Circuit"), "Value").as_deref(), Some("Kitchen"));
    assert_eq!(shown(&c.s, 1, c.symbol), "Space 3 \u{b7} Kitchen", "they now belong to the other");

    // Renaming a symbol changes that symbol alone.
    run(&mut c.s, "shapedata.set", json!({"id": c.symbol, "page": 1, "row": "Circuit", "value": "Pantry"}));
    assert_eq!(shown(&c.s, 1, c.symbol), "Space 1 \u{b7} Pantry");
    assert_eq!(cell_text(&c.s, on, far, Some("Property"), Some("Circuit"), "Value").as_deref(), Some(" kitchen "));
    assert_eq!(cell_text(&c.s, 1, other, Some("Property"), Some("Circuit"), "Value").as_deref(), Some("Kitchen"));
}

#[test]
fn two_circuits_of_one_name_are_both_named() {
    let (mut s, _) = panel(12);
    breaker(&mut s, 12, 3, "Kitchen");
    let second = breaker(&mut s, 12, 9, "kitchen");
    let symbol = put(&mut s, Part::new("symbol-1", (8.0, 6.0)).named("Kitchen"));
    assert_eq!(shown(&s, 1, symbol), "Spaces 3 and 9 \u{b7} Kitchen (2 breakers)");
    assert_eq!(user_spaces(&s, symbol), "3 and 9");
    let found = inspect(&mut s);
    assert_eq!(found["symbols"], json!([{"id": symbol, "page": 1, "circuit": "Kitchen", "spaces": [3, 9], "ambiguous": true}]));

    // With one breaker left it names one, and with none it says so; the symbol is not renamed.
    run(&mut s, "shape.delete", json!({"ids": [second]}));
    assert_eq!(shown(&s, 1, symbol), "Space 3 \u{b7} Kitchen");
    assert_eq!(inspect(&mut s)["symbols"][0]["ambiguous"], false);
    let (mut s, _) = panel(12);
    let symbol = put(&mut s, Part::new("symbol-1", (8.0, 6.0)).named("Garage"));
    assert_eq!(shown(&s, 1, symbol), "no breaker with this name");
    assert_eq!(user_spaces(&s, symbol), "");

    // A double-pole breaker is named by both its spaces, three are listed, and a breaker in no space has none to name.
    put(&mut s, Part::new("breaker-2", pair(E, 12, 5)).named("Studio"));
    let studio = put(&mut s, Part::new("symbol-2", (8.0, 3.0)).named("Studio"));
    assert_eq!(shown(&s, 1, studio), "Spaces 5 and 7 \u{b7} Studio");
    breaker(&mut s, 12, 2, "Studio");
    assert_eq!(shown(&s, 1, studio), "Spaces 2, 5 and 7 \u{b7} Studio (2 breakers)");
    put(&mut s, Part::new("breaker-1", (9.5, 1.0)).named("Shed"));
    let shed = put(&mut s, Part::new("symbol-1", (8.0, 1.0)).named("Shed"));
    assert_eq!(shown(&s, 1, shed), "No space \u{b7} Shed");
    // A symbol with no circuit says nothing.
    let nameless = put(&mut s, Part::new("symbol-1", (9.0, 7.0)));
    assert_eq!(shown(&s, 1, nameless), "");
}

// ------------------------------------------------------------------------------------------------------------------, a person's own words

/// What `shape.set_text` says to a person whose words on a symbol the rules wrote its label over.
fn replaced(words: &str) -> String {
    format!("The words \"{words}\" on the symbol were replaced by its circuit.")
}

fn set_text(s: &mut Session, id: u32, text: &str) -> Vec<String> {
    run_noted(s, "shape.set_text", json!({"id": id, "page": 1, "text": text}))
}

fn set_circuit(s: &mut Session, id: u32, name: &str) -> Vec<String> {
    run_noted(s, "shapedata.set", json!({"id": id, "page": 1, "row": "Circuit", "value": name}))
}

/// A panel with a breaker "Kitchen" in space 1 and a symbol that has no circuit.
fn nameless() -> (Session, u32, u32) {
    let (mut s, _) = panel(12);
    let breaker = breaker(&mut s, 12, 1, "Kitchen");
    let symbol = put(&mut s, Part::new("symbol-1", (8.0, 6.0)));
    (s, breaker, symbol)
}

#[test]
fn a_symbol_with_no_circuit_keeps_its_own_words() {
    let (mut s, kitchen, symbol) = nameless();
    let before = snapshot(&s);
    assert_eq!(set_text(&mut s, symbol, "Lights"), Vec::<String>::new());
    assert_eq!(shown(&s, 1, symbol), "Lights");
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    // Typed in the window's way: the text box sends the range of the characters that changed.
    run(&mut s, "shape.set_text", json!({"id": symbol, "page": 1, "text": " upstairs", "start": 6, "end": 6}));
    assert_eq!(shown(&s, 1, symbol), "Lights upstairs");
    // Another edit of the panel leaves them.
    let to = space(E, 12, 5);
    assert_eq!(notes(&move_to(&mut s, kitchen, to)), Vec::<String>::new());
    assert_eq!(shown(&s, 1, symbol), "Lights upstairs");
    assert_eq!(set_circuit(&mut s, symbol, ""), Vec::<String>::new(), "an empty name set again");
    assert_eq!(shown(&s, 1, symbol), "Lights upstairs");
    assert_eq!(user_spaces(&s, symbol), "");
}

#[test]
fn an_unnamed_symbol_keeps_its_own_spaces() {
    let (mut s, kitchen, symbol) = nameless();
    run(&mut s, "sheet.set_cell", json!({"id": symbol, "page": 1, "cell": "User.Spaces", "formula": "\"custom\""}));
    assert_eq!(user_spaces(&s, symbol), "custom", "a symbol with no circuit keeps its own Spaces");
    let to = space(E, 12, 5);
    assert_eq!(notes(&move_to(&mut s, kitchen, to)), Vec::<String>::new());
    assert_eq!(user_spaces(&s, symbol), "custom", "another edit of the panel leaves it");
}

#[test]
fn a_circuit_set_over_own_words_writes_the_label_and_says_which_words_went() {
    let (mut s, kitchen, symbol) = nameless();
    set_text(&mut s, symbol, "Lights\nupstairs");
    let before = snapshot(&s);
    assert_eq!(set_circuit(&mut s, symbol, "Kitchen"), [replaced("Lights upstairs")]);
    assert_eq!(shown(&s, 1, symbol), "Space 1 \u{b7} Kitchen");
    assert_eq!(user_spaces(&s, symbol), "1");
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "the name and the label are one step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
    run(&mut s, "edit.redo", json!({}));
    // Said once: the words on the symbol are the rules' now, and a label that changes says nothing.
    assert_eq!(notes(&move_to(&mut s, kitchen, space(E, 12, 5))), Vec::<String>::new());
    assert_eq!(shown(&s, 1, symbol), "Space 5 \u{b7} Kitchen");
    assert_eq!(set_circuit(&mut s, kitchen, "Pantry"), Vec::<String>::new(), "a rename of the circuit");
    assert_eq!(shown(&s, 1, symbol), "Space 5 \u{b7} Pantry");
    // Words typed over the label of a named symbol do not stay, and the person is told.
    let before = snapshot(&s);
    assert_eq!(set_text(&mut s, symbol, "Mine"), [replaced("Mine")]);
    assert_eq!(shown(&s, 1, symbol), "Space 5 \u{b7} Pantry");
    assert_eq!(snapshot(&s).document, before.document);
}

#[test]
fn the_words_in_the_notice_are_cut_as_a_name_is() {
    let (mut s, _, symbol) = nameless();
    set_text(&mut s, symbol, &"x".repeat(5_000));
    assert_eq!(set_circuit(&mut s, symbol, "Kitchen"), [replaced(&"x".repeat(120))]);
}

#[test]
fn a_cleared_circuit_takes_off_the_label_the_rules_wrote() {
    let mut c = circuit();
    let before = snapshot(&c.s);
    assert_eq!(set_circuit(&mut c.s, c.symbol, ""), Vec::<String>::new());
    assert_eq!(shown(&c.s, 1, c.symbol), "");
    assert_eq!(user_spaces(&c.s, c.symbol), "");
    run(&mut c.s, "edit.undo", json!({}));
    assert_eq!(snapshot(&c.s).document, before.document);
    // "no breaker with this name" is the rules' word too.
    let garage = put(&mut c.s, Part::new("symbol-1", (8.0, 1.0)).named("Garage"));
    assert_eq!(shown(&c.s, 1, garage), "no breaker with this name");
    set_circuit(&mut c.s, garage, "");
    assert_eq!(shown(&c.s, 1, garage), "");
}

/// A cleared name takes off the label only while the label is what the symbol says. No command leaves other words on a named symbol, so one edit changes both here, as an edit of
/// a drawing made elsewhere can.
#[test]
fn a_cleared_circuit_leaves_words_that_are_not_the_label() {
    let mut c = circuit();
    let words = "Space 1 \u{b7} Kitchen, back wall";
    c.s.edit("test: other words and no name", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let at = page.shapes.iter().position(|shape| shape.id == c.symbol).unwrap();
        let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
        shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() }));
        let name = CellAddr::in_row("Property", None, RowKey::name("Circuit"), "Value");
        Arc::make_mut(&mut shape.sheet).set_cell(&name, text_cell("")).unwrap();
        Ok(())
    })
    .unwrap();
    assert_eq!(shown(&c.s, 1, c.symbol), words);
    assert_eq!(user_spaces(&c.s, c.symbol), "", "the cell of the rules is theirs still");
}

#[test]
fn a_pasted_symbol_keeps_its_own_words_and_a_pasted_label_is_written_without_a_word() {
    let (mut s, kitchen, own) = nameless();
    set_text(&mut s, own, "Lights");
    let named = put(&mut s, Part::new("symbol-1", (8.0, 3.0)).named("Kitchen"));
    run(&mut s, "edit.copy", json!({"ids": [own, named]}));
    // The breaker goes before the paste, so the copied label is out of date when it arrives.
    assert_eq!(run_noted(&mut s, "shape.delete", json!({"ids": [kitchen]})), Vec::<String>::new());
    let answer = run(&mut s, "edit.paste", json!({}));
    let ids: Vec<u32> = answer["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect();
    assert_eq!(notes(&answer), Vec::<String>::new());
    assert_eq!(shown(&s, 1, ids[0]), "Lights");
    assert_eq!(shown(&s, 1, ids[1]), "no breaker with this name");
    assert_eq!(shown(&s, 1, own), "Lights");
}

/// The shapes of the first page of a drawing that say `words`.
fn saying(s: &Session, words: &str) -> Vec<u32> {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap();
    page.shapes.iter().map(|shape| shape.id).filter(|id| shown(s, page.id, *id) == words).collect()
}

#[test]
fn own_words_on_a_symbol_stay_through_a_save_and_a_reopen() {
    for name in ["words.diacraft", "words.odg"] {
        let mut s = blank_session();
        let drop = |s: &mut Session, master: &str, x: f64, y: f64| {
            let answer = run(s, "shape.drop", json!({"master": format!("residential-equipment.{master}"), "page": 1, "x": x, "y": y}));
            u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
        };
        drop(&mut s, "enclosure-12", E.0, E.1);
        let symbol = drop(&mut s, "single-pole-symbol", 7.0, 8.0);
        set_text(&mut s, symbol, "Lights upstairs");
        let dir = Dir::new();
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": path}));
        let found = saying(&t, "Lights upstairs");
        assert_eq!(found.len(), 1, "{name}: the words are in the file");
        // An edit of the panel after the reopen leaves them, and a circuit set on the symbol is still followed.
        let at = space(E, 12, 1);
        let on = t.document().unwrap().pages.get(0).unwrap().id;
        run(&mut t, "shape.drop", json!({"master": "residential-equipment.breaker", "page": on, "x": at.0, "y": at.1}));
        assert_eq!(saying(&t, "Lights upstairs"), found, "{name}");
        let said = run_noted(&mut t, "shapedata.set", json!({"id": found[0], "page": on, "row": "Circuit", "value": "Hall"}));
        assert_eq!(said, [replaced("Lights upstairs")], "{name}");
        assert_eq!(saying(&t, "no breaker with this name"), found, "{name}");
    }
}

#[test]
fn the_directory_lists_every_space() {
    let (mut s, _) = panel(12);
    breaker(&mut s, 12, 1, "Porch lighting");
    breaker(&mut s, 12, 2, "");
    put(&mut s, Part::new("breaker-2", pair(E, 12, 5)).named("Studio"));
    put(&mut s, Part::new("filler", space(E, 12, 11)));
    let directory = put(&mut s, Part::new("directory", (9.0, 4.0)));
    let expect = "Panel (12 spaces)\n1\tPorch lighting\n2\tUnnamed breaker\n3\tSpare\n4\tSpare\n5\tStudio\n6\tSpare\n7\ttied to 5\n8\tSpare\n9\tSpare\n10\tSpare\n11\tFiller\n12\tSpare";
    assert_eq!(shown(&s, 1, directory), expect);

    // It follows the next edit, and a second enclosure has its own heading.
    let second = put(&mut s, enclosure_part((8.5, 6.0), 8));
    put(&mut s, Part::new("breaker-1", space((8.5, 6.0), 8, 4)).named("Hall"));
    let text = shown(&s, 1, directory);
    assert!(text.starts_with("Panel 1 (12 spaces)\n1\tPorch lighting\n"), "{text}");
    assert!(text.contains("\n\nPanel 2 (8 spaces)\n1\tSpare\n2\tSpare\n3\tSpare\n4\tHall\n"), "{text}");

    // The directory of a page with no enclosure lists the drawing's.
    run(&mut s, "page.add", json!({"name": "List"}));
    let on = s.document().unwrap().pages.iter().map(|p| p.id).max().unwrap();
    let far = put_on(&mut s, on, &[Part::new("directory", (4.0, 4.0))])[0];
    assert_eq!(shown(&s, on, far), text);

    // Deleting an enclosure takes its lines out.
    run(&mut s, "shape.delete", json!({"ids": [second], "page": 1}));
    assert_eq!(shown(&s, 1, directory), expect);
}

#[test]
fn a_part_that_is_an_instance_of_a_master_follows_too() {
    let (mut s, _) = panel(12);
    let template = Part::new("breaker-1", (0.0, 0.0)).named("Porch");
    s.edit("test: a master", |d| {
        let master = Master { id: 70, shapes: ShapeList::from_vec(vec![Arc::new(template.shape(5))]), ..Master::default() };
        d.add_master(master).unwrap();
        Ok(())
    })
    .unwrap();
    let at = space(E, 12, 3);
    let id = next_id(page(&s, 1));
    s.edit("test: an instance", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let sheet = Sheet { cells: cells(vec![("PinX", length(at.0 + 0.1)), ("PinY", length(at.1))]), ..Sheet::default() };
        page.push_shape(Arc::new(Shape { master: Some(70), kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(id) }));
        Ok(())
    })
    .unwrap();
    assert!(close(pin(&s, id), at), "{:?}", pin(&s, id));
    assert_eq!(used(&mut s), [(3, u64::from(id))]);
    assert_eq!(inspect(&mut s)["enclosures"][0]["used"][0]["circuit"], "Porch", "the master's name, which the instance does not copy");

    // A second instance is put on the same space: it goes to the nearest free one, and the master is not touched.
    let first = id;
    let id = next_id(page(&s, 1));
    s.edit("test: a second instance", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let sheet = Sheet { cells: cells(vec![("PinX", length(at.0)), ("PinY", length(at.1))]), ..Sheet::default() };
        page.push_shape(Arc::new(Shape { master: Some(70), kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(id) }));
        Ok(())
    })
    .unwrap();
    assert!(close(pin(&s, id), space(E, 12, 1)), "{:?}", pin(&s, id));
    assert!(close(pin(&s, first), at));
    assert!(s.document().unwrap().master(70).is_some());
}

// ------------------------------------------------------------------------------------------------------------------ panel.inspect

#[test]
fn panel_inspect_answers_the_spaces_the_symbols_and_the_conflicts() {
    let mut s = blank_session();
    assert_eq!(inspect(&mut s), json!({"enclosures": [], "symbols": [], "conflicts": [], "cut": false}));
    let enclosure = put(&mut s, enclosure_part(E, 8));
    let a = put(&mut s, Part::new("breaker-2", pair(E, 8, 1)).named("Studio").feeding("Sockets"));
    let filler = put(&mut s, Part::new("filler", space(E, 8, 2)));
    let before = snapshot(&s);
    let found = inspect(&mut s);
    assert_eq!(snapshot(&s), before, "a query changes nothing");
    assert_eq!(
        found["enclosures"],
        json!([{
            "id": enclosure, "page": 1, "spaces": 8,
            "used": [
                {"space": 1, "part": a, "kind": "breaker-2", "circuit": "Studio", "load": "Sockets"},
                {"space": 2, "part": filler, "kind": "filler", "circuit": "", "load": ""},
                {"space": 3, "part": a, "kind": "breaker-2", "circuit": "Studio", "load": "Sockets"},
            ],
            "free": [4, 5, 6, 7, 8],
        }])
    );
    assert_eq!(found["cut"], false);

    // One page, and a page that is not there.
    run(&mut s, "page.add", json!({"name": "Two"}));
    let on = s.document().unwrap().pages.iter().map(|p| p.id).max().unwrap();
    put_on(&mut s, on, &[enclosure_part(E, 12)]);
    assert_eq!(inspect(&mut s)["enclosures"].as_array().unwrap().len(), 2);
    assert_eq!(run(&mut s, "panel.inspect", json!({"page": on}))["enclosures"][0]["spaces"], 12);
    assert_eq!(run(&mut s, "panel.inspect", json!({"page": 1}))["enclosures"][0]["spaces"], 8);
    let refused = s.execute("panel.inspect", &json!({"page": 99})).unwrap_err();
    assert!(refused.to_string().contains("there is no page 99"), "{refused}");
}

#[test]
fn a_box_with_a_wrong_number_of_spaces_is_no_enclosure() {
    let mut s = blank_session();
    for spaces in [0.0, 6.0, 12.5, 1.0e12, -8.0] {
        let mut part = enclosure_part(E, 12);
        part.spaces = Some(spaces);
        put(&mut s, part);
    }
    let mut turned = enclosure_part(E, 12);
    turned.angle = 0.4;
    put(&mut s, turned);
    let at = space(E, 12, 1);
    let id = put(&mut s, Part::new("breaker-1", (at.0 + 0.1, at.1)));
    assert!(close(pin(&s, id), (at.0 + 0.1, at.1)), "no space to snap to");
    assert_eq!(inspect(&mut s)["enclosures"], json!([]));
}

#[test]
fn one_edit_writes_at_most_64_directories() {
    let (mut s, _) = panel(8);
    let a = breaker(&mut s, 8, 1, "A");
    // Each directory holds the whole list, so the writes of one edit are bounded by their number.
    let parts: Vec<Part> = (0..70).map(|n| Part::new("directory", (1.0 + f64::from(n) * 0.1, 1.0))).collect();
    let ids = put_on(&mut s, 1, &parts);
    let placeholders = ids.iter().filter(|id| shown(&s, 1, **id) == "Panel Directory").count();
    assert_eq!(placeholders, 6, "64 are written by the edit that brought them");

    let said = run_noted(&mut s, "shapedata.set", json!({"id": a, "page": 1, "row": "Circuit", "value": "B"}));
    assert!(said.iter().any(|n| n.contains("limit")), "{said:?}");
    let renamed = ids.iter().filter(|id| shown(&s, 1, **id).contains("1\tB")).count();
    assert_eq!(renamed, 64);
}

#[test]
fn the_rules_stop_at_their_limits_and_say_so() {
    let mut s = blank_session();
    let many: Vec<Part> = (0..65).map(|n| enclosure_part((f64::from(n % 8) * 4.0 + 2.0, f64::from(n / 8) * 5.0 + 3.0), 8)).collect();
    let said = {
        let first = next_id(page(&s, 1));
        s.edit("test: many enclosures", |d| {
            let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
            for (n, part) in (0_u32..).zip(&many) {
                page.push_shape(Arc::new(part.shape(first + n)));
            }
            Ok(())
        })
        .unwrap();
        run_noted(&mut s, "shape.move", json!({"ids": [first], "dx": 0.01, "dy": 0.0}))
    };
    assert!(said.iter().any(|n| n.contains("limit")), "{said:?}");
    let found = inspect(&mut s);
    assert_eq!(found["enclosures"].as_array().unwrap().len(), 64);
    assert_eq!(found["cut"], true);
}

// ------------------------------------------------------------------------------------------------------------------ hostile

fn hostile_part() -> impl Strategy<Value = Part> {
    let word = prop::sample::select(vec![
        "enclosure-8",
        "enclosure-12",
        "enclosure-24",
        "breaker-1",
        "breaker-2",
        "filler",
        "symbol-1",
        "symbol-2",
        "load",
        "directory",
        "enclosure-99",
        "",
        "  breaker-1  ",
    ]);
    let coordinate = prop_oneof![-20.0..30.0_f64, Just(f64::NAN), Just(f64::INFINITY), Just(1.0e300), Just(-1.0e300), Just(0.0),];
    let spaces = prop_oneof![Just(None), prop::sample::select(vec![8.0, 12.0, 24.0, 0.0, -1.0, 1.0e18, 12.0000001]).prop_map(Some)];
    let name = prop_oneof![
        Just(String::new()),
        "[a-z ]{0,6}",
        Just("x".repeat(1_000)),
        Just("\u{1}\n\t\u{fffe}Kitchen".to_owned()),
        Just("Kitchen".to_owned()),
    ];
    let size = prop_oneof![Just((1.08, 0.48)), Just((3.4, 4.32)), Just((0.0, 0.0)), Just((-1.0, 3.0)), Just((1.0e290, 1.0e290))];
    (word, coordinate.clone(), coordinate, spaces, name, size, prop_oneof![Just(0.0), Just(1.57), Just(f64::NAN)], prop::bool::ANY).prop_map(
        |(word, x, y, spaces, name, size, angle, flag)| {
            let mut part = Part::new(word, (x, y));
            part.size = size;
            part.spaces = spaces;
            part.circuit = Some(name.clone());
            part.load = Some(name);
            part.angle = angle;
            part.conflict = Some(if flag { 1.0 } else { 0.0 });
            part
        },
    )
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, ..ProptestConfig::default() })]

    #[test]
    fn a_hostile_panel_never_panics_or_grows(parts in prop::collection::vec(hostile_part(), 1..24), moves in prop::collection::vec((0_usize..24, -3.0..3.0_f64, -3.0..3.0_f64), 0..4)) {
        let mut s = blank_session();
        let first = next_id(page(&s, 1));
        let made = s.edit("test: hostile parts", |d| {
            let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
            for (n, part) in (0_u32..).zip(&parts) {
                page.push_shape(Arc::new(part.shape(first + n)));
            }
            Ok(())
        });
        // An edit of hostile numbers may be refused in words; it never panics and leaves a valid session.
        let _ = made;
        let count = page(&s, 1).shapes.len();
        for (index, dx, dy) in moves {
            let id = first + u32::try_from(index % parts.len()).unwrap();
            let _ = s.execute("shape.move", &json!({"ids": [id], "dx": dx, "dy": dy}));
            prop_assert_eq!(page(&s, 1).shapes.len(), count, "a move changes no shapes");
        }
        let before = page(&s, 1).shapes.len();
        let found = s.execute("panel.inspect", &json!({})).unwrap();
        prop_assert!(found["enclosures"].as_array().unwrap().len() <= 64);
        prop_assert!(found["symbols"].as_array().unwrap().len() <= 1024);
        prop_assert_eq!(page(&s, 1).shapes.len(), before);
        // A name is never shown longer than its cut.
        for shape in page(&s, 1).shapes.iter() {
            let text = diacraft_engine::draw::shown_text_view(s.document().unwrap(), 1, shape.id).unwrap().chars;
            prop_assert!(text.chars().count() <= 100_000, "{}", text.chars().count());
        }
        prop_assert!(check_session(&s).is_ok());
    }
}
