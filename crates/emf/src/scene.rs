//! What lies under a see-through fill (owner ruling, option (c); as amended): the scene the writer has drawn, in
//! drawing order, so that a see-through fill is written as opaque pieces, each its colour mixed over what lies under it, and not as a clipped
//! `EMR_ALPHABLEND`, which some programs drop.
//!
//! **Layers.** Each opaque fill, line and picture the writer draws is kept as a layer: its area in twips, what it shows (a colour, an opaque
//! gradient, or a picture) and the clips it was drawn under. A line's area is its outline, made only when a see-through fill first comes over
//! it, and a layer's clips are laid on it then too, so a picture with no see-through fill pays only for the copies. Text is kept apart: it
//! has no area to cut, and is drawn again over a see-through fill instead.
//!
//! **Covers** (*Text a cover hides*). A layer the walk itself drew opaque (not a piece of a see-through fill, not a picture) is a
//! cover of every run of text written before it. A run whose letters the covers after it hold together cannot show: it is not drawn again
//! over a later see-through fill. Each piece of a run has a band that must be held ([`Written::bands`]).
//!
//! **Cutting.** A see-through fill is cut from the top layer down: its part over a layer is one piece, and what is left goes on down. What is
//! left at the bottom lies over nothing, and is mixed over white (a page's paper is its bottom layer, so over a page it is mixed over the
//! paper). The pieces do not overlap, and together they are the fill. The work is the path library's booleans (`craft-pathops`), within caps
//! ([`crate::limits`]): the pieces of one fill, the booleans of one picture and the elements they read, and the elements of one boolean.
//! Past a cap, or when the library refuses, the fill is its stopgap: one piece, its colour over white.

use std::sync::Arc;

use craft_pathops::{BoolOp, FillRule, Limits, try_boolean, with_limits};
use diacraft_color::Rgba;
use diacraft_render::{Gradient, GradientStop};
use kurbo::{BezPath, PathEl, Point, Rect, Shape as _, Stroke, StrokeOpts};

use crate::limits::{MAX_CUT_ELEMENTS, MAX_CUT_WORK, MAX_CUTS, MAX_PIECES, MAX_REDRAWN_RUNS, MAX_SCENE_ELEMENTS, MAX_SCENE_VISITS};
use crate::num::over;
use crate::text::Written;

/// How finely a line's outline follows its curves, in twips (the tolerance).
const OUTLINE_TOLERANCE: f64 = 0.25;

/// How closely the path library refits the pieces it makes, in twips: a hundred-and-fiftieth of a pixel.
pub(crate) const PRECISION: f64 = 0.1;

/// A piece of less area than this, in square twips (a 225th of a pixel), is left out: no program would show it.
const MIN_AREA: f64 = 1.0;

/// The sweep one boolean may take, in the library's nanoseconds of sweep (about 4 ms), and the places where segments cross that it pays for:
/// 3.5 microseconds each, the library's README's figure.
const SWEEP_WORK: usize = 1 << 22;
const CROSSING_NS: usize = 3_500;

/// The most elements a line's outline may be guessed to have before it is made: more, and the fill over it is its stopgap.
const OUTLINE_GUESS_PER_ELEMENT: usize = 8;

/// A clip in force: its path in twips, its rule and its box.
pub(crate) struct ClipArea {
    path: BezPath,
    even_odd: bool,
    bbox: Rect,
}

impl ClipArea {
    pub(crate) fn new(path: BezPath, even_odd: bool) -> ClipArea {
        let bbox = path.bounding_box();
        ClipArea { path, even_odd, bbox }
    }
}

/// What a layer shows.
#[derive(Clone, Debug)]
pub(crate) enum Under {
    /// An opaque colour.
    Solid(Rgba),
    /// An opaque gradient, and its own space to twips.
    Gradient(Arc<Gradient>, kurbo::Affine),
    /// A picture: there is no one colour to mix over.
    Picture,
}

/// A layer's shape as drawn, in twips.
enum Shape {
    /// A fill: its path and whether by odd crossings.
    Fill(BezPath, bool),
    /// A line: its path and its stroke (width and dashes in twips). Its area is the stroke's outline.
    Line(BezPath, Stroke),
}

/// The area a layer covers, once made.
enum Area {
    NotYet(Shape),
    Made(BezPath, FillRule),
    /// Nothing: its clips leave nothing of it, or its outline is empty.
    Nothing,
    /// Its making was refused (a cap or the path library): it is not empty, and asking again is refused too.
    Failed,
}

struct Layer {
    area: Area,
    under: Under,
    clips: Vec<Arc<ClipArea>>,
    bbox: Rect,
}

/// A run of text as written, kept to be drawn again over a see-through fill, and what tells whether covers hide it.
struct TextLayer {
    written: Arc<Written>,
    bbox: Rect,
    clips: Vec<Arc<ClipArea>>,
    /// Each piece's band, its corners in twips.
    bands: Vec<[Point; 4]>,
    /// How many covers were kept before the run: those after them are its covers.
    first_cover: usize,
    /// How many covers had been kept when it was last found not covered: with no new one the answer is the same.
    tested: usize,
    /// Covered, and so for good: no cover is ever taken away.
    hidden: bool,
}

/// The booleans a picture has spent, and the layers and runs of text its see-through fills have looked at.
#[derive(Default)]
struct Budget {
    cuts: u32,
    work: u64,
    visits: u64,
}

/// Why a fill is not cut: a cap, or a refusal of the path library. The fill is then its stopgap.
#[derive(Debug)]
pub(crate) struct NotCut;

impl Budget {
    /// Whether a see-through fill may still look at a layer or a run of text, and the look counted.
    fn visit(&mut self) -> bool {
        self.visits = self.visits.saturating_add(1);
        self.visits <= MAX_SCENE_VISITS
    }

    /// Whether anything is left to cut with: booleans, their work, and looks.
    fn spent(&self) -> bool {
        self.cuts >= MAX_CUTS || self.work >= MAX_CUT_WORK || self.visits >= MAX_SCENE_VISITS
    }

    /// `a` (by `ar`) `op` `b` (by `br`), within the caps: a path whose contours fill the same by either rule.
    fn op(&mut self, a: &BezPath, ar: FillRule, b: &BezPath, br: FillRule, op: BoolOp) -> Result<BezPath, NotCut> {
        let n = a.elements().len().saturating_add(b.elements().len());
        if self.cuts >= MAX_CUTS || n > MAX_CUT_ELEMENTS || self.work.saturating_add(n as u64) > MAX_CUT_WORK {
            return Err(NotCut);
        }
        self.cuts += 1;
        self.work = self.work.saturating_add(n as u64);
        with_limits(path_limits(), || try_boolean(a, ar, b, br, op, PRECISION)).map_err(|_| NotCut)
    }
}

/// The path library's limits for one boolean of the writer: the elements of [`MAX_CUT_ELEMENTS`] and their outlines, and about 4 ms of sweep
/// (the caps of the see-through cut, and the unions).
pub(crate) fn path_limits() -> Limits {
    let mut limits = Limits::default();
    limits.elements = MAX_CUT_ELEMENTS.saturating_mul(4);
    limits.sweep_work = SWEEP_WORK;
    limits.real_crossings = limits.real_crossings.min(SWEEP_WORK / CROSSING_NS);
    limits
}

fn rule(even_odd: bool) -> FillRule {
    if even_odd { FillRule::EvenOdd } else { FillRule::NonZero }
}

/// The area a path the library made fills: its contours are simple and wind one way for an outside and the other for a hole.
fn area_of(p: &BezPath) -> f64 {
    let a = p.area().abs();
    if a.is_finite() { a } else { 0.0 }
}

fn overlap(a: Rect, b: Rect) -> bool {
    a.x0 < b.x1 && b.x0 < a.x1 && a.y0 < b.y1 && b.y0 < a.y1
}

fn finite(r: Rect) -> bool {
    r.x0.is_finite() && r.y0.is_finite() && r.x1.is_finite() && r.y1.is_finite()
}

/// The rectangle a path is, when it is one figure of four straight sides upright on the axes (a page's paper, a rectangle shape).
fn rectangle(p: &BezPath) -> Option<Rect> {
    let mut points: Vec<Point> = Vec::with_capacity(5);
    for (i, el) in p.elements().iter().enumerate() {
        match *el {
            PathEl::MoveTo(q) if i == 0 => points.push(q),
            PathEl::LineTo(q) if i > 0 => points.push(q),
            PathEl::ClosePath if i + 1 == p.elements().len() => {}
            _ => return None,
        }
        if points.len() > 5 {
            return None;
        }
    }
    if points.len() == 5 && points.first() == points.last() {
        points.pop();
    }
    let [a, b, c, d] = <[Point; 4]>::try_from(points).ok()?;
    let upright = |p: Point, q: Point| (p.x == q.x) != (p.y == q.y);
    if !(upright(a, b) && upright(b, c) && upright(c, d) && upright(d, a)) {
        return None;
    }
    let r = Rect::from_points(a, c);
    (r.width() > 0.0 && r.height() > 0.0 && Rect::from_points(b, d) == r).then_some(r)
}

fn contains(outer: Rect, inner: Rect) -> bool {
    outer.x0 <= inner.x0 && inner.x1 <= outer.x1 && outer.y0 <= inner.y0 && inner.y1 <= outer.y1
}

/// A run's band as a closed path of four straight sides.
fn band_path(band: &[Point; 4]) -> BezPath {
    let [a, b, c, d] = *band;
    let mut p = BezPath::new();
    p.move_to(a);
    p.line_to(b);
    p.line_to(c);
    p.line_to(d);
    p.close_path();
    p
}

/// Whether the covers `over` (indices into `layers`, bottom first) hold `band` together. They are taken from it from the top one down, by the
/// cut's difference, until less than [`MIN_AREA`] is left. Each cover looked at is a look, each difference a boolean of the picture's
/// budget. A cap spent or a refusal of the path library answers no: the run is then drawn again.
fn band_covered(band: &[Point; 4], layers: &mut [Layer], over: &[usize], budget: &mut Budget) -> bool {
    let mut left = band_path(band);
    let mut left_box = left.bounding_box();
    if !finite(left_box) {
        return false;
    }
    for &i in over.iter().rev() {
        if !budget.visit() {
            return false;
        }
        let Some(layer) = layers.get_mut(i) else {
            return false;
        };
        if !overlap(layer.bbox, left_box) {
            continue;
        }
        let (area, area_rule) = match layer.area(budget) {
            Ok(Some(area)) => area,
            Ok(None) => continue,
            Err(NotCut) => return false,
        };
        // A rectangle that holds all that is left takes it whole, with no boolean.
        if rectangle(area).is_some_and(|r| contains(r, left_box)) {
            return true;
        }
        let Ok(rest) = budget.op(&left, FillRule::NonZero, area, area_rule, BoolOp::Difference) else {
            return false;
        };
        if area_of(&rest) < MIN_AREA {
            return true;
        }
        left_box = rest.bounding_box();
        left = rest;
    }
    false
}

impl TextLayer {
    /// Whether the covers kept after the run was written hold every one of its bands, so that it cannot show (*Text a cover
    /// hides*). A run found covered stays hidden; one found not covered is tested again only once a cover has been kept since.
    fn covered(&mut self, layers: &mut [Layer], covers: &[usize], budget: &mut Budget) -> bool {
        if self.tested >= covers.len() {
            return false;
        }
        self.tested = covers.len();
        let Some(over) = covers.get(self.first_cover..) else {
            return false;
        };
        self.hidden = self.bands.iter().all(|band| band_covered(band, layers, over, budget));
        self.hidden
    }
}

/// At least as many elements as `stroke` makes of `path` when it is dashed: two for each mark of each period along the control polygons,
/// and a period more for each figure.
fn dashes_guess(path: &BezPath, stroke: &Stroke) -> f64 {
    let period: f64 = stroke.dash_pattern.iter().sum();
    if stroke.dash_pattern.is_empty() || !(period.is_finite() && period > 0.0) {
        return path.elements().len() as f64;
    }
    let (mut len, mut figures) = (0.0f64, 0.0f64);
    let (mut cur, mut start) = (Point::ZERO, Point::ZERO);
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                (cur, start) = (p, p);
                figures += 1.0;
            }
            PathEl::LineTo(p) => {
                len += cur.distance(p);
                cur = p;
            }
            PathEl::QuadTo(a, p) => {
                len += cur.distance(a) + a.distance(p);
                cur = p;
            }
            PathEl::CurveTo(a, b, p) => {
                len += cur.distance(a) + a.distance(b) + b.distance(p);
                cur = p;
            }
            PathEl::ClosePath => {
                len += cur.distance(start);
                cur = start;
            }
        }
    }
    let n = 2.0 * stroke.dash_pattern.len() as f64 * (len / period + figures);
    if n.is_finite() { n } else { f64::INFINITY }
}

impl Layer {
    /// The area the layer covers, made the first time it is asked (a line's outline, then its clips laid on it), or `None` when it covers
    /// nothing.
    fn area(&mut self, budget: &mut Budget) -> Result<Option<(&BezPath, FillRule)>, NotCut> {
        if let Area::NotYet(_) = &self.area {
            let Area::NotYet(shape) = std::mem::replace(&mut self.area, Area::Failed) else {
                return Err(NotCut);
            };
            self.area = Layer::make(shape, &self.clips, budget)?;
        }
        match &self.area {
            Area::Made(p, r) => Ok(Some((p, *r))),
            Area::Failed => Err(NotCut),
            _ => Ok(None),
        }
    }

    fn make(shape: Shape, clips: &[Arc<ClipArea>], budget: &mut Budget) -> Result<Area, NotCut> {
        let (mut path, mut fill_rule) = match shape {
            Shape::Fill(p, even_odd) => (p, rule(even_odd)),
            Shape::Line(p, stroke) => {
                let guess = dashes_guess(&p, &stroke) * OUTLINE_GUESS_PER_ELEMENT as f64;
                if guess > MAX_CUT_ELEMENTS as f64 {
                    return Err(NotCut);
                }
                // A quarter of a twip, or a ten-millionth of the line's extent, so that the work stays bounded.
                let b = p.bounding_box();
                let extent = b.width().max(b.height()) + stroke.width;
                let tolerance = OUTLINE_TOLERANCE.max(extent * 1.0e-7);
                if !tolerance.is_finite() {
                    return Err(NotCut);
                }
                (kurbo::stroke(p.iter(), &stroke, &StrokeOpts::default(), tolerance), FillRule::NonZero)
            }
        };
        for clip in clips {
            path = budget.op(&path, fill_rule, &clip.path, rule(clip.even_odd), BoolOp::Intersect)?;
            fill_rule = FillRule::NonZero;
            if area_of(&path) < MIN_AREA {
                return Ok(Area::Nothing);
            }
        }
        if path.elements().is_empty() {
            return Ok(Area::Nothing);
        }
        Ok(Area::Made(path, fill_rule))
    }
}

/// A piece of a see-through fill: its path in twips (`None` is the whole fill, as it came), and what lies under it (`None` is nothing).
pub(crate) struct Piece {
    pub(crate) path: Option<BezPath>,
    pub(crate) under: Option<Under>,
}

/// The scene. See the module documentation.
#[derive(Default)]
pub(crate) struct Scene {
    layers: Vec<Layer>,
    /// The layers that are covers, by their index in `layers`, in drawing order.
    covers: Vec<usize>,
    texts: Vec<TextLayer>,
    /// The clips in force, in step with the file's: `None` for one that leaves nothing or was refused.
    clips: Vec<Option<Arc<ClipArea>>>,
    elements: usize,
    /// More was drawn than the scene keeps: later see-through fills are their stopgaps.
    lost: bool,
    /// While above 0 nothing drawn is kept: the bands of an opaque gradient, which is kept whole.
    paused: u32,
    /// While above 0 what is kept is a see-through fill's pieces, which are no covers.
    pieces: u32,
    budget: Budget,
    redrawn: u32,
}

impl Scene {
    pub(crate) fn push_clip(&mut self, clip: Option<ClipArea>) {
        self.clips.push(clip.map(Arc::new));
    }

    pub(crate) fn pop_clip(&mut self) {
        self.clips.pop();
    }

    pub(crate) fn pause(&mut self) {
        self.paused = self.paused.saturating_add(1);
    }

    pub(crate) fn resume(&mut self) {
        self.paused = self.paused.saturating_sub(1);
    }

    /// What is kept from now is a see-through fill's pieces: the text under it was drawn again over it and still shows, so they cover none.
    pub(crate) fn begin_pieces(&mut self) {
        self.pieces = self.pieces.saturating_add(1);
    }

    pub(crate) fn end_pieces(&mut self) {
        self.pieces = self.pieces.saturating_sub(1);
    }

    /// The clips in force, and their boxes' common part (`None` when it is empty: nothing drawn now can show).
    fn in_force(&self) -> (Vec<Arc<ClipArea>>, Option<Rect>) {
        let clips: Vec<Arc<ClipArea>> = self.clips.iter().flatten().cloned().collect();
        let mut window = Rect::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::INFINITY);
        for c in &clips {
            window = window.intersect(c.bbox);
            if !(window.width() > 0.0 && window.height() > 0.0) {
                return (clips, None);
            }
        }
        (clips, Some(window))
    }

    /// Whether what is drawn now is kept, and the room for `n` more elements: past [`MAX_SCENE_ELEMENTS`] the scene is lost.
    fn room(&mut self, n: usize) -> bool {
        if self.lost || self.paused > 0 {
            return false;
        }
        self.elements = self.elements.saturating_add(n);
        if self.elements > MAX_SCENE_ELEMENTS {
            self.lost = true;
            self.layers = Vec::new();
            self.covers = Vec::new();
            self.texts = Vec::new();
            return false;
        }
        true
    }

    fn keep(&mut self, area: Area, bbox: Rect, under: Under, n: usize) {
        if !finite(bbox) || !self.room(n) {
            return;
        }
        let (clips, window) = self.in_force();
        let Some(window) = window else {
            return;
        };
        let bbox = bbox.intersect(window);
        if bbox.width() > 0.0 && bbox.height() > 0.0 {
            // A picture may have see-through pixels, so it covers nothing.
            if self.pieces == 0 && !matches!(under, Under::Picture) {
                self.covers.push(self.layers.len());
            }
            self.layers.push(Layer { area, under, clips, bbox });
        }
    }

    /// An opaque fill drawn: `path` in twips.
    pub(crate) fn fill(&mut self, path: BezPath, even_odd: bool, under: Under) {
        let (bbox, n) = (path.bounding_box(), path.elements().len());
        self.keep(Area::NotYet(Shape::Fill(path, even_odd)), bbox, under, n);
    }

    /// An opaque line drawn: `path` and `stroke` in twips.
    pub(crate) fn line(&mut self, path: BezPath, stroke: Stroke, color: Rgba) {
        // The outline lies within half the width of the path, or a mitre's length past a corner.
        let reach = stroke.width * 0.5 * stroke.miter_limit.max(1.0) + 1.0;
        let bbox = path.bounding_box().inflate(reach, reach);
        let n = path.elements().len();
        self.keep(Area::NotYet(Shape::Line(path, stroke)), bbox, Under::Solid(color), n);
    }

    /// A run of text drawn, with its box in twips.
    pub(crate) fn text(&mut self, written: Written, bbox: Rect) {
        if !finite(bbox) || !self.room(written.units()) {
            return;
        }
        let (clips, window) = self.in_force();
        if window.is_some_and(|w| overlap(w, bbox)) {
            let bands = written.bands();
            let kept = self.covers.len();
            self.texts.push(TextLayer { written: Arc::new(written), bbox, clips, bands, first_cover: kept, tested: kept, hidden: false });
        }
    }

    /// The pieces of the see-through fill `f` (twips, by odd crossings when `even_odd`), top layer first and what lies over nothing last; or
    /// [`NotCut`], when a cap or the path library refuses, and the fill is its stopgap.
    pub(crate) fn cut(&mut self, f: &BezPath, even_odd: bool) -> Result<Vec<Piece>, NotCut> {
        if self.lost || self.budget.spent() {
            return Err(NotCut);
        }
        let mut rem_box = f.bounding_box();
        if !finite(rem_box) {
            return Err(NotCut);
        }
        let Scene { layers, budget, .. } = self;
        // What is left of the fill: `None` is the whole fill.
        let mut rem: Option<BezPath> = None;
        let mut out: Vec<Piece> = Vec::new();
        for layer in layers.iter_mut().rev() {
            if !budget.visit() {
                return Err(NotCut);
            }
            if !overlap(layer.bbox, rem_box) {
                continue;
            }
            let under = layer.under.clone();
            let Some((area, area_rule)) = layer.area(budget)? else {
                continue;
            };
            // A rectangle that holds all that is left takes it whole, with no boolean.
            if rectangle(area).is_some_and(|r| contains(r, rem_box)) {
                out.push(Piece { path: rem.take(), under: Some(under) });
                return Ok(out);
            }
            let (cur, cur_rule) = match &rem {
                None => (f, rule(even_odd)),
                Some(p) => (p, FillRule::NonZero),
            };
            let piece = budget.op(cur, cur_rule, area, area_rule, BoolOp::Intersect)?;
            if area_of(&piece) < MIN_AREA {
                continue;
            }
            let left = budget.op(cur, cur_rule, area, area_rule, BoolOp::Difference)?;
            out.push(Piece { path: Some(piece), under: Some(under) });
            if out.len() >= MAX_PIECES {
                return Err(NotCut);
            }
            if area_of(&left) < MIN_AREA {
                return Ok(out);
            }
            rem_box = left.bounding_box();
            rem = Some(left);
        }
        out.push(Piece { path: rem, under: None });
        Ok(out)
    }

    /// The runs of text drawn before now that may lie under `f` (twips), each drawn under clips all still in force and hidden by no cover; at
    /// most what the picture has left of [`MAX_REDRAWN_RUNS`], and none once the picture's looks ([`MAX_SCENE_VISITS`]) are spent. A cap
    /// spent while a run is tested for covers leaves it to be drawn again. A hidden run does not count as drawn again.
    pub(crate) fn texts_under(&mut self, f: &BezPath) -> Vec<Arc<Written>> {
        if self.lost || self.texts.is_empty() {
            return Vec::new();
        }
        let fbox = f.bounding_box();
        let Scene { layers, covers, texts, budget, clips, redrawn, .. } = self;
        let now: Vec<&Arc<ClipArea>> = clips.iter().flatten().collect();
        // First every run the fill meets, so that what the tests for covers spend takes none of them away.
        let mut met: Vec<&mut TextLayer> = Vec::new();
        for t in texts.iter_mut() {
            if *redrawn >= MAX_REDRAWN_RUNS || !budget.visit() {
                return Vec::new();
            }
            let kept = t.clips.len() <= now.len() && t.clips.iter().zip(&now).all(|(a, b)| Arc::ptr_eq(a, b));
            if !t.hidden && kept && overlap(t.bbox, fbox) {
                met.push(t);
            }
        }
        let mut out = Vec::new();
        for t in met {
            if t.covered(layers, covers, budget) {
                continue;
            }
            if *redrawn >= MAX_REDRAWN_RUNS {
                break;
            }
            out.push(Arc::clone(&t.written));
            *redrawn += 1;
        }
        out
    }
}

/// `g` (opaque) with `c` laid over each of its stops: what a see-through colour over an opaque gradient shows, exactly, since mixing is a
/// straight line in each channel.
pub(crate) fn over_gradient(c: Rgba, g: &Gradient) -> Gradient {
    Gradient { kind: g.kind, stops: g.stops.iter().map(|s| GradientStop { offset: s.offset, color: over(c, s.color) }).collect() }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn square(x0: f64, y0: f64, x1: f64, y1: f64) -> BezPath {
        let mut p = BezPath::new();
        p.move_to((x0, y0));
        p.line_to((x1, y0));
        p.line_to((x1, y1));
        p.line_to((x0, y1));
        p.close_path();
        p
    }

    #[test]
    fn an_upright_rectangle_is_known_and_others_are_not() {
        assert_eq!(rectangle(&square(1.0, 2.0, 5.0, 7.0)), Some(Rect::new(1.0, 2.0, 5.0, 7.0)));
        let mut back = square(1.0, 2.0, 5.0, 7.0);
        back.pop();
        back.line_to((1.0, 2.0));
        back.close_path();
        assert_eq!(rectangle(&back), Some(Rect::new(1.0, 2.0, 5.0, 7.0)), "a fifth point back at the start");
        let mut tilted = BezPath::new();
        tilted.move_to((0.0, 0.0));
        tilted.line_to((2.0, 1.0));
        tilted.line_to((1.0, 3.0));
        tilted.line_to((-1.0, 2.0));
        tilted.close_path();
        assert_eq!(rectangle(&tilted), None);
        let mut two = square(0.0, 0.0, 1.0, 1.0);
        two.extend(square(2.0, 2.0, 3.0, 3.0));
        assert_eq!(rectangle(&two), None, "two figures");
        let mut flat = BezPath::new();
        flat.move_to((0.0, 0.0));
        flat.line_to((1.0, 0.0));
        flat.line_to((2.0, 0.0));
        flat.line_to((3.0, 0.0));
        flat.close_path();
        assert_eq!(rectangle(&flat), None);
    }

    #[test]
    fn a_fill_is_cut_over_the_layers_top_first() {
        let mut s = Scene::default();
        s.fill(square(0.0, 0.0, 100.0, 100.0), false, Under::Solid(Rgba::WHITE));
        s.fill(square(50.0, 0.0, 150.0, 100.0), false, Under::Solid(Rgba { r: 1, g: 2, b: 3, a: 255 }));
        let pieces = s.cut(&square(25.0, 25.0, 175.0, 75.0), false).unwrap();
        let boxes: Vec<(Rect, bool)> =
            pieces.iter().map(|p| (p.path.as_ref().unwrap().bounding_box(), matches!(p.under, Some(Under::Solid(c)) if c.r == 1))).collect();
        assert_eq!(boxes.len(), 3);
        assert_eq!(boxes[0], (Rect::new(50.0, 25.0, 150.0, 75.0), true));
        assert_eq!(boxes[1], (Rect::new(25.0, 25.0, 50.0, 75.0), false));
        assert_eq!(boxes[2], (Rect::new(150.0, 25.0, 175.0, 75.0), false));
        assert!(pieces[2].under.is_none());
        assert_eq!(s.budget.cuts, 4);
    }

    #[test]
    fn a_layer_under_a_clip_covers_only_what_the_clip_lets_through() {
        let mut s = Scene::default();
        s.push_clip(Some(ClipArea::new(square(0.0, 0.0, 40.0, 100.0), true)));
        s.fill(square(0.0, 0.0, 100.0, 100.0), false, Under::Solid(Rgba::WHITE));
        s.pop_clip();
        let pieces = s.cut(&square(20.0, 20.0, 80.0, 80.0), false).unwrap();
        assert_eq!(pieces.len(), 2);
        assert_eq!(pieces[0].path.as_ref().unwrap().bounding_box(), Rect::new(20.0, 20.0, 40.0, 80.0));
        assert!(pieces[1].under.is_none());
    }

    #[test]
    fn a_layer_whose_making_is_refused_is_refused_again() {
        let mut budget = Budget { cuts: MAX_CUTS, ..Budget::default() };
        let clip = Arc::new(ClipArea::new(square(0.0, 0.0, 50.0, 50.0), false));
        let mut layer = Layer {
            area: Area::NotYet(Shape::Fill(square(0.0, 0.0, 100.0, 100.0), false)),
            under: Under::Solid(Rgba::WHITE),
            clips: vec![clip],
            bbox: Rect::new(0.0, 0.0, 100.0, 100.0),
        };
        assert!(layer.area(&mut budget).is_err(), "the making is refused");
        assert!(layer.area(&mut budget).is_err(), "and the refusal is kept, not read as empty");
    }

    #[test]
    fn past_the_scene_s_elements_it_is_lost_and_fills_are_not_cut() {
        let mut s = Scene::default();
        let big = MAX_SCENE_ELEMENTS / 5 + 1;
        for i in 0..6 {
            let x = f64::from(i) * 10.0;
            s.fill(square(x, 0.0, x + 5.0, 5.0), false, Under::Solid(Rgba::WHITE));
            s.elements = s.elements.saturating_add(big);
        }
        assert!(s.lost);
        assert!(s.layers.is_empty());
        assert!(s.cut(&square(0.0, 0.0, 1.0, 1.0), false).is_err());
    }

    #[test]
    fn the_picture_s_looks_at_layers_and_text_are_capped() {
        let mut s = Scene::default();
        s.fill(square(0.0, 0.0, 10.0, 10.0), false, Under::Solid(Rgba::WHITE));
        s.fill(square(20.0, 0.0, 30.0, 10.0), false, Under::Solid(Rgba::WHITE));
        s.budget.visits = MAX_SCENE_VISITS - 1;
        // One look is left, and the fill would need two: it is not cut, and no later fill is.
        assert!(s.cut(&square(40.0, 0.0, 50.0, 10.0), false).is_err());
        assert!(s.cut(&square(40.0, 0.0, 50.0, 10.0), false).is_err());
        let mut fresh = Scene::default();
        fresh.fill(square(0.0, 0.0, 10.0, 10.0), false, Under::Solid(Rgba::WHITE));
        assert_eq!(fresh.cut(&square(40.0, 0.0, 50.0, 10.0), false).map(|p| p.len()).ok(), Some(1));
        assert_eq!(fresh.budget.visits, 1);
    }

    #[test]
    fn the_picture_s_cuts_are_capped() {
        let mut b = Budget { cuts: MAX_CUTS, ..Budget::default() };
        let a = square(0.0, 0.0, 2.0, 2.0);
        assert!(b.op(&a, FillRule::NonZero, &a, FillRule::NonZero, BoolOp::Intersect).is_err());
        let mut b = Budget { work: MAX_CUT_WORK - 5, ..Budget::default() };
        assert!(b.op(&a, FillRule::NonZero, &a, FillRule::NonZero, BoolOp::Intersect).is_err());
        let mut b = Budget::default();
        assert!(b.op(&a, FillRule::NonZero, &square(1.0, 1.0, 3.0, 3.0), FillRule::NonZero, BoolOp::Intersect).is_ok());
        assert_eq!((b.cuts, b.work), (1, 10));
    }

    /// A see-through fill with an edge 1.3e6 twips long that crosses the round cap of a dash under it: the path library's inputs of a cut the
    /// fuzzer reached (`emf_write`, 2026-11-30). The sweep's debug check of the order of that edge and the cap's arc put the edge 1.2e-6 off
    /// itself, from a root its root finder gave 9e-13 short, and panicked; the library caught it and refused the boolean, so in a debug build
    /// the fill was its stopgap. The sweep now polishes that root, and the fill is cut in two: the part over the dash, and the rest.
    #[test]
    fn a_fill_with_a_long_edge_across_a_round_cap_is_cut() {
        const FILL: &str = concat!(
            "M 462.5664078142714,943.5264078142714 L 955.0464078142714,451.0464078142712 L 1295983.0464078144,-1294576.9535921856 ",
            "C 1295992.4096182333,-1294586.3168026048 1296007.5903817667,-1294586.3168026048 1296016.9535921856,-1294576.9535921856 ",
            "C 1296026.3168026048,-1294567.5903817667 1296026.3168026048,-1294552.4096182333 1296016.9535921856,-1294543.0464078144 ",
            "L 496.4735921857287,977.4335921857287 L 479.52000000000004,936.504 L 1418.3999999999996,936.504 C 1431.6415791619427,936.504 ",
            "1442.3759999999997,947.2384208380569 1442.3759999999997,960.48 C 1442.3759999999997,973.7215791619432 1431.6415791619427,984.456 ",
            "1418.3999999999996,984.456 L 479.52000000000004,984.456 C 466.27842083805695,984.456 455.54400000000004,973.7215791619432 ",
            "455.54400000000004,960.48 C 455.54400000000004,947.2384208380569 466.27842083805695,936.504 479.52000000000004,936.504 ",
            "L 1418.3999999999996,936.504 L 1418.3999999999996,984.456 L 479.52000000000004,984.456 C 469.8226132184405,984.456 ",
            "461.08009358704845,978.6144351407138 457.3690643285094,969.6552179743854 C 453.65803506997037,960.6960008080571 ",
            "455.70931986124185,950.3834957673009 462.5664078142714,943.5264078142714 L 1295983.0464078144,-1294576.9535921856 ",
            "L 1296016.9535921856,-1294543.0464078144 L 988.9535921857288,484.95359218572855 L 496.4735921857287,977.4335921857287 ",
            "L 462.5664078142714,943.5264078142714 Z",
        );
        const DASH: &str = concat!(
            "M 2670.6351791592638,-1047.3531014757104 L 2578.994140317487,-955.7120626339339 L 2395.712062633934,-1138.994140317487 ",
            "L 2487.3531014757104,-1230.6351791592638 C 2537.9650496866752,-1281.2471273702283 2620.023230948299,-1281.2471273702283 ",
            "2670.6351791592638,-1230.6351791592638 C 2721.247127370228,-1180.023230948299 2721.247127370228,-1097.9650496866752 ",
            "2670.6351791592638,-1047.3531014757104 L 2670.6351791592638,-1047.3531014757104 Z",
        );
        let mut s = Scene::default();
        s.fill(BezPath::from_svg(DASH).unwrap(), false, Under::Solid(Rgba { r: 1, g: 2, b: 3, a: 255 }));
        let pieces = s.cut(&BezPath::from_svg(FILL).unwrap(), false).expect("the fill is cut, not its stopgap");
        assert_eq!(pieces.len(), 2);
        assert!(matches!(pieces[0].under, Some(Under::Solid(c)) if c.r == 1), "the part over the dash");
        assert!(pieces[1].under.is_none(), "and the rest");
        assert!(pieces.iter().all(|p| p.path.as_ref().is_some_and(|p| area_of(p) > MIN_AREA)));
    }

    /// The run of the text vectors: its band is x 240 to 1013 and y 120 to 600 twips.
    fn a_run(s: &mut Scene) {
        s.text(Written::sample(240, 0, &[([360, 360], &[144, 115, 101, 173])]), Rect::new(0.0, 0.0, 1200.0, 700.0));
    }

    /// A shape from x0 to x1 that holds the band's whole height.
    fn a_shape(s: &mut Scene, x0: f64, x1: f64) {
        s.fill(square(x0, 100.0, x1, 700.0), false, Under::Solid(Rgba::WHITE));
    }

    /// The runs drawn again under a fill over them all.
    fn under_all(s: &mut Scene) -> usize {
        s.texts_under(&square(0.0, 0.0, 2000.0, 2000.0)).len()
    }

    #[test]
    fn a_hidden_run_is_not_drawn_again_and_is_not_counted() {
        let mut s = Scene::default();
        a_run(&mut s);
        a_shape(&mut s, 200.0, 600.0);
        a_shape(&mut s, 600.0, 1100.0);
        assert_eq!(under_all(&mut s), 0);
        // The top shape takes its part by one difference, and the shape below holds what is left with no boolean.
        assert_eq!((s.redrawn, s.budget.cuts), (0, 1));
        // Hidden for good: a later fill looks at the run and at no cover.
        let looks = s.budget.visits;
        assert_eq!(under_all(&mut s), 0);
        assert_eq!(s.budget.visits, looks + 1);
    }

    #[test]
    fn past_a_cap_a_run_is_drawn_again() {
        let two_halves = || {
            let mut s = Scene::default();
            a_run(&mut s);
            a_shape(&mut s, 200.0, 600.0);
            a_shape(&mut s, 600.0, 1100.0);
            s
        };
        // No boolean left.
        let mut s = two_halves();
        s.budget.cuts = MAX_CUTS;
        assert_eq!(under_all(&mut s), 1);
        // One look left: the run is looked at, and the test for covers has none.
        let mut s = two_halves();
        s.budget.visits = MAX_SCENE_VISITS - 1;
        assert_eq!(under_all(&mut s), 1);
    }

    #[test]
    fn past_the_redrawn_cap_the_runs_inside_it_are_drawn_again_in_order() {
        let mut s = Scene::default();
        let colour = |i: u32| Rgba { r: (i & 0xff) as u8, g: ((i >> 8) & 0xff) as u8, b: 0, a: 255 };
        for i in 0..=MAX_REDRAWN_RUNS {
            let mut w = Written::sample(240, 0, &[([360, 360], &[144, 115, 101, 173])]);
            w.color = colour(i);
            s.text(w, Rect::new(0.0, 0.0, 1200.0, 700.0));
        }
        let out = s.texts_under(&square(0.0, 0.0, 2000.0, 2000.0));
        assert_eq!(out.len(), MAX_REDRAWN_RUNS as usize);
        for (i, w) in out.iter().enumerate() {
            assert_eq!(w.color, colour(u32::try_from(i).unwrap()), "run {i}");
        }
        assert_eq!(s.redrawn, MAX_REDRAWN_RUNS);
    }

    #[test]
    fn a_run_found_partly_covered_is_tested_again_only_when_a_cover_is_added() {
        let mut s = Scene::default();
        a_run(&mut s);
        a_shape(&mut s, 600.0, 1100.0);
        assert_eq!(under_all(&mut s), 1);
        assert_eq!(s.budget.cuts, 1);
        assert_eq!(under_all(&mut s), 1);
        assert_eq!(s.budget.cuts, 1, "the same covers, the same answer");
        a_shape(&mut s, 200.0, 600.0);
        assert_eq!(under_all(&mut s), 0);
        assert_eq!(s.redrawn, 2);
    }

    #[test]
    fn a_see_through_fill_s_pieces_and_a_picture_are_no_covers() {
        let mut s = Scene::default();
        a_run(&mut s);
        s.begin_pieces();
        a_shape(&mut s, 0.0, 1100.0);
        s.end_pieces();
        s.fill(square(0.0, 0.0, 1100.0, 700.0), false, Under::Picture);
        assert!(s.covers.is_empty());
        assert_eq!(under_all(&mut s), 1);
        a_shape(&mut s, 0.0, 1100.0);
        assert_eq!(s.covers, vec![2]);
        assert_eq!(under_all(&mut s), 0);
    }

    #[test]
    fn a_colour_over_a_gradient_is_the_gradient_of_its_colour_over_each_stop() {
        let g = Gradient {
            kind: diacraft_render::GradientKind::Radial { center: Point::ZERO, radius: 1.0 },
            stops: vec![GradientStop { offset: 0.0, color: Rgba { r: 0, g: 0, b: 0, a: 255 } }, GradientStop { offset: 0.5, color: Rgba::WHITE }],
        };
        let o = over_gradient(Rgba { r: 0, g: 192, b: 0, a: 128 }, &g);
        assert_eq!(o.kind, g.kind);
        assert_eq!(o.stops[0], GradientStop { offset: 0.0, color: Rgba { r: 0, g: 96, b: 0, a: 255 } });
        assert_eq!(o.stops[1], GradientStop { offset: 0.5, color: Rgba { r: 127, g: 223, b: 127, a: 255 } });
    }
}
