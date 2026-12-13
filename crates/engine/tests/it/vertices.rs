//! Edit Points: `shape.vertices` lists the vertices and control points of a drawn
//! shape and the five edit commands change them, through `Session::execute` as the window, the control channel and MCP call them. Points are paper inches from the page's left and
//! bottom edges on a Letter page at 1:1, and a drawn shape is one made by `shape.draw`.

use diacraft_doc::Document;
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw_tools::{flag, kinds, local, near, near_p, num_of, num0, on_page, rows, shape_of};
use crate::edit::{doc, drop_shape, id_of};
use crate::shapeops::{Build, session_with};
use crate::{blank_session, check_session, run, snapshot};

/// The shape: an open path drawn with the Line tool through (1,1), (3,1), (3,2), (1,2).
fn open_path(s: &mut Session) -> u32 {
    let first = id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 1], [3, 1]]})));
    run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[3, 1], [3, 2]], "continue": first}));
    run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[3, 2], [1, 2]], "continue": first}));
    first
}

/// The shape: a closed triangle (1,1), (3,1), (2,2) with its closing row.
fn triangle(s: &mut Session) -> u32 {
    let first = id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 1], [3, 1]]})));
    run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[3, 1], [2, 2]], "continue": first}));
    run(s, "shape.close", json!({"id": first}));
    first
}

fn row_of(listing: &Json, section: usize, row: u64) -> &Json {
    listing["sections"][section]["rows"]
        .as_array()
        .and_then(|rows| rows.iter().find(|r| r["row"].as_u64() == Some(row)))
        .unwrap_or_else(|| panic!("no row {row}: {listing}"))
}

fn at(point: &Json) -> (f64, f64) {
    (point["x"].as_f64().unwrap(), point["y"].as_f64().unwrap())
}

fn vertices(s: &mut Session, id: u32) -> Json {
    run(s, "shape.vertices", json!({"id": id}))
}

fn undo_label(s: &Session) -> Option<String> {
    s.history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

/// The words a refused call is given, and nothing changed (document, history, revision).
fn refused(s: &mut Session, id: &str, params: Json) -> String {
    let before = snapshot(s);
    let error = s.execute(id, &params).expect_err(&format!("{id} {params} should be refused"));
    assert_eq!(snapshot(s), before, "{id} {params}: a refusal changes nothing");
    error.to_string()
}

/// The formula of a cell of row `row` of the first section of shape `id`, as the shape holds it itself.
fn row_formula(d: &Document, id: u32, row: u32, cell: &str) -> Option<String> {
    let section = shape_of(d, id).sheet.sections.iter().find(|s| s.name.as_str() == "Geometry" && s.ix == Some(0))?;
    let found = section.rows.iter().find(|r| r.ix == Some(row))?;
    found.cells.get(&diacraft_doc::CellName::new(cell))?.formula.text().map(str::to_owned)
}

// ----: shape.vertices ----------------------------------------------------------------------------------------------------------

#[test]
fn ep_v1_the_vertices_of_an_open_path_are_listed_with_their_control_points() {
    let mut s = blank_session();
    let id = open_path(&mut s);
    let listing = vertices(&mut s, id);
    assert_eq!(
        (listing["id"].as_u64(), listing["page"].as_u64(), listing["editable"].as_bool(), listing["cut"].as_bool()),
        (Some(1), Some(1), Some(true), Some(false))
    );
    let sections = listing["sections"].as_array().unwrap();
    assert_eq!(sections.len(), 1);
    assert_eq!(
        (sections[0]["section"].as_u64(), sections[0]["closed"].as_bool(), sections[0]["no_show"].as_bool()),
        (Some(0), Some(false), Some(false))
    );
    let rows = sections[0]["rows"].as_array().unwrap();
    let kinds: Vec<&str> = rows.iter().map(|r| r["kind"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["MoveTo", "LineTo", "LineTo", "LineTo"]);
    let got: Vec<(f64, f64)> = rows.iter().map(at).collect();
    for (g, w) in got.iter().zip([(1.0, 1.0), (3.0, 1.0), (3.0, 2.0), (1.0, 2.0)]) {
        assert!(near_p(*g, w), "{got:?}");
    }
    assert!(rows[0].get("control").is_none(), "the move row has no control point");
    for (row, want) in [(2, (2.0, 1.0)), (3, (3.0, 1.5)), (4, (2.0, 2.0))] {
        assert!(near_p(at(&row_of(&listing, 0, row)["control"]), want), "row {row}");
    }
    assert!(rows.iter().all(|r| r["editable"] == json!(true) && r.get("reason").is_none()));
    assert_eq!(rows.iter().map(|r| r["row"].as_u64().unwrap()).collect::<Vec<_>>(), [1, 2, 3, 4]);
    // A query changes nothing and takes no undo step.
    assert_eq!(undo_label(&s).as_deref(), Some("Draw a Shape"));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_closed_path_is_listed_closed_and_a_shape_with_no_path_says_why_it_has_none() {
    let mut s = blank_session();
    let id = triangle(&mut s);
    let listing = vertices(&mut s, id);
    assert_eq!(listing["sections"][0]["closed"], json!(true));
    assert_eq!(listing["sections"][0]["rows"].as_array().unwrap().len(), 4);
    // A group is no shape to edit: nothing listed, and why.
    let a = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[5, 5], [6, 6]]})));
    let b = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[7, 5], [8, 6]]})));
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    let listing = vertices(&mut s, group);
    assert_eq!(listing["editable"], json!(false));
    assert!(listing["reason"].as_str().unwrap().contains("group"), "{listing}");
    assert_eq!(listing["sections"], json!([]));
    assert!(refused(&mut s, "shape.vertex_move", json!({"id": group, "section": 0, "row": 1, "x": 1, "y": 1})).contains("group"));
    // A shape that is not there is a bad call.
    assert!(s.execute("shape.vertices", &json!({"id": 99})).is_err());
}

// ----: Edit Points on a drawn line -----------------------------------------------------------------------------------

/// Inches to a millimetre: the vector is in millimetres.
const MM: f64 = 1.0 / 25.4;

/// The line, from (50, 80) mm to (130, 140) mm.
fn drawn_line(s: &mut Session) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[50.0 * MM, 80.0 * MM], [130.0 * MM, 140.0 * MM]]})))
}

fn close_to(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-3
}

#[test]
fn d1d_v8_moving_the_end_of_a_drawn_line_keeps_it_one_dimensional_and_its_formulas() {
    let mut s = blank_session();
    let id = drawn_line(&mut s);
    let before = doc(&s).clone();
    run(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 2, "x": 150.0 * MM, "y": 140.0 * MM}));
    assert_eq!(undo_label(&s).as_deref(), Some("Move Vertex"));
    let d = doc(&s);
    for (name, want) in [("BeginX", 50.0), ("BeginY", 80.0), ("EndX", 150.0), ("EndY", 140.0), ("PinX", 100.0), ("PinY", 110.0), ("Width", 116.6190)]
    {
        assert!(close_to(num_of(d, id, name) / MM, want), "{name}: {}", num_of(d, id, name) / MM);
    }
    assert!(close_to(num_of(d, id, "Angle").to_degrees(), 30.9638));
    assert_eq!(num_of(d, id, "Height"), 0.0);
    for (name, formula) in [
        ("PinX", "(BeginX+EndX)/2"),
        ("PinY", "(BeginY+EndY)/2"),
        ("Width", "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"),
        ("Angle", "ATAN2(EndY-BeginY,EndX-BeginX)"),
        ("LocPinY", "Height*0.5"),
    ] {
        assert_eq!(local(d, id, name).and_then(|c| c.0).as_deref(), Some(formula), "{name} keeps its formula");
    }
    assert_eq!(kinds(d, id), ["MoveTo", "LineTo"]);
    assert_eq!((row_formula(d, id, 1, "X").as_deref(), row_formula(d, id, 2, "X").as_deref()), (Some("Width*0"), Some("Width*1")));
    let ends = on_page(d, id);
    assert!(near_p(ends[0], (50.0 * MM, 80.0 * MM)) && near_p(*ends.last().unwrap(), (150.0 * MM, 140.0 * MM)), "{ends:?}");
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one Undo gives the line back");
}

#[test]
fn d1d_v8_adding_a_vertex_to_a_drawn_line_makes_it_a_shape_with_a_box_and_one_undo_gives_the_line_back() {
    let mut s = blank_session();
    let id = drawn_line(&mut s);
    let before = doc(&s).clone();
    run(&mut s, "shape.vertex_add", json!({"id": id, "x": 90.0 * MM, "y": 110.0 * MM}));
    let d = doc(&s);
    for name in ["BeginX", "BeginY", "EndX", "EndY"] {
        assert_eq!(local(d, id, name), None, "{name}");
    }
    assert_eq!(kinds(d, id), ["MoveTo", "LineTo", "LineTo"]);
    assert!(close_to(num_of(d, id, "Angle").to_degrees(), 36.8699), "the box keeps the angle");
    assert!(close_to(num_of(d, id, "Width") / MM, 100.0) && close_to(num_of(d, id, "Height") / MM, 0.0));
    for (got, want) in on_page(d, id).iter().zip([(50.0, 80.0), (90.0, 110.0), (130.0, 140.0)]) {
        assert!(near_p(*got, (want.0 * MM, want.1 * MM)), "nothing moved: {got:?} for {want:?}");
    }
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
}

#[test]
fn bending_a_drawn_line_keeps_it_one_dimensional_with_the_curve_over_its_chord_and_straight_again_flat() {
    let mut s = blank_session();
    let id = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[50.0 * MM, 80.0 * MM], [150.0 * MM, 80.0 * MM]]})));
    run(&mut s, "shape.segment_bend", json!({"id": id, "section": 0, "row": 2, "x": 100.0 * MM, "y": 100.0 * MM}));
    let d = doc(&s);
    assert!(local(d, id, "BeginX").is_some(), "still 1-D");
    assert!(close_to(num_of(d, id, "Width") / MM, 100.0) && close_to(num_of(d, id, "Height") / MM, 20.0), "{}", num_of(d, id, "Height") / MM);
    assert_eq!(local(d, id, "LocPinY").and_then(|c| c.0).as_deref(), Some("Height*0"));
    let path = on_page(d, id);
    // The path is flattened to straight pieces, so the distance is to the nearest piece and not to a point of it.
    let nearest = path.windows(2).map(|w| segment_distance((100.0 * MM, 100.0 * MM), w[0], w[1])).fold(f64::INFINITY, f64::min);
    assert!(nearest < 0.005, "the curve passes the place: {nearest}");
    assert!(path.iter().all(|p| p.1 / MM >= 80.0 - 0.05));
    // Bent back onto the chord it is a line again, flat.
    run(&mut s, "shape.segment_bend", json!({"id": id, "section": 0, "row": 2, "x": 100.0 * MM, "y": 80.0 * MM}));
    let d = doc(&s);
    assert_eq!(kinds(d, id), ["MoveTo", "LineTo"]);
    assert_eq!(num_of(d, id, "Height"), 0.0);
    assert_eq!(local(d, id, "LocPinY").and_then(|c| c.0).as_deref(), Some("Height*0.5"));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_flipped_arc_whose_vertex_is_moved_stays_where_it_was_drawn() {
    let mut s = blank_session();
    let id = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "arc", "points": [[1, 1], [5, 1]]})));
    run(&mut s, "shape.flip", json!({"ids": [id], "axis": "vertical"}));
    let before = on_page(doc(&s), id);
    let (begin, end) = (before[0], *before.last().unwrap());
    // The begin vertex goes up by an inch; the end stays.
    run(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 1, "x": begin.0, "y": begin.1 + 1.0}));
    let d = doc(&s);
    let after = on_page(d, id);
    assert!(near_p(after[0], (begin.0, begin.1 + 1.0)) && near_p(*after.last().unwrap(), end), "{after:?}");
    // The curve stays on the side of its chord it was on.
    let side = |p: &[(f64, f64)]| {
        let (a, b, m) = (p[0], *p.last().unwrap(), p[p.len() / 2]);
        (b.0 - a.0) * (m.1 - a.1) - (b.1 - a.1) * (m.0 - a.0) > 0.0
    };
    assert_eq!(side(&after), side(&before));
    assert_eq!(num0(d, id, "FlipY"), 1.0);
    assert_eq!(check_session(&s), Ok(()));
}

// ----: shape.vertex_move ------------------------------------------------------------------------------------------------

#[test]
fn ep_v2_a_vertex_move_refits_the_box_keeps_the_rest_where_it_is_and_is_one_undo_step() {
    let mut s = blank_session();
    let id = open_path(&mut s);
    let before = doc(&s).clone();
    let steps = s.history().unwrap().undo_len();
    let r = run(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 2, "x": 3.5, "y": 0.5}));
    assert_eq!((r["id"].as_u64(), r["row"].as_u64()), (Some(1), Some(2)));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one undo step");
    assert_eq!(undo_label(&s).as_deref(), Some("Move Vertex"));
    let d = doc(&s);
    let ends = on_page(d, id);
    for (g, w) in ends.iter().zip([(1.0, 1.0), (3.5, 0.5), (3.0, 2.0), (1.0, 2.0)]) {
        assert!(near_p(*g, w), "{ends:?}");
    }
    assert!(near(num_of(d, id, "Width"), 2.5) && near(num_of(d, id, "Height"), 1.5), "the box follows the path");
    assert!(near(num_of(d, id, "PinX"), 2.25) && near(num_of(d, id, "PinY"), 1.25), "the pin moved so that nothing else moves");
    // Every row is the shares of the new box: row 2 at the share 1 of Width and 0 of Height.
    let rows = rows(d, id);
    let xy = |i: usize| (rows[i].1["X"], rows[i].1["Y"]);
    for (i, want) in [(0, (0.0, 0.5)), (1, (2.5, 0.0)), (2, (2.0, 1.5)), (3, (0.0, 1.5))] {
        assert!(near_p(xy(i), want), "row {}: {:?}", i + 1, xy(i));
    }
    assert_eq!(row_formula(d, id, 2, "X").as_deref(), Some("Width"));
    assert_eq!(row_formula(d, id, 3, "X").as_deref(), Some("Width*0.8"));
    assert_eq!(row_formula(d, id, 2, "Y"), None, "a share of 0 is the constant 0");
    assert_eq!(local(d, id, "LocPinX").unwrap().0.as_deref(), Some("Width*0.5"), "LocPinX keeps its formula");
    // Undo gives back cell for cell, and redo the move.
    let after = d.clone();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(doc(&s), &after);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn ep_v3_with_lockcalcwh_the_frame_stays_and_only_the_edited_row_is_written() {
    let mut s = blank_session();
    let id = open_path(&mut s);
    run(&mut s, "shape.protect", json!({"ids": [id], "locks": {"LockCalcWH": true}}));
    let before = doc(&s).clone();
    run(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 2, "x": 3.5, "y": 0.5}));
    let d = doc(&s);
    assert!(near(num_of(d, id, "Width"), 2.0) && near(num_of(d, id, "Height"), 1.0), "the box is kept");
    assert!(near(num_of(d, id, "PinX"), 2.0) && near(num_of(d, id, "PinY"), 1.5), "and the pin");
    let rows = rows(d, id);
    assert!(near(rows[1].1["X"], 2.5) && near(rows[1].1["Y"], -0.5), "{:?}", rows[1].1);
    assert_eq!(row_formula(d, id, 2, "X").as_deref(), Some("Width*1.25"));
    assert_eq!(row_formula(d, id, 2, "Y").as_deref(), Some("Height*-0.5"));
    // The other rows are the cells they were.
    for row in [1, 3, 4] {
        for cell in ["X", "Y"] {
            assert_eq!(row_formula(d, id, row, cell), row_formula(&before, id, row, cell), "row {row} {cell}");
        }
    }
    let ends = on_page(d, id);
    for (g, w) in ends.iter().zip([(1.0, 1.0), (3.5, 0.5), (3.0, 2.0), (1.0, 2.0)]) {
        assert!(near_p(*g, w), "{ends:?}");
    }
}

#[test]
fn a_move_inside_the_box_writes_that_row_alone() {
    let mut s = blank_session();
    let id = open_path(&mut s);
    let before = doc(&s).clone();
    run(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 3, "x": 2.5, "y": 1.5}));
    let d = doc(&s);
    assert!(near(num_of(d, id, "Width"), 2.0) && near(num_of(d, id, "Height"), 1.0));
    for row in [1, 2, 4] {
        for cell in ["X", "Y"] {
            assert_eq!(row_formula(d, id, row, cell), row_formula(&before, id, row, cell), "row {row} {cell}");
        }
    }
    assert_eq!(row_formula(d, id, 3, "X").as_deref(), Some("Width*0.75"));
}

#[test]
fn a_closed_path_keeps_its_closing_row_on_its_first_vertex() {
    let mut s = blank_session();
    let id = triangle(&mut s);
    // Moving the first vertex moves the closing row with it, and the other way round.
    run(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 1, "x": 0.5, "y": 0.5}));
    let ends = on_page(doc(&s), id);
    assert!(near_p(ends[0], (0.5, 0.5)) && near_p(*ends.last().unwrap(), (0.5, 0.5)), "{ends:?}");
    assert_eq!(flag(doc(&s), id, "NoFill"), 0.0, "still closed and filled");
    run(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 4, "x": 0.25, "y": 0.75}));
    let ends = on_page(doc(&s), id);
    assert!(near_p(ends[0], (0.25, 0.75)) && near_p(*ends.last().unwrap(), (0.25, 0.75)), "{ends:?}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_turned_and_flipped_shape_takes_the_vertex_where_the_pointer_gave_it_on_the_page() {
    let mut s = blank_session();
    let id = open_path(&mut s);
    run(&mut s, "shape.rotate", json!({"ids": [id], "angle": 30}));
    run(&mut s, "shape.flip", json!({"ids": [id], "axis": "horizontal"}));
    let listing = vertices(&mut s, id);
    let before: Vec<(f64, f64)> = listing["sections"][0]["rows"].as_array().unwrap().iter().map(at).collect();
    run(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 3, "x": 6.0, "y": 4.0}));
    let listing = vertices(&mut s, id);
    let after: Vec<(f64, f64)> = listing["sections"][0]["rows"].as_array().unwrap().iter().map(at).collect();
    assert!(near_p(after[2], (6.0, 4.0)), "{after:?}");
    for i in [0, 1, 3] {
        assert!(near_p(after[i], before[i]), "vertex {i} stays where it was: {before:?} {after:?}");
    }
    // The shape is still turned and flipped as it was.
    assert!(near(num0(doc(&s), id, "FlipX"), 1.0));
}

// ----: shape.vertex_add --------------------------------------------------------------------------------------------------------

#[test]
fn ep_v4_a_vertex_added_within_reach_splits_the_nearest_segment() {
    let mut s = blank_session();
    let id = triangle(&mut s);
    let r = run(&mut s, "shape.vertex_add", json!({"id": id, "section": 0, "x": 2, "y": 1.02}));
    assert_eq!(r["rows"].as_u64(), Some(5));
    assert_eq!(undo_label(&s).as_deref(), Some("Add Vertex"));
    let d = doc(&s);
    assert_eq!(kinds(d, id), ["MoveTo", "LineTo", "LineTo", "LineTo", "LineTo"]);
    let ends = on_page(d, id);
    for (g, w) in ends.iter().zip([(1.0, 1.0), (2.0, 1.0), (3.0, 1.0), (2.0, 2.0), (1.0, 1.0)]) {
        assert!(near_p(*g, w), "{ends:?}");
    }
    assert_eq!(flag(d, id, "NoFill"), 0.0, "still closed and filled");
    // Outside the reach (0.05 in by default) it is refused and nothing changes.
    let words = refused(&mut s, "shape.vertex_add", json!({"id": id, "section": 0, "x": 2, "y": 1.2}));
    assert!(words.contains("reach"), "{words}");
    // A reach the caller gives is the reach.
    run(&mut s, "shape.vertex_add", json!({"id": id, "section": 0, "x": 2.5, "y": 1.2, "reach": 0.25}));
    assert_eq!(kinds(doc(&s), id).len(), 6);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_vertex_is_added_to_the_section_nearest_when_none_is_named_and_the_rows_after_it_are_numbered_on() {
    let mut s = blank_session();
    let id = open_path(&mut s);
    run(&mut s, "shape.vertex_add", json!({"id": id, "x": 2, "y": 2.01}));
    let d = doc(&s);
    assert_eq!(kinds(d, id).len(), 5);
    let listing = vertices(&mut s, id);
    let numbers: Vec<u64> = listing["sections"][0]["rows"].as_array().unwrap().iter().map(|r| r["row"].as_u64().unwrap()).collect();
    assert_eq!(numbers, [1, 2, 3, 4, 5], "the new row is among the others in the order of the path");
    assert!(near_p(at(row_of(&listing, 0, 4)), (2.0, 2.0)) && near_p(at(row_of(&listing, 0, 5)), (1.0, 2.0)));
    // A point that is a vertex already adds nothing.
    let words = refused(&mut s, "shape.vertex_add", json!({"id": id, "x": 3, "y": 1}));
    assert!(words.contains("vertex"), "{words}");
}

#[test]
fn an_arc_split_by_a_new_vertex_becomes_two_arcs_of_the_same_kind_on_the_same_curve() {
    for (kind, tool, bend) in [("ArcTo", "arc", false), ("EllipticalArcTo", "line", true)] {
        let mut s = blank_session();
        let id = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": tool, "points": [[1, 1], [5, 1]]})));
        if bend {
            run(&mut s, "shape.segment_bend", json!({"id": id, "section": 0, "row": 2, "x": 3, "y": 2.6}));
        }
        assert_eq!(kinds(doc(&s), id)[1], kind);
        let curve = on_page(doc(&s), id);
        // Add near the middle of the curve.
        let top = curve.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        run(&mut s, "shape.vertex_add", json!({"id": id, "section": 0, "x": top.0, "y": top.1 + 0.01}));
        assert_eq!(kinds(doc(&s), id), ["MoveTo", kind, kind], "{kind}");
        let after = on_page(doc(&s), id);
        // The curve is the same: every point of the old flattened curve is within a hair of the new one.
        let worst =
            curve.iter().map(|p| after.windows(2).map(|w| segment_distance(*p, w[0], w[1])).fold(f64::INFINITY, f64::min)).fold(0.0_f64, f64::max);
        assert!(worst < 0.01, "{kind}: the curve moved by {worst}");
        let listing = vertices(&mut s, id);
        assert!(near_p(at(row_of(&listing, 0, 2)), (top.0, top.1)) || at(row_of(&listing, 0, 2)).1 > 1.5, "{listing}");
    }
}

fn segment_distance(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let t = if l2 == 0.0 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0) };
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

// ----: shape.vertex_delete -----------------------------------------------------------------------------------------------------

#[test]
fn ep_v5_a_vertex_deleted_leaves_the_next_segment_drawing_from_the_one_before() {
    let mut s = blank_session();
    let id = open_path(&mut s);
    run(&mut s, "shape.vertex_delete", json!({"id": id, "section": 0, "row": 3}));
    assert_eq!(undo_label(&s).as_deref(), Some("Delete Vertex"));
    let ends = on_page(doc(&s), id);
    for (g, w) in ends.iter().zip([(1.0, 1.0), (3.0, 1.0), (1.0, 2.0)]) {
        assert!(near_p(*g, w), "{ends:?}");
    }
    assert_eq!(kinds(doc(&s), id), ["MoveTo", "LineTo", "LineTo"]);
    // Two vertices are the least a path has.
    let mut s = blank_session();
    let line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 1], [3, 1]]})));
    for row in [1, 2] {
        let words = refused(&mut s, "shape.vertex_delete", json!({"id": line, "section": 0, "row": row}));
        assert!(words.contains("a path needs two points"), "{words}");
    }
}

#[test]
fn deleting_the_first_vertex_of_an_open_path_makes_the_next_the_move_and_a_closed_path_stays_closed() {
    let mut s = blank_session();
    let id = open_path(&mut s);
    run(&mut s, "shape.vertex_delete", json!({"id": id, "section": 0, "row": 1}));
    let ends = on_page(doc(&s), id);
    for (g, w) in ends.iter().zip([(3.0, 1.0), (3.0, 2.0), (1.0, 2.0)]) {
        assert!(near_p(*g, w), "{ends:?}");
    }
    assert_eq!(kinds(doc(&s), id), ["MoveTo", "LineTo", "LineTo"]);
    // A closed triangle with its first vertex deleted: a path from (3,1) through (2,2) back to (3,1).
    let mut s = blank_session();
    let id = triangle(&mut s);
    run(&mut s, "shape.vertex_delete", json!({"id": id, "section": 0, "row": 1}));
    let ends = on_page(doc(&s), id);
    assert!(near_p(ends[0], (3.0, 1.0)) && near_p(*ends.last().unwrap(), (3.0, 1.0)), "{ends:?}");
    assert_eq!(kinds(doc(&s), id), ["MoveTo", "LineTo", "LineTo"]);
    assert_eq!(flag(doc(&s), id, "NoFill"), 0.0, "still closed");
    assert_eq!(check_session(&s), Ok(()));
}

// ----: shape.segment_bend, shape.arc_eccentricity ------------------------------------------------------------------------

#[test]
fn ep_v6_a_straight_segment_bends_into_an_elliptical_arc_and_back_when_the_control_point_is_near_the_chord() {
    let mut s = blank_session();
    let id = open_path(&mut s);
    run(&mut s, "shape.segment_bend", json!({"id": id, "section": 0, "row": 2, "x": 2, "y": 0.5}));
    assert_eq!(undo_label(&s).as_deref(), Some("Change Segment"));
    let d = doc(&s);
    assert_eq!(kinds(d, id), ["MoveTo", "EllipticalArcTo", "LineTo", "LineTo"]);
    let listing = vertices(&mut s, id);
    assert!(near_p(at(&row_of(&listing, 0, 2)["control"]), (2.0, 0.5)), "{listing}");
    assert!(near_p(at(row_of(&listing, 0, 2)), (3.0, 1.0)), "the end stays");
    let d = doc(&s);
    assert!(near(rows(d, id)[1].1["D"], 1.0), "a circle: D is 1");
    let curve = on_page(d, id);
    let nearest = |p: (f64, f64)| curve.windows(2).map(|w| segment_distance(p, w[0], w[1])).fold(f64::INFINITY, f64::min);
    for p in [(1.0, 1.0), (2.0, 0.5), (3.0, 1.0)] {
        assert!(nearest(p) < 0.005, "the arc passes through {p:?}");
    }
    // The box holds the bulge, and nothing else moved on the page.
    assert!(near(num_of(d, id, "Height"), 1.5), "{}", num_of(d, id, "Height"));
    // Again, through a point within reach of the chord: a straight row.
    run(&mut s, "shape.segment_bend", json!({"id": id, "section": 0, "row": 2, "x": 2, "y": 1.01}));
    assert_eq!(kinds(doc(&s), id), ["MoveTo", "LineTo", "LineTo", "LineTo"]);
    // A move row has no segment to bend.
    let words = refused(&mut s, "shape.segment_bend", json!({"id": id, "section": 0, "row": 1, "x": 2, "y": 3}));
    assert!(words.contains("segment"), "{words}");
}

#[test]
fn bending_a_circular_arc_takes_the_bow_of_the_point_from_the_chord_and_keeps_the_kind() {
    let mut s = blank_session();
    let id = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "arc", "points": [[1, 1], [5, 1]]})));
    run(&mut s, "shape.segment_bend", json!({"id": id, "section": 0, "row": 2, "x": 3, "y": 2.5}));
    assert_eq!(kinds(doc(&s), id)[1], "ArcTo");
    let listing = vertices(&mut s, id);
    assert!(near_p(at(&row_of(&listing, 0, 2)["control"]), (3.0, 2.5)), "the control point is where it was put on the bisector: {listing}");
    // A point beside the bisector is brought back to it: the bow is the distance from the chord.
    run(&mut s, "shape.segment_bend", json!({"id": id, "section": 0, "row": 2, "x": 4.2, "y": 2.0}));
    let listing = vertices(&mut s, id);
    assert!(near_p(at(&row_of(&listing, 0, 2)["control"]), (3.0, 2.0)), "{listing}");
    // Near the chord it is a straight row.
    run(&mut s, "shape.segment_bend", json!({"id": id, "section": 0, "row": 2, "x": 3, "y": 1.02}));
    assert_eq!(kinds(doc(&s), id)[1], "LineTo");
}

#[test]
fn ep_v7_the_eccentricity_of_an_elliptical_arc_is_its_angle_and_ratio() {
    let mut s = blank_session();
    let id = open_path(&mut s);
    run(&mut s, "shape.segment_bend", json!({"id": id, "section": 0, "row": 2, "x": 2, "y": 0.5}));
    run(&mut s, "shape.arc_eccentricity", json!({"id": id, "section": 0, "row": 2, "angle": 0, "ratio": 2}));
    assert_eq!(undo_label(&s).as_deref(), Some("Change Arc"));
    let d = doc(&s);
    let arc = &rows(d, id)[1].1;
    assert!(near(arc["D"], 2.0) && near(arc["C"], 0.0), "{arc:?}");
    let curve = on_page(d, id);
    let nearest = |p: (f64, f64)| curve.windows(2).map(|w| segment_distance(p, w[0], w[1])).fold(f64::INFINITY, f64::min);
    for p in [(1.0, 1.0), (2.0, 0.5), (3.0, 1.0)] {
        assert!(nearest(p) < 0.005, "the arc still passes through {p:?}");
    }
    // The listing says where the ellipse's handles are.
    let listing = vertices(&mut s, id);
    let ellipse = &row_of(&listing, 0, 2)["ellipse"];
    assert!(ellipse["centre"].is_object() && ellipse["major"].is_object() && ellipse["minor"].is_object(), "{listing}");
    for ratio in [0.0, 1001.0, -1.0] {
        let words = refused(&mut s, "shape.arc_eccentricity", json!({"id": id, "section": 0, "row": 2, "angle": 0, "ratio": ratio}));
        assert!(words.contains("ratio"), "{words}");
    }
    // A row that is no elliptical arc has none.
    let words = refused(&mut s, "shape.arc_eccentricity", json!({"id": id, "section": 0, "row": 3, "angle": 0, "ratio": 2}));
    assert!(words.contains("elliptical"), "{words}");
}

// ----: the refusals ------------------------------------------------------------------------------------------------------------

#[test]
fn ep_v8_a_shape_with_lockvtxedit_is_listed_grey_and_every_edit_is_refused_in_the_locks_words() {
    let mut s = blank_session();
    let id = open_path(&mut s);
    run(&mut s, "shape.protect", json!({"ids": [id], "locks": {"LockVtxEdit": true}}));
    let listing = vertices(&mut s, id);
    assert_eq!(listing["editable"], json!(false));
    assert!(listing["reason"].as_str().unwrap().contains("LockVtxEdit") || listing["reason"].as_str().unwrap().contains("vertices"), "{listing}");
    assert!(listing["sections"][0]["rows"].as_array().unwrap().iter().all(|r| r["editable"] == json!(false) && r["reason"].is_string()));
    for (command, params) in [
        ("shape.vertex_move", json!({"id": id, "section": 0, "row": 2, "x": 3.5, "y": 0.5})),
        ("shape.vertex_add", json!({"id": id, "section": 0, "x": 2, "y": 1.01})),
        ("shape.vertex_delete", json!({"id": id, "section": 0, "row": 3})),
        ("shape.segment_bend", json!({"id": id, "section": 0, "row": 2, "x": 2, "y": 0.5})),
    ] {
        let words = refused(&mut s, command, params);
        assert!(words.contains("locked") && words.contains("a lock is cleared in the Protection dialog or the ShapeSheet"), "{command}: {words}");
    }
}

#[test]
fn ep_v8_a_cell_that_holds_guard_is_not_overwritten_and_is_named() {
    let mut s = blank_session();
    let id = open_path(&mut s);
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Geometry1.X3", "formula": "GUARD(3 in)"}));
    let listing = vertices(&mut s, id);
    assert_eq!(row_of(&listing, 0, 3)["editable"], json!(false));
    assert!(row_of(&listing, 0, 3)["reason"].as_str().unwrap().contains("Geometry1.X3"), "{listing}");
    assert_eq!(row_of(&listing, 0, 2)["editable"], json!(true), "the other rows are free");
    let words = refused(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 3, "x": 3.2, "y": 2.2}));
    assert!(words.contains("Geometry1.X3") && words.contains("GUARD"), "{words}");
    // Another row that would refit the box over the guarded cell is refused naming it too.
    let words = refused(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 2, "x": 3.5, "y": 0.5}));
    assert!(words.contains("Geometry1.X3"), "{words}");
}

#[test]
fn a_cell_bound_to_another_cell_is_refused_as_a_guard_is() {
    let mut s = blank_session();
    let id = open_path(&mut s);
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Geometry1.X2", "formula": "Geometry1.X3"}));
    let words = refused(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 2, "x": 3.0, "y": 1.2}));
    assert!(words.contains("Geometry1.X2"), "{words}");
}

#[test]
fn a_connector_a_picture_and_a_shape_on_a_locked_layer_are_refused_and_a_row_that_is_not_there_is_a_bad_call() {
    let mut s = blank_session();
    let id = open_path(&mut s);
    let other = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[5, 5], [6, 6]]})));
    let third = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[7, 5], [8, 6]]})));
    let connector = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": other}, "to": {"id": third}})));
    let words = refused(&mut s, "shape.vertex_move", json!({"id": connector, "section": 0, "row": 1, "x": 1, "y": 1}));
    assert!(words.contains("connector"), "{words}");
    assert!(refused(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 9, "x": 1, "y": 1})).contains("row 9"));
    assert!(refused(&mut s, "shape.vertex_move", json!({"id": id, "section": 5, "row": 1, "x": 1, "y": 1})).contains("section 5"));
    for bad in [json!({"id": id, "section": 0, "row": 2, "x": 1.0e9, "y": 1}), json!({"id": id, "section": 0, "row": 2, "y": 1})] {
        refused(&mut s, "shape.vertex_move", bad);
    }
}

#[test]
fn a_section_with_no_show_is_listed_hidden_and_takes_no_edit() {
    let mut s = blank_session();
    let id = open_path(&mut s);
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Geometry1.NoShow", "formula": "1"}));
    let listing = vertices(&mut s, id);
    assert_eq!(listing["sections"][0]["no_show"], json!(true));
    let words = refused(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 2, "x": 3.2, "y": 1.2}));
    assert!(words.contains("hidden"), "{words}");
}

// ----: an instance of a master -------------------------------------------------------------------------------------------------

#[test]
fn ep_v9_an_instance_takes_the_edit_as_local_rows_and_the_master_is_never_changed() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let master_before = doc(&s).masters.clone();
    let listing = vertices(&mut s, id);
    let rows_listed = listing["sections"][0]["rows"].as_array().unwrap().len();
    assert!(rows_listed >= 4, "{listing}");
    // The upper right vertex: the one with the greatest x + y.
    let corner = listing["sections"][0]["rows"]
        .as_array()
        .unwrap()
        .iter()
        .max_by(|a, b| (a["x"].as_f64().unwrap() + a["y"].as_f64().unwrap()).total_cmp(&(b["x"].as_f64().unwrap() + b["y"].as_f64().unwrap())))
        .unwrap()
        .clone();
    let (cx, cy) = at(&corner);
    run(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": corner["row"], "x": cx + 0.5, "y": cy}));
    let after = vertices(&mut s, id);
    let moved = at(row_of(&after, 0, corner["row"].as_u64().unwrap()));
    assert!(near_p(moved, (cx + 0.5, cy)), "{after}");
    assert_eq!(doc(&s).masters, master_before, "the master is as it was");
    // The moved row's cells are the instance's own.
    let own = shape_of(doc(&s), id).sheet.sections.iter().find(|sec| sec.name.as_str() == "Geometry" && sec.ix == Some(0)).expect("a local section");
    let row = corner["row"].as_u64().unwrap();
    let local_row = own.rows.iter().find(|r| u64::from(r.ix.unwrap_or(0)) == row).expect("the moved row is local");
    assert!(local_row.cells.get(&diacraft_doc::CellName::new("X")).is_some());
    // A deleted vertex of an inherited row is a local row with Del.
    let last = rows_listed as u64;
    run(&mut s, "shape.vertex_delete", json!({"id": id, "section": 0, "row": 3}));
    let own = shape_of(doc(&s), id).sheet.sections.iter().find(|sec| sec.name.as_str() == "Geometry" && sec.ix == Some(0)).unwrap();
    assert!(own.rows.iter().any(|r| r.del), "a local row says Del: rows of {last}");
    assert_eq!(doc(&s).masters, master_before);
    assert_eq!(check_session(&s), Ok(()));
}

// ---- the limits -------------------------------------------------------------------------------------------------------------------

#[test]
fn a_path_of_more_than_4096_rows_is_not_edited_and_its_listing_says_it_was_cut() {
    let points: Vec<(f64, f64)> = (0..4_200).map(|i| (f64::from(i) * 0.001, if i % 2 == 0 { 0.0 } else { 0.5 })).collect();
    let shape = Build::new(1, 4.199, 0.5).pin(3.0, 3.0).section(&points, false, true).build();
    let mut s = session_with(vec![shape]);
    let listing = vertices(&mut s, 1);
    assert_eq!(listing["cut"], json!(true));
    assert!(listing["sections"][0]["rows"].as_array().unwrap().len() <= 4_096);
    assert_eq!(listing["editable"], json!(false));
    let words = refused(&mut s, "shape.vertex_move", json!({"id": 1, "section": 0, "row": 2, "x": 1.5, "y": 1.2}));
    assert!(words.contains("4096") || words.contains("4,096"), "{words}");
}

#[test]
fn a_shape_with_several_sections_lists_and_edits_each_and_the_others_stay() {
    // Two triangles in one shape (what Combine makes), side by side.
    let shape = Build::new(1, 5.0, 1.0)
        .pin(3.5, 1.5)
        .section(&[(0.0, 0.0), (2.0, 0.0), (1.0, 1.0)], true, false)
        .section(&[(3.0, 0.0), (5.0, 0.0), (4.0, 1.0)], true, false)
        .build();
    let mut s = session_with(vec![shape]);
    let listing = vertices(&mut s, 1);
    assert_eq!(listing["sections"].as_array().unwrap().len(), 2);
    assert_eq!(listing["sections"][1]["section"], json!(1));
    let before: Vec<(f64, f64)> = listing["sections"][0]["rows"].as_array().unwrap().iter().map(at).collect();
    run(&mut s, "shape.vertex_move", json!({"id": 1, "section": 1, "row": 3, "x": 6.5, "y": 3.0}));
    let after = vertices(&mut s, 1);
    let first: Vec<(f64, f64)> = after["sections"][0]["rows"].as_array().unwrap().iter().map(at).collect();
    for (g, w) in first.iter().zip(&before) {
        assert!(near_p(*g, *w), "the first section stays where it was: {first:?} {before:?}");
    }
    assert!(near_p(at(row_of(&after, 1, 3)), (6.5, 3.0)));
    // A vertex added to a section is named by it, or taken from the nearest.
    run(&mut s, "shape.vertex_add", json!({"id": 1, "x": 2.0, "y": 1.0}));
    let after = vertices(&mut s, 1);
    assert_eq!(after["sections"][0]["rows"].as_array().unwrap().len(), 5);
    assert_eq!(after["sections"][1]["rows"].as_array().unwrap().len(), 4);
}

#[test]
fn a_moved_vertex_is_saved_and_opened_again_in_diacraft_vsdx_and_odg_with_its_rows_and_what_it_draws() {
    use crate::native_common::{Dir, opened};
    let dir = Dir::new();
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = blank_session();
        let id = open_path(&mut s);
        run(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 2, "x": 3.5, "y": 0.5}));
        run(&mut s, "shape.segment_bend", json!({"id": id, "section": 0, "row": 3, "x": 3.8, "y": 1.5}));
        let (want_kinds, want_path) = (kinds(doc(&s), id), on_page(doc(&s), id));
        let path = dir.path(&format!("moved.{ext}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut again = opened(&path);
        assert_eq!(kinds(doc(&again), id), want_kinds, "{ext}: the rows");
        let got = on_page(doc(&again), id);
        assert_eq!(got.len(), want_path.len(), "{ext}: as many points");
        for (a, b) in got.iter().zip(&want_path) {
            assert!(near_p(*a, *b), "{ext}: draws {a:?} for {b:?}");
        }
        let listing = vertices(&mut again, id);
        assert!(near_p(at(row_of(&listing, 0, 2)), (3.5, 0.5)), "{ext}: the moved vertex is where it was put: {listing}");
        // The reopened drawing can be edited again.
        run(&mut again, "shape.vertex_move", json!({"id": id, "section": 0, "row": 2, "x": 3.25, "y": 0.75}));
        assert_eq!(check_session(&again), Ok(()), "{ext}");
    }
}

#[test]
fn the_outline_of_a_draft_is_what_the_edit_would_make_and_changes_nothing() {
    use diacraft_engine::draw::pen::vertices::{Draft, on_outline, outline};
    let mut s = blank_session();
    let id = open_path(&mut s);
    let before = snapshot(&s);
    let d = doc(&s);
    let moved = outline(d, 1, id, &Draft::Move { section: 0, row: 2, to: (3.5, 0.5) }).expect("an outline");
    assert_eq!(moved.len(), 1);
    for (g, w) in moved[0].iter().zip([(1.0, 1.0), (3.5, 0.5), (3.0, 2.0), (1.0, 2.0)]) {
        assert!(near_p(*g, w), "{:?}", moved[0]);
    }
    let bent = outline(d, 1, id, &Draft::Bend { section: 0, row: 2, to: (2.0, 0.5), reach: 0.05 }).expect("an outline");
    assert!(
        bent[0].len() > 4 && bent[0].iter().any(|p| near_p(*p, (2.0, 0.5)) || (p.0 - 2.0).abs() < 0.05 && (p.1 - 0.5).abs() < 0.01),
        "{:?}",
        bent[0]
    );
    // A draft that would be refused has no outline.
    assert!(outline(d, 1, id, &Draft::Move { section: 7, row: 2, to: (3.5, 0.5) }).is_none());
    assert!(outline(d, 1, id, &Draft::Eccentricity { section: 0, row: 2, angle: 0.0, ratio: 2.0 }).is_none(), "a line has no eccentricity");
    // Ctrl+click adds a vertex only on the outline.
    assert!(on_outline(d, 1, id, (2.5, 1.02), 0.05));
    assert!(!on_outline(d, 1, id, (2.5, 1.5), 0.05));
    assert!(!on_outline(d, 1, id, (3.0, 1.0), 0.05), "a vertex is no place to split a segment");
    assert_eq!(snapshot(&s), before, "asking changes nothing");
}

#[test]
fn the_edit_commands_take_a_page_and_the_listing_is_a_query() {
    let mut s = blank_session();
    let id = open_path(&mut s);
    let r = run(&mut s, "shape.vertex_move", json!({"id": id, "page": 1, "section": 0, "row": 2, "x": 3.0, "y": 1.1}));
    assert_eq!(r["page"], json!(1));
    assert!(s.execute("shape.vertex_move", &json!({"id": id, "page": 9, "section": 0, "row": 2, "x": 3.0, "y": 1.1})).is_err());
    // A query leaves no entry in the journal of undoable steps.
    let steps = s.history().unwrap().undo_len();
    run(&mut s, "shape.vertices", json!({"id": id, "page": 1}));
    assert_eq!(s.history().unwrap().undo_len(), steps);
}
