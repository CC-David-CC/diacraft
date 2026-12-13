//! A draw.io connector label turned within 3 degrees of its line is laid along it (the
//! turned text, vectors). Every file is built in code from the vector's numbers and opened through `file.open`, as the window does.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, RowKey, Shape, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::{move_shapes, text_block_place};
use diacraft_testkit::mxfile::{ROOT_CELLS, mxfile};
use serde_json::json;

use crate::drawio_save_shapes::{attr, cell, reopen, save, style_of};
use crate::native_common::Dir;
use crate::{blank_session, run};

// ------------------------------------------------------------------------------------------------------------------------------------------------ the files

/// A file of one page `width` by `height` px holding `cells`.
fn file_on(width: u32, height: u32, cells: &str) -> Vec<u8> {
    let page = format!(
        "<diagram id=\"p\" name=\"Page-1\"><mxGraphModel page=\"1\" pageScale=\"1\" pageWidth=\"{width}\" pageHeight=\"{height}\"><root>{ROOT_CELLS}{cells}</root></mxGraphModel></diagram>"
    );
    mxfile(&[page]).into_bytes()
}

/// A shape `id` at (`x`, `y`) in px, `w` by `h`.
fn vtx(id: &str, x: f64, y: f64, w: f64, h: f64) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" as=\"geometry\"/></mxCell>"
    )
}

/// A connector `id` with `style`, the `source` and `target` shapes ("" for none), what is inside its geometry and its own label.
fn edge(id: &str, value: &str, style: &str, source: &str, target: &str, inside: &str) -> String {
    let mut ends = String::new();
    for (name, end) in [("source", source), ("target", target)] {
        if !end.is_empty() {
            ends.push_str(&format!(" {name}=\"{end}\""));
        }
    }
    format!(
        "<mxCell id=\"{id}\" value=\"{value}\" style=\"{style}\" edge=\"1\" parent=\"1\"{ends}><mxGeometry relative=\"1\" as=\"geometry\">{inside}</mxGeometry></mxCell>"
    )
}

/// The label cell `id` of the connector `parent`, with `value`, the extra style keys, and its place along and beside the line.
fn label(id: &str, parent: &str, value: &str, keys: &str, x: f64, y: f64) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{value}\" style=\"edgeLabel;html=1;resizable=0;points=[];{keys}\" vertex=\"1\" connectable=\"0\" parent=\"{parent}\"><mxGeometry x=\"{x}\" y=\"{y}\" relative=\"1\" as=\"geometry\"><mxPoint as=\"offset\"/></mxGeometry></mxCell>"
    )
}

fn point(x: f64, y: f64, role: &str) -> String {
    format!("<mxPoint x=\"{x}\" y=\"{y}\" as=\"{role}\"/>")
}

/// The shape and connector: S, then E from the bottom middle of S to the point (360, 480).
fn v52_cells(label_value: &str, labels: &str, edge_keys: &str) -> String {
    [
        vtx("S", 413.0, 280.0, 111.0, 60.0),
        edge("E", label_value, &format!("exitX=0.5;exitY=1;exitDx=0;exitDy=0;{edge_keys}"), "S", "", &point(360.0, 480.0, "targetPoint")),
        labels.to_owned(),
    ]
    .concat()
}

/// The file with the label cell's `rotation` at `degrees`.
fn v52_file(degrees: &str) -> Vec<u8> {
    let labels = label("L", "E", "Rotated Label", &format!("rotation={degrees};"), -0.0709, -2.0);
    file_on(827, 1169, &v52_cells("", &labels, ""))
}

fn open(bytes: &[u8]) -> (Session, Dir) {
    let dir = Dir::new();
    let mut session = Session::isolated();
    let path = dir.write("labels.drawio", bytes);
    run(&mut session, "file.open", json!({ "path": path }));
    (session, dir)
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ reading a drawing

fn all_shapes(doc: &Document) -> Vec<Arc<Shape>> {
    let mut out = Vec::new();
    let mut stack: Vec<Arc<Shape>> = doc.pages.get(0).map(|p| p.shapes.iter().rev().cloned().collect()).unwrap_or_default();
    while let Some(shape) = stack.pop() {
        stack.extend(shape.children.iter().rev().cloned());
        out.push(shape);
    }
    out
}

fn doc_of(session: &Session) -> &Document {
    session.document().expect("a drawing")
}

/// The connector of the first page.
fn connector(doc: &Document) -> Arc<Shape> {
    all_shapes(doc).into_iter().find(|s| s.sheet.cells.contains_key("BeginX")).expect("a connector")
}

/// The shapes that are neither the connector nor a shape S, whose text says `text`.
fn shape_saying(doc: &Document, text: &str) -> Arc<Shape> {
    all_shapes(doc).into_iter().find(|s| said(s).trim() == text).unwrap_or_else(|| panic!("no shape says {text}"))
}

/// The characters of a shape's text.
fn said(shape: &Shape) -> String {
    shape.text.as_deref().map_or_else(String::new, |t| {
        t.parts
            .iter()
            .filter_map(|part| match part {
                TextPart::Chars(chars) => Some(chars.to_string()),
                _ => None,
            })
            .collect()
    })
}

fn number(shape: &Shape, cell: &str) -> f64 {
    shape.sheet.cells.get(cell).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or_else(|| panic!("no number in {cell}"))
}

fn formula(shape: &Shape, cell: &str) -> String {
    shape.sheet.cells.get(cell).and_then(|c| c.formula.text()).unwrap_or_default().to_owned()
}

fn user(shape: &Shape, row: &str) -> Option<f64> {
    let addr = CellAddr::in_row("User", None, RowKey::name(row), "Value");
    match shape.sheet.lookup(&addr) {
        diacraft_doc::Lookup::Found(cell) => cell.value.as_ref().and_then(diacraft_doc::Value::number),
        _ => None,
    }
}

/// The text block's heading on the page of shape `id`, degrees counterclockwise in (-180, 180].
fn heading(doc: &Document, id: u32) -> f64 {
    wrap(text_block_place(doc, doc.pages.get(0).unwrap().id, id).expect("the block").direction.to_degrees())
}

fn wrap(degrees: f64) -> f64 {
    let r = degrees.rem_euclid(360.0);
    if r > 180.0 { r - 360.0 } else { r }
}

#[track_caller]
fn near(actual: f64, expected: f64, within: f64) {
    assert!((wrap(actual - expected)).abs() <= within, "expected {expected}, got {actual}");
}

/// Whether any cell of any shape holds `ANGLEALONGPATH`.
fn any_along_path(doc: &Document) -> bool {
    all_shapes(doc).iter().any(|s| s.sheet.cells.values().any(|c| c.formula.text().is_some_and(|f| f.contains("ANGLEALONGPATH"))))
}

fn move_s(session: &mut Session) {
    let id = all_shapes(doc_of(session)).into_iter().find(|s| !s.sheet.cells.contains_key("BeginX")).unwrap().id;
    run(session, "shape.move", json!({"ids": [id], "dx": 1.0, "dy": 0.0}));
}

const ALONG_52: &str = "IF(FlipX=FlipY,0 deg,180 deg)+ANGLEALONGPATH(Geometry1.Path,0.46455)+180 deg";

#[test]
fn v52_a_label_within_three_degrees_of_its_line_lies_along_it_and_follows_it() {
    let (mut session, _dir) = open(&v52_file("-50"));
    let doc = doc_of(&session);
    let e = connector(doc);
    near(number(&e, "Angle").to_degrees(), -127.7757, 1e-3);
    near(number(&e, "BeginX"), 4.685, 1e-9);
    near(number(&e, "BeginY"), 8.29, 1e-9);
    assert_eq!(formula(&e, "TxtAngle"), ALONG_52);
    near(number(&e, "TxtAngle").to_degrees(), 180.0, 1e-6);
    near(heading(doc, e.id), 52.2243, 1e-3);
    assert!((user(&e, "DiaCraftLabelFraction").expect("the anchor is kept") - 0.46455).abs() < 1e-9);
    move_s(&mut session);
    let doc = doc_of(&session);
    let e = connector(doc);
    near(number(&e, "BeginX"), 5.685, 1e-9);
    assert_eq!(formula(&e, "TxtAngle"), ALONG_52);
    near(heading(doc, e.id), 33.8799, 1e-3);
    // The block is at its share of the new line, 0.02 in to the right of the way.
    let (bx, by, ex, ey) = (number(&e, "BeginX"), number(&e, "BeginY"), number(&e, "EndX"), number(&e, "EndY"));
    let length = (ex - bx).hypot(ey - by);
    let (ux, uy) = ((ex - bx) / length, (ey - by) / length);
    let along = (0.46455 * length * 100.0).round() / 100.0;
    let expected = (bx + ux * along + uy * 0.02, by + uy * along - ux * 0.02);
    let pin = text_block_place(doc, doc.pages.get(0).unwrap().id, e.id).unwrap().pin;
    assert!((pin.0 - expected.0).abs() < 0.01 && (pin.1 - expected.1).abs() < 0.01, "{pin:?} {expected:?}");
}

#[test]
fn v53_three_degrees_is_the_bound() {
    // 4.22 degrees off: kept as the file says, before and after a move.
    let (mut session, _dir) = open(&v52_file("-48"));
    let e = connector(doc_of(&session));
    assert_eq!(formula(&e, "TxtAngle"), "IF(FlipX=FlipY,1,-1)*(48 deg-Angle)");
    near(number(&e, "TxtAngle").to_degrees(), 175.7757, 1e-3);
    near(heading(doc_of(&session), e.id), 48.0, 1e-6);
    move_s(&mut session);
    near(heading(doc_of(&session), e.id), 48.0, 1e-6);
    // 2.92 degrees off: laid along. 3.02: kept.
    let (session, _dir) = open(&v52_file("-49.3"));
    assert_eq!(formula(&connector(doc_of(&session)), "TxtAngle"), ALONG_52);
    let (session, _dir) = open(&v52_file("-49.2"));
    assert!(!any_along_path(doc_of(&session)));
    // A level connector: 3 degrees is included.
    for (rotation, along, heading_of) in
        [("3", Some("+0 deg"), 0.0), ("-3", Some("+0 deg"), 0.0), ("177", Some("+180 deg"), 180.0), ("3.01", None, -3.01)]
    {
        let cells = [
            edge("E", "", "", "", "", &[point(100.0, 100.0, "sourcePoint"), point(300.0, 100.0, "targetPoint")].concat()),
            label("L", "E", "A", &format!("rotation={rotation};"), 0.0, 0.0),
        ]
        .concat();
        let (session, _dir) = open(&file_on(850, 1100, &cells));
        let doc = doc_of(&session);
        let e = connector(doc);
        match along {
            Some(tail) => {
                assert_eq!(formula(&e, "TxtAngle"), format!("IF(FlipX=FlipY,0 deg,180 deg)+ANGLEALONGPATH(Geometry1.Path,0.5){tail}"), "{rotation}");
            }
            None => assert!(!any_along_path(doc), "{rotation}"),
        }
        near(heading(doc, e.id), heading_of, 1e-6);
    }
}

#[test]
fn v54_a_turn_is_taken_modulo_180_and_reads_the_way_the_file_has_it() {
    for rotation in ["130", "-230"] {
        let (session, _dir) = open(&v52_file(rotation));
        let doc = doc_of(&session);
        let e = connector(doc);
        assert_eq!(formula(&e, "TxtAngle"), "IF(FlipX=FlipY,0 deg,180 deg)+ANGLEALONGPATH(Geometry1.Path,0.46455)+0 deg", "{rotation}");
        near(number(&e, "TxtAngle").to_degrees(), 0.0, 1e-6);
        near(heading(doc, e.id), -127.7757, 1e-3);
    }
    let (session, _dir) = open(&v52_file("310"));
    assert_eq!(formula(&connector(doc_of(&session)), "TxtAngle"), ALONG_52);
}

#[test]
fn v55_the_line_is_the_segment_at_the_anchor_and_not_the_chord() {
    let inside = [
        point(100.0, 100.0, "sourcePoint"),
        point(200.0, 300.0, "targetPoint"),
        "<Array as=\"points\"><mxPoint x=\"200\" y=\"100\"/></Array>".to_owned(),
    ]
    .concat();
    let cells = [
        edge("E", "", "", "", "", &inside),
        label("A", "E", "A", "rotation=-88;", 0.5, 0.0),
        label("B", "E", "B", "rotation=-88;", -0.5, 0.0),
        label("C", "E", "C", "rotation=64;", 0.5, 0.0),
    ]
    .concat();
    let (session, _dir) = open(&file_on(850, 1100, &cells));
    let doc = doc_of(&session);
    let e = connector(doc);
    assert!(formula(&e, "TxtAngle").contains("ANGLEALONGPATH(Geometry1.Path,0.75)+180 deg"), "{}", formula(&e, "TxtAngle"));
    near(number(&e, "Angle").to_degrees(), -63.4349, 1e-3);
    near(number(&e, "TxtAngle").to_degrees(), 153.4349, 1e-3);
    near(heading(doc, e.id), 90.0, 1e-3);
    let b = shape_saying(doc, "B");
    assert!(!formula(&b, "Angle").contains("ANGLEALONGPATH"));
    near(number(&b, "Angle").to_degrees(), 88.0, 1e-6);
    let c = shape_saying(doc, "C");
    assert!(!formula(&c, "Angle").contains("ANGLEALONGPATH"));
    near(number(&c, "Angle").to_degrees(), -64.0, 1e-6);
}

#[test]
fn v56_a_connectors_own_label_is_never_turned() {
    let (mut session, _dir) = open(&file_on(827, 1169, &v52_cells("A", "", "rotation=-50;")));
    for stage in 0..2 {
        let doc = doc_of(&session);
        let e = connector(doc);
        assert_eq!(formula(&e, "TxtAngle"), "IF(FlipX=FlipY,1,-1)*(0 deg-Angle)", "{stage}");
        near(heading(doc, e.id), 0.0, 1e-6);
        assert!(!any_along_path(doc), "{stage}");
        if stage == 0 {
            move_s(&mut session);
        }
    }
}

/// The file.
fn v57_file() -> Vec<u8> {
    let labels = [label("L1", "E", "one", "rotation=-50;", -0.0709, -2.0), label("L2", "E", "two", "rotation=-40;", 0.5, 0.0)].concat();
    file_on(827, 1169, &v52_cells("A", &labels, ""))
}

#[test]
fn v57_a_label_shape_lies_along_the_line_by_a_formula_tied_to_the_route() {
    let (mut session, _dir) = open(&v57_file());
    let doc = doc_of(&session);
    let e = connector(doc);
    assert_eq!(formula(&e, "TxtAngle"), "IF(FlipX=FlipY,1,-1)*(0 deg-Angle)", "the connector's own label stays level");
    let one = shape_saying(doc, "one");
    assert_eq!(
        formula(&one, "Angle"),
        format!("ANGLETOPAR(ANGLEALONGPATH(Sheet.{id}!Geometry1.Path,0.46455),Sheet.{id}!PinX,PinX)+180 deg", id = e.id)
    );
    near(number(&one, "Angle").to_degrees(), 52.2243, 1e-3);
    let two = shape_saying(doc, "two");
    near(number(&two, "Angle").to_degrees(), 40.0, 1e-6);
    let before = (number(&one, "PinX"), number(&one, "PinY"), number(&two, "PinX"));
    move_s(&mut session);
    let doc = doc_of(&session);
    let one = shape_saying(doc, "one");
    near(number(&one, "Angle").to_degrees(), 33.8799, 1e-3);
    near(number(&shape_saying(doc, "two"), "Angle").to_degrees(), 40.0, 1e-6);
    assert!(
        (number(&one, "PinX") - before.0).abs() > 0.1 && (number(&shape_saying(doc, "two"), "PinX") - before.2).abs() > 0.1,
        "both on the new line"
    );
}

#[test]
fn v57_a_label_past_the_tied_ones_takes_the_heading_at_the_open_as_a_value() {
    let limits = diacraft_mxfile::Limits { max_tied_labels: 0, ..diacraft_mxfile::Limits::default() };
    let mut read = diacraft_mxfile::read(&v57_file(), &limits).unwrap();
    assert_eq!(read.report.warnings.get("drawio_label_not_tied").map(|n| n.count), Some(2));
    diacraft_engine::drawiofile::finish(&mut read.doc, &read.report);
    let one = shape_saying(&read.doc, "one");
    assert_eq!(formula(&one, "Angle"), "", "a value and no formula");
    near(number(&one, "Angle").to_degrees(), 52.2243, 1e-3);
    let s = all_shapes(&read.doc).into_iter().find(|s| !s.sheet.cells.contains_key("BeginX")).unwrap().id;
    let page = read.doc.pages.get(0).unwrap().id;
    move_shapes(&mut read.doc, page, &[s], 1.0, 0.0).unwrap();
    near(number(&shape_saying(&read.doc, "one"), "Angle").to_degrees(), 52.2243, 1e-3);
}

#[test]
fn v58_vsdx_and_odg_labels_keep_their_cells() {
    // A drawing with two boxes and a straight connector with text, saved in each format and opened again; there the text is turned to 2 degrees off its line.
    let dir = Dir::new();
    for name in ["off.vsdx", "off.odg"] {
        let mut made = blank_session();
        let a = run(&mut made, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 3.0}))["id"].clone();
        let b = run(&mut made, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 5.464, "y": 5.0}))["id"].clone();
        let c = run(&mut made, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}))["id"].clone();
        run(&mut made, "connector.style", json!({"style": "straight", "ids": [c]}));
        run(&mut made, "shape.set_text", json!({"id": c, "text": "Turned"}));
        let path = dir.path(name);
        run(&mut made, "file.save_as", json!({ "path": path }));
        let mut session = Session::isolated();
        run(&mut session, "file.open", json!({ "path": path }));
        let doc = doc_of(&session);
        let e = connector(doc);
        let line = (number(&e, "EndY") - number(&e, "BeginY")).atan2(number(&e, "EndX") - number(&e, "BeginX")).to_degrees();
        assert!(!any_along_path(doc), "{name} as opened");
        let by = wrap(line + 2.0 - heading(doc, e.id));
        run(&mut session, "text.block_rotate", json!({"id": e.id, "by": by}));
        near(heading(doc_of(&session), e.id), line + 2.0, 0.05);
        assert!(!any_along_path(doc_of(&session)), "{name} turned");
        let target = all_shapes(doc_of(&session)).into_iter().filter(|s| !s.sheet.cells.contains_key("BeginX")).nth(1).unwrap().id;
        run(&mut session, "shape.move", json!({"ids": [target], "dy": 1.0, "dx": 0.0}));
        assert!(!any_along_path(doc_of(&session)), "{name} after a move");
    }
    // A turn a person gives a label in DiaCraft is never laid along a line.
    let mut s = blank_session();
    let c = run(&mut s, "connector.add", json!({"from": {"x": 1.0, "y": 2.0}, "to": {"x": 6.0, "y": 4.0}}))["id"].clone();
    run(&mut s, "connector.style", json!({"style": "straight", "ids": [c]}));
    run(&mut s, "shape.set_text", json!({"id": c, "text": "Turned"}));
    let id = u32::try_from(c.as_u64().unwrap()).unwrap();
    let e = connector(doc_of(&s));
    let line = (number(&e, "EndY") - number(&e, "BeginY")).atan2(number(&e, "EndX") - number(&e, "BeginX")).to_degrees();
    run(&mut s, "text.block_rotate", json!({"id": id, "by": line + 1.0}));
    near(heading(doc_of(&s), id), line + 1.0, 1e-3);
    assert!(!any_along_path(doc_of(&s)));
}

#[test]
fn v59_a_turn_of_zero_or_whole_turns_is_no_turn() {
    for rotation in ["0", "360", "-360"] {
        let cells = [
            vtx("P", 100.0, 100.0, 100.0, 50.0),
            vtx("Q", 400.0, 100.0, 100.0, 50.0),
            edge("E", "", "exitX=1;exitY=0.5;entryX=0;entryY=0.5;", "P", "Q", ""),
            label("L", "E", "A", &format!("rotation={rotation};"), 0.0, 0.0),
        ]
        .concat();
        let (mut session, _dir) = open(&file_on(850, 1100, &cells));
        let doc = doc_of(&session);
        let e = connector(doc);
        assert_eq!(formula(&e, "TxtAngle"), "IF(FlipX=FlipY,1,-1)*(0 deg-Angle)", "{rotation}");
        assert!(!any_along_path(doc), "{rotation}");
        let q = all_shapes(doc).into_iter().filter(|s| !s.sheet.cells.contains_key("BeginX")).nth(1).unwrap().id;
        run(&mut session, "shape.move", json!({"ids": [q], "dx": 0.0, "dy": 1.0}));
        let doc = doc_of(&session);
        near(heading(doc, connector(doc).id), 0.0, 1e-6);
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ V60: the save

/// The label cells of `xml` under the cell `parent`: their ids.
fn children_of(xml: &str, parent: &str) -> Vec<String> {
    xml.split("<mxCell ")
        .skip(1)
        .filter_map(|piece| {
            let element = format!("<mxCell {piece}");
            (attr(&element, "parent").as_deref() == Some(parent)).then(|| attr(&element, "id")).flatten()
        })
        .collect()
}

/// The `x` and `y` of the geometry of the cell `id`.
fn place_of(xml: &str, id: &str) -> (f64, f64) {
    let element = cell(xml, id);
    let geometry = &element[element.find("<mxGeometry").expect("a geometry")..];
    let n = |name: &str| attr(geometry, name).map_or(0.0, |v| v.parse().unwrap());
    assert_eq!(attr(geometry, "relative").as_deref(), Some("1"), "{element}");
    (n("x"), n("y"))
}

/// The edge's cell and its label cell of the saved `xml`.
fn edge_and_label(xml: &str, e: u32) -> (String, String) {
    let id = format!("s{e}");
    let labels = children_of(xml, &id);
    let [label] = labels.as_slice() else { panic!("one label cell under {id}: {labels:?} in {xml}") };
    (cell(xml, &id).to_owned(), label.clone())
}

#[test]
fn v60_a_turned_connector_text_is_saved_as_one_label_cell() {
    let (session, _dir) = open(&v52_file("-50"));
    let doc = doc_of(&session);
    let e = connector(doc).id;
    let (xml, _) = save(doc);
    let (edge_xml, label_id) = edge_and_label(&xml, e);
    assert_eq!(attr(&edge_xml, "value"), None, "{edge_xml}");
    let label_xml = cell(&xml, &label_id);
    assert_eq!(attr(label_xml, "value").as_deref(), Some("Rotated Label"), "{label_xml}");
    assert_eq!(attr(label_xml, "vertex").as_deref(), Some("1"));
    assert_eq!(attr(label_xml, "connectable").as_deref(), Some("0"));
    let style = style_of(&xml, &label_id);
    assert!(style.starts_with("edgeLabel;"), "{style}");
    assert!(style.contains("rotation=-52.22;"), "{style}");
    assert!(!style.contains("horizontal="), "{style}");
    let (x, y) = place_of(&xml, &label_id);
    assert!((x + 0.0709).abs() < 0.01 && (y + 2.0).abs() < 0.5, "{x} {y}");
    // Reopened, it is the connector's text, laid along its line, and a second save writes the same cell.
    let again = reopen(&xml);
    let e2 = connector(&again);
    assert_eq!(said(&e2).trim(), "Rotated Label");
    assert!(formula(&e2, "TxtAngle").contains("ANGLEALONGPATH"), "{}", formula(&e2, "TxtAngle"));
    near(heading(&again, e2.id), 52.2243, 1e-3);
    let (second, _) = save(&again);
    let (_, second_label) = edge_and_label(&second, e2.id);
    assert_eq!(cell(&second, &second_label), cell(&xml, &label_id));
}

#[test]
fn v60_a_turn_a_person_gave_is_saved_too_and_a_level_text_is_the_edges_own() {
    let mut s = blank_session();
    let c = run(&mut s, "connector.add", json!({"from": {"x": 1.0, "y": 2.0}, "to": {"x": 6.0, "y": 4.0}}))["id"].clone();
    run(&mut s, "shape.set_text", json!({"id": c, "text": "Note"}));
    let id = u32::try_from(c.as_u64().unwrap()).unwrap();
    // Level: the edge's own value.
    let (xml, _) = save(doc_of(&s));
    assert_eq!(attr(cell(&xml, &format!("s{id}")), "value").as_deref(), Some("Note"), "{xml}");
    assert!(children_of(&xml, &format!("s{id}")).is_empty());
    run(&mut s, "text.block_rotate", json!({"id": id, "by": 30}));
    let (xml, _) = save(doc_of(&s));
    let (edge_xml, label_id) = edge_and_label(&xml, id);
    assert_eq!(attr(&edge_xml, "value"), None, "{edge_xml}");
    assert!(style_of(&xml, &label_id).contains("rotation=-30;"), "{}", style_of(&xml, &label_id));
    // A level label of a connector that runs up the page is no quarter turn: no `horizontal=0` on it.
    let mut s = blank_session();
    let c = run(&mut s, "connector.add", json!({"from": {"x": 2.0, "y": 2.0}, "to": {"x": 2.0, "y": 5.0}}))["id"].clone();
    run(&mut s, "shape.set_text", json!({"id": c, "text": "Up"}));
    let id = u32::try_from(c.as_u64().unwrap()).unwrap();
    near(heading(doc_of(&s), id), 0.0, 1e-3);
    let (xml, _) = save(doc_of(&s));
    assert!(!style_of(&xml, &format!("s{id}")).contains("horizontal="), "{}", style_of(&xml, &format!("s{id}")));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ what 4 says besides

#[test]
fn an_anchor_at_a_sharp_corner_takes_the_nearer_of_the_two_legs() {
    let inside = [
        point(100.0, 100.0, "sourcePoint"),
        point(200.0, 200.0, "targetPoint"),
        "<Array as=\"points\"><mxPoint x=\"200\" y=\"100\"/></Array>".to_owned(),
    ]
    .concat();
    for (rotation, expected) in [("1", 0.0), ("89", -90.0)] {
        let cells = [edge("E", "", "rounded=0;", "", "", &inside), label("L", "E", "A", &format!("rotation={rotation};"), 0.0, 0.0)].concat();
        let (session, _dir) = open(&file_on(850, 1100, &cells));
        let doc = doc_of(&session);
        let e = connector(doc);
        assert!(formula(&e, "TxtAngle").contains("ANGLEALONGPATH"), "{rotation}: {}", formula(&e, "TxtAngle"));
        near(heading(doc, e.id), expected, 1e-3);
    }
}

#[test]
fn a_turn_a_person_gives_a_laid_label_replaces_the_formula_and_is_kept() {
    let (mut session, _dir) = open(&v52_file("-50"));
    let e = connector(doc_of(&session)).id;
    run(&mut session, "text.block_rotate", json!({"id": e, "by": 20}));
    let held: f64 = number(&connector(doc_of(&session)), "TxtAngle");
    assert_eq!(formula(&connector(doc_of(&session)), "TxtAngle"), "");
    move_s(&mut session);
    let e = connector(doc_of(&session));
    assert!((number(&e, "TxtAngle") - held).abs() < 1e-9, "the turn is local to the connector and stays");
    assert_eq!(formula(&e, "TxtAngle"), "");
}

#[test]
fn reversing_a_laid_connector_keeps_the_label_along_the_line() {
    let (mut session, _dir) = open(&v52_file("-50"));
    let e = connector(doc_of(&session)).id;
    let pin = |s: &Session| {
        let doc = doc_of(s);
        text_block_place(doc, doc.pages.get(0).unwrap().id, e).unwrap().pin
    };
    let before = pin(&session);
    run(&mut session, "connector.reverse_ends", json!({"ids": [e]}));
    let doc = doc_of(&session);
    let c = connector(doc);
    assert_eq!(formula(&c, "TxtAngle"), "IF(FlipX=FlipY,0 deg,180 deg)+ANGLEALONGPATH(Geometry1.Path,0.53545)+0 deg");
    near(heading(doc, e), 52.2243, 1e-3);
    let after = pin(&session);
    assert!((after.0 - before.0).abs() < 0.01 && (after.1 - before.1).abs() < 0.01, "{before:?} {after:?}");
    move_s(&mut session);
    near(heading(doc_of(&session), e), 33.8799, 1e-3);
}
