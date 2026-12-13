//! A connector's end glued to another connector or a line, in `.odg` files (the owner's rulings
//! Q-CG1 and Q-CG2 of 2026-12-05, both as the spec is written).
//!
//! * A line DiaCraft draws (1-D) is written as a `draw:line` with the glue point its connection row is (the owner's ruling (b1) of 2026-12-10), the end glued to it
//!   naming that point, in a new file and in a save in place; and a `draw:line` of a file that is saved in place gets the row as a `draw:glue-point` in LibreOffice's own form. LibreOffice
//!   places such a point of a line on the box the line takes up on the page, in the page's axes (measured on LibreOffice 26.8.3.1, 2026-12-10), and so do the writer and the reader.
//! * An end glued to a connector DiaCraft wrote is written free at the place DiaCraft draws it, with no `draw:end-shape`, and the glue rides in DiaCraft's data: read again, the end
//!   is glued while the markup still puts it where the glue does, and free at the markup's place when another program moved it.
//! * An end whose `draw:end-shape` names a `draw:connector` (LibreOffice's own connector-to-connector glue) reads as point glue to a row added on that connector at the place the file
//!   draws the end.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SectionKey, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::connection_points;
use serde_json::json;

use crate::edit::{drop_shape, id_of as made_id};
use crate::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, open_drawing};
use crate::{blank_session, run};

type P = (f64, f64);

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-4
}

fn near_point(a: P, b: P) -> bool {
    near(a.0, b.0) && near(a.1, b.1)
}

fn rectangle(name: &str, id: &str, (x, y, w, h): (f64, f64, f64, f64)) -> String {
    format!(
        r#"<draw:rect draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="{name}" xml:id="{id}" draw:id="{id}" svg:width="{w}cm" svg:height="{h}cm" svg:x="{x}cm" svg:y="{y}cm"><text:p/></draw:rect>"#
    )
}

/// A straight connector called `name` with the ids `id`, glued as `glue` says (verbatim), from (`x1`, `y1`) to (`x2`, `y2`) cm from the page's top left.
fn connector(name: &str, id: &str, glue: &str, (x1, y1, x2, y2): (f64, f64, f64, f64)) -> String {
    format!(
        r#"<draw:connector draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="{name}" xml:id="{id}" draw:id="{id}" draw:type="line" {glue} svg:x1="{x1}cm" svg:y1="{y1}cm" svg:x2="{x2}cm" svg:y2="{y2}cm" svg:d="M {} {} L {} {}" svg:viewBox="0 0 {} {}"><text:p/></draw:connector>"#,
        x1 * 1000.0,
        y1 * 1000.0,
        x2 * 1000.0,
        y2 * 1000.0,
        (x2 * 1000.0).max(x1 * 1000.0) + 1.0,
        (y2 * 1000.0).max(y1 * 1000.0) + 1.0
    )
}

fn line(name: &str, id: &str, (x1, y1, x2, y2): (f64, f64, f64, f64)) -> String {
    format!(
        r#"<draw:line draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="{name}" xml:id="{id}" draw:id="{id}" svg:x1="{x1}cm" svg:y1="{y1}cm" svg:x2="{x2}cm" svg:y2="{y2}cm"><text:p/></draw:line>"#
    )
}

/// The `Connect` rows of the first page by the shapes' names: (connector, end, target, part).
fn glue_by_name(d: &Document) -> Vec<(String, &'static str, String, u32)> {
    let page = d.pages.get(0).unwrap();
    let name = |id: u32| page.shapes.iter().find(|s| s.id == id).and_then(|s| s.name_u.as_deref()).unwrap_or("?").to_owned();
    let mut list: Vec<(String, &'static str, String, u32)> = page
        .connects
        .iter()
        .map(|c| {
            (
                name(c.from_sheet),
                if c.from_cell.as_deref().is_some_and(|f| f.starts_with("Begin")) { "begin" } else { "end" },
                name(c.to_sheet),
                c.to_part.unwrap_or(0),
            )
        })
        .collect();
    list.sort();
    list
}

/// What a cell directly under shape `id` of the first page is, by inheritance: an `.odg` drawing's first page is not numbered 1.
fn num(d: &Document, id: u32, cell: &str) -> f64 {
    let at = d.find_shape(Owner::Page(d.pages.get(0).unwrap().id), id).unwrap_or_else(|| panic!("no shape {id} on the first page"));
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::direct(cell)).unwrap_or_else(|| panic!("shape {id} has no {cell}"));
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or_else(|| panic!("shape {id}: {cell} holds no number"))
}

fn end_at(d: &Document, id: u32, which: &str) -> P {
    (num(d, id, &format!("{which}X")), num(d, id, &format!("{which}Y")))
}

/// The connection points of shape `id` on the first page, on the page in the drawing's units.
fn points_of(d: &Document, id: u32) -> Vec<(u32, P)> {
    let page = d.pages.get(0).unwrap().id;
    connection_points(d, page, id).into_iter().map(|p| (p.index, (p.x, p.y))).collect()
}

fn cell_formula(d: &Document, id: u32, name: &str) -> Option<String> {
    let at = d.find_shape(Owner::Page(d.pages.get(0).unwrap().id), id).unwrap();
    Resolver::new(d)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct(name))
        .and_then(|f| f.value.cell.and_then(|c| c.formula.text().map(str::to_owned)))
}

/// Whether the row `ix` of shape `id` holds plain values in `X` and `Y`.
fn row_is_plain(d: &Document, id: u32, ix: u32) -> bool {
    let at = d.find_shape(Owner::Page(d.pages.get(0).unwrap().id), id).unwrap();
    let rows = Resolver::new(d).effective_rows(&SheetRef::Shape(at), &SectionKey::new("Connection", None)).unwrap_or_default();
    rows.iter().filter(|row| matches!(&row.key, diacraft_doc::RowKey::Ix(i) if *i == ix)).all(|row| {
        ["X", "Y"].iter().all(|name| {
            row.cells.iter().find(|(n, _)| n.as_str() == *name).is_some_and(|(_, r)| r.value.cell.is_some_and(|c| c.formula.text().is_none()))
        })
    })
}

/// The start tag of the first element `<tag ` in `content`.
fn tag_of(content: &str, tag: &str) -> String {
    let at = content.find(&format!("<{tag} ")).unwrap_or_else(|| panic!("no {tag} in {content}"));
    content[at..at + content[at..].find('>').expect("a tag's end")].to_owned()
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let at = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    Some(tag[at..at + tag[at..].find('"')?].to_owned())
}

fn number_of(text: &str) -> f64 {
    text.trim_end_matches(|c: char| c.is_ascii_alphabetic() || c == '%').parse().unwrap_or_else(|_| panic!("a length: {text}"))
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ V11

/// The first hand-written file: a level connector C1 from (2, 5) to (10, 5) cm and C2 from (4, 10) cm whose `draw:end-shape` names C1, its end written at (6, 5) cm.
fn libreoffice_glue(end: (f64, f64)) -> Drawing {
    Drawing::new().page(&format!(
        "{}{}",
        connector("C1", "c1", "", (2.0, 5.0, 10.0, 5.0)),
        connector("C2", "c2", r#"draw:end-shape="c1""#, (4.0, 10.0, end.0, end.1)),
    ))
}

#[test]
fn v11_an_end_that_libreoffice_glued_to_a_connector_reads_as_point_glue_to_a_row_added_there() {
    let dir = Dir::new();
    let s = open_drawing(&dir, &libreoffice_glue((6.0, 5.0)));
    let d = s.document().unwrap();
    let (c1, c2) = (id_of(d, 0, "C1"), id_of(d, 0, "C2"));
    let glued = glue_by_name(d);
    assert!(glued.contains(&("C2".to_owned(), "end", "C1".to_owned(), 100)), "point glue to the first row added: {glued:?}");
    assert!(!glued.iter().any(|g| g.3 == 3), "no whole-shape glue on a connector: {glued:?}");
    // A connector read from a file has the four standard points of its frame, and the middle of its line is two of them (top and bottom, rows 0 and 2): the end the file draws
    // there takes the first, as an end let go at a connection point does, and no row is added.
    let points = points_of(d, c1);
    assert_eq!(points.len(), 4, "the four standard points, none added: {points:?}");
    assert!(near_point(points[0].1, end_at(d, c2, "End")), "row 0 is where the file draws the end: {points:?} {:?}", end_at(d, c2, "End"));
    assert!(cell_formula(d, c2, "EndX").is_some_and(|f| f.contains("Connections")), "the end holds the point-glue formula");
}

#[test]
fn v11_an_end_written_off_the_connector_is_taken_where_the_file_draws_it() {
    let dir = Dir::new();
    let s = open_drawing(&dir, &libreoffice_glue((7.0, 8.0)));
    let d = s.document().unwrap();
    let (c1, c2) = (id_of(d, 0, "C1"), id_of(d, 0, "C2"));
    let glued = glue_by_name(d);
    assert!(glued.contains(&("C2".to_owned(), "end", "C1".to_owned(), 104)), "point glue to the row added after the four standard ones: {glued:?}");
    assert!(!glued.iter().any(|g| g.3 == 3), "no whole-shape glue on a connector: {glued:?}");
    let points = points_of(d, c1);
    assert_eq!(points.len(), 5, "{points:?}");
    assert!(near_point(points[4].1, end_at(d, c2, "End")), "the file's place is taken as it is: {points:?}");
    assert!(row_is_plain(d, c1, 4), "plain values in the connector's frame");
    // The file as read holds no change of its own: a save of it is no edit.
    let mut s = s;
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["edited"], false, "{saved}");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ V10

/// The drawing as a session: rectangles A, B and D, C1 from A to B (level), and C2 from D to a free place, its end then glued to C1 at (3, 6).
fn world() -> (Session, u32, u32) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 2.0, 6.0);
    let b = drop_shape(&mut s, "legacy.rectangle", 6.0, 6.0);
    let d = drop_shape(&mut s, "legacy.rectangle", 3.0, 3.0);
    let c1 = made_id(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}})));
    let c2 = made_id(&run(&mut s, "connector.add", json!({"from": {"id": d}, "to": {"x": 3.0, "y": 5.0}})));
    run(&mut s, "connector.reconnect", json!({"id": c2, "end": "end", "target": {"id": c1, "x": 3.0, "y": 6.02}}));
    (s, c1, c2)
}

fn page_height(d: &Document) -> f64 {
    let at = SheetRef::Page(d.pages.get(0).unwrap().id);
    Resolver::new(d)
        .resolve(&at, &CellAddr::direct("PageHeight"))
        .and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        .unwrap()
}

/// The start tag of the connector called `name` in `content`.
fn connector_tag(content: &str, name: &str) -> String {
    content
        .match_indices("<draw:connector ")
        .map(|(at, _)| content[at..at + content[at..].find('>').expect("a tag's end")].to_owned())
        .find(|t| t.contains(&format!("draw:name=\"{name}\"")))
        .unwrap_or_else(|| panic!("no connector {name}"))
}

#[test]
fn v10_an_end_glued_to_a_connector_is_written_free_where_it_is_drawn_and_the_glue_rides_in_the_data() {
    let (mut s, c1, c2) = world();
    let dir = Dir::new();
    let path = dir.path("glue.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let bytes = dir.read("glue.odg");
    let content = content_of(&bytes);
    let tag = connector_tag(&content, &format!("Connector.{c2}"));
    assert_eq!(attr(&tag, "draw:end-shape"), None, "no end-shape: LibreOffice would move the end to the connector's own place: {tag}");
    assert_eq!(attr(&tag, "draw:end-glue-point"), None, "{tag}");
    assert!(attr(&tag, "draw:start-shape").is_some(), "the begin is glued to its box as before: {tag}");
    let d = s.document().unwrap();
    let height = page_height(d);
    let (x2, y2) = (number_of(&attr(&tag, "svg:x2").unwrap()), number_of(&attr(&tag, "svg:y2").unwrap()));
    let unit = attr(&tag, "svg:x2").unwrap();
    let per_inch = if unit.ends_with("cm") {
        2.54
    } else if unit.ends_with("mm") {
        25.4
    } else {
        1.0
    };
    assert!(near(x2 / per_inch, 3.0) && near(y2 / per_inch, height - 6.0), "the end is written where it is drawn: {tag}");
    // Opened again, the end is glued to the row again.
    let back = open_bytes_in(&dir, "again.odg", &bytes);
    let d = back.document().unwrap();
    let (c1b, c2b) = (id_of(d, 0, &format!("Connector.{c1}")), id_of(d, 0, &format!("Connector.{c2}")));
    let glued = glue_by_name(d);
    assert!(glued.contains(&(format!("Connector.{c2}"), "end", format!("Connector.{c1}"), 100)), "glued again: {glued:?}");
    assert!(near_point(end_at(d, c2b, "End"), (3.0, 6.0)), "{:?}", end_at(d, c2b, "End"));
    assert_eq!(points_of(d, c1b).len(), 1, "C1's added row came back");
    // Another program moved the end: the markup stands, and the end is free at its place.
    let written = attr(&tag, "svg:x2").unwrap();
    let suffix: String = written.chars().skip_while(|c| c.is_ascii_digit() || matches!(c, '.' | '-')).collect();
    let moved = content.replacen(&format!("svg:x2=\"{written}\""), &format!("svg:x2=\"{}{suffix}\"", number_of(&written) + per_inch), 1);
    assert_ne!(moved, content, "the end was moved by hand");
    let edited = crate::conn_points_files::with_content(&bytes, &moved);
    let again = open_bytes_in(&dir, "moved.odg", &edited);
    let d = again.document().unwrap();
    let c2m = id_of(d, 0, &format!("Connector.{c2}"));
    let glued = glue_by_name(d);
    assert!(!glued.iter().any(|g| g.0 == format!("Connector.{c2}") && g.1 == "end"), "the end is free: {glued:?}");
    assert!(near_point(end_at(d, c2m, "End"), (4.0, 6.0)), "free at the markup's place: {:?}", end_at(d, c2m, "End"));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ V9

/// The place at the share `t` of the way from `a` to `b`.
fn along(a: P, b: P, t: f64) -> P {
    (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1))
}

/// A connector from the shape `from` glued to a point of the line `line` at `at` (inches, y up).
fn glue_to_line(s: &mut Session, from: u32, line: u32, at: P) -> u32 {
    made_id(&run(s, "connector.add", json!({"from": {"id": from}, "to": {"id": line, "x": at.0, "y": at.1}})))
}

fn draw_line(s: &mut Session, from: P, to: P) -> u32 {
    made_id(&run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[from.0, from.1], [to.0, to.1]]})))
}

/// A rectangle, a line drawn from `from` to `to`, and a connector from the rectangle glued to the line at the share `t` of its length: the session, the rectangle, the line and the connector.
fn line_and_connector(from: P, to: P, t: f64) -> (Session, u32, u32, u32) {
    let mut s = blank_session();
    let d = drop_shape(&mut s, "legacy.rectangle", 1.0, 1.0);
    let l = draw_line(&mut s, from, to);
    let c = glue_to_line(&mut s, d, l, along(from, to, t));
    (s, d, l, c)
}

/// The first `draw:line` of `content`, from its start tag to its end tag.
fn line_element(content: &str) -> &str {
    let at = content.find("<draw:line ").expect("a line");
    let end = at + content[at..].find("</draw:line>").unwrap_or_else(|| panic!("a line with no children: {}", &content[at..]));
    &content[at..end]
}

/// The `draw:glue-point` elements of `inside`: each one's id, and its `svg:x` and `svg:y` in centimetres.
fn glue_points_in(inside: &str) -> Vec<(String, P)> {
    inside
        .match_indices("<draw:glue-point ")
        .map(|(at, _)| {
            let tag = &inside[at..at + inside[at..].find('>').expect("a tag's end")];
            let length = |name: &str| {
                let text = attr(tag, name).unwrap_or_else(|| panic!("no {name}: {tag}"));
                assert!(text.ends_with("cm"), "LibreOffice's own form is in centimetres: {tag}");
                number_of(&text)
            };
            (attr(tag, "draw:id").expect("an id"), (length("svg:x"), length("svg:y")))
        })
        .collect()
}

/// Where LibreOffice measures a point at the share `t` along a line from `a` to `b` (inches, y up): the `svg:x` and `svg:y` of a `draw:glue-point` in centimetres, from the centre of the box
/// the line takes up on the page (10 cm is the whole box, y down), 0 along an axis the box has no length on.
fn in_the_pages_box(a: P, b: P, t: f64) -> P {
    let side = |d: f64| if d.abs() < 1.0e-6 { 0.0 } else { d.signum() };
    (10.0 * (t - 0.5) * side(b.0 - a.0), -10.0 * (t - 0.5) * side(b.1 - a.1))
}

/// The one glue point of the one line of `content`, which must have the id 4 and be at `want`.
fn assert_one_point_at(content: &str, want: P) {
    let points = glue_points_in(line_element(content));
    assert_eq!(points.len(), 1, "{points:?} in {content}");
    assert_eq!(points[0].0, "4", "{points:?}");
    assert!(near_point(points[0].1, want), "{points:?} want {want:?}");
}

/// The connector `name` of `content` is glued at its end to the line, at the glue id `point`.
fn assert_end_named(content: &str, name: &str, point: &str) {
    let tag = connector_tag(content, name);
    assert_eq!(attr(&tag, "draw:end-shape"), attr(line_element(content), "draw:id"), "{tag}");
    assert_eq!(attr(&tag, "draw:end-glue-point").as_deref(), Some(point), "{tag}");
}

/// The part of the connector `name`'s end glue in `d` and the place of its end.
fn end_glue(d: &Document, name: &str) -> (Vec<u32>, P) {
    let id = id_of(d, 0, name);
    (glue_by_name(d).into_iter().filter(|g| g.0 == name && g.1 == "end").map(|g| g.3).collect(), end_at(d, id, "End"))
}

/// The end of the connector `name` is glued to the part `part` and is at `at`.
fn assert_glued_at(d: &Document, name: &str, part: u32, at: P) {
    let (parts, end) = end_glue(d, name);
    assert_eq!(parts, [part], "{:?}", glue_by_name(d));
    assert!(near_point(end, at), "{end:?} want {at:?}");
}

/// `content` without any attribute of DiaCraft's own, as another program writes the file.
fn without_diacraft_data(content: &str) -> String {
    let mut out = String::with_capacity(content.len());
    let mut rest = content;
    while let Some(at) = rest.find(" diacraft:") {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        let open = tail.find('"').expect("an attribute's value");
        let close = tail[open + 1..].find('"').expect("its end");
        rest = &tail[open + close + 2..];
    }
    out.push_str(rest);
    out
}

#[test]
fn v9_an_end_glued_to_a_line_drawn_in_diacraft_is_written_at_its_place_and_glued_again_on_reading() {
    let (mut s, _, _, c) = line_and_connector((2.0, 6.0), (6.0, 6.0), 0.25);
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({ "path": dir.path("line.odg") }));
    let bytes = dir.read("line.odg");
    let content = content_of(&bytes);
    // A line DiaCraft draws is a `draw:line`, and the connection point added to it is its `draw:glue-point`, with the id 4: the line's rows are its own, from row 0.
    assert_eq!(content.matches("<draw:line ").count(), 1, "{content}");
    assert_one_point_at(&content, (-2.5, 0.0));
    assert!(content.contains(r#"diacraft:glue="own""#), "{content}");
    let name = format!("Connector.{c}");
    assert_end_named(&content, &name, "4");
    let back = open_bytes_in(&dir, "again.odg", &bytes);
    assert_glued_at(back.document().unwrap(), &name, 100, (3.0, 6.0));
}

#[test]
fn v9_the_glue_point_of_a_line_that_runs_any_way_is_written_on_the_box_it_takes_up_on_the_page() {
    // Slanting down and up, upright, and drawn from right to left. LibreOffice puts the point on the page's box, not on the line's own frame.
    for (from, to) in [((2.0, 6.0), (6.0, 4.0)), ((2.0, 4.0), (6.0, 6.0)), ((3.0, 7.0), (3.0, 3.0)), ((6.0, 6.0), (2.0, 6.0))] {
        let (mut s, _, _, c) = line_and_connector(from, to, 0.25);
        let dir = Dir::new();
        run(&mut s, "file.save_as", json!({ "path": dir.path("line.odg") }));
        let bytes = dir.read("line.odg");
        let content = content_of(&bytes);
        assert_one_point_at(&content, in_the_pages_box(from, to, 0.25));
        let name = format!("Connector.{c}");
        assert_end_named(&content, &name, "4");
        let back = open_bytes_in(&dir, "again.odg", &bytes);
        assert_glued_at(back.document().unwrap(), &name, 100, along(from, to, 0.25));
        // Without DiaCraft's data the point is the line's fifth row (after the four every shape has), at the same place.
        let foreign = crate::conn_points_files::with_content(&bytes, &without_diacraft_data(&content));
        let other = open_bytes_in(&dir, "foreign.odg", &foreign);
        assert_glued_at(other.document().unwrap(), &name, 104, along(from, to, 0.25));
    }
}

#[test]
fn v9_a_second_point_on_a_line_of_a_diacraft_file_is_added_beside_the_first_when_the_file_is_saved_in_place() {
    let (mut s, d, l, c) = line_and_connector((2.0, 6.0), (6.0, 6.0), 0.25);
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({ "path": dir.path("line.odg") }));
    let mut s = open_bytes_in(&dir, "again.odg", &dir.read("line.odg"));
    let second = glue_to_line(&mut s, d, l, (5.0, 6.0));
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["edited"], true, "{saved}");
    let bytes = dir.read("again.odg");
    let content = content_of(&bytes);
    let points = glue_points_in(line_element(&content));
    assert_eq!(points.iter().map(|p| p.0.as_str()).collect::<Vec<_>>(), ["4", "5"], "{content}");
    assert!(near_point(points[0].1, (-2.5, 0.0)) && near_point(points[1].1, (2.5, 0.0)), "{points:?}");
    let (first, second) = (format!("Connector.{c}"), format!("Connector.{second}"));
    assert_end_named(&content, &first, "4");
    assert_end_named(&content, &second, "5");
    let back = open_bytes_in(&dir, "third.odg", &bytes);
    assert_glued_at(back.document().unwrap(), &first, 100, (3.0, 6.0));
    assert_glued_at(back.document().unwrap(), &second, 101, (5.0, 6.0));
}

#[test]
fn v9_a_line_saved_with_nothing_glued_to_it_takes_its_glue_point_when_the_file_is_saved_in_place() {
    let mut s = blank_session();
    drop_shape(&mut s, "legacy.rectangle", 1.0, 1.0);
    draw_line(&mut s, (2.0, 6.0), (6.0, 4.0));
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({ "path": dir.path("line.odg") }));
    assert!(!content_of(&dir.read("line.odg")).contains("<draw:glue-point "), "a line with no point has no glue point");
    let mut s = open_bytes_in(&dir, "again.odg", &dir.read("line.odg"));
    let shapes = &s.document().unwrap().pages.get(0).unwrap().shapes;
    let one_d = |line: bool| shapes.iter().find(|s| s.sheet.cell("BeginX").is_some() == line).unwrap().id;
    let (d, l) = (one_d(false), one_d(true));
    let c = glue_to_line(&mut s, d, l, (3.0, 5.5));
    run(&mut s, "file.save", json!({}));
    let bytes = dir.read("again.odg");
    let content = content_of(&bytes);
    assert_one_point_at(&content, (-2.5, -2.5));
    let name = format!("Connector.{c}");
    assert_end_named(&content, &name, "4");
    let back = open_bytes_in(&dir, "third.odg", &bytes);
    assert_glued_at(back.document().unwrap(), &name, 100, (3.0, 5.5));
}

#[test]
fn v9_turning_a_line_of_a_file_writes_its_glue_point_again_for_the_way_it_runs_now() {
    let (mut s, _, l, c) = line_and_connector((2.0, 6.0), (6.0, 6.0), 0.25);
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({ "path": dir.path("line.odg") }));
    let mut s = open_bytes_in(&dir, "again.odg", &dir.read("line.odg"));
    run(&mut s, "shape.rotate", json!({"ids": [l], "by": 90}));
    let (a, b) = (end_at(s.document().unwrap(), l, "Begin"), end_at(s.document().unwrap(), l, "End"));
    run(&mut s, "file.save", json!({}));
    let bytes = dir.read("again.odg");
    let content = content_of(&bytes);
    assert_one_point_at(&content, in_the_pages_box(a, b, 0.25));
    let name = format!("Connector.{c}");
    assert_end_named(&content, &name, "4");
    let back = open_bytes_in(&dir, "third.odg", &bytes);
    assert_glued_at(back.document().unwrap(), &name, 100, along(a, b, 0.25));
}

/// The start tag `tag` with the lengths `names` moved by `inches`, each in the unit it was written in.
fn shifted(tag: &str, names: &[&str], inches: f64) -> String {
    let mut out = tag.to_owned();
    for name in names {
        let written = attr(tag, name).unwrap_or_else(|| panic!("no {name} in {tag}"));
        let per_inch = if written.ends_with("cm") {
            2.54
        } else if written.ends_with("mm") {
            25.4
        } else {
            1.0
        };
        let unit: String = written.chars().skip_while(|c| c.is_ascii_digit() || matches!(c, '.' | '-')).collect();
        out = out.replace(&format!(" {name}=\"{written}\""), &format!(" {name}=\"{}{unit}\"", number_of(&written) + inches * per_inch));
    }
    out
}

#[test]
fn v9_a_line_that_libreoffice_moved_keeps_the_connector_glued_to_it() {
    let (mut s, _, _, c) = line_and_connector((2.0, 6.0), (6.0, 6.0), 0.25);
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({ "path": dir.path("line.odg") }));
    let bytes = dir.read("line.odg");
    let content = content_of(&bytes);
    let name = format!("Connector.{c}");
    // What LibreOffice writes once a person drags the line 1 inch down: the line's ends and the glued end move (the file's y runs down), and the glue point goes with the line.
    let (line, connector) = (tag_of(&content, "draw:line"), connector_tag(&content, &name));
    let moved = content.replacen(&line, &shifted(&line, &["svg:y1", "svg:y2"], 1.0), 1);
    let moved = moved.replacen(&connector, &shifted(&connector, &["svg:y2"], 1.0), 1);
    assert_ne!(moved, content, "the line and the end were moved by hand");
    let again = open_bytes_in(&dir, "moved.odg", &crate::conn_points_files::with_content(&bytes, &moved));
    assert_glued_at(again.document().unwrap(), &name, 100, (3.0, 5.0));
    // The same file without DiaCraft's data.
    let foreign = open_bytes_in(&dir, "foreign.odg", &crate::conn_points_files::with_content(&bytes, &without_diacraft_data(&moved)));
    assert_glued_at(foreign.document().unwrap(), &name, 104, (3.0, 5.0));
}

#[test]
fn v9_a_drawn_line_read_from_a_file_and_written_as_a_new_one_has_one_glue_point_for_its_one_row() {
    let (mut s, _, _, c) = line_and_connector((2.0, 6.0), (6.0, 4.0), 0.25);
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({ "path": dir.path("line.odg") }));
    let mut s = open_bytes_in(&dir, "again.odg", &dir.read("line.odg"));
    run(&mut s, "file.save_as", json!({ "path": dir.path("between.diacraft") }));
    let mut s = open_bytes_in(&dir, "native.diacraft", &dir.read("between.diacraft"));
    run(&mut s, "file.save_as", json!({ "path": dir.path("new.odg") }));
    let bytes = dir.read("new.odg");
    let content = content_of(&bytes);
    assert_one_point_at(&content, in_the_pages_box((2.0, 6.0), (6.0, 4.0), 0.25));
    let name = format!("Connector.{c}");
    assert_end_named(&content, &name, "4");
    let back = open_bytes_in(&dir, "third.odg", &bytes);
    assert_glued_at(back.document().unwrap(), &name, 100, (3.0, 5.5));
}

/// A `draw:line` from (`x1`, `y1`) to (`x2`, `y2`) cm with one glue point of id 4 at the lengths (`gx`, `gy`) cm, and a connector whose end names it.
fn line_with_point((x1, y1, x2, y2): (f64, f64, f64, f64), (gx, gy): P) -> Drawing {
    Drawing::new().page(&format!(
        r#"<draw:line draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="L" xml:id="l" draw:id="l" svg:x1="{x1}cm" svg:y1="{y1}cm" svg:x2="{x2}cm" svg:y2="{y2}cm"><draw:glue-point draw:id="4" svg:x="{gx}cm" svg:y="{gy}cm" draw:escape-direction="auto"/><text:p/></draw:line>{}"#,
        connector("C", "c", r#"draw:end-shape="l" draw:end-glue-point="4""#, (1.0, 28.0, 2.0, 27.0)),
    ))
}

#[test]
fn a_glue_point_of_a_line_of_a_file_is_where_libreoffice_puts_the_end_glued_to_it() {
    // The line's ends, the point's `svg:x` and `svg:y`, and where LibreOffice 26.8.3.1 put the end of a connector glued to it (converted without a window, 2026-12-10), in
    // centimetres from the page's top left.
    let cases = [
        ((2.0, 5.0, 10.0, 5.0), (-2.5, 0.0), (4.0, 5.0)),
        ((2.0, 8.0, 10.0, 14.0), (-2.5, 0.0), (4.0, 11.0)),
        ((2.0, 16.0, 10.0, 22.0), (-2.5, -2.5), (4.0, 17.5)),
        ((2.0, 30.0, 10.0, 24.0), (-2.5, 0.0), (4.0, 27.0)),
        ((14.0, 5.0, 14.0, 13.0), (-2.5, 0.0), (14.0, 9.0)),
        ((17.0, 5.0, 17.0, 13.0), (0.0, -2.5), (17.0, 7.0)),
        ((26.0, 16.0, 18.0, 16.0), (-2.5, 0.0), (20.0, 16.0)),
        ((26.0, 26.0, 18.0, 20.0), (-2.5, 0.0), (20.0, 23.0)),
    ];
    for (ends, point, (x, y)) in cases {
        let dir = Dir::new();
        let s = open_drawing(&dir, &line_with_point(ends, point));
        let d = s.document().unwrap();
        let l = id_of(d, 0, "L");
        let found = points_of(d, l).into_iter().find(|p| p.0 == 4).unwrap_or_else(|| panic!("{ends:?}: no row 4"));
        let want = (x / 2.54, page_height(d) - y / 2.54);
        assert!(near_point(found.1, want), "{ends:?} {point:?}: {:?} want {want:?}", found.1);
        assert!(glue_by_name(d).contains(&("C".to_owned(), "end", "L".to_owned(), 104)), "{:?}", glue_by_name(d));
    }
}

#[test]
fn v9_a_slanted_draw_line_of_a_file_gets_the_added_row_where_libreoffice_will_find_it() {
    // From (2, 5) to (10, 11) cm: a place a quarter of the way along is at (4, 6.5) cm, a quarter of the box left of its middle and a quarter above it.
    let drawing = Drawing::new().page(&format!("{}{}", line("L", "l", (2.0, 5.0, 10.0, 11.0)), rectangle("D", "d", (14.0, 20.0, 3.0, 2.0)),));
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing);
    let d = s.document().unwrap();
    let (l, rect) = (id_of(d, 0, "L"), id_of(d, 0, "D"));
    let at = (4.0 / 2.54, page_height(d) - 6.5 / 2.54);
    let c = glue_to_line(&mut s, rect, l, at);
    run(&mut s, "file.save", json!({}));
    let bytes = dir.read("a.odg");
    let content = content_of(&bytes);
    assert_one_point_at(&content, (-2.5, -2.5));
    let name = format!("Connector.{c}");
    assert_end_named(&content, &name, "4");
    let back = open_bytes_in(&dir, "again.odg", &bytes);
    assert_glued_at(back.document().unwrap(), &name, 104, at);
}

#[test]
fn v9_a_line_of_a_file_written_as_a_new_file_keeps_the_added_row_as_a_glue_point() {
    let drawing = Drawing::new().page(&format!("{}{}", line("L", "l", (2.0, 5.0, 10.0, 11.0)), rectangle("D", "d", (14.0, 20.0, 3.0, 2.0)),));
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing);
    let d = s.document().unwrap();
    let (l, rect) = (id_of(d, 0, "L"), id_of(d, 0, "D"));
    let at = (4.0 / 2.54, page_height(d) - 6.5 / 2.54);
    let c = glue_to_line(&mut s, rect, l, at);
    run(&mut s, "file.save_as", json!({ "path": dir.path("between.diacraft") }));
    let mut s = open_bytes_in(&dir, "native.diacraft", &dir.read("between.diacraft"));
    run(&mut s, "file.save_as", json!({ "path": dir.path("new.odg") }));
    let content = content_of(&dir.read("new.odg"));
    assert_one_point_at(&content, (-2.5, -2.5));
    assert_end_named(&content, &format!("Connector.{c}"), "4");
}

#[test]
fn v9_a_draw_line_of_a_file_gets_the_added_row_as_a_glue_point_in_libreoffices_form() {
    let drawing = Drawing::new().page(&format!(
        "{}{}{}",
        line("L", "l", (2.0, 5.0, 10.0, 5.0)),
        rectangle("D", "d", (14.0, 10.0, 3.0, 2.0)),
        connector("C", "c", r#"draw:start-shape="d" draw:start-glue-point="0""#, (15.5, 10.0, 15.5, 8.0)),
    ));
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing);
    let (l, c) = (id_of(s.document().unwrap(), 0, "L"), id_of(s.document().unwrap(), 0, "C"));
    // The place at 4 cm of the line, which runs from 2 to 10 cm: a share of -0.25 of its width from its middle.
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let frame = diacraft_engine::draw::shape_frame(s.document().unwrap(), page, l).unwrap();
    let at = (frame.pin_x - frame.width / 2.0 + 2.0 / 2.54, frame.pin_y);
    run(&mut s, "connector.reconnect", json!({"id": c, "end": "end", "target": {"id": l, "x": at.0, "y": at.1}}));
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["edited"], true, "{saved}");
    let content = content_of(&dir.read("a.odg"));
    let line_at = content.find("<draw:line ").expect("the line");
    let line_end = line_at + content[line_at..].find("</draw:line>").expect("its end");
    let inside = &content[line_at..line_end];
    let glue = tag_of(inside, "draw:glue-point");
    let (x, y) = (number_of(&attr(&glue, "svg:x").expect("an x")), number_of(&attr(&glue, "svg:y").expect("a y")));
    assert_eq!(attr(&glue, "draw:id").as_deref(), Some("4"), "{glue}");
    assert!(near(x, -2.5) && near(y, 0.0), "a share of -0.25 of the frame from its middle is -2.5 cm: {glue}");
    let tag = connector_tag(&content, "C");
    assert_eq!(attr(&tag, "draw:end-shape").as_deref(), Some("l"), "{tag}");
    assert_eq!(attr(&tag, "draw:end-glue-point").as_deref(), Some("4"), "{tag}");
    let back = open_bytes_in(&dir, "again.odg", &dir.read("a.odg"));
    let doc = back.document().unwrap();
    let c_again = id_of(doc, 0, "C");
    assert!(glue_by_name(doc).contains(&("C".to_owned(), "end", "L".to_owned(), 104)), "{:?}", glue_by_name(doc));
    assert!(near_point(end_at(doc, c_again, "End"), at), "{:?} want {at:?}", end_at(doc, c_again, "End"));
}
