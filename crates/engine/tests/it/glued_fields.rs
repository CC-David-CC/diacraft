//! A field shows what the cell it reads is now, also when an edit changed that cell through the recalculation and not by writing it. A dimension or a measure
//! line glued to a shape shows its new length when the shape moves; so does a field of a connector, of a shape that reads another shape, and of a line glued to a group that is fitted to its
//! members again. Every test drives the public commands, and holds what a shape shows to what `text.update_fields` would give it.

use std::sync::Arc;

use diacraft_doc::{Cell, Owner, Row, Section, TextPart, Value};
use diacraft_engine::draw::drop_shape as put_shape;
use diacraft_engine::stencil::find_master;
use diacraft_engine::{EngineError, Session};
use serde_json::json;

use crate::edit::{doc, drop_shape, id_of, num};
use crate::stencil_open::Dir;
use crate::{blank_session, check_session, run};

/// What shape `id` of page 1 shows: the characters of its own text and what its fields show, in order.
fn shown(s: &Session, id: u32) -> String {
    let at = doc(s).find_shape(Owner::Page(1), id).unwrap();
    let text = doc(s).shape(&at).unwrap().text.as_ref().expect("the shape holds its own text");
    text.parts
        .iter()
        .filter_map(|part| match part {
            TextPart::Chars(c) => Some(c.as_ref()),
            TextPart::Fld { text, .. } => Some(text.as_ref()),
            _ => None,
        })
        .collect()
}

/// How many fields `text.update_fields` would change, on the drawing as it is (the command is taken back): 0 when every field shows what it reads.
fn stale(s: &mut Session) -> u64 {
    let updated = run(s, "text.update_fields", json!({}))["updated"].as_u64().unwrap();
    if updated > 0 {
        run(s, "edit.undo", json!({}));
    }
    updated
}

fn steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

/// A metric drawing.
fn metric() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    s
}

/// Two rectangles, 4 inches apart across and 3 down, and the line `master` glued to the first connection point of each: its `ID`, and the rectangles' before it.
fn measured(s: &mut Session, master: &str) -> (u32, u32, u32) {
    let a = drop_shape(s, "rectangle", 2.0, 6.0);
    let b = drop_shape(s, "rectangle", 6.0, 3.0);
    let line = drop_shape(s, master, 4.0, 5.0);
    run(s, "connector.reconnect", json!({"id": line, "end": "begin", "target": {"id": a, "point": 0}}));
    run(s, "connector.reconnect", json!({"id": line, "end": "end", "target": {"id": b, "point": 0}}));
    (a, b, line)
}

fn move_by(s: &mut Session, id: u32, dx: f64) {
    run(s, "shape.move", json!({"ids": [id], "dx": dx, "dy": 0.0}));
}

/// Gives shape `id` a field at the end of its text that shows `formula`.
fn field(s: &mut Session, id: u32, formula: &str) {
    run(s, "text.insert_field", json!({"id": id, "category": "custom", "formula": formula}));
}

fn near(text: &str, want: f64) {
    let got: f64 = text.trim().parse().unwrap_or_else(|_| panic!("{text:?} is no number"));
    assert!((got - want).abs() < 1.0e-3, "shows {got}, and {want} is right");
}

// ---- a dimension and a measure line -------------------------------------------------------------------------------------------------------------------

#[test]
fn a_dimension_shows_its_new_length_when_a_shape_it_is_glued_to_moves() {
    let mut s = metric();
    let (_, b, line) = measured(&mut s, "dimensioning-engineering.horizontal");
    assert_eq!(shown(&s, line), "101.60");
    let before = steps(&s);
    move_by(&mut s, b, 1.0);
    assert_eq!(shown(&s, line), "127.00", "the first move");
    assert_eq!(steps(&s), before + 1, "the move and the new number are one step");
    move_by(&mut s, b, 1.0);
    assert_eq!(shown(&s, line), "152.40", "the second move");
    assert_eq!(stale(&mut s), 0, "nothing is left to Update Fields");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shown(&s, line), "127.00", "undo shows the old length again");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shown(&s, line), "101.60");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(shown(&s, line), "127.00", "and redo the new one");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn every_kind_of_line_that_measures_itself_follows_the_shape_it_is_glued_to() {
    for master in [
        "dimensioning-engineering.vertical",
        "dimensioning-engineering.aligned-even",
        "dimensioning-architectural.horizontal-baseline",
        "drawing-tools.measure-tool",
        "drawing-tools.horizontal-measure",
        "drawing-tools.vertical-measure",
    ] {
        let mut s = metric();
        let (a, _, line) = measured(&mut s, master);
        let first = shown(&s, line);
        assert_eq!(stale(&mut s), 0, "{master}: as it was glued");
        run(&mut s, "shape.move", json!({"ids": [a], "dx": -1.0, "dy": 0.5}));
        assert_ne!(shown(&s, line), first, "{master}: the move made it longer");
        assert_eq!(stale(&mut s), 0, "{master}: after the move");
        run(&mut s, "shape.resize", json!({"id": a, "x": 1.0, "y": 7.0, "width": 2.0, "height": 1.0}));
        assert_eq!(stale(&mut s), 0, "{master}: after a resize");
        run(&mut s, "sheet.set_cell", json!({"page": 1, "id": a, "cell": "PinX", "formula": "0.5 in"}));
        assert_eq!(stale(&mut s), 0, "{master}: after a cell of the shape was typed");
        assert_eq!(check_session(&s), Ok(()), "{master}");
    }
}

#[test]
fn a_measure_line_shows_its_new_length_when_a_shape_it_is_glued_to_moves() {
    let mut s = metric();
    let (_, b, line) = measured(&mut s, "drawing-tools.measure-tool");
    let length = |dx: f64| format!("{:.2}", dx.hypot(3.0) * 25.4);
    assert!(shown(&s, line).starts_with(&length(4.0)), "{}", shown(&s, line));
    move_by(&mut s, b, 1.0);
    assert!(shown(&s, line).starts_with(&length(5.0)), "{}", shown(&s, line));
    move_by(&mut s, b, 1.0);
    assert!(shown(&s, line).starts_with(&length(6.0)), "{}", shown(&s, line));
    run(&mut s, "edit.undo", json!({}));
    assert!(shown(&s, line).starts_with(&length(5.0)), "{}", shown(&s, line));
}

#[test]
fn the_new_length_is_in_the_file_and_the_line_goes_on_following_after_it_is_opened() {
    let dir = Dir::new();
    for (master, lengths) in
        [("dimensioning-engineering.horizontal", ["127.00", "152.40"]), ("drawing-tools.horizontal-measure", ["127.00", "152.40"])]
    {
        for extension in ["diacraft", "vsdx"] {
            let mut s = metric();
            let (_, b, line) = measured(&mut s, master);
            move_by(&mut s, b, 1.0);
            let path = dir.path(&format!("{}.{extension}", master.replace('.', "-")));
            run(&mut s, "file.save_as", json!({"path": path}));
            let mut back = Session::isolated();
            run(&mut back, "file.open", json!({"path": path}));
            assert!(shown(&back, line).starts_with(lengths[0]), "{path}: shows {}", shown(&back, line));
            move_by(&mut back, b, 1.0);
            assert!(shown(&back, line).starts_with(lengths[1]), "{path}: after a move shows {}", shown(&back, line));
        }
    }
}

// ---- any field that shows a cell the recalculation changed ----------------------------------------------------------------------------------------------

#[test]
fn a_field_of_a_connector_shows_its_end_and_the_length_of_its_route_after_the_shape_it_is_glued_to_moved() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 6.0);
    let b = drop_shape(&mut s, "rectangle", 6.0, 3.0);
    let end = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"id": b}})));
    let path = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"id": b}})));
    field(&mut s, end, "EndX");
    field(&mut s, path, "PATHLENGTH(Geometry1.Path)");
    let long = shown(&s, path);
    move_by(&mut s, b, 1.0);
    near(&shown(&s, end), num(doc(&s), end, "EndX"));
    // The route is made after the recalculation of the move, and its length is worked out from it.
    assert_ne!(shown(&s, path), long, "the route is longer");
    assert_eq!(stale(&mut s), 0);
}

#[test]
fn a_field_that_reads_another_shape_shows_its_cell_after_that_shape_moved_and_one_that_does_not_is_left_alone() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 6.0);
    let reads = drop_shape(&mut s, "rectangle", 6.0, 3.0);
    let other = drop_shape(&mut s, "rectangle", 8.0, 3.0);
    field(&mut s, reads, &format!("Sheet.{a}!PinX"));
    field(&mut s, other, "Width");
    let other_text = |s: &Session| {
        let at = doc(s).find_shape(Owner::Page(1), other).unwrap();
        Arc::clone(doc(s).shape(&at).unwrap().text.as_ref().unwrap())
    };
    let kept = other_text(&s);
    move_by(&mut s, a, 1.5);
    near(&shown(&s, reads), 3.5);
    assert!(Arc::ptr_eq(&kept, &other_text(&s)), "the text of a shape the move did not reach is the very text it was");
}

#[test]
fn a_line_glued_to_a_group_shows_its_length_after_the_group_was_fitted_to_a_member_that_moved() {
    let mut s = metric();
    let a = drop_shape(&mut s, "rectangle", 2.0, 6.0);
    let b = drop_shape(&mut s, "rectangle", 4.0, 6.0);
    let group = id_of(&run(&mut s, "shape.group", json!({"page": 1, "ids": [a, b]})));
    let line = drop_shape(&mut s, "drawing-tools.measure-tool", 8.0, 6.0);
    run(&mut s, "shape.set_end", json!({"id": line, "end": "begin", "x": 9.0, "y": 6.0}));
    run(&mut s, "connector.reconnect", json!({"id": line, "end": "end", "target": {"id": group}}));
    let (end, first) = (num(doc(&s), line, "EndX"), shown(&s, line));
    move_by(&mut s, b, 1.0);
    assert!((num(doc(&s), line, "EndX") - end).abs() > 0.5, "the group is wider, and the line's end is where its edge is now");
    assert_ne!(shown(&s, line), first);
    assert_eq!(stale(&mut s), 0);
}

// ---- what it costs ----------------------------------------------------------------------------------------------------------------------------------------

/// `count` rectangles beside the first one of a page (the `ID`s from 2), each with a field that shows `formula` and is up to date.
fn readers(count: u32, formula: &str) -> Session {
    let mut s = blank_session();
    drop_shape(&mut s, "rectangle", 1.0, 1.0);
    s.edit("test: shapes with a field", |d| {
        for n in 0..count {
            put_shape(d, 1, find_master("rectangle").unwrap(), 2.0 + f64::from(n % 20), 2.0 + f64::from(n / 20))
                .map_err(|p| EngineError::Failed { cmd: "test".into(), msg: p.message })?;
        }
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        for at in 1..page.shapes.len() {
            let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
            let mut row = Row { ix: Some(0), ..Row::default() };
            row.cells.insert("Value".into(), Cell::with_formula(formula, Some(Value::from_text("1"))));
            row.cells.insert("Format".into(), Cell::constant(Value::from_text("esc(0)")).with_unit("STR"));
            let mut section = Section::new("Field", None);
            section.rows.push(Arc::new(row));
            Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(section));
            shape.text = Some(Arc::new(diacraft_doc::Text { parts: vec![TextPart::Fld { ix: 0, text: Arc::from("1") }], ..Default::default() }));
        }
        Ok(())
    })
    .unwrap();
    run(&mut s, "text.update_fields", json!({}));
    s
}

/// The commits the recalculation made for a call.
fn commits(s: &mut Session, command: &str, params: serde_json::Value) -> u64 {
    diacraft_calc::work::reset();
    run(s, command, params);
    diacraft_calc::work::commits()
}

#[test]
fn every_one_of_300_fields_that_read_a_shape_shows_its_cell_after_it_moved() {
    let mut s = readers(300, "Sheet.1!PinX");
    let made = commits(&mut s, "shape.move", json!({"ids": [1], "dx": 1.5, "dy": 0.0}));
    let wrong: Vec<u32> = (2..=301).filter(|id| shown(&s, *id) != "2.5").collect();
    assert!(wrong.is_empty(), "{} of 300 show the old place: {wrong:?}", wrong.len());
    assert!(made <= 301, "a commit for the move and one for the text of each field: {made}");
}

#[test]
fn a_move_of_300_shapes_whose_fields_read_nothing_that_changed_works_no_field_out_again() {
    let mut s = readers(300, "Width");
    let first = shown(&s, 2);
    let ids: Vec<u32> = (2..=301).collect();
    let made = commits(&mut s, "shape.move", json!({"ids": ids, "dx": 0.5, "dy": 0.5}));
    assert_eq!(made, 1, "the commit of the move, and none for a text");
    assert_eq!(shown(&s, 2), first);
}
