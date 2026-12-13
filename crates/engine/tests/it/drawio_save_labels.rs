//! A label tied to a connector (the other label cells) is saved to `.drawio` as a label cell of that connector, so that it follows the connector in the program that opens the file,
//! and opens again where it was. Every file is built in code and opened through `file.open`, as the window does.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, CellWrite, Document, Lookup, Owner, Shape, SheetRef, TextPart, Value, WriteOrigin};
use diacraft_engine::Session;
use diacraft_engine::draw::{copy_diagram, move_shapes, text_block_place};
use diacraft_testkit::mxfile::{ROOT_CELLS, mxfile};
use serde_json::json;

use crate::drawio_save_shapes::{attr, cell, key_of, reopen, save, style_of};
use crate::native_common::Dir;
use crate::run;

// ------------------------------------------------------------------------------------------------------------------------------------------------ the files

fn file_on(cells: &str) -> Vec<u8> {
    let page = format!(
        "<diagram id=\"p\" name=\"Page-1\"><mxGraphModel page=\"1\" pageScale=\"1\" pageWidth=\"850\" pageHeight=\"1100\"><root>{ROOT_CELLS}{cells}</root></mxGraphModel></diagram>"
    );
    mxfile(&[page]).into_bytes()
}

fn vtx(id: &str, parent: &str, x: f64, y: f64) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"\" vertex=\"1\" parent=\"{parent}\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"100\" height=\"50\" as=\"geometry\"/></mxCell>"
    )
}

/// A straight connector `e` from the right side of `p` to the left side of `q`, with its own label.
fn edge(parent: &str, value: &str) -> String {
    format!(
        "<mxCell id=\"e\" value=\"{value}\" style=\"exitX=1;exitY=0.5;entryX=0;entryY=0.5;\" edge=\"1\" parent=\"{parent}\" source=\"p\" target=\"q\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>"
    )
}

/// A label cell of the connector `e`, at the share `x` of -1 to 1 along it, `y` px beside it, moved by `offset` px.
fn label(id: &str, value: &str, keys: &str, x: f64, y: f64, offset: (f64, f64)) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{value}\" style=\"edgeLabel;html=1;resizable=0;points=[];{keys}\" vertex=\"1\" connectable=\"0\" parent=\"e\"><mxGeometry x=\"{x}\" y=\"{y}\" relative=\"1\" as=\"geometry\"><mxPoint x=\"{}\" y=\"{}\" as=\"offset\"/></mxGeometry></mxCell>",
        offset.0, offset.1
    )
}

/// Two boxes, a connector labelled "main" and the two labels "one" and "two".
fn two_labels() -> Vec<u8> {
    let cells = [
        vtx("p", "1", 100.0, 100.0),
        vtx("q", "1", 500.0, 300.0),
        edge("1", "main"),
        label("a", "one", "", -0.5, 10.0, (0.0, 0.0)),
        label("b", "two", "", 0.5, -8.0, (6.0, 4.0)),
    ]
    .concat();
    file_on(&cells)
}

fn open(bytes: &[u8]) -> (Session, Dir) {
    let dir = Dir::new();
    let mut session = Session::isolated();
    let path = dir.write("labels.drawio", bytes);
    run(&mut session, "file.open", json!({ "path": path }));
    (session, dir)
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ reading a drawing

fn doc_of(session: &Session) -> &Document {
    session.document().expect("a drawing")
}

fn all_shapes(doc: &Document) -> Vec<Arc<Shape>> {
    let mut out = Vec::new();
    let mut stack: Vec<Arc<Shape>> = doc.pages.get(0).map(|p| p.shapes.iter().rev().cloned().collect()).unwrap_or_default();
    while let Some(shape) = stack.pop() {
        stack.extend(shape.children.iter().rev().cloned());
        out.push(shape);
    }
    out
}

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

fn saying(doc: &Document, text: &str) -> Arc<Shape> {
    all_shapes(doc).into_iter().find(|s| said(s).trim() == text).unwrap_or_else(|| panic!("no shape says {text}"))
}

fn connector(doc: &Document) -> Arc<Shape> {
    all_shapes(doc).into_iter().find(|s| s.sheet.cells.contains_key("BeginX")).expect("a connector")
}

/// The second box: the one at the right.
fn right_box(doc: &Document) -> u32 {
    let boxes: Vec<Arc<Shape>> =
        all_shapes(doc).into_iter().filter(|s| !s.sheet.cells.contains_key("BeginX") && said(s).is_empty() && s.children.is_empty()).collect();
    boxes.get(1).expect("two boxes").id
}

fn formula(shape: &Shape, name: &str) -> String {
    shape.sheet.cells.get(name).and_then(|c| c.formula.text()).unwrap_or_default().to_owned()
}

/// Where the text of shape `id` is centred on the page.
fn place(doc: &Document, id: u32) -> (f64, f64) {
    text_block_place(doc, doc.pages.get(0).unwrap().id, id).expect("the block").pin
}

#[track_caller]
fn near(actual: (f64, f64), expected: (f64, f64), within: f64) {
    assert!((actual.0 - expected.0).abs() <= within && (actual.1 - expected.1).abs() <= within, "expected {expected:?}, got {actual:?}");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ reading a file

/// The ids of the cells whose parent is `parent`, in the order they are written.
fn children_of(xml: &str, parent: &str) -> Vec<String> {
    xml.split("<mxCell ")
        .skip(1)
        .filter_map(|piece| {
            let element = format!("<mxCell {piece}");
            (attr(&element, "parent").as_deref() == Some(parent)).then(|| attr(&element, "id")).flatten()
        })
        .collect()
}

/// The `mxGeometry` element of the cell `id` and all in it.
fn geometry<'a>(xml: &'a str, id: &str) -> &'a str {
    let element = cell(xml, id);
    let from = &element[element.find("<mxGeometry").expect("a geometry")..];
    let end = from.find("</mxGeometry>").map(|at| at + "</mxGeometry>".len()).or_else(|| from.find("/>").map(|at| at + 2)).expect("an end");
    &from[..end]
}

/// A label cell of the connector `e` with `value`, relative geometry `x`, `y`.
#[track_caller]
fn assert_label_cell(xml: &str, id: u32, e: u32, value: &str, x: &str, y: &str) {
    let name = format!("s{id}");
    let element = cell(xml, &name);
    assert_eq!(attr(element, "parent").as_deref(), Some(format!("s{e}").as_str()), "{element}");
    assert_eq!(attr(element, "vertex").as_deref(), Some("1"), "{element}");
    assert_eq!(attr(element, "connectable").as_deref(), Some("0"), "{element}");
    assert_eq!(attr(element, "value").as_deref(), Some(value), "{element}");
    assert!(style_of(xml, &name).starts_with("edgeLabel;"), "{element}");
    let shape = geometry(xml, &name);
    assert_eq!(attr(shape, "relative").as_deref(), Some("1"), "{shape}");
    assert_eq!(attr(shape, "x").as_deref(), Some(x), "{shape}");
    assert_eq!(attr(shape, "y").as_deref(), Some(y), "{shape}");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the save

#[test]
fn tied_labels_are_saved_as_label_cells_of_their_connector() {
    let (session, _dir) = open(&two_labels());
    let doc = doc_of(&session);
    let (e, one, two) = (connector(doc).id, saying(doc, "one").id, saying(doc, "two").id);
    let (xml, _) = save(doc);
    assert_label_cell(&xml, one, e, "one", "-0.5", "10");
    assert_label_cell(&xml, two, e, "two", "0.5", "-8");
    assert!(geometry(&xml, &format!("s{two}")).contains("<mxPoint x=\"6\" y=\"4\" as=\"offset\"/>"), "{}", geometry(&xml, &format!("s{two}")));
    assert_eq!(attr(cell(&xml, &format!("s{e}")), "value").as_deref(), Some("main"), "the connector keeps its own label");
    assert_eq!(children_of(&xml, &format!("s{e}")), [format!("s{one}"), format!("s{two}")]);
}

#[test]
fn saved_labels_open_again_tied_where_they_were_and_follow_the_connector() {
    let (mut session, _dir) = open(&two_labels());
    let doc = doc_of(&session);
    let (one, two) = (saying(doc, "one").id, saying(doc, "two").id);
    let (was_one, was_two) = (place(doc, one), place(doc, two));
    let (xml, _) = save(doc);
    let mut again = reopen(&xml);
    for (text, was) in [("one", was_one), ("two", was_two)] {
        let label = saying(&again, text);
        assert!(formula(&label, "PinX").contains("POINTALONGPATH(Sheet."), "{text}: {}", formula(&label, "PinX"));
        near(place(&again, label.id), was, 0.005);
    }
    assert_eq!(said(&connector(&again)).trim(), "main");
    // A move of the right box carries them on both drawings alike.
    let q = right_box(doc_of(&session));
    run(&mut session, "shape.move", json!({"ids": [q], "dx": 1.0, "dy": -0.5}));
    let page = again.pages.get(0).unwrap().id;
    let q_again = right_box(&again);
    move_shapes(&mut again, page, &[q_again], 1.0, -0.5).unwrap();
    for (text, was) in [("one", was_one), ("two", was_two)] {
        let here = place(doc_of(&session), saying(doc_of(&session), text).id);
        assert!((here.0 - was.0).abs() + (here.1 - was.1).abs() > 0.1, "{text} moved: {here:?} {was:?}");
        near(place(&again, saying(&again, text).id), here, 0.02);
    }
    // A second save writes the same cells.
    let (second, _) = save(&reopen(&xml));
    for text in ["one", "two"] {
        let (first_id, second_id) = (saying(doc_of(&session), text).id, saying(&reopen(&xml), text).id);
        assert_eq!(geometry(&second, &format!("s{second_id}")), geometry(&xml, &format!("s{first_id}")), "{text}");
    }
}

#[test]
fn the_connectors_turned_text_is_written_before_the_labels_whatever_their_order() {
    // The first label cell, turned along the line, is the connector's text; the second is a label of its own.
    let cells = [
        vtx("p", "1", 100.0, 100.0),
        vtx("q", "1", 500.0, 300.0),
        edge("1", ""),
        label("a", "first", "rotation=34;", -0.2, 0.0, (0.0, 0.0)),
        label("b", "two", "rotation=-40;", 0.5, 12.0, (0.0, 0.0)),
    ]
    .concat();
    let (mut session, _dir) = open(&file_on(&cells));
    let two = saying(doc_of(&session), "two").id;
    // The label behind the connector in the drawing order.
    run(&mut session, "shape.order", json!({"ids": [two], "to": "back"}));
    let doc = doc_of(&session);
    let e = connector(doc).id;
    let (xml, _) = save(doc);
    assert_eq!(children_of(&xml, &format!("s{e}")), [format!("s{e}_label"), format!("s{two}")], "{xml}");
    assert!(style_of(&xml, &format!("s{two}")).contains("rotation=-40;"), "{}", style_of(&xml, &format!("s{two}")));
    let again = reopen(&xml);
    assert_eq!(said(&connector(&again)).trim(), "first");
    let label = saying(&again, "two");
    let heading = text_block_place(&again, again.pages.get(0).unwrap().id, label.id).unwrap().direction.to_degrees();
    assert!((heading - 40.0).abs() < 0.01, "{heading}");
    near(place(&again, label.id), place(doc_of(&session), two), 0.005);
}

#[test]
fn a_label_that_is_no_longer_tied_is_saved_as_a_shape_of_its_own() {
    let (mut session, _dir) = open(&two_labels());
    let doc = doc_of(&session);
    let (e, one, two) = (connector(doc).id, saying(doc, "one").id, saying(doc, "two").id);
    // A move gives a label a place of its own.
    run(&mut session, "shape.move", json!({"ids": [one], "dx": 1.0, "dy": 0.0}));
    let (xml, _) = save(doc_of(&session));
    assert_eq!(children_of(&xml, &format!("s{e}")), [format!("s{two}")], "{xml}");
    assert_eq!(attr(cell(&xml, &format!("s{one}")), "parent").as_deref(), Some("1"));
    // Without its connector a label is a shape too.
    run(&mut session, "shape.delete", json!({"ids": [e]}));
    let (xml, _) = save(doc_of(&session));
    assert_eq!(attr(cell(&xml, &format!("s{two}")), "parent").as_deref(), Some("1"), "{xml}");
    assert!(!xml.contains("connectable=\"0\""), "{xml}");
}

#[test]
fn a_tied_label_with_no_text_stays_a_shape() {
    // A reader drops a label cell with no text, so a label emptied of its words is written as the shape it is.
    let (mut session, _dir) = open(&two_labels());
    let doc = doc_of(&session);
    let (e, one) = (connector(doc).id, saying(doc, "one").id);
    run(&mut session, "shape.set_text", json!({"id": one, "text": ""}));
    let (xml, _) = save(doc_of(&session));
    assert_eq!(attr(cell(&xml, &format!("s{one}")), "parent").as_deref(), Some("1"), "{xml}");
    assert_eq!(children_of(&xml, &format!("s{e}")).len(), 1);
}

#[test]
fn a_copy_takes_a_label_as_the_connectors_cell_only_with_the_connector() {
    let (session, _dir) = open(&two_labels());
    let doc = doc_of(&session);
    let page = doc.pages.get(0).unwrap().id;
    let ids: Vec<u32> = all_shapes(doc).iter().map(|s| s.id).collect();
    let whole = copy_diagram(doc, page, &ids).unwrap().xml;
    let cells: Vec<String> = whole.split("<mxCell ").skip(1).map(|piece| format!("<mxCell {piece}")).collect();
    let edge = cells.iter().find(|c| attr(c, "edge").as_deref() == Some("1")).expect("an edge");
    let edge = attr(edge, "id").unwrap();
    for value in ["one", "two"] {
        let label = cells.iter().find(|c| attr(c, "value").as_deref() == Some(value)).expect(value);
        assert_eq!(attr(label, "parent").as_deref(), Some(edge.as_str()), "{label}");
        assert_eq!(attr(label, "connectable").as_deref(), Some("0"), "{label}");
    }
    let alone = copy_diagram(doc, page, &[saying(doc, "one").id]).unwrap().xml;
    assert!(!alone.contains("connectable=\"0\""), "{alone}");
}

#[test]
fn labels_of_a_connector_in_a_flipped_group_are_saved_on_the_side_they_show() {
    let group = "<mxCell id=\"g\" value=\"\" style=\"group\" vertex=\"1\" connectable=\"0\" parent=\"1\"><mxGeometry x=\"50\" y=\"50\" width=\"600\" height=\"400\" as=\"geometry\"/></mxCell>";
    let cells = [
        group.to_owned(),
        vtx("p", "g", 50.0, 50.0),
        vtx("q", "g", 450.0, 250.0),
        edge("g", "main"),
        label("a", "one", "", -0.5, 10.0, (0.0, 0.0)),
        label("b", "two", "", 0.5, -8.0, (6.0, 4.0)),
    ]
    .concat();
    let (mut session, _dir) = open(&file_on(&cells));
    let g = doc_of(&session).pages.get(0).unwrap().shapes.iter().next().unwrap().id;
    for axis in ["vertical", "horizontal"] {
        run(&mut session, "shape.flip", json!({"ids": [g], "axis": axis}));
        let doc = doc_of(&session);
        let (e, one, two) = (connector(doc).id, saying(doc, "one").id, saying(doc, "two").id);
        let (xml, _) = save(doc);
        assert_eq!(children_of(&xml, &format!("s{e}")), [format!("s{one}"), format!("s{two}")], "{axis}: {xml}");
        let again = reopen(&xml);
        for (text, id) in [("one", one), ("two", two)] {
            near(place(&again, saying(&again, text).id), place(doc, id), 0.02);
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ a label's box

/// Writes cells of shape `id` of the first page straight, as no one command does.
fn write(session: &mut Session, id: u32, cells: &[(CellAddr, &str)]) {
    session
        .edit("test: cells", |doc| {
            let at = doc.find_shape(Owner::Page(1), id).expect("the shape");
            let writes = cells
                .iter()
                .map(|(addr, value)| {
                    let edit = CellEdit::Cell(Cell::constant(Value::from_text(value)));
                    (SheetRef::Shape(at.clone()), CellWrite { addr: addr.clone(), edit, origin: WriteOrigin::AutomationForce })
                })
                .collect();
            doc.write_batch(writes).unwrap();
            Ok(())
        })
        .unwrap();
}

fn flag_address(name: &str) -> CellAddr {
    CellAddr::in_section("Geometry", Some(0), name)
}

/// Gives the label `id` a box 80 px by 30 px, with a red fill and a blue line as asked.
fn give_box(session: &mut Session, id: u32, fill: bool, line: bool) {
    let mut cells = vec![(CellAddr::direct("Width"), "0.8"), (CellAddr::direct("Height"), "0.3")];
    if fill {
        cells.extend([(CellAddr::direct("FillForegnd"), "#FF0000"), (CellAddr::direct("FillPattern"), "1"), (flag_address("NoFill"), "0")]);
    }
    if line {
        cells.extend([
            (CellAddr::direct("LineColor"), "#0000FF"),
            (CellAddr::direct("LinePattern"), "1"),
            (CellAddr::direct("LineWeight"), "0.01"),
            (flag_address("NoLine"), "0"),
        ]);
    }
    write(session, id, &cells);
}

fn value_at(shape: &Shape, addr: &CellAddr) -> Option<Value> {
    match shape.sheet.lookup(addr) {
        Lookup::Found(cell) => cell.value.clone(),
        _ => None,
    }
}

fn number_at(shape: &Shape, name: &str) -> f64 {
    value_at(shape, &CellAddr::direct(name)).and_then(|v| v.number()).unwrap_or_else(|| panic!("no number in {name}"))
}

fn text_at(shape: &Shape, name: &str) -> String {
    value_at(shape, &CellAddr::direct(name)).map(|v| v.text().to_owned()).unwrap_or_default()
}

fn flag(shape: &Shape, name: &str) -> f64 {
    value_at(shape, &flag_address(name)).and_then(|v| v.number()).unwrap_or(0.0)
}

#[test]
fn a_tied_label_with_a_fill_or_a_line_is_a_label_cell_that_keeps_them_as_a_box() {
    for (fill, line) in [(true, true), (false, true), (true, false)] {
        let (mut session, _dir) = open(&two_labels());
        let doc = doc_of(&session);
        let (e, one) = (connector(doc).id, saying(doc, "one").id);
        let was = place(doc, one);
        give_box(&mut session, one, fill, line);
        let (xml, _) = save(doc_of(&session));
        let name = format!("s{one}");
        assert_eq!(attr(cell(&xml, &name), "parent").as_deref(), Some(format!("s{e}").as_str()), "{fill} {line}: {xml}");
        // With no fill, what is behind the words is their own background: white, as draw.io draws a connector's label.
        let background = if fill { "#FF0000" } else { "#FFFFFF" };
        assert_eq!(key_of(&xml, &name, "labelBackgroundColor").as_deref(), Some(background), "{fill} {line}");
        assert_eq!(key_of(&xml, &name, "labelBorderColor").as_deref(), line.then_some("#0000FF"), "{fill} {line}");
        let size = geometry(&xml, &name);
        assert_eq!((attr(size, "width").as_deref(), attr(size, "height").as_deref()), (Some("80"), Some("30")), "{size}");
        // Opened again it is tied, where it was, and looks as it did.
        let again = reopen(&xml);
        let label = saying(&again, "one");
        assert!(formula(&label, "PinX").contains("POINTALONGPATH(Sheet."), "{}", formula(&label, "PinX"));
        near(place(&again, label.id), was, 0.005);
        if line {
            assert_eq!(flag(&label, "NoLine"), 0.0);
            assert_eq!(text_at(&label, "LineColor"), "#0000FF");
            // A border with a background behind the words opens as a filled box.
            assert_eq!(flag(&label, "NoFill"), 0.0);
            assert_eq!(text_at(&label, "FillForegnd"), background);
        } else {
            // With no border the colour is the background of the words, as draw.io draws it.
            assert_eq!(text_at(&label, "TextBkgnd"), "#FF0000");
        }
        let (second, _) = save(&again);
        let second_name = format!("s{}", label.id);
        for key in ["labelBackgroundColor", "labelBorderColor"] {
            assert_eq!(key_of(&second, &second_name, key), key_of(&xml, &name, key), "{key}");
        }
    }
}

#[test]
fn a_label_border_of_a_diagram_is_a_box_round_its_words() {
    // The first label cell has a border, so it is not the connector's text, which can have no box: the second is.
    let cells = [
        vtx("p", "1", 100.0, 100.0),
        vtx("q", "1", 500.0, 300.0),
        edge("1", ""),
        label("a", "boxed", "labelBorderColor=#00FF00;labelBackgroundColor=#FFFF00;", -0.5, 0.0, (0.0, 0.0)),
        label("b", "plain", "", 0.5, 0.0, (0.0, 0.0)),
        label("c", "hollow", "labelBorderColor=#00FF00;labelBackgroundColor=none;", 0.0, 20.0, (0.0, 0.0)),
    ]
    .concat();
    let (session, _dir) = open(&file_on(&cells));
    let doc = doc_of(&session);
    assert_eq!(said(&connector(doc)).trim(), "plain");
    // A border with no background is a box with a line and no fill, and is saved as one.
    let hollow = saying(doc, "hollow");
    assert_eq!((flag(&hollow, "NoLine"), flag(&hollow, "NoFill")), (0.0, 1.0));
    let (with_hollow, _) = save(doc);
    assert_eq!(key_of(&with_hollow, &format!("s{}", hollow.id), "labelBackgroundColor").as_deref(), Some("none"), "{with_hollow}");
    let boxed = saying(doc, "boxed");
    assert_eq!((formula(&boxed, "Width"), formula(&boxed, "Height")), ("TEXTWIDTH(TheText)".to_owned(), "TEXTHEIGHT(TheText,Width)".to_owned()));
    assert!(number_at(&boxed, "Width") > 0.1 && number_at(&boxed, "Height") > 0.05);
    assert_eq!((flag(&boxed, "NoLine"), flag(&boxed, "NoFill")), (0.0, 0.0));
    assert_eq!((text_at(&boxed, "LineColor"), text_at(&boxed, "FillForegnd")), ("#00FF00".to_owned(), "#FFFF00".to_owned()));
    // Saved, it is a label cell with the colours and no size of its own, which opens as the same box.
    let (xml, _) = save(doc);
    let name = format!("s{}", boxed.id);
    assert_eq!(key_of(&xml, &name, "labelBorderColor").as_deref(), Some("#00FF00"), "{xml}");
    assert_eq!(key_of(&xml, &name, "labelBackgroundColor").as_deref(), Some("#FFFF00"), "{xml}");
    assert_eq!(attr(geometry(&xml, &name), "width"), None, "{xml}");
    let again = reopen(&xml);
    assert_eq!(said(&connector(&again)).trim(), "plain");
    let second = saying(&again, "boxed");
    assert!((number_at(&second, "Width") - number_at(&boxed, "Width")).abs() < 1e-6);
    assert_eq!(text_at(&second, "LineColor"), "#00FF00");
    near(place(&again, second.id), place(doc, boxed.id), 0.005);
}
