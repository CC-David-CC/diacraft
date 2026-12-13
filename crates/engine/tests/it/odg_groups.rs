//! Groups saved to an `.odg` through the commands. `shape.group` of new shapes is written as a `draw:g` and reads back as the session has it, and a group of the file
//! is moved and deleted. A shape of the file put into a group or taken out of one is `odg_regroup.rs`.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_render::{Renderer, View};
use serde_json::{Value, json};

use crate::odg_build::{Dir, Drawing, open_drawing, rect, same_frame};
use crate::odg_file::{assert_saves_again_as_no_edit, four, frame_at, save};
use crate::run;

/// The first page drawn at 50 pixels to the inch, on white paper: its size and its premultiplied pixels.
fn drawn(doc: &Document) -> (u32, u32, Vec<u8>) {
    let page = doc.pages.get(0).unwrap().id;
    let view = View::fit_page(doc, page, 50.0).unwrap();
    let mut renderer = Renderer::new();
    renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
    let frame = renderer.render(doc, page, &view);
    assert!(frame.skipped.is_empty(), "everything was drawn: {:?}", frame.skipped);
    (frame.width, frame.height, frame.rgba_premul)
}

/// The file `a.odg` read into a session of its own.
fn reopened(dir: &Dir) -> Session {
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path("a.odg") }));
    again
}

/// Asserts that the drawing the file holds draws as the session's does, to the hundredths of a millimetre a path is written in.
#[track_caller]
fn assert_draws_alike(made: &Document, read: &Document, what: &str) {
    let (a, b) = (drawn(made), drawn(read));
    assert_eq!((a.0, a.1), (b.0, b.1), "{what}: the picture's size");
    let worst = a.2.iter().zip(b.2.iter()).map(|(x, y)| (i32::from(*x) - i32::from(*y)).abs()).max().unwrap_or(0);
    assert!(worst <= 8, "{what}: the file draws it differently from the session (the worst channel differs by {worst})");
}

/// The shapes of the first page by name, in drawing order, groups and members in the pre-order of the file: `Name/Name` for a member.
fn tree(doc: &Document) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack: Vec<(String, &diacraft_doc::ShapeList)> = vec![(String::new(), &doc.pages.get(0).unwrap().shapes)];
    // A walk by hand, last first: the members of a group before the shapes after it.
    let mut pending: Vec<(String, &std::sync::Arc<diacraft_doc::Shape>)> = Vec::new();
    while let Some((prefix, list)) = stack.pop() {
        pending.extend(list.iter().rev().map(|s| (prefix.clone(), s)));
        while let Some((prefix, shape)) = pending.pop() {
            let name = shape.name_u.as_deref().unwrap_or("-").to_owned();
            out.push(format!("{prefix}{name}"));
            if !shape.children.is_empty() {
                pending.extend(shape.children.iter().rev().map(|s| (format!("{prefix}{name}/"), s)));
            }
        }
    }
    out
}

fn notes(saved: &Value) -> &[Value] {
    saved["notes"].as_array().unwrap_or_else(|| panic!("a save of an .odg has `notes`: {saved}"))
}

/// `shape.group` of new shapes (dropped from three stencils): saved as a `draw:g`, read back with the same tree, drawn as the session draws it, and saved again as no
/// edit; the members' formulas of the group come back, which the note of what a LibreOffice save drops says, and the three links to masters are no trigger of the note about a
/// group's frame.
#[test]
fn a_group_of_dropped_shapes_is_saved_as_a_draw_g_and_reads_back_as_the_session_has_it() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let a = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 0, "x": 6.0, "y": 6.0 }));
    let b = run(&mut s, "shape.drop", json!({ "master": "arrows.right", "stencil": "arrows", "page": 0, "x": 8.0, "y": 7.0 }));
    let c = run(&mut s, "shape.drop", json!({ "master": "decorative.star-5", "stencil": "decorative", "page": 0, "x": 7.0, "y": 8.5 }));
    let grouped = run(&mut s, "shape.group", json!({ "page": 0, "ids": [a["id"], b["id"], c["id"]] }));
    assert_eq!(grouped["members"], 3);
    let saved = save(&mut s);
    assert_eq!(saved["edited"], true);
    let others: Vec<&Value> = notes(&saved).iter().filter(|n| n["class"] != "libreoffice_would_drop").collect();
    assert!(others.is_empty(), "the three members are instances of masters, which is no trigger of the note: {saved}");
    assert_eq!(saved["warning_count"], 0, "{saved}");
    let again = reopened(&dir);
    assert_eq!(tree(again.document().unwrap()).len(), 4 + 1 + 3, "the four of the file, the group and its three");
    assert_eq!(tree(s.document().unwrap()).len(), tree(again.document().unwrap()).len());
    assert_draws_alike(s.document().unwrap(), again.document().unwrap(), "the group");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// A group inside a group, with a shape beside it, and a new shape dropped after both: written nested, read back as the tree the session has.
#[test]
fn a_group_in_a_group_is_saved_nested_and_a_shape_dropped_after_it_follows_it() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let a = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 0, "x": 6.0, "y": 6.0 }));
    let b = run(&mut s, "shape.drop", json!({ "master": "ellipse", "page": 0, "x": 8.0, "y": 7.0 }));
    let inner = run(&mut s, "shape.group", json!({ "page": 0, "ids": [a["id"], b["id"]] }));
    let c = run(&mut s, "shape.drop", json!({ "master": "diamond", "page": 0, "x": 6.0, "y": 9.0 }));
    run(&mut s, "shape.group", json!({ "page": 0, "ids": [inner["id"], c["id"]] }));
    run(&mut s, "shape.drop", json!({ "master": "triangle", "page": 0, "x": 3.0, "y": 9.0 }));
    save(&mut s);
    let again = reopened(&dir);
    assert_eq!(tree(s.document().unwrap()).len(), tree(again.document().unwrap()).len(), "{:?}", tree(again.document().unwrap()));
    assert_draws_alike(s.document().unwrap(), again.document().unwrap(), "the nested groups");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// A group of the file (the one just saved, read again) is moved and then deleted: the members follow the move on the page, and a delete takes the group with them.
#[test]
fn a_saved_group_is_moved_and_deleted() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let a = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 0, "x": 6.0, "y": 6.0 }));
    let b = run(&mut s, "shape.drop", json!({ "master": "ellipse", "page": 0, "x": 8.0, "y": 7.0 }));
    let g = run(&mut s, "shape.group", json!({ "page": 0, "ids": [a["id"], b["id"]] }));
    save(&mut s);
    let mut s = reopened(&dir);
    let group = s.document().unwrap().pages.get(0).unwrap().shapes.get(4).unwrap().id;
    run(&mut s, "shape.move", json!({ "ids": [group], "dx": 1.0, "dy": -0.5 }));
    let saved = save(&mut s);
    assert_eq!(saved["edited"], true, "{saved}");
    let moved = reopened(&dir);
    assert_draws_alike(s.document().unwrap(), moved.document().unwrap(), "the moved group");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    run(&mut s, "shape.delete", json!({ "ids": [group], "page": 0 }));
    let saved = save(&mut s);
    assert_eq!(saved["edited"], true, "{saved}");
    assert_eq!(tree(reopened(&dir).document().unwrap()).len(), 4, "the group and its members are gone");
    let _ = g;
}

/// The review: a group's own text was dropped with no word (a group of new shapes with `shape.set_text` on it saved with no warning and read back with
/// none), and was then refused in words. ORG.GROUPS.ODG: **R45 writes it as one more member of the group, its face**, so the save is made and the file reads back with the
/// group's text, for a group of new shapes and for a group of the file; a save of what was read is no edit.
#[test]
fn the_text_of_a_group_is_saved_in_its_face_and_never_dropped() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let a = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 0, "x": 6.0, "y": 6.0 }));
    let b = run(&mut s, "shape.drop", json!({ "master": "ellipse", "page": 0, "x": 8.0, "y": 7.0 }));
    let g = run(&mut s, "shape.group", json!({ "page": 0, "ids": [a["id"], b["id"]] }));
    run(&mut s, "shape.set_text", json!({ "id": g["id"], "text": "the group says" }));
    let saved = save(&mut s);
    assert_eq!(saved["edited"], true, "{saved}");
    let mut s = reopened(&dir);
    let text_of = |s: &Session, at: usize| {
        let doc = s.document().unwrap();
        let page = doc.pages.get(0).unwrap();
        diacraft_engine::draw::text_view(doc, page.id, page.shapes.get(at).unwrap().id).unwrap().chars
    };
    assert_eq!(text_of(&s, 4), "the group says");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    // A group of the file: a text set on it is saved too.
    let group = s.document().unwrap().pages.get(0).unwrap().shapes.get(4).unwrap().id;
    run(&mut s, "shape.set_text", json!({ "id": group, "text": "and again" }));
    assert_eq!(save(&mut s)["edited"], true);
    assert_eq!(text_of(&reopened(&dir), 4), "and again");
}

/// The review: a new group that is turned or flipped saves and reads back so; a turn of a group of the file is written there, and
/// so is a flip of it (its members take the mirrors).
#[test]
fn a_turn_and_a_flip_of_a_group_of_the_file_are_written() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let a = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 0, "x": 6.0, "y": 6.0 }));
    let b = run(&mut s, "shape.drop", json!({ "master": "ellipse", "page": 0, "x": 8.0, "y": 7.0 }));
    let g = run(&mut s, "shape.group", json!({ "page": 0, "ids": [a["id"], b["id"]] }));
    run(&mut s, "shape.flip", json!({ "ids": [g["id"]], "axis": "horizontal" }));
    assert_eq!(save(&mut s)["edited"], true, "a new flipped group saves");
    let mut s = reopened(&dir);
    let group = s.document().unwrap().pages.get(0).unwrap().shapes.get(4).unwrap().id;
    assert_eq!(crate::odg_file::number(s.document().unwrap(), 0, 4, "FlipX"), 1.0, "read back flipped");
    run(&mut s, "shape.rotate", json!({ "ids": [group], "angle": 30 }));
    assert_eq!(save(&mut s)["edited"], true, "a turn of a group of the file is written");
    let again = reopened(&dir);
    same_frame(frame_at(s.document().unwrap(), 0, 4), frame_at(again.document().unwrap(), 0, 4), "the turned group");
    let mut s = reopened(&dir);
    let group = s.document().unwrap().pages.get(0).unwrap().shapes.get(4).unwrap().id;
    run(&mut s, "shape.flip", json!({ "ids": [group], "axis": "vertical" }));
    let flipped = frame_at(s.document().unwrap(), 0, 4);
    let done = save(&mut s);
    assert_eq!((&done["edited"], &done["warning_count"]), (&json!(true), &json!(0)), "a flip of a group of the file is written: {done}");
    let again = reopened(&dir);
    same_frame(flipped, frame_at(again.document().unwrap(), 0, 4), "the flipped group");
    for flip in ["FlipX", "FlipY"] {
        let held = |s: &Session| crate::odg_file::number(s.document().unwrap(), 0, 4, flip);
        assert_eq!(held(&s), held(&again), "{flip}");
    }
    assert_eq!(save(&mut s)["edited"], false, "saved again, it is no edit");
}

/// The shape `id` of the first page, at any depth.
#[track_caller]
fn shape_of(s: &Session, id: u32) -> std::sync::Arc<diacraft_doc::Shape> {
    let mut stack: Vec<_> = s.document().unwrap().pages.get(0).unwrap().shapes.iter().cloned().collect();
    while let Some(shape) = stack.pop() {
        if shape.id == id {
            return shape;
        }
        stack.extend(shape.children.iter().cloned());
    }
    panic!("no shape {id}")
}

/// The `ID` of the shape named `name` on the first page, at any depth.
#[track_caller]
fn id_of_name(s: &Session, name: &str) -> u32 {
    let mut stack: Vec<_> = s.document().unwrap().pages.get(0).unwrap().shapes.iter().cloned().collect();
    while let Some(shape) = stack.pop() {
        if shape.name_u.as_deref() == Some(name) {
            return shape.id;
        }
        stack.extend(shape.children.iter().cloned());
    }
    panic!("no shape named {name}")
}

/// The number the cell `name` of the sheet of the shape `id` holds.
#[track_caller]
fn cell_number(s: &Session, id: u32, name: &str) -> f64 {
    shape_of(s, id)
        .sheet
        .cell(name)
        .and_then(|c| c.value.as_ref().and_then(diacraft_doc::Value::number))
        .unwrap_or_else(|| panic!("no number in {name}"))
}

/// The connection point of row `ix` of the shape `id`: its formulas (`None` for a constant) and numbers, `[X, Y]`.
#[track_caller]
fn connection_point(s: &Session, id: u32, ix: u32) -> [(Option<String>, f64); 2] {
    let shape = shape_of(s, id);
    let section = shape.sheet.sections.iter().find(|x| x.name.as_str() == "Connection").expect("a Connection section");
    let row = section.rows.iter().find(|r| r.ix == Some(ix)).unwrap_or_else(|| panic!("no row {ix}"));
    ["X", "Y"].map(|name| {
        let cell = row.cells.get(name).unwrap_or_else(|| panic!("row {ix} has no {name}"));
        let number = cell.value.as_ref().and_then(diacraft_doc::Value::number).unwrap_or_else(|| panic!("row {ix} has no number in {name}"));
        (cell.formula.text().map(str::to_owned), number)
    })
}

/// Asserts the point's formulas and numbers.
#[track_caller]
fn assert_point(got: &[(Option<String>, f64); 2], want: [(Option<&str>, f64); 2], what: &str) {
    for (axis, (got, want)) in ["X", "Y"].iter().zip(got.iter().zip(want)) {
        assert_eq!(got.0.as_deref(), want.0, "{what}: the formula of {axis}");
        assert!((got.1 - want.1).abs() < 1e-6, "{what}: {axis} is {} and not {}", got.1, want.1);
    }
}

/// A group another program made (`name` is its `draw:name`, if any) of two 2 by 2 in rectangles side by side, whose left one is moved by (`dx`, `dy`) inches, so that the
/// group's lower left corner moves. The points the reader gives a `draw:g` (top, left, bottom, right) are then expected on the sides of the new frame of (`width`, `height`) in,
/// the save's check names no difference, and a reopen gives the same points.
#[track_caller]
fn side_points_after_a_member_move(name: &str, (dx, dy): (f64, f64), (width, height): (f64, f64)) {
    // 2 in are 5.08 cm.
    let members = [rect("left", (5.08, 5.08, 5.08, 5.08), ""), rect("right", (10.16, 5.08, 5.08, 5.08), "")].concat();
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&format!("<draw:g{name}>{members}</draw:g>")));
    let group = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
    let left = id_of_name(&s, "left");
    run(&mut s, "shape.move", json!({ "ids": [left], "dx": dx, "dy": dy }));
    assert!((cell_number(&s, group, "Width") - width).abs() < 1e-6 && (cell_number(&s, group, "Height") - height).abs() < 1e-6);
    let want = [
        [(Some("Width*0.5"), width / 2.0), (Some("Height"), height)],
        [(None, 0.0), (Some("Height*0.5"), height / 2.0)],
        [(Some("Width*0.5"), width / 2.0), (None, 0.0)],
        [(Some("Width"), width), (Some("Height*0.5"), height / 2.0)],
    ];
    let check = |s: &Session, group: u32, when: &str| {
        for (ix, (want, side)) in (0u32..).zip(want.into_iter().zip(["top", "left", "bottom", "right"])) {
            assert_point(&connection_point(s, group, ix), want, &format!("{when}, the {side} point"));
        }
    };
    check(&s, group, "after the move");
    let saved = save(&mut s);
    assert_eq!(saved["edited"], true, "{saved}");
    let again = reopened(&dir);
    let group_again = again.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
    check(&again, group_again, "read again");
    assert_draws_alike(s.document().unwrap(), again.document().unwrap(), "the group with a moved member");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// V154 (the bullet on a connection point with a 0 across a side; the owner's ruling): a member moved right and down takes the group's lower left corner with
/// it, and the left and bottom points stay on their sides.
#[test]
fn a_member_moved_right_and_down_leaves_a_groups_side_points_on_their_sides() {
    side_points_after_a_member_move(" draw:name=\"G\"", (1.0, -1.0), (3.0, 3.0));
}

/// The same for a group with no name, whose corner goes left and down.
#[test]
fn a_member_moved_left_and_down_leaves_the_side_points_of_a_group_with_no_name_on_their_sides() {
    side_points_after_a_member_move("", (-0.5, -0.75), (4.5, 2.75));
}

/// A group made in DiaCraft whose points are formulas on both axes is refitted as it was before: the formulas stay and are worked out on the new frame.
#[test]
fn a_group_whose_points_are_formulas_on_both_axes_is_refitted_as_before() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let a = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 0, "x": 6.0, "y": 6.0 }));
    let b = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 0, "x": 8.0, "y": 6.0 }));
    let g = run(&mut s, "shape.group", json!({ "page": 0, "ids": [a["id"], b["id"]] }));
    run(&mut s, "sheet.add_section", json!({ "id": g["id"], "section": "Connections" }));
    run(&mut s, "sheet.add_row", json!({ "id": g["id"], "section": "Connections" }));
    for (cell, formula) in
        [("Connections.X1", "Width*0.5"), ("Connections.Y1", "Height"), ("Connections.X2", "Width"), ("Connections.Y2", "Height*0.5")]
    {
        run(&mut s, "sheet.set_cell", json!({ "id": g["id"], "cell": cell, "formula": formula }));
    }
    let group = u32::try_from(g["id"].as_u64().unwrap()).unwrap();
    let was = (cell_number(&s, group, "Width"), cell_number(&s, group, "Height"));
    run(&mut s, "shape.move", json!({ "ids": [a["id"]], "dx": -1.0, "dy": -1.0 }));
    let (w, h) = (cell_number(&s, group, "Width"), cell_number(&s, group, "Height"));
    assert!((w - (was.0 + 1.0)).abs() < 1e-6 && (h - (was.1 + 1.0)).abs() < 1e-6, "the group is its members' box: {was:?} then {:?}", (w, h));
    assert_point(&connection_point(&s, group, 0), [(Some("Width*0.5"), w / 2.0), (Some("Height"), h)], "the first point");
    assert_point(&connection_point(&s, group, 1), [(Some("Width"), w), (Some("Height*0.5"), h / 2.0)], "the second point");
}
