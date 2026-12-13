//! Guide points (vectors): the guide a drag from the rulers' corner places, one
//! shape of `Type` `Guide` with its pin at the point, no size, no turn and no `Geometry` section. Lengths are paper inches.

use diacraft_doc::ShapeType;
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::odg_build::{Dir, open_drawing, part_of};
use crate::odg_file::{assert_saves_again_as_no_edit, four, save};
use crate::{blank_session, check_session, run, snapshot};

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// The guide points `guide.list` gives for the first page.
fn points(s: &mut Session) -> Value {
    run(s, "guide.list", json!({}))["points"].clone()
}

/// The line guides `guide.list` gives for the first page.
fn lines(s: &mut Session) -> Value {
    run(s, "guide.list", json!({}))["guides"].clone()
}

fn point_at(s: &mut Session, x: f64, y: f64) -> u32 {
    id_of(&run(s, "guide.add", json!({"page": 1, "x": x, "y": y})))
}

/// Nothing pulls but guides (the page's margins and other shapes too are no targets).
fn only_guides(s: &mut Session) {
    run(s, "snap.set", json!({"ruler": false, "grid": false, "dynamic_grid": false, "alignment_box": false, "guides": true}));
}

fn cell_number(s: &Session, id: u32, cell: &str) -> Option<f64> {
    let shape = s.document().unwrap().page(1).unwrap().shapes.iter().find(|sh| sh.id == id)?.clone();
    shape.sheet.cell(cell)?.value.as_ref()?.number()
}

fn pin(s: &Session, id: u32) -> (f64, f64) {
    (cell_number(s, id, "PinX").unwrap(), cell_number(s, id, "PinY").unwrap())
}

fn at(got: (f64, f64), want: (f64, f64)) -> bool {
    (got.0 - want.0).abs() < 1e-9 && (got.1 - want.1).abs() < 1e-9
}

/// The `Connect` rows from shape `shape`: the cell, the part and the shape they go to, in order of the cell.
fn rows(s: &Session, shape: u32) -> Vec<(String, u32, u32)> {
    let page = s.document().unwrap().page(1).unwrap();
    let mut out: Vec<_> = page
        .connects
        .iter()
        .filter(|c| c.from_sheet == shape)
        .map(|c| (c.from_cell.as_deref().unwrap_or("").to_owned(), c.from_part.unwrap_or(0), c.to_sheet))
        .collect();
    out.sort();
    out
}

/// A drawing with a point at (2, 3) and a 1.5 inch square dropped with its centre 0.0396 inch right of it. The ids: the point's, then the square's.
fn point_and_snapped_square() -> (Session, u32, u32) {
    let mut s = blank_session();
    only_guides(&mut s);
    let point = point_at(&mut s, 2.0, 3.0);
    let square = id_of(&run(&mut s, "shape.drop", json!({"master": "square", "page": 1, "x": 2.0396, "y": 3.0, "snap": true})));
    (s, point, square)
}

#[test]
fn a_point_is_made_by_guide_add_in_one_step_named_add_guide() {
    let mut s = blank_session();
    let steps = s.history().unwrap().undo_len();
    let made = run(&mut s, "guide.add", json!({"page": 1, "x": 2.0, "y": 3.0}));
    let id = id_of(&made);
    assert_eq!((made["x"].clone(), made["y"].clone()), (json!(2.0), json!(3.0)), "{made}");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Add Guide"));
    assert_eq!(points(&mut s), json!([{"id": id, "x": 2.0, "y": 3.0}]));
    assert_eq!(lines(&mut s), json!([]), "and no line guide");
    run(&mut s, "edit.undo", json!({}));
    assert!(s.document().unwrap().page(1).unwrap().shapes.is_empty(), "Undo takes it off the page");
    assert_eq!(s.history().unwrap().next_redo_label(), Some("Add Guide"));
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(points(&mut s), json!([{"id": id, "x": 2.0, "y": 3.0}]));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_line_guide_s_step_is_named_add_guide_as_a_point_s_is() {
    let mut s = blank_session();
    run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 3.0}));
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Add Guide"));
}

#[test]
fn a_point_holds_its_pin_no_size_no_turn_and_no_geometry() {
    let mut s = blank_session();
    let id = point_at(&mut s, 2.0, 3.0);
    let shape = s.document().unwrap().page(1).unwrap().shapes.iter().find(|sh| sh.id == id).unwrap().clone();
    assert_eq!(shape.kind, ShapeType::Guide);
    for (cell, want) in [("PinX", 2.0), ("PinY", 3.0), ("Width", 0.0), ("Height", 0.0), ("Angle", 0.0), ("LocPinX", 0.0), ("LocPinY", 0.0)] {
        assert_eq!(cell_number(&s, id, cell), Some(want), "{cell}");
    }
    assert!(shape.sheet.sections.is_empty(), "no Geometry section nor any other: {:?}", shape.sheet.sections);
}

#[test]
fn half_a_point_or_a_point_and_a_line_at_once_is_refused() {
    let mut s = blank_session();
    let point = point_at(&mut s, 2.0, 3.0);
    let line = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 5.0})));
    let before = snapshot(&s);
    for (cmd, params) in [
        ("guide.add", json!({"page": 1, "x": 2.0})),
        ("guide.add", json!({"page": 1, "y": 3.0})),
        ("guide.add", json!({"page": 1, "x": 2.0, "y": 3.0, "orientation": "vertical"})),
        ("guide.add", json!({"page": 1, "x": 2.0, "y": 3.0, "at": 1.0})),
        ("guide.add", json!({"page": 1, "x": 1.0e12, "y": 3.0})),
        ("guide.add", json!({"page": 9, "x": 2.0, "y": 3.0})),
        ("guide.move", json!({"id": point, "at": 4.0})),
        ("guide.move", json!({"id": point, "x": 4.0})),
        ("guide.move", json!({"id": point, "x": 1.0e12, "y": 3.0})),
        ("guide.move", json!({"id": line, "x": 4.0, "y": 4.0})),
    ] {
        assert!(s.execute(cmd, &params).is_err(), "{cmd} {params}");
    }
    assert_eq!(snapshot(&s), before);
}

#[test]
fn a_move_to_where_the_point_is_makes_no_step() {
    let mut s = blank_session();
    let point = point_at(&mut s, 2.0, 3.0);
    let steps = s.history().unwrap().undo_len();
    let moved = run(&mut s, "guide.move", json!({"id": point, "x": 2.0, "y": 3.0}));
    assert_eq!(moved["moved"], json!(false), "{moved}");
    assert_eq!(s.history().unwrap().undo_len(), steps);
}

#[test]
fn a_point_in_a_scaled_drawing_is_given_in_paper_inches_and_held_in_drawing_units() {
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({"preset": "metric_1_100"}));
    let id = point_at(&mut s, 2.0, 3.0);
    assert_eq!(points(&mut s), json!([{"id": id, "x": 2.0, "y": 3.0}]));
    assert!((cell_number(&s, id, "PinX").unwrap() - 200.0).abs() < 1e-9 && (cell_number(&s, id, "PinY").unwrap() - 300.0).abs() < 1e-9);
}

/// Where a `.vsdx` package keeps its pages.
const PAGE_PARTS: &str = concat!("/vi", "sio/pages/page");

/// The page part of a saved `.vsdx`.
fn page_xml(path: &str) -> String {
    let bytes = std::fs::read(path).unwrap();
    let package = diacraft_opc::Package::read(&bytes, &diacraft_opc::Limits::default()).unwrap();
    let page = package.parts().find(|p| p.starts_with(PAGE_PARTS) && !p.ends_with("pages.xml")).unwrap().to_owned();
    String::from_utf8(package.part(&page).unwrap().to_vec()).unwrap()
}

/// The `<Shape ...>` element of the shape with `ID` `id`, as text (the shapes here have no members).
fn shape_element(xml: &str, id: u32) -> String {
    let start = xml.find(&format!("<Shape ID=\"{id}\"")).or_else(|| xml.find(&format!("<Shape ID='{id}'"))).expect("the shape is in the part");
    let end = xml[start..].find("</Shape>").expect("it ends") + start + "</Shape>".len();
    xml[start..end].to_owned()
}

#[test]
fn a_vsdx_save_writes_a_point_with_no_geometry_and_reads_it_back_as_a_point() {
    let dir = Dir::new();
    let path = dir.path("points.vsdx");
    let mut s = blank_session();
    let point = point_at(&mut s, 2.0, 3.0);
    let line = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 5.0})));
    run(&mut s, "file.save_as", json!({"path": path}));
    let xml = page_xml(&path);
    assert_eq!(xml.matches(r#"Type="Guide""#).count(), 2, "{xml}");
    let element = shape_element(&xml, point);
    assert!(element.contains(r#"Type="Guide""#), "{element}");
    assert!(!element.contains("Geometry") && !element.contains("InfiniteLine"), "no Geometry section: {element}");
    for cell in ["PinX", "PinY", "Width", "Height", "Angle"] {
        assert!(element.contains(&format!("N=\"{cell}\"")) || element.contains(&format!("N='{cell}'")), "{cell}: {element}");
    }
    assert!(shape_element(&xml, line).contains("InfiniteLine"), "the line guide keeps its row");

    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": path}));
    assert_eq!(points(&mut t), json!([{"id": point, "x": 2.0, "y": 3.0}]));
    assert_eq!(lines(&mut t), json!([{"id": line, "orientation": "vertical", "at": 5.0}]));
    // A point read from a file is written back as it was read, whatever else the save changes.
    run(&mut t, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 7.0, "y": 6.0}));
    run(&mut t, "file.save", json!({}));
    assert_eq!(shape_element(&page_xml(&path), point), element, "spliced as read");
}

#[test]
fn a_diacraft_file_holds_a_point_whole() {
    let dir = Dir::new();
    let path = dir.path("points.diacraft");
    let mut s = blank_session();
    let point = point_at(&mut s, 2.0, 3.0);
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": path}));
    assert_eq!(points(&mut t), json!([{"id": point, "x": 2.0, "y": 3.0}]));
    assert_eq!(lines(&mut t), json!([]));
}

#[test]
fn an_odg_holds_a_point_as_it_holds_a_line_guide() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let point = id_of(&run(&mut s, "guide.add", json!({"page": 0, "x": 2.0, "y": 3.0})));
    let saved = save(&mut s);
    assert_eq!(saved["edited"], true);
    assert_eq!(saved["warning_count"], 0, "{saved}");
    let content = part_of(&dir.read("a.odg"), "content.xml");
    assert_eq!(content.matches("diacraft:type=\"Guide\"").count(), 1, "{content}");
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": dir.path("a.odg")}));
    let listed = run(&mut again, "guide.list", json!({"page": 0}));
    assert_eq!(listed["guides"], json!([]), "no line guide: {listed}");
    let read = &listed["points"][0];
    assert_eq!(read["id"], json!(point), "{listed}");
    assert!((read["x"].as_f64().unwrap() - 2.0).abs() < 1e-3 && (read["y"].as_f64().unwrap() - 3.0).abs() < 1e-3, "{listed}");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

#[test]
fn a_guide_with_no_geometry_and_a_width_is_a_line_and_one_with_no_size_is_a_point() {
    // The sample files hold guides with no Geometry section: most as wide as the page, which are lines along their angle, and some with neither Width nor Height.
    let page = PageBuilder::new()
        .shape(
            ShapeBuilder::new(1)
                .kind(ShapeType::Guide)
                .cell("PinX", "4.135")
                .cell("PinY", "3")
                .cell("LocPinX", "4.135")
                .cell("LocPinY", "0")
                .cell("Width", "8.27")
                .cell("Height", "0"),
        )
        .shape(ShapeBuilder::new(2).kind(ShapeType::Guide).cell("PinX", "6").cell("PinY", "2"));
    let built = DocBuilder::new().page(1, page).build();
    let mut s = blank_session();
    s.edit("build", |d| {
        *d = built;
        Ok(())
    })
    .unwrap();
    assert_eq!(lines(&mut s), json!([{"id": 1, "orientation": "horizontal", "at": 3.0}]));
    assert_eq!(points(&mut s), json!([{"id": 2, "x": 6.0, "y": 2.0}]));
}

#[test]
fn a_square_dropped_by_the_point_lands_its_centre_on_it_and_is_held_on_both_axes() {
    let mut s = blank_session();
    only_guides(&mut s);
    let point = point_at(&mut s, 2.0, 3.0);
    let steps = s.history().unwrap().undo_len();
    let dropped = run(&mut s, "shape.drop", json!({"master": "square", "page": 1, "x": 2.0396, "y": 3.0, "snap": true}));
    let square = id_of(&dropped);
    assert_eq!(dropped["width"], json!(1.5), "the US square is 1.5 inches: {dropped}");
    assert!(at(pin(&s, square), (2.0, 3.0)), "{:?}", pin(&s, square));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Drop On Page"));
    assert_eq!(dropped["snap"]["held"], json!([square]), "{dropped}");
    assert_eq!(rows(&s, square), vec![("AlignCenter".to_owned(), 2, point), ("AlignMiddle".to_owned(), 5, point)]);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_dragged_rectangle_snaps_its_centre_to_the_point_and_not_with_guides_cleared() {
    // V13.
    let mut s = blank_session();
    only_guides(&mut s);
    point_at(&mut s, 2.0, 3.0);
    let rectangle = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 6.0})));
    run(&mut s, "shape.size", json!({"ids": [rectangle], "width": 1.0, "height": 1.0}));
    run(&mut s, "shape.move", json!({"ids": [rectangle], "dx": 2.03 - 6.0, "dy": 2.98 - 6.0, "snap": true}));
    assert!(at(pin(&s, rectangle), (2.0, 3.0)), "{:?}", pin(&s, rectangle));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "snap.set", json!({"guides": false}));
    run(&mut s, "shape.move", json!({"ids": [rectangle], "dx": 2.03 - 6.0, "dy": 2.98 - 6.0, "snap": true}));
    assert!(at(pin(&s, rectangle), (2.03, 2.98)), "{:?}", pin(&s, rectangle));
}

#[test]
fn a_corner_of_a_shape_snaps_to_the_point_too() {
    let mut s = blank_session();
    only_guides(&mut s);
    let point = point_at(&mut s, 2.0, 3.0);
    // The 1.5 by 1 rectangle with its lower left corner 0.03 inch right and 0.02 below the point.
    let rectangle = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.78, "y": 3.48, "snap": true})));
    assert!(at(pin(&s, rectangle), (2.75, 3.5)), "{:?}", pin(&s, rectangle));
    assert_eq!(rows(&s, rectangle), vec![("AlignBottom".to_owned(), 4, point), ("AlignLeft".to_owned(), 1, point)]);
}

#[test]
fn the_point_pulls_from_the_guides_strength_whatever_the_other_strengths_are() {
    let mut s = blank_session();
    only_guides(&mut s);
    point_at(&mut s, 2.0, 3.0);
    run(&mut s, "snap.set", json!({"strength_guides": 30, "strength_points": 0, "strength_geometry": 0}));
    let ask = |s: &mut Session, x: f64| {
        let answer = run(s, "snap.at", json!({"page": 1, "x": x, "y": 3.0}));
        (answer["x"].as_f64().unwrap(), answer["y"].as_f64().unwrap())
    };
    // 0.2 inch is 19 points at 96 to the inch, within 30; 0.4 inch is 38, past it.
    assert!(at(ask(&mut s, 2.2), (2.0, 3.0)), "{:?}", ask(&mut s, 2.2));
    assert!(at(ask(&mut s, 2.4), (2.4, 3.0)));
    run(&mut s, "snap.set", json!({"guides": false}));
    assert!(at(ask(&mut s, 2.01), (2.01, 3.0)));
}

#[test]
fn moving_a_point_moves_the_shape_snapped_to_it_in_one_step_named_move_objects() {
    let (mut s, point, square) = point_and_snapped_square();
    let steps = s.history().unwrap().undo_len();
    let moved = run(&mut s, "guide.move", json!({"id": point, "x": 3.0, "y": 3.0}));
    assert_eq!(moved["moved"], json!(true), "{moved}");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one step for the point and the square");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Move Objects"));
    assert_eq!(points(&mut s), json!([{"id": point, "x": 3.0, "y": 3.0}]));
    assert!(at(pin(&s, square), (3.0, 3.0)), "the square follows: {:?}", pin(&s, square));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(points(&mut s), json!([{"id": point, "x": 2.0, "y": 3.0}]));
    assert!(at(pin(&s, square), (2.0, 3.0)), "one Undo puts both back: {:?}", pin(&s, square));
    // Both axes: a move up and right takes it along both.
    run(&mut s, "guide.move", json!({"id": point, "x": 4.5, "y": 5.25}));
    assert!(at(pin(&s, square), (4.5, 5.25)), "{:?}", pin(&s, square));
    assert_eq!(rows(&s, square).len(), 2, "still held");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_held_shape_moved_off_the_point_is_released_and_then_stays_when_the_point_moves() {
    let (mut s, point, square) = point_and_snapped_square();
    run(&mut s, "shape.move", json!({"ids": [square], "dx": 3.0, "dy": 0.0}));
    assert_eq!(rows(&s, square), Vec::new(), "released");
    run(&mut s, "guide.move", json!({"id": point, "x": 8.0, "y": 8.0}));
    assert!(at(pin(&s, square), (5.0, 3.0)), "{:?}", pin(&s, square));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_held_shape_copied_is_released() {
    let (mut s, point, square) = point_and_snapped_square();
    let copy = run(&mut s, "shape.duplicate", json!({"ids": [square]}));
    let copied = u32::try_from(copy["ids"][0].as_u64().unwrap()).unwrap();
    assert_eq!(rows(&s, copied), Vec::new());
    run(&mut s, "guide.move", json!({"id": point, "x": 8.0, "y": 8.0}));
    assert!(at(pin(&s, square), (8.0, 8.0)), "the original is still held");
    assert!(!at(pin(&s, copied), (8.0, 8.0)));
}

#[test]
fn moving_several_guides_by_one_offset_is_one_step_named_move_objects_a_line_across_its_own_direction_only() {
    // Census, step 3: dragging one of several selected guides 1 in right moved all three by 1 in (two points and a vertical line), one step Move Objects.
    let (mut s, [first, second, line]) = two_points_and_a_line();
    let steps = s.history().unwrap().undo_len();
    let answer = run(&mut s, "guide.move", json!({"ids": [first, second, line], "dx": 1.0, "dy": 2.0}));
    assert_eq!(answer["moved"], json!(true), "{answer}");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Move Objects"));
    assert_eq!(points(&mut s), json!([{"id": first, "x": 3.0, "y": 5.0}, {"id": second, "x": 6.0, "y": 3.0}]), "a point moves by both");
    assert_eq!(lines(&mut s), json!([{"id": line, "orientation": "vertical", "at": 5.0}]), "a vertical line by dx only");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(points(&mut s), json!([{"id": first, "x": 2.0, "y": 3.0}, {"id": second, "x": 5.0, "y": 1.0}]));
    assert_eq!(lines(&mut s), json!([{"id": line, "orientation": "vertical", "at": 4.0}]), "one Undo puts all three back");
}

#[test]
fn moving_several_guides_moves_a_horizontal_line_by_dy_and_the_shapes_held_to_them_follow() {
    let (mut s, point, square) = point_and_snapped_square();
    let level = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "horizontal", "at": 6.0})));
    run(&mut s, "guide.move", json!({"ids": [point, level], "dx": 1.0, "dy": 0.5}));
    assert_eq!(lines(&mut s), json!([{"id": level, "orientation": "horizontal", "at": 6.5}]));
    assert!(at(pin(&s, square), (3.0, 3.5)), "the square held to the point goes with it: {:?}", pin(&s, square));
}

#[test]
fn moving_several_guides_by_nothing_makes_no_step_and_bad_words_are_refused() {
    let (mut s, [first, second, line]) = two_points_and_a_line();
    let before = snapshot(&s);
    assert_eq!(run(&mut s, "guide.move", json!({"ids": [first, line], "dx": 0.0, "dy": 0.0}))["moved"], json!(false));
    let kept = snapshot(&s);
    assert_eq!((kept.document.as_ref(), kept.undo_steps), (before.document.as_ref(), before.undo_steps), "no step, nothing changed");
    let rectangle = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 7.0, "y": 6.0})));
    let before = snapshot(&s);
    for params in [
        json!({"ids": [first, second], "id": line, "dx": 1.0}),
        json!({"ids": [first, second], "at": 3.0, "dx": 1.0}),
        json!({"ids": [first, second], "x": 3.0, "y": 3.0}),
        json!({"ids": [first, second]}),
        json!({"ids": [first, 999], "dx": 1.0}),
        json!({"ids": [first, rectangle], "dx": 1.0}),
        json!({"ids": [], "dx": 1.0}),
        json!({"ids": [first], "dx": "far"}),
        json!({"ids": [first], "dx": 1.0e300}),
    ] {
        assert!(s.execute("guide.move", &params).is_err(), "{params}");
    }
    assert_eq!(snapshot(&s), before);
}

#[test]
fn deleting_a_free_point_is_one_step_named_delete() {
    let mut s = blank_session();
    let point = point_at(&mut s, 2.0, 3.0);
    let steps = s.history().unwrap().undo_len();
    run(&mut s, "guide.delete", json!({"id": point}));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Delete"));
    assert_eq!(points(&mut s), json!([]));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(points(&mut s), json!([{"id": point, "x": 2.0, "y": 3.0}]), "one Undo brings it back");
}

/// Whether an alignment cell of shape `id` names guide `guide` (`Sheet.<guide>!`): the hold itself, as the cells carry it.
fn names(s: &Session, id: u32, guide: u32) -> bool {
    let needle = format!("Sheet.{guide}!");
    let shape = s.document().unwrap().page(1).unwrap().shapes.iter().find(|sh| sh.id == id).unwrap().clone();
    ["AlignLeft", "AlignCenter", "AlignRight", "AlignBottom", "AlignMiddle", "AlignTop"]
        .iter()
        .any(|cell| shape.sheet.cell(cell).and_then(|c| c.formula.text()).is_some_and(|f| f.contains(&needle)))
}

/// A vertical line guide at x = 6 with a 1.5 inch wide rectangle dropped so that its left side comes to it and is held (Guides alone pull): the ids of the line and of the rectangle.
fn line_and_held_rectangle(s: &mut Session) -> (u32, u32) {
    only_guides(s);
    let line = id_of(&run(s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 6.0})));
    let dropped = run(s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.8, "y": 4.0, "snap": true}));
    let rectangle = id_of(&dropped);
    assert!(!rows(s, rectangle).is_empty(), "the rectangle is held to the line: {dropped}");
    (line, rectangle)
}

#[test]
fn deleting_a_point_a_square_is_held_to_leaves_the_square_where_it_is_in_one_step_named_delete() {
    // Census: Delete removed the point with no prompt, the square stayed at (2, 3), the step was Delete; one Ctrl+Z restored the point and the hold, so a
    // move of the point carried the square again.
    let (mut s, point, square) = point_and_snapped_square();
    assert!(names(&s, square, point) && !rows(&s, square).is_empty(), "the square is held");
    let steps = s.history().unwrap().undo_len();
    let answer = run(&mut s, "guide.delete", json!({"id": point}));
    assert_eq!(answer, json!({"page": 1, "id": point}));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Delete"));
    assert_eq!(points(&mut s), json!([]));
    assert!(at(pin(&s, square), (2.0, 3.0)), "the square stays where it is");
    assert!(!names(&s, square, point) && rows(&s, square).is_empty(), "and nothing holds it");
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(points(&mut s), json!([{"id": point, "x": 2.0, "y": 3.0}]), "one Undo brings the point back");
    assert!(names(&s, square, point) && !rows(&s, square).is_empty(), "and the hold");
    let steps = s.history().unwrap().undo_len();
    run(&mut s, "guide.move", json!({"id": point, "x": 3.0, "y": 3.0}));
    assert!(at(pin(&s, square), (3.0, 3.0)), "a move of the restored point carries the square");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Move Objects"));
}

#[test]
fn a_held_point_deleted_as_a_guide_or_as_a_shape_leaves_the_same_square() {
    let (mut by_guide, point, square) = point_and_snapped_square();
    let (mut by_shape, point_too, square_too) = point_and_snapped_square();
    assert_eq!((point, square), (point_too, square_too));
    run(&mut by_guide, "guide.delete", json!({"id": point}));
    run(&mut by_shape, "shape.delete", json!({"ids": [point]}));
    assert_eq!(snapshot(&by_guide).document, snapshot(&by_shape).document, "the same drawing");
}

#[test]
fn deleting_several_guides_takes_a_held_point_and_free_guides_in_one_step_and_leaves_the_square() {
    let (mut s, point, square) = point_and_snapped_square();
    let free_point = point_at(&mut s, 7.0, 1.0);
    let free_line = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "horizontal", "at": 8.0})));
    let steps = s.history().unwrap().undo_len();
    let answer = run(&mut s, "guide.delete", json!({"ids": [free_point, point, free_line]}));
    assert_eq!(answer, json!({"page": 1, "ids": [free_point, point, free_line]}));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Delete"));
    assert_eq!(points(&mut s), json!([]));
    assert_eq!(lines(&mut s), json!([]));
    assert!(at(pin(&s, square), (2.0, 3.0)) && rows(&s, square).is_empty());
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(points(&mut s).as_array().unwrap().len(), 2);
    assert_eq!(lines(&mut s).as_array().unwrap().len(), 1);
    assert!(names(&s, square, point), "one Undo brings the hold back too");
}

#[test]
fn deleting_a_line_guide_a_shape_is_glued_to_deletes_it_with_the_points_selected_with_it_and_the_shape_stays() {
    // Census, addendum: a square glued to a vertical guide, the line selected and Delete: it went with no prompt, the square stayed where it was, the step was Delete.
    let mut s = blank_session();
    let (line, rectangle) = line_and_held_rectangle(&mut s);
    let free_point = point_at(&mut s, 2.0, 1.0);
    let place = pin(&s, rectangle);
    let steps = s.history().unwrap().undo_len();
    let answer = run(&mut s, "guide.delete", json!({"ids": [free_point, line]}));
    assert_eq!(answer, json!({"page": 1, "ids": [free_point, line]}));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Delete"));
    assert_eq!((points(&mut s), lines(&mut s)), (json!([]), json!([])));
    assert!(at(pin(&s, rectangle), place), "the rectangle stays where it is");
    assert!(!names(&s, rectangle, line) && rows(&s, rectangle).is_empty(), "and nothing holds it");
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert!(names(&s, rectangle, line) && !rows(&s, rectangle).is_empty(), "one Undo brings the guides and the hold back");
    run(&mut s, "guide.move", json!({"id": line, "at": 7.0}));
    assert!(
        (pin(&s, rectangle).0 - (place.0 + 1.0)).abs() < 1e-6,
        "a move of the restored line carries the rectangle again: {:?}",
        pin(&s, rectangle)
    );
}

#[test]
fn deleting_one_line_guide_a_shape_is_glued_to_is_one_step_named_delete_too() {
    let mut s = blank_session();
    let (line, rectangle) = line_and_held_rectangle(&mut s);
    let place = pin(&s, rectangle);
    let steps = s.history().unwrap().undo_len();
    run(&mut s, "guide.delete", json!({"id": line}));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Delete"));
    assert!(at(pin(&s, rectangle), place) && rows(&s, rectangle).is_empty());
}

#[test]
fn deleting_a_line_guide_is_one_step_named_delete_as_a_points_is() {
    // Census, step 1: a single vertical line guide, Delete, the Undo caption Delete; one Ctrl+Z restored it.
    let mut s = blank_session();
    let line = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 4.0})));
    let steps = s.history().unwrap().undo_len();
    run(&mut s, "guide.delete", json!({"id": line}));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Delete"));
    assert_eq!(lines(&mut s), json!([]));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(lines(&mut s), json!([{"id": line, "orientation": "vertical", "at": 4.0}]), "one Undo brings it back");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Add Guide"));
}

#[test]
fn moving_a_line_guide_is_one_step_named_set_pin_and_a_points_move_stays_move_objects() {
    // Census, step 1: a single vertical line guide dragged 1 in right: the Undo caption was Set Pin. A point's was Move Objects (read earlier).
    let mut s = blank_session();
    let line = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 4.0})));
    let point = point_at(&mut s, 2.0, 3.0);
    let steps = s.history().unwrap().undo_len();
    run(&mut s, "guide.move", json!({"id": line, "at": 5.0}));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Set Pin"));
    run(&mut s, "guide.move", json!({"id": point, "x": 3.0, "y": 3.0}));
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Move Objects"));
}

/// Two points and a vertical line, as a page the census read with Select by Type › Guides: the ids of the first point, the second point and the line.
fn two_points_and_a_line() -> (Session, [u32; 3]) {
    let mut s = blank_session();
    let first = point_at(&mut s, 2.0, 3.0);
    let second = point_at(&mut s, 5.0, 1.0);
    let line = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 4.0})));
    (s, [first, second, line])
}

#[test]
fn deleting_several_guides_is_one_step_named_delete_and_one_undo_brings_them_all_back() {
    let (mut s, ids) = two_points_and_a_line();
    let steps = s.history().unwrap().undo_len();
    let answer = run(&mut s, "guide.delete", json!({"ids": ids}));
    assert_eq!(answer, json!({"page": 1, "ids": ids}));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Delete"));
    assert_eq!(points(&mut s), json!([]));
    assert_eq!(lines(&mut s), json!([]));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(points(&mut s).as_array().unwrap().len(), 2, "one Undo brings both points back");
    assert_eq!(lines(&mut s).as_array().unwrap().len(), 1, "and the line");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Add Guide"), "the step before it is the last guide made");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn deleting_several_guides_names_each_once_and_leaves_the_others() {
    let (mut s, [first, second, line]) = two_points_and_a_line();
    let answer = run(&mut s, "guide.delete", json!({"ids": [second, first, second], "page": 1}));
    assert_eq!(answer, json!({"page": 1, "ids": [second, first]}));
    assert_eq!(points(&mut s), json!([]));
    assert_eq!(lines(&mut s).as_array().unwrap().len(), 1, "the line is left");
    assert_eq!(id_of(&lines(&mut s)[0]), line);
}

#[test]
fn deleting_several_guides_refuses_a_shape_that_is_no_guide_a_missing_one_and_id_with_ids() {
    let (mut s, [first, second, _]) = two_points_and_a_line();
    let rectangle = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 7.0, "y": 6.0})));
    let before = snapshot(&s);
    for params in [
        json!({"ids": [first, rectangle]}),
        json!({"ids": [first, 999]}),
        json!({"ids": [first], "id": second}),
        json!({"ids": []}),
        json!({"ids": "all"}),
        json!({"ids": [first], "page": 9}),
    ] {
        assert!(s.execute("guide.delete", &params).is_err(), "{params}");
    }
    assert_eq!(snapshot(&s), before);
}

#[test]
fn select_by_type_guides_takes_a_point_with_the_line_guides_and_makes_no_step() {
    let mut s = blank_session();
    let point = point_at(&mut s, 2.0, 3.0);
    let line = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 5.0})));
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 7.0, "y": 6.0}));
    let steps = s.history().unwrap().undo_len();
    let taken = run(&mut s, "select.by_type", json!({"page": 1, "types": ["guide"]}));
    let mut ids: Vec<u64> = taken["ids"].as_array().unwrap().iter().filter_map(Value::as_u64).collect();
    ids.sort_unstable();
    assert_eq!(ids, vec![u64::from(point), u64::from(line)], "{taken}");
    assert_eq!(s.history().unwrap().undo_len(), steps);
}

#[test]
fn a_point_is_left_out_of_an_exported_picture() {
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 7.0, "y": 6.0}));
    let write = |s: &mut Session, name: &str| {
        let path = dir.path(name);
        run(s, "file.export", json!({"path": path}));
        std::fs::read(path).unwrap()
    };
    let without = write(&mut s, "without.svg");
    point_at(&mut s, 2.0, 3.0);
    assert_eq!(write(&mut s, "with.svg"), without, "the page and its extents are as they were");
}
