//! Public issue #32: draw.io's library shapes drawn as DiaCraft's masters (with
//! the master the first row of the key table gives, `bpmn.text-annotation`; S-R50 to S-R56).
//! A file with `mxgraph.flowchart.annotation_1` and `annotation_2` opens as the BPMN Text Annotation, keeps its text, place, size and turn, and is saved back under its draw.io name.
//!
//! public issue #32 adds the rest of draw.io's flowchart library at the end of the file: the vectors as the spec writes them, with the decision,
//! the database and the `start_1` figure, and a round trip of a page that holds every row.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, Owner, Resolver, Row, Section, SectionKey, Shape, SheetRef, TextPart, Value};
use diacraft_engine::draw::{DrawioOptions, save_drawio};
use diacraft_engine::drawiofile::read_unattended;
use diacraft_engine::{Session, import};
use diacraft_testkit::mxfile::{mxfile, plain_page};
use serde_json::{Value as Json, json};

use crate::drawio_save_shapes::{attr, cell, key_of, reopen, style_of};
use crate::native_common::Dir;
use crate::{blank_session, check_session, run};

// ------------------------------------------------------------------------------------------------------------------------------------------------ the files

/// The style: the first annotation, aligned left, with a line of 2 px.
const ANNOTATION_1: &str = "shape=mxgraph.flowchart.annotation_1;align=left;html=1;strokeWidth=2;";

/// The style: the second annotation, its label on the right, turned by 30 degrees.
const ANNOTATION_2: &str = "shape=mxgraph.flowchart.annotation_2;align=left;labelPosition=right;rotation=30;";

/// A vertex `id` on the first layer with `style` and the label `value`, at (`x`, `y`) in px, `w` by `h`.
pub(crate) fn lab(id: &str, style: &str, value: &str, x: f64, y: f64, w: f64, h: f64) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{value}\" style=\"{style}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" as=\"geometry\"/></mxCell>"
    )
}

/// A connector `id` from `source` to `target` with `style`.
pub(crate) fn link(id: &str, style: &str, source: &str, target: &str) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"{style}\" edge=\"1\" parent=\"1\" source=\"{source}\" target=\"{target}\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>"
    )
}

pub(crate) fn file_of(cells: &str) -> Vec<u8> {
    mxfile(&[plain_page("Page-1", cells)]).into_bytes()
}

/// A new session that has opened `bytes` as `name`: the session, the folder it was written in and the result of the open.
pub(crate) fn opened(name: &str, bytes: &[u8]) -> (Session, Dir, Json) {
    let dir = Dir::new();
    let mut session = Session::isolated();
    let path = dir.write(name, bytes);
    let result = run(&mut session, "file.open", json!({ "path": path }));
    (session, dir, result)
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ reading the drawing

/// Every shape of the first page, depth first, in drawing order.
pub(crate) fn shapes(doc: &Document) -> Vec<Arc<Shape>> {
    let mut out = Vec::new();
    let mut stack: Vec<Arc<Shape>> = doc.pages.get(0).map(|p| p.shapes.iter().rev().cloned().collect()).unwrap_or_default();
    while let Some(shape) = stack.pop() {
        stack.extend(shape.children.iter().rev().cloned());
        out.push(shape);
    }
    out
}

/// The shapes that name a draw.io library shape (a stand-in or a master's instance).
pub(crate) fn named(doc: &Document) -> Vec<Arc<Shape>> {
    shapes(doc).into_iter().filter(|s| user(s, "drawio_shape").is_some()).collect()
}

pub(crate) fn number(shape: &Shape, cell: &str) -> f64 {
    shape
        .sheet
        .cells
        .get(cell)
        .and_then(|c| c.value.as_ref())
        .and_then(Value::number)
        .unwrap_or_else(|| panic!("shape {} holds no number in {cell}", shape.id))
}

pub(crate) fn formula(shape: &Shape, cell: &str) -> Option<String> {
    shape.sheet.cells.get(cell).and_then(|c| c.formula.text()).map(str::to_owned)
}

/// The text of the `User` row `name` of a shape's own sheet.
pub(crate) fn user(shape: &Shape, name: &str) -> Option<String> {
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "User")?;
    let row = section.rows.iter().find(|r| r.name.as_deref() == Some(name))?;
    row.cells.get("Value").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

/// The text a shape shows.
pub(crate) fn text(shape: &Shape) -> String {
    shape
        .text
        .as_ref()
        .map(|t| t.parts.iter().filter_map(|p| if let TextPart::Chars(c) = p { Some(&**c) } else { None }).collect())
        .unwrap_or_default()
}

/// The name of the master a shape is an instance of.
pub(crate) fn master_name(doc: &Document, shape: &Shape) -> Option<String> {
    doc.master(shape.master?).and_then(|m| m.name.as_deref().map(str::to_owned))
}

/// How many masters of the drawing are called `name`.
fn masters_called(doc: &Document, name: &str) -> usize {
    doc.masters.iter().filter(|m| m.name.as_deref() == Some(name)).count()
}

/// The rows of the shape's own `Connection` section, as `(IX, X, Y)` of their cached values.
pub(crate) fn own_points(shape: &Shape) -> Vec<(u32, f64, f64)> {
    let Some(section) = shape.sheet.section(&SectionKey::new("Connection", None)) else { return Vec::new() };
    let at = |row: &Arc<Row>, name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap_or(f64::NAN);
    section.rows.iter().map(|row| (row.ix.unwrap_or(u32::MAX), at(row, "X"), at(row, "Y"))).collect()
}

fn has_section(shape: &Shape, name: &str) -> bool {
    shape.sheet.sections.iter().any(|s| s.name.as_str() == name)
}

/// Whether the shape holds an outline of its own: a `Geometry` section with a cell of its own. An instance's worked-out cells are the master's formulas inherited with their values here, which
/// are no outline of the shape's.
fn has_own_outline(shape: &Shape) -> bool {
    let own = |cell: &Cell| cell.origin() == diacraft_doc::Origin::Local;
    shape
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Geometry")
        .any(|s| s.del || s.cells.values().any(own) || s.rows.iter().any(|r| r.del || r.cells.values().any(own)))
}

/// The count of a class in the `imported` field of an open's result.
pub(crate) fn counted(result: &Json, class: &str) -> Option<u64> {
    result["imported"]["notes"].as_array()?.iter().find(|n| n["class"] == class).and_then(|n| n["count"].as_u64())
}

/// The cases of a class in the `imported` field of an open's result.
fn cases(result: &Json, class: &str) -> Vec<String> {
    result["imported"]["notes"]
        .as_array()
        .and_then(|notes| notes.iter().find(|n| n["class"] == class))
        .and_then(|n| n["cases"].as_array())
        .map(|list| list.iter().filter_map(|c| c.as_str().map(str::to_owned)).collect())
        .unwrap_or_default()
}

pub(crate) fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < 1e-6, "{what}: {a} is not {b}");
}

/// The marks the reader puts on a shape for the engine's step: none is left in a drawing.
const MARKS: [&str; 3] = ["library_master", "library_master_points", "library_master_text"];

fn assert_instance_of_the_text_annotation(doc: &Document, shape: &Shape) {
    assert_eq!(master_name(doc, shape).as_deref(), Some("Text Annotation"), "an instance of the Text Annotation");
    assert!(!has_own_outline(shape), "no outline of its own: the master's shows");
    for mark in MARKS {
        assert_eq!(user(shape, mark), None, "{mark} is gone");
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------: the open

/// `annotation_1` opens as the master's instance, in the cell's box, with its line, its text and the name kept, and the report counts it as drawn.
#[test]
fn dlib_v1_annotation_1_opens_as_an_instance_of_the_text_annotation() {
    let (s, _dir, result) = opened("notes.drawio", &file_of(&lab("a", ANNOTATION_1, "Check the totals", 100.0, 100.0, 50.0, 100.0)));
    let doc = s.document().unwrap();
    let all = shapes(doc);
    assert_eq!(all.len(), 1, "one shape");
    let shape = &all[0];
    assert_instance_of_the_text_annotation(doc, shape);
    assert_eq!(masters_called(doc, "Text Annotation"), 1, "the drawing holds the master once");
    close(number(shape, "Width"), 0.5, "Width");
    close(number(shape, "Height"), 1.0, "Height");
    close(number(shape, "LineWeight"), 0.02, "LineWeight");
    assert_eq!(own_points(shape), Vec::new(), "no Connection row of its own");
    assert_eq!(text(shape), "Check the totals");
    assert_eq!(user(shape, "drawio_shape").as_deref(), Some("mxgraph.flowchart.annotation_1"));
    assert_eq!(user(shape, "drawio_icon"), None);
    // A label in its box: the master's text block shows, so no cell of the reader places it.
    for cell in ["TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY", "TxtWidth", "TxtHeight", "TxtAngle"] {
        let own = shape.sheet.cells.get(cell).is_some_and(|c| c.origin() == diacraft_doc::Origin::Local);
        assert!(!own, "{cell} is the master's");
    }
    // The report: one shape drawn as DiaCraft's, none a stand-in.
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(1));
    assert_eq!(cases(&result, "drawio_library_shape_drawn"), ["mxgraph.flowchart.annotation_1 1"]);
    assert_eq!(counted(&result, "drawio_shape_approximated"), None);
    assert_eq!(check_session(&s), Ok(()));
}

/// `annotation_2` turned and with its label on the right keeps its turn, and its text block stays on the right.
#[test]
fn dlib_v2_annotation_2_keeps_its_turn_and_its_label_on_the_right() {
    let (s, _dir, result) = opened("notes.drawio", &file_of(&lab("a", ANNOTATION_2, "Note", 100.0, 100.0, 25.0, 90.0)));
    let doc = s.document().unwrap();
    let all = shapes(doc);
    assert_eq!(all.len(), 1);
    let shape = &all[0];
    assert_instance_of_the_text_annotation(doc, shape);
    close(number(shape, "Angle"), (-30.0f64).to_radians(), "Angle");
    assert_eq!(formula(shape, "TxtPinX").as_deref(), Some("Width*1.5"));
    assert_eq!(text(shape), "Note");
    close(number(shape, "Width"), 0.25, "Width");
    close(number(shape, "Height"), 0.9, "Height");
    assert_eq!(user(shape, "drawio_shape").as_deref(), Some("mxgraph.flowchart.annotation_2"));
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(1));
    assert_eq!(check_session(&s), Ok(()));
}

/// The two annotations of one file are two instances of one master, each with its own place, size, turn and text.
#[test]
fn a_file_with_both_annotations_opens_both_as_instances_of_one_master() {
    let cells = [lab("a", ANNOTATION_1, "One", 100.0, 100.0, 50.0, 100.0), lab("b", ANNOTATION_2, "Two", 300.0, 100.0, 25.0, 90.0)].concat();
    let (s, _dir, result) = opened("notes.drawio", &file_of(&cells));
    let doc = s.document().unwrap();
    let all = shapes(doc);
    assert_eq!(all.len(), 2);
    for shape in &all {
        assert_instance_of_the_text_annotation(doc, shape);
    }
    assert_eq!(masters_called(doc, "Text Annotation"), 1);
    assert_eq!(all.iter().map(|s| text(s)).collect::<Vec<_>>(), ["One", "Two"]);
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(2));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------: the save

pub(crate) fn options() -> DrawioOptions {
    DrawioOptions { compressed: false, agent: "DiaCraft test".to_owned() }
}

/// The id of the cell the first shape of `doc` is written as.
pub(crate) fn cell_of(doc: &Document) -> String {
    format!("s{}", named(doc)[0].id)
}

/// The drawing saved as `.drawio` with no edit holds the library name, its line and its alignment and no `points` key, and opens again as the shape.
#[test]
fn dlib_v3_saved_back_it_is_the_library_shape_again() {
    let (s, _dir, _) = opened("notes.drawio", &file_of(&lab("a", ANNOTATION_1, "Check the totals", 100.0, 100.0, 50.0, 100.0)));
    let doc = s.document().unwrap();
    let saved = save_drawio(doc, &options()).expect("the drawing is saved");
    let xml = String::from_utf8(saved.bytes).unwrap();
    let id = cell_of(doc);
    let style = style_of(&xml, &id);
    assert_eq!(key_of(&xml, &id, "shape").as_deref(), Some("mxgraph.flowchart.annotation_1"), "{style}");
    assert_eq!(key_of(&xml, &id, "strokeWidth").as_deref(), Some("2"), "{style}");
    assert_eq!(key_of(&xml, &id, "align").as_deref(), Some("left"), "{style}");
    assert_eq!(key_of(&xml, &id, "points"), None, "the library shape keeps its own points: {style}");
    assert!(!style.contains("stencil("), "{style}");
    // Opened again, it is the shape.
    let back = reopen(&xml);
    let all = shapes(&back);
    assert_eq!(all.len(), 1);
    assert_instance_of_the_text_annotation(&back, &all[0]);
    close(number(&all[0], "Width"), 0.5, "Width");
    close(number(&all[0], "Height"), 1.0, "Height");
    close(number(&all[0], "LineWeight"), 0.02, "LineWeight");
    assert_eq!(text(&all[0]), "Check the totals");
    assert_eq!(user(&all[0], "drawio_shape").as_deref(), Some("mxgraph.flowchart.annotation_1"));
}

/// The turn, the box and the text of `annotation_2` go and come back.
#[test]
fn a_turned_annotation_saved_and_reopened_keeps_its_turn_box_and_text() {
    let (s, _dir, _) = opened("notes.drawio", &file_of(&lab("a", ANNOTATION_2, "Note", 100.0, 100.0, 25.0, 90.0)));
    let doc = s.document().unwrap();
    let xml = String::from_utf8(save_drawio(doc, &options()).unwrap().bytes).unwrap();
    let id = cell_of(doc);
    assert_eq!(key_of(&xml, &id, "shape").as_deref(), Some("mxgraph.flowchart.annotation_2"), "{}", style_of(&xml, &id));
    assert_eq!(key_of(&xml, &id, "rotation").as_deref(), Some("30"));
    let back = reopen(&xml);
    let shape = &shapes(&back)[0];
    assert_instance_of_the_text_annotation(&back, shape);
    close(number(shape, "Angle"), (-30.0f64).to_radians(), "Angle");
    assert_eq!(text(shape), "Note");
    close(number(shape, "Width"), 0.25, "Width");
    close(number(shape, "Height"), 0.9, "Height");
}

/// A changed fill keeps the name; an edited outline drops it.
#[test]
fn dlib_v4_a_changed_fill_keeps_the_name_and_an_edited_outline_drops_it() {
    let (mut s, _dir, _) = opened("notes.drawio", &file_of(&lab("a", ANNOTATION_1, "Check the totals", 100.0, 100.0, 50.0, 100.0)));
    let (id, page) = {
        let doc = s.document().unwrap();
        (named(doc)[0].id, doc.first_foreground_page().unwrap().id)
    };
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "FillForegnd", "formula": "RGB(255,204,0)"}));
    let xml = String::from_utf8(save_drawio(s.document().unwrap(), &options()).unwrap().bytes).unwrap();
    let cell = format!("s{id}");
    assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some("mxgraph.flowchart.annotation_1"), "{}", style_of(&xml, &cell));
    assert_eq!(key_of(&xml, &cell, "fillColor").as_deref(), Some("#FFCC00"), "{}", style_of(&xml, &cell));

    // An outline of its own: written as an outline, with no library name and no kept name.
    s.edit("outline", |d| {
        let part = Arc::make_mut(d.pages.get_mut(0).expect("a page"));
        let shape = Arc::make_mut(part.shapes.get_mut(0).expect("a shape"));
        let sheet = Arc::make_mut(&mut shape.sheet);
        let mut section = Section::new("Geometry", Some(0));
        for (ix, (kind, x, y)) in
            [("MoveTo", "0", "0"), ("LineTo", "Width", "0"), ("LineTo", "Width", "Height"), ("LineTo", "0", "0")].into_iter().enumerate()
        {
            let mut row = Row { ix: Some(u32::try_from(ix + 1).unwrap()), row_type: Some(Arc::from(kind)), ..Row::default() };
            row.put_cell(&CellName::new("X"), Cell::with_formula(x, None)).unwrap();
            row.put_cell(&CellName::new("Y"), Cell::with_formula(y, None)).unwrap();
            section.rows.push(Arc::new(row));
        }
        sheet.sections.push(Arc::new(section));
        Ok(())
    })
    .unwrap();
    let xml = String::from_utf8(save_drawio(s.document().unwrap(), &options()).unwrap().bytes).unwrap();
    let style = style_of(&xml, &cell);
    assert!(!style.contains("mxgraph.flowchart.annotation_1"), "{style}");
    assert!(style.contains("shape=stencil("), "{style}");
}

/// The drawing saved as `.vsdx` and opened again holds the master and the name, and saved from there as `.drawio` it is the again.
#[test]
fn dlib_v5_a_vsdx_round_trip_keeps_the_master_and_the_name() {
    let (mut s, dir, _) = opened("notes.drawio", &file_of(&lab("a", ANNOTATION_1, "Check the totals", 100.0, 100.0, 50.0, 100.0)));
    let vsdx = dir.path("notes.vsdx");
    run(&mut s, "file.save_as", json!({"path": vsdx, "force": true}));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": vsdx}));
    let doc = again.document().unwrap();
    let all = shapes(doc);
    assert_eq!(all.len(), 1);
    assert_eq!(master_name(doc, &all[0]).as_deref(), Some("Text Annotation"));
    assert_eq!(user(&all[0], "drawio_shape").as_deref(), Some("mxgraph.flowchart.annotation_1"));
    assert_eq!(text(&all[0]), "Check the totals");
    let xml = String::from_utf8(save_drawio(doc, &options()).unwrap().bytes).unwrap();
    let id = cell_of(doc);
    assert_eq!(key_of(&xml, &id, "shape").as_deref(), Some("mxgraph.flowchart.annotation_1"), "{}", style_of(&xml, &id));
    assert_eq!(key_of(&xml, &id, "points"), None);
    assert_eq!(key_of(&xml, &id, "strokeWidth").as_deref(), Some("2"));
    // The same through `.odg`: the name travels with the shape, so it goes back to draw.io's library shape, or the report says what the `.odg` writer does not keep.
    let odg = dir.path("notes.odg");
    run(&mut s, "file.save_as", json!({"path": odg, "force": true}));
    let mut third = Session::isolated();
    run(&mut third, "file.open", json!({"path": odg}));
    let doc = third.document().unwrap();
    assert_eq!(shapes(doc).len(), 1, "the shape comes back from the .odg");
    assert_eq!(user(&shapes(doc)[0], "drawio_shape").as_deref(), Some("mxgraph.flowchart.annotation_1"), "the name goes with it");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------: the table, the connection points and the misses

/// Many shapes of one name are instances of one master of the drawing, and the report names the key once with its count.
#[test]
fn dlib_v6_three_hundred_shapes_share_one_master_and_are_counted_once_by_key() {
    let cells: String =
        (0..300).map(|i| lab(&format!("a{i}"), ANNOTATION_1, "", f64::from(i % 20) * 60.0, f64::from(i / 20) * 120.0, 50.0, 100.0)).collect();
    let (s, _dir, result) = opened("many.drawio", &file_of(&cells));
    let doc = s.document().unwrap();
    let all = shapes(doc);
    assert_eq!(all.len(), 300);
    assert!(all.iter().all(|shape| master_name(doc, shape).as_deref() == Some("Text Annotation")));
    assert_eq!(masters_called(doc, "Text Annotation"), 1);
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(300));
    assert_eq!(cases(&result, "drawio_library_shape_drawn"), ["mxgraph.flowchart.annotation_1 300"]);
    assert_eq!(counted(&result, "drawio_shape_approximated"), None);
}

/// With the annotation (the master has no connection point): a connector fixed at a place of the shape is glued to a row of the shape's own at that place, and only the row it uses is
/// kept of the four the reader gave a shape; with another place, the one row the reader added. The connector reads back as it was written.
#[test]
fn dlib_v7_a_fixed_end_is_glued_to_one_row_of_the_shape_and_saved_with_it() {
    for (style, want, points) in
        [("exitX=0.5;exitY=1;", (0.25, 0.0), "[[0.5,1]]"), ("exitX=0.25;exitY=0.25;exitPerimeter=0;", (0.125, 0.75), "[[0.25,0.25]]")]
    {
        let cells =
            [lab("a", ANNOTATION_1, "Note", 100.0, 100.0, 50.0, 100.0), lab("b", "", "", 400.0, 100.0, 50.0, 100.0), link("e", style, "a", "b")]
                .concat();
        let (s, _dir, _) = opened("link.drawio", &file_of(&cells));
        let doc = s.document().unwrap();
        let shape = named(doc).remove(0);
        let rows = own_points(&shape);
        assert_eq!(rows.len(), 1, "{style}: one row of the shape's own: {rows:?}");
        close(rows[0].1, want.0, &format!("{style}: X"));
        close(rows[0].2, want.1, &format!("{style}: Y"));
        // The connector's begin is glued to that row.
        let page = doc.first_foreground_page().unwrap();
        let begin = page.connects.iter().find(|c| c.to_sheet == shape.id && c.from_cell.as_deref() == Some("BeginX")).expect("the begin is glued");
        assert_eq!(begin.to_part, Some(100 + rows[0].0), "{style}");
        assert_eq!(begin.to_cell.as_deref(), Some(format!("Connections.X{}", rows[0].0 + 1).as_str()));
        // Saved as `.drawio`: the row is the shape's `points`, and the end is at it.
        let xml = String::from_utf8(save_drawio(doc, &options()).unwrap().bytes).unwrap();
        let cell = format!("s{}", shape.id);
        assert_eq!(key_of(&xml, &cell, "points").as_deref(), Some(points), "{}", style_of(&xml, &cell));
        let connector = page.connects.iter().find(|c| c.to_sheet == shape.id).map(|c| c.from_sheet).unwrap();
        // `exitPerimeter=0` keeps the second end at the place it names, off the outline: draw.io's default puts it where the line from the middle leaves the box.
        for piece in style.trim_end_matches(';').split(';').filter(|p| p.starts_with("exitX") || p.starts_with("exitY")) {
            let (key, value) = piece.split_once('=').unwrap();
            assert_eq!(key_of(&xml, &format!("s{connector}"), key).as_deref(), Some(value), "{style}: {}", style_of(&xml, &format!("s{connector}")));
        }
        assert_eq!(check_session(&s), Ok(()));
    }
}

/// A `points` list is the shape's own rows, in order, in place of the master's, and is saved as it was.
#[test]
fn dlib_v8_a_points_list_is_the_shapes_own_rows_and_is_saved_as_it_was() {
    let style = format!("{ANNOTATION_1}points=[[0,0.5],[0.5,1]];");
    let (s, _dir, _) = opened("points.drawio", &file_of(&lab("a", &style, "Note", 100.0, 100.0, 50.0, 100.0)));
    let doc = s.document().unwrap();
    let shape = named(doc).remove(0);
    let rows = own_points(&shape);
    assert_eq!(rows.iter().map(|r| r.0).collect::<Vec<_>>(), [0, 1], "two rows, in order");
    close(rows[0].1, 0.0, "X0");
    close(rows[0].2, 0.5, "Y0");
    close(rows[1].1, 0.25, "X1");
    close(rows[1].2, 0.0, "Y1");
    let xml = String::from_utf8(save_drawio(doc, &options()).unwrap().bytes).unwrap();
    assert_eq!(key_of(&xml, &format!("s{}", shape.id), "points").as_deref(), Some("[[0,0.5],[0.5,1]]"));
    // `points=[]` gives none, and saves none (the library shape keeps its own).
    let style = format!("{ANNOTATION_1}points=[];");
    let (s, _dir, _) = opened("none.drawio", &file_of(&lab("a", &style, "Note", 100.0, 100.0, 50.0, 100.0)));
    let shape = named(s.document().unwrap()).remove(0);
    assert_eq!(own_points(&shape), Vec::new());
}

/// A name that is not a row **exactly as written**, and a name with no row, stay S-R13's stand-ins, kept by name and counted.
#[test]
fn dlib_v9_a_name_that_is_no_row_exactly_stays_a_stand_in() {
    let cells = [
        lab("a", "shape=mxgraph.Flowchart.annotation_1;", "x", 100.0, 100.0, 50.0, 100.0),
        lab("b", "shape=mxgraph.flowchart.loop_limit;", "y", 300.0, 100.0, 50.0, 100.0),
    ]
    .concat();
    let (s, _dir, result) = opened("miss.drawio", &file_of(&cells));
    let doc = s.document().unwrap();
    let all = shapes(doc);
    assert_eq!(all.len(), 2);
    for (shape, name) in all.iter().zip(["mxgraph.Flowchart.annotation_1", "mxgraph.flowchart.loop_limit"]) {
        assert_eq!(user(shape, "drawio_shape").as_deref(), Some(name));
        assert!(shape.master.is_none(), "{name}: a stand-in");
        assert!(has_section(shape, "Geometry"), "{name}: its box");
        for mark in MARKS {
            assert_eq!(user(shape, mark), None);
        }
    }
    assert_eq!(counted(&result, "drawio_shape_approximated"), Some(2));
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), None);
    assert_eq!(masters_called(doc, "Text Annotation"), 0, "no master was brought in");
}

/// A cell that holds members, one turned by `direction` and a picture are not mapped: they stay stand-ins and are counted so.
#[test]
fn a_cell_with_members_a_turn_by_direction_or_a_picture_is_not_mapped() {
    let member = "<mxCell id=\"m\" value=\"in\" style=\"\" vertex=\"1\" parent=\"g\"><mxGeometry x=\"5\" y=\"5\" width=\"10\" height=\"10\" as=\"geometry\"/></mxCell>";
    let holder = lab("g", "shape=mxgraph.flowchart.annotation_1;container=1;", "", 100.0, 100.0, 80.0, 80.0);
    let cells = [
        holder,
        member.to_owned(),
        lab("d", "shape=mxgraph.flowchart.decision;direction=north;", "", 300.0, 100.0, 50.0, 100.0),
        lab("p", &format!("{ANNOTATION_1}image=data:image/png,AAAA;"), "", 500.0, 100.0, 50.0, 100.0),
    ]
    .concat();
    let (s, _dir, result) = opened("kept.drawio", &file_of(&cells));
    let doc = s.document().unwrap();
    assert!(shapes(doc).iter().all(|shape| shape.master.is_none()), "no instance");
    assert_eq!(masters_called(doc, "Text Annotation"), 0);
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), None, "{result}");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------: the card, the command line, the table and copy

/// The card's two lines, with the three libraries of the most stand-ins named, and neither line for a file with no library shape.
#[test]
fn dlib_v17_the_card_names_what_was_drawn_and_the_libraries_of_what_was_not() {
    let mut cells = String::new();
    for i in 0..3 {
        cells.push_str(&lab(&format!("n{i}"), ANNOTATION_1, "", f64::from(i) * 60.0, 0.0, 50.0, 100.0));
    }
    for (library, n) in [("cisco19", 7), ("office", 3), ("mockup", 1), ("signs", 1)] {
        for i in 0..n {
            cells.push_str(&lab(&format!("{library}{i}"), &format!("shape=mxgraph.{library}.thing{i};"), "", f64::from(i) * 60.0, 200.0, 50.0, 50.0));
        }
    }
    let (_s, _dir, result) = opened("card.drawio", &file_of(&cells));
    let warnings: Vec<String> = result["file"]["warnings"].as_array().unwrap().iter().filter_map(|w| w.as_str().map(str::to_owned)).collect();
    assert!(
        warnings.contains(&"3 shapes from draw.io's shape libraries are drawn with DiaCraft's shapes of the same kind.".to_owned()),
        "{warnings:#?}"
    );
    assert!(
        warnings.contains(
            &"12 shapes from shape libraries DiaCraft does not draw are shown as rectangles: 7 of mxgraph.cisco19, 3 of mxgraph.office, 1 of mxgraph.mockup, and 1 more.".to_owned()
        ),
        "{warnings:#?}"
    );
    // The same words come from the `imported` field the window reads.
    let said = import::words(&import::Imported::from_json(&result["imported"]).unwrap());
    assert_eq!(&said[1..], &warnings[..]);
    // A file with no library shape has neither line.
    let (_s, _dir, plain) = opened("plain.drawio", &file_of(&lab("a", "", "x", 10.0, 10.0, 50.0, 50.0)));
    let none: Vec<String> = plain["file"]["warnings"].as_array().unwrap().iter().filter_map(|w| w.as_str().map(str::to_owned)).collect();
    assert!(none.iter().all(|w| !w.contains("shape libraries")), "{none:#?}");
}

/// The engine's half: the command line's `convert` reads a file with the same entry: a file read with no session makes the master's instance.
#[test]
fn dlib_v18_the_unattended_read_makes_the_same_instances() {
    let bytes = file_of(&lab("a", ANNOTATION_1, "Check the totals", 100.0, 100.0, 50.0, 100.0));
    let (doc, imported) = read_unattended(&bytes, "notes.drawio").expect("a drawing").expect("a draw.io file");
    let all = shapes(&doc);
    assert_eq!(all.len(), 1);
    assert_instance_of_the_text_annotation(&doc, &all[0]);
    assert_eq!(user(&all[0], "drawio_shape").as_deref(), Some("mxgraph.flowchart.annotation_1"));
    assert_eq!(imported.notes.iter().find(|n| n.class == "drawio_library_shape_drawn").map(|n| n.count), Some(1));
}

/// No key of the table is a name DiaCraft lists or finds: the Shapes window's masters and the search know the master by its own names.
#[test]
fn dlib_v19_no_key_is_found_by_the_search_or_listed() {
    let mut s = blank_session();
    let found_masters = |answer: &Json| -> usize {
        answer["results"].as_array().map_or(0, |stencils| stencils.iter().map(|st| st["masters"].as_array().map_or(0, Vec::len)).sum())
    };
    // The names of the table are the file's, not DiaCraft's words: no master is found by them, and the listing does not hold them.
    for text in std::iter::once("mxgraph").chain(diacraft_mxfile::library::rows().iter().map(|row| row.key)) {
        let found = run(&mut s, "stencil.search", json!({ "text": text }));
        assert_eq!(found_masters(&found), 0, "{text}: {found}");
    }
    assert!(!run(&mut s, "stencil.list", json!({})).to_string().contains("mxgraph"));
    assert!(!diacraft_mxfile::library::rows().is_empty());
}

/// The shape copied in DiaCraft and pasted into a new drawing brings the master, and the pasted shape is its instance with the name kept.
#[test]
fn dlib_v20_a_copy_pasted_into_a_new_drawing_brings_the_master_and_the_name() {
    let (mut s, _dir, _) = opened("notes.drawio", &file_of(&lab("a", ANNOTATION_1, "Check the totals", 100.0, 100.0, 50.0, 100.0)));
    let (id, page) = {
        let doc = s.document().unwrap();
        (named(doc)[0].id, doc.first_foreground_page().unwrap().id)
    };
    run(&mut s, "edit.copy", json!({"ids": [id], "page": page}));
    // Pasted into another drawing, as the clipboard carries it between two windows.
    let bytes = crate::clip_shapes::fragment_of(&s);
    let mut s = blank_session();
    s.receive_clipboard(diacraft_engine::ClipboardOffer::Shapes(&bytes)).expect("the shapes are read");
    run(&mut s, "edit.paste", json!({}));
    let doc = s.document().unwrap();
    let all = named(doc);
    assert_eq!(all.len(), 1, "the pasted shape");
    assert_eq!(master_name(doc, &all[0]).as_deref(), Some("Text Annotation"));
    assert_eq!(masters_called(doc, "Text Annotation"), 1);
    assert_eq!(user(&all[0], "drawio_shape").as_deref(), Some("mxgraph.flowchart.annotation_1"));
    assert_eq!(text(&all[0]), "Check the totals");
    // As draw.io's clipboard form it is written by the same rule: its library name again.
    let copied = run(&mut s, "edit.copy_drawio", json!({"ids": [all[0].id]}));
    assert!(copied["xml"].as_str().unwrap_or_default().contains("shape=mxgraph.flowchart.annotation_1"), "{copied}");
}

/// The text another editor copies is read by the same step, so a pasted annotation is an instance of the master too, which the paste brings in with it.
#[test]
fn a_pasted_diagram_with_an_annotation_brings_the_master_and_the_instance() {
    use crate::drawio_paste::{model, paste, shapes_of};
    use diacraft_engine::external::Kind;

    let cells = lab("a", ANNOTATION_1, "Pasted note", 40.0, 40.0, 50.0, 100.0);
    let mut s = blank_session();
    let ids = paste(&mut s, &shapes_of(Kind::Text, model(&cells).as_bytes()), json!({}));
    assert_eq!(ids.len(), 1);
    let doc = s.document().unwrap();
    let page = doc.first_foreground_page().unwrap();
    let shape = page.shapes.iter().find(|shape| shape.id == ids[0]).expect("the pasted shape").clone();
    assert_eq!(master_name(doc, &shape).as_deref(), Some("Text Annotation"));
    assert_eq!(masters_called(doc, "Text Annotation"), 1);
    assert_eq!(user(&shape, "drawio_shape").as_deref(), Some("mxgraph.flowchart.annotation_1"));
    assert_eq!(text(&shape), "Pasted note");
    assert!(!has_own_outline(&shape));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ in the browser

/// The file of one `annotation_1`, the note of the browser's tests.
fn one_annotation() -> Vec<u8> {
    file_of(&lab("a", ANNOTATION_1, "Check the totals", 100.0, 100.0, 50.0, 100.0))
}

/// The stencil whose file the Text Annotation's master is read from.
fn annotation_stencil() -> &'static str {
    diacraft_engine::stencil::store::file_of("bpmn.text-annotation").expect("the Text Annotation is read from a stencil file")
}

/// In the browser, before the file of the Text Annotation's stencil has come, the open of a diagram with an annotation waits for it (issue #32 with stencils on demand): `not_loaded` for that
/// stencil, which is asked for, and the drawing on view as it was. Once the file is here the same open gives the Text Annotation, not a stand-in.
#[test]
fn in_the_browser_the_open_waits_for_the_stencil_of_the_annotation_and_then_gives_the_master() {
    use diacraft_engine::stencil::store::{self, Provider, with_provider};
    let dir = Dir::new();
    let path = dir.write("notes.drawio", &one_annotation());
    let stencil = annotation_stencil();
    with_provider(&Provider::fetched(), || {
        let mut s = blank_session();
        let before = s.document().cloned();
        let error = s.execute("file.open", &json!({ "path": path })).unwrap_err();
        assert!(matches!(&error, diacraft_engine::EngineError::NotLoaded { stencil: named, .. } if named == stencil), "{error:?}");
        assert_eq!(s.document().cloned(), before, "the drawing on view is as it was");
        assert_eq!(store::take_wanted().iter().map(|want| want.id).collect::<Vec<_>>(), [stencil], "the stencil is asked for");
        store::supply(stencil, diacraft_engine::stencil::files::build(stencil).unwrap().bytes).unwrap();
        run(&mut s, "file.open", json!({ "path": path }));
        let doc = s.document().unwrap();
        let all = shapes(doc);
        assert_eq!(all.len(), 1);
        assert_instance_of_the_text_annotation(doc, &all[0]);
    });
}

/// In the browser the file is in the engine's memory, read once: the open that waits puts it back, so that the window can open it again, and the second open takes it.
#[test]
fn in_the_browser_a_file_read_once_from_memory_is_kept_for_the_open_that_follows_the_wait() {
    use diacraft_engine::memfs::{self, Keep};
    use diacraft_engine::stencil::store::{self, Provider, with_provider};
    struct Memory;
    impl Drop for Memory {
        fn drop(&mut self) {
            memfs::use_on_this_thread(false);
        }
    }
    memfs::use_on_this_thread(true);
    memfs::clear();
    let _memory = Memory;
    let path = std::path::PathBuf::from("/web/1/notes.drawio");
    memfs::put(&path, one_annotation(), Keep::Once).unwrap();
    let stencil = annotation_stencil();
    with_provider(&Provider::fetched(), || {
        let mut s = blank_session();
        let params = json!({ "path": path.to_str().unwrap() });
        assert!(matches!(s.execute("file.open", &params), Err(diacraft_engine::EngineError::NotLoaded { .. })));
        assert!(memfs::contains(&path), "the file is kept to be opened again");
        store::supply(stencil, diacraft_engine::stencil::files::build(stencil).unwrap().bytes).unwrap();
        run(&mut s, "file.open", params);
        assert!(!memfs::contains(&path), "the open took it, as an open does");
        let doc = s.document().unwrap();
        assert_instance_of_the_text_annotation(doc, &shapes(doc)[0]);
    });
}

/// In the browser, a stencil whose file could not be had does not stop the open: the annotation opens as a stand-in, and the stencil is not asked for again.
#[test]
fn in_the_browser_an_annotation_whose_stencil_failed_opens_as_a_stand_in() {
    use diacraft_engine::stencil::store::{self, Provider, Why, with_provider};
    let dir = Dir::new();
    let path = dir.write("notes.drawio", &one_annotation());
    with_provider(&Provider::fetched(), || {
        store::fail(annotation_stencil(), Why::Server(404));
        let mut s = blank_session();
        run(&mut s, "file.open", json!({ "path": path }));
        let doc = s.document().unwrap();
        let all = shapes(doc);
        assert_eq!(all.len(), 1);
        assert_eq!(master_name(doc, &all[0]), None, "a stand-in");
        assert_eq!(masters_called(doc, "Text Annotation"), 0);
        assert!(store::take_wanted().is_empty(), "the stencil that failed is not asked for again");
    });
}

// ------------------------------------------------------------------------------------------------------------------------------------------------: draw.io's flowchart library

/// The flowchart library's names that maps to a master, and the master's id.
const FLOWCHART_MASTERS: [(&str, &str); 29] = [
    ("annotation_1", "bpmn.text-annotation"),
    ("annotation_2", "bpmn.text-annotation"),
    ("process", "process"),
    ("decision", "decision"),
    ("terminator", "terminator"),
    ("data", "data"),
    ("database", "flowchart-misc.database"),
    ("document", "document"),
    ("document2", "document"),
    ("multi-document", "multiple_documents"),
    ("predefined_process", "predefined_process"),
    ("manual_input", "manual_input"),
    ("manual_operation", "manual_operation"),
    ("preparation", "preparation"),
    ("on-page_reference", "on_page_reference"),
    ("off-page_reference", "off_page_reference"),
    ("display", "display"),
    ("delay", "delay"),
    ("internal_storage", "internal_storage"),
    ("stored_data", "external_data"),
    ("or", "summing_junction"),
    ("or_2", "or"),
    ("summing_function", "or"),
    ("summing_junction", "summing_junction"),
    ("collate", "flowchart-misc.collate"),
    ("sort", "flowchart-misc.sort"),
    ("merge_or_storage", "flowchart-misc.merge"),
    ("extract_or_measurement", "flowchart-misc.extract"),
    ("direct_data", "database"),
];

/// The two names draws as the figure `ellipse`.
const FLOWCHART_FIGURES: [&str; 2] = ["start_1", "start_2"];

/// The style of a flowchart library shape named `name`.
fn flowchart(name: &str) -> String {
    format!("shape=mxgraph.flowchart.{name};")
}

/// The `BaseID`s a master of the engine's built-in master `id` has in a drawing, in either unit system.
fn base_ids(id: &str) -> Vec<String> {
    let spec = diacraft_engine::stencil::find_master(id).unwrap_or_else(|| panic!("no built-in master {id}"));
    assert_eq!(spec.id, id, "the id of a row is the master's own");
    [diacraft_engine::stencil::Units::Us, diacraft_engine::stencil::Units::Metric]
        .into_iter()
        .map(|units| {
            let mut doc = Document::new_blank();
            let made = diacraft_engine::stencil::ensure_master_in(&mut doc, spec, units).expect("the master is made");
            doc.master(made).and_then(|m| m.raw.get("BaseID")).expect("a BaseID").to_owned()
        })
        .collect()
}

/// Whether `shape` is an instance of the built-in master `id`.
fn is_instance_of(doc: &Document, shape: &Shape, id: &str) -> bool {
    let base = shape.master.and_then(|m| doc.master(m)).and_then(|m| m.raw.get("BaseID"));
    base.is_some_and(|base| base_ids(id).iter().any(|want| want == base))
}

/// The rows of the shape's own `Connection` section that hold a cell of its own, as `(X, Y)` of their values: an instance's worked-out rows are the master's formulas inherited with their values.
fn local_points(shape: &Shape) -> Vec<(f64, f64)> {
    let Some(section) = shape.sheet.section(&SectionKey::new("Connection", None)) else { return Vec::new() };
    let value = |row: &Row, name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap_or(f64::NAN);
    section
        .rows
        .iter()
        .filter(|row| !row.del && row.cells.values().any(|c| c.origin() == diacraft_doc::Origin::Local))
        .map(|row| (value(row, "X"), value(row, "Y")))
        .collect()
}

/// How many connection points the shape `id` shows.
fn shown_points(doc: &Document, id: u32) -> usize {
    diacraft_engine::draw::connection_points(doc, doc.first_foreground_page().unwrap().id, id).len()
}

/// The drawing saved as `.drawio`.
pub(crate) fn saved(doc: &Document) -> String {
    String::from_utf8(save_drawio(doc, &options()).expect("the drawing is saved").bytes).unwrap()
}

/// 300 decisions are 300 instances of one master of the drawing, and the report counts them once by key.
#[test]
fn dlib_v6_three_hundred_decisions_are_instances_of_one_master() {
    let cells: String = (0..300)
        .map(|i| lab(&format!("d{i}"), &flowchart("decision"), "", f64::from(i % 20) * 120.0, f64::from(i / 20) * 120.0, 100.0, 100.0))
        .collect();
    let (s, _dir, result) = opened("many.drawio", &file_of(&cells));
    let doc = s.document().unwrap();
    let all = shapes(doc);
    assert_eq!(all.len(), 300);
    assert!(is_instance_of(doc, &all[0], "decision"));
    assert!(all.iter().all(|shape| shape.master == all[0].master && !has_own_outline(shape)), "one master for all of them");
    assert_eq!(masters_called(doc, "Decision"), 1);
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(300));
    assert_eq!(cases(&result, "drawio_library_shape_drawn"), ["mxgraph.flowchart.decision 300"]);
    assert_eq!(counted(&result, "drawio_shape_approximated"), None);
    assert_eq!(check_session(&s), Ok(()));
}

/// The connector of the first page: its shape id.
fn connector_of(doc: &Document) -> u32 {
    doc.first_foreground_page().unwrap().connects.iter().next().map(|c| c.from_sheet).expect("a connector")
}

/// A connector fixed at the bottom middle of a decision is glued to the master's own point there, and the shape gets no row; saved, the connector says so and the shape writes no `points`
/// of its own (the master's are the library shape's own in draw.io).
#[test]
fn dlib_v7_a_fixed_end_at_the_bottom_of_a_decision_is_glued_to_the_masters_point() {
    let cells = [
        lab("a", &flowchart("decision"), "", 100.0, 100.0, 100.0, 100.0),
        lab("b", "", "", 100.0, 400.0, 100.0, 100.0),
        link("e", "exitX=0.5;exitY=1;", "a", "b"),
    ]
    .concat();
    let (s, _dir, _) = opened("link.drawio", &file_of(&cells));
    let doc = s.document().unwrap();
    let shape = named(doc).remove(0);
    assert!(is_instance_of(doc, &shape, "decision"));
    assert_eq!(local_points(&shape), Vec::new(), "no Connection row of its own");
    let page = doc.first_foreground_page().unwrap();
    let corners = diacraft_engine::draw::shape_corners(doc, page.id, shape.id).expect("corners");
    let bottom = ((corners[0].0 + corners[1].0) / 2.0, (corners[0].1 + corners[1].1) / 2.0);
    let points = diacraft_engine::draw::connection_points(doc, page.id, shape.id);
    let at = points.iter().find(|p| (p.x - bottom.0).hypot(p.y - bottom.1) < 0.005).expect("the master has a point at the bottom middle");
    let begin = page.connects.iter().find(|c| c.to_sheet == shape.id && c.from_cell.as_deref() == Some("BeginX")).expect("the begin is glued");
    assert_eq!(begin.to_part, Some(100 + at.index), "glued to the master's row");
    // Saved: the connector leaves at the same place, and the shape lists no point of its own.
    let xml = saved(doc);
    let cell = format!("s{}", shape.id);
    assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some("mxgraph.flowchart.decision"), "{}", style_of(&xml, &cell));
    assert_eq!(key_of(&xml, &cell, "points"), None, "{}", style_of(&xml, &cell));
    let connector = format!("s{}", connector_of(doc));
    assert_eq!(key_of(&xml, &connector, "exitX").as_deref(), Some("0.5"), "{}", style_of(&xml, &connector));
    assert_eq!(key_of(&xml, &connector, "exitY").as_deref(), Some("1"), "{}", style_of(&xml, &connector));
    assert_eq!(check_session(&s), Ok(()));
}

/// The second case: a fixed end where the decision has no point makes one local row there, which the save writes as the shape's `points`.
#[test]
fn dlib_v7_a_fixed_end_where_a_decision_has_no_point_adds_one_row_and_saves_it() {
    let cells = [
        lab("a", &flowchart("decision"), "", 100.0, 100.0, 100.0, 100.0),
        lab("b", "", "", 400.0, 400.0, 100.0, 100.0),
        link("e", "exitX=0.25;exitY=0.25;exitPerimeter=0;", "a", "b"),
    ]
    .concat();
    let (s, _dir, _) = opened("link.drawio", &file_of(&cells));
    let doc = s.document().unwrap();
    let shape = named(doc).remove(0);
    let own = local_points(&shape);
    assert_eq!(own.len(), 1, "one row of its own: {own:?}");
    close(own[0].0, 0.25, "X is Width*0.25");
    close(own[0].1, 0.75, "Y is Height*0.75");
    let page = doc.first_foreground_page().unwrap();
    let begin = page.connects.iter().find(|c| c.to_sheet == shape.id && c.from_cell.as_deref() == Some("BeginX")).expect("the begin is glued");
    let glued = diacraft_engine::draw::connection_points(doc, page.id, shape.id)
        .into_iter()
        .find(|p| Some(100 + p.index) == begin.to_part)
        .expect("the glued row is shown");
    let corners = diacraft_engine::draw::shape_corners(doc, page.id, shape.id).expect("corners");
    let left = corners.iter().map(|c| c.0).fold(f64::INFINITY, f64::min);
    let low = corners.iter().map(|c| c.1).fold(f64::INFINITY, f64::min);
    close(glued.x - left, 0.25, "a quarter across");
    close(glued.y - low, 0.75, "three quarters up");
    let xml = saved(doc);
    let cell = format!("s{}", shape.id);
    assert_eq!(key_of(&xml, &cell, "points").as_deref(), Some("[[0.25,0.25]]"), "{}", style_of(&xml, &cell));
    let connector = format!("s{}", connector_of(doc));
    assert_eq!(key_of(&xml, &connector, "exitX").as_deref(), Some("0.25"), "{}", style_of(&xml, &connector));
    assert_eq!(key_of(&xml, &connector, "exitY").as_deref(), Some("0.25"), "{}", style_of(&xml, &connector));
    assert_eq!(check_session(&s), Ok(()));
}

/// A database with a `points` list has those two rows of its own in place of the master's, and is saved with them.
#[test]
fn dlib_v8_a_database_with_points_shows_them_in_place_of_the_masters() {
    let style = format!("{}points=[[0.5,0],[0.5,1]];", flowchart("database"));
    let (s, _dir, _) = opened("points.drawio", &file_of(&lab("a", &style, "", 100.0, 100.0, 60.0, 80.0)));
    let doc = s.document().unwrap();
    let shape = named(doc).remove(0);
    assert!(is_instance_of(doc, &shape, "flowchart-misc.database"));
    let own = local_points(&shape);
    assert_eq!(own.len(), 2, "two rows of its own: {own:?}");
    close(own[0].0, 0.3, "top: X");
    close(own[0].1, 0.8, "top: Y");
    close(own[1].0, 0.3, "bottom: X");
    close(own[1].1, 0.0, "bottom: Y");
    assert_eq!(shown_points(doc, shape.id), 2, "none of the master's");
    let xml = saved(doc);
    let cell = format!("s{}", shape.id);
    assert_eq!(key_of(&xml, &cell, "points").as_deref(), Some("[[0.5,0],[0.5,1]]"), "{}", style_of(&xml, &cell));
    // Opened again, the same two points.
    let back = reopen(&xml);
    let again = named(&back).remove(0);
    assert!(is_instance_of(&back, &again, "flowchart-misc.database"));
    assert_eq!(shown_points(&back, again.id), 2);
}

/// The wrong case and a name with no row stay stand-ins, kept by name and counted.
#[test]
fn dlib_v9_a_wrong_case_name_and_loop_limit_stay_stand_ins() {
    let cells = [
        lab("a", "shape=mxgraph.Flowchart.Decision;", "", 100.0, 100.0, 100.0, 100.0),
        lab("b", "shape=mxgraph.flowchart.loop_limit;", "", 300.0, 100.0, 100.0, 60.0),
    ]
    .concat();
    let (s, _dir, result) = opened("miss.drawio", &file_of(&cells));
    let doc = s.document().unwrap();
    for (shape, name) in shapes(doc).iter().zip(["mxgraph.Flowchart.Decision", "mxgraph.flowchart.loop_limit"]) {
        assert_eq!(user(shape, "drawio_shape").as_deref(), Some(name));
        assert!(shape.master.is_none(), "{name}: a stand-in");
    }
    assert_eq!(counted(&result, "drawio_shape_approximated"), Some(2));
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), None);
    assert!(doc.masters.is_empty());
}

/// One row of an outline: its type and the values of its cells by name.
type OutlineRow = (String, Vec<(String, f64)>);

/// The `Geometry` sections of a shape's own sheet, each as its rows.
fn outline_rows(shape: &Shape) -> Vec<Vec<OutlineRow>> {
    shape
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Geometry")
        .map(|s| {
            s.rows
                .iter()
                .map(|r| {
                    let mut cells: Vec<(String, f64)> = r
                        .cells
                        .iter()
                        .filter_map(|(name, c)| c.value.as_ref().and_then(Value::number).map(|v| (name.as_str().to_owned(), v)))
                        .collect();
                    cells.sort_by(|a, b| a.0.cmp(&b.0));
                    (r.row_type.as_deref().unwrap_or("").to_owned(), cells)
                })
                .collect()
        })
        .collect()
}

/// Asserts that `shape`, `w` by `h` in, has no master and one outline of its own: one `Ellipse` row that fills the box.
fn assert_the_ellipse_figure(shape: &Shape, w: f64, h: f64) {
    assert!(shape.master.is_none(), "no master");
    assert!(has_own_outline(shape), "its outline is its own");
    let outline = outline_rows(shape);
    assert_eq!(outline.len(), 1, "one Geometry section: {outline:?}");
    assert_eq!(outline[0].len(), 1, "one row: {outline:?}");
    assert_eq!(outline[0][0].0, "Ellipse");
    assert_eq!(outline[0][0].1.len(), 6, "{outline:?}");
    let want = [("A", w), ("B", h / 2.0), ("C", w / 2.0), ("D", h), ("X", w / 2.0), ("Y", h / 2.0)];
    for ((name, value), (want_name, want_value)) in outline[0][0].1.iter().zip(want) {
        assert_eq!(name, want_name);
        close(*value, want_value, name);
    }
}

/// `start_1` opens as the ellipse figure, with no master, its name kept and counted as drawn; saved as `.drawio` it is `start_1` again, and not an `ellipse`.
#[test]
fn dlib_v10_start_1_opens_as_the_ellipse_figure_and_is_saved_back_by_its_name() {
    let (s, _dir, result) = opened("start.drawio", &file_of(&lab("a", &flowchart("start_1"), "Start", 100.0, 100.0, 100.0, 60.0)));
    let doc = s.document().unwrap();
    let all = shapes(doc);
    assert_eq!(all.len(), 1);
    let shape = &all[0];
    assert_the_ellipse_figure(shape, 1.0, 0.6);
    assert!(doc.masters.is_empty(), "no master is brought in");
    assert_eq!(user(shape, "drawio_shape").as_deref(), Some("mxgraph.flowchart.start_1"));
    for mark in MARKS {
        assert_eq!(user(shape, mark), None, "{mark}");
    }
    assert_eq!(text(shape), "Start");
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(1));
    assert_eq!(cases(&result, "drawio_library_shape_drawn"), ["mxgraph.flowchart.start_1 1"]);
    assert_eq!(counted(&result, "drawio_shape_approximated"), None);
    let xml = saved(doc);
    let cell = format!("s{}", shape.id);
    let style = style_of(&xml, &cell);
    assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some("mxgraph.flowchart.start_1"), "{style}");
    assert!(!style.split(';').any(|piece| piece == "ellipse"), "the named style `ellipse` would draw over the shape: {style}");
    assert!(!style.contains("stencil("), "{style}");
    // Opened again, the same figure.
    let back = reopen(&xml);
    assert_the_ellipse_figure(&shapes(&back)[0], 1.0, 0.6);
    assert_eq!(user(&shapes(&back)[0], "drawio_shape").as_deref(), Some("mxgraph.flowchart.start_1"));
    assert_eq!(check_session(&s), Ok(()));
}

/// `start_2` is the same figure in a square box.
#[test]
fn start_2_is_the_ellipse_figure_in_a_square_box() {
    let (s, _dir, _) = opened("start.drawio", &file_of(&lab("a", &flowchart("start_2"), "", 100.0, 100.0, 60.0, 60.0)));
    let doc = s.document().unwrap();
    assert_the_ellipse_figure(&shapes(doc)[0], 0.6, 0.6);
    let xml = saved(doc);
    let cell = format!("s{}", shapes(doc)[0].id);
    assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some("mxgraph.flowchart.start_2"), "{}", style_of(&xml, &cell));
}

/// A figure keeps its name through a change of its fill, and loses it when its outline is changed.
#[test]
fn a_figure_keeps_its_name_while_its_outline_is_still_the_ellipse() {
    let (mut s, _dir, _) = opened("start.drawio", &file_of(&lab("a", &flowchart("start_1"), "", 100.0, 100.0, 100.0, 60.0)));
    let (id, page) = {
        let doc = s.document().unwrap();
        (named(doc)[0].id, doc.first_foreground_page().unwrap().id)
    };
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "FillForegnd", "formula": "RGB(255,204,0)"}));
    let cell = format!("s{id}");
    let xml = saved(s.document().unwrap());
    assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some("mxgraph.flowchart.start_1"), "{}", style_of(&xml, &cell));
    assert_eq!(key_of(&xml, &cell, "fillColor").as_deref(), Some("#FFCC00"), "{}", style_of(&xml, &cell));
    // A triangle in place of the ellipse: written by its outline, with no library name.
    s.edit("outline", |d| {
        let part = Arc::make_mut(d.pages.get_mut(0).expect("a page"));
        let shape = Arc::make_mut(part.shapes.get_mut(0).expect("a shape"));
        let sheet = Arc::make_mut(&mut shape.sheet);
        sheet.remove_sections(|s| s.name.as_str() == "Geometry");
        let mut section = Section::new("Geometry", Some(0));
        for (ix, (kind, x, y)) in
            [("MoveTo", "0", "0"), ("LineTo", "Width", "0"), ("LineTo", "Width*0.5", "Height"), ("LineTo", "0", "0")].into_iter().enumerate()
        {
            let mut row = Row { ix: Some(u32::try_from(ix + 1).unwrap()), row_type: Some(Arc::from(kind)), ..Row::default() };
            let value = |text: &str| match text {
                "Width" => 1.0,
                "Width*0.5" => 0.5,
                "Height" => 0.6,
                _ => 0.0,
            };
            row.put_cell(&CellName::new("X"), Cell::with_formula(x, Value::from_number(value(x)))).unwrap();
            row.put_cell(&CellName::new("Y"), Cell::with_formula(y, Value::from_number(value(y)))).unwrap();
            section.rows.push(Arc::new(row));
        }
        sheet.sections.push(Arc::new(section));
        Ok(())
    })
    .unwrap();
    let xml = saved(s.document().unwrap());
    let style = style_of(&xml, &cell);
    assert!(!style.contains("mxgraph.flowchart"), "{style}");
}

/// A page that holds every row of the flowchart library opens each as its master or its figure, and saved as `.drawio` each has its name back.
#[test]
fn every_flowchart_row_opens_as_its_master_or_figure_and_is_saved_back_by_its_name() {
    let names: Vec<(&str, Option<&str>)> =
        FLOWCHART_MASTERS.iter().map(|(n, m)| (*n, Some(*m))).chain(FLOWCHART_FIGURES.iter().map(|n| (*n, None))).collect();
    let cells: String = names
        .iter()
        .enumerate()
        .map(|(i, (name, _))| {
            let i = i32::try_from(i).unwrap();
            lab(&format!("c{i}"), &flowchart(name), "", f64::from(i % 6) * 150.0, f64::from(i / 6) * 150.0, 100.0, 80.0)
        })
        .collect();
    let (s, _dir, result) = opened("library.drawio", &file_of(&cells));
    let doc = s.document().unwrap();
    // The members of an instance of a master of a group are shapes too, which hold no draw.io name.
    let all = named(doc);
    assert_eq!(all.len(), names.len());
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(u64::try_from(names.len()).unwrap()));
    assert_eq!(counted(&result, "drawio_shape_approximated"), None);
    for (shape, (name, master)) in all.iter().zip(&names) {
        assert_eq!(user(shape, "drawio_shape"), Some(format!("mxgraph.flowchart.{name}")));
        match master {
            Some(id) => assert!(is_instance_of(doc, shape, id) && !has_own_outline(shape), "{name}: an instance of {id}"),
            None => assert_the_ellipse_figure(shape, 1.0, 0.8),
        }
    }
    let xml = saved(doc);
    for (shape, (name, _)) in all.iter().zip(&names) {
        let cell = format!("s{}", shape.id);
        assert_eq!(key_of(&xml, &cell, "shape"), Some(format!("mxgraph.flowchart.{name}")), "{}", style_of(&xml, &cell));
    }
    // The saved file opens the same way again.
    let back = reopen(&xml);
    assert_eq!(named(&back).len(), names.len());
    for (shape, (name, master)) in named(&back).iter().zip(&names) {
        match master {
            Some(id) => assert!(is_instance_of(&back, shape, id), "{name}: an instance of {id} again"),
            None => assert!(shape.master.is_none() && outline_rows(shape).len() == 1, "{name}: the figure again"),
        }
    }
    assert_eq!(check_session(&s), Ok(()));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------: draw.io's basic shapes and block arrows

/// The basic library's names that maps, and the master's id.
const BASIC_MASTERS: [(&str, &str); 31] = [
    ("rect", "rectangle"),
    ("isocube", "cube"),
    ("4_point_star_2", "star_4"),
    ("6_point_star", "decorative.star-6"),
    ("8_point_star", "decorative.star-8"),
    ("star", "decorative.star-5"),
    ("acute_triangle", "triangle"),
    ("orthogonal_triangle", "right_triangle"),
    ("pentagon", "pentagon"),
    ("octagon2", "octagon"),
    ("donut", "donut"),
    ("drop", "drop"),
    ("no_symbol", "no_symbol"),
    ("pointed_oval", "pointed_oval"),
    ("pyramid", "pyramid"),
    ("plaque", "plaque"),
    ("frame", "frame"),
    ("frame_corner", "frame_corner"),
    ("diag_stripe", "diagonal_stripe"),
    ("half_circle", "semi_circle"),
    ("cone", "cone"),
    ("cone2", "cone"),
    ("diag_snip_rect", "snip_diagonal_corner_rectangle"),
    ("diag_round_rect", "round_diagonal_corner_rectangle"),
    ("corner_round_rect", "single_round_corner_rectangle"),
    ("heart", "decorative.heart"),
    ("flash", "decorative.lightning-bolt"),
    ("smiley", "decorative.smiling-face"),
    ("moon", "decorative.moon"),
    ("sun", "decorative.sun"),
    ("wave2", "decorative.wave"),
];

/// A block arrow: its name after `mxgraph.arrows2.`, the values its style gives, the master they choose, and the values a save writes beside the name.
type ArrowCase = (&'static str, &'static str, &'static str, &'static [(&'static str, &'static str)]);

/// Every block arrow that has a master. The notched and the striped arrow have masters that are lines, whose ends are where the arrow's box starts and ends.
const BLOCK_ARROWS: [ArrowCase; 13] = [
    ("arrow", "", "arrows.right", &[]),
    ("arrow", "direction=west;", "arrows.left", &[("direction", "west")]),
    ("arrow", "direction=north;", "arrows.up", &[("direction", "north")]),
    ("arrow", "direction=south;", "arrows.down", &[("direction", "south")]),
    ("arrow", "dy=0.6;dx=40;notch=20;", "arrows.notched", &[("notch", "15")]),
    ("arrow", "dy=0;dx=30;notch=30;", "chevron", &[("dy", "0"), ("notch", "15")]),
    ("twoWayArrow", "direction=west;", "arrows.left-right", &[]),
    ("twoWayArrow", "direction=south;", "arrows.up-down", &[("direction", "north")]),
    ("stripedArrow", "", "arrows.striped", &[]),
    ("bendArrow", "", "arrows.bent", &[]),
    ("uTurnArrow", "", "arrows.u-turn", &[]),
    ("quadArrow", "direction=north;", "arrows.four-way", &[]),
    ("triadArrow", "", "arrows.left-right-up", &[]),
];

/// The cells of `styles`, six to a row, each 100 px by 80 px, with their names `c0`, `c1`, …
fn grid(styles: &[String]) -> String {
    styles
        .iter()
        .enumerate()
        .map(|(i, style)| {
            let i = i32::try_from(i).unwrap();
            lab(&format!("c{i}"), style, "", f64::from(i % 6) * 150.0, f64::from(i / 6) * 150.0, 100.0, 80.0)
        })
        .collect()
}

/// A block arrow opens as the master its `direction`, notch and shaft choose, `flipH` is the instance's `FlipX`, and one that no master draws stays a stand-in.
#[test]
fn dlib_v11_a_block_arrow_opens_as_the_master_its_values_choose() {
    let cases: [(&str, Option<&str>); 7] = [
        ("shape=mxgraph.arrows2.arrow;dy=0.6;dx=40;notch=0;direction=north;", Some("arrows.up")),
        ("shape=mxgraph.arrows2.arrow;dy=0.6;dx=40;notch=0;flipH=1;", Some("arrows.right")),
        ("shape=mxgraph.arrows2.arrow;dy=0.6;dx=40;notch=0;direction=west;", Some("arrows.left")),
        ("shape=mxgraph.arrows2.arrow;dy=0.6;dx=40;notch=15;direction=south;", None),
        ("shape=mxgraph.arrows2.arrow;dy=0;dx=30;notch=30;", Some("chevron")),
        ("shape=mxgraph.arrows2.arrow;dy=0;dx=10;notch=0;", None),
        ("shape=mxgraph.arrows2.calloutArrow;", None),
    ];
    let styles: Vec<String> = cases.iter().map(|(style, _)| (*style).to_owned()).collect();
    let (s, _dir, result) = opened("arrows.drawio", &file_of(&grid(&styles)));
    let doc = s.document().unwrap();
    let all = named(doc);
    assert_eq!(all.len(), cases.len());
    for (shape, (style, master)) in all.iter().zip(cases) {
        match master {
            Some(id) => assert!(is_instance_of(doc, shape, id) && !has_own_outline(shape), "{style}: an instance of {id}"),
            None => assert!(shape.master.is_none() && has_section(shape, "Geometry"), "{style}: a stand-in"),
        }
        // The box is the file's: a master is not turned inside it.
        close(number(shape, "Width"), 1.0, style);
        close(number(shape, "Height"), 0.8, style);
    }
    close(number(&all[1], "FlipX"), 1.0, "flipH is the instance's FlipX");
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(4));
    assert_eq!(counted(&result, "drawio_shape_approximated"), Some(3));
    assert_eq!(check_session(&s), Ok(()));
}

/// A basic shape opens as DiaCraft's master with the file's fill and is saved back under its draw.io name; one that DiaCraft draws no figure of stays a stand-in.
#[test]
fn a_basic_shape_keeps_the_files_fill_and_name_and_the_basic_document_stays_a_stand_in() {
    let cells = [
        lab("s", "shape=mxgraph.basic.star;fillColor=#d5e8d4;", "", 100.0, 100.0, 100.0, 100.0),
        lab("r", "shape=mxgraph.basic.rect;fillColor=#dae8fc;", "Box", 300.0, 100.0, 120.0, 60.0),
        lab("d", "shape=mxgraph.basic.document;", "", 500.0, 100.0, 80.0, 80.0),
    ]
    .concat();
    let (s, _dir, result) = opened("basic.drawio", &file_of(&cells));
    let doc = s.document().unwrap();
    let all = named(doc);
    assert_eq!(all.len(), 3);
    assert!(is_instance_of(doc, &all[0], "decorative.star-5") && !has_own_outline(&all[0]), "the five-point star");
    assert!(is_instance_of(doc, &all[1], "rectangle") && !has_own_outline(&all[1]), "the rectangle");
    assert_eq!(text(&all[1]), "Box");
    assert!(all[2].master.is_none() && has_section(&all[2], "Geometry"), "no master draws draw.io's basic document");
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(2));
    assert_eq!(counted(&result, "drawio_shape_approximated"), Some(1));
    let xml = saved(doc);
    for (shape, name, fill) in [(&all[0], "mxgraph.basic.star", "#d5e8d4"), (&all[1], "mxgraph.basic.rect", "#dae8fc")] {
        let cell = format!("s{}", shape.id);
        assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some(name), "{}", style_of(&xml, &cell));
        assert!(key_of(&xml, &cell, "fillColor").is_some_and(|c| c.eq_ignore_ascii_case(fill)), "{name}: {}", style_of(&xml, &cell));
        assert_eq!(key_of(&xml, &cell, "direction"), None, "{name}");
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// Every row of the basic library opens as its master, is saved back under its name and opens as the same master again.
#[test]
fn every_basic_row_opens_as_its_master_and_is_saved_back_by_its_name() {
    let styles: Vec<String> = BASIC_MASTERS.iter().map(|(name, _)| format!("shape=mxgraph.basic.{name};")).collect();
    let (s, _dir, result) = opened("basic-all.drawio", &file_of(&grid(&styles)));
    let doc = s.document().unwrap();
    let all = named(doc);
    assert_eq!(all.len(), BASIC_MASTERS.len());
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(u64::try_from(BASIC_MASTERS.len()).unwrap()));
    assert_eq!(counted(&result, "drawio_shape_approximated"), None);
    let xml = saved(doc);
    for (shape, (name, master)) in all.iter().zip(BASIC_MASTERS) {
        assert!(is_instance_of(doc, shape, master) && !has_own_outline(shape), "{name}: an instance of {master}");
        let cell = format!("s{}", shape.id);
        assert_eq!(key_of(&xml, &cell, "shape"), Some(format!("mxgraph.basic.{name}")), "{}", style_of(&xml, &cell));
    }
    let back = reopen(&xml);
    for (shape, (name, master)) in named(&back).iter().zip(BASIC_MASTERS) {
        assert!(is_instance_of(&back, shape, master), "{name}: an instance of {master} again");
    }
    assert_eq!(named(&back).len(), BASIC_MASTERS.len());
    assert_eq!(check_session(&s), Ok(()));
}

/// Every row of the block arrows opens as its master, is saved back under its name with the values that chose it (and no other), and opens as the same master again.
#[test]
fn every_block_arrow_is_saved_with_the_values_that_chose_it_and_reopens_as_the_same_master() {
    let styles: Vec<String> = BLOCK_ARROWS.iter().map(|(name, values, _, _)| format!("shape=mxgraph.arrows2.{name};{values}")).collect();
    let (s, _dir, result) = opened("arrows-all.drawio", &file_of(&grid(&styles)));
    let doc = s.document().unwrap();
    let all = named(doc);
    assert_eq!(all.len(), BLOCK_ARROWS.len());
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(u64::try_from(BLOCK_ARROWS.len()).unwrap()));
    assert_eq!(counted(&result, "drawio_shape_approximated"), None);
    let xml = saved(doc);
    for (shape, (name, values, master, written)) in all.iter().zip(BLOCK_ARROWS) {
        assert!(is_instance_of(doc, shape, master) && !has_own_outline(shape), "{name} {values}: an instance of {master}");
        let cell = format!("s{}", shape.id);
        assert_eq!(key_of(&xml, &cell, "shape"), Some(format!("mxgraph.arrows2.{name}")), "{}", style_of(&xml, &cell));
        for key in ["direction", "dy", "notch", "dx"] {
            let want = written.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
            assert_eq!(key_of(&xml, &cell, key).as_deref(), want, "{name} {values} {key}: {}", style_of(&xml, &cell));
        }
    }
    let back = reopen(&xml);
    assert_eq!(named(&back).len(), BLOCK_ARROWS.len());
    for (shape, (name, values, master, _)) in named(&back).iter().zip(BLOCK_ARROWS) {
        assert!(is_instance_of(&back, shape, master), "{name} {values}: an instance of {master} again");
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// The masters of that are groups: a cube, a pyramid, a half circle and a smiling face.
const GROUPED: [(&str, &str); 4] =
    [("isocube", "cube"), ("pyramid", "pyramid"), ("half_circle", "semi_circle"), ("smiley", "decorative.smiling-face")];

/// Whether `xml` holds a cell inside the cell `cell`.
fn has_cells_inside(xml: &str, cell: &str) -> bool {
    xml.contains(&format!("parent=\"{cell}\""))
}

/// A master that is a group comes back as one cell of its library name, with no cell for its parts, which draw.io draws from the name, and opens as the same master again: saved, copied as a
/// draw.io diagram, and saved after a `.vsdx` round trip.
#[test]
fn a_library_shape_of_a_group_master_is_saved_as_one_cell_of_its_name() {
    let styles: Vec<String> = GROUPED.iter().map(|(name, _)| format!("shape=mxgraph.basic.{name};")).collect();
    let (mut s, dir, _) = opened("parts.drawio", &file_of(&grid(&styles)));
    let doc = s.document().unwrap();
    let all = named(doc);
    assert_eq!(all.len(), GROUPED.len());
    assert!(all.iter().all(|shape| !shape.children.is_empty()), "each of these masters is a group");
    let xml = saved(doc);
    for (shape, (name, _)) in all.iter().zip(GROUPED) {
        let cell = format!("s{}", shape.id);
        assert_eq!(key_of(&xml, &cell, "shape"), Some(format!("mxgraph.basic.{name}")), "{}", style_of(&xml, &cell));
        assert!(!has_cells_inside(&xml, &cell), "{name}: no cell for a part");
    }
    let ids: Vec<u32> = all.iter().map(|shape| shape.id).collect();
    let copy = diacraft_engine::draw::copy_diagram(doc, doc.first_foreground_page().unwrap().id, &ids).expect("a copy");
    assert_eq!(copy.cells, GROUPED.len(), "one cell for each shape");
    let back = reopen(&xml);
    assert_eq!(named(&back).len(), GROUPED.len());
    for (shape, (name, master)) in named(&back).iter().zip(GROUPED) {
        assert!(is_instance_of(&back, shape, master), "{name}: an instance of {master} again");
    }
    let vsdx = dir.path("parts.vsdx");
    run(&mut s, "file.save_as", json!({"path": vsdx, "force": true}));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": vsdx}));
    let doc = again.document().unwrap();
    let xml = saved(doc);
    for (shape, (name, _)) in named(doc).iter().zip(GROUPED) {
        let cell = format!("s{}", shape.id);
        assert_eq!(key_of(&xml, &cell, "shape"), Some(format!("mxgraph.basic.{name}")), "{}", style_of(&xml, &cell));
        assert!(!has_cells_inside(&xml, &cell), "{name}: no cell for a part after .vsdx");
    }
}

/// Text typed into a part of the cube is no part of draw.io's cube: the shape is written as the group it is, with its parts and the text, and not under the library name.
#[test]
fn a_changed_part_of_a_group_master_ends_the_way_back_to_the_library_name() {
    let (mut s, _dir, _) = opened("cube.drawio", &file_of(&lab("a", "shape=mxgraph.basic.isocube;", "", 100.0, 100.0, 100.0, 100.0)));
    let cube = named(s.document().unwrap()).remove(0);
    let part = cube.children.iter().next().expect("a part").id;
    run(&mut s, "shape.set_text", json!({"id": part, "text": "front"}));
    let xml = saved(s.document().unwrap());
    let cell = format!("s{}", cube.id);
    assert!(!xml.contains("mxgraph.basic.isocube"), "{xml}");
    assert!(has_cells_inside(&xml, &cell), "{xml}");
    assert!(xml.contains("front"), "the part's text is kept: {xml}");
}

/// What a shape reads in a cell, its own or by inheritance, as text in lower case.
fn reads(doc: &Document, id: u32, cell: &str) -> String {
    let page = doc.first_foreground_page().unwrap().id;
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
    let found = Resolver::new(doc).resolve(&sheet, &CellAddr::direct(cell));
    found.and_then(|r| r.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_ascii_lowercase())).unwrap_or_default()
}

/// The four group masters opened from cells of `paint`, in [`GROUPED`]'s order.
fn grouped_with(paint: &str) -> (Session, Dir, [Arc<Shape>; 4]) {
    let styles: Vec<String> = GROUPED.iter().map(|(name, _)| format!("shape=mxgraph.basic.{name};{paint}")).collect();
    let (s, dir, _) = opened("paint.drawio", &file_of(&grid(&styles)));
    let all: [Arc<Shape>; 4] = named(s.document().unwrap()).try_into().expect("four shapes");
    (s, dir, all)
}

/// What every part of `shape` reads in `cell`.
fn parts_read(doc: &Document, shape: &Shape, cell: &str) -> Vec<String> {
    shape.children.iter().map(|part| reads(doc, part.id, cell)).collect()
}

/// The file's fill and line reach the parts of a master that is a group, which take neither from their group. The half circle is drawn by its one part, the faces of the cube
/// keep their shades of the file's fill, and the eyes of the smiling face stay filled with its line.
#[test]
fn dlib_r10_the_files_fill_and_line_reach_the_parts_of_a_group_master() {
    let (s, _dir, [cube, pyramid, half, face]) = grouped_with("fillColor=#ffd000;strokeColor=#ff0000;strokeWidth=3;");
    let doc = s.document().unwrap();
    for shape in [&cube, &pyramid, &half, &face] {
        let parts = shape.children.len();
        assert_eq!(parts_read(doc, shape, "LineColor"), vec!["#ff0000"; parts], "shape {}", shape.id);
        assert_eq!(parts_read(doc, shape, "LineWeight"), vec![reads(doc, shape.id, "LineWeight"); parts], "shape {}", shape.id);
    }
    assert_eq!(parts_read(doc, &half, "FillForegnd"), ["#ffd000"]);
    assert_eq!(parts_read(doc, &face, "FillForegnd"), ["#ff0000", "#ff0000"]);
    let faces = parts_read(doc, &cube, "FillForegnd");
    assert!(faces.iter().all(|fill| fill != "#ffd000" && fill != "#ffffff"), "shades of the file's fill: {faces:?}");
}

/// A shape with no fill and no line in the file has parts with none, but for the eyes of the smiling face, which are filled with its line.
#[test]
fn dlib_r10_a_group_master_with_no_fill_and_no_line_has_parts_with_none() {
    let (s, _dir, [cube, _, half, face]) = grouped_with("fillColor=none;strokeColor=none;");
    let doc = s.document().unwrap();
    assert_eq!(parts_read(doc, &half, "FillPattern"), ["0"]);
    assert_eq!(parts_read(doc, &half, "LinePattern"), ["0"]);
    assert_eq!(parts_read(doc, &cube, "FillPattern"), ["0", "0"]);
    let eyes = parts_read(doc, &face, "FillPattern");
    assert!(eyes.iter().all(|pattern| pattern != "0"), "{eyes:?}");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the arrows whose masters are lines

/// One of the two block arrows whose masters are lines: draw.io's name after `mxgraph.arrows2.`, the values its style gives, DiaCraft's master, the values a save writes beside the name,
/// and how thick the master draws the arrow, in inches.
type LineArrow = (&'static str, &'static str, &'static str, &'static [(&'static str, &'static str)], f64);

const LINE_ARROWS: [LineArrow; 2] =
    [("arrow", "dy=0.6;dx=40;notch=15;", "arrows.notched", &[("notch", "15")], 0.315), ("stripedArrow", "", "arrows.striped", &[], 0.3938)];

/// Each of [`LINE_ARROWS`] with `more` in its style and the label "Go", 200 px by 60 px, and under each a plain box of the same geometry, which says where that box is in the drawing.
fn line_arrows(more: &str) -> (Session, Dir, Json) {
    let cells: String = LINE_ARROWS
        .iter()
        .zip([100.0, 300.0])
        .enumerate()
        .map(|(i, ((name, values, ..), y))| {
            let arrow = format!("shape=mxgraph.arrows2.{name};{values}fillColor=#ffd000;{more}");
            lab(&format!("a{i}"), &arrow, "Go", 200.0, y, 200.0, 60.0) + &lab(&format!("r{i}"), "rounded=0;", "", 200.0, y, 200.0, 60.0)
        })
        .collect();
    opened("line-arrows.drawio", &file_of(&cells))
}

/// The plain boxes of [`line_arrows`].
fn plain_boxes(doc: &Document) -> Vec<Arc<Shape>> {
    shapes(doc).into_iter().filter(|s| user(s, "drawio_shape").is_none()).collect()
}

/// The centre of a box, from its pin.
fn centre(shape: &Shape) -> (f64, f64) {
    (number(shape, "PinX"), number(shape, "PinY"))
}

/// Holds the ends of `line` to `tail` and `tip`, each from `centre`.
fn assert_ends(line: &Shape, centre: (f64, f64), tail: (f64, f64), tip: (f64, f64), what: &str) {
    for (cell, want) in [("BeginX", centre.0 + tail.0), ("BeginY", centre.1 + tail.1), ("EndX", centre.0 + tip.0), ("EndY", centre.1 + tip.1)] {
        close(number(line, cell), want, &format!("{what}: {cell}"));
    }
}

/// Holds `arrow` to be the line of `kind` between the middles of the sides of the box `plain`, with the file's fill and text.
fn assert_a_line_arrow(doc: &Document, arrow: &Shape, plain: &Shape, (name, _, master, _, thick): LineArrow) {
    assert!(is_instance_of(doc, arrow, master) && !has_own_outline(arrow), "{name}: an instance of {master}");
    assert_ends(arrow, centre(plain), (-1.0, 0.0), (1.0, 0.0), name);
    close(number(arrow, "Width"), 2.0, name);
    assert!((number(arrow, "Height") - thick).abs() < 0.001, "{name}: {} thick", number(arrow, "Height"));
    assert_eq!(formula(arrow, "PinY").as_deref(), Some("(BeginY+EndY)/2"), "{name}: the pin follows the ends");
    assert_eq!(reads(doc, arrow.id, "FillForegnd"), "#ffd000", "{name}");
    assert_eq!(text(arrow), "Go", "{name}");
    assert!(MARKS.iter().all(|mark| user(arrow, mark).is_none()), "{name}");
}

/// Draw.io's notched and striped arrows are instances of DiaCraft's two arrows that are lines. The line runs from the middle of the box's left side to the middle of its right
/// side, and is as thick as its master draws it, whatever the box's height was.
#[test]
fn dlib_r22_the_notched_and_the_striped_arrow_are_lines_between_the_ends_of_their_box() {
    let (s, _dir, result) = line_arrows("");
    let doc = s.document().unwrap();
    let (arrows, boxes) = (named(doc), plain_boxes(doc));
    assert_eq!((arrows.len(), boxes.len()), (2, 2));
    for ((arrow, plain), kind) in arrows.iter().zip(&boxes).zip(LINE_ARROWS) {
        assert_a_line_arrow(doc, arrow, plain, kind);
    }
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(2));
    assert_eq!(check_session(&s), Ok(()));
}

/// The geometry of the cell `id` of `xml`: x, y, width and height.
pub(crate) fn box_of(xml: &str, id: &str) -> [f64; 4] {
    let element = cell(xml, id);
    let geometry = &element[element.find("<mxGeometry").expect("a geometry")..];
    ["x", "y", "width", "height"].map(|name| attr(geometry, name).map_or(0.0, |v| v.parse().expect("a number")))
}

/// A way a line arrow can point: the keys of its box beside the shape's own, and where the tail and the tip then are from the box's centre, in inches, y up.
type Pointing = (&'static [(&'static str, &'static str)], (f64, f64), (f64, f64));

const POINTINGS: [Pointing; 11] = [
    (&[], (-1.0, 0.0), (1.0, 0.0)),
    (&[("flipH", "1")], (1.0, 0.0), (-1.0, 0.0)),
    (&[("rotation", "90")], (0.0, 1.0), (0.0, -1.0)),
    (&[("flipH", "1"), ("rotation", "90")], (0.0, -1.0), (0.0, 1.0)),
    (&[("flipH", "1"), ("verticalLabelPosition", "bottom"), ("verticalAlign", "top")], (1.0, 0.0), (-1.0, 0.0)),
    (&[("flipH", "1"), ("flipV", "1")], (1.0, 0.0), (-1.0, 0.0)),
    (&[("flipH", "1"), ("rotation", "180")], (-1.0, 0.0), (1.0, 0.0)),
    (&[("flipV", "1"), ("rotation", "90")], (0.0, 1.0), (0.0, -1.0)),
    (&[("horizontal", "0")], (-1.0, 0.0), (1.0, 0.0)),
    (&[("flipH", "1"), ("horizontal", "0")], (1.0, 0.0), (-1.0, 0.0)),
    (&[("flipV", "1"), ("horizontal", "0")], (-1.0, 0.0), (1.0, 0.0)),
];

/// Holds the label of every line arrow of `doc` to read as its box's does in the file: turned by the box's `rotation`, stood up by `horizontal=0`, and turned by no flip.
fn assert_labels_turned_as_their_boxes(doc: &Document, keys: &[(&str, &str)]) {
    let said = |key: &str| keys.iter().find(|(k, _)| *k == key).map(|(_, value)| *value);
    let rotation: f64 = said("rotation").map_or(0.0, |degrees| degrees.parse().expect("a number"));
    let stood: f64 = if said("horizontal") == Some("0") { 90.0 } else { 0.0 };
    for arrow in named(doc) {
        let held = |name: &str| arrow.sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap_or(0.0);
        // On a shape with one flip of the two, the label's own turn counts the other way round.
        let one_flip = (held("FlipX") != 0.0) != (held("FlipY") != 0.0);
        let own = if one_flip { -held("TxtAngle") } else { held("TxtAngle") };
        // The file turns clockwise and the sheet the other way.
        let out = held("Angle") + own - (stood - rotation).to_radians();
        close(out.cos(), 1.0, &format!("the label of shape {} {keys:?}: {out} radians out", arrow.id));
    }
}

/// Holds the cell `arrow` is saved as to be a box under the name of `kind`, with the values that chose its master and the case's `keys`, where the box `plain` is across the page and as
/// high as the arrow is thick.
fn assert_saved_as_a_box(xml: &str, arrow: &Shape, plain: &Shape, (name, _, _, written, thick): LineArrow, keys: &[(&str, &str)]) {
    let id = format!("s{}", arrow.id);
    let what = format!("{name} {keys:?}: {}", style_of(xml, &id));
    assert_eq!(key_of(xml, &id, "shape"), Some(format!("mxgraph.arrows2.{name}")), "{what}");
    let said = |from: &[(&str, &str)], key: &str| from.iter().find(|(k, _)| *k == key).map(|(_, v)| (*v).to_owned());
    for key in ["direction", "dy", "notch"] {
        assert_eq!(key_of(xml, &id, key), said(written, key), "{key} of {what}");
    }
    for key in ["flipH", "flipV", "rotation", "verticalLabelPosition", "horizontal"] {
        assert_eq!(key_of(xml, &id, key), said(keys, key), "{key} of {what}");
    }
    assert!(cell(xml, &id).contains("vertex=\"1\""), "a box, not a line: {what}");
    let [x, y, w, h] = box_of(xml, &id);
    let [px, py, pw, ph] = box_of(xml, &format!("s{}", plain.id));
    assert!((x - px).abs() < 0.01 && (w - pw).abs() < 0.01, "from {x} over {w}, the box was from {px} over {pw}: {what}");
    assert!((h - thick * 100.0).abs() < 0.1 && (y + h / 2.0 - (py + ph / 2.0)).abs() < 0.01, "{h} high at {y}: {what}");
}

/// Holds the line arrows of `back` to have the ends and the thickness of `before`.
fn assert_the_same_lines(before: &[Arc<Shape>], back: &Document, what: &str) {
    let again = named(back);
    assert_eq!(again.len(), before.len(), "{what}");
    for ((was, is), (name, _, master, ..)) in before.iter().zip(&again).zip(LINE_ARROWS) {
        assert!(is_instance_of(back, is, master), "{name} {what}: an instance of {master} again");
        for cell in ["BeginX", "BeginY", "EndX", "EndY", "Height"] {
            assert!((number(was, cell) - number(is, cell)).abs() < 1e-3, "{name} {what}: {cell}");
        }
    }
}

/// A line arrow saved as `.drawio` is a box again, under its name with the values that chose it, as long as the line and as thick as it is drawn, and opens as the same line. Where it
/// points comes back as the file had it: flipped, turned, or both, and a label under the box stays under it. A flip never turns the label upside down.
#[test]
fn dlib_r15_a_line_arrow_is_saved_as_a_box_and_reopens_between_the_same_ends() {
    for (keys, tail, tip) in POINTINGS {
        let more: String = keys.iter().map(|(k, v)| format!("{k}={v};")).collect();
        let (s, _dir, _) = line_arrows(&more);
        let doc = s.document().unwrap();
        let arrows = named(doc);
        let xml = saved(doc);
        for ((arrow, plain), kind) in arrows.iter().zip(&plain_boxes(doc)).zip(LINE_ARROWS) {
            assert_ends(arrow, centre(plain), tail, tip, &format!("{} {more}", kind.0));
            assert_saved_as_a_box(&xml, arrow, plain, kind, keys);
        }
        let back = reopen(&xml);
        assert_the_same_lines(&arrows, &back, &more);
        assert_labels_turned_as_their_boxes(doc, keys);
        assert_labels_turned_as_their_boxes(&back, keys);
        assert_eq!(check_session(&s), Ok(()));
    }
}

/// A connector fixed to the top of a line arrow's box is glued to a point at the top of the arrow, and a save puts it there again.
#[test]
fn a_connector_fixed_to_the_top_of_a_line_arrow_stays_there_through_a_save() {
    for (name, values, ..) in LINE_ARROWS {
        let cells = [
            lab("a", &format!("shape=mxgraph.arrows2.{name};{values}"), "", 100.0, 100.0, 200.0, 60.0),
            lab("b", "rounded=0;", "", 500.0, 300.0, 80.0, 40.0),
            link("e", "exitX=0.5;exitY=0;exitDx=0;exitDy=0;", "a", "b"),
        ]
        .concat();
        let (s, _dir, _) = opened("glued.drawio", &file_of(&cells));
        let doc = s.document().unwrap();
        let arrow = named(doc).remove(0);
        let own = local_points(&arrow);
        assert_eq!(own.len(), 1, "{name}: {own:?}");
        close(own[0].0, 1.0, name);
        close(own[0].1, number(&arrow, "Height"), name);
        let xml = saved(doc);
        let id = format!("s{}", arrow.id);
        assert_eq!(key_of(&xml, &id, "points").as_deref(), Some("[[0.5,0]]"), "{name}: {}", style_of(&xml, &id));
        let edge = format!("s{}", connector_of(doc));
        assert_eq!(key_of(&xml, &edge, "exitX").as_deref(), Some("0.5"), "{name}: {}", style_of(&xml, &edge));
        assert_eq!(key_of(&xml, &edge, "exitY").as_deref(), Some("0"), "{name}: {}", style_of(&xml, &edge));
        assert_eq!(check_session(&s), Ok(()));
    }
}

/// Holds the path of the connector `line` to run from its begin to its end, in its own frame.
fn assert_a_path_from_end_to_end(line: &Shape, what: &str) {
    let path = line.sheet.section(&SectionKey::new("Geometry", Some(0))).expect("a path");
    let mut rows = path.rows.iter().filter(|row| !row.del);
    let first = rows.next().expect("a first point");
    let last = rows.next_back().expect("a last point");
    let value = |row: &Row, name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap_or(f64::NAN);
    close(value(first, "X"), 0.0, what);
    close(value(first, "Y"), 0.0, what);
    close(value(last, "X"), number(line, "Width"), what);
    close(value(last, "Y"), number(line, "Height"), what);
}

/// A point on the bottom of a line arrow's box moves in with the bottom of the arrow, which is thinner than the box. A connector fixed there goes with it: its path is still drawn from one
/// end to the other, whichever of its ends is the one that moved.
#[test]
fn a_connector_on_a_line_arrow_is_drawn_from_end_to_end() {
    let ways = [("exitX=0.5;exitY=1;exitDx=0;exitDy=0;", "a", "b"), ("entryX=0.5;entryY=1;entryDx=0;entryDy=0;", "b", "a")];
    for (name, values, ..) in LINE_ARROWS {
        for (style, source, target) in ways {
            let cells = [
                lab("a", &format!("shape=mxgraph.arrows2.{name};{values}"), "", 100.0, 100.0, 200.0, 60.0),
                lab("b", "rounded=0;", "", 500.0, 300.0, 80.0, 40.0),
                link("e", style, source, target),
            ]
            .concat();
            let (s, _dir, _) = opened("under.drawio", &file_of(&cells));
            let doc = s.document().unwrap();
            let line = shapes(doc).into_iter().find(|shape| shape.id == connector_of(doc)).expect("the connector");
            assert_a_path_from_end_to_end(&line, &format!("{name} {style}"));
            assert_eq!(check_session(&s), Ok(()));
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the block arrows that stay boxes

/// Block arrows that no master draws: the name after `mxgraph.arrows2.`, the values the style gives, and the values a save writes beside the name.
const BOXED_ARROWS: [ArrowCase; 4] = [
    ("arrow", "dy=0;dx=10;notch=0;", "", &[("dy", "0"), ("notch", "0")]),
    ("arrow", "dy=0.6;notch=15;direction=south;", "", &[("direction", "south"), ("dy", "0.6"), ("notch", "15")]),
    ("stripedArrow", "direction=north;", "", &[("direction", "north")]),
    ("calloutArrow", "direction=west;dy=10;", "", &[("direction", "west"), ("dy", "10")]),
];

/// Holds every shape of `doc` to be one of [`BOXED_ARROWS`] as a box, saved with its values.
fn assert_boxed_arrows(doc: &Document, what: &str) {
    let all = named(doc);
    assert_eq!(all.len(), BOXED_ARROWS.len(), "{what}");
    let xml = saved(doc);
    for (shape, (name, values, _, written)) in all.iter().zip(BOXED_ARROWS) {
        assert!(shape.master.is_none() && has_section(shape, "Geometry"), "{what}, {name} {values}: a box");
        let id = format!("s{}", shape.id);
        assert_eq!(key_of(&xml, &id, "shape"), Some(format!("mxgraph.arrows2.{name}")), "{what}: {}", style_of(&xml, &id));
        for key in ["direction", "dy", "notch"] {
            let want = written.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
            assert_eq!(key_of(&xml, &id, key).as_deref(), want, "{what}, {name} {values} {key}: {}", style_of(&xml, &id));
        }
    }
}

/// M-KEEP, as the owner ruled on 2026-12-11: a block arrow that stays a box keeps its direction, shaft and notch, so that a save gives draw.io the same arrow again, through `.drawio`
/// and through `.vsdx`.
#[test]
fn a_block_arrow_that_stays_a_box_keeps_the_values_that_drew_it_through_a_save() {
    let styles: Vec<String> = BOXED_ARROWS.iter().map(|(name, values, ..)| format!("shape=mxgraph.arrows2.{name};{values}")).collect();
    let (mut s, dir, _) = opened("boxed.drawio", &file_of(&grid(&styles)));
    let doc = s.document().unwrap();
    assert_boxed_arrows(doc, "opened");
    assert_boxed_arrows(&reopen(&saved(doc)), "saved as .drawio and opened");
    let vsdx = dir.path("boxed.vsdx");
    run(&mut s, "file.save_as", json!({"path": vsdx, "force": true}));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": vsdx}));
    assert_boxed_arrows(again.document().unwrap(), "saved as .vsdx and opened");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------: draw.io's BPMN and C4 libraries

/// A cell: its style after `shape=mxgraph.`, the master it opens as, and the values a save writes beside the name (those that chose the master).
type NotationCase = (&'static str, &'static str, &'static [(&'static str, &'static str)]);

/// A cell of every row, and of every value of the rows that have several.
const NOTATION_ROWS: [NotationCase; 25] = [
    ("bpmn.event;outline=standard;symbol=general;", "bpmn.start-event", &[("outline", "standard")]),
    ("bpmn.event;outline=eventInt;", "bpmn.intermediate-event", &[("outline", "eventInt")]),
    ("bpmn.event;outline=eventNonint;", "bpmn.intermediate-event", &[("outline", "eventNonint")]),
    ("bpmn.event;outline=catching;symbol=timer;", "bpmn.intermediate-event", &[("outline", "catching")]),
    ("bpmn.event;outline=boundInt;", "bpmn.intermediate-event", &[("outline", "boundInt")]),
    ("bpmn.event;outline=boundNonint;", "bpmn.intermediate-event", &[("outline", "boundNonint")]),
    ("bpmn.event;outline=throwing;symbol=message;", "bpmn.intermediate-event", &[("outline", "throwing")]),
    ("bpmn.event;outline=end;symbol=terminate2;", "bpmn.end-event", &[("outline", "end")]),
    ("bpmn.shape;outline=standard;", "bpmn.start-event", &[("outline", "standard")]),
    ("bpmn.shape;outline=boundNonint;symbol=signal;", "bpmn.intermediate-event", &[("outline", "boundNonint")]),
    ("bpmn.shape;outline=end;", "bpmn.end-event", &[("outline", "end")]),
    ("bpmn.shape;outline=none;symbol=parallelGw;", "bpmn.gateway", &[("outline", "none"), ("symbol", "parallelGw")]),
    ("bpmn.shape;outline=none;symbol=exclusiveGw;", "bpmn.gateway", &[("outline", "none"), ("symbol", "exclusiveGw")]),
    ("bpmn.gateway2;outline=none;symbol=none;gwType=exclusive;", "bpmn.gateway", &[]),
    ("bpmn.task;", "bpmn.task", &[]),
    ("bpmn.task2;taskMarker=user;", "bpmn.task", &[]),
    ("bpmn.task;bpmnShapeType=subprocess;", "bpmn.sub-process", &[("bpmnShapeType", "subprocess")]),
    ("bpmn.task2;bpmnShapeType=subprocess;", "bpmn.sub-process", &[("bpmnShapeType", "subprocess")]),
    ("bpmn.data;", "bpmn.data-object", &[]),
    ("bpmn.data2;", "bpmn.data-object", &[]),
    ("c4.person;", "c4.person", &[]),
    ("c4.person2;", "c4.person", &[]),
    ("c4.webBrowserContainer;", "c4.container", &[]),
    ("c4.webBrowserContainer2;", "c4.container", &[]),
    ("c4.mobileDeviceContainer;", "c4.container", &[]),
];

/// BPMN and C4 cells that no row's condition meets, or whose name has no row: the style after `shape=mxgraph.`, and the values of it a save writes back beside the name.
type BoxCase = (&'static str, &'static [(&'static str, &'static str)]);

const NOTATION_BOXES: [BoxCase; 14] = [
    ("bpmn.task;bpmnShapeType=transaction;", &[("bpmnShapeType", "transaction")]),
    ("bpmn.task2;bpmnShapeType=transaction;taskMarker=user;", &[("bpmnShapeType", "transaction"), ("taskMarker", "user")]),
    ("bpmn.shape;outline=none;symbol=message;", &[("outline", "none"), ("symbol", "message")]),
    ("bpmn.shape;symbol=parallelGw;", &[("symbol", "parallelGw")]),
    ("bpmn.event;symbol=timer;", &[("symbol", "timer")]),
    ("bpmn.event;outline=none;", &[("outline", "none")]),
    ("bpmn.event;outline=end;direction=north;", &[("direction", "north"), ("outline", "end")]),
    ("bpmn.gateway2;direction=south;gwType=parallel;", &[("direction", "south"), ("gwType", "parallel")]),
    ("bpmn.data;direction=west;", &[("direction", "west")]),
    ("bpmn.conversation2;", &[]),
    ("bpmn.timer_start;", &[]),
    ("c4.person2;direction=north;", &[("direction", "north")]),
    ("c4.webBrowserContainer;direction=south;", &[("direction", "south")]),
    ("c4.webBrowserContainer3;", &[]),
];

/// The style keys that choose a master of these two libraries or draw one of their figures.
const NOTATION_KEYS: [&str; 6] = ["direction", "outline", "symbol", "bpmnShapeType", "taskMarker", "gwType"];

/// The fill and the line the cells of [`painted`] have.
const NOTATION_PAINT: (&str, &str) = ("#dae8fc", "#6c8ebf");

/// A cell for each of `styles` (the text after `shape=mxgraph.`) with [`NOTATION_PAINT`] and the label "Box i", six to a row, 100 px by 80 px.
fn painted(styles: &[&str]) -> String {
    styles
        .iter()
        .enumerate()
        .map(|(i, style)| {
            let at = i32::try_from(i).unwrap();
            let style = format!("shape=mxgraph.{style}fillColor={};strokeColor={};", NOTATION_PAINT.0, NOTATION_PAINT.1);
            lab(&format!("c{i}"), &style, &format!("Box {i}"), f64::from(at % 6) * 150.0, f64::from(at / 6) * 150.0, 100.0, 80.0)
        })
        .collect()
}

/// The draw.io name of a style given as the text after `shape=mxgraph.`.
fn notation_name(style: &str) -> String {
    format!("mxgraph.{}", style.split(';').next().unwrap())
}

/// Holds the cell `shape` of the saved `xml` to its name and to exactly `written` of [`NOTATION_KEYS`].
fn assert_written(xml: &str, shape: &Shape, style: &str, written: &[(&str, &str)], what: &str) {
    let id = format!("s{}", shape.id);
    assert_eq!(key_of(xml, &id, "shape"), Some(notation_name(style)), "{what}, {style}: {}", style_of(xml, &id));
    for key in NOTATION_KEYS {
        let want = written.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
        assert_eq!(key_of(xml, &id, key).as_deref(), want, "{what}, {style} {key}: {}", style_of(xml, &id));
    }
}

/// Holds the shapes of `doc` to be [`NOTATION_ROWS`] in order: each an instance of its master with the file's fill, line and label, none of the reader's marks left.
fn assert_notation_instances(doc: &Document, what: &str) {
    let all = named(doc);
    assert_eq!(all.len(), NOTATION_ROWS.len(), "{what}");
    for (i, (shape, (style, master, _))) in all.iter().zip(NOTATION_ROWS).enumerate() {
        assert!(is_instance_of(doc, shape, master) && !has_own_outline(shape), "{what}, {style}: an instance of {master}");
        assert_eq!(text(shape), format!("Box {i}"), "{what}, {style}");
        assert_eq!(reads(doc, shape.id, "FillForegnd"), NOTATION_PAINT.0, "{what}, {style}");
        assert_eq!(reads(doc, shape.id, "LineColor"), NOTATION_PAINT.1, "{what}, {style}");
        for mark in MARKS {
            assert_eq!(user(shape, mark), None, "{what}, {style}: {mark} is gone");
        }
    }
}

/// A cell of every row opens as the master the row names, in the cell's box, with the file's fill, line and text, counted as drawn.
#[test]
fn dlib_r23_r24_every_bpmn_and_c4_row_opens_as_its_master_with_the_files_fill_line_and_text() {
    let styles: Vec<&str> = NOTATION_ROWS.iter().map(|(style, ..)| *style).collect();
    let (s, _dir, result) = opened("notations.drawio", &file_of(&painted(&styles)));
    let doc = s.document().unwrap();
    assert_notation_instances(doc, "opened");
    for shape in named(doc) {
        close(number(&shape, "Width"), 1.0, "the cell's width");
        close(number(&shape, "Height"), 0.8, "the cell's height");
    }
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(u64::try_from(NOTATION_ROWS.len()).unwrap()));
    assert_eq!(counted(&result, "drawio_shape_approximated"), None);
    assert_eq!(check_session(&s), Ok(()));
}

/// With the owner's ruling: a mapped shape is saved by its name with the values that chose its master, and only those (the file's own where a row has several), as
/// one cell, and opens as the same master with the same fill, line and text, through `.drawio` and through `.vsdx`.
#[test]
fn every_bpmn_and_c4_row_is_saved_with_the_values_that_chose_it_and_reopens_as_the_same_master() {
    let styles: Vec<&str> = NOTATION_ROWS.iter().map(|(style, ..)| *style).collect();
    let (mut s, dir, _) = opened("notations.drawio", &file_of(&painted(&styles)));
    let doc = s.document().unwrap();
    let xml = saved(doc);
    for (shape, (style, _, written)) in named(doc).iter().zip(NOTATION_ROWS) {
        assert_written(&xml, shape, style, written, "saved");
        assert!(!has_cells_inside(&xml, &format!("s{}", shape.id)), "{style}: no cell for a part: {xml}");
    }
    assert_notation_instances(&reopen(&xml), "saved as .drawio and opened");
    let vsdx = dir.path("notations.vsdx");
    run(&mut s, "file.save_as", json!({"path": vsdx, "force": true}));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": vsdx}));
    let doc = again.document().unwrap();
    assert_notation_instances(doc, "saved as .vsdx and opened");
    let from_vsdx = saved(doc);
    for (shape, (style, _, written)) in named(doc).iter().zip(NOTATION_ROWS) {
        assert_written(&from_vsdx, shape, style, written, "saved from the .vsdx");
    }
}

/// Holds the shapes of `doc` to be [`NOTATION_BOXES`] in order, each a box with the file's fill and label, and saved with its name and values.
fn assert_notation_boxes(doc: &Document, what: &str) {
    let all = named(doc);
    assert_eq!(all.len(), NOTATION_BOXES.len(), "{what}");
    let xml = saved(doc);
    for (i, (shape, (style, written))) in all.iter().zip(NOTATION_BOXES).enumerate() {
        assert!(shape.master.is_none() && has_section(shape, "Geometry"), "{what}, {style}: a box");
        assert_eq!(text(shape), format!("Box {i}"), "{what}, {style}");
        assert_eq!(reads(doc, shape.id, "FillForegnd"), NOTATION_PAINT.0, "{what}, {style}");
        assert_written(&xml, shape, style, written, what);
    }
}

/// And the owner's ruling (b): a cell no row's condition meets stays a box that keeps the values that drew it, and a save writes them back, so that it
/// reopens as the same box, through `.drawio` and through `.vsdx`.
#[test]
fn a_bpmn_or_c4_cell_whose_condition_is_not_met_stays_a_box_and_keeps_its_values_through_a_save() {
    let styles: Vec<&str> = NOTATION_BOXES.iter().map(|(style, _)| *style).collect();
    let (mut s, dir, result) = opened("boxes.drawio", &file_of(&painted(&styles)));
    let doc = s.document().unwrap();
    assert_notation_boxes(doc, "opened");
    assert_eq!(counted(&result, "drawio_shape_approximated"), Some(u64::try_from(NOTATION_BOXES.len()).unwrap()));
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), None);
    assert_notation_boxes(&reopen(&saved(doc)), "saved as .drawio and opened");
    let vsdx = dir.path("boxes.vsdx");
    run(&mut s, "file.save_as", json!({"path": vsdx, "force": true}));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": vsdx}));
    assert_notation_boxes(again.document().unwrap(), "saved as .vsdx and opened");
}

#[test]
fn dlib_v12_the_bpmn_events_and_the_gateway_open_as_their_masters_and_are_saved_by_their_names() {
    let cases = [
        ("shape=mxgraph.bpmn.event;outline=end;symbol=terminate2;", "bpmn.end-event", "mxgraph.bpmn.event"),
        ("shape=mxgraph.bpmn.event;outline=catching;symbol=timer;", "bpmn.intermediate-event", "mxgraph.bpmn.event"),
        ("shape=mxgraph.bpmn.gateway2;outline=none;symbol=none;gwType=exclusive;", "bpmn.gateway", "mxgraph.bpmn.gateway2"),
    ];
    let styles: Vec<String> = cases.iter().map(|(style, ..)| (*style).to_owned()).collect();
    let (s, _dir, _) = opened("v12.drawio", &file_of(&grid(&styles)));
    let doc = s.document().unwrap();
    let all = named(doc);
    assert_eq!(all.len(), cases.len());
    let xml = saved(doc);
    for (shape, (style, master, name)) in all.iter().zip(cases) {
        assert!(is_instance_of(doc, shape, master), "{style}: an instance of {master}");
        let id = format!("s{}", shape.id);
        assert_eq!(key_of(&xml, &id, "shape").as_deref(), Some(name), "{}", style_of(&xml, &id));
    }
    let back = reopen(&xml);
    for (shape, (style, master, _)) in named(&back).iter().zip(cases) {
        assert!(is_instance_of(&back, shape, master), "{style}: an instance of {master} again");
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// The vectors the task adds: the older gateway form, and a C4 person with its label.
#[test]
fn the_older_gateway_form_and_a_c4_person_with_a_label_open_as_their_masters() {
    let cells = [
        lab("g", "shape=mxgraph.bpmn.shape;outline=none;symbol=parallelGw;", "", 100.0, 100.0, 50.0, 50.0),
        lab("p", "shape=mxgraph.c4.person2;", "Customer", 300.0, 100.0, 140.0, 150.0),
    ]
    .concat();
    let (s, _dir, _) = opened("two.drawio", &file_of(&cells));
    let doc = s.document().unwrap();
    let all = named(doc);
    assert!(is_instance_of(doc, &all[0], "bpmn.gateway"), "the older form of a gateway");
    close(number(&all[0], "Width"), 0.5, "the cell's width");
    assert!(is_instance_of(doc, &all[1], "c4.person"));
    assert_eq!(text(&all[1]), "Customer");
    assert_eq!(check_session(&s), Ok(()));
}

/// A call activity opens as DiaCraft's Call Activity with its label, and is saved back by its name and type.
#[test]
fn a_call_activity_opens_as_the_call_activity_and_is_saved_with_its_type() {
    let styles = ["shape=mxgraph.bpmn.task;bpmnShapeType=call;", "shape=mxgraph.bpmn.task2;bpmnShapeType=call;"];
    let cells = [lab("a", styles[0], "Pay", 100.0, 100.0, 120.0, 80.0), lab("b", styles[1], "Ship", 300.0, 100.0, 120.0, 80.0)].concat();
    let (s, _dir, result) = opened("call.drawio", &file_of(&cells));
    let doc = s.document().unwrap();
    let all = named(doc);
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(2));
    assert_eq!(counted(&result, "drawio_shape_approximated"), None);
    let xml = saved(doc);
    for (shape, (name, label)) in all.iter().zip([("bpmn.task;", "Pay"), ("bpmn.task2;", "Ship")]) {
        assert!(is_instance_of(doc, shape, "bpmn.call-activity") && !has_own_outline(shape), "{name}");
        assert_eq!(text(shape), label);
        assert_written(&xml, shape, name, &[("bpmnShapeType", "call")], "saved");
        assert!(!has_cells_inside(&xml, &format!("s{}", shape.id)), "{xml}");
    }
    let back = reopen(&xml);
    for shape in named(&back) {
        assert!(is_instance_of(&back, &shape, "bpmn.call-activity"), "an instance again");
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// Item 2: a task that holds other cells is a group of them with the box as its frame, whatever its values say, and keeps them.
#[test]
fn a_bpmn_task_with_members_stays_a_group_and_keeps_its_values() {
    let task = lab("t", "shape=mxgraph.bpmn.task2;bpmnShapeType=subprocess;container=1;", "Handle", 100.0, 100.0, 300.0, 200.0);
    let member = "<mxCell id=\"m\" value=\"in\" style=\"rounded=0;\" vertex=\"1\" parent=\"t\"><mxGeometry x=\"20\" y=\"40\" width=\"80\" height=\"40\" as=\"geometry\"/></mxCell>";
    let (s, _dir, result) = opened("container.drawio", &file_of(&format!("{task}{member}")));
    let doc = s.document().unwrap();
    let all = named(doc);
    assert_eq!(all.len(), 1);
    assert!(all[0].master.is_none() && !all[0].children.is_empty(), "a group of the file's own");
    assert_eq!(counted(&result, "drawio_shape_approximated"), Some(1));
    assert_written(&saved(doc), &all[0], "bpmn.task2;", &[("bpmnShapeType", "subprocess")], "saved");
}

/// The parts of a BPMN master take the file's fill and line, and keep what their master draws them with: the ring of an end event stays the thick one.
#[test]
fn the_files_fill_and_line_reach_the_parts_of_a_bpmn_shape_and_its_end_ring_stays_thick() {
    let (s, _dir, _) = opened("ring.drawio", &file_of(&painted(&["bpmn.event;outline=end;", "bpmn.task;"])));
    let doc = s.document().unwrap();
    let all = named(doc);
    for shape in &all {
        let body = shape.children.get(0).expect("a part");
        assert_eq!(reads(doc, body.id, "FillForegnd"), NOTATION_PAINT.0, "shape {}", shape.id);
        assert_eq!(reads(doc, body.id, "LineColor"), NOTATION_PAINT.1, "shape {}", shape.id);
    }
    let weight = |id: u32| reads(doc, id, "LineWeight").parse::<f64>().unwrap();
    let ring = all[0].children.get(0).expect("the ring");
    close(weight(ring.id), 3.0 / 72.0, "the end ring is the thick one");
    close(weight(all[1].children.get(0).expect("the body").id), weight(all[1].id), "the task's body has the file's line");
}

/// What a shape shows as its text, its own or its master's: the characters, and `<field>` for a field.
fn shows(doc: &Document, id: u32) -> String {
    let page = doc.first_foreground_page().unwrap().id;
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    diacraft_engine::draw::shown_parts_with(&Resolver::new(doc), &at)
        .iter()
        .map(|part| match part {
            TextPart::Chars(c) => c.to_string(),
            TextPart::Fld { .. } => "<field>".to_owned(),
            _ => String::new(),
        })
        .collect()
}

/// The shape's text is the cell's label, empty when the file's is. A C4 master shows its data as its text, and the Text Annotation the word "Text": a cell with no label shows
/// neither, saved and opened again too.
#[test]
fn a_cell_with_no_label_shows_none_of_its_masters_text() {
    let styles = ["shape=mxgraph.c4.person2;", "shape=mxgraph.c4.webBrowserContainer;", "shape=mxgraph.flowchart.annotation_1;"];
    let styles: Vec<String> = styles.iter().map(|style| (*style).to_owned()).collect();
    let (s, _dir, _) = opened("blank.drawio", &file_of(&grid(&styles)));
    let doc = s.document().unwrap();
    for shape in named(doc) {
        assert_eq!(shows(doc, shape.id), "", "shape {}", shape.id);
    }
    let back = reopen(&saved(doc));
    assert_eq!(named(&back).len(), styles.len());
    for shape in named(&back) {
        assert!(shape.master.is_some(), "an instance again");
        assert_eq!(shows(&back, shape.id), "", "shape {}", shape.id);
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// A BPMN shape's name is its own text: typing on the shape writes it there (a drop's name is on a part), so that a save keeps the library shape with that label.
#[test]
fn a_name_typed_on_a_bpmn_shape_stays_with_the_shape_and_the_library_name_is_kept() {
    let styles: Vec<String> = ["shape=mxgraph.bpmn.event;outline=end;", "shape=mxgraph.bpmn.task2;", "shape=mxgraph.bpmn.gateway2;"]
        .iter()
        .map(|style| (*style).to_owned())
        .collect();
    let (mut s, _dir, _) = opened("typed.drawio", &file_of(&grid(&styles)));
    let ids: Vec<u32> = named(s.document().unwrap()).iter().map(|shape| shape.id).collect();
    for id in &ids {
        assert_eq!(reads(s.document().unwrap(), *id, "IsTextEditTarget"), "1", "typing on shape {id} writes the shape");
    }
    run(&mut s, "shape.set_text", json!({ "id": ids[0], "text": "Done" }));
    let doc = s.document().unwrap();
    let xml = saved(doc);
    let first = format!("s{}", ids[0]);
    assert_eq!(key_of(&xml, &first, "shape").as_deref(), Some("mxgraph.bpmn.event"), "{}", style_of(&xml, &first));
    assert_eq!(key_of(&xml, &first, "outline").as_deref(), Some("end"));
    assert!(!has_cells_inside(&xml, &first), "{xml}");
    let back = reopen(&xml);
    let again = named(&back);
    assert!(is_instance_of(&back, &again[0], "bpmn.end-event"));
    assert_eq!(text(&again[0]), "Done");
}

/// The four margins a save writes for a shape, as the file says them.
fn margins_written(xml: &str, shape: &Shape) -> Vec<Option<String>> {
    let id = format!("s{}", shape.id);
    ["spacingLeft", "spacingRight", "spacingTop", "spacingBottom"].iter().map(|key| key_of(xml, &id, key)).collect()
}

/// A label in its box is where the master's text block puts it, margins and all: a master whose block is not its box (a BPMN event's under it, a C4 person's body, a cylinder's lower part)
/// is no place for the file's spacing to move the block again, so that a label does not slip down its shape with every save and reopen, and a cell's own spacing does not change where it is.
#[test]
fn a_label_stays_where_the_masters_text_block_puts_it_through_saves_and_whatever_spacing_the_cell_has() {
    let shapes = [
        ("shape=mxgraph.bpmn.event;outline=catching;verticalAlign=top;", "A label wider than its event", 50.0, 50.0),
        ("shape=mxgraph.c4.person2;", "Customer", 140.0, 150.0),
        ("shape=mxgraph.flowchart.database;", "Stored data", 100.0, 120.0),
    ];
    let file = |extra: &str| -> Vec<u8> {
        let cells: String = shapes
            .iter()
            .enumerate()
            .map(|(n, (style, label, w, h))| lab(&format!("c{n}"), &format!("{style}{extra}"), label, 40.0 + 200.0 * n as f64, 40.0, *w, *h))
            .collect();
        file_of(&cells)
    };
    let (s, _dir, _) = opened("slip.drawio", &file(""));
    let first_doc = s.document().unwrap();
    let first = saved(first_doc);
    assert_eq!(named(first_doc).len(), shapes.len());
    // The same cells with spacing of their own are written as the cells with none are.
    let (spaced, _dir_spaced, _) = opened("spaced.drawio", &file("spacingTop=40;spacingBottom=3;spacingLeft=9;spacingRight=11;"));
    let spaced_doc = spaced.document().unwrap();
    let spaced_xml = saved(spaced_doc);
    for (a, b) in named(first_doc).iter().zip(named(spaced_doc).iter()) {
        assert_eq!(
            margins_written(&first, a),
            margins_written(&spaced_xml, b),
            "the file's spacing does not move the block of shape {}: {}",
            a.id,
            style_of(&spaced_xml, &format!("s{}", b.id))
        );
    }
    // And a save gives what the last save did, however often it is opened again.
    let mut doc = reopen(&first);
    for round in 1..=3 {
        let again = saved(&doc);
        for (a, b) in named(first_doc).iter().zip(named(&doc).iter()) {
            assert_eq!(
                margins_written(&first, a),
                margins_written(&again, b),
                "round {round}: shape {} slips: {}",
                b.id,
                style_of(&again, &format!("s{}", b.id))
            );
        }
        doc = reopen(&again);
    }
    assert_eq!(check_session(&s), Ok(()));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------: the two round-trip faults of the annotations

/// draw.io's own styles of the two annotations (the palette's): the second has its label on the right and says nothing of wrapping.
const PALETTE_1: &str = "strokeWidth=2;html=1;shape=mxgraph.flowchart.annotation_1;align=left;pointerEvents=1;";
const PALETTE_2: &str = "strokeWidth=2;html=1;shape=mxgraph.flowchart.annotation_2;align=left;labelPosition=right;pointerEvents=1;";

/// A file with both annotations, 50 by 100 px, with labels wider than the box.
fn both_annotations() -> String {
    let cells = [lab("a", PALETTE_1, "First note", 80.0, 80.0, 50.0, 100.0), lab("b", PALETTE_2, "Second note", 300.0, 80.0, 50.0, 100.0)].concat();
    String::from_utf8(file_of(&cells)).unwrap()
}

/// The cells that put a text block and its margins where they are.
const BLOCK_CELLS: [&str; 10] =
    ["TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY", "TxtWidth", "TxtHeight", "LeftMargin", "RightMargin", "TopMargin", "BottomMargin"];

/// What each of [`BLOCK_CELLS`] reads on the shapes of `doc` that keep a draw.io name, and the formula of the width.
fn blocks_of(doc: &Document) -> Vec<(Vec<String>, Option<String>)> {
    named(doc).iter().map(|s| (BLOCK_CELLS.iter().map(|cell| reads(doc, s.id, cell)).collect(), formula(s, "TxtWidth"))).collect()
}

/// The saved cell `s<id>` of the `index`th shape that keeps a draw.io name.
fn cell_id(doc: &Document, index: usize) -> String {
    format!("s{}", named(doc)[index].id)
}

/// The label of annotation_2 stays to the right of its bracket on one line through the saves and reopens of a file, as the file first opened it, and annotation_1 does not change: the
/// writer says `labelPosition=right` for a label that stands beside the box and is as wide as its text, with no wrap, and the margins it holds, and no margins that move the block.
#[test]
fn annotation_2_keeps_its_label_to_the_right_on_one_line_through_saves_and_reopens() {
    let mut doc = reopen(&both_annotations());
    let first = blocks_of(&doc);
    assert_eq!(first.len(), 2);
    assert!(first[1].1.as_deref().is_some_and(|f| f.contains("TEXTWIDTH")), "the label of annotation_2 is as wide as its text: {:?}", first[1]);
    let mut kept_style_1 = None;
    for round in 1..=3 {
        let (xml, saved) = crate::drawio_save_shapes::save(&doc);
        let (one, two) = (cell_id(&doc, 0), cell_id(&doc, 1));
        let style = style_of(&xml, &two);
        assert_eq!(key_of(&xml, &two, "shape").as_deref(), Some("mxgraph.flowchart.annotation_2"), "round {round}: {style}");
        assert_eq!(key_of(&xml, &two, "labelPosition").as_deref(), Some("right"), "round {round}: {style}");
        assert_eq!(key_of(&xml, &two, "align").as_deref(), Some("left"), "round {round}: {style}");
        assert_eq!(key_of(&xml, &two, "verticalAlign").as_deref(), Some("middle"), "round {round}: {style}");
        assert_eq!(key_of(&xml, &two, "whiteSpace").as_deref(), Some("nowrap"), "a label as wide as its text does not wrap: round {round}: {style}");
        for side in ["spacingLeft", "spacingRight", "spacingTop", "spacingBottom"] {
            assert_eq!(key_of(&xml, &two, side).as_deref(), Some("2"), "the margins only, none that moves the block: round {round}: {style}");
        }
        assert!(saved.written.notes.iter().all(|n| n.class != "drawio_write_text_moved"), "round {round}: {:?}", saved.written.notes);
        // The first annotation is written as it was the first time, whatever the round.
        let style_1 = style_of(&xml, &one);
        assert_eq!(key_of(&xml, &one, "labelPosition"), None, "round {round}: {style_1}");
        assert_eq!(key_of(&xml, &one, "whiteSpace").as_deref(), Some("wrap"), "round {round}: {style_1}");
        assert_eq!(*kept_style_1.get_or_insert_with(|| style_1.clone()), style_1, "annotation_1 is written as it was the first time");
        doc = reopen(&xml);
        assert_eq!(blocks_of(&doc), first, "round {round}: the text blocks are where the first open put them");
    }
}

/// The same for a label below its box that is wider than the box and does not wrap (an icon's name under it), as draw.io's palettes make them: it was written as margins that moved its block, and
/// came back inside the box over the shape. It is written as the label position, and stays under the shape through the saves.
#[test]
fn a_label_below_its_box_that_is_wider_than_the_box_stays_below_it_through_saves_and_reopens() {
    let style = "shape=mxgraph.flowchart.process;verticalLabelPosition=bottom;verticalAlign=top;html=1;";
    let file = String::from_utf8(file_of(&lab("p", style, "A label wider than its box", 100.0, 100.0, 50.0, 50.0))).unwrap();
    let mut doc = reopen(&file);
    let first = blocks_of(&doc);
    assert_eq!(first.len(), 1);
    for round in 1..=3 {
        let (xml, _) = crate::drawio_save_shapes::save(&doc);
        let id = cell_id(&doc, 0);
        let style = style_of(&xml, &id);
        assert_eq!(key_of(&xml, &id, "verticalLabelPosition").as_deref(), Some("bottom"), "round {round}: {style}");
        assert_eq!(key_of(&xml, &id, "verticalAlign").as_deref(), Some("top"), "round {round}: {style}");
        assert_eq!(key_of(&xml, &id, "whiteSpace").as_deref(), Some("nowrap"), "round {round}: {style}");
        doc = reopen(&xml);
        assert_eq!(blocks_of(&doc), first, "round {round}: the label is under the box as the first open put it");
    }
}

/// The margins a file gives a label outside its box are the margins it has, not the master's: each side is the file's `spacing` and its own, and a save says them the same.
#[test]
fn the_margins_a_file_gives_a_label_on_the_right_are_the_margins_it_has_and_are_saved_as_they_were() {
    let style = format!("{PALETTE_2}spacingLeft=10;spacingRight=6;spacingTop=3;spacingBottom=4;");
    let file = String::from_utf8(file_of(&lab("b", &style, "Second note", 300.0, 80.0, 50.0, 100.0))).unwrap();
    let doc = reopen(&file);
    let shape = &named(&doc)[0];
    for (cell, want) in [("LeftMargin", 0.12), ("RightMargin", 0.08), ("TopMargin", 0.05), ("BottomMargin", 0.06)] {
        close(number(shape, cell), want, cell);
    }
    let (xml, _) = crate::drawio_save_shapes::save(&doc);
    let id = cell_id(&doc, 0);
    for (key, want) in [("spacingLeft", "12"), ("spacingRight", "8"), ("spacingTop", "5"), ("spacingBottom", "6")] {
        assert_eq!(key_of(&xml, &id, key).as_deref(), Some(want), "{key}: {}", style_of(&xml, &id));
    }
    assert_eq!(key_of(&xml, &id, "labelPosition").as_deref(), Some("right"));
    let again = reopen(&xml);
    for (cell, want) in [("LeftMargin", 0.12), ("RightMargin", 0.08), ("TopMargin", 0.05), ("BottomMargin", 0.06)] {
        close(number(&named(&again)[0], cell), want, cell);
    }
}

/// The names of the attributes of the first element of `element`, in order.
fn attribute_names(element: &str) -> Vec<String> {
    let head = element.strip_prefix('<').and_then(|rest| rest.split_once('>')).map_or("", |(head, _)| head);
    let mut names = Vec::new();
    let mut quoted = false;
    let mut word = String::new();
    for ch in head.chars() {
        match (quoted, ch) {
            (_, '"') => quoted = !quoted,
            (false, '=') => {
                names.push(std::mem::take(&mut word));
            }
            (false, c) if c.is_whitespace() => word.clear(),
            (false, c) => word.push(c),
            (true, _) => {}
        }
    }
    names.retain(|name| !name.is_empty());
    names
}

fn sorted(mut names: Vec<String>) -> Vec<String> {
    names.sort();
    names
}

#[test]
fn the_helper_reads_the_attribute_names_of_a_wrapper() {
    assert_eq!(
        attribute_names(r#"<UserObject label="a b=c" Owner="x" id="s1"><mxCell id="s1"/></UserObject>"#),
        ["label", "Owner", "id"].map(String::from).to_vec()
    );
    assert_eq!(attribute_names(r#"<mxCell id="s1" style="a;" vertex="1"/>"#), ["id", "style", "vertex"].map(String::from).to_vec());
}

/// A draw.io file opened and saved gains no data: the sixteen Shape Data fields of the Text Annotation master are no part of the file's shapes, so the cells of the two annotations carry no
/// attribute the source did not have, and the save does not say it kept data as text.
#[test]
fn a_draw_io_file_with_both_annotations_gains_no_data_when_it_is_opened_and_saved() {
    let doc = reopen(&both_annotations());
    // The master does hold its fields: they are read through the instance.
    let page = doc.first_foreground_page().unwrap().id;
    let at = doc.find_shape(Owner::Page(page), named(&doc)[0].id).unwrap();
    let inherited = Resolver::new(&doc).effective_rows(&SheetRef::Shape(at), &SectionKey::new("Property", None)).map_or(0, |rows| rows.len());
    assert!(inherited >= 10, "the master gives the instance {inherited} rows of Shape Data");
    let (xml, saved) = crate::drawio_save_shapes::save(&doc);
    for index in 0..2 {
        let id = cell_id(&doc, index);
        let element = cell(&xml, &id);
        assert!(!element.starts_with("<UserObject"), "no wrapper, so no data: {element}");
        // No attribute the source did not have: none of the sixteen fields of the master.
        let fields = [
            "Id",
            "Categories",
            "Documentation",
            "ArtifactType",
            "Name",
            "State",
            "Properties",
            "Name_2",
            "Type",
            "Value",
            "ExpressionBody",
            "ExpressionLanguage",
            "Correlation",
            "Text",
            "CategoryRef",
            "ElementType",
        ];
        let names = attribute_names(element);
        assert!(names.iter().all(|name| !fields.contains(&name.as_str())), "{names:?}: {element}");
        assert!(!element.contains("ArtifactType") && !element.contains("Documentation") && !element.contains("CategoryRef"), "{element}");
    }
    assert!(saved.written.notes.iter().all(|n| n.class != "drawio_write_data_as_text"), "{:?}", saved.written.notes);
}

/// A row the file brought, and a row the person filled in, stay written on a library shape; the master's rows beside them do not.
#[test]
fn the_rows_a_file_brought_and_the_person_filled_in_stay_written_and_the_masters_do_not() {
    let source = format!(
        r#"<UserObject label="Check the totals" Owner="Ana" Cost="12" id="a"><mxCell style="{PALETTE_1}" vertex="1" parent="1"><mxGeometry x="80" y="80" width="50" height="100" as="geometry"/></mxCell></UserObject>"#
    );
    let file = String::from_utf8(file_of(&source)).unwrap();
    let doc = reopen(&file);
    let id = cell_id(&doc, 0);
    let (xml, _) = crate::drawio_save_shapes::save(&doc);
    let element = cell(&xml, &id);
    assert_eq!(attr(element, "Owner").as_deref(), Some("Ana"), "{element}");
    assert_eq!(attr(element, "Cost").as_deref(), Some("12"), "{element}");
    assert_eq!(
        sorted(attribute_names(element)),
        sorted(["label", "Owner", "Cost", "id"].map(String::from).to_vec()),
        "only the file's rows: {element}"
    );
    // A person fills in one of the master's fields: that row is the shape's own now, and is written beside the file's.
    let (mut s, _dir, _) = opened("rows.drawio", file.as_bytes());
    let shape = named(s.document().unwrap())[0].id;
    run(&mut s, "shapedata.set", json!({"id": shape, "row": "BpmnDocumentation", "value": "Reviewed"}));
    let (xml, _) = crate::drawio_save_shapes::save(s.document().unwrap());
    let element = cell(&xml, &format!("s{shape}"));
    assert_eq!(attr(element, "Documentation").as_deref(), Some("Reviewed"), "{element}");
    assert_eq!(sorted(attribute_names(element)), sorted(["label", "Owner", "Cost", "Documentation", "id"].map(String::from).to_vec()), "{element}");
}

/// The style that draws a row of the table in a sweep: the shape alone, the resource icon that names a service of the first palette on every second row, a group by its icon, and a
/// product icon for the rows that are `shape|icon`.
fn sweep_style(key: &str, at: usize) -> String {
    match key.split_once('|') {
        Some((shape, icon)) => format!("shape={shape};prIcon={icon};"),
        None if key.starts_with("mxgraph.aws4.group_") => format!("shape=mxgraph.aws4.group;grIcon={key};container=1;"),
        None if key.starts_with("mxgraph.aws4.") && at % 2 == 1 => format!("shape=mxgraph.aws4.resourceIcon;resIcon={key};"),
        None => format!("shape={key};"),
    }
}

/// Opens a page of a cell for each of `styles` and saves it: how many instances hold rows of Shape Data of their master's, and what the save wrote of data.
fn gains_no_data(styles: &[String], what: &str) -> usize {
    let cells: String = styles
        .iter()
        .enumerate()
        .map(|(i, style)| lab(&format!("c{i}"), style, "Label", (i % 10) as f64 * 100.0, (i / 10) as f64 * 100.0, 78.0, 78.0))
        .collect();
    let (s, _dir, _) = opened("sweep.drawio", &file_of(&cells));
    let doc = s.document().unwrap();
    let page = doc.first_foreground_page().unwrap().id;
    let with_rows = named(doc)
        .iter()
        .filter(|shape| {
            let at = doc.find_shape(Owner::Page(page), shape.id).unwrap();
            Resolver::new(doc).effective_rows(&SheetRef::Shape(at), &SectionKey::new("Property", None)).is_some_and(|rows| !rows.is_empty())
        })
        .count();
    let (xml, saved) = crate::drawio_save_shapes::save(doc);
    assert!(
        !xml.contains("<UserObject"),
        "{what}: a cell gained data: {}",
        xml[xml.find("<UserObject").unwrap_or(0)..].chars().take(400).collect::<String>()
    );
    assert!(saved.written.notes.iter().all(|n| n.class != "drawio_write_data_as_text"), "{what}: {:?}", saved.written.notes);
    with_rows
}

/// Every library of the key table that maps to masters, in lots (a drawing's masters stay within the open's room): none of the shapes a file brings gains data from its master. The
/// notations (BPMN and C4) and the block arrows are given the values that choose their masters. The count of instances that hold Shape Data of their master's is printed.
#[test]
fn no_library_shape_of_the_key_table_gains_data_from_its_master() {
    let mut with_rows = 0;
    let notations: Vec<String> = NOTATION_ROWS.iter().map(|(style, ..)| format!("shape=mxgraph.{style}")).collect();
    with_rows += gains_no_data(&notations, "BPMN and C4");
    let arrows: Vec<String> = BLOCK_ARROWS.iter().map(|(name, values, _, _)| format!("shape=mxgraph.arrows2.{name};{values}")).collect();
    with_rows += gains_no_data(&arrows, "block arrows");
    let rows: Vec<&diacraft_mxfile::library::Row> =
        diacraft_mxfile::library::rows().iter().filter(|r| r.kind == diacraft_mxfile::library::Kind::Master && r.when.is_none()).collect();
    assert!(rows.len() > 500, "{} rows", rows.len());
    for (lot, chunk) in rows.chunks(40).enumerate() {
        let styles: Vec<String> = chunk.iter().enumerate().map(|(i, row)| sweep_style(row.key, i)).collect();
        with_rows += gains_no_data(&styles, &format!("lot {lot}"));
    }
    assert!(with_rows >= 20, "the sweep meets masters with Shape Data: {with_rows}");
    println!("instances whose master holds Shape Data: {with_rows}");
}
