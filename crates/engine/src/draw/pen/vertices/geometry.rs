//! The geometry of a vertex edit, on rows in the shape's own frame: where a segment's control point is, which point of a segment is nearest a place, how a segment splits in
//! two on the same curve, how it bends, and how an arc follows its ends when one moves. Every function is pure and bounded.

use diacraft_geom::{CircularArc, EllipseArc, circular_arc, elliptical_arc, rules};
use kurbo::{Point, Size, Vec2};

use crate::draw::pen::edit::end_of;
use crate::draw::shapeops::CRow;

/// How far a place is from a segment: its distance, and how far along the segment the nearest point is (0 at the start, 1 at the end).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Nearest {
    pub dist: f64,
    pub u: f64,
}

/// A row that draws a segment the edit can split and bend: a line, an arc or an elliptical arc.
pub(super) fn is_segment(row: &CRow) -> bool {
    matches!(row, CRow::Line(_) | CRow::Arc { .. } | CRow::EllipticalArc { .. })
}

/// A row that draws a curve of more points than its end (`NURBSTo`, `PolylineTo`, a spline, a Bezier): its end vertex moves and nothing else of it is edited.
pub(super) fn is_curve(row: &CRow) -> bool {
    matches!(
        row,
        CRow::Cubic { .. } | CRow::Quad { .. } | CRow::Polyline { .. } | CRow::Nurbs { .. } | CRow::SplineStart { .. } | CRow::SplineKnot { .. }
    )
}

/// The row with only its end moved to `to`; `None` for the `Ellipse` row, which has no end.
pub(super) fn with_end(row: &CRow, to: Point) -> Option<CRow> {
    Some(match row {
        CRow::Move(_) => CRow::Move(to),
        CRow::Line(_) => CRow::Line(to),
        CRow::Arc { bow, .. } => CRow::Arc { to, bow: *bow },
        CRow::EllipticalArc { mid, angle, ratio, .. } => CRow::EllipticalArc { to, mid: *mid, angle: *angle, ratio: *ratio },
        CRow::Cubic { c1, c2, .. } => CRow::Cubic { c1: *c1, c2: *c2, to },
        CRow::Quad { c, .. } => CRow::Quad { c: *c, to },
        CRow::Polyline { points, .. } => CRow::Polyline { to, points: points.clone() },
        CRow::Nurbs { knots, last_knot, degree, points, .. } => {
            CRow::Nurbs { to, knots: *knots, last_knot: *last_knot, degree: *degree, points: points.clone() }
        }
        CRow::SplineStart { second_knot, first_knot, last_knot, degree, .. } => {
            CRow::SplineStart { to, second_knot: *second_knot, first_knot: *first_knot, last_knot: *last_knot, degree: *degree }
        }
        CRow::SplineKnot { knot, .. } => CRow::SplineKnot { to, knot: *knot },
        CRow::Ellipse { .. } => return None,
    })
}

/// The segment `row` after its two ends moved, from (`from_old`, `to_old`) to (`from_new`, `to_new`): an arc keeps its shape (a circular arc's bow grows with its chord, an
/// elliptical arc's control point and axis turn and scale with it, as the whole figure would), and any other row only has its end moved.
pub(super) fn refit(row: &CRow, old: (Point, Point), new: (Point, Point)) -> CRow {
    let ((from_old, to_old), (from_new, to_new)) = (old, new);
    let (w0, w1) = (to_old - from_old, to_new - from_new);
    let (c0, c1) = (w0.hypot(), w1.hypot());
    let usable = c0 > 1.0e-12 && c1 > 1.0e-12 && c0.is_finite() && c1.is_finite();
    match row {
        CRow::Arc { bow, .. } if usable => CRow::Arc { to: to_new, bow: bow * c1 / c0 },
        CRow::EllipticalArc { mid, angle, ratio, .. } if usable => {
            let turn = w1.atan2() - w0.atan2();
            let (sin, cos) = turn.sin_cos();
            let scale = c1 / c0;
            let d = *mid - from_old;
            let moved = Point::new(from_new.x + scale * (d.x * cos - d.y * sin), from_new.y + scale * (d.x * sin + d.y * cos));
            CRow::EllipticalArc { to: to_new, mid: moved, angle: angle + turn, ratio: *ratio }
        }
        other => with_end(other, to_new).unwrap_or_else(|| other.clone()),
    }
}

/// The point on an arc at `u` of the way along it.
fn on_circle(arc: &CircularArc, u: f64) -> Point {
    let t = arc.start_angle + arc.sweep * u;
    arc.center + Vec2::new(t.cos(), t.sin()) * arc.radius
}

/// The point on an elliptical arc at `u` of the way along it.
fn on_ellipse(arc: &EllipseArc, u: f64) -> Point {
    let t = arc.start_angle + arc.sweep * u;
    let (sin, cos) = arc.rotation.sin_cos();
    let along = Vec2::new(cos, sin) * arc.radii.x;
    let across = Vec2::new(-sin, cos) * arc.radii.y;
    arc.center + along * t.cos() + across * t.sin()
}

/// The circular arc a row draws between `prev` and its end, or `None` where it draws a line (no chord, a bow too small to leave it).
fn circle_of(prev: Point, to: Point, bow: f64, size: Size) -> Option<CircularArc> {
    circular_arc(prev, to, bow, size).ok()
}

/// The elliptical arc a row draws, or `None` where it draws the chord (the points fix no ellipse, a ratio out of range).
fn ellipse_of(prev: Point, to: Point, mid: Point, angle: f64, ratio: f64) -> Option<EllipseArc> {
    elliptical_arc(prev, mid, to, angle, ratio).ok()
}

/// The middle of a segment, where its round mark stands: the middle of a line, the point of an arc half-way along it, the control point of an elliptical arc. `None` for
/// a row with no segment of this kind.
pub(super) fn control_of(prev: Option<Point>, row: &CRow, size: Size) -> Option<Point> {
    match row {
        CRow::Line(to) => prev.map(|p| p.midpoint(*to)),
        CRow::Arc { to, bow } => {
            let p = prev?;
            Some(circle_of(p, *to, *bow, size).map_or_else(|| p.midpoint(*to), |arc| arc.middle))
        }
        CRow::EllipticalArc { mid, .. } => Some(*mid),
        _ => None,
    }
}

/// The ellipse an elliptical arc lies on: its centre and the ends of its two half-axes, the one along the axis `C` turns it to and the one across it.
pub(super) fn axes_of(prev: Point, row: &CRow) -> Option<(Point, Point, Point)> {
    let CRow::EllipticalArc { to, mid, angle, ratio } = row else { return None };
    let arc = ellipse_of(prev, *to, *mid, *angle, *ratio)?;
    let (sin, cos) = arc.rotation.sin_cos();
    let along = arc.center + Vec2::new(cos, sin) * arc.radii.x;
    let across = arc.center + Vec2::new(-sin, cos) * arc.radii.y;
    (along.is_finite() && across.is_finite()).then_some((arc.center, along, across))
}

fn line_nearest(a: Point, b: Point, p: Point) -> Nearest {
    let d = b - a;
    let l2 = d.hypot2();
    let u = if l2 > 0.0 { ((p - a).dot(d) / l2).clamp(0.0, 1.0) } else { 0.0 };
    Nearest { dist: (a + d * u).distance(p), u }
}

/// The nearest point of a curve given by its point at `u`, found by sampling and then narrowing: 256 samples and 40 steps, whatever the curve.
fn sampled_nearest(at: impl Fn(f64) -> Point, p: Point) -> Nearest {
    const STEPS: u32 = 256;
    let step = 1.0 / f64::from(STEPS);
    let mut best = (f64::INFINITY, 0.0_f64);
    for i in 0..=STEPS {
        let u = f64::from(i) * step;
        let d = at(u).distance(p);
        if d < best.0 {
            best = (d, u);
        }
    }
    let (mut lo, mut hi) = ((best.1 - step).max(0.0), (best.1 + step).min(1.0));
    for _ in 0..40 {
        let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if at(m1).distance(p) < at(m2).distance(p) {
            hi = m2;
        } else {
            lo = m1;
        }
    }
    let u = (lo + hi) / 2.0;
    let point = at(u);
    // The ends are samples too: a narrowing that went wrong never beats them.
    let end = if at(0.0).distance(p) <= at(1.0).distance(p) { 0.0 } else { 1.0 };
    if point.distance(p) <= at(end).distance(p) { Nearest { dist: point.distance(p), u } } else { Nearest { dist: at(end).distance(p), u: end } }
}

/// The point of the segment `row` (drawn from `prev`) nearest `p`; `None` for a row that is no line or arc.
pub(super) fn nearest_on(prev: Point, row: &CRow, p: Point, size: Size) -> Option<Nearest> {
    match row {
        CRow::Line(to) => Some(line_nearest(prev, *to, p)),
        CRow::Arc { to, bow } => Some(match circle_of(prev, *to, *bow, size) {
            Some(arc) => sampled_nearest(|u| on_circle(&arc, u), p),
            None => line_nearest(prev, *to, p),
        }),
        CRow::EllipticalArc { to, mid, angle, ratio } => Some(match ellipse_of(prev, *to, *mid, *angle, *ratio) {
            Some(arc) => sampled_nearest(|u| on_ellipse(&arc, u), p),
            None => line_nearest(prev, *to, p),
        }),
        _ => None,
    }
}

/// The two rows a segment becomes when a vertex is put on it `u` of the way along (0 < u < 1): the same kind of row twice, on the same curve, and the new vertex.
pub(super) fn split(prev: Point, row: &CRow, u: f64, size: Size) -> Option<(CRow, CRow, Point)> {
    if !(u.is_finite() && u > 0.0 && u < 1.0) {
        return None;
    }
    match row {
        CRow::Line(to) => {
            let at = prev + (*to - prev) * u;
            Some((CRow::Line(at), CRow::Line(*to), at))
        }
        CRow::Arc { to, bow } => match circle_of(prev, *to, *bow, size) {
            Some(arc) => {
                let at = on_circle(&arc, u);
                let (first, second) = (arc.sweep * u, arc.sweep * (1.0 - u));
                // `sweep = 4 atan(2 bow / chord)`: each part's bow is read back from its own sweep and chord, and the sign rule turns it into the cell's.
                let half = |chord: f64, sweep: f64| rules::effective_bow(chord / 2.0 * (sweep / 4.0).tan());
                let (a, b) = (half(prev.distance(at), first), half(at.distance(*to), second));
                (a.is_finite() && b.is_finite()).then_some((CRow::Arc { to: at, bow: a }, CRow::Arc { to: *to, bow: b }, at))
            }
            None => {
                let at = prev + (*to - prev) * u;
                Some((CRow::Line(at), CRow::Line(*to), at))
            }
        },
        CRow::EllipticalArc { to, mid, angle, ratio } => match ellipse_of(prev, *to, *mid, *angle, *ratio) {
            Some(arc) => {
                let at = on_ellipse(&arc, u);
                let (m1, m2) = (on_ellipse(&arc, u / 2.0), on_ellipse(&arc, (1.0 + u) / 2.0));
                (at.is_finite() && m1.is_finite() && m2.is_finite()).then_some((
                    CRow::EllipticalArc { to: at, mid: m1, angle: *angle, ratio: *ratio },
                    CRow::EllipticalArc { to: *to, mid: m2, angle: *angle, ratio: *ratio },
                    at,
                ))
            }
            None => {
                let at = prev + (*to - prev) * u;
                Some((CRow::Line(at), CRow::Line(*to), at))
            }
        },
        _ => None,
    }
}

/// How the segment `row` (drawn from `prev`) passes through the place `p`: a place within `reach` of the chord makes it a line; a line becomes an elliptical arc
/// through `p` (`D` 1, `C` the chord's angle); an elliptical arc keeps `C` and `D` and takes `p` for its control point; a circular arc takes the bow of `p`'s distance from the chord
/// (the point always comes back to the chord's bisector). `Err` says in words why the segment cannot bend.
pub(super) fn bend(prev: Point, row: &CRow, p: Point, reach: f64) -> Result<CRow, &'static str> {
    let to = end_of(row).ok_or("the row has no end")?;
    let chord = to - prev;
    let length = chord.hypot();
    if !(length > 1.0e-12 && length.is_finite()) {
        return Err("the segment has no length to bend");
    }
    // The unit normal to the right of travel, as an `ArcTo`'s bow is read, and how far `p` is from the chord's line.
    let normal = Vec2::new(chord.y / length, -chord.x / length);
    let offset = (p - prev.midpoint(to)).dot(normal);
    if offset.abs() <= reach {
        return Ok(CRow::Line(to));
    }
    Ok(match row {
        CRow::Line(_) => CRow::EllipticalArc { to, mid: p, angle: chord.atan2(), ratio: 1.0 },
        CRow::EllipticalArc { angle, ratio, .. } => CRow::EllipticalArc { to, mid: p, angle: *angle, ratio: *ratio },
        CRow::Arc { .. } => CRow::Arc { to, bow: rules::effective_bow(offset) },
        _ => return Err("only a line or an arc segment bends"),
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn size() -> Size {
        Size::new(4.0, 2.0)
    }

    #[test]
    fn a_line_splits_in_the_middle_and_its_nearest_point_is_the_foot() {
        let (a, b) = (Point::new(0.0, 0.0), Point::new(4.0, 0.0));
        let near = nearest_on(a, &CRow::Line(b), Point::new(1.0, 0.5), size()).unwrap();
        assert!((near.u - 0.25).abs() < 1e-12 && (near.dist - 0.5).abs() < 1e-12);
        let (first, second, at) = split(a, &CRow::Line(b), 0.25, size()).unwrap();
        assert_eq!((first, second), (CRow::Line(Point::new(1.0, 0.0)), CRow::Line(b)));
        assert_eq!(at, Point::new(1.0, 0.0));
        assert!(split(a, &CRow::Line(b), 0.0, size()).is_none() && split(a, &CRow::Line(b), 1.0, size()).is_none());
    }

    #[test]
    fn an_arc_split_in_two_keeps_its_curve_and_its_sweep() {
        let (a, b) = (Point::new(0.0, 0.0), Point::new(2.0, 0.0));
        let arc = CRow::Arc { to: b, bow: 0.5 };
        let whole = circular_arc(a, b, 0.5, size()).unwrap();
        let (first, second, at) = split(a, &arc, 0.5, size()).unwrap();
        let (CRow::Arc { bow: x, .. }, CRow::Arc { bow: y, .. }) = (first, second) else { panic!("two arcs") };
        let parts = [circular_arc(a, at, x, size()).unwrap(), circular_arc(at, b, y, size()).unwrap()];
        assert!((parts[0].sweep + parts[1].sweep - whole.sweep).abs() < 1e-9);
        assert!((parts[0].radius - whole.radius).abs() < 1e-9 && (parts[0].center - whole.center).hypot() < 1e-9);
    }

    #[test]
    fn a_bend_through_a_point_near_the_chord_is_a_line_and_one_far_from_it_an_arc_through_the_point() {
        let (a, b) = (Point::new(0.0, 0.0), Point::new(2.0, 0.0));
        assert_eq!(bend(a, &CRow::Line(b), Point::new(1.0, 0.02), 0.05), Ok(CRow::Line(b)));
        let CRow::EllipticalArc { mid, ratio, angle, .. } = bend(a, &CRow::Line(b), Point::new(1.0, 0.5), 0.05).unwrap() else { panic!("an arc") };
        assert_eq!((mid, ratio, angle), (Point::new(1.0, 0.5), 1.0, 0.0));
        assert!(bend(a, &CRow::Line(a), Point::new(1.0, 0.5), 0.05).is_err());
    }

    #[test]
    fn an_elliptical_arc_follows_its_ends_as_the_whole_figure_would() {
        let row = CRow::EllipticalArc { to: Point::new(2.0, 0.0), mid: Point::new(1.0, 0.5), angle: 0.0, ratio: 2.0 };
        // The chord turns a quarter and doubles: the control point goes with it.
        let CRow::EllipticalArc { mid, angle, to, .. } =
            refit(&row, (Point::new(0.0, 0.0), Point::new(2.0, 0.0)), (Point::new(0.0, 0.0), Point::new(0.0, 4.0)))
        else {
            panic!("an arc")
        };
        assert!((mid - Point::new(-1.0, 2.0)).hypot() < 1e-9 && (angle - std::f64::consts::FRAC_PI_2).abs() < 1e-12 && to == Point::new(0.0, 4.0));
    }
}
