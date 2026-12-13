//! **A relationship line glued to a Class's top point and another Class's bottom point leaves the one upward and arrives at the other from below**, wherever the Classes stand.
//!
//! The bug (released 0.2.6, seen while a video was recorded on 2026-12-09): an Inheritance line from a child Class's top connection point to its parent's bottom one ran up, across
//! and up until the child moved up, or sideways by 0.8 in or more. Then it left along the child's top edge, ran up beside the child, and arrived along the parent's bottom edge, its
//! arrowhead lying flat on that edge. A Class's four points face no way (`DirX` and `DirY` are 0, as the stencil gives them), so both ends were routed as free ends, which run
//! along the longer of the two distances between them: once the level distance passed the upright one, the route was a level Z whose first and last legs lay on the two boxes'
//! edges. A move down and a little sideways makes the upright distance longer, so it kept the right route. An end glued to a point that faces no way and stands on its shape's
//! box now leaves that box outward through the side the point is on.
//!
//! Each test reads the route on the page after the move (`connector_path` carries the connector's rows, which are in its own turned frame, to the page) and holds it to three
//! things: its first leg goes up from the child's top point, its last leg comes up into the parent's bottom point, and no leg runs along an edge of either box.

use std::sync::Arc;

use diacraft_doc::{Connect, Connects};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, connector_path, shape_frame};
use serde_json::json;

use crate::edit::{doc, id_of};
use crate::run;

/// Coordinates closer than this are the same, in inches.
const TOLERANCE: f64 = 1.0e-6;

type P = (f64, f64);

/// The connection point of a Class at the middle of its top edge, and the one at the middle of its bottom edge (`IX` 3 and 2: the stencil's order is left, right, bottom, top).
const TOP: u32 = 3;
const BOTTOM: u32 = 2;

/// The bug's places, the middles of the drops in inches: the parent above and to the right, the child below and to the left.
const PARENT: P = (5.85, 6.5);
const CHILD: P = (3.9, 3.0);

/// The relationship lines of the UML Class stencil, by master id.
const ASSOCIATION: &str = "uml-class.association";
const DIRECTED_ASSOCIATION: &str = "uml-class.directed-association";
const AGGREGATION: &str = "uml-class.aggregation";
const COMPOSITION: &str = "uml-class.composition";
const INHERITANCE: &str = "uml-class.generalization";
const INTERFACE_REALIZATION: &str = "uml-class.realization";
const DEPENDENCY: &str = "uml-class.dependency";

/// A drawing of the UML Class template, US units. Its page's space between shapes is 1 in.
fn class_drawing() -> Session {
    drawing("uml_class")
}

/// A drawing of the UML Class template whose page's space between shapes is 0.375 in, as the vectors have it.
fn spaced_class_drawing() -> Session {
    let mut s = class_drawing();
    run(&mut s, "page.set_routing", json!({"between_shapes": {"x": 0.375, "y": 0.375}}));
    s
}

fn dropped(s: &mut Session, master: &str, at: P) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": master, "page": 1, "x": at.0, "y": at.1})))
}

/// A line of `master` dropped aside and glued from the child's top point to the parent's bottom point, as the bug's steps glue it.
fn joined(s: &mut Session, master: &str, child: u32, parent: u32) -> u32 {
    let line = dropped(s, master, (1.0, 1.0));
    run(s, "connector.reconnect", json!({"id": line, "end": "begin", "target": {"id": child, "point": TOP}}));
    run(s, "connector.reconnect", json!({"id": line, "end": "end", "target": {"id": parent, "point": BOTTOM}}));
    line
}

/// Moves shape `id` by `(dx, dy)` inches.
fn moved(s: &mut Session, id: u32, dx: f64, dy: f64) {
    run(s, "shape.move", json!({"ids": [id], "dx": dx, "dy": dy}));
}

/// The box of shape `id` on page 1 (none of these is turned): left, bottom, right, top.
fn box_of(s: &Session, id: u32) -> [f64; 4] {
    let f = shape_frame(doc(s), 1, id).unwrap_or_else(|| panic!("no shape {id}"));
    assert!(f.angle.abs() < TOLERANCE && !f.flip_x && !f.flip_y, "shape {id} is turned or flipped: {f:?}");
    [f.x, f.y, f.x + f.width, f.y + f.height]
}

/// The place on the page of connection point `index` of shape `id`.
fn point(s: &Session, id: u32, index: u32) -> P {
    let p = connection_points(doc(s), 1, id).into_iter().find(|p| p.index == index).unwrap_or_else(|| panic!("shape {id} has no point {index}"));
    (p.x, p.y)
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() < TOLERANCE
}

/// How much the spans `a` and `b` (each low to high, in any order) overlap: 0 or less for spans that only touch or are apart.
fn overlap(a: (f64, f64), b: (f64, f64)) -> f64 {
    a.0.max(a.1).min(b.0.max(b.1)) - a.0.min(a.1).max(b.0.min(b.1))
}

/// The leg of `route` that runs along an edge of the box `b` (left, bottom, right, top), if one does: a level leg on its bottom or top whose span covers some of the box's
/// width, or an upright one on its left or right that covers some of its height.
fn leg_on_edge(route: &[P], b: [f64; 4]) -> Option<(P, P)> {
    route.windows(2).map(|w| (w[0], w[1])).find(|(p, q)| {
        let level = same(p.1, q.1) && (same(p.1, b[1]) || same(p.1, b[3])) && overlap((p.0, q.0), (b[0], b[2])) > TOLERANCE;
        let upright = same(p.0, q.0) && (same(p.0, b[0]) || same(p.0, b[2])) && overlap((p.1, q.1), (b[1], b[3])) > TOLERANCE;
        level || upright
    })
}

/// The route of `line` on the page.
fn route_of(s: &Session, line: u32) -> Vec<P> {
    connector_path(doc(s), 1, line).unwrap_or_else(|| panic!("connector {line} has no path")).points
}

/// Whether `line`'s route leaves the top point of `child` going up and arrives at the bottom point of `parent` coming up into it, every leg level or upright and none along an
/// edge of either Class.
fn holds(s: &Session, line: u32, child: u32, parent: u32, what: &str) {
    holds_at(s, line, (child, TOP), (parent, BOTTOM), what);
}

/// [`holds`] for any two shapes: `child` and `parent` are each a shape and the `IX` of the point the line is glued to, the middle of the child's top edge and of the parent's
/// bottom edge.
fn holds_at(s: &Session, line: u32, (child, top): (u32, u32), (parent, bottom): (u32, u32), what: &str) {
    let route = route_of(s, line);
    let (from, to) = (point(s, child, top), point(s, parent, bottom));
    // The points the line is glued to are the middle of the child's top edge and of the parent's bottom edge.
    let (c, p) = (box_of(s, child), box_of(s, parent));
    assert!(
        same(from.0, (c[0] + c[2]) / 2.0) && same(from.1, c[3]),
        "{what}: the child's point {top} is at {from:?}, not the middle of its top edge {c:?}"
    );
    assert!(
        same(to.0, (p[0] + p[2]) / 2.0) && same(to.1, p[1]),
        "{what}: the parent's point {bottom} is at {to:?}, not the middle of its bottom edge {p:?}"
    );
    assert!(route.len() >= 2, "{what}: a route of {} points: {route:?}", route.len());
    let n = route.len();
    let near = |a: P, b: P| same(a.0, b.0) && same(a.1, b.1);
    assert!(
        near(route[0], from) && near(route[n - 1], to),
        "{what}: the route runs {:?} to {:?}, its glue is at {from:?} and {to:?}: {route:?}",
        route[0],
        route[n - 1]
    );
    for w in route.windows(2) {
        assert!(same(w[0].0, w[1].0) || same(w[0].1, w[1].1), "{what}: a slanted leg from {:?} to {:?}: {route:?}", w[0], w[1]);
    }
    let (second, before_last) = (route[1], route[n - 2]);
    assert!(
        same(second.0, from.0) && second.1 > from.1 + TOLERANCE,
        "{what}: the first leg goes from {from:?} to {second:?}, not up out of the child's top: {route:?}"
    );
    assert!(
        same(before_last.0, to.0) && before_last.1 < to.1 - TOLERANCE,
        "{what}: the last leg comes from {before_last:?} into {to:?}, not up into the parent's bottom: {route:?}"
    );
    for (name, b) in [("child", c), ("parent", p)] {
        assert!(
            leg_on_edge(&route, b).is_none(),
            "{what}: the leg {:?} runs along an edge of the {name}'s box {b:?}: {route:?}",
            leg_on_edge(&route, b)
        );
    }
}

/// The bug's drawing: a parent Class, a child Class under it and to its left, and a line of `master` from the child's top point to the parent's bottom point. → the session, the
/// child, the parent and the line.
fn pair(master: &str) -> (Session, u32, u32, u32) {
    pair_on(class_drawing(), master)
}

/// The same on the drawing `s`.
fn pair_on(mut s: Session, master: &str) -> (Session, u32, u32, u32) {
    let parent = dropped(&mut s, "uml-class.class", PARENT);
    let child = dropped(&mut s, "uml-class.class", CHILD);
    let line = joined(&mut s, master, child, parent);
    holds(&s, line, child, parent, "as glued");
    (s, child, parent, line)
}

/// The bug's steps with a line of `master`: glued, then the child moved 0.8 in to the left.
fn moved_sideways_holds(master: &str) {
    let (mut s, child, parent, line) = pair(master);
    moved(&mut s, child, -0.8, 0.0);
    holds(&s, line, child, parent, &format!("{master}, the child moved 0.8 in to the left"));
}

#[test]
fn an_inheritance_line_leaves_the_child_upward_after_the_child_moves_sideways() {
    moved_sideways_holds(INHERITANCE);
}

#[test]
fn an_inheritance_line_leaves_the_child_upward_after_the_child_moves_up() {
    let (mut s, child, parent, line) = pair(INHERITANCE);
    moved(&mut s, child, 0.0, 1.0);
    holds(&s, line, child, parent, "the child moved 1 in up");
}

#[test]
fn an_inheritance_line_keeps_its_route_up_across_and_up_after_the_child_moves_down_and_a_little_sideways() {
    let (mut s, child, parent, line) = pair(INHERITANCE);
    moved(&mut s, child, -0.3, -0.5);
    holds(&s, line, child, parent, "the child moved 0.3 in to the left and 0.5 in down");
}

#[test]
fn an_inheritance_line_leaves_the_child_upward_wherever_the_child_moves_beside_the_parent() {
    // Sideways both ways and further, and up: every move that leaves the child's top under the parent's bottom.
    for (dx, dy) in [(-0.8, 0.0), (-2.0, 0.0), (0.8, 0.0), (2.5, 0.0), (-1.5, 1.0), (1.0, 0.5)] {
        let (mut s, child, parent, line) = pair(INHERITANCE);
        moved(&mut s, child, dx, dy);
        holds(&s, line, child, parent, &format!("the child moved by ({dx}, {dy})"));
    }
}

#[test]
fn two_children_of_one_parent_both_leave_upward_after_one_child_moves_sideways() {
    // The longer form of the bug's steps: a second child to the right of the parent with an Inheritance line of its own to the parent's bottom point.
    let mut s = class_drawing();
    let parent = dropped(&mut s, "uml-class.class", PARENT);
    let left = dropped(&mut s, "uml-class.class", CHILD);
    let right = dropped(&mut s, "uml-class.class", (7.8, 3.0));
    let (to_left, to_right) = (joined(&mut s, INHERITANCE, left, parent), joined(&mut s, INHERITANCE, right, parent));
    holds(&s, to_left, left, parent, "the left child, as glued");
    holds(&s, to_right, right, parent, "the right child, as glued");
    moved(&mut s, left, -0.8, 0.0);
    holds(&s, to_left, left, parent, "the left child, moved 0.8 in to the left");
    holds(&s, to_right, right, parent, "the right child, after the left one moved");
}

#[test]
fn an_association_line_leaves_the_class_upward_after_the_class_moves_sideways() {
    moved_sideways_holds(ASSOCIATION);
}

#[test]
fn a_directed_association_line_leaves_the_class_upward_after_the_class_moves_sideways() {
    moved_sideways_holds(DIRECTED_ASSOCIATION);
}

#[test]
fn an_aggregation_line_leaves_the_class_upward_after_the_class_moves_sideways() {
    moved_sideways_holds(AGGREGATION);
}

#[test]
fn a_composition_line_leaves_the_class_upward_after_the_class_moves_sideways() {
    moved_sideways_holds(COMPOSITION);
}

#[test]
fn an_interface_realization_line_leaves_the_class_upward_after_the_class_moves_sideways() {
    moved_sideways_holds(INTERFACE_REALIZATION);
}

#[test]
fn a_dependency_line_leaves_the_class_upward_after_the_class_moves_sideways() {
    moved_sideways_holds(DEPENDENCY);
}

#[test]
fn an_interface_realization_to_an_interface_arrives_from_below_after_the_class_moves_sideways() {
    // Interface's points are the Class's: four that face no way, at the middles of its sides.
    let mut s = class_drawing();
    let interface = dropped(&mut s, "uml-class.interface", PARENT);
    let class = dropped(&mut s, "uml-class.class", CHILD);
    let line = joined(&mut s, INTERFACE_REALIZATION, class, interface);
    holds(&s, line, class, interface, "as glued");
    moved(&mut s, class, -0.8, 0.0);
    holds(&s, line, class, interface, "the class moved 0.8 in to the left");
}

#[test]
fn a_line_glued_to_the_whole_of_each_class_at_its_point_leaves_upward_after_the_child_moves_sideways() {
    // The ends of a file's connector glued to the whole of a shape (`ToPart` 3) that stand on the Classes' points leave by those points: the same rule.
    let (s, child, parent, line) = pair(INHERITANCE);
    let mut d = doc(&s).clone();
    let page = Arc::make_mut(d.pages.get_mut(0).expect("page 1"));
    let whole: Vec<Connect> =
        page.connects.iter().cloned().map(|c| if c.from_sheet == line { Connect { to_part: Some(3), ..c } } else { c }).collect();
    assert_eq!(whole.iter().filter(|c| c.from_sheet == line && c.to_part == Some(3)).count(), 2, "both ends glued to the whole of a Class");
    page.connects = Connects::from_vec(whole);
    let mut s = Session::with_test_document(d).unwrap();
    moved(&mut s, child, -0.8, 0.0);
    holds(&s, line, child, parent, "glued to the whole of each Class, the child moved 0.8 in to the left");
}

/// A Basic Shapes master whose points face no way, at the middles of its box's sides: two dropped as the bug's Classes, joined by a connector from the child's top point
/// (`IX` `top`) to the parent's bottom point (`IX` `bottom`), then the child moved 0.8 in to the left.
fn basic_moved_sideways_holds(master: &str, top: u32, bottom: u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "basic_diagram", "units": "us"}));
    let parent = dropped(&mut s, master, PARENT);
    let child = dropped(&mut s, master, CHILD);
    let line = id_of(&run(&mut s, "connector.add", json!({"from": {"id": child, "point": top}, "to": {"id": parent, "point": bottom}})));
    holds_at(&s, line, (child, top), (parent, bottom), &format!("{master}, as joined"));
    moved(&mut s, child, -0.8, 0.0);
    holds_at(&s, line, (child, top), (parent, bottom), &format!("{master}, the child moved 0.8 in to the left"));
}

#[test]
fn a_connector_between_two_ellipses_leaves_the_top_one_upward_after_it_moves_sideways() {
    // An ellipse's points, top, middle, left, bottom and right, face no way but the middle one.
    basic_moved_sideways_holds("ellipse", 0, 3);
}

#[test]
fn a_connector_between_two_diamonds_leaves_the_top_corner_upward_after_it_moves_sideways() {
    // A diamond's four points, bottom, right, top and left, are its corners, at the middles of its box's sides, and face no way.
    basic_moved_sideways_holds("diamond", 2, 0);
}

// ---- where a Z between two such points turns ----
//
// The middle leg of the route is not half way between the two points: it is half the page's space between shapes (`AvenueSizeY` for a level leg, `AvenueSizeX` for an upright
// one) out of one of them. It is out of the begin, unless the boxes of the two shapes, seen along the middle leg, are between a quarter inch of overlap and a quarter inch apart,
// when it is out of the end (vectors).

/// A drawing of `template`, US units. A `basic_diagram` has `AvenueSizeX` and `AvenueSizeY` 0.375 in, and `LineToNodeX` and `LineToNodeY` 0.125 in.
fn drawing(template: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": template, "units": "us"}));
    s
}

/// The route of `line` is exactly the points `want`, in order, within `TOLERANCE`.
fn runs(s: &Session, line: u32, want: &[P], what: &str) {
    let got = route_of(s, line);
    let exact = got.len() == want.len() && got.iter().zip(want).all(|(a, b)| same(a.0, b.0) && same(a.1, b.1));
    assert!(exact, "{what}: the route is {got:?}, expected {want:?}");
}

/// A shape of `master`, `size` wide and tall, with its middle at `at`.
fn dropped_sized(s: &mut Session, master: &str, at: P, size: P) -> u32 {
    let id = dropped(s, master, at);
    run(s, "shape.resize", json!({"id": id, "x": at.0 - size.0 / 2.0, "y": at.1 - size.1 / 2.0, "width": size.0, "height": size.1}));
    id
}

/// The size of a shape of the vectors, and the two points a connector is glued to: the lower shape's top one and the upper shape's bottom one.
#[derive(Clone, Copy)]
struct Shape {
    master: &'static str,
    size: P,
    top: u32,
    bottom: u32,
}

const ELLIPSE: Shape = Shape { master: "ellipse", size: (2.25, 1.5), top: 0, bottom: 3 };
const DIAMOND: Shape = Shape { master: "diamond", size: (1.5, 1.0), top: 2, bottom: 0 };
/// A Basic Flowchart Process: its points face a way.
const PROCESS: Shape = Shape { master: "process", size: (1.0, 0.75), top: 3, bottom: 2 };

/// Two shapes on a Basic diagram, the upper one's middle at `upper`, the lower one's at the bug's place, and a connector from the lower one's top point to the upper one's bottom
/// point, on a page whose routing cells are first set by `cells` (`page.set_routing`, null to keep them). → the session, the lower shape and the connector.
fn joined_pair(shape: Shape, upper: P, cells: serde_json::Value) -> (Session, u32, u32) {
    let mut s = drawing("basic_diagram");
    if !cells.is_null() {
        run(&mut s, "page.set_routing", cells);
    }
    let parent = dropped_sized(&mut s, shape.master, upper, shape.size);
    let child = dropped_sized(&mut s, shape.master, CHILD, shape.size);
    let line = id_of(&run(&mut s, "connector.add", json!({"from": {"id": child, "point": shape.top}, "to": {"id": parent, "point": shape.bottom}})));
    (s, child, line)
}

/// A Z up out of `begin`, level at `turn`, up into `end`.
fn z(begin: P, turn: f64, end: P) -> [P; 4] {
    [begin, (begin.0, turn), (end.0, turn), end]
}

#[test]
fn a_connector_between_two_ellipses_turns_half_the_space_between_shapes_above_the_lower_one() {
    let (mut s, child, line) = joined_pair(ELLIPSE, PARENT, serde_json::Value::Null);
    runs(&s, line, &z((3.9, 3.75), 3.9375, (5.85, 5.75)), "as joined (the boxes overlap 0.3 across)");
    moved(&mut s, child, -0.8, 0.0);
    runs(&s, line, &z((3.1, 3.75), 3.9375, (5.85, 5.75)), "the lower ellipse moved 0.8 in to the left (0.5 apart across)");
}

#[test]
fn a_connector_between_two_diamonds_turns_half_the_space_between_shapes_above_the_lower_one() {
    let (mut s, child, line) = joined_pair(DIAMOND, PARENT, serde_json::Value::Null);
    runs(&s, line, &z((3.9, 3.5), 3.6875, (5.85, 6.0)), "as joined (0.45 apart across)");
    moved(&mut s, child, -0.8, 0.0);
    runs(&s, line, &z((3.1, 3.5), 3.6875, (5.85, 6.0)), "the lower diamond moved 0.8 in to the left (1.25 apart across)");
}

#[test]
fn the_turn_is_half_the_page_space_between_shapes_and_not_the_space_to_shapes() {
    // AvenueSizeY 0.75: the turn is 0.375 above the begin.
    let (mut s, child, line) = joined_pair(DIAMOND, PARENT, json!({"between_shapes": {"y": 0.75}}));
    runs(&s, line, &z((3.9, 3.5), 3.875, (5.85, 6.0)), "AvenueSizeY 0.75");
    moved(&mut s, child, -0.8, 0.0);
    runs(&s, line, &z((3.1, 3.5), 3.875, (5.85, 6.0)), "AvenueSizeY 0.75, moved");
    // LineToNodeY plays no part.
    let (mut s, child, line) = joined_pair(DIAMOND, PARENT, json!({"connector_to_shape": {"y": 0.0625}}));
    runs(&s, line, &z((3.9, 3.5), 3.6875, (5.85, 6.0)), "LineToNodeY 0.0625");
    moved(&mut s, child, -0.8, 0.0);
    runs(&s, line, &z((3.1, 3.5), 3.6875, (5.85, 6.0)), "LineToNodeY 0.0625, moved");
    // A space past one inch of paper reads as one inch, so the turn is half an inch above the begin.
    let (s, _, line) = joined_pair(DIAMOND, PARENT, json!({"between_shapes": {"y": 4.0}}));
    runs(&s, line, &z((3.9, 3.5), 4.0, (5.85, 6.0)), "AvenueSizeY past one paper inch");
}

#[test]
fn a_z_too_short_for_the_turn_turns_at_the_middle() {
    // The upper diamond's bottom point is 0.3 above the begin: half of that is less than the 0.1875 the turn asks for.
    let (s, _, line) = joined_pair(DIAMOND, (5.85, 4.3), serde_json::Value::Null);
    runs(&s, line, &z((3.9, 3.5), 3.65, (5.85, 3.8)), "a short Z");
}

#[test]
fn the_turn_is_out_of_the_upper_shape_when_the_boxes_nearly_meet_across() {
    // The lower ellipse moved 0.1 in to the left: the boxes overlap 0.2 across, so the leg is out of the end (the upper ellipse's bottom point, 5.75).
    let (mut s, child, line) = joined_pair(ELLIPSE, PARENT, json!({"connector_to_shape": {"x": 0.25, "y": 0.25}}));
    moved(&mut s, child, -0.1, 0.0);
    runs(&s, line, &z((3.8, 3.75), 5.5625, (5.85, 5.75)), "LineToNode 0.25");
    let (mut s, child, line) = joined_pair(ELLIPSE, PARENT, json!({"between_shapes": {"x": 0.75, "y": 0.75}}));
    moved(&mut s, child, -0.1, 0.0);
    runs(&s, line, &z((3.8, 3.75), 5.375, (5.85, 5.75)), "AvenueSize 0.75");
}

#[test]
fn an_inheritance_line_turns_near_one_class_by_where_the_boxes_stand_across() {
    // The reference application turns these 0.2453 in out of the end it stays near (its turns are at y 3.7609 and 5.7391), 0.0578 farther than half the space between
    // shapes: a known difference, which is not asserted here.
    let (mut s, child, parent, line) = pair_on(spaced_class_drawing(), INHERITANCE);
    let (b, from, to) = (box_of(&s, child), point(&s, child, TOP), point(&s, parent, BOTTOM));
    assert!(same(b[2] - b[0], 2.5) && same(from.1, 3.515625) && same(to.1, 5.984375), "the Classes of the vector: {b:?}, {from:?}, {to:?}");
    runs(&s, line, &z((3.9, 3.515625), 3.703125, (5.85, 5.984375)), "as glued (the boxes overlap 0.55 across): out of the begin");
    moved(&mut s, child, -0.8, 0.0);
    runs(&s, line, &z((3.1, 3.515625), 5.796875, (5.85, 5.984375)), "moved 0.8 in (0.25 apart across): out of the end");
    for (x, turn, what) in [(3.6, 3.703125, "the boxes overlap 0.25: out of the begin"), (3.5, 5.796875, "they overlap 0.15: out of the end")] {
        let (mut s, child, _, line) = pair_on(spaced_class_drawing(), INHERITANCE);
        moved(&mut s, child, x - CHILD.0, 0.0);
        runs(&s, line, &z((x, 3.515625), turn, (5.85, 5.984375)), what);
    }
}

#[test]
fn on_a_new_uml_class_drawing_the_turn_is_half_an_inch() {
    // The template's page holds 1 in between shapes, so the turn is 0.5 in out of the end the leg stays near.
    let (mut s, child, _, line) = pair(INHERITANCE);
    runs(&s, line, &z((3.9, 3.515625), 4.015625, (5.85, 5.984375)), "as glued: above the child's point");
    moved(&mut s, child, -0.8, 0.0);
    runs(&s, line, &z((3.1, 3.515625), 5.484375, (5.85, 5.984375)), "moved 0.8 in: below the parent's point");
}

#[test]
fn an_inheritance_line_glued_the_other_way_turns_near_its_own_begin_or_end() {
    // The line from the parent's bottom point down to the child's top point: the leg runs down at the ends, and "begin" and "end" are the other way round.
    let mut s = spaced_class_drawing();
    let parent = dropped(&mut s, "uml-class.class", PARENT);
    let child = dropped(&mut s, "uml-class.class", CHILD);
    let line = dropped(&mut s, INHERITANCE, (1.0, 1.0));
    run(&mut s, "connector.reconnect", json!({"id": line, "end": "begin", "target": {"id": parent, "point": BOTTOM}}));
    run(&mut s, "connector.reconnect", json!({"id": line, "end": "end", "target": {"id": child, "point": TOP}}));
    runs(&s, line, &z((5.85, 5.984375), 5.796875, (3.9, 3.515625)), "as glued: out of the begin, the parent's point");
    moved(&mut s, child, -0.8, 0.0);
    runs(&s, line, &z((5.85, 5.984375), 3.703125, (3.1, 3.515625)), "moved 0.8 in: out of the end, the child's point");
}

#[test]
fn an_upright_middle_leg_turns_half_the_space_between_shapes_along_x() {
    // Two ellipses side by side, the connector from the left one's right point (IX 4) to the right one's left point (IX 2). The middle leg is upright, so it is `AvenueSizeX`'s
    // turn: 0.375 for 0.75, and `AvenueSizeY` plays no part.
    let side_by_side = |right: P| {
        let mut s = drawing("basic_diagram");
        run(&mut s, "page.set_routing", json!({"between_shapes": {"x": 0.75, "y": 0.25}}));
        let left = dropped_sized(&mut s, "ellipse", (3.0, 3.0), ELLIPSE.size);
        let right = dropped_sized(&mut s, "ellipse", right, ELLIPSE.size);
        let line = id_of(&run(&mut s, "connector.add", json!({"from": {"id": left, "point": 4}, "to": {"id": right, "point": 2}})));
        (s, line)
    };
    // The boxes overlap 0.6 across (along y): out of the begin.
    let (s, line) = side_by_side((7.5, 3.9));
    runs(&s, line, &[(4.125, 3.0), (4.5, 3.0), (4.5, 3.9), (6.375, 3.9)], "out of the begin");
    // They touch across: out of the end.
    let (s, line) = side_by_side((7.5, 4.5));
    runs(&s, line, &[(4.125, 3.0), (6.0, 3.0), (6.0, 4.5), (6.375, 4.5)], "out of the end");
}

#[test]
fn a_connector_whose_points_face_a_way_keeps_the_middle() {
    // A Basic Flowchart Process pair: the reference turns 0.25 in below the upper point, a known difference.
    let (mut s, child, line) = joined_pair(PROCESS, PARENT, serde_json::Value::Null);
    runs(&s, line, &z((3.9, 3.375), 4.75, (5.85, 6.125)), "as joined");
    moved(&mut s, child, -0.8, 0.0);
    runs(&s, line, &z((3.1, 3.375), 4.75, (5.85, 6.125)), "moved");
}

#[test]
fn a_connector_with_one_end_on_a_point_that_faces_a_way_keeps_the_middle() {
    // An ellipse's top point faces no way; a Process's bottom point faces down.
    let mut s = drawing("basic_diagram");
    let parent = dropped_sized(&mut s, PROCESS.master, PARENT, PROCESS.size);
    let child = dropped_sized(&mut s, ELLIPSE.master, CHILD, ELLIPSE.size);
    let line =
        id_of(&run(&mut s, "connector.add", json!({"from": {"id": child, "point": ELLIPSE.top}, "to": {"id": parent, "point": PROCESS.bottom}})));
    runs(&s, line, &z((3.9, 3.75), 4.9375, (5.85, 6.125)), "one end faces a way");
}
