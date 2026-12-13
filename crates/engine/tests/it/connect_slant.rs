//! A connector glued to the whole of two boxes that lie on a slant from each other: the reading of census, in words and numbers.
//! Two boxes of 2 by 1 inches, A (1, 9) and B (9.25, 1.0625), and a Dynamic connector glued from the whole of A to the whole of B: its begin at the middle of the bottom side of A,
//! (1, 8.5), and its end at the middle of the left side of B, (8.25, 1.0625), a route of one bend. With A at (9.59375, 8.65625) and B at (0.65625, 1.40625), where one Rotate Right
//! leaves them, the begin is at the middle of the bottom side of A again, (9.59375, 8.15625), and the end at the middle of the right side of B, (1.65625, 1.40625). The places are
//! set here directly. A straight connector keeps the pair of places nearest each other.
//!
//! Boxes that share a stretch of one axis: the reading of census. A at (3, 6) and B at (6, 6.5), which share y 6 to 6.5: one straight leg through the
//! middle of the shared stretch, from (4, 6.25) on the right side of A to (5, 6.25) on the left side of B; with A at (4.25, 7.25) and B at (4.75, 5.25), where one Rotate Right
//! leaves them, from (4.5, 6.75) on the bottom side of A to (4.5, 5.75) on the top side of B. Its second pair, A (3, 8) and B (4.5, 3), sharing x 3.5 to 4: from (3.75, 7.5) to
//! (3.75, 3.5); turned to A (6.75, 6.25) and B (0.75, 4.75), a long, low slant: from the middle of the bottom side of A, (6.75, 5.75), to the middle of the right side of B, (1.75, 4.75).
//!
//! Census, fresh connectors: A (2, 8) and B (9, 7), which touch up and down (A's bottom and B's top at y 7.5), drawn from A to B, from (3, 8) on the right side of A to
//! (9, 7.5) on the top of B; drawn from B to A, from (8, 7) on the left side of B to (2, 7.5) on the bottom of A. A (2, 8) and B (6, 5.5), apart both ways: from (2, 7.5) on the bottom
//! of A to (5, 5.5) on the left side of B. A (2, 9) and B (3.5, 3), which share x 2.5 to 3: from (2.75, 8.5) to (2.75, 3.5).
//!
//! Census, fresh connectors: A (6.75, 6.25) and B (0.75, 4.75), 0.5 in apart up and down, from (6.75, 5.75) on the bottom of A to (1.75, 4.75) on the right side
//! of B; A (2, 8) and B (10, 6.75), 0.25 in apart up and down, from (3, 8) on the right side of A to (10, 7.25) on the top of B. Census: A (2, 8) and
//! B (10, 6.625), 0.375 in apart up and down, from (3, 8) on the right side of A to (10, 7.125) on the top of B; A (2, 8) and B (4.5, 6.75), 0.25 in apart up and down and
//! 0.5 in across, from (3, 8) on the right side of A to (4.5, 7.25) on the top of B.

use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::json;

use crate::connect_whole::reopened;
use crate::edit::{doc, id_of, num, route};
use crate::edit_foreign::{Dir, box_master};
use crate::{check_session, run};

type P = (f64, f64);

/// A and B as drawn, and as one Rotate Right leaves them.
const DRAWN: [P; 2] = [(1.0, 9.0), (9.25, 1.0625)];
const TURNED: [P; 2] = [(9.59375, 8.65625), (0.65625, 1.40625)];

/// The begin and the end the census read for each: the middles of the bottom side of A and of the left side of B, then of the bottom side of A and of the right side of B.
const DRAWN_ENDS: [P; 2] = [(1.0, 8.5), (8.25, 1.0625)];
const TURNED_ENDS: [P; 2] = [(9.59375, 8.15625), (1.65625, 1.40625)];

/// The page: 12 by 12 inches, as the census drew on.
const PAGE: &str = r#"<Cell N="PageWidth" V="12"/><Cell N="PageHeight" V="12"/>"#;

/// A box of 2 by 1 with a connection point at the middle of each side (the box master: 0 right, 1 left, 2 top, 3 bottom), as a drawn rectangle has, with its pin at (`x`, `y`).
fn pointed(id: u32, (x, y): P) -> String {
    shape_with(id, r#" Master="7""#, &format!(r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="{y}"/>"#))
}

/// A box of 2 by 1 with no connection point, with its pin at (`x`, `y`).
fn plain(id: u32, (x, y): P) -> String {
    let cells = format!(
        r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="{y}"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="1" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/>"#
    );
    let outline = r#"<Section N="Geometry" IX="0"><Cell N="NoFill" V="0"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="2"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="3"><Cell N="X" V="2"/><Cell N="Y" V="1"/></Row><Row T="LineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="1"/></Row><Row T="LineTo" IX="5"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row></Section>"#;
    shape(id, &format!("{cells}{outline}"))
}

/// Connector `id` as a file holds it, glued from the whole of shape 1, its begin saved at `from`, to the whole of shape 2, its end saved at `to`: the formula of that glue in each
/// end, a trigger that names each shape, `ToPart` 3, and `ShapeRouteStyle` `style`. → the shape and its two `Connect` elements.
fn connector(id: u32, from: P, to: P, style: u32) -> (String, String) {
    let (mut cells, mut rows) = (String::new(), String::new());
    for (target, at, x, y, from_part, own, other) in
        [(1, from, "BeginX", "BeginY", 9, "BegTrigger", "EndTrigger"), (2, to, "EndX", "EndY", 12, "EndTrigger", "BegTrigger")]
    {
        let formula = format!("_WALKGLUE({own},{other},WalkPreference)");
        cells += &format!(r#"<Cell N="{own}" V="2" F="_XFTRIGGER(Sheet.{target}!EventXFMod)"/>"#);
        cells += &format!(r#"<Cell N="{x}" V="{}" F="{formula}"/><Cell N="{y}" V="{}" F="{formula}"/>"#, at.0, at.1);
        rows += &format!(r#"<Connect FromSheet="{id}" FromCell="{x}" FromPart="{from_part}" ToSheet="{target}" ToCell="PinX" ToPart="3"/>"#);
    }
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let (width, angle) = (dx.hypot(dy), dy.atan2(dx));
    let (px, py, half) = ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0, width / 2.0);
    cells += &format!(
        r#"<Cell N="PinX" V="{px}" F="(BeginX+EndX)/2"/><Cell N="PinY" V="{py}" F="(BeginY+EndY)/2"/><Cell N="Width" V="{width}" F="SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"/>"#
    );
    cells += &format!(
        r#"<Cell N="Height" V="0"/><Cell N="LocPinX" V="{half}" F="Width*0.5"/><Cell N="LocPinY" V="0" F="Height*0.5"/><Cell N="Angle" V="{angle}" F="ATAN2(EndY-BeginY,EndX-BeginX)"/>"#
    );
    cells += &format!(
        r#"<Cell N="ObjType" V="2"/><Cell N="ShapeRouteStyle" V="{style}"/><Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="{width}"/><Cell N="Y" V="0"/></Row></Section>"#
    );
    (shape(id, &cells), rows)
}

/// A drawing of the boxes `boxes` (shapes 1 and 2) and, when `style` is given, connector 3 of that style glued to the whole of both, saved where DiaCraft's rule put it when A
/// was one inch higher: opened, then A set to its place, which places the ends again.
fn opened(boxes: &str, style: Option<u32>) -> (Session, Dir) {
    let (shapes, connects) = match style {
        Some(style) => {
            let (c, rows) = connector(3, (2.0, 10.0), (8.25, 1.0625), style);
            (format!("{boxes}{c}"), rows)
        }
        None => (boxes.to_owned(), String::new()),
    };
    let page = PageSpec::new(1, "Page-1").sheet(PAGE).shapes(&shapes).connects(&connects);
    let dir = Dir::new();
    let path = dir.path("slant.vsdx");
    std::fs::write(&path, VsdxBuilder::new().master(MasterSpec::new(7, "Box").shapes(&box_master())).page(page).build()).unwrap();
    (reopened(&path), dir)
}

/// Boxes A (1) one inch above its place and B (2) at its place, each with points or with none.
fn boxes(with_points: bool) -> String {
    let (a, b) = ((DRAWN[0].0, DRAWN[0].1 + 1.0), DRAWN[1]);
    if with_points { format!("{}{}", pointed(1, a), pointed(2, b)) } else { format!("{}{}", plain(1, a), plain(2, b)) }
}

/// Sets the pin of shape `id`.
fn put(s: &mut Session, id: u32, (x, y): P) {
    for (cell, v) in [("PinX", x), ("PinY", y)] {
        run(s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": format!("{v} in")}));
    }
}

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

/// The begin and the end of connector `c`.
fn ends(s: &Session, c: u32) -> [P; 2] {
    let d = doc(s);
    [(num(d, c, "BeginX"), num(d, c, "BeginY")), (num(d, c, "EndX"), num(d, c, "EndY"))]
}

/// The shape and the `ToPart` of each end of connector `c`, the begin and then the end.
fn glue(s: &Session, c: u32) -> Vec<(u32, u32)> {
    let page = doc(s).page(1).unwrap();
    ["BeginX", "EndX"]
        .iter()
        .flat_map(|cell| {
            page.connects.iter().filter(move |r| r.from_sheet == c && r.from_cell.as_deref() == Some(*cell)).map(|r| (r.to_sheet, r.to_part.unwrap()))
        })
        .collect()
}

/// A and B of census, as drawn and where one Rotate Right leaves them, and the ends the census read for each.
const SIDE_BY_SIDE: [P; 2] = [(3.0, 6.0), (6.0, 6.5)];
const SIDE_BY_SIDE_TURNED: [P; 2] = [(4.25, 7.25), (4.75, 5.25)];
const SIDE_BY_SIDE_ENDS: [P; 2] = [(4.0, 6.25), (5.0, 6.25)];
const SIDE_BY_SIDE_TURNED_ENDS: [P; 2] = [(4.5, 6.75), (4.5, 5.75)];

/// The second pair of census: A (3, 8) and B (4.5, 3), which share x 3.5 to 4, and where one Rotate Right leaves them, A (6.75, 6.25) and B (0.75, 4.75), a long,
/// low slant; and the ends the census read for each.
const SECOND: [P; 2] = [(3.0, 8.0), (4.5, 3.0)];
const SECOND_TURNED: [P; 2] = [(6.75, 6.25), (0.75, 4.75)];
const SECOND_ENDS: [P; 2] = [(3.75, 7.5), (3.75, 3.5)];
const SECOND_TURNED_ENDS: [P; 2] = [(6.75, 5.75), (1.75, 4.75)];

/// Census: A (2, 8) and B (9, 7), which touch up and down, and the ends it read drawn from A to B and, the begin's box at B's place, from B to A; A (2, 8) and
/// B (6, 5.5), apart both ways; A (2, 9) and B (3.5, 3), which share x 2.5 to 3.
const TOUCHING: [P; 2] = [(2.0, 8.0), (9.0, 7.0)];
const TOUCHING_ENDS: [P; 2] = [(3.0, 8.0), (9.0, 7.5)];
const TOUCHING_BACK_ENDS: [P; 2] = [(8.0, 7.0), (2.0, 7.5)];
const APART: [P; 2] = [(2.0, 8.0), (6.0, 5.5)];
const APART_ENDS: [P; 2] = [(2.0, 7.5), (5.0, 5.5)];
const SHARING_HALF: [P; 2] = [(2.0, 9.0), (3.5, 3.0)];
const SHARING_HALF_ENDS: [P; 2] = [(2.75, 8.5), (2.75, 3.5)];

/// Census: A (2, 8) and B (10, 6.75), a quarter inch apart up and down and 6 in across, and the ends it read for a fresh connector. Its other pair is the second
/// pair of as one Rotate Right leaves it, half an inch apart up and down, with the ends read there.
const QUARTER_APART: [P; 2] = [(2.0, 8.0), (10.0, 6.75)];
const QUARTER_APART_ENDS: [P; 2] = [(3.0, 8.0), (10.0, 7.25)];

/// Census: A (2, 8) and B (10, 6.625), three eighths of an inch apart up and down, and the ends it read for a fresh connector.
const THREE_EIGHTHS_APART: [P; 2] = [(2.0, 8.0), (10.0, 6.625)];
const THREE_EIGHTHS_APART_ENDS: [P; 2] = [(3.0, 8.0), (10.0, 7.125)];

/// Census: A (2, 8) and B (4.5, 6.75), a quarter inch apart up and down and half an inch across, and the ends it read for a fresh connector: the gap up and
/// down decides, not its ratio to the gap across.
const NEAR_ACROSS: [P; 2] = [(2.0, 8.0), (4.5, 6.75)];
const NEAR_ACROSS_ENDS: [P; 2] = [(3.0, 8.0), (4.5, 7.25)];

/// Asserts that connector `c` is glued to the whole of A and of B, has its ends at `want`, and is one straight leg between them.
fn assert_straight(what: &str, s: &Session, c: u32, want: [P; 2]) {
    assert_eq!(glue(s, c), [(1, 3), (2, 3)], "{what}: both ends are glued to the whole of their boxes");
    let got = ends(s, c);
    assert!(near(got[0], want[0]) && near(got[1], want[1]), "{what}: the ends are at {got:?}, the census read {want:?}");
    let line = route(doc(s), c);
    let on_leg = |p: &P| {
        let (lo, hi) = ((want[0].0.min(want[1].0), want[0].1.min(want[1].1)), (want[0].0.max(want[1].0), want[0].1.max(want[1].1)));
        p.0 > lo.0 - 1.0e-6 && p.0 < hi.0 + 1.0e-6 && p.1 > lo.1 - 1.0e-6 && p.1 < hi.1 + 1.0e-6
    };
    assert!(
        line.len() >= 2 && near(line[0], want[0]) && near(line[line.len() - 1], want[1]) && line.iter().all(on_leg),
        "{what}: the route {line:?} is not one leg from {:?} to {:?}",
        want[0],
        want[1]
    );
    assert_eq!(check_session(s), Ok(()), "{what}");
}

/// Asserts that connector `c` is glued to the whole of A and of B, has its ends at `want`, and goes from the one to the other in one bend, upright out of A and level into B.
fn assert_one_bend(what: &str, s: &Session, c: u32, want: [P; 2]) {
    assert_bend(what, s, c, want, (want[0].0, want[1].1));
}

/// Asserts the same with the bend the other way: level out of A and upright into B.
fn assert_one_bend_level(what: &str, s: &Session, c: u32, want: [P; 2]) {
    assert_bend(what, s, c, want, (want[1].0, want[0].1));
}

/// Asserts that connector `c` is glued to the whole of A and of B, has its ends at `want`, and goes from the one to the other in one bend at `corner`.
fn assert_bend(what: &str, s: &Session, c: u32, want: [P; 2], corner: P) {
    assert_eq!(glue(s, c), [(1, 3), (2, 3)], "{what}: both ends are glued to the whole of their boxes");
    let got = ends(s, c);
    assert!(near(got[0], want[0]) && near(got[1], want[1]), "{what}: the ends are at {got:?}, the census read {want:?}");
    let line = route(doc(s), c);
    assert!(
        line.len() == 3 && near(line[0], want[0]) && near(line[1], corner) && near(line[2], want[1]),
        "{what}: the route {line:?} is not one bend from {:?} through {corner:?} to {:?}",
        want[0],
        want[1]
    );
    assert_eq!(check_session(s), Ok(()), "{what}");
}

#[test]
fn a_connector_glued_to_the_whole_of_two_boxes_on_a_slant_leaves_the_first_by_its_bottom_and_enters_the_second_from_the_side_as_the_census_read_it() {
    let (mut s, _dir) = opened(&boxes(true), Some(1));
    put(&mut s, 1, DRAWN[0]);
    assert_one_bend("as drawn", &s, 3, DRAWN_ENDS);
    put(&mut s, 1, TURNED[0]);
    put(&mut s, 2, TURNED[1]);
    assert_one_bend("where a Rotate Right leaves them", &s, 3, TURNED_ENDS);
}

#[test]
fn boxes_with_no_connection_point_take_the_middles_of_the_same_sides() {
    let (mut s, _dir) = opened(&boxes(false), Some(1));
    put(&mut s, 1, DRAWN[0]);
    assert_one_bend("as drawn", &s, 3, DRAWN_ENDS);
    put(&mut s, 1, TURNED[0]);
    put(&mut s, 2, TURNED[1]);
    assert_one_bend("where a Rotate Right leaves them", &s, 3, TURNED_ENDS);
}

#[test]
fn a_connector_made_between_two_boxes_with_no_connection_point_on_a_slant_takes_the_same_sides() {
    let (mut s, _dir) = opened(&boxes(false), None);
    put(&mut s, 1, DRAWN[0]);
    let made = run(&mut s, "connector.add", json!({"page": 1, "from": {"id": 1}, "to": {"id": 2}}));
    assert_eq!((made["begin"].clone(), made["end"].clone()), (json!({"id": 1, "point": null}), json!({"id": 2, "point": null})), "{made}");
    let c = id_of(&made);
    assert_one_bend("made", &s, c, DRAWN_ENDS);
    put(&mut s, 1, TURNED[0]);
    put(&mut s, 2, TURNED[1]);
    assert_one_bend("where a Rotate Right leaves them", &s, c, TURNED_ENDS);
}

#[test]
fn a_straight_connector_on_the_same_slant_keeps_the_pair_of_points_nearest_each_other() {
    // Straight (ShapeRouteStyle 2) is no right-angle route: the right side of A and the left side of B, nearest each other; after the turn the left side of A and the right side of B.
    let (mut s, _dir) = opened(&boxes(true), Some(2));
    put(&mut s, 1, DRAWN[0]);
    let got = ends(&s, 3);
    assert!(near(got[0], (2.0, 9.0)) && near(got[1], (8.25, 1.0625)), "as drawn: {got:?}");
    put(&mut s, 1, TURNED[0]);
    put(&mut s, 2, TURNED[1]);
    let got = ends(&s, 3);
    assert!(near(got[0], (8.59375, 8.65625)) && near(got[1], (1.65625, 1.40625)), "turned: {got:?}");
    assert_eq!(glue(&s, 3), [(1, 3), (2, 3)]);
}

#[test]
fn a_connector_glued_to_the_whole_of_two_boxes_that_share_a_stretch_runs_straight_through_its_middle_as_the_census_read_it() {
    for with_points in [true, false] {
        let (mut s, _dir) = opened(&boxes(with_points), Some(1));
        put(&mut s, 2, SIDE_BY_SIDE[1]);
        put(&mut s, 1, SIDE_BY_SIDE[0]);
        assert_straight(&format!("side by side (points {with_points})"), &s, 3, SIDE_BY_SIDE_ENDS);
        put(&mut s, 1, SIDE_BY_SIDE_TURNED[0]);
        put(&mut s, 2, SIDE_BY_SIDE_TURNED[1]);
        assert_straight(&format!("where a Rotate Right leaves them (points {with_points})"), &s, 3, SIDE_BY_SIDE_TURNED_ENDS);
    }
}

#[test]
fn the_second_census_pair_runs_straight_through_the_shared_stretch_and_on_a_long_low_slant_leaves_the_first_box_downward() {
    for with_points in [true, false] {
        let (mut s, _dir) = opened(&boxes(with_points), Some(1));
        put(&mut s, 1, SECOND[0]);
        put(&mut s, 2, SECOND[1]);
        assert_straight(&format!("sharing x 3.5 to 4 (points {with_points})"), &s, 3, SECOND_ENDS);
        put(&mut s, 1, SECOND_TURNED[0]);
        put(&mut s, 2, SECOND_TURNED[1]);
        assert_one_bend(&format!("a long, low slant (points {with_points})"), &s, 3, SECOND_TURNED_ENDS);
    }
}

#[test]
fn a_connector_made_between_two_boxes_that_share_a_stretch_runs_straight_through_its_middle() {
    let (mut s, _dir) = opened(&boxes(false), None);
    put(&mut s, 2, SIDE_BY_SIDE[1]);
    put(&mut s, 1, SIDE_BY_SIDE[0]);
    let c = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": 1}, "to": {"id": 2}})));
    assert_straight("made", &s, c, SIDE_BY_SIDE_ENDS);
    put(&mut s, 1, SIDE_BY_SIDE_TURNED[0]);
    put(&mut s, 2, SIDE_BY_SIDE_TURNED[1]);
    assert_straight("where a Rotate Right leaves them", &s, c, SIDE_BY_SIDE_TURNED_ENDS);
}

#[test]
fn boxes_that_share_a_little_of_an_axis_are_joined_through_the_middle_of_it_and_not_at_their_points() {
    // B below A and three quarters of a box to the right: the two share x 1.5 to 2, so the leg runs down x 1.75, off the points at the middles of the sides.
    let (mut s, _dir) = opened(&boxes(true), Some(1));
    put(&mut s, 2, (2.5, 2.0));
    put(&mut s, 1, DRAWN[0]);
    assert_straight("sharing half an inch", &s, 3, [(1.75, 8.5), (1.75, 2.5)]);
}

#[test]
fn boxes_that_touch_up_and_down_are_left_by_the_side_and_boxes_apart_both_ways_by_the_bottom_as_census_c_routeside_1_read_them() {
    for with_points in [true, false] {
        let (mut s, _dir) = opened(&boxes(with_points), Some(1));
        put(&mut s, 1, TOUCHING[0]);
        put(&mut s, 2, TOUCHING[1]);
        assert_one_bend_level(&format!("touching, from A to B (points {with_points})"), &s, 3, TOUCHING_ENDS);
        put(&mut s, 2, (TOUCHING[0].0, TOUCHING[0].1 + 3.0));
        put(&mut s, 1, TOUCHING[1]);
        put(&mut s, 2, TOUCHING[0]);
        assert_one_bend_level(&format!("touching, from B to A (points {with_points})"), &s, 3, TOUCHING_BACK_ENDS);
        put(&mut s, 1, APART[0]);
        put(&mut s, 2, APART[1]);
        assert_one_bend(&format!("apart both ways (points {with_points})"), &s, 3, APART_ENDS);
        put(&mut s, 1, SHARING_HALF[0]);
        put(&mut s, 2, SHARING_HALF[1]);
        assert_straight(&format!("sharing x 2.5 to 3 (points {with_points})"), &s, 3, SHARING_HALF_ENDS);
    }
}

#[test]
fn a_connector_made_from_either_of_two_boxes_that_touch_up_and_down_leaves_it_by_the_side_that_faces_the_other() {
    for (begin_box, end_box, want) in [(TOUCHING[0], TOUCHING[1], TOUCHING_ENDS), (TOUCHING[1], TOUCHING[0], TOUCHING_BACK_ENDS)] {
        let (mut s, _dir) = opened(&boxes(false), None);
        put(&mut s, 2, end_box);
        put(&mut s, 1, begin_box);
        let made = run(&mut s, "connector.add", json!({"page": 1, "from": {"id": 1}, "to": {"id": 2}}));
        assert_eq!((made["begin"].clone(), made["end"].clone()), (json!({"id": 1, "point": null}), json!({"id": 2, "point": null})), "{made}");
        assert_one_bend_level(&format!("made from {begin_box:?}"), &s, id_of(&made), want);
    }
}

#[test]
fn boxes_half_an_inch_apart_up_and_down_are_left_by_the_bottom_and_three_eighths_or_a_quarter_apart_by_the_side_as_the_census_read_them() {
    for with_points in [true, false] {
        let (mut s, _dir) = opened(&boxes(with_points), Some(1));
        put(&mut s, 1, SECOND_TURNED[0]);
        put(&mut s, 2, SECOND_TURNED[1]);
        assert_one_bend(&format!("half an inch apart (points {with_points})"), &s, 3, SECOND_TURNED_ENDS);
        put(&mut s, 1, QUARTER_APART[0]);
        put(&mut s, 2, QUARTER_APART[1]);
        assert_one_bend_level(&format!("a quarter inch apart (points {with_points})"), &s, 3, QUARTER_APART_ENDS);
        put(&mut s, 2, THREE_EIGHTHS_APART[1]);
        assert_one_bend_level(&format!("three eighths of an inch apart (points {with_points})"), &s, 3, THREE_EIGHTHS_APART_ENDS);
        put(&mut s, 2, NEAR_ACROSS[1]);
        assert_one_bend_level(&format!("a quarter inch apart, half an inch across (points {with_points})"), &s, 3, NEAR_ACROSS_ENDS);
    }
}

#[test]
fn a_connector_made_between_boxes_half_an_inch_apart_up_and_down_leaves_by_the_bottom_and_three_eighths_or_a_quarter_apart_by_the_side() {
    for (pair, want, level) in [
        (SECOND_TURNED, SECOND_TURNED_ENDS, false),
        (QUARTER_APART, QUARTER_APART_ENDS, true),
        (THREE_EIGHTHS_APART, THREE_EIGHTHS_APART_ENDS, true),
        (NEAR_ACROSS, NEAR_ACROSS_ENDS, true),
    ] {
        let (mut s, _dir) = opened(&boxes(false), None);
        put(&mut s, 2, pair[1]);
        put(&mut s, 1, pair[0]);
        let c = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": 1}, "to": {"id": 2}})));
        let what = format!("made between {pair:?}");
        if level { assert_one_bend_level(&what, &s, c, want) } else { assert_one_bend(&what, &s, c, want) }
    }
}
