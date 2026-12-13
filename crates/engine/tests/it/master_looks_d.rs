//! The tangent masters' connection points follow their radii and Arc tangents draws a belt (S-R8), and each arrow of Circular
//! arrows holds its words on itself. Each test drops one master through the public commands, sets what a person would set and
//! reads the cells, the `Geometry` and the picture. Lengths are in inches, angles in degrees; a tangent figure's frame has its first circle at the begin point and its second at the end.

use diacraft_doc::{CellAddr, RowKey, Shape, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, shown_text_view};
use diacraft_render::{Renderer, View};
use serde_json::{Value, json};

use crate::endfill_roundtrip::render;
use crate::master_looks_b::{Section, all_sections, at, doc, drop_master, group_cell, read, resize, session, set};
use crate::native_common::{Dir, opened};
use crate::run;

const EPS: f64 = 1.0e-6;
/// The brief's tolerance for a tangent against its radius, in degrees.
const SQUARE: f64 = 0.01;
/// The pixels of a page inch in the picture that the outline is looked at in.
const PPI: f64 = 300.0;

/// One tangent line: the connection point (from 1) on the first circle, the one on the second, and whether its end on the first circle is above the axis.
struct Line {
    first: usize,
    second: usize,
    above: bool,
    /// The end on the second circle is on the other side of the axis (the crossing tangent).
    crosses: bool,
}

struct Tangents {
    master: &'static str,
    lines: &'static [Line],
    /// The points (from 1) at the centres of the two circles.
    centres: (usize, usize),
}

const CIRCLE_TANGENTS: Tangents = Tangents {
    master: "drawing-tools.circle-tangents",
    lines: &[Line { first: 1, second: 2, above: true, crosses: false }, Line { first: 3, second: 4, above: false, crosses: false }],
    centres: (5, 6),
};
const ARC_TANGENTS: Tangents = Tangents {
    master: "drawing-tools.arc-tangents",
    lines: &[Line { first: 4, second: 1, above: true, crosses: false }, Line { first: 3, second: 2, above: false, crosses: false }],
    centres: (5, 6),
};
const OPPOSITE_TANGENT: Tangents =
    Tangents { master: "drawing-tools.opposite-tangent", lines: &[Line { first: 1, second: 2, above: true, crosses: true }], centres: (3, 4) };

/// The connection points of the shape in its own frame, as `sheet.read` lists them.
fn points(s: &mut Session, id: u32) -> Vec<(f64, f64)> {
    let answer = run(s, "sheet.read", json!({ "id": id, "sections": ["Connections"], "count": 2000 }));
    let number = |cell: &Value| cell["value"].as_f64().or_else(|| cell["value"].as_str().and_then(|v| v.parse().ok()));
    answer["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|line| line["kind"] == "row")
        .map(|line| {
            let cells = line["cells"].as_array().unwrap();
            let at = |name: &str| cells.iter().find(|c| c["name"] == name).and_then(number).unwrap_or_else(|| panic!("no {name} in {line}"));
            (at("X"), at("Y"))
        })
        .collect()
}

fn radius(s: &Session, id: u32, row: &str) -> f64 {
    let sheet = SheetRef::Shape(at(s, id));
    read(s, &sheet, &CellAddr::in_row("Control", None, RowKey::name(row), "Y")).unwrap().abs()
}

fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// The angle between two directions, in degrees from 0 to 180.
fn between(u: (f64, f64), v: (f64, f64)) -> f64 {
    ((u.0 * v.1 - u.1 * v.0).abs()).atan2(u.0 * v.0 + u.1 * v.1).to_degrees()
}

/// Whether a shown section draws the straight line between `a` and `b` (in either direction).
fn drawn(sections: &[Section], a: (f64, f64), b: (f64, f64)) -> bool {
    let close = |p: (f64, f64), q: (f64, f64)| distance(p, q) < 1.0e-5;
    sections.iter().filter(|g| !g.hidden).any(|g| {
        g.rows.windows(2).any(|w| {
            let (from, to) = ((w[0].x, w[0].y), (w[1].x, w[1].y));
            w[1].kind == "LineTo" && (close(from, a) && close(to, b) || close(from, b) && close(to, a))
        })
    })
}

/// Every point on a circle is on that circle, the line of each pair is square to the radius at both ends and is drawn, and the centres' points are the centres.
fn check_points(s: &mut Session, id: u32, t: &Tangents, when: &str) {
    let list = points(s, id);
    let all = all_sections(s, id);
    let width = group_cell(s, id, "Width");
    let (r1, r2) = (radius(s, id, "Row_1"), radius(s, id, "Row_2"));
    let (c1, c2) = ((0.0, 0.0), (width, 0.0));
    let place = |n: usize| *list.get(n - 1).unwrap_or_else(|| panic!("{}: no point {n} in {list:?}", t.master));
    for (n, centre) in [(t.centres.0, c1), (t.centres.1, c2)] {
        assert!(distance(place(n), centre) < 1.0e-5, "{} {when}: point {n} is {:?}, the centre is {centre:?}", t.master, place(n));
    }
    for line in t.lines {
        let (p, q) = (place(line.first), place(line.second));
        let at = |what: &str| {
            format!("{} {when}: {what} (points {} and {}: {p:?}, {q:?}; r1 {r1}, r2 {r2}, width {width})", t.master, line.first, line.second)
        };
        assert!((distance(p, c1) - r1).abs() < 1.0e-5, "{}", at("the first end is not on its circle"));
        assert!((distance(q, c2) - r2).abs() < 1.0e-5, "{}", at("the second end is not on its circle"));
        let along = (q.0 - p.0, q.1 - p.1);
        let first = between((p.0 - c1.0, p.1 - c1.1), along);
        let second = between((q.0 - c2.0, q.1 - c2.1), along);
        assert!((first - 90.0).abs() < SQUARE, "{} ({first} degrees)", at("the line is not square to the first radius"));
        assert!((second - 90.0).abs() < SQUARE, "{} ({second} degrees)", at("the line is not square to the second radius"));
        assert_eq!(p.1 > 0.0, line.above, "{}", at("the first end is on the wrong side"));
        assert_eq!(q.1 > 0.0, line.above != line.crosses, "{}", at("the second end is on the wrong side"));
        assert!(drawn(&all, p, q), "{}", at("the line between them is not drawn"));
    }
}

/// Drags one radius handle until its radius is `factor` times what it was.
fn drag_radius(s: &mut Session, id: u32, row: &str, factor: f64) -> f64 {
    let before = radius(s, id, row);
    run(s, "shape.move_control", json!({ "id": id, "row": row, "dx": 0.0, "dy": before * (factor - 1.0) }));
    let after = radius(s, id, row);
    assert!((after - before * factor).abs() < 1.0e-5, "{row}: {before} to {after}, asked for times {factor}");
    after
}

// ---- Part (a): the connection points follow the radii --------------------------------------------------------------------------

#[test]
fn the_points_of_the_tangent_masters_are_the_ends_of_their_lines_at_every_radius() {
    // The crossing tangent exists while the two radii together are less than the span, so its radii grow by less.
    for (t, factors) in [(&CIRCLE_TANGENTS, [2.0, 2.0]), (&ARC_TANGENTS, [2.0, 2.0]), (&OPPOSITE_TANGENT, [1.4, 1.9984])] {
        for (row, factor) in ["Row_1", "Row_2"].into_iter().zip(factors) {
            let mut s = session();
            let id = drop_master(&mut s, t.master);
            check_points(&mut s, id, t, "on drop");
            let (before, radii) = (points(&mut s, id), (radius(&s, id, "Row_1"), radius(&s, id, "Row_2")));
            drag_radius(&mut s, id, row, factor);
            check_points(&mut s, id, t, &format!("after {row} times {factor}"));
            assert_ne!(points(&mut s, id), before, "{}: the points moved", t.master);
            // One undo step puts the radius and the points back.
            run(&mut s, "edit.undo", json!({}));
            assert_eq!(points(&mut s, id), before, "{}: one undo puts the points back", t.master);
            assert_eq!((radius(&s, id, "Row_1"), radius(&s, id, "Row_2")), radii, "{}: one undo puts the radii back", t.master);
        }
    }
}

#[test]
fn the_points_stay_the_tangents_ends_when_an_end_of_the_figure_is_moved() {
    for t in [&CIRCLE_TANGENTS, &ARC_TANGENTS, &OPPOSITE_TANGENT] {
        let mut s = session();
        let id = drop_master(&mut s, t.master);
        let width = group_cell(&s, id, "Width");
        set(&mut s, id, "EndX", &format!("BeginX+{} in", width * 1.75));
        assert!((group_cell(&s, id, "Width") - width * 1.75).abs() < 1.0e-5, "{}: the figure is longer", t.master);
        check_points(&mut s, id, t, "after its end moved");
    }
}

#[test]
fn a_tangent_figure_whose_tangents_do_not_exist_keeps_every_point_on_its_circle() {
    for t in [&CIRCLE_TANGENTS, &ARC_TANGENTS, &OPPOSITE_TANGENT] {
        for (r1, r2) in [("0", "0.25*Width"), ("0.25*Width", "0"), ("3*Width", "0.1*Width"), ("0.1*Width", "3*Width"), ("0", "0")] {
            let mut s = session();
            let id = drop_master(&mut s, t.master);
            set(&mut s, id, "Controls.Row_1.Y", r1);
            set(&mut s, id, "Controls.Row_2.Y", r2);
            let width = group_cell(&s, id, "Width");
            let (a, b) = (radius(&s, id, "Row_1"), radius(&s, id, "Row_2"));
            let list = points(&mut s, id);
            for line in t.lines {
                let (p, q) = (list[line.first - 1], list[line.second - 1]);
                assert!((distance(p, (0.0, 0.0)) - a).abs() < 1.0e-5, "{} ({r1}, {r2}): {p:?} on the first circle of {a}", t.master);
                assert!((distance(q, (width, 0.0)) - b).abs() < 1.0e-5, "{} ({r1}, {r2}): {q:?} on the second circle of {b}", t.master);
            }
            for section in all_sections(&s, id) {
                assert!(section.rows.iter().all(|r| [r.x, r.y, r.a, r.b].iter().all(|v| v.is_finite())), "{}: {section:?}", t.master);
            }
            // It still draws.
            assert!(!render(&s).rgba_premul.is_empty());
        }
    }
}

// ---- Part (b): Arc tangents draws a belt ----------------------------------------------------------------------------------------

/// An arc of a circle that a section draws: its centre, radius and the angles it covers, from `from` anticlockwise for `sweep` degrees.
#[derive(Debug)]
struct Arc {
    centre: (f64, f64),
    r: f64,
    from: f64,
    sweep: f64,
}

fn degrees_of(p: (f64, f64), centre: (f64, f64)) -> f64 {
    (p.1 - centre.1).atan2(p.0 - centre.0).to_degrees().rem_euclid(360.0)
}

/// The circle through three places.
fn circle_through(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> ((f64, f64), f64) {
    let d = 2.0 * (a.0 * (b.1 - c.1) + b.0 * (c.1 - a.1) + c.0 * (a.1 - b.1));
    assert!(d.abs() > 1.0e-12, "an arc through three places in a line: {a:?} {b:?} {c:?}");
    let sq = |p: (f64, f64)| p.0 * p.0 + p.1 * p.1;
    let x = (sq(a) * (b.1 - c.1) + sq(b) * (c.1 - a.1) + sq(c) * (a.1 - b.1)) / d;
    let y = (sq(a) * (c.0 - b.0) + sq(b) * (a.0 - c.0) + sq(c) * (b.0 - a.0)) / d;
    ((x, y), distance((x, y), a))
}

/// What the shown sections draw of circles: their arcs and their whole ellipses.
fn arcs(sections: &[Section]) -> Vec<Arc> {
    let mut out = Vec::new();
    for g in sections.iter().filter(|g| !g.hidden && !g.no_line) {
        for (n, row) in g.rows.iter().enumerate() {
            if row.kind == "Ellipse" {
                out.push(Arc { centre: (row.x, row.y), r: row.a - row.x, from: 0.0, sweep: 360.0 });
            } else if row.kind == "EllipticalArcTo" {
                let start = (g.rows[n - 1].x, g.rows[n - 1].y);
                let (end, via) = ((row.x, row.y), (row.a, row.b));
                let (centre, r) = circle_through(start, via, end);
                let (s, v, e) = (degrees_of(start, centre), degrees_of(via, centre), degrees_of(end, centre));
                let forward = (e - s).rem_euclid(360.0);
                // Anticlockwise from the start when the through place comes first, else the other way round.
                let (from, sweep) = if (v - s).rem_euclid(360.0) <= forward { (s, forward) } else { (e, 360.0 - forward) };
                out.push(Arc { centre, r, from, sweep });
            }
        }
    }
    out
}

/// Whether the outline holds the place of the circle at `degrees`.
fn covered(all: &[Arc], centre: (f64, f64), r: f64, degrees: f64) -> bool {
    all.iter()
        .filter(|a| distance(a.centre, centre) < 1.0e-5 && (a.r - r).abs() < 1.0e-5)
        .any(|a| (degrees - a.from).rem_euclid(360.0) <= a.sweep + 1.0e-6)
}

/// The half angle, from the axis towards the other circle's side, at which the tangents touch both circles.
fn contact(s: &Session, id: u32) -> f64 {
    let width = group_cell(s, id, "Width");
    let (r1, r2) = (radius(s, id, "Row_1"), radius(s, id, "Row_2"));
    90.0 - ((r1 - r2) / width).asin().to_degrees()
}

/// Each of the two circles shows only its outer arc: the first circle the angles beyond the contacts, the second those within them. Returns the samples that showed and that did not.
fn check_belt(s: &Session, id: u32, when: &str) {
    let width = group_cell(s, id, "Width");
    let (r1, r2) = (radius(s, id, "Row_1"), radius(s, id, "Row_2"));
    let all = all_sections(s, id);
    let drawn = arcs(&all);
    let half = contact(s, id);
    for (n, (centre, r)) in [((0.0, 0.0), r1), ((width, 0.0), r2)].into_iter().enumerate() {
        for step in 0..36 {
            let at = f64::from(step) * 10.0;
            // The angle from the axis that points to the second circle, from 0 to 180.
            let from_axis = (at + 180.0).rem_euclid(360.0) - 180.0;
            if (from_axis.abs() - half).abs() < 1.0 {
                continue;
            }
            let outer = if n == 0 { from_axis.abs() > half } else { from_axis.abs() < half };
            assert_eq!(covered(&drawn, centre, r, at), outer, "{when}: circle {} at {at} degrees (contact {half}): {drawn:?}", n + 1);
        }
    }
    // The two arcs and the two tangent lines are one closed outline.
    let shown: Vec<&Section> = all.iter().filter(|g| !g.hidden).collect();
    assert_eq!(shown.len(), 1, "{when}: one outline: {shown:?}");
    let rows = &shown[0].rows;
    assert_eq!(rows.iter().filter(|r| r.kind == "MoveTo").count(), 1, "{when}: one run: {rows:?}");
    assert_eq!(rows.iter().filter(|r| r.kind == "LineTo").count(), 2, "{when}: two straight lines: {rows:?}");
    assert_eq!(rows.iter().filter(|r| r.kind == "EllipticalArcTo").count(), 2, "{when}: two arcs: {rows:?}");
    let (first, last) = (&rows[0], &rows[rows.len() - 1]);
    assert!(distance((first.x, first.y), (last.x, last.y)) < 1.0e-5, "{when}: closed: {rows:?}");
}

/// The picture is dark at every outer sample of the two circles and white at every inner one (the line made thick enough to see).
fn check_picture(s: &Session, id: u32, when: &str) {
    let width = group_cell(s, id, "Width");
    let (r1, r2) = (radius(s, id, "Row_1"), radius(s, id, "Row_2"));
    let begin = (group_cell(s, id, "BeginX"), group_cell(s, id, "BeginY"));
    let half = contact(s, id);
    let view = View::fit_page(doc(s), 1, PPI).expect("the page has a size");
    let picture = Renderer::new().render(doc(s), 1, &view);
    let (w, h) = (i64::from(picture.width), i64::from(picture.height));
    let ink = |x: f64, y: f64| {
        let (col, row) = ((x * PPI) as i64, (h as f64 - y * PPI) as i64);
        (-1..=1).any(|dy| {
            (-1..=1).any(|dx| {
                let (c, r) = ((col + dx).clamp(0, w - 1), (row + dy).clamp(0, h - 1));
                let at = usize::try_from((r * w + c) * 4).unwrap();
                picture.rgba_premul[at..at + 3].iter().any(|v| *v < 200)
            })
        })
    };
    for (n, (centre, r)) in [(0.0, r1), (width, r2)].into_iter().enumerate() {
        for step in 0..36 {
            let at = f64::from(step) * 10.0;
            let from_axis = (at + 180.0).rem_euclid(360.0) - 180.0;
            // Near a contact the straight line runs by, and where the circles touch, so does the other circle.
            if (from_axis.abs() - half).abs() < 12.0 || from_axis.abs() < 15.0 && n == 0 || from_axis.abs() > 165.0 && n == 1 {
                continue;
            }
            let outer = if n == 0 { from_axis.abs() > half } else { from_axis.abs() < half };
            let (sin, cos) = at.to_radians().sin_cos();
            let seen = ink(begin.0 + centre + r * cos, begin.1 + r * sin);
            assert_eq!(seen, outer, "{when}: the picture at circle {} angle {at} (contact {half})", n + 1);
        }
    }
}

#[test]
fn arc_tangents_draws_each_circles_outer_arc_and_the_two_tangents_as_one_belt() {
    let mut s = session();
    let id = drop_master(&mut s, "drawing-tools.arc-tangents");
    run(&mut s, "shape.format", json!({ "ids": [id], "weight": 0.75, "line": "#000000" }));
    check_belt(&s, id, "on drop");
    check_picture(&s, id, "on drop");
    for (row, factor) in [("Row_1", 2.0), ("Row_2", 2.0)] {
        let mut s = session();
        let id = drop_master(&mut s, "drawing-tools.arc-tangents");
        run(&mut s, "shape.format", json!({ "ids": [id], "weight": 0.75, "line": "#000000" }));
        drag_radius(&mut s, id, row, factor);
        check_belt(&s, id, &format!("after {row} times {factor}"));
        if row == "Row_2" {
            check_picture(&s, id, &format!("after {row} times {factor}"));
        }
    }
}

#[test]
fn arc_tangents_whose_circles_hold_one_another_draws_both_circles_whole() {
    for row in ["Controls.Row_1.Y", "Controls.Row_2.Y"] {
        let mut s = session();
        let id = drop_master(&mut s, "drawing-tools.arc-tangents");
        set(&mut s, id, "Controls.Row_1.Y", "0.25*Width");
        set(&mut s, id, "Controls.Row_2.Y", "0.25*Width");
        set(&mut s, id, row, "1.5*Width");
        let drawn = arcs(&all_sections(&s, id));
        assert_eq!(drawn.len(), 2, "{row}: {drawn:?}");
        assert!(drawn.iter().all(|a| (a.sweep - 360.0).abs() < 1.0e-9), "{row}: {drawn:?}");
    }
}

// ---- Part (d): Circular arrows' words -------------------------------------------------------------------------------------------

/// The members of the group by name: `(name, id)`. An instance holds no names of its own; its master's shape does, in the same order.
fn members(s: &Session, id: u32) -> Vec<(String, u32)> {
    let top = at(s, id);
    let shape: &Shape = doc(s).shape(&top).unwrap();
    let master = shape.master.and_then(|m| doc(s).master(m)).expect("a master");
    let names = master.shapes.iter().next().expect("its shape").children.iter().map(|m| m.name.as_deref().unwrap_or("").to_owned());
    names.zip(shape.children.iter().map(|m| m.id)).collect()
}

fn member_id(s: &Session, group: u32, name: &str) -> u32 {
    members(s, group).into_iter().find(|(n, _)| n == name).unwrap_or_else(|| panic!("no member {name}")).1
}

fn member_cell(s: &Session, id: u32, name: &str) -> f64 {
    let sheet = SheetRef::Shape(at(s, id));
    read(s, &sheet, &CellAddr::direct(name)).unwrap_or_else(|| panic!("member {id} holds no number in {name}"))
}

/// The text block of a member in the group's frame: its middle, its width and its height. The members fill the group's box, so their frame is the group's.
fn block(s: &Session, id: u32) -> ((f64, f64), f64, f64) {
    let pin = (member_cell(s, id, "TxtPinX"), member_cell(s, id, "TxtPinY"));
    let size = (member_cell(s, id, "TxtWidth"), member_cell(s, id, "TxtHeight"));
    let loc = (member_cell(s, id, "TxtLocPinX"), member_cell(s, id, "TxtLocPinY"));
    assert!((loc.0 - size.0 / 2.0).abs() < EPS && (loc.1 - size.1 / 2.0).abs() < EPS, "the block is pinned at its middle: {loc:?} {size:?}");
    (pin, size.0, size.1)
}

/// The places of an arrow's outline as `(angle, share of the half box)`, in the order the outline runs.
fn polar(width: f64, height: f64, arrow: &Section) -> Vec<(f64, f64)> {
    arrow
        .points()
        .into_iter()
        .map(|(x, y)| {
            let (u, v) = ((x / width - 0.5) * 2.0, (y / height - 0.5) * 2.0);
            (v.atan2(u).to_degrees(), u.hypot(v))
        })
        .collect()
}

/// The difference of two angles, from -180 to 180.
fn turned(from: f64, to: f64) -> f64 {
    (to - from + 540.0).rem_euclid(360.0) - 180.0
}

/// Each arrow in use holds its words on itself: its block's middle is the middle of the arrow's band, no wider than the arrow, upright, and no two blocks overlap.
fn check_words(s: &Session, id: u32, count: u32, when: &str) {
    let (width, height) = (group_cell(s, id, "Width"), group_cell(s, id, "Height"));
    let mut blocks = Vec::new();
    for k in 1..=count {
        let name = format!("Circle {k}");
        let member = member_id(s, id, &name);
        let part = crate::master_looks_b::parts(s, id).into_iter().skip(1).find(|p| doc(s).shape(&p.at).is_some_and(|shape| shape.id == member));
        let arrow: Vec<Section> = part.unwrap().sections.into_iter().filter(|g| !g.hidden).collect();
        assert_eq!(arrow.len(), 1, "{when}: {name} draws one arrow");
        let places = polar(width, height, &arrow[0]);
        // The band runs from the outline's first place to where the barb stands out beyond it; the tip stands ahead of that, on the band's middle.
        let from = places[0].0;
        let barb = places.iter().find(|p| (p.1 - 1.0).abs() < 1.0e-3).unwrap().0;
        let tip = places.windows(3).find(|w| (w[0].1 - 1.0).abs() < 1.0e-3 && (w[1].1 - 0.725).abs() < 1.0e-3).map(|w| w[1].0).unwrap();
        let (middle, whole) = (from + turned(from, barb) / 2.0, turned(from, tip).abs());
        let (pin, w, h) = block(s, member);
        let (u, v) = ((pin.0 / width - 0.5) * 2.0, (pin.1 / height - 0.5) * 2.0);
        let (angle, share) = (v.atan2(u).to_degrees(), u.hypot(v));
        assert!((share - 0.725).abs() < 1.0e-3, "{when} {name}: the block's middle is {share} out, the band's middle is 0.725");
        assert!(turned(angle, middle).abs() < 0.5, "{when} {name}: the block's middle at {angle} degrees, the band's at {middle}");
        let arrow_width = (0.725 * width) * (whole / 2.0).to_radians().sin();
        assert!(w > 0.0 && w <= arrow_width + 1.0e-5, "{when} {name}: the block is {w} wide, the arrow {arrow_width}");
        assert!(h > 0.0 && h < height / 2.0, "{when} {name}: block height {h} of {height}");
        assert_eq!(member_cell(s, member, "TxtAngle"), 0.0, "{when} {name}: upright");
        blocks.push((name, pin, w, h));
    }
    for (i, a) in blocks.iter().enumerate() {
        for b in &blocks[i + 1..] {
            let (dx, dy) = ((a.1.0 - b.1.0).abs(), (a.1.1 - b.1.1).abs());
            assert!(dx >= (a.2 + b.2) / 2.0 - EPS || dy >= (a.3 + b.3) / 2.0 - EPS, "{when}: {} and {} overlap: {a:?} {b:?}", a.0, b.0);
        }
    }
}

fn arrows_with_words(count: u32) -> (Session, u32) {
    let mut s = session();
    let id = drop_master(&mut s, "marketing.circular-arrows");
    run(&mut s, "shapedata.set", json!({ "id": id, "row": "subtype", "value": count.to_string() }));
    for (name, words) in [("Circle 1", "ALPHA"), ("Circle 2", "BETA")] {
        let member = member_id(&s, id, name);
        run(&mut s, "shape.set_text", json!({ "id": member, "text": words }));
    }
    (s, id)
}

#[test]
fn the_words_of_each_circular_arrow_stand_on_that_arrow_and_not_on_each_other() {
    for count in [3_u32, 4, 5] {
        let (s, id) = arrows_with_words(count);
        check_words(&s, id, count, &format!("{count} arrows"));
        for (name, words) in [("Circle 1", "ALPHA"), ("Circle 2", "BETA")] {
            let member = member_id(&s, id, name);
            assert_eq!(shown_text_view(doc(&s), 1, member).map(|v| v.chars).unwrap_or_default(), words);
        }
    }
}

#[test]
fn the_words_follow_their_arrows_when_the_group_is_made_wider() {
    let (mut s, id) = arrows_with_words(5);
    let (width, height) = (group_cell(&s, id, "Width"), group_cell(&s, id, "Height"));
    resize(&mut s, id, width * 2.0, height);
    check_words(&s, id, 5, "twice as wide");
}

// ---- Saved and opened again ------------------------------------------------------------------------------------------------------

/// What the page shows of the first shape: its connection points and its picture.
fn shows(s: &Session) -> (Vec<(f64, f64)>, Vec<u8>) {
    let page = doc(s).pages.get(0).unwrap();
    let id = page.shapes.iter().next().unwrap().id;
    let places = connection_points(doc(s), page.id, id).into_iter().map(|p| (p.x, p.y)).collect();
    (places, render(s).rgba_premul.clone())
}

#[test]
fn the_points_the_belt_and_the_words_keep_their_places_through_vsdx_odg_and_diacraft_files() {
    let tangents = |master: &str| {
        let mut s = session();
        let id = drop_master(&mut s, master);
        run(&mut s, "shape.format", json!({ "ids": [id], "weight": 1.5, "line": "#000000" }));
        drag_radius(&mut s, id, "Row_2", 1.5);
        s
    };
    let cases: Vec<(&str, Session)> = vec![
        ("circle-tangents", tangents("drawing-tools.circle-tangents")),
        ("arc-tangents", tangents("drawing-tools.arc-tangents")),
        ("opposite-tangent", tangents("drawing-tools.opposite-tangent")),
        ("circular-arrows", arrows_with_words(3).0),
    ];
    for (name, mut s) in cases {
        let before = shows(&s);
        let dir = Dir::new();
        for extension in ["vsdx", "odg", "diacraft"] {
            let path = dir.path(&format!("{name}.{extension}"));
            run(&mut s, "file.save_as", json!({ "path": path }));
            let again = opened(&path);
            let after = shows(&again);
            assert_eq!(after.0.len(), before.0.len(), "{name}.{extension}: the points are all there");
            for (a, b) in after.0.iter().zip(&before.0) {
                assert!(distance(*a, *b) < 1.0e-3, "{name}.{extension}: a point at {a:?}, it was at {b:?}");
            }
            let differing = after.1.as_chunks::<4>().0.iter().zip(before.1.as_chunks::<4>().0).filter(|(a, b)| a != b).count();
            assert_eq!((after.1.len(), differing), (before.1.len(), 0), "{name}.{extension}: the picture is the same");
        }
    }
}
