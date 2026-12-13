//! Paths as path brackets: each figure is an `EMR_MOVETOEX` to its start, runs of lines as `EMR_POLYLINETO` and runs of curves as
//! `EMR_POLYBEZIERTO` (a quadratic raised to the cubic of the same shape), cut at the points a record may hold, and `EMR_CLOSEFIGURE` when the
//! figure is closed. A figure that is only a start point is left out.
//!
//! A path is read twice: once to plan it (its box, its points, whether every coordinate is in range), without allocating, and once to write
//! it. Both readings round the same numbers the same way.
//!
//! **Outlines** ([`outline`]): the area a line covers, flattened to straight segments and rounded to whole twips, in fixed bytes:
//! no repeated point and none on the line through its neighbours, each figure from its point of least y (then x), the largest figure
//! clockwise on the page, and the figures in the order of their first points, so that the bytes do not hang on the order a library gives.
//!
//! **EMF+ paths** ([`floats`]) are the same figures as `f32` points in an item's units (pixels of the reference device for clips,
//! inches or EMUs for items; from twips, not rounded), each with its type: a start, the end of a line, or a point of a cubic, the
//! last point of a closed figure flagged.

use diacraft_sort::SharedSort as _;
use kurbo::{Affine, BezPath, PathEl, Point};

use crate::limits::{MAX_CURVE_POINTS, MAX_LINE_POINTS, MAX_TWIPS};
use crate::num::round_within;
use crate::plus::{Floats, POINT_BEZIER, POINT_CLOSE, POINT_LINE, POINT_START, Unit};
use crate::records::{Out, ty};

/// One step of a figure, in whole twips.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    Start([i32; 2]),
    Line([i32; 2]),
    Cubic([i32; 2], [i32; 2], [i32; 2]),
    Close,
}

/// One segment of a figure, in whole twips: a line or a cubic curve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Seg {
    Line([i32; 2]),
    Cubic([i32; 2], [i32; 2], [i32; 2]),
}

/// A figure of a path: its start, its segments and whether it was closed. `figure` turns it into the points of a GDI record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Figure {
    pub start: [i32; 2],
    pub segs: Vec<Seg>,
    pub closed: bool,
}

impl Figure {
    /// Whether every segment is a line.
    pub(crate) fn line_only(&self) -> bool {
        self.segs.iter().all(|s| matches!(s, Seg::Line(_)))
    }

    /// The points of the figure as a line-only GDI record: its start, then each line's end, and no repeated start on a closed figure.
    pub(crate) fn line_points(&self) -> Vec<[i32; 2]> {
        let mut pts = Vec::with_capacity(self.segs.len().saturating_add(1));
        pts.push(self.start);
        pts.extend(self.segs.iter().filter_map(|s| if let Seg::Line(p) = s { Some(*p) } else { None }));
        if self.closed && pts.len() > 1 && pts.last() == Some(&self.start) {
            pts.pop();
        }
        pts
    }

    /// The points of the figure as a `POLYBEZIER` record, lines raised to cubics and a closed figure joined back to its start: its first
    /// point, then three points to each curve.
    pub(crate) fn bezier_points(&self) -> Vec<[i32; 2]> {
        let mut pts = Vec::with_capacity(self.segs.len().saturating_mul(3).saturating_add(4));
        pts.push(self.start);
        let mut cur = self.start;
        for seg in &self.segs {
            match *seg {
                Seg::Line(p) => {
                    pts.push(third(cur, p, 1.0 / 3.0));
                    pts.push(third(cur, p, 2.0 / 3.0));
                    pts.push(p);
                    cur = p;
                }
                Seg::Cubic(a, b, p) => {
                    pts.extend_from_slice(&[a, b, p]);
                    cur = p;
                }
            }
        }
        if self.closed && cur != self.start {
            let s = self.start;
            pts.push(third(cur, s, 1.0 / 3.0));
            pts.push(third(cur, s, 2.0 / 3.0));
            pts.push(s);
        }
        pts
    }
}

/// A point a `t` of the way from `a` to `b`, rounded to a whole twip.
fn third(a: [i32; 2], b: [i32; 2], t: f64) -> [i32; 2] {
    let at = |i: usize| (f64::from(a[i]) + (f64::from(b[i]) - f64::from(a[i])) * t).round() as i32;
    [at(0), at(1)]
}

/// The figures of `path` taken through `m` to twips and rounded, or `None` when a coordinate is left out.
pub(crate) fn figures(path: impl IntoIterator<Item = PathEl>, m: Affine) -> Option<Vec<Figure>> {
    let mut out: Vec<Figure> = Vec::new();
    let mut cur: Option<Figure> = None;
    let ok = walk(path, m, &mut |s| match s {
        Step::Start(p) => {
            out.extend(cur.take());
            cur = Some(Figure { start: p, segs: Vec::new(), closed: false });
        }
        Step::Line(p) => {
            if let Some(f) = cur.as_mut() {
                f.segs.push(Seg::Line(p));
            }
        }
        Step::Cubic(a, b, p) => {
            if let Some(f) = cur.as_mut() {
                f.segs.push(Seg::Cubic(a, b, p));
            }
        }
        Step::Close => {
            if let Some(f) = cur.as_mut() {
                f.closed = true;
            }
        }
    });
    out.extend(cur);
    ok.then_some(out)
}

fn rounded(p: Point) -> Option<[i32; 2]> {
    Some([round_within(p.x, MAX_TWIPS)?, round_within(p.y, MAX_TWIPS)?])
}

/// Hands `sink` the figures of `path` taken through `m` to twips and rounded. False, part way, when a coordinate is not finite or lies past
/// [`MAX_TWIPS`]: the path is then left out.
pub(crate) fn walk(path: impl IntoIterator<Item = PathEl>, m: Affine, sink: &mut impl FnMut(Step)) -> bool {
    let origin = m * Point::ZERO;
    let Some(mut start) = rounded(origin) else {
        return false;
    };
    let mut start_f = origin;
    let mut cur = origin;
    // Whether the figure's start has been handed over: it is, with the first segment after it.
    let mut started = false;
    for el in path {
        match el {
            PathEl::MoveTo(p) => {
                let q = m * p;
                let Some(r) = rounded(q) else {
                    return false;
                };
                (start, start_f, cur, started) = (r, q, q, false);
            }
            PathEl::LineTo(p) => {
                let q = m * p;
                let Some(r) = rounded(q) else {
                    return false;
                };
                if !started {
                    sink(Step::Start(start));
                    started = true;
                }
                sink(Step::Line(r));
                cur = q;
            }
            PathEl::QuadTo(a, p) => {
                let (qa, qp) = (m * a, m * p);
                // The cubic of the same shape: controls two thirds of the way from each end to the quadratic's control.
                let c1 = cur + (qa - cur) * (2.0 / 3.0);
                let c2 = qp + (qa - qp) * (2.0 / 3.0);
                let (Some(r1), Some(r2), Some(r3)) = (rounded(c1), rounded(c2), rounded(qp)) else {
                    return false;
                };
                if !started {
                    sink(Step::Start(start));
                    started = true;
                }
                sink(Step::Cubic(r1, r2, r3));
                cur = qp;
            }
            PathEl::CurveTo(a, b, p) => {
                let (qa, qb, qp) = (m * a, m * b, m * p);
                let (Some(r1), Some(r2), Some(r3)) = (rounded(qa), rounded(qb), rounded(qp)) else {
                    return false;
                };
                if !started {
                    sink(Step::Start(start));
                    started = true;
                }
                sink(Step::Cubic(r1, r2, r3));
                cur = qp;
            }
            PathEl::ClosePath => {
                if started {
                    sink(Step::Close);
                }
                // What follows a close without a move starts a new figure where this one started.
                started = false;
                cur = start_f;
            }
        }
    }
    true
}

/// What a path writes: its box (left, top, right, bottom, both edges in) and the points it holds. A path with no figure has no box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Plan {
    pub bbox: Option<[i32; 4]>,
    pub points: u64,
}

impl Plan {
    fn grow(&mut self, p: [i32; 2]) {
        self.bbox = Some(match self.bbox {
            None => [p[0], p[1], p[0], p[1]],
            Some([l, t, r, b]) => [l.min(p[0]), t.min(p[1]), r.max(p[0]), b.max(p[1])],
        });
    }
}

/// The plan of `path` through `m`, or `None` when it is left out (a coordinate out of range).
pub(crate) fn plan(path: impl IntoIterator<Item = PathEl>, m: Affine) -> Option<Plan> {
    let mut plan = Plan { bbox: None, points: 0 };
    let ok = walk(path, m, &mut |s| match s {
        Step::Start(p) | Step::Line(p) => {
            plan.grow(p);
            plan.points = plan.points.saturating_add(1);
        }
        Step::Cubic(a, b, p) => {
            plan.grow(a);
            plan.grow(b);
            plan.grow(p);
            plan.points = plan.points.saturating_add(3);
        }
        Step::Close => {}
    });
    ok.then_some(plan)
}

/// Writes the figures of a path, a run at a time.
struct Writer<'a> {
    out: &'a mut Out,
    cur: [i32; 2],
    curves: bool,
    run: Vec<[i32; 2]>,
}

impl Writer<'_> {
    fn flush(&mut self) {
        let Some(last) = self.run.last().copied() else {
            return;
        };
        let (mut l, mut t, mut r, mut b) = (self.cur[0], self.cur[1], self.cur[0], self.cur[1]);
        for p in &self.run {
            (l, t, r, b) = (l.min(p[0]), t.min(p[1]), r.max(p[0]), b.max(p[1]));
        }
        let kind = if self.curves { ty::POLYBEZIERTO } else { ty::POLYLINETO };
        let n = self.run.len();
        // The reader keeps the record's points, and one more, as it adds them to the path, and reads each.
        if !self.out.charge_reader(n as u64 + 1, n as u64) {
            self.run.clear();
            return;
        }
        if let Some(mut rec) = self.out.rec(kind, 20usize.saturating_add(n.saturating_mul(8))) {
            rec.i32(l).i32(t).i32(r).i32(b).u32(u32::try_from(n).unwrap_or(u32::MAX));
            for p in &self.run {
                rec.i32(p[0]).i32(p[1]);
            }
        }
        self.cur = last;
        self.run.clear();
    }

    fn step(&mut self, s: Step) {
        match s {
            Step::Start(p) => {
                self.flush();
                if let Some(mut rec) = self.out.rec(ty::MOVETOEX, 8) {
                    rec.i32(p[0]).i32(p[1]);
                }
                self.cur = p;
            }
            Step::Line(p) => {
                if self.curves {
                    self.flush();
                    self.curves = false;
                }
                self.run.push(p);
                if self.run.len() >= MAX_LINE_POINTS {
                    self.flush();
                }
            }
            Step::Cubic(a, b, p) => {
                if !self.curves {
                    self.flush();
                    self.curves = true;
                }
                self.run.extend_from_slice(&[a, b, p]);
                if self.run.len() >= MAX_CURVE_POINTS {
                    self.flush();
                }
            }
            Step::Close => {
                self.flush();
                self.out.simple(ty::CLOSEFIGURE, &[]);
            }
        }
    }
}

/// A point in twips as an EMF+ point in `unit`, as an `f32`, when it is in range, as [`walk`] takes it.
fn float_point(q: Point, unit: Unit) -> Option<[f32; 2]> {
    rounded(q)?;
    Some([unit.of_twips(q.x) as f32, unit.of_twips(q.y) as f32])
}

/// The EMF+ points and types of `path` taken through `m` to twips, in `unit`, or `None` when a coordinate is left out
/// As [`plan`]
/// leaves it out. A figure's start is `0x00`, a line's end `0x01`, each point of a cubic `0x03` (a quadratic raised to one,
/// raises it); the last point of a closed figure has `0x80` added, and a closed figure whose last segment is a line back to its start leaves
/// that point out, so the close draws that side. A figure that is only a start is left out.
pub(crate) fn floats(path: impl IntoIterator<Item = PathEl>, m: Affine, unit: Unit) -> Option<Floats> {
    let mut out = Floats::default();
    let origin = m * Point::ZERO;
    let (mut start, mut cur) = (origin, origin);
    // Where the figure being made starts in `out`, whether its start is in, and whether its last segment is a line.
    let (mut first, mut started, mut last_line) = (0usize, false, false);
    let begin = |out: &mut Floats, start: Point, started: &mut bool, first: &mut usize| -> Option<()> {
        if !*started {
            *first = out.pts.len();
            out.pts.push(float_point(start, unit)?);
            out.types.push(POINT_START);
            *started = true;
        }
        Some(())
    };
    for el in path {
        match el {
            PathEl::MoveTo(p) => {
                let q = m * p;
                float_point(q, unit)?;
                (start, cur, started, last_line) = (q, q, false, false);
            }
            PathEl::LineTo(p) => {
                let q = m * p;
                let f = float_point(q, unit)?;
                begin(&mut out, start, &mut started, &mut first)?;
                out.pts.push(f);
                out.types.push(POINT_LINE);
                (cur, last_line) = (q, true);
            }
            PathEl::QuadTo(a, p) => {
                let (qa, qp) = (m * a, m * p);
                let c1 = cur + (qa - cur) * (2.0 / 3.0);
                let c2 = qp + (qa - qp) * (2.0 / 3.0);
                let pts = [float_point(c1, unit)?, float_point(c2, unit)?, float_point(qp, unit)?];
                begin(&mut out, start, &mut started, &mut first)?;
                out.pts.extend_from_slice(&pts);
                out.types.extend_from_slice(&[POINT_BEZIER; 3]);
                (cur, last_line) = (qp, false);
            }
            PathEl::CurveTo(a, b, p) => {
                let (qa, qb, qp) = (m * a, m * b, m * p);
                let pts = [float_point(qa, unit)?, float_point(qb, unit)?, float_point(qp, unit)?];
                begin(&mut out, start, &mut started, &mut first)?;
                out.pts.extend_from_slice(&pts);
                out.types.extend_from_slice(&[POINT_BEZIER; 3]);
                (cur, last_line) = (qp, false);
            }
            PathEl::ClosePath => {
                if started {
                    // A last line back to the start is the close's own side; a figure left with only its start draws nothing.
                    if last_line && cur == start && out.pts.len() > first.saturating_add(1) {
                        out.pts.pop();
                        out.types.pop();
                    }
                    if out.pts.len() <= first.saturating_add(1) {
                        out.pts.truncate(first);
                        out.types.truncate(first);
                    } else if let Some(t) = out.types.last_mut() {
                        *t |= POINT_CLOSE;
                    }
                }
                // What follows a close without a move starts a new figure where this one started.
                (started, cur, last_line) = (false, start, false);
            }
        }
    }
    Some(out)
}

/// Whether `path` through `m` is one figure of straight lines that turns one way, once around: a convex polygon, which both fill rules fill
/// alike, so its EMF+ path is its own. A figure of fewer than three distinct points, or of points on one line, fills nothing by
/// either rule, and counts as one.
pub(crate) fn convex(path: &BezPath, m: Affine) -> bool {
    let mut pts: Vec<Point> = Vec::new();
    // Whether the figure has a segment, and whether it has ended (a close, or a start after its segments).
    let (mut segs, mut ended) = (false, false);
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                if segs {
                    ended = true;
                } else {
                    pts.clear();
                    pts.push(m * p);
                }
            }
            PathEl::LineTo(p) => {
                if ended {
                    return false;
                }
                if pts.is_empty() {
                    pts.push(m * Point::ZERO);
                }
                segs = true;
                pts.push(m * p);
            }
            PathEl::QuadTo(..) | PathEl::CurveTo(..) => return false,
            PathEl::ClosePath => ended |= segs,
        }
    }
    pts.dedup();
    while pts.len() > 1 && pts.first() == pts.last() {
        pts.pop();
    }
    let n = pts.len();
    if n < 3 {
        return true;
    }
    let (mut left, mut right, mut turned) = (false, false, 0.0f64);
    for i in 0..n {
        let (Some(a), Some(b), Some(c)) = (pts.get(i), pts.get((i + 1) % n), pts.get((i + 2) % n)) else {
            return false;
        };
        let (e1, e2) = (*b - *a, *c - *b);
        let cross = e1.cross(e2);
        let tolerance = 1.0e-12 * e1.hypot() * e2.hypot();
        if cross > tolerance {
            left = true;
        } else if cross < -tolerance {
            right = true;
        }
        turned += cross.atan2(e1.dot(e2));
    }
    if left && right {
        return false;
    }
    // On one line it fills nothing; otherwise once around, not a star that winds twice.
    !(left || right) || ((turned.abs() - std::f64::consts::TAU).abs() < 1.0e-6)
}

/// `path` taken through `m` (to twips), a copy.
pub(crate) fn in_twips(path: &BezPath, m: Affine) -> BezPath {
    if m == Affine::IDENTITY { path.clone() } else { m * path.clone() }
}

/// Writes `path` through `m` as a path bracket. The caller has planned it, so every coordinate is in range.
pub(crate) fn write(out: &mut Out, path: impl IntoIterator<Item = PathEl>, m: Affine) {
    out.simple(ty::BEGINPATH, &[]);
    let mut w = Writer { out, cur: [0, 0], curves: false, run: Vec::with_capacity(MAX_LINE_POINTS) };
    walk(path, m, &mut |s| w.step(s));
    w.flush();
    w.out.simple(ty::ENDPATH, &[]);
}

/// The figures of a line's outline (steps 4 and the fixed bytes), or why there are none.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Outline {
    /// The figures, each at least 3 points in whole twips, as [`fixed`] leaves them. Empty when the outline covers nothing.
    Figures(Vec<Vec<[i32; 2]>>),
    /// A point lies past [`MAX_TWIPS`] or is not a number: the line is left out.
    OutOfRange,
    /// More points than `cap` came of flattening it: the picture is refused in the words of the points cap.
    TooMany,
}

/// `area` (twips, closed figures) flattened to straight segments within `tolerance` (kurbo's `flatten`) and rounded to whole twips, then in
/// fixed bytes ([`fixed`]). At most `cap` points are kept as they come; past it the answer is [`Outline::TooMany`].
pub(crate) fn outline(area: &BezPath, tolerance: f64, cap: u64) -> Outline {
    flattened(area, tolerance, cap).0
}

/// [`outline`], and how many steps (points and closes) flattening gave.
fn flattened(area: &BezPath, tolerance: f64, cap: u64) -> (Outline, u64) {
    let mut figures: Vec<Vec<[i32; 2]>> = Vec::new();
    let mut cur: Vec<[i32; 2]> = Vec::new();
    let mut count = 0u64;
    let mut steps = 0u64;
    let mut failed: Option<Outline> = None;
    // Flattening is asked for no element past the one that failed: `kurbo::flatten` takes them one at a time and subdivides each as it comes.
    let stopped = std::cell::Cell::new(false);
    kurbo::flatten(area.iter().take_while(|_| !stopped.get()), tolerance, |el| {
        steps = steps.saturating_add(1);
        if failed.is_some() {
            return;
        }
        let p = match el {
            PathEl::MoveTo(p) => {
                if !cur.is_empty() {
                    figures.push(std::mem::take(&mut cur));
                }
                p
            }
            PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => p,
            PathEl::ClosePath => {
                if !cur.is_empty() {
                    figures.push(std::mem::take(&mut cur));
                }
                return;
            }
        };
        let Some(r) = rounded(p) else {
            failed = Some(Outline::OutOfRange);
            stopped.set(true);
            return;
        };
        count = count.saturating_add(1);
        if count > cap {
            failed = Some(Outline::TooMany);
            stopped.set(true);
            return;
        }
        cur.push(r);
    });
    if let Some(why) = failed {
        return (why, steps);
    }
    if !cur.is_empty() {
        figures.push(cur);
    }
    (Outline::Figures(fixed(figures)), steps)
}

/// Twice the signed area of a figure of whole twips (the shoelace sum): positive when it runs clockwise on the page, y down.
pub(crate) fn area2(f: &[[i32; 2]]) -> i128 {
    let n = f.len();
    let mut sum = 0i128;
    for (i, a) in f.iter().enumerate() {
        let b = f.get((i + 1) % n.max(1)).copied().unwrap_or(*a);
        sum += i128::from(a[0]) * i128::from(b[1]) - i128::from(b[0]) * i128::from(a[1]);
    }
    sum
}

/// Whether `b` lies on the straight line through `a` and `c`, exactly.
fn collinear(a: [i32; 2], b: [i32; 2], c: [i32; 2]) -> bool {
    let (dx1, dy1) = (i128::from(b[0]) - i128::from(a[0]), i128::from(b[1]) - i128::from(a[1]));
    let (dx2, dy2) = (i128::from(c[0]) - i128::from(b[0]), i128::from(c[1]) - i128::from(b[1]));
    dx1 * dy2 == dy1 * dx2
}

/// A closed figure with every point equal to the one before it (round the figure) dropped, and every point on the line through its two
/// neighbours dropped, until none is left to drop; empty when fewer than 3 points are left.
pub(crate) fn reduced(pts: &[[i32; 2]]) -> Vec<[i32; 2]> {
    let mut out: Vec<[i32; 2]> = Vec::with_capacity(pts.len());
    for &p in pts {
        loop {
            if out.last() == Some(&p) {
                break;
            }
            match out.len().checked_sub(2).and_then(|k| out.get(k..)) {
                Some([a, b]) if collinear(*a, *b, p) => {
                    out.pop();
                }
                _ => {
                    out.push(p);
                    break;
                }
            }
        }
    }
    // The seam: the last point against the first, and the first against its two neighbours.
    let mut first = 0usize;
    loop {
        let live = out.get(first..).unwrap_or_default();
        let (&[a, b, _, ..], &[.., y, z]) = (live, live) else {
            return Vec::new();
        };
        if z == a || collinear(y, z, a) {
            out.pop();
        } else if collinear(z, a, b) {
            first += 1;
        } else {
            break;
        }
    }
    out.drain(..first);
    out
}

/// The point of least y, and of least x among those: where a figure starts.
fn least(f: &[[i32; 2]]) -> usize {
    let mut at = 0usize;
    for (i, p) in f.iter().enumerate() {
        if let Some(q) = f.get(at)
            && (p[1], p[0]) < (q[1], q[0])
        {
            at = i;
        }
    }
    at
}

/// The order of figures: by their first points, y then x, then by their points.
fn by_first(a: &[[i32; 2]], b: &[[i32; 2]]) -> std::cmp::Ordering {
    let key = |f: &[[i32; 2]]| f.first().map(|p| (p[1], p[0]));
    key(a).cmp(&key(b)).then_with(|| a.cmp(b))
}

/// The fixed bytes of an outline: each figure [`reduced`] (one left with fewer than 3 points dropped) and started at its point of
/// least y, then x; every figure reversed (its start kept first) when the figure of the largest area runs counterclockwise on the page, so
/// outer edges run clockwise and holes counterclockwise, which changes the area neither fill rule fills; the figures in the order of their
/// first points.
pub(crate) fn fixed(figures: Vec<Vec<[i32; 2]>>) -> Vec<Vec<[i32; 2]>> {
    let mut out: Vec<Vec<[i32; 2]>> = figures
        .iter()
        .map(|f| reduced(f.as_slice()))
        .filter(|f| f.len() >= 3)
        .map(|mut f| {
            let at = least(&f);
            f.rotate_left(at);
            f
        })
        .collect();
    out.shared_sort_by(|a, b| by_first(a, b));
    let mut largest: Option<(i128, i128)> = None;
    for f in &out {
        let a = area2(f);
        if largest.is_none_or(|(m, _)| a.abs() > m) {
            largest = Some((a.abs(), a));
        }
    }
    if largest.is_some_and(|(_, a)| a < 0) {
        for f in &mut out {
            if let Some(rest) = f.get_mut(1..) {
                rest.reverse();
            }
        }
        out.shared_sort_by(|a, b| by_first(a, b));
    }
    out
}

/// The figures of an outline as a path in twips: each a start, its lines and a close.
pub(crate) fn of_figures(figures: &[Vec<[i32; 2]>]) -> BezPath {
    let mut p = BezPath::new();
    for f in figures {
        for (i, q) in f.iter().enumerate() {
            let q = Point::new(f64::from(q[0]), f64::from(q[1]));
            if i == 0 {
                p.move_to(q);
            } else {
                p.line_to(q);
            }
        }
        p.close_path();
    }
    p
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn steps(path: &BezPath) -> Vec<Step> {
        let mut v = Vec::new();
        assert!(walk(path.iter(), Affine::IDENTITY, &mut |s| v.push(s)));
        v
    }

    #[test]
    fn a_lone_start_is_left_out_and_a_close_then_a_line_starts_again() {
        let mut p = BezPath::new();
        p.move_to((1.0, 1.0));
        p.move_to((2.0, 2.0));
        p.line_to((3.0, 2.0));
        p.close_path();
        p.line_to((2.0, 5.0));
        p.move_to((9.0, 9.0));
        p.close_path();
        assert_eq!(
            steps(&p),
            vec![Step::Start([2, 2]), Step::Line([3, 2]), Step::Close, Step::Start([2, 2]), Step::Line([2, 5])],
            "the first start and the last figure have no segment"
        );
    }

    #[test]
    fn a_quadratic_is_raised_to_a_cubic_and_halves_round_away_from_zero() {
        let mut p = BezPath::new();
        p.move_to((144.0, 1296.0));
        p.quad_to((720.0, 144.0), (1296.0, 1296.0));
        p.line_to((-2.5, 2.5));
        assert_eq!(steps(&p), vec![Step::Start([144, 1296]), Step::Cubic([528, 528], [912, 528], [1296, 1296]), Step::Line([-3, 3])]);
    }

    #[test]
    fn floats_are_pixels_with_their_types_and_the_close_flag() {
        // The rectangle: four points, the last closing the figure.
        let mut p = BezPath::new();
        p.move_to((360.0, 1080.0));
        p.line_to((2520.0, 1080.0));
        p.line_to((2520.0, 360.0));
        p.line_to((360.0, 360.0));
        p.close_path();
        let f = floats(p.iter(), Affine::IDENTITY, Unit::Px).unwrap();
        assert_eq!(f.pts, vec![[24.0, 72.0], [168.0, 72.0], [168.0, 24.0], [24.0, 24.0]]);
        assert_eq!(f.types, vec![0x00, 0x01, 0x01, 0x81]);
        // A last line back to the start is left out: the close draws it.
        p.truncate(4);
        p.line_to((360.0, 1080.0));
        p.close_path();
        assert_eq!(floats(p.iter(), Affine::IDENTITY, Unit::Px).unwrap(), f);
        // A quadratic is raised to its cubic; a lone start and a figure of a line back to itself closed draw nothing.
        let mut q = BezPath::new();
        q.move_to((0.0, 0.0));
        q.move_to((144.0, 1296.0));
        q.quad_to((720.0, 144.0), (1296.0, 1296.0));
        q.move_to((15.0, 15.0));
        q.line_to((15.0, 15.0));
        q.close_path();
        let g = floats(q.iter(), Affine::IDENTITY, Unit::Px).unwrap();
        assert_eq!(g.pts, vec![[9.6, 86.4], [35.2, 35.2], [60.8, 35.2], [86.4, 86.4]]);
        assert_eq!(g.types, vec![0x00, 0x03, 0x03, 0x03]);
        // Out of range, as the plan leaves it out.
        let mut r = BezPath::new();
        r.move_to((0.0, 0.0));
        r.line_to((2.0e9, 0.0));
        assert_eq!(floats(r.iter(), Affine::IDENTITY, Unit::Px), None);
    }

    #[test]
    fn convex_polygons_are_one_figure_of_lines_turning_one_way_once() {
        let poly = |pts: &[(f64, f64)], close: bool| {
            let mut p = BezPath::new();
            for (i, q) in pts.iter().enumerate() {
                if i == 0 { p.move_to(*q) } else { p.line_to(*q) }
            }
            if close {
                p.close_path();
            }
            p
        };
        let id = Affine::IDENTITY;
        assert!(convex(&poly(&[(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (0.0, 2.0)], true), id), "a rectangle");
        assert!(convex(&poly(&[(0.0, 0.0), (4.0, 0.0), (2.0, 3.0), (0.0, 0.0)], true), id), "a triangle closed by a last line");
        assert!(convex(&poly(&[(0.0, 0.0), (2.0, 0.0), (4.0, 0.0), (4.0, 2.0)], false), id), "points on a side count");
        assert!(!convex(&poly(&[(0.0, 0.0), (4.0, 0.0), (1.0, 1.0), (0.0, 4.0)], true), id), "a dent");
        // A five-pointed star: turns one way, twice around.
        let star: Vec<(f64, f64)> = (0..5)
            .map(|i| {
                let a = f64::from(i * 2) * std::f64::consts::TAU / 5.0;
                (a.cos(), a.sin())
            })
            .collect();
        assert!(!convex(&poly(&star, true), id), "a star");
        let mut two = poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)], true);
        two.move_to((5.0, 5.0));
        two.line_to((6.0, 5.0));
        two.line_to((6.0, 6.0));
        assert!(!convex(&two, id), "two figures");
        let mut curve = BezPath::new();
        curve.move_to((0.0, 0.0));
        curve.quad_to((1.0, 1.0), (2.0, 0.0));
        assert!(!convex(&curve, id), "a curve");
        assert!(convex(&poly(&[(0.0, 0.0), (1.0, 1.0), (2.0, 2.0)], true), id), "on one line: fills nothing");
    }

    #[test]
    fn repeated_and_collinear_points_are_dropped_round_the_figure() {
        // A rectangle with a repeated point, a point on a side, a spike, and its start on a side.
        let f = [[5, 0], [10, 0], [10, 0], [10, 5], [10, 8], [12, 8], [10, 8], [10, 10], [0, 10], [0, 0], [3, 0]];
        assert_eq!(reduced(&f), vec![[10, 0], [10, 10], [0, 10], [0, 0]]);
        assert_eq!(reduced(&[[0, 0], [5, 5], [9, 9]]), Vec::<[i32; 2]>::new(), "on one line: nothing");
        assert_eq!(reduced(&[[0, 0], [5, 5], [0, 0]]), Vec::<[i32; 2]>::new());
        assert_eq!(reduced(&[[0, 0], [4, 0], [4, 4], [0, 0]]), vec![[0, 0], [4, 0], [4, 4]], "the start repeated at the end");
    }

    #[test]
    fn fixed_bytes_start_at_the_least_point_wind_the_largest_clockwise_and_sort_by_first_points() {
        // The outline as a stroker might give it: the hole first, wound clockwise, the outer edge counterclockwise from another corner.
        let hole = vec![[2510, 1070], [370, 1070], [370, 370], [2510, 370]];
        let outer = vec![[2530, 1090], [2530, 350], [350, 350], [350, 1090]];
        let got = fixed(vec![hole, outer]);
        assert_eq!(got, vec![vec![[350, 350], [2530, 350], [2530, 1090], [350, 1090]], vec![[370, 370], [370, 1070], [2510, 1070], [2510, 370]]]);
        assert!(area2(&got[0]) > 0 && area2(&got[1]) < 0);
        // Already clockwise: left as it is.
        assert_eq!(fixed(got.clone()), got);
        // Two figures with the same first point go by their points.
        let a = vec![[0, 0], [4, 0], [4, 4]];
        let b = vec![[0, 0], [2, 0], [2, -0], [0, 2]];
        let got = fixed(vec![a.clone(), b]);
        assert_eq!(got[0], vec![[0, 0], [2, 0], [0, 2]]);
        assert_eq!(got[1], a);
    }

    #[test]
    fn an_outline_is_flattened_rounded_and_capped() {
        let mut p = BezPath::new();
        p.move_to((0.4, 0.4));
        p.line_to((10.4, 0.4));
        p.line_to((10.4, 10.6));
        p.line_to((0.4, 10.6));
        p.close_path();
        assert_eq!(outline(&p, 0.25, 100), Outline::Figures(vec![vec![[0, 0], [10, 0], [10, 11], [0, 11]]]));
        assert_eq!(outline(&p, 0.25, 3), Outline::TooMany);
        let mut far = BezPath::new();
        far.move_to((0.0, 0.0));
        far.line_to((2.0e9, 0.0));
        far.line_to((0.0, 5.0));
        far.close_path();
        assert_eq!(outline(&far, 0.25, 100), Outline::OutOfRange);
        // A circle of radius 10 within a quarter of a twip: an inscribed polygon of about 14 sides, rounded to whole twips, its area within
        // 5 % of the disc's (the 14-gon's own is 3.3 % less).
        let c = kurbo::Circle::new((50.0, 50.0), 10.0);
        let Outline::Figures(f) = outline(&kurbo::Shape::to_path(&c, 0.01), 0.25, 1_000) else { panic!("figures") };
        let area = area2(&f[0]) as f64 / 2.0;
        assert!((area.abs() - std::f64::consts::PI * 100.0).abs() < 0.05 * std::f64::consts::PI * 100.0, "{area}");
        assert!(area > 0.0, "clockwise");
    }

    #[test]
    fn flattening_stops_at_the_cap_and_not_after_the_last_curve() {
        // A hundred large circles: some 140 points each, 14,000 in all.
        let mut many = BezPath::new();
        for n in 0..100 {
            let circle = kurbo::Circle::new((f64::from(n) * 3_000.0, 0.0), 1_000.0);
            many.extend(kurbo::Shape::to_path(&circle, 0.1));
        }
        let (whole, all) = flattened(&many, 0.25, u64::MAX);
        assert!(matches!(whole, Outline::Figures(_)));
        assert!(all > 5_000, "{all}");
        let (cut, steps) = flattened(&many, 0.25, 3);
        assert_eq!(cut, Outline::TooMany);
        assert!(steps < 100, "no more than the curve under way: {steps} of {all}");
        // The same for a point out of range: nothing after it is flattened.
        let mut far = BezPath::new();
        far.move_to((2.0e9, 0.0));
        far.extend(many);
        let (out, steps) = flattened(&far, 0.25, u64::MAX);
        assert_eq!(out, Outline::OutOfRange);
        assert!(steps < 100, "{steps}");
    }

    #[test]
    fn a_path_out_of_range_is_left_out() {
        let mut p = BezPath::new();
        p.move_to((0.0, 0.0));
        p.line_to((2.0e9, 0.0));
        assert_eq!(plan(p.iter(), Affine::IDENTITY), None);
        let mut q = BezPath::new();
        q.move_to((0.0, f64::NAN));
        q.line_to((1.0, 0.0));
        assert_eq!(plan(q.iter(), Affine::IDENTITY), None);
    }
}

#[cfg(kani)]
mod kani_k10;
