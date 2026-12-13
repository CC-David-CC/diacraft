//! **Our own geometry of the 10 Graph and Math Shapes**, written from the words about each look in (M18) and from the connection
//! points, handles and menu rows it records (`facts.rs`). The fixed signs are unions of bars whose corners are worked out here. Nothing is traced from another application's drawing.

use std::f64::consts::{PI, SQRT_2};

use diacraft_doc::Cell;

use super::super::figure::{E, Path, Pen, UserValue, Z, f, h, w};
use crate::stencil::maths::SameMaths;

/// The fill of the Venn Diagram Shape: our own violet, which a theme replaces with its accent.
pub(in crate::stencil) const MARK: &str = "THEMEVAL(\"AccentColor\",RGB(122,110,190))";

/// Draws the Graph and Math master `id` (the ids of `facts.rs`).
pub(in crate::stencil) fn draw(id: &str, p: &mut Pen) {
    p.line_points(0.75);
    p.text_points(10.0);
    match id {
        "graph-math.venn-diagram-shape" => venn_shape(p),
        "graph-math.pie-slice" => pie(p),
        "graph-math.pie-arc" => pie(p),
        "graph-math.multi-line" => multi_line(p),
        "graph-math.plus" => plus(p),
        "graph-math.minus" => p.path(bar(0.1, 0.4, 0.9, 0.6)),
        "graph-math.multiplication-sign" => multiplication(p),
        "graph-math.division-sign" => division(p),
        "graph-math.equals-sign" => equals(p),
        "graph-math.not-equals" => not_equals(p),
        _ => {}
    }
}

fn n9(v: f64) -> String {
    super::super::super::number_text(v)
}

fn round6(v: f64) -> f64 {
    (v * 1.0e6).round() / 1.0e6
}

/// A rectangle from (`x0`, `y0`) to (`x1`, `y1`), shares of the box.
fn bar(x0: f64, y0: f64, x1: f64, y1: f64) -> Path {
    Path::shares(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
}

/// A circle whose fill is see-through, so that overlaps read as mixed areas.
fn venn_shape(p: &mut Pen) {
    p.path(Path::full_ellipse().unlined());
    p.set("FillForegnd", Cell::with_formula(MARK, None));
    p.number("FillForegndTrans", 0.5);
}

/// A slice of a disc from its centre, or a ring segment while the inner radius is above 0: the second handle starts it and the third ends it.
fn pie(p: &mut Pen) {
    // The inner radius is the distance of the first handle from the centre.
    p.user("Inner", UserValue::Length(f(format!("MIN(SQRT(({}-Width*0.5)^2+({}-Height*0.5)^2),Width*0.49)", p.hx(0), p.hy(0)))));
    // The angles are those of the ellipse of the box, whose arc is drawn through `(cos, sin)` of its half axes: each offset is taken over its side, so that the arc ends on the ray to
    // its handle on a pie that is not square too.
    let angle = |at: usize| format!("ATAN2(({}-Height*0.5)/MAX(Height,0.0001),({}-Width*0.5)/MAX(Width,0.0001))", p.hy(at), p.hx(at));
    let (start_angle, end_angle) = (angle(1), angle(2));
    p.user("Start", UserValue::Number(f(start_angle)));
    p.user("End", UserValue::Number(f(end_angle)));
    // How far round the slice reaches, anticlockwise: from a degree to just short of the whole circle.
    p.user("Sweep", UserValue::Number(f(format!("MIN(MAX(MOD(User.End-User.Start,{}),0.0174533),6.2657)", n9(2.0 * PI)))));
    let ratio = f("Width/Height");
    let outer = |a: &str| (f(format!("Width*0.5+Width*0.5*COS({a})")), f(format!("Height*0.5+Height*0.5*SIN({a})")));
    // The inner arc is the circle of the inner radius, drawn in the same proportion.
    let inner = |a: &str| (f(format!("Width*0.5+User.Inner*COS({a})")), f(format!("Height*0.5+User.Inner*Height/Width*SIN({a})")));
    let (start, end, mid) = ("User.Start", "User.Start+User.Sweep", "User.Start+User.Sweep*0.5");
    let none = "User.Inner<=Width*0.001";
    let (s, e, m) = (outer(start), outer(end), outer(mid));
    let wedge = Path::from(w(0.5), h(0.5)).line(s.0.clone(), s.1.clone()).arc(e.clone(), m.clone(), ratio.clone()).line(w(0.5), h(0.5));
    p.path(wedge.hidden_when(format!("NOT({none})")));
    let (is, ie, im) = (inner(start), inner(end), inner(mid));
    let ring = Path::from(s.0.clone(), s.1.clone())
        .arc(e, m, ratio.clone())
        .line(ie.0.clone(), ie.1.clone())
        .arc((is.0.clone(), is.1.clone()), im, ratio)
        .line(s.0, s.1);
    p.path(ring.hidden_when(none));
    // The text follows the slice (the tester saw it move with the ends, M8): a block of the box's size, its pin on the middle of the angle, at a distance that grows with the inner radius
    // (M6: half way between it and the rim for the slice, past the rim for the arc).
    let radius = if p.facts.id == "graph-math.pie-arc" { "(User.Inner+Width*0.5867)" } else { "(User.Inner+Width*0.5)*0.5" };
    p.length("TxtPinX", format!("Width*0.5+{radius}*COS({mid})"));
    p.length("TxtPinY", format!("Height*0.5+{radius}*Height/Width*SIN({mid})"));
    p.length("TxtWidth", "Width");
    p.length("TxtHeight", "Height");
    p.length("TxtLocPinX", "TxtWidth*0.5");
    p.length("TxtLocPinY", "TxtHeight*0.5");
}

/// The most vertices between the ends of a Multi-Line: the master has eight handles for them.
const INNER_VERTICES: usize = 8;

/// A line of straight segments through its handles: a vertex is a handle while the count of vertices reaches it, and the end after that.
fn multi_line(p: &mut Pen) {
    p.user("VertexCount", UserValue::Number(E::N(4.0)));
    // 1 a line, 2 a band of the start width, 3 a band with an arrowhead.
    p.user("DrawType", UserValue::Number(E::N(1.0)));
    let mut path = Path::from(Z, Z);
    for i in 0..INNER_VERTICES {
        let reached = format!("User.VertexCount>={}", i + 3);
        let x = f(format!("IF({reached},{},Width)", p.hx(i)));
        let y = f(format!("IF({reached},{},0)", p.hy(i)));
        path = path.line(x.clone(), y.clone());
        // The connection points are the begin, the vertices and the end.
        p.point_at(i + 1, x, y);
    }
    p.path(path.line(w(1.0), Z).open());
    p.point_at(0, Z, Z);
    p.point_at(9, Z, Z);
    let mm4 = n9(4.0 / 25.4);
    p.set("LineWeight", Cell::with_formula(&format!("IF(User.DrawType>1,{mm4},{})", n9(0.75 / 72.0)), None).with_unit("IN"));
    p.set("EndArrow", Cell::with_formula("IF(User.DrawType=3,13,0)", None));
    p.tick("Change to 2D Line", "User.DrawType=2");
    p.tick("Change to 2D Arrow", "User.DrawType=3");
    p.tick("Change to 1D Line", "User.DrawType=1");
}

/// Two equal bars crossing at the middle.
fn plus(p: &mut Pen) {
    let (a, b) = (0.4, 0.6);
    p.path(Path::shares(&[(a, 0.1), (b, 0.1), (b, a), (0.9, a), (0.9, b), (b, b), (b, 0.9), (a, 0.9), (a, b), (0.1, b), (0.1, a), (a, a)]));
}

/// The corners of a plus whose arms reach `reach` from the middle and are `half` wide each side, turned by `turn`.
fn turned_plus(reach: f64, half: f64, turn: f64) -> Vec<(f64, f64)> {
    let upright = [
        (-half, -reach),
        (half, -reach),
        (half, -half),
        (reach, -half),
        (reach, half),
        (half, half),
        (half, reach),
        (-half, reach),
        (-half, half),
        (-reach, half),
        (-reach, -half),
        (-half, -half),
    ];
    let (c, s) = (turn.same_cos(), turn.same_sin());
    upright.iter().map(|(x, y)| (round6(0.5 + x * c - y * s), round6(0.5 + x * s + y * c))).collect()
}

/// Two equal bars crossing on the diagonals, their ends at the places the spec records.
fn multiplication(p: &mut Pen) {
    // The middle of an end stands 0.3293 of the box from the middle across and up.
    let reach = (0.5 - 0.1707) * SQRT_2;
    p.path(Path::shares(&turned_plus(reach, 0.1, PI / 4.0)));
}

/// A bar with a dot above and below.
fn division(p: &mut Pen) {
    p.path(bar(0.1, 0.4, 0.9, 0.6));
    p.path(Path::ellipse((w(0.5), h(0.75)), w(0.1), h(0.1)));
    p.path(Path::ellipse((w(0.5), h(0.25)), w(0.1), h(0.1)));
}

fn equals(p: &mut Pen) {
    p.path(bar(0.1, 0.25, 0.9, 0.45));
    p.path(bar(0.1, 0.55, 0.9, 0.75));
}

/// Two bars crossed by a slanted stroke, drawn as the outline of their union: the stroke's ends are at the places the spec records.
fn not_equals(p: &mut Pen) {
    // The stroke runs from (0.1776, 0.059) to (0.8224, 0.941), which is `half` long each way from the middle, and is 0.1 wide each side.
    let (end, half) = ((0.8224_f64 - 0.5, 0.941_f64 - 0.5), 0.1);
    let length = end.0.same_hypot(end.1);
    let (ux, uy) = (end.0 / length, end.1 / length);
    // The two long edges of the stroke: the right one is below and to the right of its middle line, the left above and to the left.
    let right = (0.5 + uy * half, 0.5 - ux * half);
    let left = (0.5 - uy * half, 0.5 + ux * half);
    // The x of an edge at the height y.
    let x_at = |edge: (f64, f64), y: f64| edge.0 + ux / uy * (y - edge.1);
    let corner = |edge: (f64, f64), along: f64| (edge.0 + ux * along, edge.1 + uy * along);
    let outline: Vec<(f64, f64)> = vec![
        corner(right, -length),
        (x_at(right, 0.25), 0.25),
        (0.9, 0.25),
        (0.9, 0.45),
        (x_at(right, 0.45), 0.45),
        (x_at(right, 0.55), 0.55),
        (0.9, 0.55),
        (0.9, 0.75),
        (x_at(right, 0.75), 0.75),
        corner(right, length),
        corner(left, length),
        (x_at(left, 0.75), 0.75),
        (0.1, 0.75),
        (0.1, 0.55),
        (x_at(left, 0.55), 0.55),
        (x_at(left, 0.45), 0.45),
        (0.1, 0.45),
        (0.1, 0.25),
        (x_at(left, 0.25), 0.25),
        corner(left, -length),
    ];
    let rounded: Vec<(f64, f64)> = outline.iter().map(|(x, y)| (round6(*x), round6(*y))).collect();
    p.path(Path::shares(&rounded));
}
