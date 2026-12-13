//! The sketch generator: a pure function from a path in a shape's own
//! frame to a wobbled path and the number of points it moved.
//!
//! The wobble is made **in the shape's frame**, before zoom, page transform or any output's units, and from the cells, the seed and the
//! path alone, so the window at any zoom, every export and every thread count draw the same curves. No clock, thread or
//! machine takes part. Nothing here reads a cell or draws: the frame clamps the cells ([`Cells::clamped`]), picks the seed
//! ([`seed_for`]) and hands over the two paths (`Frame::sketch_of` in `effects.rs`).
//!
//! **What is sketched.** Each element of the path is a segment: a line, a curve, and the line that closes a subpath when it
//! has one to draw. Segments are numbered from 0 in path order. A segment gets `n` points (`SketchAmount`) at even steps along its length;
//! each moves along the segment's left normal by a random share of the change times the step; the segment is then drawn as a uniform
//! Catmull-Rom curve through its start, the moved points and its end. The ends never move and leave the way the true segment does, so a
//! corner keeps its place and its angle.
//!
//! **Left as it is,** and given no points: a segment shorter than [`MIN_SEGMENT_IN`] on paper, one of no length or of a length that is
//! not a finite number, and every segment of a path whose amount or change is 0.
//!
//! **Caps.** A shape moves at most [`MAX_POINTS`] points, stroke path and fill outline together: a path that needs more than
//! what is left is refused ([`TooManyPoints`]) before any point is made, and counting stops at the first segment over.

use diacraft_doc::splitmix64;
use kurbo::{BezPath, CubicBez, ParamCurve, ParamCurveArclen, ParamCurveDeriv, PathEl, Point, Vec2};

/// Most points a sketch moves in one shape.
pub(crate) const MAX_POINTS: usize = 2_000;
/// A segment shorter than this on paper, in inches, gets no points.
pub(crate) const MIN_SEGMENT_IN: f64 = 0.05;
/// The most points one segment gets.
const MAX_AMOUNT: f64 = 25.0;
/// What an amount that is not a number draws as.
const AMOUNT_OF_NO_NUMBER: u8 = 5;
/// The most the line widens, in inches: 50 pt.
const MAX_LINE_WEIGHT_IN: f64 = 50.0 / 72.0;
/// How precisely a curve is measured, as a share of its control polygon's length. Relative, so that a drawing of huge or tiny
/// coordinates is measured in the same number of steps as any other.
const ARC_ACCURACY: f64 = 1.0e-9;

/// The sketch cells of a shape as a drawing uses them, clamped. The file keeps what it holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Cells {
    /// `SketchAmount`: the points of each segment, 0 to 25.
    pub amount: u8,
    /// `SketchLineChange`: how far the stroke's points move, 0 to 1 of the step between them.
    pub line_change: f64,
    /// `SketchFillChange`: the same for the fill outline.
    pub fill_change: f64,
    /// `SketchLineWeight`: what the line widens by, 0 to 50 pt, in drawing units as the cell holds it (the page's scale brings it to paper).
    pub line_weight: f64,
    /// `SketchSeed`: its whole part, modulo 65,536. [`seed_for`] says what the generator takes.
    pub seed: u16,
}

impl Cells {
    /// The cells clamped from the numbers the sheet holds. A value that is not a finite number (an error value among them) draws as 5 for
    /// the amount and 0 for the rest.
    pub(crate) fn clamped(amount: f64, line_change: f64, fill_change: f64, line_weight: f64, seed: f64) -> Cells {
        let held = |v: f64, most: f64| if v.is_finite() { v.clamp(0.0, most) } else { 0.0 };
        Cells {
            amount: if amount.is_finite() { amount.round().clamp(0.0, MAX_AMOUNT) as u8 } else { AMOUNT_OF_NO_NUMBER },
            line_change: held(line_change, 1.0),
            fill_change: held(fill_change, 1.0),
            line_weight: held(line_weight, MAX_LINE_WEIGHT_IN),
            seed: if seed.is_finite() { seed.trunc().rem_euclid(65_536.0) as u16 } else { 0 },
        }
    }
}

/// Which of a shape's two paths is sketched: each wobbles on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Channel {
    /// The line (channel 0), by `SketchLineChange`.
    Stroke,
    /// The fill outline (channel 1), by `SketchFillChange`.
    Fill,
}

impl Channel {
    fn number(self) -> u64 {
        match self {
            Channel::Stroke => 0,
            Channel::Fill => 1,
        }
    }
}

/// The seed E the generator takes (Seed): `SketchSeed` mixed with the shape's ID, whoever holds the cell (the shape itself, its
/// master, a style or the default). So equal shapes that take one seed from a style or hold the same one themselves, and a copy and its
/// source, which keeps the seed and takes a new ID, each wobble their own way. No cell is written: only the drawing reads the mix.
pub(crate) fn seed_for(cell: u16, shape_id: u32) -> u32 {
    // The top 32 bits of the mix: the shift leaves nothing a `u32` cannot hold.
    (splitmix64(seed_key(cell, shape_id)) >> 32) as u32
}

/// What [`seed_for`] mixes: the cell's seed above the shape's ID, each whole, so that no two pairs share a key (`kani_proofs.rs`).
pub(crate) fn seed_key(cell: u16, shape_id: u32) -> u64 {
    (u64::from(cell) << 32) | u64::from(shape_id)
}

/// The share s in [-1, 1) of point `point` (from 1) of segment `segment` (from 0) on `channel` (Random shares).
pub(crate) fn share(seed: u32, channel: Channel, segment: u64, point: u64) -> f64 {
    let key = (u64::from(seed) << 32).wrapping_add(channel.number() << 31).wrapping_add(segment.wrapping_mul(32)).wrapping_add(point);
    // 53 bits, so the number is exact in an f64.
    2.0 * ((splitmix64(key) >> 11) as f64) / ((1_u64 << 53) as f64) - 1.0
}

/// What wobbles one shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Sketcher {
    pub cells: Cells,
    /// E of ([`seed_for`]).
    pub seed: u32,
    /// Paper inches in one unit of the shape's frame (the page's scale): only the shortest segments are judged by it.
    pub paper_per_unit: f64,
}

/// A path wobbled, and how many points were moved to make it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Sketched {
    pub path: BezPath,
    pub points: usize,
}

/// A path that needs more points than the shape has left: it is not sketched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TooManyPoints;

/// One segment of a path: the element that draws it, and where it runs.
struct Segment {
    el: PathEl,
    from: Point,
    to: Point,
    /// The line a `ClosePath` draws back to the start of its subpath.
    closing: bool,
}

/// A segment measured and found long enough to sketch.
enum Measured {
    Line { from: Point, to: Point, length: f64 },
    Curve { curve: CubicBez, length: f64, accuracy: f64 },
}

/// What a path is walked as: its elements in order, each with the segment it draws, if it draws one.
fn walk(path: &BezPath) -> impl Iterator<Item = (PathEl, Option<Segment>)> + '_ {
    let (mut start, mut last) = (Point::ZERO, Point::ZERO);
    path.elements().iter().map(move |&el| {
        let from = last;
        let segment = |to: Point, closing: bool| Some(Segment { el, from, to, closing });
        let drawn = match el {
            PathEl::MoveTo(p) => {
                start = p;
                last = p;
                None
            }
            PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => {
                last = p;
                segment(p, false)
            }
            // A subpath already back on its start has no closing line.
            PathEl::ClosePath => {
                last = start;
                if from == start { None } else { segment(start, true) }
            }
        };
        (el, drawn)
    })
}

impl Sketcher {
    fn change(&self, channel: Channel) -> f64 {
        match channel {
            Channel::Stroke => self.cells.line_change,
            Channel::Fill => self.cells.fill_change,
        }
    }

    /// Whether `channel` moves anything at all.
    fn moves(&self, channel: Channel) -> bool {
        self.cells.amount > 0 && self.change(channel) > 0.0
    }

    /// The segment's length, if it gets points: finite, above nought and at least [`MIN_SEGMENT_IN`] on paper.
    fn long_enough(&self, length: f64) -> bool {
        // A scale that is not a positive number leaves every comparison false.
        length.is_finite() && length > 0.0 && length * self.paper_per_unit >= MIN_SEGMENT_IN
    }

    fn measure(&self, segment: &Segment) -> Option<Measured> {
        let Segment { el, from, to, .. } = *segment;
        let curve = match el {
            PathEl::QuadTo(c, _) => kurbo::QuadBez::new(from, c, to).raise(),
            PathEl::CurveTo(a, b, _) => CubicBez::new(from, a, b, to),
            PathEl::MoveTo(_) | PathEl::LineTo(_) | PathEl::ClosePath => {
                let length = from.distance(to);
                return self.long_enough(length).then_some(Measured::Line { from, to, length });
            }
        };
        // No curve is longer than its control polygon, so a short or unmeasurable one is known before it is measured.
        let polygon = curve.p0.distance(curve.p1) + curve.p1.distance(curve.p2) + curve.p2.distance(curve.p3);
        if !self.long_enough(polygon) {
            return None;
        }
        let accuracy = polygon * ARC_ACCURACY;
        let length = curve.arclen(accuracy);
        self.long_enough(length).then_some(Measured::Curve { curve, length, accuracy })
    }

    /// How many points [`Sketcher::sketch`] would move on `path`, found without making any, so that a frame can charge them as work first.
    ///
    /// # Errors
    ///
    /// [`TooManyPoints`] when that is more than `allowed`: what the shape has left of [`MAX_POINTS`].
    pub(crate) fn count_points(&self, path: &BezPath, channel: Channel, allowed: usize) -> Result<usize, TooManyPoints> {
        if !self.moves(channel) {
            return Ok(0);
        }
        let n = usize::from(self.cells.amount);
        walk(path)
            .filter_map(|(_, segment)| segment)
            .filter(|segment| self.measure(segment).is_some())
            .try_fold(0_usize, |total, _| total.checked_add(n).filter(|&total| total <= allowed.min(MAX_POINTS)).ok_or(TooManyPoints))
    }

    /// `path`, a path in the shape's frame, wobbled on `channel`. A segment that gets no points keeps its element as it is, and a closed
    /// subpath stays closed.
    ///
    /// # Errors
    ///
    /// [`TooManyPoints`] when the path needs more than `allowed` points; nothing is made.
    pub(crate) fn sketch(&self, path: &BezPath, channel: Channel, allowed: usize) -> Result<Sketched, TooManyPoints> {
        let points = self.count_points(path, channel, allowed)?;
        if points == 0 {
            return Ok(Sketched { path: path.clone(), points });
        }
        let mut out = BezPath::new();
        let mut number = 0_u64;
        for (el, segment) in walk(path) {
            let Some(segment) = segment else {
                out.push(el);
                continue;
            };
            match self.measure(&segment) {
                Some(measured) => {
                    self.wobble(&measured, channel, number, &mut out);
                    // The closing line is drawn by its points; the subpath is still closed, so its ends join.
                    if segment.closing {
                        out.push(PathEl::ClosePath);
                    }
                }
                None => out.push(el),
            }
            number = number.wrapping_add(1);
        }
        Ok(Sketched { path: out, points })
    }

    /// Draws segment `number` as cubics through its moved points.
    fn wobble(&self, segment: &Measured, channel: Channel, number: u64, out: &mut BezPath) {
        let n = u32::from(self.cells.amount);
        let (from, to, length) = match *segment {
            Measured::Line { from, to, length } => (from, to, length),
            Measured::Curve { curve, length, .. } => (curve.p0, curve.p3, length),
        };
        let step = length / f64::from(n + 1);
        let reach = self.change(channel) * step;
        let mut through = Vec::with_capacity(usize::from(self.cells.amount) + 2);
        through.push(from);
        for i in 1..=n {
            let (on, tangent) = segment.at(step * f64::from(i));
            let left = Vec2::new(-tangent.y, tangent.x);
            through.push(on + left * (share(self.seed, channel, number, u64::from(i)) * reach));
        }
        through.push(to);
        // Uniform Catmull-Rom: the tangent at a point is half the way from the one before it to the one after; at the two ends it is the
        // true segment's own, a step long.
        let (first, last) = segment.end_tangents();
        let tangent = |i: usize| -> Vec2 {
            match (i.checked_sub(1).and_then(|before| through.get(before)), through.get(i + 1)) {
                (Some(before), Some(after)) => (*after - *before) * 0.5,
                (None, _) => first * step,
                (Some(_), None) => last * step,
            }
        };
        for (i, pair) in through.windows(2).enumerate() {
            if let [a, b] = *pair {
                out.curve_to(a + tangent(i) / 3.0, b - tangent(i + 1) / 3.0, b);
            }
        }
    }
}

impl Measured {
    /// The point at `along` the segment's length and the way the segment runs there, a unit long.
    fn at(&self, along: f64) -> (Point, Vec2) {
        match *self {
            Measured::Line { from, to, length } => (from.lerp(to, along / length), (to - from) / length),
            Measured::Curve { curve, accuracy, .. } => {
                let t = curve.inv_arclen(along, accuracy);
                (curve.eval(t), direction_at(&curve, t))
            }
        }
    }

    /// The way the segment leaves its start and comes into its end, each a unit long.
    fn end_tangents(&self) -> (Vec2, Vec2) {
        match *self {
            Measured::Line { from, to, length } => ((to - from) / length, (to - from) / length),
            Measured::Curve { curve: c, .. } => (
                // A control point that sits on its end says nothing: the next one does.
                first_direction(&[c.p1 - c.p0, c.p2 - c.p0, c.p3 - c.p0]),
                first_direction(&[c.p3 - c.p2, c.p3 - c.p1, c.p3 - c.p0]),
            ),
        }
    }
}

/// The way a curve runs at `t`, a unit long. At a cusp, where it stands still, the way it turns, and failing that its chord.
fn direction_at(curve: &CubicBez, t: f64) -> Vec2 {
    let speed = curve.deriv();
    first_direction(&[speed.eval(t).to_vec2(), speed.deriv().eval(t).to_vec2(), curve.p3 - curve.p0])
}

/// The first of `ways` that points anywhere, a unit long; nought when none does, which leaves a point where it is.
fn first_direction(ways: &[Vec2]) -> Vec2 {
    let longest = ways.iter().map(|w| w.hypot()).fold(0.0, f64::max);
    ways.iter()
        .map(|w| (*w, w.hypot()))
        .find(|&(_, length)| length.is_finite() && length > longest * 1.0e-12)
        .map_or(Vec2::ZERO, |(w, length)| w / length)
}

#[cfg(test)]
mod tests;
