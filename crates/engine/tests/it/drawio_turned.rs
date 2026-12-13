//! A draw.io annotation turned by `direction`, a label on a flipped shape, and draw.io's older Or and Summing Function (S-R57).
//! The files are composed in code, opened as a draw.io file is, looked at on
//! the page (where the bracket's long side and the text block are, in px from the middle of the cell's box, y down), saved as `.drawio` and opened again.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, Section, Shape};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, shape_corners, text_block_place};
use serde_json::json;

use crate::drawio_library::{box_of, cell_of, close, counted, file_of, formula, lab, link, master_name, number, opened, own_points, shapes, user};
use crate::drawio_save_shapes::{key_of, reopen, save, style_of};
use crate::{check_session, run};

const A1: &str = "shape=mxgraph.flowchart.annotation_1;align=left;html=1;whiteSpace=wrap;";
const A2: &str = "shape=mxgraph.flowchart.annotation_2;align=left;labelPosition=right;html=1;whiteSpace=wrap;";

fn page_of(doc: &Document) -> u32 {
    doc.first_foreground_page().expect("a page").id
}

/// A place of the page (drawing units, y up) as px from the middle of the shape's box, y down.
fn rel(shape: &Shape, p: (f64, f64)) -> (f64, f64) {
    let (cx, cy) = (number(shape, "PinX"), number(shape, "PinY"));
    (((p.0 - cx) * 100.0 * 100.0).round() / 100.0, ((cy - p.1) * 100.0 * 100.0).round() / 100.0)
}

/// The bracket's long side: the shape's own x = 0 side, as its two ends from the middle of the box in px, y down, the left one first (the upper one first when they are level).
fn long_side(doc: &Document, shape: &Shape) -> [(f64, f64); 2] {
    let corners = shape_corners(doc, page_of(doc), shape.id).expect("the shape's corners");
    let mut ends = [rel(shape, corners[0]), rel(shape, corners[3])];
    ends.sort_by(|a, b| a.partial_cmp(b).expect("numbers"));
    ends
}

/// The text block on the page: left, top, right and bottom in px from the middle of the box, y down.
fn block(doc: &Document, shape: &Shape) -> [f64; 4] {
    let place = text_block_place(doc, page_of(doc), shape.id).expect("a text block");
    let points: Vec<(f64, f64)> = place.corners.iter().map(|p| rel(shape, *p)).collect();
    let low = |f: fn(&(f64, f64)) -> f64| points.iter().map(f).fold(f64::INFINITY, f64::min);
    let high = |f: fn(&(f64, f64)) -> f64| points.iter().map(f).fold(f64::NEG_INFINITY, f64::max);
    [low(|p| p.0), low(|p| p.1), high(|p| p.0), high(|p| p.1)]
}

/// The way the text on the page runs, in degrees, counterclockwise: 0 for level text, −30 for text turned 30° clockwise.
fn text_runs(doc: &Document, shape: &Shape) -> f64 {
    text_block_place(doc, page_of(doc), shape.id).expect("a text block").direction.to_degrees()
}

/// A cell's value in degrees, 0 for a cell the shape does not hold.
fn degrees(shape: &Shape, cell: &str) -> f64 {
    shape.sheet.cells.get(cell).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or(0.0).to_degrees()
}

/// Whether the shape holds a cell of its own (not the master's).
fn own_cell(shape: &Shape, cell: &str) -> bool {
    shape.sheet.cells.get(cell).is_some_and(|c| c.origin() == diacraft_doc::Origin::Local)
}

fn same(a: [f64; 4], b: [f64; 4], what: &str) {
    for (x, y) in a.iter().zip(b) {
        assert!((x - y).abs() < 0.011, "{what}: {a:?} is not {b:?}");
    }
}

fn same_ends(a: [(f64, f64); 2], b: [(f64, f64); 2], what: &str) {
    same([a[0].0, a[0].1, a[1].0, a[1].1], [b[0].0, b[0].1, b[1].0, b[1].1], what);
}

/// The one shape of a file of one annotation with `style`, opened as the window opens it.
fn annotation(style: &str, label: &str, w: f64, h: f64) -> (Session, crate::native_common::Dir, serde_json::Value) {
    opened("turned.drawio", &file_of(&lab("a", style, label, 100.0, 100.0, w, h)))
}

/// The keys `spacingLeft`, `spacingRight`, `spacingTop` and `spacingBottom` of the cell `id`.
fn margins(xml: &str, id: &str) -> [f64; 4] {
    ["spacingLeft", "spacingRight", "spacingTop", "spacingBottom"].map(|key| key_of(xml, id, key).map_or(f64::NAN, |v| v.parse().expect("a number")))
}

// ------------------------------------------------------------------------------------------------------------------------------------------------: the open and the save

/// What the table says of each direction: the size in inches, `Angle` and `TxtAngle` in degrees (`None`: none of the shape's own), the text block's size in inches, the kept
/// word, the bracket's long side and the block on the page (px from the middle of the box, y down).
type V23Row = (&'static str, (f64, f64), f64, Option<f64>, (f64, f64), Option<&'static str>, [(f64, f64); 2], [f64; 4]);

const V23: [V23Row; 4] = [
    ("", (1.0, 0.6), 0.0, None, (0.9, 0.6), None, [(-50.0, -30.0), (-50.0, 30.0)], [-40.0, -30.0, 50.0, 30.0]),
    ("direction=south;", (0.6, 1.0), -90.0, Some(90.0), (1.0, 0.54), Some("south"), [(-50.0, -30.0), (50.0, -30.0)], [-50.0, -24.0, 50.0, 30.0]),
    ("direction=west;", (1.0, 0.6), 180.0, Some(180.0), (0.9, 0.6), Some("west"), [(50.0, -30.0), (50.0, 30.0)], [-50.0, -30.0, 40.0, 30.0]),
    ("direction=north;", (0.6, 1.0), 90.0, Some(-90.0), (1.0, 0.54), Some("north"), [(-50.0, 30.0), (50.0, 30.0)], [-50.0, -30.0, 50.0, 24.0]),
];

/// An annotation turned by `direction` opens as the master, turned, in the cell's box: the frame, the label level, and the report counts it as drawn.
#[test]
fn dlib_v23_each_direction_opens_the_annotation_turned_in_the_cells_box() {
    for (keys, (w, h), angle, text_angle, (block_w, block_h), turned, side, on_page) in V23 {
        let (s, _dir, result) = annotation(&format!("{A1}{keys}"), "Check the totals", 100.0, 60.0);
        let doc = s.document().unwrap();
        let all = shapes(doc);
        assert_eq!(all.len(), 1, "{keys}");
        let shape = &all[0];
        assert_eq!(master_name(doc, shape).as_deref(), Some("Text Annotation"), "{keys}: an instance of the Text Annotation");
        close(number(shape, "Width"), w, &format!("{keys} Width"));
        close(number(shape, "Height"), h, &format!("{keys} Height"));
        close(number(shape, "PinX"), 1.5, &format!("{keys} PinX"));
        close(degrees(shape, "Angle"), angle, &format!("{keys} Angle"));
        match text_angle {
            Some(turn) => close(degrees(shape, "TxtAngle"), turn, &format!("{keys} TxtAngle")),
            None => assert!(!own_cell(shape, "TxtAngle"), "{keys}: none of its own"),
        }
        assert_eq!(user(shape, "drawio_shape").as_deref(), Some("mxgraph.flowchart.annotation_1"), "{keys}");
        assert_eq!(user(shape, "drawio_turned").as_deref(), turned, "{keys}");
        assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(1), "{keys}");
        assert_eq!(counted(&result, "drawio_shape_approximated"), None, "{keys}");
        let place = text_block_place(doc, page_of(doc), shape.id).expect("a text block");
        close(place.width, block_w, &format!("{keys} the block's width"));
        close(place.height, block_h, &format!("{keys} the block's height"));
        same_ends(long_side(doc, shape), side, &format!("{keys}: the bracket's long side"));
        same(block(doc, shape), on_page, &format!("{keys}: the text block"));
        close(text_runs(doc, shape), 0.0, &format!("{keys}: the label reads level"));
        assert_eq!(check_session(&s), Ok(()), "{keys}");
    }
}

/// Each drawing of saved with no edit holds the cell as it was, with the margins that leave the bracket's side the larger one, and opened again is the shape; saved
/// and opened three times over, it is the same.
#[test]
fn dlib_v24_each_direction_is_saved_as_it_was_and_stays_so() {
    let margins_of = [[18.33, 8.33, 5.56, 5.56], [8.33, 8.33, 11.56, 5.56], [8.33, 18.33, 5.56, 5.56], [8.33, 8.33, 5.56, 11.56]];
    for ((keys, (w, h), angle, text_angle, _, turned, side, _), want) in V23.into_iter().zip(margins_of) {
        let (s, _dir, _) = annotation(&format!("{A1}{keys}"), "Check the totals", 100.0, 60.0);
        let first = s.document().unwrap();
        let (mut xml, _) = save(first);
        let id = cell_of(first);
        let first_style = style_of(&xml, &id);
        assert_eq!(key_of(&xml, &id, "shape").as_deref(), Some("mxgraph.flowchart.annotation_1"), "{keys}: {first_style}");
        assert_eq!(box_of(&xml, &id), [100.0, 100.0, 100.0, 60.0], "{keys}");
        for key in ["rotation", "flipH", "flipV", "horizontal", "labelPosition", "points"] {
            assert_eq!(key_of(&xml, &id, key), None, "{keys}: no {key}: {first_style}");
        }
        assert_eq!(key_of(&xml, &id, "direction").as_deref(), turned, "{keys}: {first_style}");
        let got = margins(&xml, &id);
        for (g, m) in got.iter().zip(want) {
            assert!((g - m).abs() < 0.011, "{keys}: margins {got:?} are not {want:?}: {first_style}");
        }
        for round in 1..=3 {
            let back = reopen(&xml);
            let shape = shapes(&back).remove(0);
            assert_eq!(master_name(&back, &shape).as_deref(), Some("Text Annotation"), "{keys} round {round}");
            close(number(&shape, "Width"), w, &format!("{keys} round {round} Width"));
            close(number(&shape, "Height"), h, &format!("{keys} round {round} Height"));
            close(degrees(&shape, "Angle"), angle, &format!("{keys} round {round} Angle"));
            if let Some(turn) = text_angle {
                close(degrees(&shape, "TxtAngle"), turn, &format!("{keys} round {round} TxtAngle"));
            }
            assert_eq!(user(&shape, "drawio_turned").as_deref(), turned, "{keys} round {round}");
            same_ends(long_side(&back, &shape), side, &format!("{keys} round {round}: the long side"));
            let (again, _) = save(&back);
            let id = cell_of(&back);
            assert_eq!(style_of(&again, &id), first_style, "{keys} round {round}: the same style");
            assert_eq!(box_of(&again, &id), [100.0, 100.0, 100.0, 60.0], "{keys} round {round}");
            xml = again;
        }
    }
}

/// `direction` with `rotation`: the turn of the direction and the file's turn are added in `Angle`, and the label reads turned by the file's alone; saved, the same two keys come back.
#[test]
fn dlib_v25_a_direction_with_a_rotation_keeps_both() {
    for (way, angle, text_angle, (w, h)) in
        [("west", 150.0, 180.0, (1.0, 0.6)), ("south", -120.0, 90.0, (0.6, 1.0)), ("north", 60.0, -90.0, (0.6, 1.0))]
    {
        let (s, _dir, _) = annotation(&format!("{A1}direction={way};rotation=30;"), "Check the totals", 100.0, 60.0);
        let doc = s.document().unwrap();
        let shape = shapes(doc).remove(0);
        close(degrees(&shape, "Angle"), angle, &format!("{way} Angle"));
        close(degrees(&shape, "TxtAngle"), text_angle, &format!("{way} TxtAngle"));
        close(number(&shape, "Width"), w, way);
        close(number(&shape, "Height"), h, way);
        close(text_runs(doc, &shape), -30.0, &format!("{way}: the label reads turned 30 degrees clockwise"));
        let (xml, _) = save(doc);
        let id = cell_of(doc);
        assert_eq!(key_of(&xml, &id, "direction").as_deref(), Some(way), "{}", style_of(&xml, &id));
        assert_eq!(key_of(&xml, &id, "rotation").as_deref(), Some("30"), "{}", style_of(&xml, &id));
        assert_eq!(box_of(&xml, &id), [100.0, 100.0, 100.0, 60.0], "{way}");
    }
}

/// One case: the file's keys, the frame's `FlipX` and `FlipY`, `TxtAngle` in degrees and the bracket's long side on the page.
type FlipCase = (&'static str, (bool, bool), f64, [(f64, f64); 2]);

/// The two flips change places for `south` and `north`, and the file's `direction`, its one flip and no `rotation` come back.
#[test]
fn dlib_v26_the_flips_of_a_turned_annotation_are_the_files_and_come_back() {
    // The keys, the frame's flips, `TxtAngle` and the bracket's long side on the page (px from the middle of the box).
    let cases: [FlipCase; 3] = [
        ("direction=south;flipV=1;", (true, false), -90.0, [(-50.0, 30.0), (50.0, 30.0)]),
        ("direction=south;flipH=1;", (false, true), -90.0, [(-50.0, -30.0), (50.0, -30.0)]),
        ("direction=west;flipH=1;", (true, false), 180.0, [(-50.0, -30.0), (-50.0, 30.0)]),
    ];
    for (keys, (flip_x, flip_y), text_angle, side) in cases {
        let (s, _dir, _) = annotation(&format!("{A1}{keys}"), "Check the totals", 100.0, 60.0);
        let doc = s.document().unwrap();
        let shape = shapes(doc).remove(0);
        assert_eq!(own_cell(&shape, "FlipX") && number(&shape, "FlipX") != 0.0, flip_x, "{keys} FlipX");
        assert_eq!(own_cell(&shape, "FlipY") && number(&shape, "FlipY") != 0.0, flip_y, "{keys} FlipY");
        close(degrees(&shape, "TxtAngle"), text_angle, &format!("{keys} TxtAngle"));
        same_ends(long_side(doc, &shape), side, &format!("{keys}: the long side"));
        close(text_runs(doc, &shape), 0.0, &format!("{keys}: level"));
        if keys.starts_with("direction=south;flipV") {
            same(block(doc, &shape), [-50.0, -30.0, 50.0, 24.0], keys);
        }
        let (xml, _) = save(doc);
        let id = cell_of(doc);
        let style = style_of(&xml, &id);
        let (word, flip) = keys.trim_end_matches(';').split_once(';').expect("two keys");
        assert_eq!(key_of(&xml, &id, "direction").as_deref(), word.strip_prefix("direction="), "{style}");
        let (key, other) = if flip.starts_with("flipH") { ("flipH", "flipV") } else { ("flipV", "flipH") };
        assert_eq!(key_of(&xml, &id, key).as_deref(), Some("1"), "{style}");
        assert_eq!(key_of(&xml, &id, other), None, "{style}");
        assert_eq!(key_of(&xml, &id, "rotation"), None, "{style}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------: a label beside the box

/// A label right of the box stays there for every direction, level, and is saved with the file's own `labelPosition` and `align`.
#[test]
fn dlib_v27_a_label_beside_a_turned_annotation_stays_beside_the_cells_box() {
    let pins = [
        ("", "Width*1.5", "Height*0.5"),
        ("direction=south;", "Width*0.5", "Height*1.5"),
        ("direction=west;", "-Width*0.5", "Height*0.5"),
        ("direction=north;", "Width*0.5", "-Height*0.5"),
    ];
    for (keys, pin_x, pin_y) in pins {
        let (s, _dir, _) = annotation(&format!("{A2}{keys}"), "Note", 50.0, 100.0);
        let doc = s.document().unwrap();
        let shape = shapes(doc).remove(0);
        assert_eq!(formula(&shape, "TxtPinX").as_deref(), Some(pin_x), "{keys}");
        assert_eq!(formula(&shape, "TxtPinY").as_deref(), Some(pin_y), "{keys}");
        same(block(doc, &shape), [25.0, -50.0, 75.0, 50.0], &format!("{keys}: right of the box"));
        close(text_runs(doc, &shape), 0.0, &format!("{keys}: level"));
        if keys.contains("south") {
            assert_eq!(formula(&shape, "TxtWidth").as_deref(), Some("Height"));
            assert_eq!(formula(&shape, "TxtHeight").as_deref(), Some("Width"));
            close(degrees(&shape, "TxtAngle"), 90.0, "south TxtAngle");
        }
        let (xml, _) = save(doc);
        let id = cell_of(doc);
        let style = style_of(&xml, &id);
        assert_eq!(key_of(&xml, &id, "labelPosition").as_deref(), Some("right"), "{keys}: {style}");
        assert_eq!(key_of(&xml, &id, "align").as_deref(), Some("left"), "{keys}: {style}");
        assert_eq!(key_of(&xml, &id, "direction").as_deref(), keys.strip_prefix("direction=").map(|w| w.trim_end_matches(';')), "{keys}: {style}");
        assert_eq!(key_of(&xml, &id, "rotation"), None, "{keys}: {style}");
        assert_eq!(key_of(&xml, &id, "horizontal"), None, "{keys}: {style}");
    }
    // A label that does not wrap is as wide as its text, and is saved as one that does not wrap.
    let style = "shape=mxgraph.flowchart.annotation_2;align=left;labelPosition=right;html=1;direction=south;";
    let (s, _dir, _) = annotation(style, "A note that is wider than the box", 50.0, 100.0);
    let doc = s.document().unwrap();
    let shape = shapes(doc).remove(0);
    assert_eq!(formula(&shape, "TxtWidth").as_deref(), Some("MAX(Height,TEXTWIDTH(TheText))"));
    let (xml, _) = save(doc);
    assert_eq!(key_of(&xml, &cell_of(doc), "whiteSpace").as_deref(), Some("nowrap"), "{}", style_of(&xml, &cell_of(doc)));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------: connection points

/// The fixed end of a connector and the rows of `points` turn with the bracket.
#[test]
fn dlib_v28_the_connection_points_and_the_glued_ends_turn_with_the_bracket() {
    for (keys, begin) in [("direction=west;", (50.0, 0.0)), ("direction=south;", (0.0, -30.0))] {
        let cells = [
            lab("a", &format!("{A1}{keys}"), "Note", 100.0, 100.0, 100.0, 60.0),
            lab("b", "", "", 400.0, 100.0, 60.0, 60.0),
            link("e", "exitX=0;exitY=0.5;exitPerimeter=0;", "a", "b"),
        ]
        .concat();
        let (s, _dir, _) = opened("link.drawio", &file_of(&cells));
        let doc = s.document().unwrap();
        let all = shapes(doc);
        let shape = all.iter().find(|s| user(s, "drawio_shape").is_some()).expect("the annotation");
        let line = all.iter().find(|s| s.sheet.cells.get("BeginX").is_some()).expect("the connector");
        let at = rel(shape, (number(line, "BeginX"), number(line, "BeginY")));
        same([at.0, at.1, 0.0, 0.0], [begin.0, begin.1, 0.0, 0.0], &format!("{keys}: the begin of the connector"));
        let rows = own_points(shape);
        assert_eq!(rows.len(), 1, "{keys}: one row of the shape's own: {rows:?}");
        close(rows[0].1, 0.0, &format!("{keys}: X"));
        close(rows[0].2, number(shape, "Height") * 0.5, &format!("{keys}: Y is Height*0.5 of the turned frame"));
        let (xml, _) = save(doc);
        let connector = format!("s{}", line.id);
        assert_eq!(key_of(&xml, &connector, "exitX").as_deref(), Some("0"), "{keys}: {}", style_of(&xml, &connector));
        assert_eq!(key_of(&xml, &connector, "exitY").as_deref(), Some("0.5"), "{keys}: {}", style_of(&xml, &connector));
        assert_eq!(key_of(&xml, &format!("s{}", shape.id), "points").as_deref(), Some("[[0,0.5]]"));
    }
    // A list of points: its rows are on the page where draw.io turns them to.
    let style = format!("{A1}direction=south;points=[[0,0],[1,0.5]];");
    let (s, _dir, _) = annotation(&style, "Note", 100.0, 60.0);
    let doc = s.document().unwrap();
    let shape = shapes(doc).remove(0);
    let mut at: Vec<(f64, f64)> = connection_points(doc, page_of(doc), shape.id).iter().map(|p| rel(&shape, (p.x, p.y))).collect();
    at.sort_by(|a, b| a.partial_cmp(b).expect("numbers"));
    assert_eq!(at.len(), 2, "{at:?}");
    same([at[0].0, at[0].1, at[1].0, at[1].1], [0.0, 30.0, 50.0, -30.0], "the two points on the page");
    let (xml, _) = save(doc);
    assert_eq!(key_of(&xml, &cell_of(doc), "points").as_deref(), Some("[[0,0],[1,0.5]]"));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------: edits after the open

/// A turn, a flip and a resize made in DiaCraft after the open are written by the same rule, and an outline of the shape's own ends the name and the direction.
#[test]
fn dlib_v29_edits_after_the_open_are_written_by_the_same_rule() {
    // Turned by a quarter, clockwise, in DiaCraft.
    let (mut s, _dir, _) = annotation(&format!("{A1}direction=west;"), "Check the totals", 100.0, 60.0);
    let (id, page) = {
        let doc = s.document().unwrap();
        (shapes(doc)[0].id, page_of(doc))
    };
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "Angle", "formula": "90 deg"}));
    let doc = s.document().unwrap();
    let (xml, _) = save(doc);
    let cell = cell_of(doc);
    assert_eq!(key_of(&xml, &cell, "direction").as_deref(), Some("west"), "{}", style_of(&xml, &cell));
    assert_eq!(key_of(&xml, &cell, "rotation").as_deref(), Some("90"), "{}", style_of(&xml, &cell));
    assert_eq!(box_of(&xml, &cell), [100.0, 100.0, 100.0, 60.0]);
    // Flipped left to right in DiaCraft: a flip of the page turns the pose the other way round, which the file says with one flip and no rotation.
    let (mut s, _dir, _) = annotation(&format!("{A1}direction=south;"), "Check the totals", 100.0, 60.0);
    let (id, page) = {
        let doc = s.document().unwrap();
        (shapes(doc)[0].id, page_of(doc))
    };
    run(
        &mut s,
        "sheet.set_cells",
        json!({"writes": [
            {"id": id, "page": page, "cell": "FlipX", "formula": "TRUE"},
            {"id": id, "page": page, "cell": "Angle", "formula": "90 deg"},
        ]}),
    );
    let doc = s.document().unwrap();
    let (xml, _) = save(doc);
    let cell = cell_of(doc);
    let style = style_of(&xml, &cell);
    assert_eq!(key_of(&xml, &cell, "direction").as_deref(), Some("south"), "{style}");
    assert_eq!(key_of(&xml, &cell, "flipH").as_deref(), Some("1"), "{style}");
    for key in ["rotation", "flipV", "horizontal"] {
        assert_eq!(key_of(&xml, &cell, key), None, "{key}: {style}");
    }
    let back = reopen(&xml);
    let shape = shapes(&back).remove(0);
    same_ends(long_side(&back, &shape), [(-50.0, -30.0), (50.0, -30.0)], "the bracket's long side is at the top");
    close(text_runs(&back, &shape), 0.0, "the label is level");
    // A resize in DiaCraft: the geometry is the box as the cell holds it, 100 by 80.
    let (mut s, _dir, _) = annotation(&format!("{A1}direction=south;"), "Check the totals", 100.0, 60.0);
    let (id, page) = {
        let doc = s.document().unwrap();
        (shapes(doc)[0].id, page_of(doc))
    };
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "Width", "formula": "0.8 in"}));
    let doc = s.document().unwrap();
    let (xml, _) = save(doc);
    let box_ = box_of(&xml, &cell_of(doc));
    close(box_[2], 100.0, "the cell is as wide as the shape is high");
    close(box_[3], 80.0, "and as high as it is wide");
    // An outline of its own ends the name and the direction: the whole turn is `rotation`.
    let (mut s, _dir, _) = annotation(&format!("{A1}direction=west;"), "Check the totals", 100.0, 60.0);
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
    let doc = s.document().unwrap();
    let (xml, _) = save(doc);
    let cell = cell_of(doc);
    let style = style_of(&xml, &cell);
    assert!(!style.contains("mxgraph."), "{style}");
    assert_eq!(key_of(&xml, &cell, "direction"), None, "{style}");
    assert_eq!(key_of(&xml, &cell, "rotation").as_deref(), Some("180"), "{style}");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------: what is not turned, what is kept

/// A word that is none of the four turns nothing and is not saved; a group keeps the word and the stand-in's frame; a turned shape through `.vsdx` goes back to draw.io turned.
#[test]
fn dlib_v30_a_bad_word_turns_nothing_and_a_group_and_a_vsdx_round_trip_keep_the_direction() {
    for keys in ["direction=East;", "direction=up;"] {
        let (s, _dir, result) = annotation(&format!("{A1}{keys}"), "Check the totals", 100.0, 60.0);
        let doc = s.document().unwrap();
        let shape = shapes(doc).remove(0);
        assert_eq!(master_name(doc, &shape).as_deref(), Some("Text Annotation"), "{keys}");
        close(number(&shape, "Width"), 1.0, keys);
        assert_eq!(user(&shape, "drawio_turned"), None, "{keys}");
        assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(1), "{keys}");
        let (xml, _) = save(doc);
        assert_eq!(key_of(&xml, &cell_of(doc), "direction"), None, "{keys}: {}", style_of(&xml, &cell_of(doc)));
    }
    // A cell with a member is a group with the stand-in's frame and keeps the word.
    let member = "<mxCell id=\"m\" value=\"in\" style=\"\" vertex=\"1\" parent=\"g\"><mxGeometry x=\"5\" y=\"5\" width=\"10\" height=\"10\" as=\"geometry\"/></mxCell>";
    let cells = [lab("g", &format!("{A1}direction=west;container=1;"), "", 100.0, 100.0, 100.0, 60.0), member.to_owned()].concat();
    let (s, _dir, result) = opened("group.drawio", &file_of(&cells));
    let doc = s.document().unwrap();
    let group = shapes(doc).into_iter().find(|s| user(s, "drawio_shape").is_some()).expect("the group");
    assert_eq!(group.master, None);
    assert_eq!(user(&group, "drawio_library_values").as_deref(), Some("direction=west"));
    assert_eq!(user(&group, "drawio_turned"), None);
    close(number(&group, "Width"), 1.0, "the stand-in's frame");
    assert_eq!(group.sheet.cells.get("Angle").and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or(0.0), 0.0);
    assert_eq!(counted(&result, "drawio_shape_approximated"), Some(1));
    let (xml, _) = save(doc);
    assert_eq!(key_of(&xml, &format!("s{}", group.id), "direction").as_deref(), Some("west"), "{}", style_of(&xml, &format!("s{}", group.id)));
    // `.vsdx`: the kept word goes with the shape's `User` section.
    let (mut s, dir, _) = annotation(&format!("{A1}direction=west;"), "Check the totals", 100.0, 60.0);
    let vsdx = dir.path("turned.vsdx");
    run(&mut s, "file.save_as", json!({"path": vsdx, "force": true}));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": vsdx}));
    let doc = again.document().unwrap();
    assert_eq!(user(&shapes(doc)[0], "drawio_turned").as_deref(), Some("west"));
    let (xml, _) = save(doc);
    let cell = cell_of(doc);
    assert_eq!(key_of(&xml, &cell, "direction").as_deref(), Some("west"), "{}", style_of(&xml, &cell));
    assert_eq!(key_of(&xml, &cell, "rotation"), None);
    assert_eq!(box_of(&xml, &cell), [100.0, 100.0, 100.0, 60.0]);
}

/// The unturned case of the first annotation file is as it was: no `drawio_turned` row, and no `direction` in a saved file, with and without `direction=east`.
#[test]
fn dlib_v31_an_unturned_annotation_is_as_it_was() {
    for keys in ["", "direction=east;"] {
        let (s, _dir, _) = annotation(&format!("{A1}strokeWidth=2;{keys}"), "Check the totals", 50.0, 100.0);
        let doc = s.document().unwrap();
        let shape = shapes(doc).remove(0);
        assert_eq!(user(&shape, "drawio_turned"), None, "{keys}");
        assert_eq!(user(&shape, "drawio_library_values"), None, "{keys}");
        close(number(&shape, "Width"), 0.5, keys);
        close(number(&shape, "Height"), 1.0, keys);
        let (xml, _) = save(doc);
        let cell = cell_of(doc);
        let style = style_of(&xml, &cell);
        assert_eq!(key_of(&xml, &cell, "direction"), None, "{keys}: {style}");
        assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some("mxgraph.flowchart.annotation_1"), "{style}");
        assert_eq!(key_of(&xml, &cell, "strokeWidth").as_deref(), Some("2"), "{style}");
        assert_eq!(box_of(&xml, &cell), [100.0, 100.0, 50.0, 100.0]);
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------: a flip does not move a label

/// A flipped annotation's label stays right of the box, and a save writes `labelPosition=right` and `align=left` again, three times over.
#[test]
fn dlib_v32_a_flipped_annotations_label_stays_where_the_file_has_it() {
    for (keys, pin_x, long) in [("", "Width*1.5", [(-25.0, -50.0), (-25.0, 50.0)]), ("flipH=1;", "-Width*0.5", [(25.0, -50.0), (25.0, 50.0)])] {
        let style = format!("shape=mxgraph.flowchart.annotation_2;align=left;labelPosition=right;html=1;whiteSpace=wrap;{keys}");
        let (s, _dir, _) = annotation(&style, "Note", 50.0, 100.0);
        let doc = s.document().unwrap();
        let shape = shapes(doc).remove(0);
        assert_eq!(formula(&shape, "TxtPinX").as_deref(), Some(pin_x), "{keys}");
        same_ends(long_side(doc, &shape), long, &format!("{keys}: the bracket's long side"));
        same(block(doc, &shape), [25.0, -50.0, 75.0, 50.0], &format!("{keys}: the text block is right of the box"));
        let mut xml = save(doc).0;
        for round in 1..=3 {
            let cell = cell_of(doc);
            let held = style_of(&xml, &cell);
            assert_eq!(key_of(&xml, &cell, "labelPosition").as_deref(), Some("right"), "{keys} round {round}: {held}");
            assert_eq!(key_of(&xml, &cell, "align").as_deref(), Some("left"), "{keys} round {round}: {held}");
            assert_eq!(key_of(&xml, &cell, "flipH").is_some(), !keys.is_empty(), "{keys} round {round}: {held}");
            xml = save(&reopen(&xml)).0;
        }
    }
}

/// The cells of as a file of 100 by 60 px vertices (50 by 100 for the vertical ones), one under another, labelled by their number.
fn sheet_of(styles: &[&str], w: f64, h: f64) -> String {
    styles
        .iter()
        .enumerate()
        .map(|(i, style)| {
            lab(&format!("c{i}"), &format!("html=1;whiteSpace=wrap;{style}"), &format!("{}", i + 1), 100.0, 100.0 + 200.0 * i as f64, w, h)
        })
        .collect()
}

const V65: [&str; 9] = [
    "labelPosition=right;align=left;",
    "labelPosition=right;align=left;flipH=1;",
    "labelPosition=right;align=left;flipV=1;",
    "labelPosition=right;align=left;flipH=1;flipV=1;",
    "labelPosition=left;align=right;flipH=1;",
    "verticalLabelPosition=bottom;verticalAlign=top;",
    "verticalLabelPosition=bottom;verticalAlign=top;flipV=1;",
    "verticalLabelPosition=top;verticalAlign=bottom;flipV=1;",
    "verticalLabelPosition=bottom;verticalAlign=top;flipH=1;",
];

/// A flip does not move a label beside its shape: the block is on the page where the file puts it, for each flip.
#[test]
fn v65_the_block_beside_a_flipped_shape_is_where_the_file_puts_it() {
    // x and y of the block from the box's middle (px, y down): right of the box, left of it, below it, above it.
    let right = [50.0, -30.0, 150.0, 30.0];
    let left = [-150.0, -30.0, -50.0, 30.0];
    let below = [-50.0, 30.0, 50.0, 90.0];
    let above = [-50.0, -90.0, 50.0, -30.0];
    let want = [right, right, right, right, left, below, below, above, below];
    let (s, _dir, _) = opened("v65.drawio", &file_of(&sheet_of(&V65, 100.0, 60.0)));
    let doc = s.document().unwrap();
    let all = shapes(doc);
    assert_eq!(all.len(), V65.len());
    for ((shape, keys), place) in all.iter().zip(V65).zip(want) {
        same(block(doc, shape), place, keys);
        close(text_runs(doc, shape), 0.0, &format!("{keys}: level"));
    }
    // The second row turned by `rotation=90` has the place right of the box, turned about the box's middle with it.
    let turned = format!("{}rotation=90;", V65[1]);
    let (s, _dir, _) = opened("v65.drawio", &file_of(&sheet_of(&[&turned], 100.0, 60.0)));
    let doc = s.document().unwrap();
    let shape = shapes(doc).remove(0);
    close(degrees(&shape, "Angle"), -90.0, "Angle");
    // The place right of the box (x 50 to 150, y -30 to 30 from the middle), turned a quarter clockwise about the middle with the box.
    same(block(doc, &shape), [-30.0, 50.0, 30.0, 150.0], "the block right of the box, turned with it");
    close(text_runs(doc, &shape), -90.0, "the text is turned a quarter with the shape");
}

/// Vertical text reads from bottom to top whatever the flips.
#[test]
fn v66_vertical_text_reads_from_bottom_to_top_on_every_flip() {
    let styles = ["horizontal=0;", "horizontal=0;flipH=1;", "horizontal=0;flipV=1;", "horizontal=0;flipH=1;flipV=1;"];
    let (s, _dir, _) = opened("v66.drawio", &file_of(&sheet_of(&styles, 50.0, 100.0)));
    let doc = s.document().unwrap();
    for (shape, keys) in shapes(doc).iter().zip(styles) {
        close(text_runs(doc, shape), 90.0, &format!("{keys}: from bottom to top"));
    }
}

/// The cells of V65 and the four plain ones of V66, opened and saved with no edit, come back with the file's own keys, three times over.
#[test]
fn v68_a_flipped_shapes_label_keys_come_back_as_the_file_had_them() {
    let keys = ["labelPosition", "verticalLabelPosition", "align", "verticalAlign", "horizontal", "flipH", "flipV"];
    let cases: Vec<(String, f64, f64)> = V65
        .iter()
        .map(|s| ((*s).to_owned(), 100.0, 60.0))
        .chain(
            ["horizontal=0;", "horizontal=0;flipH=1;", "horizontal=0;flipV=1;", "horizontal=0;flipH=1;flipV=1;"].map(|s| (s.to_owned(), 50.0, 100.0)),
        )
        .collect();
    for (style, w, h) in cases {
        let (s, _dir, _) = opened("v68.drawio", &file_of(&lab("c", &format!("html=1;whiteSpace=wrap;{style}"), "Side", 100.0, 100.0, w, h)));
        let mut xml = save(s.document().unwrap()).0;
        let want: Vec<Option<String>> =
            keys.iter().map(|k| style.split(';').find_map(|p| p.strip_prefix(&format!("{k}=")).map(str::to_owned))).collect();
        for round in 1..=3 {
            let doc = reopen(&xml);
            let cell = cell_of_plain(&doc);
            for (key, wanted) in keys.iter().zip(&want) {
                let got = key_of(&xml, &cell, key);
                match wanted {
                    Some(value) => assert_eq!(got.as_deref(), Some(value.as_str()), "{style} round {round} {key}: {}", style_of(&xml, &cell)),
                    // A key the file did not have may come back as draw.io's own value, and as nothing else.
                    None => assert!(
                        got.is_none() || ["center", "middle", "1"].contains(&got.as_deref().unwrap_or("")),
                        "{style} round {round} {key}: {}",
                        style_of(&xml, &cell)
                    ),
                }
            }
            for margin in margins(&xml, &cell) {
                assert!((margin - 2.0).abs() < 0.011 || margin.is_nan(), "{style} round {round}: a margin of {margin}");
            }
            xml = save(&doc).0;
        }
    }
}

fn cell_of_plain(doc: &Document) -> String {
    format!("s{}", shapes(doc)[0].id)
}

/// A label that does not wrap and is aligned left, on a shape with `flipH`, starts at the box's left side on the page.
#[test]
fn v67_a_label_that_does_not_wrap_starts_at_the_side_the_file_aligns_it_to_on_a_flipped_shape() {
    for (keys, side) in
        [("align=left;flipH=1;", "left"), ("align=right;flipH=1;", "right"), ("align=left;", "left"), ("align=right;flipV=1;", "right")]
    {
        let (s, _dir, _) =
            opened("v67.drawio", &file_of(&lab("c", &format!("html=1;{keys}"), "Label wider than its box is", 100.0, 100.0, 100.0, 60.0)));
        let doc = s.document().unwrap();
        let shape = shapes(doc).remove(0);
        let [x0, _, x1, _] = block(doc, &shape);
        if side == "left" {
            close(x0, -50.0, &format!("{keys}: the text starts at the box's left side"));
        } else {
            close(x1, 50.0, &format!("{keys}: the text ends at the box's right side"));
        }
        let (xml, _) = save(doc);
        let cell = cell_of_plain(doc);
        assert_eq!(key_of(&xml, &cell, "align").as_deref(), Some(side), "{keys}: {}", style_of(&xml, &cell));
    }
}

/// A guard, green before the fix of and after it: the label of a line, with and without `flipH`, reads from bottom to top on the page and is saved with `horizontal=0`.
#[test]
fn dlib_v34_the_label_of_a_line_reads_from_bottom_to_top_with_and_without_a_flip() {
    for flip in ["", "flipH=1;"] {
        let style = format!("shape=mxgraph.arrows2.arrow;dy=0.6;dx=40;notch=15;horizontal=0;html=1;whiteSpace=wrap;{flip}");
        let (s, _dir, _) = opened("v34.drawio", &file_of(&lab("a", &style, "Label", 100.0, 100.0, 100.0, 60.0)));
        let doc = s.document().unwrap();
        let shape = shapes(doc).remove(0);
        assert!(shape.master.is_some(), "{flip}: an instance of the notched arrow");
        close(text_runs(doc, &shape).rem_euclid(360.0), 90.0, &format!("{flip}: from bottom to top"));
        let (xml, _) = save(doc);
        let cell = cell_of(doc);
        assert_eq!(key_of(&xml, &cell, "horizontal").as_deref(), Some("0"), "{flip}: {}", style_of(&xml, &cell));
        assert_eq!(key_of(&xml, &cell, "flipH").is_some(), !flip.is_empty(), "{flip}: {}", style_of(&xml, &cell));
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------: Or and Summing Function

/// The owner's ruling (a): draw.io's older `or` is DiaCraft's Summing Junction, its `summing_function` is DiaCraft's Or, and each is saved under its own name.
#[test]
fn dlib_v33_or_and_summing_function_open_with_their_own_pictures_and_save_under_their_names() {
    for (name, master) in [("or", "Summing Junction"), ("summing_function", "Or"), ("or_2", "Or"), ("summing_junction", "Summing Junction")] {
        let (s, _dir, _) = opened("or.drawio", &file_of(&lab("a", &format!("shape=mxgraph.flowchart.{name};"), "", 100.0, 100.0, 70.0, 70.0)));
        let doc = s.document().unwrap();
        let shape = shapes(doc).remove(0);
        assert_eq!(master_name(doc, &shape).as_deref(), Some(master), "{name}");
        let (xml, _) = save(doc);
        assert_eq!(key_of(&xml, &cell_of(doc), "shape").as_deref(), Some(format!("mxgraph.flowchart.{name}").as_str()), "{name}");
    }
}
