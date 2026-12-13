//! The right-angle route of a connector: **the one place the routing rule is named**.
//!
//! (DiaCraft's own right-angle rule; a right-angle style exists and leaves its
//! legs to the application, and says a direction is a lean and not a rule). Given the two ends and the way a connector leaves
//! each (a connection point's direction, snapped to the nearest axis; none for a free end):
//!
//! 1. A free end is given a direction from the geometry. If the other end's direction points toward it, it faces back along the same
//!    axis; otherwise it leaves sideways, on the side of the other end. Two free ends run along the longer of the two distances.
//! 2. Two ends that face each other with the end ahead take a **Z**: out, across at the middle between them, and in. Aligned, that is
//!    one straight leg. **Where both ends are glued to points that face no way and stand on their shapes' boxes**,
//!    the leg across is not at the middle: it is [`Turn::distance`] (half the page's space between
//!    shapes) out of one end, the one [`zleg_end`] picks from where the two boxes stand, unless half the way between the ends is less
//!    than that.
//! 3. Two ends at right angles whose corner is ahead of both take an **L**: out along one axis to the other's line.
//! 4. Two ends that leave the same way take a **C**: out past both by the standoff and back in.
//! 5. Anything else (an end behind the other, a corner behind) goes out of both ends by the standoff first and bridges between them: a
//!    detour of up to six points.
//!
//! 6. **A route is never degenerate**. Rules 1 to 5 can give a route that doubles back on itself or runs over its own legs when
//!    the ends line up (two ends at one height that face each other from behind, two that leave the same way at one height, a corner
//!    that lands on a standoff point): a leg that goes out and the next that comes straight back along it, drawn as one line with a
//!    second arrowhead on it. Such a route is replaced by the best of a few bridges between the two standoff points: a middle leg across
//!    at the middle, at an end's own line, or one standoff beyond both. The best has no flaw, then fewest bends, then the shortest. Ends
//!    that meet are one point twice, a connector of no length: the only route with a repeated vertex, since no leg is left to point an
//!    arrowhead along.
//!
//! Legs are horizontal or vertical, never slanted. Points that repeat or lie on the line between their neighbours are dropped. Full routing
//! (avoiding shapes, spreading parallel legs, the other route styles) replaces this function and nothing else.

use super::route_clear::Quad;

/// A point, in page coordinates (drawing units).
pub type P = (f64, f64);

/// How far a connector goes straight out of an end before it turns, where it has to turn at once otherwise (drawing units).
pub const STANDOFF: f64 = 0.25;

/// Coordinates closer than this are the same.
const EPS: f64 = 1.0e-9;

/// The most points a route has.
pub const MAX_POINTS: usize = 8;

/// The way a connector leaves an end, along an axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Right,
    Up,
    Left,
    Down,
}

impl Dir {
    /// The axis direction nearest to the vector `(dx, dy)`: along x when the two are equally long. `None` for a vector of no length or one
    /// that is not a number.
    pub fn from_vector(dx: f64, dy: f64) -> Option<Dir> {
        if !(dx.is_finite() && dy.is_finite()) || (dx.abs() < EPS && dy.abs() < EPS) {
            return None;
        }
        Some(if dx.abs() >= dy.abs() {
            if dx > 0.0 { Dir::Right } else { Dir::Left }
        } else if dy > 0.0 {
            Dir::Up
        } else {
            Dir::Down
        })
    }

    pub(super) fn horizontal(self) -> bool {
        matches!(self, Dir::Right | Dir::Left)
    }

    pub(super) fn opposite(self) -> Dir {
        match self {
            Dir::Right => Dir::Left,
            Dir::Left => Dir::Right,
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
        }
    }

    pub(super) fn vector(self) -> P {
        match self {
            Dir::Right => (1.0, 0.0),
            Dir::Left => (-1.0, 0.0),
            Dir::Up => (0.0, 1.0),
            Dir::Down => (0.0, -1.0),
        }
    }
}

/// An axis of the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
}

/// The end of a connector that the middle leg of a Z stays near.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZlegEnd {
    Begin,
    End,
}

/// Where the middle leg of a Z crosses, in place of half way: `distance` out of the end `near`, along that end's way
/// out, in drawing units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    pub distance: f64,
    pub near: ZlegEnd,
}

/// The gap between the two boxes across the middle leg, in drawing inches, above [`ZLEG_BAND_LOW`] and at most [`ZLEG_BAND_HIGH`], in
/// which the leg stays near the end and not the begin (the table). The two bounds are a fit of the
/// readings, which give the lower one only to within [-0.25, -0.20] and the upper only to within [0.25, 0.45].
pub const ZLEG_BAND_LOW: f64 = -0.25;
pub const ZLEG_BAND_HIGH: f64 = 0.25;

/// A gap this near a bound of the band is on it: a pin and a width read from cells do not subtract to a bound exactly.
const ZLEG_TOLERANCE: f64 = 1.0e-6;

/// The end a Z between two connection points turns near, from the boxes of the two shapes it is glued to, seen along
/// `across`, the axis the middle leg runs along (x for a level leg): the gap between the boxes' facing sides, positive where they stand
/// apart and negative where they overlap, picks the end when it is above [`ZLEG_BAND_LOW`] and at most [`ZLEG_BAND_HIGH`], and the begin
/// otherwise. A box with a corner that is no number picks the begin.
pub fn zleg_end(begin_box: &Quad, end_box: &Quad, across: Axis) -> ZlegEnd {
    let span = |quad: &Quad| {
        quad.iter().try_fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), p| {
            let v = match across {
                Axis::X => p.0,
                Axis::Y => p.1,
            };
            v.is_finite().then(|| (low.min(v), high.max(v)))
        })
    };
    let (Some(a), Some(b)) = (span(begin_box), span(end_box)) else { return ZlegEnd::Begin };
    let gap = a.0.max(b.0) - a.1.min(b.1);
    if gap > ZLEG_BAND_LOW + ZLEG_TOLERANCE && gap <= ZLEG_BAND_HIGH + ZLEG_TOLERANCE { ZlegEnd::End } else { ZlegEnd::Begin }
}

pub(super) fn dot(a: P, b: P) -> f64 {
    a.0 * b.0 + a.1 * b.1
}

pub(super) fn sub(a: P, b: P) -> P {
    (a.0 - b.0, a.1 - b.1)
}

pub(super) fn step(p: P, d: Dir, by: f64) -> P {
    let v = d.vector();
    (p.0 + v.0 * by, p.1 + v.1 * by)
}

/// The route from `b` (leaving along `bdir`) to `e` (leaving along `edir`, so arriving the other way): the points in order, first `b`
/// and last `e`, at most [`MAX_POINTS`]. A `turn` moves the middle leg of a Z out from the middle and plays no part in
/// any other shape of route. Non-finite input gives the two ends joined.
pub fn route(b: P, bdir: Option<Dir>, e: P, edir: Option<Dir>, turn: Option<Turn>) -> Vec<P> {
    if !(b.0.is_finite() && b.1.is_finite() && e.0.is_finite() && e.1.is_finite()) {
        return vec![b, e];
    }
    // Rule 6: ends that meet are a connector of no length.
    if near(b, e) {
        return vec![b, e];
    }
    let (u, v) = directions(b, bdir, e, edir);
    let mut points = tidy(legs(b, u, e, v, turn));
    if flaws(&points) > 0 {
        let bridged = detour(b, u, e, v);
        if flaws(&bridged) < flaws(&points) {
            points = bridged;
        }
    }
    // Points that were dropped as repeats may differ from the ends by rounding: the route starts and ends exactly on them.
    if let Some(first) = points.first_mut() {
        *first = b;
    }
    if let Some(last) = points.last_mut() {
        *last = e;
    }
    points
}

/// Both directions, the free ones filled in (rule 1).
pub(super) fn directions(b: P, bdir: Option<Dir>, e: P, edir: Option<Dir>) -> (Dir, Dir) {
    let d = sub(e, b);
    match (bdir, edir) {
        (Some(u), Some(v)) => (u, v),
        (Some(u), None) => (u, if dot(d, u.vector()) > EPS { u.opposite() } else { sideways(u, sub(b, e)) }),
        (None, Some(v)) => (if dot(sub(b, e), v.vector()) > EPS { v.opposite() } else { sideways(v, d) }, v),
        (None, None) => {
            let along = Dir::from_vector(d.0, d.1).unwrap_or(Dir::Right);
            (along, along.opposite())
        }
    }
}

/// The direction across `along`'s axis that points the way `toward` does (up or right when it points neither).
fn sideways(along: Dir, toward: P) -> Dir {
    if along.horizontal() {
        if toward.1 >= 0.0 { Dir::Up } else { Dir::Down }
    } else if toward.0 >= 0.0 {
        Dir::Right
    } else {
        Dir::Left
    }
}

/// The corners between the ends, by the rules 2 to 5.
fn legs(b: P, u: Dir, e: P, v: Dir, turn: Option<Turn>) -> Vec<P> {
    if u == v {
        return c_shape(b, u, e);
    }
    if u == v.opposite() {
        return if dot(sub(e, b), u.vector()) >= -EPS { z_shape(b, u, e, turn) } else { behind_facing(b, u, e, v) };
    }
    // At right angles: the corner is on the line of `b` along `u` and the line of `e` along `v`.
    let corner = if u.horizontal() { (e.0, b.1) } else { (b.0, e.1) };
    if dot(sub(corner, b), u.vector()) >= -EPS && dot(sub(corner, e), v.vector()) >= -EPS { vec![b, corner, e] } else { behind_corner(b, u, e, v) }
}

/// Out, across at the middle, in (rule 2), or across where `turn` says.
fn z_shape(b: P, u: Dir, e: P, turn: Option<Turn>) -> Vec<P> {
    if u.horizontal() {
        let mx = crossing(b.0, e.0, turn);
        vec![b, (mx, b.1), (mx, e.1), e]
    } else {
        let my = crossing(b.1, e.1, turn);
        vec![b, (b.0, my), (e.0, my), e]
    }
}

/// Where the leg across a Z lies on the axis its ends leave along, which runs from `from` (the begin's) to `to` (the end's): half way,
/// or `turn.distance` from the end `turn` names, toward the other. Half way too where half the distance between them is less than the
/// turn distance, or the turn distance is not above 0. Two finite ends further out than half the largest number may add up (or, of two
/// signs, differ) by more than the largest number: where that makes the place an infinity, it is half way, each end halved first.
fn crossing(from: f64, to: f64, turn: Option<Turn>) -> f64 {
    let gap = to - from;
    let at = match turn {
        Some(Turn { distance, near }) if distance > 0.0 && gap.abs() / 2.0 >= distance => match near {
            ZlegEnd::Begin => from + distance.copysign(gap),
            ZlegEnd::End => to - distance.copysign(gap),
        },
        _ => (from + to) / 2.0,
    };
    // Both such ends are at least 2^970 in size, so halving each is exact and the sum of the halves lies between them.
    if at.is_finite() || !from.is_finite() || !to.is_finite() { at } else { from / 2.0 + to / 2.0 }
}

/// Out past both ends and back in (rule 4).
fn c_shape(b: P, u: Dir, e: P) -> Vec<P> {
    let v = u.vector();
    let reach = dot(b, v).max(dot(e, v)) + STANDOFF;
    if u.horizontal() {
        let x = reach * v.0;
        vec![b, (x, b.1), (x, e.1), e]
    } else {
        let y = reach * v.1;
        vec![b, (b.0, y), (e.0, y), e]
    }
}

/// Ends that face each other with `e` behind `b`: out of both by the standoff, and across at the middle of the other axis (rule 5).
fn behind_facing(b: P, u: Dir, e: P, v: Dir) -> Vec<P> {
    let (bs, es) = (step(b, u, STANDOFF), step(e, v, STANDOFF));
    if u.horizontal() {
        let my = (b.1 + e.1) / 2.0;
        vec![b, bs, (bs.0, my), (es.0, my), es, e]
    } else {
        let mx = (b.0 + e.0) / 2.0;
        vec![b, bs, (mx, bs.1), (mx, es.1), es, e]
    }
}

/// Ends at right angles whose corner is behind one of them: out of both by the standoff and across (rule 5).
fn behind_corner(b: P, u: Dir, e: P, v: Dir) -> Vec<P> {
    let (bs, es) = (step(b, u, STANDOFF), step(e, v, STANDOFF));
    if u.horizontal() { vec![b, bs, (bs.0, es.1), es, e] } else { vec![b, bs, (es.0, bs.1), es, e] }
}

/// How far a middle leg of a bridge goes past both standoff points when it has to go around (rule 6).
pub(super) const JOG: f64 = STANDOFF;

/// What a bend costs in a bridge, in the units of length: fewer bends win among bridges of about one length.
pub(super) const BEND_COST: f64 = 0.5;

pub(super) fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < EPS && (a.1 - b.1).abs() < EPS
}

/// How many things are wrong with a route: a zero-length leg, a leg that doubles back on the one before it, and a leg that runs over another
/// on the same line. A route with none is clean.
pub(super) fn flaws(points: &[P]) -> usize {
    let mut count = points.windows(2).filter(|w| near(w[0], w[1])).count();
    count += points
        .windows(3)
        .filter(|w| {
            let (a, b) = (sub(w[1], w[0]), sub(w[2], w[1]));
            (a.0 * b.1 - a.1 * b.0).abs() < EPS && dot(a, b) < 0.0
        })
        .count();
    let legs: Vec<(P, P)> = points.windows(2).map(|w| (w[0], w[1])).collect();
    for (i, a) in legs.iter().enumerate() {
        for b in legs.iter().skip(i + 2) {
            if runs_over(*a, *b) {
                count += 1;
            }
        }
    }
    count
}

/// Whether two legs lie on one horizontal or one vertical line and share a stretch of it.
fn runs_over(a: (P, P), b: (P, P)) -> bool {
    let shared = |lo1: f64, hi1: f64, lo2: f64, hi2: f64| lo1.max(lo2) < hi1.min(hi2) - EPS;
    let flat = |l: (P, P)| (l.0.1 - l.1.1).abs() < EPS;
    let upright = |l: (P, P)| (l.0.0 - l.1.0).abs() < EPS;
    if flat(a) && flat(b) && (a.0.1 - b.0.1).abs() < EPS {
        return shared(a.0.0.min(a.1.0), a.0.0.max(a.1.0), b.0.0.min(b.1.0), b.0.0.max(b.1.0));
    }
    if upright(a) && upright(b) && (a.0.0 - b.0.0).abs() < EPS {
        return shared(a.0.1.min(a.1.1), a.0.1.max(a.1.1), b.0.1.min(b.1.1), b.0.1.max(b.1.1));
    }
    false
}

pub(super) fn length_of(points: &[P]) -> f64 {
    points.windows(2).map(|w| (w[0].0 - w[1].0).abs() + (w[0].1 - w[1].1).abs()).sum()
}

/// Rule 6: out of both ends by a standoff, and a bridge between the two standoff points that is a middle leg across, along a vertical line (an
/// `x`) or a horizontal one (a `y`) chosen from the middle, each standoff point's own and one [`JOG`] past both. A standoff is
/// [`STANDOFF`], or shorter where two ends are so close that the full one would run over the other's (half the gap between them in `x` or
/// in `y`), or none. The best has the fewest flaws (a route that does not leave along an end's direction counts one, any other flaw two),
/// then the least of length and [`BEND_COST`] for each bend.
fn detour(b: P, u: Dir, e: P, v: Dir) -> Vec<P> {
    let across = |a: f64, c: f64| [(a + c) / 2.0, a, c, a.max(c) + JOG, a.min(c) - JOG];
    let standoffs: Vec<f64> = [STANDOFF, (b.0 - e.0).abs() / 2.0, (b.1 - e.1).abs() / 2.0, 0.0]
        .into_iter()
        .filter(|s| s.is_finite() && *s >= 0.0 && *s <= STANDOFF)
        .collect();
    let leaves = |points: &[P]| match (points.first(), points.get(1), points.last(), points.len().checked_sub(2).and_then(|i| points.get(i))) {
        (Some(&a), Some(&a2), Some(&z), Some(&z1)) => dot(sub(a2, a), u.vector()) > 0.0 && dot(sub(z, z1), v.vector()) < 0.0,
        _ => false,
    };
    let mut best: Option<(usize, f64, Vec<P>)> = None;
    let mut consider = |points: Vec<P>| {
        let flawed = 2 * flaws(&points) + usize::from(!leaves(&points));
        let price = length_of(&points) + BEND_COST * points.len().saturating_sub(2) as f64;
        if best.as_ref().is_none_or(|(f, c, _)| flawed < *f || (flawed == *f && price < *c)) {
            best = Some((flawed, price, points));
        }
    };
    for &out in &standoffs {
        for &back in &standoffs {
            let (bs, es) = (step(b, u, out), step(e, v, back));
            for x in across(bs.0, es.0) {
                consider(tidy(vec![b, bs, (x, bs.1), (x, es.1), es, e]));
            }
            for y in across(bs.1, es.1) {
                consider(tidy(vec![b, bs, (bs.0, y), (es.0, y), es, e]));
            }
        }
    }
    best.map_or_else(|| vec![b, e], |(_, _, points)| points)
}

/// Drops repeated points and points on the line between their neighbours, and keeps at most [`MAX_POINTS`].
pub(super) fn tidy(points: Vec<P>) -> Vec<P> {
    let mut out = tidy_all(points);
    out.truncate(MAX_POINTS);
    out
}

/// [`tidy`] without the limit on the points: for a route read from rows, or edited by hand.
pub(super) fn tidy_all(points: Vec<P>) -> Vec<P> {
    let mut out: Vec<P> = Vec::with_capacity(points.len());
    for p in points {
        if out.last().is_some_and(|last| (last.0 - p.0).abs() < EPS && (last.1 - p.1).abs() < EPS) {
            continue;
        }
        while let [.., a, b] = out[..] {
            let (ab, bp) = (sub(b, a), sub(p, b));
            if (ab.0 * bp.1 - ab.1 * bp.0).abs() < EPS && dot(ab, bp) > 0.0 {
                out.pop();
            } else {
                break;
            }
        }
        out.push(p);
    }
    // A route whose ends meet is still two points: a connector of no length.
    if out.len() == 1 {
        let only = out[0];
        out.push(only);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: &[P], b: &[P]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(p, q)| (p.0 - q.0).abs() < 1e-9 && (p.1 - q.1).abs() < 1e-9)
    }

    #[test]
    fn facing_ends_on_a_line_take_one_straight_leg() {
        let r = route((0.0, 0.0), Some(Dir::Right), (4.0, 0.0), Some(Dir::Left), None);
        assert!(near(&r, &[(0.0, 0.0), (4.0, 0.0)]), "{r:?}");
    }

    #[test]
    fn facing_ends_offset_take_a_z_with_its_cross_leg_in_the_middle() {
        let r = route((0.0, 0.0), Some(Dir::Right), (4.0, 2.0), Some(Dir::Left), None);
        assert!(near(&r, &[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (4.0, 2.0)]), "{r:?}");
        let up = route((0.0, 0.0), Some(Dir::Up), (1.0, 5.0), Some(Dir::Down), None);
        assert!(near(&up, &[(0.0, 0.0), (0.0, 2.5), (1.0, 2.5), (1.0, 5.0)]), "{up:?}");
    }

    #[test]
    fn ends_at_right_angles_take_an_l_when_the_corner_is_ahead_of_both() {
        let r = route((0.0, 0.0), Some(Dir::Right), (3.0, 2.0), Some(Dir::Down), None);
        assert!(near(&r, &[(0.0, 0.0), (3.0, 0.0), (3.0, 2.0)]), "{r:?}");
    }

    #[test]
    fn a_corner_behind_one_end_takes_a_detour_that_leaves_by_the_standoff() {
        let r = route((0.0, 0.0), Some(Dir::Right), (-2.0, 2.0), Some(Dir::Up), None);
        assert!(near(&r, &[(0.0, 0.0), (0.25, 0.0), (0.25, 2.25), (-2.0, 2.25), (-2.0, 2.0)]), "{r:?}");
    }

    #[test]
    fn ends_that_leave_the_same_way_take_a_c() {
        let r = route((0.0, 0.0), Some(Dir::Right), (0.0, 2.0), Some(Dir::Right), None);
        assert!(near(&r, &[(0.0, 0.0), (0.25, 0.0), (0.25, 2.0), (0.0, 2.0)]), "{r:?}");
    }

    #[test]
    fn an_end_behind_a_facing_end_takes_an_s_through_the_middle_height() {
        let r = route((0.0, 0.0), Some(Dir::Right), (-2.0, 1.0), Some(Dir::Left), None);
        assert!(near(&r, &[(0.0, 0.0), (0.25, 0.0), (0.25, 0.5), (-2.25, 0.5), (-2.25, 1.0), (-2.0, 1.0)]), "{r:?}");
    }

    #[test]
    fn a_free_end_arrives_facing_the_other_when_it_is_ahead() {
        let r = route((0.0, 0.0), Some(Dir::Right), (3.0, 2.0), None, None);
        assert!(near(&r, &[(0.0, 0.0), (1.5, 0.0), (1.5, 2.0), (3.0, 2.0)]), "{r:?}");
        let both = route((0.0, 0.0), None, (3.0, 2.0), None, None);
        assert!(near(&both, &[(0.0, 0.0), (1.5, 0.0), (1.5, 2.0), (3.0, 2.0)]), "{both:?}");
        let tall = route((0.0, 0.0), None, (1.0, 5.0), None, None);
        assert!(near(&tall, &[(0.0, 0.0), (0.0, 2.5), (1.0, 2.5), (1.0, 5.0)]), "{tall:?}");
    }

    #[test]
    fn the_ends_meeting_is_a_connector_of_no_length() {
        let r = route((1.0, 1.0), Some(Dir::Right), (1.0, 1.0), Some(Dir::Left), None);
        assert!(near(&r, &[(1.0, 1.0), (1.0, 1.0)]), "{r:?}");
    }

    #[test]
    fn a_direction_is_the_nearest_axis() {
        assert_eq!(Dir::from_vector(0.9, 0.3), Some(Dir::Right));
        assert_eq!(Dir::from_vector(-0.2, 0.7), Some(Dir::Up));
        assert_eq!(Dir::from_vector(-1.0, -1.0), Some(Dir::Left), "a tie goes to x");
        assert_eq!(Dir::from_vector(0.0, 0.0), None);
        assert_eq!(Dir::from_vector(f64::NAN, 1.0), None);
    }

    /// The turns a route is asked for: none, and, where its ends face each other and so can take a Z, one out of either end.
    fn turns(bd: Option<Dir>, ed: Option<Dir>) -> Vec<Option<Turn>> {
        let mut out = vec![None];
        if bd.is_some_and(|b| Some(b.opposite()) == ed) {
            out.extend([ZlegEnd::Begin, ZlegEnd::End].map(|near| Some(Turn { distance: 0.1875, near })));
        }
        out
    }

    #[test]
    fn a_turn_moves_the_cross_leg_of_a_z_out_of_the_end_it_names() {
        let turned = |near| route((0.0, 0.0), Some(Dir::Up), (1.0, 5.0), Some(Dir::Down), Some(Turn { distance: 0.5, near }));
        let (from_begin, from_end) = (turned(ZlegEnd::Begin), turned(ZlegEnd::End));
        assert!(near(&from_begin, &[(0.0, 0.0), (0.0, 0.5), (1.0, 0.5), (1.0, 5.0)]), "{from_begin:?}");
        assert!(near(&from_end, &[(0.0, 0.0), (0.0, 4.5), (1.0, 4.5), (1.0, 5.0)]), "{from_end:?}");
        // A level Z that runs to the left and one that runs down: the distance is taken toward the other end.
        let left = route((4.0, 0.0), Some(Dir::Left), (0.0, 2.0), Some(Dir::Right), Some(Turn { distance: 0.5, near: ZlegEnd::Begin }));
        assert!(near(&left, &[(4.0, 0.0), (3.5, 0.0), (3.5, 2.0), (0.0, 2.0)]), "{left:?}");
        let down = route((0.0, 5.0), Some(Dir::Down), (1.0, 0.0), Some(Dir::Up), Some(Turn { distance: 0.5, near: ZlegEnd::End }));
        assert!(near(&down, &[(0.0, 5.0), (0.0, 0.5), (1.0, 0.5), (1.0, 0.0)]), "{down:?}");
    }

    #[test]
    fn a_turn_longer_than_half_the_way_or_not_a_length_leaves_the_cross_leg_in_the_middle() {
        let middle = [(0.0, 0.0), (0.0, 0.5), (1.0, 0.5), (1.0, 1.0)];
        for distance in [0.51, 3.0, 0.0, -0.25, f64::NAN, f64::INFINITY] {
            for near_end in [ZlegEnd::Begin, ZlegEnd::End] {
                let r = route((0.0, 0.0), Some(Dir::Up), (1.0, 1.0), Some(Dir::Down), Some(Turn { distance, near: near_end }));
                assert!(near(&r, &middle), "{distance} {near_end:?}: {r:?}");
            }
        }
        // Half the way exactly is the middle from either end.
        let half = route((0.0, 0.0), Some(Dir::Up), (1.0, 1.0), Some(Dir::Down), Some(Turn { distance: 0.5, near: ZlegEnd::End }));
        assert!(near(&half, &middle), "{half:?}");
    }

    #[test]
    fn a_turn_plays_no_part_in_a_route_that_is_not_a_z() {
        let turn = Some(Turn { distance: 0.5, near: ZlegEnd::End });
        for (bd, e, ed) in [(Dir::Right, (3.0, 2.0), Dir::Down), (Dir::Right, (0.0, 2.0), Dir::Right), (Dir::Right, (-2.0, 1.0), Dir::Left)] {
            let r = route((0.0, 0.0), Some(bd), e, Some(ed), turn);
            assert_eq!(r, route((0.0, 0.0), Some(bd), e, Some(ed), None), "{bd:?} {ed:?}");
        }
    }

    /// A box from its left and right sides, one unit tall, it: its corners round it.
    fn spanning(low: f64, high: f64) -> Quad {
        [(low, 0.0), (high, 0.0), (high, 1.0), (low, 1.0)]
    }

    #[test]
    fn the_leg_stays_near_the_end_while_the_boxes_nearly_meet_across_and_near_the_begin_otherwise() {
        // The gap between a box from 0 to 2 and one from `2 + s`: s is how far apart they stand, below 0 how much they overlap.
        for (s, want) in [
            (-0.30, ZlegEnd::Begin),
            (-0.25, ZlegEnd::Begin),
            (-0.20, ZlegEnd::End),
            (0.0, ZlegEnd::End),
            (0.25, ZlegEnd::End),
            (0.45, ZlegEnd::Begin),
            (0.50, ZlegEnd::Begin),
        ] {
            let (a, b) = (spanning(0.0, 2.0), spanning(2.0 + s, 4.0 + s));
            assert_eq!(zleg_end(&a, &b, Axis::X), want, "the boxes {s} apart");
            // The gap is the same read from the other box.
            assert_eq!(zleg_end(&b, &a, Axis::X), want, "the boxes {s} apart, the other way round");
            // The same boxes turned a quarter turn, the gap along y.
            let turned = |q: Quad| q.map(|(x, y)| (y, x));
            assert_eq!(zleg_end(&turned(a), &turned(b), Axis::Y), want, "the boxes {s} apart along y");
        }
        // The gap of a vector as the cells give it: 4.6 - 4.35 is not exactly 0.25.
        assert_eq!(zleg_end(&spanning(1.85, 4.35), &spanning(4.6, 7.1), Axis::X), ZlegEnd::End, "0.25 apart");
        assert_eq!(zleg_end(&spanning(2.35, 4.85), &spanning(4.6, 7.1), Axis::X), ZlegEnd::Begin, "overlapping by 0.25");
    }

    #[test]
    fn boxes_of_hostile_numbers_keep_the_leg_near_the_begin() {
        let good = spanning(0.0, 1.0);
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let broken = [(bad, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
            assert_eq!(zleg_end(&broken, &good, Axis::X), ZlegEnd::Begin, "{bad}");
            assert_eq!(zleg_end(&good, &broken, Axis::X), ZlegEnd::Begin, "{bad}");
            assert_eq!(zleg_end(&[(bad, bad); 4], &[(bad, bad); 4], Axis::Y), ZlegEnd::Begin, "{bad}");
        }
        for huge in [1.0e308, -1.0e308] {
            // Finite but far past any page: one end or the other, and no panic.
            let _ = zleg_end(&spanning(-huge, huge), &spanning(huge, -huge), Axis::X);
        }
    }

    #[test]
    fn every_route_is_made_of_horizontal_and_vertical_legs_between_the_ends() {
        let dirs = [None, Some(Dir::Right), Some(Dir::Up), Some(Dir::Left), Some(Dir::Down)];
        let coords = [-3.0, -0.5, 0.0, 0.25, 1.0, 2.5];
        for bd in dirs {
            for ed in dirs {
                for &bx in &coords {
                    for &by in &coords {
                        for &ex in &coords {
                            for &ey in &coords {
                                for turn in turns(bd, ed) {
                                    let r = route((bx, by), bd, (ex, ey), ed, turn);
                                    assert!((2..=MAX_POINTS).contains(&r.len()), "{bd:?} {ed:?} {turn:?}: {r:?}");
                                    assert_eq!(r.first(), Some(&(bx, by)));
                                    assert_eq!(r.last(), Some(&(ex, ey)));
                                    for w in r.windows(2) {
                                        let straight = (w[0].0 - w[1].0).abs() < 1e-9 || (w[0].1 - w[1].1).abs() < 1e-9;
                                        assert!(straight, "a slanted leg in {bd:?} {ed:?} {turn:?} ({bx},{by}) to ({ex},{ey}): {r:?}");
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// What is wrong with a route, if anything: a repeated vertex or a zero-length leg, a leg that doubles back on the one before it, or two
    /// legs on one line that overlap.
    fn flaw(points: &[P]) -> Option<String> {
        let len = |a: P, b: P| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
        for w in points.windows(2) {
            if len(w[0], w[1]) < 1e-9 {
                return Some(format!("a zero-length leg at {:?}", w[0]));
            }
        }
        for w in points.windows(3) {
            let (a, b) = (sub(w[1], w[0]), sub(w[2], w[1]));
            if (a.0 * b.1 - a.1 * b.0).abs() < 1e-9 && dot(a, b) < 0.0 {
                return Some(format!("doubles back at {:?}", w[1]));
            }
        }
        let legs: Vec<(P, P)> = points.windows(2).map(|w| (w[0], w[1])).collect();
        for (i, a) in legs.iter().enumerate() {
            for b in legs.iter().skip(i + 2) {
                let overlap = |lo1: f64, hi1: f64, lo2: f64, hi2: f64| lo1.max(lo2) < hi1.min(hi2) - 1e-9;
                let same_y = (a.0.1 - a.1.1).abs() < 1e-9 && (b.0.1 - b.1.1).abs() < 1e-9 && (a.0.1 - b.0.1).abs() < 1e-9;
                let same_x = (a.0.0 - a.1.0).abs() < 1e-9 && (b.0.0 - b.1.0).abs() < 1e-9 && (a.0.0 - b.0.0).abs() < 1e-9;
                if same_y && overlap(a.0.0.min(a.1.0), a.0.0.max(a.1.0), b.0.0.min(b.1.0), b.0.0.max(b.1.0)) {
                    return Some(format!("overlapping legs on y {}", a.0.1));
                }
                if same_x && overlap(a.0.1.min(a.1.1), a.0.1.max(a.1.1), b.0.1.min(b.1.1), b.0.1.max(b.1.1)) {
                    return Some(format!("overlapping legs on x {}", a.0.0));
                }
            }
        }
        None
    }

    #[test]
    fn no_route_repeats_a_vertex_doubles_back_or_runs_over_itself() {
        let dirs = [None, Some(Dir::Right), Some(Dir::Up), Some(Dir::Left), Some(Dir::Down)];
        let mut failures: Vec<String> = Vec::new();
        let mut total = 0_u32;
        // Quarter steps, so that the standoff of 0.25 lands exactly on the other end's coordinates and legs line up; eighths, so that ends are
        // closer than a standoff; tenths and twentieths, which land on nothing.
        for step in [0.25, 0.125, 0.1, 0.05] {
            let coords: Vec<f64> = (-4..=6).map(|i| f64::from(i) * step).collect();
            for bd in dirs {
                for ed in dirs {
                    for &bx in &coords {
                        for &by in &coords {
                            for &ex in &coords {
                                for &ey in &coords {
                                    if bx == ex && by == ey {
                                        continue;
                                    }
                                    for turn in turns(bd, ed) {
                                        total += 1;
                                        let r = route((bx, by), bd, (ex, ey), ed, turn);
                                        if let Some(why) = flaw(&r) {
                                            failures.push(format!("{bd:?} ({bx},{by}) -> {ed:?} ({ex},{ey}) {turn:?}: {why}: {r:?}"));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        let shown: Vec<String> = failures.iter().take(12).cloned().collect();
        assert!(failures.is_empty(), "{} of {total} routes are flawed, for example:\n{}", failures.len(), shown.join("\n"));
    }

    #[test]
    fn a_detour_around_ends_that_line_up_leaves_and_arrives_along_the_ends_directions() {
        // Two right edges at one height, one ahead of the other: the route that went out and straight back is a hook above them.
        let r = route((0.0, 0.0), Some(Dir::Right), (2.0, 0.0), Some(Dir::Right), None);
        assert!(flaw(&r).is_none(), "{r:?}");
        assert_eq!(r.first(), Some(&(0.0, 0.0)));
        assert_eq!(r.last(), Some(&(2.0, 0.0)));
        assert!(r[1].0 > 0.0 && r[1].1 == 0.0, "it leaves to the right: {r:?}");
        let n = r.len();
        assert!(r[n - 2].0 > 2.0 && r[n - 2].1 == 0.0, "and arrives from the right: {r:?}");
        // Facing ends at one height, the target behind: an S with a jog, not a line that goes out and back through both.
        let s = route((0.0, 0.0), Some(Dir::Right), (-2.0, 0.0), Some(Dir::Left), None);
        assert!(flaw(&s).is_none(), "{s:?}");
        assert_eq!((s[1], s[s.len() - 2]), ((0.25, 0.0), (-2.25, 0.0)));
        // Ends that meet are a connector of no length, the one route with a repeated vertex.
        assert_eq!(route((1.0, 1.0), Some(Dir::Right), (1.0, 1.0), Some(Dir::Right), None), vec![(1.0, 1.0), (1.0, 1.0)]);
    }

    #[test]
    fn hostile_numbers_do_not_panic_or_grow() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1.0e300, -1.0e300] {
            let r = route((bad, 0.0), Some(Dir::Right), (0.0, bad), Some(Dir::Up), None);
            assert!(r.len() <= MAX_POINTS);
            // A turn of hostile numbers on a Z of hostile numbers.
            for distance in [bad, 0.1875] {
                for near in [ZlegEnd::Begin, ZlegEnd::End] {
                    let turn = Some(Turn { distance, near });
                    for (b, e) in [((0.0, 0.0), (1.0, bad)), ((0.0, 0.0), (1.0, 1.0)), ((0.0, bad), (1.0, -bad))] {
                        assert!(route(b, Some(Dir::Up), e, Some(Dir::Down), turn).len() <= MAX_POINTS);
                    }
                }
            }
        }
    }

    #[test]
    fn ends_further_out_than_half_the_largest_number_cross_between_them() {
        // Kani's counterexample: two ends of one sign that add up past the largest number, and a turn that does not fit. Half way was -inf.
        let (from, to) = (-1.783_649e308, -1.404_448e306);
        for turn in [None, Some(Turn { distance: -1.25e263, near: ZlegEnd::Begin })] {
            let at = crossing(from, to, turn);
            assert!(at.is_finite() && at >= from && at <= to, "{at}");
            assert_eq!(at, from / 2.0 + to / 2.0);
        }
        // Two ends of two signs that differ by more than the largest number fit a turn of an infinite distance, which crossed at an infinity.
        for near in [ZlegEnd::Begin, ZlegEnd::End] {
            assert_eq!(crossing(-f64::MAX, f64::MAX, Some(Turn { distance: f64::INFINITY, near })), 0.0);
        }
        // Ends a drawing has cross where they did, bit for bit.
        assert_eq!(crossing(1.0, 4.0, None).to_bits(), 2.5f64.to_bits());
        assert_eq!(crossing(0.1, 0.3, None).to_bits(), ((0.1f64 + 0.3) / 2.0).to_bits());
        assert_eq!(crossing(0.0, 10.0, Some(Turn { distance: 1.0, near: ZlegEnd::End })), 9.0);
    }
}

#[cfg(kani)]
mod kani_proofs {
    //! Kani harnesses of where the middle leg of a Z crosses: the end [`zleg_end`] picks from the two boxes, and [`crossing`], the place of
    //! the leg between the two ends.
    //!
    //! * `the_leg_turns_near_the_end_exactly_when_the_gap_is_in_the_band`, `the_end_picked_is_the_same_with_the_boxes_swapped` and
    //!   `a_corner_of_no_number_on_the_axis_picks_the_begin`: for any two boxes, NaN and the infinities included, seen along either axis. A corner of no number across the
    //!   axis plays no part;
    //! * `the_crossing_lies_between_any_two_finite_ends`, with any turn or none (two ends that add up to more than the largest number, or of two
    //!   signs differ by more, are crossed half way with each end halved first, no longer at an infinity), and `the_crossing_lies_between_the_ends` for ends no further
    //!   out than half the largest number, with covers of a turn near either end;
    //! * `the_crossing_is_half_way_without_a_turn_that_fits`, `(from + to) / 2.0` bit for bit for any finite ends whose half way is a number;
    //! * `a_turn_that_fits_moves_the_leg_out_of_the_end_it_names`, for two ends and a turn of fixed numbers, near either end.

    use super::{Axis, Quad, Turn, ZLEG_BAND_HIGH, ZLEG_BAND_LOW, ZLEG_TOLERANCE, ZlegEnd, crossing, zleg_end};

    /// Half the largest number: two ends no further out than this add up to a number.
    const REACH: f64 = f64::MAX / 2.0;

    fn any_axis() -> Axis {
        if kani::any() { Axis::X } else { Axis::Y }
    }

    /// A box of any four corners: NaN, the infinities and both zeros included.
    fn any_quad() -> Quad {
        kani::any()
    }

    /// The coordinates of a box's four corners along `axis`.
    fn along(quad: &Quad, axis: Axis) -> [f64; 4] {
        match axis {
            Axis::X => [quad[0].0, quad[1].0, quad[2].0, quad[3].0],
            Axis::Y => [quad[0].1, quad[1].1, quad[2].1, quad[3].1],
        }
    }

    /// The least and the most of four coordinates, or `None` when one of them is not a finite number.
    fn span(v: [f64; 4]) -> Option<(f64, f64)> {
        let finite = v[0].is_finite() & v[1].is_finite() & v[2].is_finite() & v[3].is_finite();
        finite.then(|| (v[0].min(v[1]).min(v[2]).min(v[3]), v[0].max(v[1]).max(v[2]).max(v[3])))
    }

    /// A turn of any distance (NaN, the infinities and the numbers not above 0 included) out of either end, or none.
    fn any_turn() -> Option<Turn> {
        if kani::any() { Some(Turn { distance: kani::any(), near: if kani::any() { ZlegEnd::Begin } else { ZlegEnd::End } }) } else { None }
    }

    /// The gap between the boxes along the axis is the most of their least coordinates less the least of their most ones, and the leg turns near the end
    /// exactly when that gap is above the band's low bound and at most its high bound (each with the tolerance); a box with a corner of no number on the axis picks the begin.
    #[kani::proof]
    #[kani::unwind(5)]
    fn the_leg_turns_near_the_end_exactly_when_the_gap_is_in_the_band() {
        let (begin, end, axis) = (any_quad(), any_quad(), any_axis());
        let picked = zleg_end(&begin, &end, axis);
        let gap = match (span(along(&begin, axis)), span(along(&end, axis))) {
            (Some(a), Some(b)) => Some(a.0.max(b.0) - a.1.min(b.1)),
            _ => None,
        };
        let in_band = gap.is_some_and(|g| g > ZLEG_BAND_LOW + ZLEG_TOLERANCE && g <= ZLEG_BAND_HIGH + ZLEG_TOLERANCE);
        assert!((picked == ZlegEnd::End) == in_band);
        kani::cover!(picked == ZlegEnd::End, "boxes whose gap is in the band turn the leg near the end");
        kani::cover!(gap.is_some_and(|g| g > ZLEG_BAND_HIGH + ZLEG_TOLERANCE), "boxes further apart turn it near the begin");
        kani::cover!(gap.is_some_and(|g| g <= ZLEG_BAND_LOW + ZLEG_TOLERANCE), "boxes that overlap more turn it near the begin");
        kani::cover!((picked == ZlegEnd::End) & (axis == Axis::X) & begin[0].1.is_nan(), "a corner of no number across the axis plays no part");
    }

    /// The end picked does not depend on which box is the begin's.
    #[kani::proof]
    #[kani::unwind(5)]
    fn the_end_picked_is_the_same_with_the_boxes_swapped() {
        let (a, b, axis) = (any_quad(), any_quad(), any_axis());
        let picked = zleg_end(&a, &b, axis);
        assert!(picked == zleg_end(&b, &a, axis));
        kani::cover!(picked == ZlegEnd::End, "a pair of boxes that turns the leg near the end");
        kani::cover!(picked == ZlegEnd::Begin, "a pair of boxes that turns it near the begin");
    }

    /// A corner of either box whose coordinate along the axis is no finite number picks the begin, whatever the other corners are.
    #[kani::proof]
    #[kani::unwind(5)]
    fn a_corner_of_no_number_on_the_axis_picks_the_begin() {
        let (mut begin, mut end, axis) = (any_quad(), any_quad(), any_axis());
        let bad: f64 = kani::any();
        kani::assume(!bad.is_finite());
        let corner: usize = kani::any();
        kani::assume(corner < 4);
        let on_end: bool = kani::any();
        let quad = if on_end { &mut end } else { &mut begin };
        match axis {
            Axis::X => quad[corner].0 = bad,
            Axis::Y => quad[corner].1 = bad,
        }
        assert!(zleg_end(&begin, &end, axis) == ZlegEnd::Begin);
        kani::cover!(bad.is_nan() & on_end, "a corner of no number on the end's box");
        kani::cover!(bad.is_infinite() & !on_end, "an infinite corner on the begin's box");
    }

    /// The crossing lies between the two ends, for ends no further out than [`REACH`] and any turn or none: half way, or a turn's distance out of one end toward the other.
    #[kani::proof]
    fn the_crossing_lies_between_the_ends() {
        let (from, to): (f64, f64) = (kani::any(), kani::any());
        kani::assume(from.abs() <= REACH && to.abs() <= REACH);
        let turn = any_turn();
        let at = crossing(from, to, turn);
        assert!(at >= from.min(to) && at <= from.max(to));
        let middle = (from + to) / 2.0;
        kani::cover!(turn.is_some_and(|t| t.near == ZlegEnd::Begin) & (at != middle), "a turn near the begin moves the leg");
        kani::cover!(turn.is_some_and(|t| t.near == ZlegEnd::End) & (at != middle), "a turn near the end moves the leg");
        kani::cover!((from.abs() == REACH) & (to.abs() == REACH) & (from != to), "the ends as far out as they may be");
    }

    /// The crossing lies between any two finite ends, with any turn or none.
    #[kani::proof]
    fn the_crossing_lies_between_any_two_finite_ends() {
        let (from, to): (f64, f64) = (kani::any(), kani::any());
        kani::assume(from.is_finite() && to.is_finite());
        let at = crossing(from, to, any_turn());
        assert!(at >= from.min(to) && at <= from.max(to));
    }

    /// No turn, or a turn whose distance is not above 0 or is more than half the way between the ends, gives half way, `(from + to) / 2.0` bit for bit, for any finite
    /// ends where that is a number (where it is not, `the_crossing_lies_between_any_two_finite_ends` holds).
    #[kani::proof]
    fn the_crossing_is_half_way_without_a_turn_that_fits() {
        let (from, to): (f64, f64) = (kani::any(), kani::any());
        kani::assume(from.is_finite() && to.is_finite());
        let turn = any_turn();
        kani::assume(!turn.is_some_and(|t| t.distance > 0.0 && (to - from).abs() / 2.0 >= t.distance));
        let half = (from + to) / 2.0;
        assert!(!half.is_finite() || crossing(from, to, turn).to_bits() == half.to_bits());
        kani::cover!(turn.is_some_and(|t| t.distance.is_nan()), "a turn of no number");
        kani::cover!(turn.is_some_and(|t| t.distance > 0.0), "a turn further than half way");
    }

    /// A turn that fits moves the leg its distance out of the end it names: between 0 and 10, a turn of 1 crosses 1 out of that end. The covers show that a turn
    /// near the begin is picked, and moves the leg, for some ends and distance.
    #[kani::proof]
    fn a_turn_that_fits_moves_the_leg_out_of_the_end_it_names() {
        let near = if kani::any() { ZlegEnd::Begin } else { ZlegEnd::End };
        let (from, to): (f64, f64) = if kani::any() { (0.0, 10.0) } else { (10.0, 0.0) };
        let turn = Some(Turn { distance: 1.0, near });
        assert!(turn.is_some_and(|t| t.near == near));
        let out_of = if near == ZlegEnd::Begin { from } else { to };
        assert!((crossing(from, to, turn) - out_of).abs() == 1.0);
        kani::cover!(near == ZlegEnd::Begin, "a turn near the begin");
        kani::cover!(near == ZlegEnd::End, "a turn near the end");
        kani::cover!(matches!(any_turn(), Some(Turn { near: ZlegEnd::Begin, .. })), "any turn, near the begin");
        let (a, b, d): (f64, f64, f64) = (kani::any(), kani::any(), kani::any());
        kani::assume(a.is_finite() && b.is_finite() && d.is_finite());
        let at = crossing(a, b, Some(Turn { distance: d, near: ZlegEnd::Begin }));
        kani::cover!(at.is_finite() & (at != (a + b) / 2.0), "any ends, and a turn near the begin that moves the leg");
    }
}
