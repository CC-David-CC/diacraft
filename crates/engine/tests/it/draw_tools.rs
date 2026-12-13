//! The drawing tools: `shape.draw` makes a shape with real geometry rows from the points of a drag, or goes on from the end vertex of a path, and `shape.close` closes an open
//! path, through `Session::execute` as the control channel, the CLI and MCP call it. Lengths are paper inches on pages of the default scale, where they are the cells' own.

use diacraft_doc::{CellAddr, Document, Links, Lookup, Owner, Resolver, SectionKey, SheetRef};
use diacraft_engine::draw::connection_points;
use diacraft_engine::{EngineError, Session};
use diacraft_geom::{build_path, kurbo};
use serde_json::{Value as Json, json};

use crate::edit::{doc, id_of, num};
use crate::native_common::{Dir, opened};
use crate::{bad_params_msg, blank_session, check_session, run, snapshot};

/// The id of the first page of the drawing: 1 for a drawing made here, 0 for one read from an `.odg`.
pub(crate) fn first_page(d: &Document) -> u32 {
    d.pages.get(0).map_or(1, |p| p.id)
}

/// What a cell of shape `id` on the first page is now, by inheritance.
pub(crate) fn num_of(d: &Document, id: u32, cell: &str) -> f64 {
    let at = d.find_shape(Owner::Page(first_page(d)), id).unwrap();
    Resolver::new(d)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct(cell))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        .unwrap_or_else(|| panic!("shape {id}: {cell} holds no number"))
}

pub(crate) fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

pub(crate) fn near_p(a: (f64, f64), b: (f64, f64)) -> bool {
    near(a.0, b.0) && near(a.1, b.1)
}

pub(crate) fn shape_of(d: &Document, id: u32) -> &diacraft_doc::Shape {
    d.shape(&d.find_shape(Owner::Page(first_page(d)), id).unwrap()).unwrap()
}

/// What shape `id` holds locally in a cell: its formula (if any) and its value text.
pub(crate) fn local(d: &Document, id: u32, cell: &str) -> Option<(Option<String>, Option<String>)> {
    match shape_of(d, id).sheet.lookup(&CellAddr::direct(cell)) {
        Lookup::Found(c) => Some((c.formula.text().map(str::to_owned), c.value.as_ref().map(|v| v.text().to_owned()))),
        _ => None,
    }
}

/// The resolved rows of shape `id`'s first `Geometry` section: the row type and each cell's value, by name.
pub(crate) fn rows(d: &Document, id: u32) -> Vec<(String, std::collections::BTreeMap<String, f64>)> {
    let at = d.find_shape(Owner::Page(first_page(d)), id).unwrap();
    let res = Resolver::new(d);
    let found = res.effective_rows(&SheetRef::Shape(at), &SectionKey::new("Geometry", Some(0))).expect("a Geometry section");
    found
        .iter()
        .map(|row| {
            let cells = row.cells.iter().filter_map(|(n, r)| Some((n.as_str().to_owned(), r.value.cell?.value.as_ref()?.number()?))).collect();
            (row.row_type.as_deref().unwrap_or("").to_owned(), cells)
        })
        .collect()
}

pub(crate) fn kinds(d: &Document, id: u32) -> Vec<String> {
    rows(d, id).into_iter().map(|(kind, _)| kind).collect()
}

/// The first `Geometry` section's flag `name` (`NoFill` and the others): a flag no cell holds is 0, the default.
pub(crate) fn flag(d: &Document, id: u32, name: &str) -> f64 {
    let at = d.find_shape(Owner::Page(first_page(d)), id).unwrap();
    Resolver::new(d)
        .resolve(&SheetRef::Shape(at), &CellAddr::in_section("Geometry", Some(0), name))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        .unwrap_or(0.0)
}

/// A cell of shape `id` as a number: a cell no sheet holds is 0, the default (the pose cells a format does not write when they are 0: `Angle`, `FlipX`, `FlipY`).
pub(crate) fn num0(d: &Document, id: u32, cell: &str) -> f64 {
    let at = d.find_shape(Owner::Page(first_page(d)), id).unwrap();
    Resolver::new(d)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct(cell))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        .unwrap_or(0.0)
}

/// The path shape `id` draws, in inches on the page: the rows as the renderer builds them, carried through the shape's pose.
pub(crate) fn on_page(d: &Document, id: u32) -> Vec<(f64, f64)> {
    let at = d.find_shape(Owner::Page(first_page(d)), id).unwrap();
    let res = Resolver::new(d);
    let effective = res.effective_rows(&SheetRef::Shape(at), &SectionKey::new("Geometry", Some(0))).expect("a Geometry section");
    let (geom, _) = diacraft_render::geom_rows(&effective);
    let path = build_path(&geom, kurbo::Size::new(num_of(d, id, "Width"), num_of(d, id, "Height"))).unwrap();
    let pose = diacraft_engine::draw::Pose {
        pin: (num_of(d, id, "PinX"), num_of(d, id, "PinY")),
        loc: (num_of(d, id, "LocPinX"), num_of(d, id, "LocPinY")),
        angle: num0(d, id, "Angle"),
        flip_x: num0(d, id, "FlipX") != 0.0,
        flip_y: num0(d, id, "FlipY") != 0.0,
    };
    let mut out = Vec::new();
    kurbo::flatten(path.elements().iter().copied(), 0.001, |el| {
        if let kurbo::PathEl::MoveTo(p) | kurbo::PathEl::LineTo(p) = el {
            out.push(pose.up((p.x, p.y)));
        }
    });
    out
}

fn draw(s: &mut Session, tool: &str, points: Json) -> Json {
    run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": points}))
}

#[test]
fn a_rectangle_is_a_shape_with_no_master_whose_rows_are_shares_of_its_box_and_whose_sides_can_be_glued_to() {
    let mut s = blank_session();
    let r = draw(&mut s, "rectangle", json!([[1, 2], [4, 3.5]]));
    assert_eq!(r, json!({"page": 1, "id": 1, "tool": "rectangle", "rows": 5, "closed": true, "continued": false, "width": 3.0, "height": 1.5}));
    let d = doc(&s);
    let shape = shape_of(d, 1);
    assert_eq!((shape.master, shape.master_shape), (None, None), "No master");
    assert!(d.masters.is_empty(), "and none is added to the drawing");
    assert_eq!(shape.sheet.links, Links { line: Some(0), fill: Some(0), text: Some(0) }, "linked to the root style, as the shapes of files are");
    for (name, formula, value) in [
        ("PinX", None, "2.5"),
        ("PinY", None, "2.75"),
        ("Width", None, "3"),
        ("Height", None, "1.5"),
        ("LocPinX", Some("Width*0.5"), "1.5"),
        ("LocPinY", Some("Height*0.5"), "0.75"),
        ("Angle", None, "0"),
        ("FlipX", None, "0"),
        ("TxtWidth", Some("Width*1"), "3"),
    ] {
        assert_eq!(local(d, 1, name), Some((formula.map(str::to_owned), Some(value.to_owned()))), "{name}");
    }
    // The rows are the Rectangle master's: a move and four lines back to the start, each coordinate a share of the box.
    assert_eq!(kinds(d, 1), ["MoveTo", "LineTo", "LineTo", "LineTo", "LineTo"]);
    let rows = rows(d, 1);
    let xy = |i: usize| (rows[i].1["X"], rows[i].1["Y"]);
    assert_eq!([xy(0), xy(1), xy(2), xy(3), xy(4)], [(0.0, 0.0), (3.0, 0.0), (3.0, 1.5), (0.0, 1.5), (0.0, 0.0)]);
    let section = shape_of(d, 1).sheet.sections.iter().find(|sec| sec.name.as_str() == "Geometry").unwrap();
    let formula_of = |row: usize, cell: &str| {
        section.rows.get(row).unwrap().cells.get(&diacraft_doc::CellName::new(cell)).unwrap().formula.text().map(str::to_owned)
    };
    assert_eq!((formula_of(1, "X"), formula_of(2, "Y"), formula_of(1, "Y")), (Some("Width".to_owned()), Some("Height".to_owned()), None));
    assert_eq!(flag(d, 1, "NoFill"), 0.0, "a closed path takes the fill");
    let points = connection_points(d, 1, 1);
    assert_eq!(points.len(), 4);
    let ends = on_page(d, 1);
    assert!(near_p(ends[0], (1.0, 2.0)) && near_p(ends[2], (4.0, 3.5)), "{ends:?}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn an_ellipse_is_the_ellipse_row_of_the_master_and_shift_makes_the_circle() {
    let mut s = blank_session();
    draw(&mut s, "ellipse", json!([[1, 1], [5, 3]]));
    let d = doc(&s);
    assert_eq!(kinds(d, 1), ["Ellipse"]);
    let row = &rows(d, 1)[0].1;
    assert_eq!([row["X"], row["Y"], row["A"], row["B"], row["C"], row["D"]], [2.0, 1.0, 4.0, 1.0, 2.0, 2.0]);
    assert_eq!(flag(d, 1, "NoFill"), 0.0);
    assert_eq!(connection_points(d, 1, 1).len(), 4);
    let r = run(&mut s, "shape.draw", json!({"page": 1, "tool": "ellipse", "points": [[6, 1], [10, 3]], "shift": true}));
    assert_eq!((r["width"].as_f64(), r["height"].as_f64()), (Some(4.0), Some(4.0)), "a circle");
    assert!(near(num(doc(&s), 2, "PinX"), 8.0) && near(num(doc(&s), 2, "PinY"), 3.0));
}

#[test]
fn a_line_is_an_open_path_of_one_segment_that_takes_no_fill_and_runs_from_its_begin_to_its_end() {
    let mut s = blank_session();
    // From the upper right to the lower left: `Width` is the length of the chord and `Height` 0, and the ends are the first and the last vertex.
    let r = draw(&mut s, "line", json!([[4, 5], [1, 1]]));
    assert_eq!((r["rows"].as_u64(), r["closed"].as_bool(), r["width"].as_f64(), r["height"].as_f64()), (Some(2), Some(false), Some(5.0), Some(0.0)));
    let d = doc(&s);
    assert_eq!(kinds(d, 1), ["MoveTo", "LineTo"]);
    let rows = rows(d, 1);
    assert_eq!(((rows[0].1["X"], rows[0].1["Y"]), (rows[1].1["X"], rows[1].1["Y"])), ((0.0, 0.0), (5.0, 0.0)));
    assert_eq!(flag(d, 1, "NoFill"), 1.0, "an open path cannot take a fill");
    assert!(connection_points(d, 1, 1).is_empty());
    assert_eq!(on_page(d, 1).iter().map(|p| (p.0.round(), p.1.round())).collect::<Vec<_>>(), [(4.0, 5.0), (1.0, 1.0)]);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn an_arc_is_a_move_and_an_arc_row_bowed_to_the_left_of_the_way_the_pointer_went() {
    let mut s = blank_session();
    let r = draw(&mut s, "arc", json!([[1, 1], [5, 1]]));
    let d = doc(&s);
    assert_eq!(kinds(d, 1), ["MoveTo", "ArcTo"]);
    let arc = &rows(d, 1)[1].1;
    assert!(near(arc["A"], -0.207_106_781 * 4.0), "{arc:?}");
    // The curve arches over the chord: its height is about a fifth of the chord, with the chord along the bottom.
    assert!(near(r["width"].as_f64().unwrap(), 4.0) && (r["height"].as_f64().unwrap() - 0.828).abs() < 0.01, "{r}");
    let path = on_page(d, 1);
    assert!(path.iter().all(|p| p.1 >= 1.0 - 1.0e-6) && path.iter().any(|p| p.1 > 1.7), "{path:?}");
    assert_eq!(flag(d, 1, "NoFill"), 1.0);
}

#[test]
fn the_pencil_turns_a_stroke_into_lines_and_an_arc_and_the_freeform_tool_into_one_nurbs_row() {
    let mut s = blank_session();
    // A line along the bottom, then half a circle round the right: a line and an arc.
    let mut stroke: Vec<(f64, f64)> = (0..=30).map(|i| (1.0 + 3.0 * f64::from(i) / 30.0, 1.0)).collect();
    stroke.extend((1..=40).map(|i| {
        let a = (-90.0 + 180.0 * f64::from(i) / 40.0_f64).to_radians();
        (4.0 + a.cos(), 2.0 + a.sin())
    }));
    let r = draw(&mut s, "pencil", json!(stroke));
    assert_eq!((r["tool"].as_str(), r["rows"].as_u64()), (Some("pencil"), Some(3)));
    assert_eq!(kinds(doc(&s), 1), ["MoveTo", "LineTo", "ArcTo"]);
    // A smooth wave drawn freehand: a move and one NURBSTo row of degree 3.
    let wave: Vec<(f64, f64)> = (0..120).map(|i| (1.0 + f64::from(i) * 0.05, 6.0 + (f64::from(i) * 0.1).sin())).collect();
    let r = draw(&mut s, "freeform", json!(wave));
    assert_eq!(r["rows"].as_u64(), Some(2));
    let d = doc(&s);
    assert_eq!(kinds(d, 2), ["MoveTo", "NURBSTo"]);
    let section = shape_of(d, 2).sheet.sections.iter().find(|sec| sec.name.as_str() == "Geometry").unwrap();
    let e = section.rows.get(1).unwrap().cells.get(&diacraft_doc::CellName::new("E")).unwrap().value.as_ref().unwrap().text().to_owned();
    assert!(e.starts_with("NURBS(") && e.contains(",3,0,0,"), "the constructor of a composite cubic in shares of the box: {e}");
    // What is drawn stays within the tolerance of the stroke.
    let path = on_page(d, 2);
    let worst = wave.iter().map(|p| path.windows(2).map(|w| seg_distance(*p, w[0], w[1])).fold(f64::INFINITY, f64::min)).fold(0.0, f64::max);
    assert!(worst < 0.1, "the curve is within {worst} of the stroke");
    assert!(near_p(path[0], wave[0]) && near_p(*path.last().unwrap(), wave[119]), "it ends where the stroke does");
}

fn seg_distance(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let t = if l2 == 0.0 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0) };
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

#[test]
fn a_stroke_closed_with_close_ends_on_its_first_point_and_takes_the_fill() {
    let mut s = blank_session();
    let circle: Vec<(f64, f64)> =
        (0..=60).map(|i| (3.0 + 1.5 * (f64::from(i) * 6.0).to_radians().cos(), 3.0 + 1.5 * (f64::from(i) * 6.0).to_radians().sin())).collect();
    // The loop's last point is a hair from its first; `close` puts it on it.
    let mut loose = circle.clone();
    if let Some(last) = loose.last_mut() {
        *last = (circle[0].0 + 0.01, circle[0].1 - 0.01);
    }
    let r = run(&mut s, "shape.draw", json!({"page": 1, "tool": "pencil", "points": loose, "close": true}));
    assert_eq!(r["closed"], json!(true));
    let d = doc(&s);
    assert_eq!(flag(d, 1, "NoFill"), 0.0);
    let path = on_page(d, 1);
    assert!(near_p(path[0], *path.last().unwrap()), "the path ends on its start: {:?} {:?}", path[0], path.last());
    // An open stroke is not closed.
    let r = draw(&mut s, "pencil", json!(&circle[..40]));
    assert_eq!(r["closed"], json!(false));
    assert_eq!(flag(doc(&s), 2, "NoFill"), 1.0);
}

#[test]
fn a_drawing_is_one_undo_step_named_for_the_shape_it_makes_and_an_id_is_never_given_twice() {
    let mut s = blank_session();
    let before = doc(&s).clone();
    let steps = s.history().unwrap().undo_len();
    draw(&mut s, "ellipse", json!([[1, 1], [3, 2]]));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Draw a Shape"));
    let after = doc(&s).clone();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "undo takes the whole shape back");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(doc(&s), &after);
    for (tool, label) in [
        ("rectangle", "Add Rectangle"),
        ("line", "Add 1-D Shape"),
        ("arc", "Add 1-D Shape"),
        ("pencil", "Add 1-D Shape"),
        ("freeform", "Add 1-D Shape"),
    ] {
        draw(&mut s, tool, json!([[1, 1], [3, 2]]));
        assert_eq!(s.history().unwrap().next_undo_label(), Some(label), "{tool}");
    }
    // The ids of shapes that went are not given again.
    let last = id_of(&draw(&mut s, "line", json!([[1, 5], [3, 5]])));
    run(&mut s, "shape.delete", json!({"ids": [last]}));
    assert_eq!(id_of(&draw(&mut s, "line", json!([[1, 6], [3, 6]]))), last + 1);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_drawn_line_answers_add_1_d_shape_a_rectangle_add_rectangle_and_an_ellipse_draw_a_shape() {
    let mut s = blank_session();
    for (tool, label) in [("line", "Add 1-D Shape"), ("rectangle", "Add Rectangle"), ("ellipse", "Draw a Shape")] {
        draw(&mut s, tool, json!([[1, 1], [3, 2]]));
        assert_eq!(run(&mut s, "edit.undo", json!({}))["label"], label, "{tool}");
    }
    // A stroke of two segments is a shape with a box: its step keeps the command's own name.
    let mut stroke: Vec<(f64, f64)> = (0..=20).map(|i| (1.0 + f64::from(i) * 0.1, 1.0)).collect();
    stroke.extend((1..=20).map(|i| (3.0, 1.0 + f64::from(i) * 0.1)));
    draw(&mut s, "pencil", json!(stroke));
    assert_eq!(run(&mut s, "edit.undo", json!({}))["label"], "Draw a Shape");
}

#[test]
fn lengths_are_paper_inches_whatever_the_pages_scale() {
    use diacraft_doc::{CellEdit, Value, WriteOrigin};
    let mut s = blank_session();
    // Two drawing units to a paper inch.
    s.edit("scale", |d| {
        d.write_cell(&SheetRef::Page(1), &CellAddr::direct("DrawingScale"), CellEdit::Value(Value::from_text("2")), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Failed { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
    let r = draw(&mut s, "rectangle", json!([[1, 1], [3, 2]]));
    assert_eq!((r["width"].as_f64(), r["height"].as_f64()), (Some(2.0), Some(1.0)), "the answer is in inches");
    assert!(near(num(doc(&s), 1, "Width"), 4.0) && near(num(doc(&s), 1, "PinX"), 4.0), "the cells hold drawing units");
}

#[test]
fn a_drawing_that_cannot_be_made_is_refused_in_words_and_changes_nothing() {
    let many: Vec<[f64; 2]> = (0..5_001).map(|i| [f64::from(i) * 0.001, 0.0]).collect();
    let cases: Vec<(Json, &str)> = vec![
        (json!({"page": 1, "tool": "brush", "points": [[0, 0], [1, 1]]}), "no tool `brush`"),
        (json!({"page": 1, "tool": "line"}), "`points` must be an array"),
        (json!({"page": 1, "tool": "line", "points": "x"}), "`points` must be an array"),
        (json!({"page": 1, "tool": "line", "points": [[0, 0], [1]]}), "pair of numbers"),
        (json!({"page": 1, "tool": "line", "points": [[0, 0], ["a", 1]]}), "pair of numbers"),
        (json!({"page": 1, "tool": "line", "points": [[0, 0], 5]}), "pair of numbers"),
        (json!({"page": 1, "tool": "line", "points": [[0, 0]]}), "at least two points"),
        (json!({"page": 1, "tool": "line", "points": []}), "at least two points"),
        (json!({"page": 1, "tool": "pencil", "points": many}), "at most 5000 points"),
        (json!({"page": 1, "tool": "line", "points": [[0, 0], [1.0e9, 1]]}), "within"),
        (json!({"page": 1, "tool": "rectangle", "points": [[1, 1], [1, 1]]}), "drag out a rectangle"),
        (json!({"page": 1, "tool": "line", "points": [[1, 1], [1, 1]]}), "drag out a line"),
        (json!({"page": 1, "tool": "pencil", "points": [[1, 1], [3, 1]], "tolerance": 0}), "`tolerance`"),
        (json!({"page": 1, "tool": "freeform", "points": [[1, 1], [3, 1]], "smoothing": 2}), "`smoothing`"),
        (json!({"page": 1, "tool": "line", "points": [[0, 0], [1, 1]], "shift": "yes"}), "`shift` must be true or false"),
        (json!({"page": 1, "tool": "line", "points": [[0, 0], [1, 1]], "close": 1}), "`close` must be true or false"),
        (json!({"page": 1, "tool": "line", "points": [[0, 0], [1, 1]], "close": true}), "`close` closes the stroke of the pencil"),
        (json!({"page": 1, "tool": "rectangle", "points": [[0, 0], [1, 1]], "continue": 1}), "`continue` goes on"),
        (json!({"page": 99, "tool": "line", "points": [[0, 0], [1, 1]]}), "no page 99"),
        (json!({"tool": "line", "points": [[0, 0], [1, 1]]}), "missing `page`"),
        (json!({"page": 1, "points": [[0, 0], [1, 1]]}), "missing `tool`"),
        (json!({"page": 1, "tool": "line", "points": [[0, 0], [1, 1]], "continue": 7}), "no shape 7"),
    ];
    for (params, needle) in cases {
        let mut s = blank_session();
        let before = snapshot(&s);
        let e = s.execute("shape.draw", &params).unwrap_err();
        assert!(bad_params_msg(&e).contains(needle), "{}: {e}", params.to_string().chars().take(80).collect::<String>());
        assert_eq!(snapshot(&s), before, "{needle}: nothing changed");
    }
    // A session with no document.
    let mut empty = Session::isolated();
    assert!(matches!(
        empty.execute("shape.draw", &json!({"page": 1, "tool": "line", "points": [[0, 0], [1, 1]]})),
        Err(EngineError::Disabled { .. })
    ));
}

#[test]
fn a_drawn_shape_follows_the_pages_theme_and_a_page_with_auto_size_grows_to_take_it_in() {
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let style = diacraft_engine::theme::theme_style_id(doc(&s)).unwrap();
    let steps = s.history().unwrap().undo_len();
    draw(&mut s, "rectangle", json!([[1, 1], [3, 2]]));
    draw(&mut s, "line", json!([[4, 1], [6, 2]]));
    for id in [1, 2] {
        let links = shape_of(doc(&s), id).sheet.links;
        assert_eq!((links.line, links.fill, links.text), (Some(style), Some(style), Some(style)), "Shape {id} follows the theme");
    }
    assert_eq!(s.history().unwrap().undo_len(), steps + 2, "in the same undo step as the drawing");
    let mut grown = blank_session();
    run(&mut grown, "page.auto_size", json!({"on": true}));
    let before = num_of_page(&grown, "PageWidth");
    draw(&mut grown, "rectangle", json!([[1, 1], [before + 5.0, 3]]));
    assert!(num_of_page(&grown, "PageWidth") > before, "the page grew to take the shape in");
}

fn num_of_page(s: &Session, cell: &str) -> f64 {
    let d = doc(s);
    Resolver::new(d)
        .resolve(&SheetRef::Page(1), &CellAddr::direct(cell))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        .unwrap()
}

// ---- carrying a path on ----------------------------------------------------------------------------------------------------------

fn cont(s: &mut Session, id: u32, tool: &str, points: Json) -> Json {
    run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": points, "continue": id}))
}

#[test]
fn a_line_goes_on_from_the_end_vertex_of_a_path_as_one_shape_and_the_stroke_is_tied_to_the_vertex() {
    let mut s = blank_session();
    draw(&mut s, "line", json!([[1, 1], [3, 1]]));
    // The new stroke begins a hair from the vertex: it is taken to begin on it. The box grows up and to the right.
    let r = cont(&mut s, 1, "line", json!([[3.02, 1.01], [3, 4]]));
    assert_eq!((r["id"].as_u64(), r["rows"].as_u64(), r["continued"].as_bool()), (Some(1), Some(3), Some(true)));
    assert_eq!((r["width"].as_f64(), r["height"].as_f64()), (Some(2.0), Some(3.0)));
    let d = doc(&s);
    assert_eq!(kinds(d, 1), ["MoveTo", "LineTo", "LineTo"]);
    let path = on_page(d, 1);
    assert!(near_p(path[0], (1.0, 1.0)) && near_p(path[1], (3.0, 1.0)) && near_p(path[2], (3.0, 4.0)), "{path:?}");
    assert_eq!(d.page(1).unwrap().shapes.len(), 1, "one shape");
    assert_eq!(flag(d, 1, "NoFill"), 1.0, "still open");
    // One undo step takes the segment back, as Ctrl+Z removes segments in reverse order.
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Draw a Shape"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(kinds(doc(&s), 1), ["MoveTo", "LineTo"]);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn tools_are_mixed_in_one_shape_and_a_path_goes_on_down_and_to_the_left_of_where_it_began() {
    let mut s = blank_session();
    draw(&mut s, "line", json!([[4, 4], [6, 4]]));
    cont(&mut s, 1, "arc", json!([[6, 4], [6, 6]]));
    let wave: Vec<(f64, f64)> = (0..40).map(|i| (6.0 - f64::from(i) * 0.1, 6.0 + (f64::from(i) * 0.3).sin() * 0.3)).collect();
    cont(&mut s, 1, "freeform", json!(wave));
    // The pencil's stroke goes on from where the curve ended.
    let from = *on_page(doc(&s), 1).last().unwrap();
    let stroke: Vec<(f64, f64)> = (0..=20).map(|i| (from.0 - f64::from(i) * 0.05, from.1 - f64::from(i) * 0.1)).collect();
    cont(&mut s, 1, "pencil", json!(stroke));
    let d = doc(&s);
    assert_eq!(kinds(d, 1), ["MoveTo", "LineTo", "ArcTo", "NURBSTo", "LineTo"]);
    let path = on_page(d, 1);
    assert!(near_p(path[0], (4.0, 4.0)), "what was drawn first has not moved: {:?}", path[0]);
    let end = *path.last().unwrap();
    assert!(near_p(end, stroke[20]), "{end:?}");
    // The box holds the whole path.
    let (w, h) = (num(d, 1, "Width"), num(d, 1, "Height"));
    assert!(w >= 4.0 && h >= 2.0, "{w} by {h}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn going_on_from_a_shape_that_is_turned_leaves_what_was_drawn_where_it_was_on_the_page() {
    let mut s = blank_session();
    draw(&mut s, "line", json!([[2, 2], [4, 2]]));
    run(&mut s, "shape.rotate", json!({"ids": [1], "by": 30}));
    let before = on_page(doc(&s), 1);
    let end = *before.last().unwrap();
    cont(&mut s, 1, "line", json!([[end.0, end.1], [end.0 + 1.0, end.1 + 2.0]]));
    let after = on_page(doc(&s), 1);
    assert_eq!(after.len(), 3);
    assert!(near_p(after[0], before[0]) && near_p(after[1], before[1]), "{before:?} then {after:?}");
    assert!(near_p(after[2], (end.0 + 1.0, end.1 + 2.0)), "{after:?}");
    assert!(near(num(doc(&s), 1, "Angle"), 30.0_f64.to_radians()), "the shape keeps its turn");
    // A shape that is flipped: an arc goes on bowed the way it was asked on the page.
    let mut m = blank_session();
    draw(&mut m, "line", json!([[2, 2], [4, 2]]));
    run(&mut m, "shape.flip", json!({"ids": [1], "axis": "horizontal"}));
    let before = on_page(doc(&m), 1);
    let end = *before.last().unwrap();
    cont(&mut m, 1, "arc", json!([[end.0, end.1], [end.0, end.1 + 2.0]]));
    let after = on_page(doc(&m), 1);
    assert!(near_p(after[0], before[0]) && near_p(after[1], before[1]), "{before:?} then {after:?}");
    let upright_arc = {
        let mut u = blank_session();
        draw(&mut u, "line", json!([[2, 2], [4, 2]]));
        cont(&mut u, 1, "arc", json!([[4, 2], [4, 4]]));
        on_page(doc(&u), 1)
    };
    // The arc part, relative to its own chord: the same side whether the shape was flipped or not (a flip of the line along its own axis changes nothing the arc has to follow).
    let side = |p: &[(f64, f64)]| {
        let (a, b) = (p[p.len() - 20], *p.last().unwrap());
        let mid = p[p.len() - 10];
        (b.0 - a.0) * (mid.1 - a.1) - (b.1 - a.1) * (mid.0 - a.0) > 0.0
    };
    assert_eq!(side(&after), side(&upright_arc), "the bow is on the same side of the chord");
}

#[test]
fn a_path_that_goes_on_to_its_first_vertex_closes_and_takes_the_fill_and_close_does_it_whatever_the_end() {
    let mut s = blank_session();
    draw(&mut s, "line", json!([[1, 1], [4, 1]]));
    cont(&mut s, 1, "line", json!([[4, 1], [4, 3]]));
    // The last end is let go a hair from the first vertex: with `close` it is on it.
    let r = run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[4, 3], [1.02, 1.01]], "continue": 1, "close": true}));
    assert_eq!((r["closed"].as_bool(), r["rows"].as_u64()), (Some(true), Some(4)));
    let d = doc(&s);
    assert_eq!(flag(d, 1, "NoFill"), 0.0, "a closed shape is filled");
    let path = on_page(d, 1);
    assert!(near_p(path[0], *path.last().unwrap()), "{path:?}");
    // A closed path has no end to go on from.
    let e = s.execute("shape.draw", &json!({"page": 1, "tool": "line", "points": [[1, 1], [0, 0]], "continue": 1})).unwrap_err();
    assert!(e.to_string().contains("is closed"), "{e}");
    // `shape.close` on an open path of two segments makes the triangle.
    let mut t = blank_session();
    draw(&mut t, "line", json!([[1, 1], [4, 1]]));
    cont(&mut t, 1, "line", json!([[4, 1], [4, 3]]));
    let r = run(&mut t, "shape.close", json!({"id": 1}));
    assert_eq!((r["closed"].as_bool(), r["rows"].as_u64()), (Some(true), Some(4)));
    assert_eq!(flag(doc(&t), 1, "NoFill"), 0.0);
    assert_eq!(t.history().unwrap().next_undo_label(), Some("Close shape"));
    let e = t.execute("shape.close", &json!({"id": 1})).unwrap_err();
    assert!(e.to_string().contains("closed"), "{e}");
}

#[test]
fn a_path_is_not_carried_on_for_a_shape_that_has_no_end_vertex_to_go_on_from() {
    let mut s = blank_session();
    draw(&mut s, "rectangle", json!([[1, 1], [3, 3]]));
    draw(&mut s, "ellipse", json!([[5, 1], [7, 3]]));
    let dropped = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3, "y": 6})));
    let line = id_of(&draw(&mut s, "line", json!([[1, 8], [3, 8]])));
    let grouped = {
        let other = id_of(&draw(&mut s, "line", json!([[5, 8], [7, 8]])));
        run(&mut s, "shape.group", json!({"ids": [line, other]}));
        other
    };
    for (id, needle) in [(1, "is closed"), (2, "ellipse has no end vertex"), (dropped, "instance of a master"), (grouped, "is in a group")] {
        let before = snapshot(&s);
        let e = s.execute("shape.draw", &json!({"page": 1, "tool": "line", "points": [[0, 0], [1, 1]], "continue": id})).unwrap_err();
        assert!(e.to_string().contains(needle), "shape {id}: {e}");
        assert_eq!(snapshot(&s), before, "shape {id}: nothing changed");
    }
    // Shape.close needs an open path too.
    let e = s.execute("shape.close", &json!({"id": 2})).unwrap_err();
    assert!(e.to_string().contains("ellipse has no end vertex"), "{e}");
    // A shape of two paths (a Combine result) is refused.
    let a = id_of(&draw(&mut s, "rectangle", json!([[10, 1], [12, 3]])));
    let b = id_of(&draw(&mut s, "rectangle", json!([[11, 2], [13, 4]])));
    run(&mut s, "shape.combine", json!({"ids": [a, b]}));
    let combined = doc(&s).page(1).unwrap().shapes.iter().map(|sh| sh.id).max().unwrap();
    let e = s.execute("shape.close", &json!({"id": combined})).unwrap_err();
    assert!(e.to_string().contains("paths") || e.to_string().contains("closed"), "{e}");
}

// ---- a drawn line, arc or stroke is one-dimensional ----------------------------------------------

/// Inches to a millimetre: the vectors are in millimetres, the commands take paper inches.
const MM: f64 = 1.0 / 25.4;

fn mm(x: f64, y: f64) -> [f64; 2] {
    [x * MM, y * MM]
}

/// The formula of a cell of row `row` (its `IX`) of the first `Geometry` section, as the shape holds it itself.
fn formula_of_row(d: &Document, id: u32, row: u32, cell: &str) -> Option<String> {
    let section = shape_of(d, id).sheet.sections.iter().find(|s| s.name.as_str() == "Geometry")?;
    let found = section.rows.iter().find(|r| r.ix == Some(row))?;
    found.cells.get(&diacraft_doc::CellName::new(cell))?.formula.text().map(str::to_owned)
}

/// The formula the shape holds itself in the cell, `None` for a value.
fn formula(d: &Document, id: u32, cell: &str) -> Option<String> {
    local(d, id, cell).and_then(|(formula, _)| formula)
}

/// A cell of shape `id`, in millimetres.
fn in_mm(d: &Document, id: u32, cell: &str) -> f64 {
    num_of(d, id, cell) / MM
}

fn close_to(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-3
}

const END_CELLS: [&str; 4] = ["BeginX", "BeginY", "EndX", "EndY"];

/// The frame cells of a 1-D shape and the formulas they hold.
const FRAME_FORMULAS: [(&str, &str); 5] = [
    ("PinX", "(BeginX+EndX)/2"),
    ("PinY", "(BeginY+EndY)/2"),
    ("Width", "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"),
    ("Angle", "ATAN2(EndY-BeginY,EndX-BeginX)"),
    ("LocPinX", "Width*0.5"),
];

#[test]
fn d1d_v1_a_line_drawn_at_a_slant_is_a_one_dimensional_shape_with_the_frame_of_its_ends() {
    let mut s = blank_session();
    let before = doc(&s).clone();
    let r = draw(&mut s, "line", json!([mm(50.0, 80.0), mm(130.0, 140.0)]));
    assert!(close_to(r["width"].as_f64().unwrap() / MM, 100.0) && r["height"].as_f64() == Some(0.0), "{r}");
    let d = doc(&s);
    assert_eq!((shape_of(d, 1).master, shape_of(d, 1).master_shape), (None, None));
    for (name, want) in [("BeginX", 50.0), ("BeginY", 80.0), ("EndX", 130.0), ("EndY", 140.0), ("PinX", 90.0), ("PinY", 110.0), ("Width", 100.0)] {
        assert!(close_to(in_mm(d, 1, name), want), "{name}: {} for {want}", in_mm(d, 1, name));
    }
    assert!(close_to(num_of(d, 1, "Angle").to_degrees(), 36.8699));
    for (name, text) in FRAME_FORMULAS {
        assert_eq!(formula(d, 1, name).as_deref(), Some(text), "{name}");
    }
    assert_eq!(formula(d, 1, "LocPinY").as_deref(), Some("Height*0.5"));
    for name in END_CELLS.iter().chain(&["Height", "FlipX", "FlipY", "ResizeMode"]) {
        assert_eq!(formula(d, 1, name), None, "{name} is a value");
        assert!(local(d, 1, name).is_some(), "{name} is there");
    }
    for name in ["Height", "FlipX", "FlipY", "ResizeMode"] {
        assert_eq!(num_of(d, 1, name), 0.0, "{name}");
    }
    for name in ["ObjType", "TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight", "TxtLocPinX", "TxtLocPinY", "TxtAngle"] {
        assert_eq!(local(d, 1, name), None, "no {name}");
    }
    assert!(!shape_of(d, 1).sheet.sections.iter().any(|s| s.name.as_str() == "Connection"));
    assert_eq!(kinds(d, 1), ["MoveTo", "LineTo"]);
    assert_eq!(flag(d, 1, "NoFill"), 1.0);
    assert_eq!(formula_of_row(d, 1, 1, "X").as_deref(), Some("Width*0"));
    assert_eq!(formula_of_row(d, 1, 2, "X").as_deref(), Some("Width*1"));
    assert_eq!((formula_of_row(d, 1, 1, "Y"), formula_of_row(d, 1, 2, "Y")), (None, None), "the line's Y is the value 0");
    let rows = rows(d, 1);
    assert_eq!((rows[0].1["Y"], rows[1].1["Y"]), (0.0, 0.0));
    assert!(close_to(rows[1].1["X"] / MM, 100.0));
    let path = on_page(d, 1);
    assert!(near_p(path[0], (50.0 * MM, 80.0 * MM)) && near_p(*path.last().unwrap(), (130.0 * MM, 140.0 * MM)), "{path:?}");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Add 1-D Shape"));
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one Undo takes the line away");
}

#[test]
fn d1d_v2_an_arc_is_one_dimensional_its_height_the_bow_and_its_chord_its_x_axis_both_ways() {
    // Left to right the arc arches over; right to left it is the same shape turned half round, arching under.
    for (from, to, angle, peak) in [((50.0, 80.0), (150.0, 80.0), 0.0, 100.7107), ((150.0, 80.0), (50.0, 80.0), 180.0, 59.2893)] {
        let mut s = blank_session();
        draw(&mut s, "arc", json!([mm(from.0, from.1), mm(to.0, to.1)]));
        let d = doc(&s);
        for (name, want) in
            [("BeginX", from.0), ("BeginY", from.1), ("EndX", to.0), ("EndY", to.1), ("PinX", 100.0), ("PinY", 80.0), ("Width", 100.0)]
        {
            assert!(close_to(in_mm(d, 1, name), want), "{name}: {} for {want}", in_mm(d, 1, name));
        }
        assert!(close_to(num_of(d, 1, "Angle").to_degrees(), angle), "{}", num_of(d, 1, "Angle").to_degrees());
        assert!(close_to(in_mm(d, 1, "Height"), 20.7107), "{}", in_mm(d, 1, "Height"));
        assert_eq!(formula(d, 1, "Height"), None, "Height is a value");
        assert_eq!(formula(d, 1, "LocPinY").as_deref(), Some("Height*0"));
        assert_eq!(kinds(d, 1), ["MoveTo", "ArcTo"]);
        for (row, x) in [(1, "Width*0"), (2, "Width*1")] {
            assert_eq!(formula_of_row(d, 1, row, "X").as_deref(), Some(x));
            assert_eq!(formula_of_row(d, 1, row, "Y").as_deref(), Some("Height*0"));
        }
        assert!(close_to(rows(d, 1)[1].1["A"] / MM, -20.7107));
        let path = on_page(d, 1);
        let far = path.iter().map(|p| p.1 / MM).fold(80.0_f64, |m, y| if (y - 80.0).abs() > (m - 80.0).abs() { y } else { m });
        assert!((far - peak).abs() < 0.05, "the curve reaches y {far}, not {peak}");
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn d1d_v3_a_pencil_stroke_of_one_segment_is_one_dimensional_and_one_of_two_has_a_box() {
    // A straight stroke: one line, level.
    let mut s = blank_session();
    let straight: Vec<[f64; 2]> = (0..=20).map(|i| mm(50.0 + 5.0 * f64::from(i), 60.0)).collect();
    draw(&mut s, "pencil", json!(straight));
    let d = doc(&s);
    assert_eq!(kinds(d, 1), ["MoveTo", "LineTo"]);
    assert!(close_to(in_mm(d, 1, "BeginX"), 50.0) && close_to(in_mm(d, 1, "EndX"), 150.0) && close_to(in_mm(d, 1, "Width"), 100.0));
    assert!(close_to(num_of(d, 1, "Angle"), 0.0) && num_of(d, 1, "Height") == 0.0);
    assert_eq!(formula(d, 1, "LocPinY").as_deref(), Some("Height*0.5"));
    // Along the circle through (50, 40), (100, 60) and (150, 40): one arc, 20 mm high above its chord.
    let (centre_y, radius) = (-12.5_f64, 72.5_f64);
    let (from, to) = (52.5_f64.atan2(-50.0), 52.5_f64.atan2(50.0));
    let arc: Vec<[f64; 2]> = (0..=40)
        .map(|i| {
            let a = from + (to - from) * f64::from(i) / 40.0;
            mm(100.0 + radius * a.cos(), centre_y + radius * a.sin())
        })
        .collect();
    draw(&mut s, "pencil", json!(arc));
    let d = doc(&s);
    assert_eq!(kinds(d, 2), ["MoveTo", "ArcTo"]);
    assert!(close_to(in_mm(d, 2, "BeginX"), 50.0) && close_to(in_mm(d, 2, "EndX"), 150.0));
    assert!(close_to(in_mm(d, 2, "BeginY"), 40.0) && close_to(in_mm(d, 2, "EndY"), 40.0));
    assert!((in_mm(d, 2, "Height") - 20.0).abs() < 0.5, "{}", in_mm(d, 2, "Height"));
    assert_eq!(formula(d, 2, "LocPinY").as_deref(), Some("Height*0"));
    // A stroke that turns a corner is two segments: a shape with a box, as before.
    let mut corner: Vec<[f64; 2]> = (0..=10).map(|i| mm(50.0 + 5.0 * f64::from(i), 120.0)).collect();
    corner.extend((1..=10).map(|i| mm(100.0, 120.0 + 4.0 * f64::from(i))));
    draw(&mut s, "pencil", json!(corner));
    let d = doc(&s);
    assert_eq!(kinds(d, 3), ["MoveTo", "LineTo", "LineTo"]);
    for name in END_CELLS {
        assert_eq!(local(d, 3, name), None, "{name}");
    }
    assert!(close_to(in_mm(d, 3, "Width"), 50.0) && close_to(in_mm(d, 3, "Height"), 40.0));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_rectangle_an_ellipse_and_a_closed_stroke_of_the_pencil_or_the_freeform_tool_are_shapes_with_a_box() {
    let mut s = blank_session();
    draw(&mut s, "rectangle", json!([[1, 1], [3, 2]]));
    draw(&mut s, "ellipse", json!([[4, 1], [6, 2]]));
    let circle: Vec<(f64, f64)> =
        (0..=60).map(|i| (5.0 + (f64::from(i) * 6.0).to_radians().cos(), 5.0 + (f64::from(i) * 6.0).to_radians().sin())).collect();
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "freeform", "points": circle, "close": true}));
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "pencil", "points": circle, "close": true}));
    for id in 1..=4 {
        for name in END_CELLS {
            assert_eq!(local(doc(&s), id, name), None, "shape {id} holds no {name}");
        }
    }
}

/// Which of the shape's ends are glued: the `FromCell` of each `Connect` row it holds.
fn glued_from(d: &Document, id: u32) -> Vec<String> {
    d.page(1).unwrap().connects.iter().filter(|c| c.from_sheet == id).filter_map(|c| c.from_cell.as_deref().map(str::to_owned)).collect()
}

#[test]
fn d1d_v5_drawing_on_from_the_end_of_a_line_makes_a_shape_with_a_box_and_one_undo_gives_the_line_back() {
    let mut s = blank_session();
    draw(&mut s, "line", json!([mm(50.0, 80.0), mm(100.0, 80.0)]));
    let line = doc(&s).clone();
    cont(&mut s, 1, "line", json!([mm(100.0, 80.0), mm(100.0, 120.0)]));
    let d = doc(&s);
    for name in END_CELLS {
        assert_eq!(local(d, 1, name), None, "the 1-D Endpoints section is gone: {name}");
    }
    assert!(close_to(num0(d, 1, "Angle"), 0.0));
    for (name, want) in [("Width", 50.0), ("Height", 40.0), ("PinX", 75.0), ("PinY", 100.0)] {
        assert!(close_to(in_mm(d, 1, name), want), "{name}: {}", in_mm(d, 1, name));
    }
    assert_eq!((formula(d, 1, "PinX"), formula(d, 1, "Width"), formula(d, 1, "Angle")), (None, None, None), "values");
    assert_eq!(formula(d, 1, "LocPinX").as_deref(), Some("Width*0.5"));
    assert_eq!(formula(d, 1, "LocPinY").as_deref(), Some("Height*0.5"));
    assert_eq!(kinds(d, 1), ["MoveTo", "LineTo", "LineTo"]);
    let rows = rows(d, 1);
    for (i, want) in [(0, (0.0, 0.0)), (1, (50.0, 0.0)), (2, (50.0, 40.0))] {
        assert!(close_to(rows[i].1["X"] / MM, want.0) && close_to(rows[i].1["Y"] / MM, want.1), "row {i}: {:?}", rows[i].1);
    }
    assert_eq!(formula_of_row(d, 1, 2, "X").as_deref(), Some("Width"), "shares of the box, as a drawn path writes them");
    assert_eq!(flag(d, 1, "NoFill"), 1.0);
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &line, "one Undo gives back the line with its formulas");
}

#[test]
fn d1d_v5_the_box_of_a_slanted_line_that_goes_on_keeps_its_angle_and_closing_it_fills_it() {
    let mut s = blank_session();
    draw(&mut s, "line", json!([mm(50.0, 80.0), mm(90.0, 110.0)]));
    cont(&mut s, 1, "line", json!([mm(90.0, 110.0), mm(130.0, 110.0)]));
    let d = doc(&s);
    assert!(close_to(num_of(d, 1, "Angle").to_degrees(), 36.8699), "the box keeps the line's angle");
    for (name, want) in [("Width", 82.0), ("Height", 24.0), ("PinX", 90.0), ("PinY", 95.0)] {
        assert!(close_to(in_mm(d, 1, name), want), "{name}: {}", in_mm(d, 1, name));
    }
    let path = on_page(d, 1);
    for (got, want) in path.iter().zip([(50.0, 80.0), (90.0, 110.0), (130.0, 110.0)]) {
        assert!(near_p(*got, (want.0 * MM, want.1 * MM)), "nothing drawn moved: {path:?}");
    }
    // A stroke let go over the first vertex closes the path, and it takes the fill.
    let r = run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [mm(130.0, 110.0), mm(50.0, 80.0)], "continue": 1, "close": true}));
    assert_eq!(r["closed"], json!(true));
    assert_eq!(flag(doc(&s), 1, "NoFill"), 0.0);
    // `shape.close` on a line makes it a shape with a box too.
    draw(&mut s, "line", json!([mm(20.0, 20.0), mm(60.0, 20.0)]));
    run(&mut s, "shape.close", json!({"id": 2}));
    assert_eq!(local(doc(&s), 2, "BeginX"), None);
    assert_eq!(flag(doc(&s), 2, "NoFill"), 0.0);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn going_on_from_a_glued_line_takes_its_glue_away_and_one_undo_gives_it_back() {
    let mut s = blank_session();
    let rectangle = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6, "y": 6})));
    let line = id_of(&draw(&mut s, "line", json!([[1, 3], [3, 3]])));
    run(&mut s, "connector.reconnect", json!({"id": line, "end": "end", "target": {"id": rectangle}}));
    let glued = doc(&s).clone();
    assert!(!glued_from(&glued, line).is_empty(), "the end is glued");
    let end = (num_of(&glued, line, "EndX"), num_of(&glued, line, "EndY"));
    cont(&mut s, line, "line", json!([[end.0, end.1], [end.0, end.1 - 2.0]]));
    let d = doc(&s);
    assert!(glued_from(d, line).is_empty(), "the Connect rows are gone with the ends");
    for name in END_CELLS.iter().chain(&["BegTrigger", "EndTrigger"]) {
        assert_eq!(local(d, line, name), None, "{name}");
    }
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &glued, "one Undo gives back the line with its glue");
}

#[test]
fn d1d_v9_a_line_with_a_box_stays_one_it_flips_as_one_and_going_on_leaves_it_one() {
    // A shape with a box and one segment, as an earlier DiaCraft drew a line: made here by deleting a vertex of a path of two.
    let mut s = blank_session();
    draw(&mut s, "line", json!([mm(50.0, 80.0), mm(150.0, 80.0)]));
    cont(&mut s, 1, "line", json!([mm(150.0, 80.0), mm(150.0, 100.0)]));
    run(&mut s, "shape.vertex_delete", json!({"id": 1, "section": 0, "row": 3}));
    assert_eq!(kinds(doc(&s), 1), ["MoveTo", "LineTo"]);
    assert_eq!(local(doc(&s), 1, "BeginX"), None, "a shape with a box that Delete Vertex leaves with one segment stays one");
    let dir = Dir::new();
    let path = dir.path("old.diacraft");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut again = opened(&path);
    assert_eq!(local(doc(&again), 1, "BeginX"), None, "opening converts nothing");
    run(&mut again, "shape.flip", json!({"ids": [1], "axis": "horizontal"}));
    assert_eq!(num0(doc(&again), 1, "FlipX"), 1.0, "it flips as a shape with a box does");
    let end = *on_page(doc(&again), 1).last().unwrap();
    cont(&mut again, 1, "line", json!([[end.0, end.1], [end.0, end.1 + 1.0]]));
    assert_eq!(local(doc(&again), 1, "BeginX"), None);
    assert_eq!(kinds(doc(&again), 1), ["MoveTo", "LineTo", "LineTo"]);
    assert_eq!(check_session(&again), Ok(()));
}

// ---- the OpenDocument form ------------------------------------------------------------------------

/// The `content.xml` of the drawing of `s` saved as an `.odg`, and the file's path.
fn saved_as_odg(s: &mut Session, dir: &Dir) -> (String, String) {
    let path = dir.path("drawn.odg");
    run(s, "file.save_as", json!({"path": path}));
    (crate::odg_build::content_of(&std::fs::read(&path).unwrap()), path)
}

/// A length attribute of a start tag, in millimetres.
fn attribute_mm(tag: &str, name: &str) -> f64 {
    let from = tag.find(&format!(" {name}=\"")).unwrap_or_else(|| panic!("no {name}: {tag}")) + name.len() + 3;
    let text = &tag[from..from + tag[from..].find('"').unwrap()];
    let unit_at = text.find(|c: char| c.is_ascii_alphabetic()).unwrap();
    let number: f64 = text[..unit_at].parse().unwrap();
    match &text[unit_at..] {
        "cm" => number * 10.0,
        "mm" => number,
        "in" => number * 25.4,
        "pt" => number * 25.4 / 72.0,
        other => panic!("a unit {other} in {tag}"),
    }
}

#[test]
fn v155_a_slanted_drawn_line_is_written_to_an_odg_as_a_draw_line_and_reads_back_as_drawn() {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 297.0 * MM, "height": 210.0 * MM}));
    draw(&mut s, "line", json!([mm(50.0, 80.0), mm(130.0, 140.0)]));
    let dir = Dir::new();
    let (content, path) = saved_as_odg(&mut s, &dir);
    assert_eq!(content.matches("<draw:line ").count(), 1, "{content}");
    assert!(!content.contains("<draw:custom-shape") && !content.contains("<draw:polyline"), "{content}");
    let from = content.find("<draw:line ").unwrap();
    let tag = &content[from..from + content[from..].find('>').unwrap()];
    for (name, want) in [("svg:x1", 50.0), ("svg:y1", 130.0), ("svg:x2", 130.0), ("svg:y2", 70.0)] {
        assert!((attribute_mm(tag, name) - want).abs() < 0.01, "{name}: {tag}");
    }
    let again = opened(&path);
    let d = doc(&again);
    let id = d.pages.get(0).unwrap().shapes.iter().next().unwrap().id;
    for (name, want) in [("BeginX", 50.0), ("BeginY", 80.0), ("EndX", 130.0), ("EndY", 140.0), ("PinX", 90.0), ("PinY", 110.0), ("Width", 100.0)] {
        assert!(close_to(in_mm(d, id, name), want), "{name}: {}", in_mm(d, id, name));
    }
    for (name, text) in FRAME_FORMULAS {
        assert_eq!(formula(d, id, name).as_deref(), Some(text), "{name}");
    }
    assert_eq!(formula(d, id, "LocPinY").as_deref(), Some("Height*0.5"));
    assert_eq!(formula_of_row(d, id, 1, "X").as_deref(), Some("Width*0"));
    assert_eq!(formula_of_row(d, id, 2, "X").as_deref(), Some("Width*1"));
    assert_eq!(flag(d, id, "NoFill"), 1.0);
    for name in ["TxtPinX", "TxtWidth"] {
        assert_eq!(local(d, id, name), None, "no {name}");
    }
}

#[test]
fn an_arc_saved_as_an_odg_reads_back_with_its_chord_at_the_same_share_of_its_height() {
    // The Arc tool's curve lies above its chord; this pencil stroke's curve lies below it.
    for (tool, points, share) in
        [("arc", json!([mm(50.0, 80.0), mm(130.0, 140.0)]), "Height*0"), ("pencil", json!([[8, 1], [9, 1.5], [9.5, 3]]), "Height*1")]
    {
        let mut s = blank_session();
        draw(&mut s, tool, points);
        assert_eq!(formula(doc(&s), 1, "LocPinY").as_deref(), Some(share), "{tool}");
        let height = in_mm(doc(&s), 1, "Height");
        let dir = Dir::new();
        let (_, path) = saved_as_odg(&mut s, &dir);
        let again = opened(&path);
        let d = doc(&again);
        let id = d.pages.get(0).unwrap().shapes.iter().next().unwrap().id;
        assert_eq!(formula(d, id, "LocPinY").as_deref(), Some(share), "{tool}");
        assert!(close_to(in_mm(d, id, "Height"), height), "{tool}: {}", in_mm(d, id, "Height"));
        for (name, text) in FRAME_FORMULAS {
            assert_eq!(formula(d, id, name).as_deref(), Some(text), "{tool}: {name}");
        }
    }
}

/// A new drawing whose page is A4 landscape, 210 mm high: the y of the OpenDocument file is 210 mm less the y up the page.
fn a4_landscape() -> Session {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 297.0 * MM, "height": 210.0 * MM}));
    s
}

/// The start tag of the one `element` in `content`.
fn tag_of<'a>(content: &'a str, element: &str) -> &'a str {
    assert_eq!(content.matches(&format!("<{element} ")).count(), 1, "one <{element}>: {content}");
    let from = content.find(&format!("<{element} ")).unwrap();
    &content[from..from + content[from..].find('>').unwrap()]
}

/// The text of an attribute of a start tag.
fn attribute<'a>(tag: &'a str, name: &str) -> &'a str {
    let from = tag.find(&format!(" {name}=\"")).unwrap_or_else(|| panic!("no {name}: {tag}")) + name.len() + 3;
    &tag[from..from + tag[from..].find('"').unwrap()]
}

/// What a `draw:path` draws, in millimetres from the page's top left (each curve of its `svg:d` sampled), and how many curves it holds.
fn path_on_page(tag: &str) -> (Vec<(f64, f64)>, usize) {
    let (x, y) = (attribute_mm(tag, "svg:x"), attribute_mm(tag, "svg:y"));
    let (width, height) = (attribute_mm(tag, "svg:width"), attribute_mm(tag, "svg:height"));
    let view: Vec<f64> = attribute(tag, "svg:viewBox").split_whitespace().map(|n| n.parse().unwrap()).collect();
    let on_page = |p: (f64, f64)| (x + p.0 / view[2] * width, y + p.1 / view[3] * height);
    let words: Vec<&str> = attribute(tag, "svg:d").split_whitespace().collect();
    let n = |i: usize| -> f64 { words[i].parse().unwrap() };
    let (mut out, mut curves, mut pen, mut i) = (Vec::new(), 0, (0.0, 0.0), 0);
    while i < words.len() {
        match words[i] {
            "M" | "L" => {
                pen = (n(i + 1), n(i + 2));
                out.push(on_page(pen));
                i += 3;
            }
            "C" => {
                let p = [pen, (n(i + 1), n(i + 2)), (n(i + 3), n(i + 4)), (n(i + 5), n(i + 6))];
                for k in 1..=50 {
                    let t = f64::from(k) / 50.0;
                    let u = 1.0 - t;
                    let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
                    let at = (0..4).fold((0.0, 0.0), |sum, j| (sum.0 + w[j] * p[j].0, sum.1 + w[j] * p[j].1));
                    out.push(on_page(at));
                }
                pen = p[3];
                curves += 1;
                i += 7;
            }
            other => panic!("a command {other} in {tag}"),
        }
    }
    (out, curves)
}

/// The id of the one shape on the first page of `d` that has ends.
fn the_one_d(d: &Document) -> u32 {
    let mut found = d.pages.get(0).unwrap().shapes.iter().filter(|s| local(d, s.id, "BeginX").is_some()).map(|s| s.id);
    let id = found.next().expect("a shape with ends");
    assert_eq!(found.next(), None, "one shape with ends");
    id
}

/// How far, in millimetres, the point `p` is from the polyline `line`.
fn off(p: (f64, f64), line: &[(f64, f64)]) -> f64 {
    line.windows(2).map(|w| seg_distance(p, w[0], w[1])).fold(f64::INFINITY, f64::min)
}

#[test]
fn v156_a_drawn_arc_is_written_to_an_odg_as_a_path_that_rises_by_its_bow_and_reads_back_as_drawn() {
    let mut s = a4_landscape();
    draw(&mut s, "arc", json!([mm(50.0, 80.0), mm(150.0, 80.0)]));
    let want = doc(&s).clone();
    let dir = Dir::new();
    let (content, path) = saved_as_odg(&mut s, &dir);
    assert!(!content.contains("<draw:line "), "{content}");
    let (points, _) = path_on_page(tag_of(&content, "draw:path"));
    let (first, last) = (points[0], *points.last().unwrap());
    assert!((first.0 - 50.0).hypot(first.1 - 130.0) < 0.02 && (last.0 - 150.0).hypot(last.1 - 130.0) < 0.02, "{first:?} to {last:?}");
    let top = points.iter().map(|p| p.1).fold(f64::MAX, f64::min);
    assert!((top - 109.289).abs() < 0.02, "rises to {top} mm from the top");
    let again = opened(&path);
    assert_same_one_d(&want, 1, doc(&again), the_one_d(doc(&again)), 1.0e-4, "odg");
}

#[test]
fn v157_a_drawn_line_glued_to_a_rectangle_is_written_to_an_odg_as_a_straight_connector_and_reads_back_glued() {
    let mut s = a4_landscape();
    let rectangle = rectangle_at_100(&mut s);
    let line = id_of(&draw(&mut s, "line", json!([mm(40.0, 160.0), mm(70.0, 160.0)])));
    let top = point_at(doc(&s), rectangle, 100.0, 115.0);
    run(&mut s, "connector.reconnect", json!({"id": line, "end": "end", "target": {"id": rectangle, "point": top}}));
    let want = doc(&s).clone();
    let dir = Dir::new();
    let (content, path) = saved_as_odg(&mut s, &dir);
    let tag = tag_of(&content, "draw:connector");
    assert_eq!(attribute(tag, "draw:type"), "line", "{tag}");
    assert!(tag.contains(" draw:end-shape=\"") && tag.contains(" draw:end-glue-point=\""), "{tag}");
    assert!(!tag.contains(" draw:start-shape="), "the begin is free: {tag}");
    assert!((attribute_mm(tag, "svg:x1") - 40.0).abs() < 0.01 && (attribute_mm(tag, "svg:y1") - 50.0).abs() < 0.01, "{tag}");
    let mut again = opened(&path);
    let d = doc(&again);
    let id = the_one_d(d);
    assert_eq!(glued_on_first_page(d, id), ["EndX"]);
    assert!(formula(d, id, "EndX").unwrap_or_default().starts_with("PAR(PNT("));
    // It is still a drawn line, which nothing routes: its rows follow its ends by their formulas.
    assert_same_one_d(&want, line, d, id, 1.0e-4, "odg");
    assert!(diacraft_engine::draw::pen::is_drawn_line(d, first_page(d), id));
    assert_mm(d, id, &[("BeginX", 40.0), ("BeginY", 160.0), ("EndX", 100.0), ("EndY", 115.0), ("Width", 75.0), ("PinX", 70.0), ("PinY", 137.5)]);
    assert!(close_to(num_of(d, id, "Angle").to_degrees(), -36.8699));
    assert_follows_unrouted(&mut again, id, &["MoveTo", "LineTo"]);
}

#[test]
fn v158_a_drawn_freeform_stroke_is_written_to_an_odg_as_a_path_of_its_cubics_and_reads_back_as_drawn() {
    let mut s = a4_landscape();
    draw(&mut s, "freeform", json!(s_stroke(50.0, 150.0, 100.0, 15.0)));
    let want = doc(&s).clone();
    // The curve as the session draws it, in millimetres from the page's top left.
    let drawn: Vec<(f64, f64)> = on_page(&want, 1).iter().map(|p| (p.0 / MM, 210.0 - p.1 / MM)).collect();
    let dir = Dir::new();
    let (content, path) = saved_as_odg(&mut s, &dir);
    assert!(!content.contains("<draw:line "), "a straight line between the ends is not the curve: {content}");
    let tag = tag_of(&content, "draw:path");
    let (points, curves) = path_on_page(tag);
    // A curve for each Bezier of the row's composite: its constructor holds three control points for each, but for the last end.
    let pieces = (nurbs_text(&want, 1).split(',').count() - 4) / 4 / 3 + 1;
    assert!(curves >= pieces, "{curves} curves for {pieces} cubics");
    for p in &points {
        assert!(off(*p, &drawn) < 0.05, "the file's curve passes {p:?}, {} mm off the drawn one", off(*p, &drawn));
    }
    for p in &drawn {
        assert!(off(*p, &points) < 0.05, "the drawn curve passes {p:?}, {} mm off the file's", off(*p, &points));
    }
    // The box of the element is the box of the curve, so that another program puts the curve where it is.
    let (left, top) = points.iter().fold((f64::MAX, f64::MAX), |(x, y), p| (x.min(p.0), y.min(p.1)));
    let (right, bottom) = points.iter().fold((f64::MIN, f64::MIN), |(x, y), p| (x.max(p.0), y.max(p.1)));
    for (got, name) in [(left, "svg:x"), (top, "svg:y")] {
        assert!((got - attribute_mm(tag, name)).abs() < 0.03, "{name}: the curve begins at {got}: {tag}");
    }
    assert!((right - left - attribute_mm(tag, "svg:width")).abs() < 0.04 && (bottom - top - attribute_mm(tag, "svg:height")).abs() < 0.04, "{tag}");
    let again = opened(&path);
    assert_same_one_d(&want, 1, doc(&again), the_one_d(doc(&again)), 1.0e-4, "odg");
}

#[test]
fn a_freeform_stroke_glued_at_an_end_is_written_to_an_odg_as_a_straight_connector_and_reads_back_with_its_curve() {
    let mut s = a4_landscape();
    let rectangle = rectangle_at_100(&mut s);
    let stroke = id_of(&draw(&mut s, "freeform", json!(s_stroke(30.0, 90.0, 170.0, 12.0))));
    let top = point_at(doc(&s), rectangle, 100.0, 115.0);
    run(&mut s, "connector.reconnect", json!({"id": stroke, "end": "end", "target": {"id": rectangle, "point": top}}));
    let want = doc(&s).clone();
    let dir = Dir::new();
    let (content, path) = saved_as_odg(&mut s, &dir);
    let tag = tag_of(&content, "draw:connector");
    assert_eq!(attribute(tag, "draw:type"), "line", "{tag}");
    assert!(tag.contains(" draw:end-shape=\""), "{tag}");
    let mut again = opened(&path);
    let d = doc(&again);
    let id = the_one_d(d);
    assert_same_one_d(&want, stroke, d, id, 1.0e-4, "odg");
    assert_eq!(glued_on_first_page(d, id), ["EndX"]);
    assert!(diacraft_engine::draw::pen::is_drawn_line(d, first_page(d), id));
    assert_follows_unrouted(&mut again, id, &["MoveTo", "NURBSTo"]);
}

#[test]
fn a_drawn_arc_glued_at_an_end_is_written_to_an_odg_as_a_straight_connector_and_reads_back_with_its_bow() {
    let mut s = a4_landscape();
    let rectangle = rectangle_at_100(&mut s);
    let arc = id_of(&draw(&mut s, "arc", json!([mm(40.0, 160.0), mm(70.0, 160.0)])));
    let top = point_at(doc(&s), rectangle, 100.0, 115.0);
    run(&mut s, "connector.reconnect", json!({"id": arc, "end": "end", "target": {"id": rectangle, "point": top}}));
    assert_eq!(kinds(doc(&s), arc), ["MoveTo", "ArcTo"], "the glued arc stays an arc");
    let want = doc(&s).clone();
    let dir = Dir::new();
    let (content, path) = saved_as_odg(&mut s, &dir);
    let tag = tag_of(&content, "draw:connector");
    assert_eq!(attribute(tag, "draw:type"), "line", "{tag}");
    assert!(tag.contains(" draw:end-shape=\""), "{tag}");
    let mut again = opened(&path);
    let id = the_one_d(doc(&again));
    assert_same_one_d(&want, arc, doc(&again), id, 1.0e-4, "odg");
    assert_follows_unrouted(&mut again, id, &["MoveTo", "ArcTo"]);
}

/// The drawn line `id` of a drawing read from a file is one that nothing routes: it holds no route cell, and the shape its end is glued to, moved, takes the end with it while the line
/// keeps the rows `rows`.
fn assert_follows_unrouted(s: &mut Session, id: u32, rows: &[&str]) {
    for name in ["ShapeRouteStyle", "ConLineRouteExt"] {
        assert_eq!(local(doc(s), id, name), None, "a drawn line is not routed: {name}");
    }
    let target = doc(s).pages.get(0).unwrap().connects.iter().find(|c| c.from_sheet == id).expect("a glued end").to_sheet;
    let end = num_of(doc(s), id, "EndY");
    run(s, "shape.move", json!({"ids": [target], "dx": 0.0, "dy": 20.0 * MM}));
    assert!(close_to(num_of(doc(s), id, "EndY"), end + 20.0 * MM), "the glued end follows its shape");
    assert_eq!(kinds(doc(s), id), rows);
    assert_eq!(check_session(s), Ok(()));
}

#[test]
fn v159_a_drawn_path_of_two_segments_is_written_to_an_odg_as_a_custom_shape() {
    let mut s = blank_session();
    draw(&mut s, "line", json!([mm(50.0, 80.0), mm(100.0, 80.0)]));
    cont(&mut s, 1, "line", json!([mm(100.0, 80.0), mm(100.0, 120.0)]));
    let dir = Dir::new();
    let (content, _) = saved_as_odg(&mut s, &dir);
    assert_eq!(content.matches("<draw:custom-shape ").count(), 1, "{content}");
    assert!(!content.contains("<draw:line "), "{content}");
}

// ---- the Freeform's curve is 1-D too, the glue of the ends and the flips --------------------------

/// An S from (`x0`, `y`) to (`x1`, `y`) mm: one whole wave of a sine, `high` mm above its chord and as far below it.
fn s_stroke(x0: f64, x1: f64, y: f64, high: f64) -> Vec<[f64; 2]> {
    (0..=100)
        .map(|i| {
            let t = f64::from(i) / 100.0;
            mm(x0 + (x1 - x0) * t, y + high * (t * std::f64::consts::TAU).sin())
        })
        .collect()
}

/// The `E` cell of the `NURBSTo` row of shape `id`: the constructor with its control points.
fn nurbs_text(d: &Document, id: u32) -> String {
    let section = shape_of(d, id).sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").unwrap();
    let row = section.rows.iter().find(|r| r.row_type.as_deref() == Some("NURBSTo")).unwrap();
    row.cells.get(&diacraft_doc::CellName::new("E")).unwrap().value.as_ref().unwrap().text().to_owned()
}

/// The lowest and highest y, in millimetres, of what shape `id` draws.
fn y_range(d: &Document, id: u32) -> (f64, f64) {
    on_page(d, id).iter().map(|p| p.1 / MM).fold((f64::MAX, f64::MIN), |(low, high), y| (low.min(y), high.max(y)))
}

/// The cells of shape `id` named, in millimetres.
fn assert_mm(d: &Document, id: u32, cells: &[(&str, f64)]) {
    for (name, want) in cells {
        assert!(close_to(in_mm(d, id, name), *want), "{name}: {} for {want}", in_mm(d, id, name));
    }
}

#[test]
fn d1d_v4_a_freeform_stroke_is_one_dimensional_and_its_curve_stands_where_the_fit_put_it() {
    use diacraft_engine::draw::pen::{Settings, Tool, outline};
    let mut s = blank_session();
    let stroke = s_stroke(50.0, 150.0, 100.0, 15.0);
    let r = draw(&mut s, "freeform", json!(stroke));
    assert_eq!(r["rows"].as_u64(), Some(2));
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Add 1-D Shape"));
    let d = doc(&s);
    assert_mm(d, 1, &[("BeginX", 50.0), ("BeginY", 100.0), ("EndX", 150.0), ("EndY", 100.0), ("PinX", 100.0), ("PinY", 100.0), ("Width", 100.0)]);
    assert!(close_to(num_of(d, 1, "Angle"), 0.0));
    for (name, text) in FRAME_FORMULAS {
        assert_eq!(formula(d, 1, name).as_deref(), Some(text), "{name}");
    }
    for name in ["ObjType", "TxtPinX", "TxtWidth"] {
        assert_eq!(local(d, 1, name), None, "no {name}");
    }
    assert_eq!(kinds(d, 1), ["MoveTo", "NURBSTo"]);
    assert_eq!(flag(d, 1, "NoFill"), 1.0);
    // `Height` is a value, the curve's extent across its chord, and the chord lies at a share of it between 0 and 1, since the S crosses its chord.
    let (low, high) = y_range(d, 1);
    assert_eq!(formula(d, 1, "Height"), None);
    assert!((in_mm(d, 1, "Height") - (high - low)).abs() < 0.05, "{} for {}", in_mm(d, 1, "Height"), high - low);
    let chord = formula(d, 1, "LocPinY").unwrap();
    let share: f64 = chord.strip_prefix("Height*").unwrap().parse().unwrap();
    assert!(share > 0.1 && share < 0.9 && (share - (100.0 - low) / (high - low)).abs() < 1.0e-2, "{chord}");
    // The first vertex is at `Width*0` and the curve's end at `Width*1`, both on the chord.
    for (row, x) in [(1, "Width*0"), (2, "Width*1")] {
        assert_eq!(formula_of_row(d, 1, row, "X").as_deref(), Some(x));
        assert_eq!(formula_of_row(d, 1, row, "Y").as_deref(), Some(chord.as_str()));
    }
    // Every point of the curve is where the tool's fit puts it on the page.
    let inches: Vec<(f64, f64)> = stroke.iter().map(|p| (p[0], p[1])).collect();
    let fitted = outline(Tool::Freeform, &inches, &Settings::default()).unwrap();
    let path = on_page(d, 1);
    let off = fitted.points.iter().map(|p| path.windows(2).map(|w| seg_distance(*p, w[0], w[1])).fold(f64::INFINITY, f64::min)).fold(0.0, f64::max);
    assert!(off < 0.005, "the shape draws {off} inch from the fit");
    assert_eq!(check_session(&s), Ok(()));
    // A stroke of two points is a line.
    draw(&mut s, "freeform", json!([mm(50.0, 80.0), mm(130.0, 140.0)]));
    let d = doc(&s);
    assert_eq!(kinds(d, 2), ["MoveTo", "LineTo"]);
    assert_mm(d, 2, &[("Width", 100.0)]);
    assert!(close_to(num_of(d, 2, "Angle").to_degrees(), 36.8699));
    assert_eq!((formula_of_row(d, 2, 1, "Y"), formula_of_row(d, 2, 2, "Y")), (None, None), "a line's Y is the value 0");
}

/// A Rectangle of Basic Shapes, 40 by 30 mm with its pin at (100, 100) mm; gives its id.
fn rectangle_at_100(s: &mut Session) -> u32 {
    let id = id_of(&run(s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 100.0 * MM, "y": 100.0 * MM})));
    run(s, "shape.resize", json!({"id": id, "x": 80.0 * MM, "y": 85.0 * MM, "width": 40.0 * MM, "height": 30.0 * MM}));
    id
}

/// The `IX` of the connection point of shape `id` at (`x`, `y`) mm.
fn point_at(d: &Document, id: u32, x: f64, y: f64) -> u32 {
    let points = connection_points(d, first_page(d), id);
    points.iter().find(|p| close_to(p.x / MM, x) && close_to(p.y / MM, y)).unwrap_or_else(|| panic!("no point at ({x}, {y}): {points:?}")).index
}

#[test]
fn d1d_v6_a_drawn_lines_end_is_glued_to_a_connection_point_and_follows_its_shape_while_the_begin_stays() {
    let mut s = blank_session();
    let rectangle = rectangle_at_100(&mut s);
    let line = id_of(&draw(&mut s, "line", json!([mm(40.0, 160.0), mm(70.0, 160.0)])));
    let top = point_at(doc(&s), rectangle, 100.0, 115.0);
    run(&mut s, "connector.reconnect", json!({"id": line, "end": "end", "target": {"id": rectangle, "point": top}}));
    let d = doc(&s);
    for name in ["EndX", "EndY"] {
        let f = formula(d, line, name).unwrap_or_default();
        assert!(f.starts_with("PAR(PNT(") && f.contains(&format!("Connections.X{}", top + 1)), "point glue in {name}: {f}");
    }
    assert_eq!(glued_from(d, line), ["EndX"]);
    assert_eq!((formula(d, line, "BeginX"), formula(d, line, "BeginY")), (None, None), "the begin is a value");
    assert_mm(d, line, &[("BeginX", 40.0), ("BeginY", 160.0), ("EndX", 100.0), ("EndY", 115.0), ("Width", 75.0), ("PinX", 70.0), ("PinY", 137.5)]);
    assert!(close_to(num_of(d, line, "Angle").to_degrees(), -36.8699), "{}", num_of(d, line, "Angle").to_degrees());
    assert_eq!(num_of(d, line, "Height"), 0.0);
    for name in ["ShapeRouteStyle", "ConLineRouteExt", "ObjType"] {
        assert_eq!(local(d, line, name), None, "a drawn line is not routed: {name}");
    }
    // The rectangle moved 20 mm up takes the glued end with it; the begin stays and the line stays straight.
    run(&mut s, "shape.move", json!({"ids": [rectangle], "dx": 0.0, "dy": 20.0 * MM}));
    let d = doc(&s);
    assert_mm(d, line, &[("BeginX", 40.0), ("BeginY", 160.0), ("EndX", 100.0), ("EndY", 135.0), ("Width", 65.0), ("PinX", 70.0), ("PinY", 147.5)]);
    assert!(close_to(num_of(d, line, "Angle").to_degrees(), -22.6199), "{}", num_of(d, line, "Angle").to_degrees());
    assert_eq!(kinds(d, line), ["MoveTo", "LineTo"]);
    assert_eq!(check_session(&s), Ok(()));
}

// ---- the ends glued as the shape is drawn ------------------------------------------------------------------------------------

/// `shape.draw` with the connection point `(shape, point)` named for `begin` and for `end`, where one is given.
fn draw_glued(s: &mut Session, tool: &str, points: Json, begin: Option<(u32, u32)>, end: Option<(u32, u32)>) -> Json {
    let mut params = json!({"page": 1, "tool": tool, "points": points});
    for (key, glue) in [("begin", begin), ("end", end)] {
        if let Some((id, point)) = glue {
            params[key] = json!({"id": id, "point": point});
        }
    }
    run(s, "shape.draw", params)
}

/// The two cells of the end `which` (`Begin` or `End`) of shape `id` hold point glue to connection point `point` of shape `to`.
fn assert_point_glue(d: &Document, id: u32, which: &str, to: u32, point: u32) {
    let n = point + 1;
    let want = format!("PAR(PNT(Sheet.{to}!Connections.X{n},Sheet.{to}!Connections.Y{n}))");
    for name in [format!("{which}X"), format!("{which}Y")] {
        assert_eq!(formula(d, id, &name).as_deref(), Some(want.as_str()), "{name}");
    }
}

#[test]
fn shape_draw_glues_only_the_ends_it_is_told_to() {
    // A place that happens to be a connection point glues nothing by itself: the window names the point.
    let mut s = blank_session();
    let rectangle = rectangle_at_100(&mut s);
    point_at(doc(&s), rectangle, 120.0, 100.0);
    let line = id_of(&draw(&mut s, "line", json!([mm(120.0, 100.0), mm(170.0, 100.0)])));
    let d = doc(&s);
    assert_mm(d, line, &[("BeginX", 120.0), ("BeginY", 100.0)]);
    assert_eq!((formula(d, line, "BeginX"), formula(d, line, "BeginY")), (None, None));
    assert!(glued_from(d, line).is_empty());
}

#[test]
fn d1d_v11_a_line_drawn_from_a_connection_point_is_glued_to_it_in_the_step_that_makes_it() {
    let mut s = blank_session();
    let rectangle = rectangle_at_100(&mut s);
    let right = point_at(doc(&s), rectangle, 120.0, 100.0);
    let before = doc(&s).clone();
    let answer = draw_glued(&mut s, "line", json!([mm(120.0, 100.0), mm(170.0, 100.0)]), Some((rectangle, right)), None);
    let line = id_of(&answer);
    assert_eq!(answer["begin"], json!({"id": rectangle, "point": right}));
    assert_eq!((answer.get("end"), answer.get("notes")), (None, None), "only what was asked is answered");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Add 1-D Shape"));
    let d = doc(&s);
    assert_point_glue(d, line, "Begin", rectangle, right);
    assert_eq!((formula(d, line, "EndX"), formula(d, line, "EndY")), (None, None), "the end is a value");
    assert_eq!(glued_from(d, line), ["BeginX"]);
    assert_mm(d, line, &[("BeginX", 120.0), ("BeginY", 100.0), ("EndX", 170.0), ("EndY", 100.0), ("Width", 50.0), ("PinX", 145.0), ("PinY", 100.0)]);
    assert!(close_to(num_of(d, line, "Angle"), 0.0));
    for name in ["ShapeRouteStyle", "ConLineRouteExt", "ObjType"] {
        assert_eq!(local(d, line, name), None, "a drawn line is not routed: {name}");
    }
    // The rectangle moved 20 mm up takes the begin with it. The end stays and the line stays straight.
    run(&mut s, "shape.move", json!({"ids": [rectangle], "dx": 0.0, "dy": 20.0 * MM}));
    let d = doc(&s);
    assert_mm(
        d,
        line,
        &[("BeginX", 120.0), ("BeginY", 120.0), ("EndX", 170.0), ("EndY", 100.0), ("Width", 53.8516), ("PinX", 145.0), ("PinY", 110.0)],
    );
    assert!(close_to(num_of(d, line, "Angle").to_degrees(), -21.8014), "{}", num_of(d, line, "Angle").to_degrees());
    assert_eq!(num_of(d, line, "Height"), 0.0);
    assert_eq!(kinds(d, line), ["MoveTo", "LineTo"]);
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one Undo takes back the line with its glue");
}

#[test]
fn d1d_v11_a_line_let_go_on_a_connection_point_is_glued_there() {
    let mut s = blank_session();
    let rectangle = rectangle_at_100(&mut s);
    let middle = point_at(doc(&s), rectangle, 100.0, 100.0);
    assert_eq!(middle, 4, "the fifth point is the middle");
    let before = doc(&s).clone();
    let line = id_of(&draw_glued(&mut s, "line", json!([mm(40.0, 40.0), mm(100.0, 100.0)]), None, Some((rectangle, middle))));
    let d = doc(&s);
    assert_point_glue(d, line, "End", rectangle, middle);
    assert_eq!((formula(d, line, "BeginX"), formula(d, line, "BeginY")), (None, None), "the begin is a value");
    assert_eq!(glued_from(d, line), ["EndX"]);
    assert_mm(d, line, &[("BeginX", 40.0), ("BeginY", 40.0), ("EndX", 100.0), ("EndY", 100.0), ("Width", 84.8528), ("PinX", 70.0), ("PinY", 70.0)]);
    assert!(close_to(num_of(d, line, "Angle").to_degrees(), 45.0), "{}", num_of(d, line, "Angle").to_degrees());
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one Undo takes back the line with its glue");
}

#[test]
fn an_arc_and_a_stroke_of_one_segment_are_glued_at_both_ends_as_a_line_is_and_are_not_routed() {
    let straight: Vec<[f64; 2]> = (0..=20).map(|i| mm(121.0 + 58.0 * f64::from(i) / 20.0, 100.0)).collect();
    for (tool, points, rows) in [
        // The first and the last point a millimetre off: the shape is drawn between the connection points named.
        ("arc", json!([mm(121.0, 101.0), mm(179.0, 99.0)]), ["MoveTo", "ArcTo"]),
        ("pencil", json!(straight), ["MoveTo", "LineTo"]),
        ("freeform", json!(s_stroke(121.0, 179.0, 100.0, 10.0)), ["MoveTo", "NURBSTo"]),
    ] {
        let mut s = blank_session();
        let left = rectangle_at_100(&mut s);
        let right = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 200.0 * MM, "y": 100.0 * MM})));
        run(&mut s, "shape.resize", json!({"id": right, "x": 180.0 * MM, "y": 85.0 * MM, "width": 40.0 * MM, "height": 30.0 * MM}));
        let from = point_at(doc(&s), left, 120.0, 100.0);
        let to = point_at(doc(&s), right, 180.0, 100.0);
        let before = doc(&s).clone();
        let line = id_of(&draw_glued(&mut s, tool, points, Some((left, from)), Some((right, to))));
        let d = doc(&s);
        assert_point_glue(d, line, "Begin", left, from);
        assert_point_glue(d, line, "End", right, to);
        assert_eq!(glued_from(d, line), ["BeginX", "EndX"], "{tool}");
        assert_eq!(kinds(d, line), rows, "{tool}");
        assert_mm(d, line, &[("BeginX", 120.0), ("BeginY", 100.0), ("EndX", 180.0), ("EndY", 100.0), ("Width", 60.0)]);
        for name in ["ShapeRouteStyle", "ConLineRouteExt"] {
            assert_eq!(local(d, line, name), None, "{tool} is not routed: {name}");
        }
        run(&mut s, "shape.move", json!({"ids": [right], "dx": 0.0, "dy": 20.0 * MM}));
        let d = doc(&s);
        assert_mm(d, line, &[("BeginY", 100.0), ("EndY", 120.0)]);
        assert_eq!(kinds(d, line), rows, "{tool} keeps its form");
        assert_eq!(check_session(&s), Ok(()));
        run(&mut s, "edit.undo", json!({}));
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(doc(&s), &before, "{tool}: one Undo takes back the shape and both glues");
    }
}

#[test]
fn an_end_that_cannot_be_glued_is_drawn_where_its_point_is_and_the_answer_says_why() {
    let mut s = blank_session();
    let rectangle = rectangle_at_100(&mut s);
    let right = point_at(doc(&s), rectangle, 120.0, 100.0);
    let points = json!([mm(120.0, 100.0), mm(170.0, 100.0)]);
    // A connection point the shape does not have, and a shape that is not there.
    let answer = draw_glued(&mut s, "line", points.clone(), Some((rectangle, 99)), Some((77, 0)));
    let line = id_of(&answer);
    assert_eq!((&answer["begin"], &answer["end"]), (&Json::Null, &Json::Null));
    let notes: Vec<&str> = answer["notes"].as_array().unwrap().iter().filter_map(Json::as_str).collect();
    assert_eq!(notes.len(), 2, "{notes:?}");
    assert!(notes[0].starts_with("the begin is not glued") && notes[0].contains("no connection point 99"), "{notes:?}");
    assert!(notes[1].starts_with("the end is not glued") && notes[1].contains("no shape 77"), "{notes:?}");
    assert!(glued_from(doc(&s), line).is_empty());
    assert_mm(doc(&s), line, &[("BeginX", 120.0), ("EndX", 170.0)]);
    // A shape whose layers allow no glue.
    run(&mut s, "layer.add", json!({"name": "Bare", "glue": false}));
    run(&mut s, "layer.assign", json!({"ids": [rectangle], "layers": ["Bare"]}));
    let answer = draw_glued(&mut s, "line", points, Some((rectangle, right)), None);
    assert_eq!(answer["begin"], Json::Null);
    assert!(answer["notes"][0].as_str().unwrap().contains("Glue box is off"), "{}", answer["notes"]);
    assert!(glued_from(doc(&s), id_of(&answer)).is_empty());
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn only_a_shape_with_two_ends_takes_begin_and_end_and_a_refused_call_draws_nothing() {
    let mut s = blank_session();
    let rectangle = rectangle_at_100(&mut s);
    let right = point_at(doc(&s), rectangle, 120.0, 100.0);
    let line = id_of(&draw(&mut s, "line", json!([mm(40.0, 40.0), mm(70.0, 40.0)])));
    let before = doc(&s).clone();
    let glue = json!({"id": rectangle, "point": right});
    let boxed = json!([mm(120.0, 100.0), mm(170.0, 130.0)]);
    // Right, then up: the Pencil fits two segments.
    let bent: Vec<[f64; 2]> =
        (0..=20).map(|i| mm(120.0 + 2.0 * f64::from(i), 100.0)).chain((1..=20).map(|i| mm(160.0, 100.0 + 2.0 * f64::from(i)))).collect();
    for params in [
        json!({"page": 1, "tool": "rectangle", "points": boxed, "begin": glue}),
        json!({"page": 1, "tool": "ellipse", "points": boxed, "end": glue}),
        json!({"page": 1, "tool": "pencil", "points": bent, "begin": glue}),
        json!({"page": 1, "tool": "freeform", "points": s_stroke(120.0, 180.0, 100.0, 10.0), "close": true, "begin": glue}),
        json!({"page": 1, "tool": "line", "points": [mm(70.0, 40.0), mm(70.0, 80.0)], "continue": line, "end": glue}),
    ] {
        let error = s.execute("shape.draw", &params).unwrap_err();
        assert!(bad_params_msg(&error).contains("two ends"), "{error:?}");
    }
    // An end is named by a connection point, and by nothing else.
    for wrong in [json!({"id": rectangle}), json!({"x": 1.0, "y": 1.0}), json!(3), json!({"id": rectangle, "x": 1.0, "y": 1.0})] {
        let params = json!({"page": 1, "tool": "line", "points": boxed, "begin": wrong});
        let error = s.execute("shape.draw", &params).unwrap_err();
        assert!(bad_params_msg(&error).contains("begin"), "{error:?}");
    }
    assert_eq!(doc(&s), &before);
}

#[test]
fn d1d_v7_flipping_a_drawn_line_or_arc_mirrors_its_ends_and_turns_it_over_so_the_bulge_is_mirrored() {
    let mut s = blank_session();
    draw(&mut s, "line", json!([mm(50.0, 80.0), mm(130.0, 140.0)]));
    let before = doc(&s).clone();
    run(&mut s, "shape.flip", json!({"ids": [1], "axis": "horizontal"}));
    let d = doc(&s);
    assert_mm(d, 1, &[("BeginX", 130.0), ("BeginY", 80.0), ("EndX", 50.0), ("EndY", 140.0), ("PinX", 90.0), ("PinY", 110.0)]);
    assert!(close_to(num_of(d, 1, "Angle").to_degrees(), 143.1301), "{}", num_of(d, 1, "Angle").to_degrees());
    assert_eq!((num0(d, 1, "FlipY"), num0(d, 1, "FlipX")), (1.0, 0.0));
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Flip Shape"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one Undo gives back every cell");
    // An arc flipped left to right still arches above its chord, to y 100.7107 mm.
    let mut a = blank_session();
    draw(&mut a, "arc", json!([mm(50.0, 80.0), mm(150.0, 80.0)]));
    run(&mut a, "shape.flip", json!({"ids": [1], "axis": "horizontal"}));
    let d = doc(&a);
    assert_mm(d, 1, &[("BeginX", 150.0), ("EndX", 50.0)]);
    assert!(close_to(num_of(d, 1, "Angle").to_degrees().abs(), 180.0));
    assert_eq!(num0(d, 1, "FlipY"), 1.0);
    let (low, high) = y_range(d, 1);
    assert!((low - 80.0).abs() < 0.05 && (high - 100.7107).abs() < 0.05, "{low} to {high}");
    // Flipped top to bottom, about the middle of its box (y 90.3553): the chord goes to the top and the curve hangs under it.
    let mut b = blank_session();
    draw(&mut b, "arc", json!([mm(50.0, 80.0), mm(150.0, 80.0)]));
    run(&mut b, "shape.flip", json!({"ids": [1], "axis": "vertical"}));
    let d = doc(&b);
    assert_eq!(num0(d, 1, "FlipY"), 1.0);
    assert!(close_to(num0(d, 1, "Angle"), 0.0));
    assert_mm(d, 1, &[("BeginY", 100.7107), ("EndY", 100.7107), ("BeginX", 50.0), ("EndX", 150.0)]);
    let (low, high) = y_range(d, 1);
    assert!((low - 80.0).abs() < 0.05 && (high - 100.7107).abs() < 0.05, "{low} to {high}");
    assert_eq!(check_session(&b), Ok(()));
}

/// Which ends of shape `id` are glued on the drawing's first page (whose id is 0 for a drawing read from an `.odg`).
fn glued_on_first_page(d: &Document, id: u32) -> Vec<String> {
    d.pages.get(0).unwrap().connects.iter().filter(|c| c.from_sheet == id).filter_map(|c| c.from_cell.as_deref().map(str::to_owned)).collect()
}

/// A formula with the number of each shape it names taken out: a file may number the shapes again.
fn unnumbered(formula: Option<String>) -> Option<String> {
    formula.map(|f| {
        let mut parts = f.split("Sheet.");
        let first = parts.next().unwrap_or_default().to_owned();
        parts.fold(first, |out, part| out + "Sheet.?" + part.trim_start_matches(|c: char| c.is_ascii_digit()))
    })
}

/// The 1-D shape `b_id` of `b` is the shape `a_id` of `a` as a file gives it back: the cells of its frame with their formulas, its rows with theirs, and which ends are glued. Lengths may
/// differ by `within` inches.
fn assert_same_one_d(a: &Document, a_id: u32, b: &Document, b_id: u32, within: f64, what: &str) {
    for name in END_CELLS.iter().chain(&["PinX", "PinY", "Width", "Height", "Angle", "LocPinX", "LocPinY", "FlipX", "FlipY"]) {
        assert_eq!(unnumbered(formula(b, b_id, name)), unnumbered(formula(a, a_id, name)), "{what}: the formula of {name}");
        assert!((num0(b, b_id, name) - num0(a, a_id, name)).abs() < within, "{what}: {name} {} for {}", num0(b, b_id, name), num0(a, a_id, name));
    }
    assert_eq!(kinds(b, b_id), kinds(a, a_id), "{what}: the rows");
    for (n, (was, now)) in rows(a, a_id).iter().zip(rows(b, b_id)).enumerate() {
        let row = u32::try_from(n + 1).unwrap();
        for (cell, value) in &was.1 {
            assert!((now.1[cell] - value).abs() < within, "{what}: row {row} {cell}: {} for {value}", now.1[cell]);
            assert_eq!(formula_of_row(b, b_id, row, cell), formula_of_row(a, a_id, row, cell), "{what}: the formula of row {row} {cell}");
        }
    }
    if kinds(a, a_id).iter().any(|k| k == "NURBSTo") {
        assert_eq!(nurbs_text(b, b_id), nurbs_text(a, a_id), "{what}: the control points");
    }
    assert_eq!(glued_on_first_page(b, b_id).len(), glued_on_first_page(a, a_id).len(), "{what}: the glue");
}

#[test]
fn d1d_v10_a_line_an_arc_a_freeform_stroke_and_a_glued_line_save_and_open_again_as_they_were() {
    let make = || {
        let mut s = blank_session();
        let rectangle = rectangle_at_100(&mut s);
        draw(&mut s, "line", json!([mm(50.0, 80.0), mm(130.0, 140.0)]));
        draw(&mut s, "arc", json!([mm(50.0, 40.0), mm(150.0, 40.0)]));
        let glued = id_of(&draw(&mut s, "line", json!([mm(40.0, 160.0), mm(70.0, 160.0)])));
        let top = point_at(doc(&s), rectangle, 100.0, 115.0);
        run(&mut s, "connector.reconnect", json!({"id": glued, "end": "end", "target": {"id": rectangle, "point": top}}));
        draw(&mut s, "freeform", json!(s_stroke(150.0, 250.0, 150.0, 15.0)));
        s
    };
    let want = make();
    let dir = Dir::new();
    for ext in ["diacraft", "vsdx"] {
        let mut saving = make();
        let path = dir.path(&format!("one_d.{ext}"));
        run(&mut saving, "file.save_as", json!({"path": path}));
        let again = opened(&path);
        for id in 2..=5 {
            assert_same_one_d(doc(&want), id, doc(&again), id, 1.0e-6, &format!("{ext}, shape {id}"));
        }
        assert_eq!(glued_on_first_page(doc(&again), 4), ["EndX"], "{ext}: the glued end is glued");
        assert_eq!(check_session(&again), Ok(()));
    }
}

// ---- the files -------------------------------------------------------------------------------------------------------------------

/// A drawing with each tool's shape, and a path carried on.
fn made_with_every_tool() -> Session {
    let mut s = blank_session();
    draw(&mut s, "rectangle", json!([[1, 1], [3, 2]]));
    draw(&mut s, "ellipse", json!([[4, 1], [6, 2]]));
    draw(&mut s, "line", json!([[1, 3], [3, 4]]));
    draw(&mut s, "arc", json!([[4, 3], [6, 3]]));
    let wave: Vec<(f64, f64)> = (0..60).map(|i| (1.0 + f64::from(i) * 0.08, 6.0 + (f64::from(i) * 0.15).sin())).collect();
    draw(&mut s, "freeform", json!(wave));
    let stroke: Vec<(f64, f64)> = (0..=30).map(|i| (7.0, 1.0 + f64::from(i) * 0.1)).collect();
    draw(&mut s, "pencil", json!(stroke));
    cont(&mut s, 3, "line", json!([[3, 4], [3, 5]]));
    s
}

fn fingerprint(d: &Document, id: u32) -> (Vec<String>, Vec<(f64, f64)>, Vec<f64>) {
    let frame: Vec<f64> = ["PinX", "PinY", "Width", "Height"].iter().map(|c| num_of(d, id, c)).collect();
    let flags = flag(d, id, "NoFill");
    (kinds(d, id), on_page(d, id), [frame, vec![flags]].concat())
}

#[test]
fn every_tools_shape_saves_and_reopens_in_diacraft_vsdx_and_odg_with_its_rows_and_what_it_draws() {
    let s = made_with_every_tool();
    let want: Vec<_> = (1..=6).map(|id| fingerprint(doc(&s), id)).collect();
    let dir = Dir::new();
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut saving = made_with_every_tool();
        let path = dir.path(&format!("drawn.{ext}"));
        run(&mut saving, "file.save_as", json!({"path": path}));
        let again = opened(&path);
        let d = doc(&again);
        for (n, id) in (1..=6_u32).enumerate() {
            let got = fingerprint(d, id);
            assert_eq!(got.0, want[n].0, "{ext}: the rows of shape {id}");
            assert_eq!(got.1.len(), want[n].1.len(), "{ext}: shape {id} draws as many points");
            for (a, b) in got.1.iter().zip(&want[n].1) {
                assert!(near_p(*a, *b), "{ext}: shape {id} draws {a:?} for {b:?}");
            }
            for (a, b) in got.2.iter().zip(&want[n].2) {
                assert!(near(*a, *b), "{ext}: shape {id}: {a} for {b}");
            }
        }
        // The reopened drawing keeps what it was: a path can go on from the end of a shape that was read from the file.
        let mut more = again;
        let r = run(&mut more, "shape.draw", json!({"page": 1, "tool": "line", "points": [[3, 5], [5, 5]], "continue": 3}));
        assert_eq!(r["rows"].as_u64(), Some(4), "{ext}");
        assert_eq!(check_session(&more), Ok(()), "{ext}");
    }
}

#[test]
fn a_drawn_shape_renders_its_fill_and_its_line() {
    use diacraft_render::{Renderer, View};
    let mut s = blank_session();
    draw(&mut s, "rectangle", json!([[2, 2], [4, 3]]));
    draw(&mut s, "line", json!([[6, 2], [8, 2]]));
    let d = doc(&s);
    let view = View::fit_page(d, 1, 100.0).unwrap();
    let r = Renderer::new().render(d, 1, &view);
    let (w, h) = (r.width as usize, r.height as usize);
    let at = |x: f64, y: f64| {
        let (col, row) = ((x * 100.0) as usize, ((8.5 - y) * 100.0) as usize);
        let i = (row.min(h - 1) * w + col.min(w - 1)) * 4;
        [r.rgba_premul[i], r.rgba_premul[i + 1], r.rgba_premul[i + 2], r.rgba_premul[i + 3]]
    };
    // The inside of the closed rectangle is painted (the root style's fill), and the page beside it is not.
    assert!(at(3.0, 2.5)[3] > 0, "the rectangle is filled");
    assert_eq!(at(5.0, 2.5), at(9.5, 6.0), "the page shows through between the shapes");
    // The line is drawn along its length, and an open path has no fill to show above it.
    let page = at(9.5, 6.0);
    assert!((1..=3).any(|i| at(7.0, 2.0 + f64::from(i - 2) * 0.01) != page), "the line is drawn");
    assert_eq!(at(7.0, 2.4), page, "an open path has no fill");
}

// ---- cost ----------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_stroke_of_the_most_points_is_drawn_with_each_tool_and_a_scribble_is_refused_in_words() {
    let wave: Vec<(f64, f64)> = (0..5_000).map(|i| (f64::from(i) * 0.002, 3.0 + (f64::from(i) * 0.01).sin())).collect();
    for tool in ["pencil", "freeform"] {
        let mut s = blank_session();
        let r = draw(&mut s, tool, json!(wave));
        assert!(r["rows"].as_u64().unwrap() >= 2, "{tool}: {r}");
        assert_eq!(check_session(&s), Ok(()));
    }
    let zigzag: Vec<(f64, f64)> = (0..2_000).map(|i| (f64::from(i) * 0.01, if i % 2 == 0 { 1.0 } else { 2.0 })).collect();
    let mut s = blank_session();
    let before = snapshot(&s);
    let e = s.execute("shape.draw", &json!({"page": 1, "tool": "pencil", "points": zigzag, "tolerance": 0.001})).unwrap_err();
    assert!(bad_params_msg(&e).contains("too many corners"), "{e}");
    assert_eq!(snapshot(&s), before);
}

#[test]
fn the_window_can_ask_which_shapes_a_path_goes_on_from_and_where_their_ends_are() {
    use diacraft_engine::draw::pen::continuable;
    let mut s = blank_session();
    let line = id_of(&draw(&mut s, "line", json!([[1, 1], [4, 2]])));
    let rectangle = id_of(&draw(&mut s, "rectangle", json!([[1, 4], [3, 6]])));
    let ellipse = id_of(&draw(&mut s, "ellipse", json!([[5, 4], [7, 6]])));
    let dropped = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 8, "y": 2})));
    let d = doc(&s);
    let ends = continuable(d, 1, line).unwrap();
    assert!(near_p(ends.start, (1.0, 1.0)) && near_p(ends.end, (4.0, 2.0)), "{ends:?}");
    for (id, what) in [(rectangle, "a closed path"), (ellipse, "an ellipse"), (dropped, "an instance of a master"), (99, "no shape")] {
        assert_eq!(continuable(d, 1, id), None, "{what}");
    }
    // The ends are where the page has them for a shape that is turned, and in inches on a page of another scale.
    run(&mut s, "shape.rotate", json!({"ids": [line], "by": 90}));
    let turned = continuable(doc(&s), 1, line).unwrap();
    let path = on_page(doc(&s), line);
    assert!(near_p(turned.start, path[0]) && near_p(turned.end, *path.last().unwrap()), "{turned:?} against {path:?}");
}

#[test]
fn a_random_run_of_drawing_commands_leaves_the_session_valid_and_each_failure_changes_nothing() {
    // A small deterministic generator: the same run every time.
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut s = blank_session();
    let tools = ["rectangle", "ellipse", "line", "arc", "pencil", "freeform"];
    let mut made = 0_u32;
    for _ in 0..250 {
        let tool = tools[(next() % 6) as usize];
        let n = 2 + (next() % 40) as usize;
        let (ox, oy) = ((next() % 900) as f64 / 100.0, (next() % 700) as f64 / 100.0);
        let points: Vec<[f64; 2]> =
            (0..n).map(|i| [ox + (next() % 300) as f64 / 100.0 + i as f64 * 0.02, oy + (next() % 300) as f64 / 100.0]).collect();
        let mut params = json!({"page": 1, "tool": tool, "points": points, "shift": next() % 4 == 0});
        // About a third of the strokes go on from a shape drawn before, which may or may not be a path that can be carried on.
        if made > 0 && next() % 3 == 0 {
            params["continue"] = json!(1 + (next() % u64::from(made)) as u32);
            if next() % 3 == 0 {
                params["close"] = json!(true);
            }
        }
        let before = snapshot(&s);
        match s.execute("shape.draw", &params) {
            Ok(r) => made = made.max(id_of(&r)),
            Err(_) => assert_eq!(snapshot(&s), before, "a refusal changes nothing"),
        }
        assert_eq!(check_session(&s), Ok(()));
    }
    assert!(made > 20, "{made} shapes were made");
    // Every shape that is there is drawn: a render of the page does not lose one.
    let d = doc(&s);
    let view = diacraft_render::View::fit_page(d, 1, 50.0).unwrap();
    let rendered = diacraft_render::Renderer::new().render(d, 1, &view);
    assert!(rendered.skipped.is_empty(), "{:?}", rendered.skipped);
}

/// Everything the tools can draw, on the first page of the session, and the ids made: a rectangle, an ellipse, a line with a segment going on from it, an arc, a freeform stroke and a pencil stroke.
fn draw_everything_on(s: &mut Session, page: u32, from: f64) -> Vec<u32> {
    let mut ids = Vec::new();
    let make = |s: &mut Session, params: Json| id_of(&run(s, "shape.draw", params));
    ids.push(make(s, json!({"page": page, "tool": "rectangle", "points": [[from, 1], [from + 2.0, 2]]})));
    ids.push(make(s, json!({"page": page, "tool": "ellipse", "points": [[from + 3.0, 1], [from + 5.0, 2]]})));
    let line = make(s, json!({"page": page, "tool": "line", "points": [[from, 3], [from + 2.0, 4]]}));
    ids.push(line);
    ids.push(make(s, json!({"page": page, "tool": "arc", "points": [[from + 3.0, 3], [from + 5.0, 3]]})));
    let wave: Vec<(f64, f64)> = (0..60).map(|i| (from + f64::from(i) * 0.08, 6.0 + (f64::from(i) * 0.15).sin())).collect();
    ids.push(make(s, json!({"page": page, "tool": "freeform", "points": wave})));
    let stroke: Vec<(f64, f64)> = (0..=30).map(|i| (from + 6.0, 1.0 + f64::from(i) * 0.1)).collect();
    ids.push(make(s, json!({"page": page, "tool": "pencil", "points": stroke})));
    // The first line goes on: one shape of three rows, not a seventh shape.
    run(s, "shape.draw", json!({"page": page, "tool": "line", "points": [[from + 2.0, 4], [from + 2.0, 5]], "continue": line}));
    ids
}

#[test]
fn shapes_drawn_on_a_drawing_that_was_read_are_spliced_into_the_vsdx_and_the_odg_it_came_from() {
    use crate::native_common::vsdx_drawing;
    use crate::odg_build::{Dir as OdgDir, open_drawing};
    use crate::odg_file::four;
    // A VSDX file of two pages: the tools draw on its first page, `file.save` splices the shapes into the file, and a session that opens it again draws them as drawn.
    let dir = Dir::new();
    let path = dir.write("a.vsdx", &vsdx_drawing());
    let mut s = opened(&path);
    let page = first_page(doc(&s));
    let ids = draw_everything_on(&mut s, page, 1.0);
    let want: Vec<_> = ids.iter().map(|id| fingerprint(doc(&s), *id)).collect();
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["variant"].as_str(), Some("vsdx"), "{saved}");
    assert!(saved["parts"]["rewritten"].as_u64().is_some_and(|n| n > 0), "the page's part was spliced: {saved}");
    let again = opened(&path);
    for (id, want) in ids.iter().zip(&want) {
        assert_same_shape(doc(&again), *id, want, "vsdx");
    }
    assert_eq!(check_session(&again), Ok(()));
    // An OpenDocument drawing of four rectangles: the same.
    let odg_dir = OdgDir::new();
    let mut s = open_drawing(&odg_dir, &four());
    let page = first_page(doc(&s));
    let ids = draw_everything_on(&mut s, page, 1.0);
    let want: Vec<_> = ids.iter().map(|id| fingerprint(doc(&s), *id)).collect();
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!((saved["variant"].as_str(), saved["edited"].as_bool()), (Some("odg"), Some(true)), "{saved}");
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": odg_dir.path("a.odg")}));
    // The reader numbers the shapes of a file by their place on the page, so the shapes are found by their place from the end of the list.
    let count = doc(&again).pages.get(0).unwrap().shapes.len();
    assert_eq!(count, 4 + ids.len(), "the four of the file and the six drawn");
    let read: Vec<u32> = doc(&again).pages.get(0).unwrap().shapes.iter().skip(4).map(|sh| sh.id).collect();
    for ((id, want), read_id) in ids.iter().zip(&want).zip(&read) {
        let _ = id;
        assert_same_shape(doc(&again), *read_id, want, "odg");
    }
}

/// Shape `id` of `d` has the rows, the frame, the flag and what is drawn that `want` (a [`fingerprint`]) has.
fn assert_same_shape(d: &Document, id: u32, want: &(Vec<String>, Vec<(f64, f64)>, Vec<f64>), what: &str) {
    let got = fingerprint(d, id);
    assert_eq!(got.0, want.0, "{what}: the rows of shape {id}");
    assert_eq!(got.1.len(), want.1.len(), "{what}: shape {id} draws as many points");
    for (a, b) in got.1.iter().zip(&want.1) {
        assert!(near_p(*a, *b), "{what}: shape {id} draws {a:?} for {b:?}");
    }
    for (a, b) in got.2.iter().zip(&want.2) {
        assert!(near(*a, *b), "{what}: shape {id}: {a} for {b}");
    }
}
