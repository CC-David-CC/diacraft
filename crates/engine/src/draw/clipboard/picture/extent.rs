//! The box of what a drawing paints: a target that draws nothing and keeps the box of every fill, stroke, picture and blur, cut to the clips in force
//! The walk of a page paints onto it as onto any target, so the box is of what the pictures show.
//!
//! **The cut.** A painted box is cut to each clip in force by the clip's own outline, not by its bounding box: under one clip what is left is the box of the
//! part of the painted box that lies inside the outline, so ink a triangle clips away does not widen the picture. Clips inside one another cut in turn, the
//! innermost first, each the box of what the one before it left and not the region itself: more can be kept than lies inside all of them, even where two
//! of them do not meet at all. A clip of more than [`MAX_CLIP_POINTS`] points is cut by its bounding box alone. Both can only make the picture larger.

use std::sync::Arc;

use diacraft_render::{Layer, Paint, Pixmap, Target};
use kurbo::{Affine, BezPath, PathEl, Point, Rect, Shape as _, Stroke, StrokeOpts};

use super::PICTURE_PPI;

/// Half the side of the target, in pixels: the target lies this far either way from the page's lower-left corner, within the coordinates the renderer takes
/// (past 40,000 inches at 96 pixels to the inch, which a picture refuses).
const HALF: f64 = 4_000_000.0;
/// The closeness, in inches, of the outline of a stroke to the stroke itself.
const TOLERANCE: f64 = 0.001;
/// The room for rounding at a pixel's edge.
const EDGE: f64 = 1.0e-6;
/// The room, in pixels, either side of a box cut by a clip's outline.
const HAIR: f64 = 1.0e-8;
/// The closeness, in pixels, of the straight pieces a clip's curves are taken as: within the pixel of margin of a picture.
const CLIP_FLATNESS: f64 = 0.5;
/// The most points of one clip's outline that cut a box: past it the clip's bounding box alone does.
const MAX_CLIP_POINTS: usize = 1_024;

#[derive(Default)]
pub(super) struct Extent {
    /// The box of what is painted, in the target's pixels.
    ink: Option<Rect>,
    /// The clips in force, each with what the ones before it leave; `None` for a clip that leaves nothing.
    clips: Vec<Option<Clip>>,
    /// The clips, masked layers and transforms in force, innermost last.
    open: Vec<Open>,
    /// The transforms in force together, paper inches to paper inches; `None` for none.
    moved: Option<Affine>,
}

/// One thing in force.
enum Open {
    /// A clip, the last of [`Extent::clips`].
    Clip,
    /// The mask of a masked layer: what was painted before it, and the layer's area in the target's pixels.
    Mask { before: Option<Rect>, area: Rect },
    /// The layer's content.
    Content { before: Option<Rect>, area: Rect },
    /// A transform: the transforms in force before it.
    Moved { before: Option<Affine> },
    /// A blur: what was painted before it, and its deviation in paper inches.
    Blur { before: Option<Rect>, sigma: f64 },
}

/// One clip in force.
struct Clip {
    /// The box that it and the clips before it leave.
    bounds: Rect,
    /// Its outline's subpaths, in the target's pixels; none where its bounding box alone cuts.
    outline: Vec<Vec<Point>>,
}

/// What lies in both boxes, if anything does.
fn within(a: Rect, b: Rect) -> Option<Rect> {
    let meet = a.x0 <= b.x1 && b.x0 <= a.x1 && a.y0 <= b.y1 && b.y0 <= a.y1;
    meet.then(|| a.intersect(b))
}

/// The subpaths of `path` as points, or none when it holds more than [`MAX_CLIP_POINTS`].
fn outline_of(path: &BezPath) -> Vec<Vec<Point>> {
    let (subpaths, past) = subpaths_of(path);
    if past { Vec::new() } else { subpaths }
}

/// What [`outline_of`] reads of `path`, and whether it holds more than [`MAX_CLIP_POINTS`] points.
fn subpaths_of(path: &BezPath) -> (Vec<Vec<Point>>, bool) {
    let mut subpaths: Vec<Vec<Point>> = Vec::new();
    let (mut points, mut past) = (0_usize, false);
    kurbo::flatten(path.elements().iter().copied(), CLIP_FLATNESS, |el| {
        let (p, starts) = match el {
            PathEl::MoveTo(p) => (p, true),
            PathEl::LineTo(p) => (p, false),
            _ => return,
        };
        points = points.saturating_add(1);
        past = past || points > MAX_CLIP_POINTS;
        // Past the cap nothing more is held, not even an empty subpath: a path of moves alone would add one for each.
        if past {
            return;
        }
        if starts {
            subpaths.push(Vec::new());
        }
        if let Some(subpath) = subpaths.last_mut() {
            subpath.push(p);
        }
    });
    (subpaths, past)
}

/// The part of the polygon `points` on the inner side of one edge of a box: `side` is how far inside that edge a point is (negative outside).
fn cut_side(points: &[Point], side: impl Fn(Point) -> f64) -> Vec<Point> {
    let mut out = Vec::with_capacity(points.len().saturating_add(4));
    let Some(last) = points.last() else { return out };
    let mut a = *last;
    for &b in points {
        let (da, db) = (side(a), side(b));
        if (da >= 0.0) != (db >= 0.0) {
            out.push(a.lerp(b, da / (da - db)));
        }
        if db >= 0.0 {
            out.push(b);
        }
        a = b;
    }
    out
}

/// The box of the part of `px` that lies inside the outline of a clip (Sutherland and Hodgman: the box is convex), if any part does.
fn inside(outline: &[Vec<Point>], px: Rect) -> Option<Rect> {
    // A hairline's box has no height or no width: it is cut with a room either side of it, far under the room for rounding at a pixel's edge.
    let window = px.inflate(HAIR, HAIR);
    let mut found: Option<Rect> = None;
    for subpath in outline {
        let mut points = cut_side(subpath, |p| p.x - window.x0);
        points = cut_side(&points, |p| window.x1 - p.x);
        points = cut_side(&points, |p| p.y - window.y0);
        points = cut_side(&points, |p| window.y1 - p.y);
        let Some(first) = points.first() else { continue };
        let part = points.iter().skip(1).fold(Rect::from_points(*first, *first), |r, p| r.union_pt(*p));
        if let Some(part) = within(part, px) {
            found = Some(found.map_or(part, |f| f.union(part)));
        }
    }
    found
}

/// Whether `paint` leaves a mark.
fn visible(paint: &Paint) -> bool {
    match paint {
        Paint::Solid(c) => c.a > 0,
        Paint::Gradient(g) => g.stops.iter().any(|s| s.color.a > 0),
    }
}

impl Extent {
    pub(super) fn new() -> Extent {
        Extent::default()
    }

    fn add(&mut self, px: Rect) {
        if ![px.x0, px.y0, px.x1, px.y1].iter().all(|c| c.is_finite()) {
            return;
        }
        let cut = match self.clips.last() {
            None => Some(px),
            Some(None) => None,
            Some(Some(clip)) => {
                // Each clip's outline cuts the box of what the ones inside it have left (the module doc, "The cut").
                let mut cut = within(px, clip.bounds);
                for clip in self.clips.iter().rev().flatten().filter(|c| !c.outline.is_empty()) {
                    cut = cut.and_then(|box_| inside(&clip.outline, box_));
                }
                cut
            }
        };
        if let Some(cut) = cut {
            self.ink = Some(self.ink.map_or(cut, |ink| ink.union(cut)));
        }
    }

    /// Closes the blur that began over `before`: what was painted in it reaches three deviations farther, where it has faded.
    fn close_blur(&mut self, before: Option<Rect>, sigma: f64) {
        let layer = std::mem::replace(&mut self.ink, before);
        let reach = 3.0 * sigma.abs() * PICTURE_PPI;
        if let Some(layer) = layer
            && reach.is_finite()
        {
            self.add(layer.inflate(reach, reach));
        }
    }

    /// The box of `path`, in paper inches, in the target's pixels.
    fn pixels(&self, path: &BezPath) -> Rect {
        self.to_px().transform_rect_bbox(path.bounding_box())
    }

    /// The box in whole pixels from the page's corner, x to the right and y down (negative above it): `[left, top, right, bottom]`, a pixel of margin on each
    /// side. `None` when nothing was painted.
    pub(super) fn whole_pixels(&self) -> Option<[f64; 4]> {
        let ink = self.ink?;
        Some([
            (ink.x0 - HALF + EDGE).floor() - 1.0,
            (ink.y0 - HALF + EDGE).floor() - 1.0,
            (ink.x1 - HALF - EDGE).ceil() + 1.0,
            (ink.y1 - HALF - EDGE).ceil() + 1.0,
        ])
    }
}

impl Target for Extent {
    fn to_px(&self) -> Affine {
        let page = Affine::new([PICTURE_PPI, 0.0, 0.0, -PICTURE_PPI, HALF, HALF]);
        self.moved.map_or(page, |moved| page * moved)
    }

    fn size(&self) -> (f64, f64) {
        (2.0 * HALF, 2.0 * HALF)
    }

    fn fill(&mut self, path: &BezPath, paint: &Paint, _even_odd: bool) {
        if visible(paint) && !path.is_empty() {
            let px = self.pixels(path);
            self.add(px);
        }
    }

    fn fill_with_paint_transform(&mut self, path: &BezPath, paint: &Paint, even_odd: bool, _paint_transform: Affine) {
        self.fill(path, paint, even_odd);
    }

    fn stroke(&mut self, path: &BezPath, stroke: &Stroke, paint: &Paint) {
        if !visible(paint) || path.is_empty() {
            return;
        }
        if !(stroke.width.is_finite() && stroke.width > 0.0) {
            let px = self.pixels(path);
            self.add(px);
            return;
        }
        // The whole line, dashed or not: a dash never reaches past it.
        let mut solid = stroke.clone();
        solid.dash_pattern.clear();
        let outline = kurbo::stroke(path.elements().iter().copied(), &solid, &StrokeOpts::default(), TOLERANCE);
        let px = self.pixels(&outline);
        self.add(px);
    }

    fn blurred<F: FnOnce(&mut Self)>(&mut self, sigma: f64, draw: F) {
        self.push_blur(sigma);
        draw(self);
        self.pop_blur();
    }

    fn push_blur(&mut self, sigma: f64) {
        self.open.push(Open::Blur { before: self.ink.take(), sigma });
    }

    fn pop_blur(&mut self) {
        if let Some(&Open::Blur { before, sigma }) = self.open.last() {
            self.open.pop();
            self.close_blur(before, sigma);
        }
    }

    fn push_clip(&mut self, path: &BezPath) {
        let px = self.pixels(path);
        let bounds = match self.clips.last() {
            None => Some(px),
            Some(None) => None,
            Some(Some(outer)) => within(px, outer.bounds),
        };
        let to_px = self.to_px();
        self.clips.push(bounds.map(|bounds| Clip { bounds, outline: outline_of(&(to_px * path.clone())) }));
        self.open.push(Open::Clip);
    }

    fn pop_clip(&mut self) {
        if matches!(self.open.last(), Some(Open::Clip)) {
            self.open.pop();
            self.clips.pop();
        }
    }

    fn image(&mut self, image: &Arc<Pixmap>, place: Affine) {
        let size = Rect::new(0.0, 0.0, f64::from(image.width()), f64::from(image.height()));
        let px = (self.to_px() * place).transform_rect_bbox(size);
        self.add(px);
    }

    fn mark(&self) -> usize {
        self.open.len()
    }

    fn rewind(&mut self, mark: usize) {
        while self.open.len() > mark {
            match self.open.pop() {
                Some(Open::Clip) => {
                    self.clips.pop();
                }
                // A layer cut short is dropped whole, as the raster drops it; a blur cut short shows what it holds.
                Some(Open::Mask { before, .. } | Open::Content { before, .. }) => self.ink = before,
                Some(Open::Blur { before, sigma }) => self.close_blur(before, sigma),
                Some(Open::Moved { before }) => self.moved = before,
                None => break,
            }
        }
    }

    fn can_mask(&self) -> bool {
        true
    }

    /// What is painted in a mask is not seen, so it is set aside until the mask is done.
    fn push_mask(&mut self, layer: &Layer) {
        let area = self.to_px().transform_rect_bbox(layer.area);
        self.open.push(Open::Mask { before: self.ink.take(), area });
    }

    fn mask_content(&mut self) {
        if let Some(&Open::Mask { before, area }) = self.open.last() {
            self.open.pop();
            self.ink = None;
            self.open.push(Open::Content { before, area });
        }
    }

    /// The content shows no farther than the layer's area: a reflection's mirrored copy is the whole shape, of which only the top shows.
    fn pop_mask(&mut self) {
        if let Some(&Open::Content { before, area }) = self.open.last() {
            self.open.pop();
            let shown = self.ink.and_then(|ink| within(ink, area));
            self.ink = match (before, shown) {
                (Some(a), Some(b)) => Some(a.union(b)),
                (a, b) => a.or(b),
            };
        }
    }

    fn push_transform(&mut self, transform: Affine) {
        self.open.push(Open::Moved { before: self.moved });
        self.moved = Some(self.moved.map_or(transform, |moved| moved * transform));
    }

    fn pop_transform(&mut self) {
        if let Some(&Open::Moved { before }) = self.open.last() {
            self.open.pop();
            self.moved = before;
        }
    }

    /// A layer is only measured: nothing is held for it.
    fn layer_pixels(&self, _layer: &Layer) -> Option<u64> {
        Some(0)
    }

    /// Nothing is held for a blur: it is only measured.
    fn blur_layer_pixels(&self, _paper: Rect, _spread_px: f64) -> u64 {
        0
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use diacraft_color::Rgba;
    use kurbo::Line;

    use super::*;

    fn black() -> Paint {
        Paint::Solid(Rgba::BLACK)
    }

    fn square(x: f64, y: f64, side: f64) -> BezPath {
        Rect::new(x, y, x + side, y + side).to_path(0.001)
    }

    #[test]
    fn a_masked_layer_is_measured_by_its_content_and_not_by_its_mask() {
        // A glow's content reaches past its shape, and its mask paints nothing: the picture of a copied shape must hold the one and not the other.
        let mut e = Extent::new();
        assert!(e.can_mask(), "a glow is measured, not left out");
        let layer = diacraft_render::Layer { area: Rect::new(0.0, 0.0, 10.0, 10.0), reach: 0.0, outside: true, opacity: 1.0 };
        assert_eq!(e.layer_pixels(&layer), Some(0), "nothing is held for it");
        e.push_mask(&layer);
        e.fill(&square(5.0, 5.0, 1.0), &black(), false);
        e.mask_content();
        assert_eq!(e.whole_pixels(), None, "the mask paints nothing");
        e.fill(&square(1.0, 1.0, 1.0), &black(), false);
        e.pop_mask();
        assert_eq!(e.whole_pixels(), Some([95.0, -193.0, 193.0, -95.0]));
    }

    #[test]
    fn a_moved_drawing_is_measured_where_it_is_moved_to_and_no_farther_than_its_layer() {
        // A reflection: the copy is mirrored below y = 1 and shows only as far down as its layer's area.
        let mut e = Extent::new();
        let layer = diacraft_render::Layer { area: Rect::new(0.0, 0.5, 10.0, 1.0), reach: 0.0, outside: false, opacity: 1.0 };
        e.push_mask(&layer);
        e.mask_content();
        e.push_transform(Affine::new([1.0, 0.0, 0.0, -1.0, 0.0, 2.0]));
        e.fill(&square(1.0, 1.0, 1.0), &black(), false);
        e.pop_transform();
        e.pop_mask();
        assert_eq!(e.whole_pixels(), Some([95.0, -97.0, 193.0, -47.0]));
        // Unmoved again afterwards.
        e.fill(&square(1.0, 1.0, 1.0), &black(), false);
        assert_eq!(e.whole_pixels(), Some([95.0, -193.0, 193.0, -47.0]));
        // A drawing cut short inside a layer and a transform leaves neither in force.
        let mark = e.mark();
        e.push_mask(&layer);
        e.mask_content();
        e.push_transform(Affine::translate((50.0, 0.0)));
        e.fill(&square(1.0, 0.5, 0.5), &black(), false);
        e.rewind(mark);
        assert_eq!(e.whole_pixels(), Some([95.0, -193.0, 193.0, -47.0]), "the layer cut short is dropped");
        e.fill(&square(1.0, 1.0, 1.0), &black(), false);
        assert_eq!(e.whole_pixels(), Some([95.0, -193.0, 193.0, -47.0]), "and nothing is moved");
    }

    #[test]
    fn the_box_is_of_what_is_painted_in_whole_pixels_with_a_margin() {
        let mut e = Extent::new();
        assert_eq!(e.whole_pixels(), None, "nothing painted");
        e.fill(&square(1.0, 1.0, 1.0), &Paint::Solid(Rgba { r: 0, g: 0, b: 0, a: 0 }), false);
        assert_eq!(e.whole_pixels(), None, "a clear paint leaves no mark");
        e.fill(&square(1.0, 1.0, 1.0), &black(), false);
        // x from 96 to 192, y down from -192 to -96, and a pixel on each side.
        assert_eq!(e.whole_pixels(), Some([95.0, -193.0, 193.0, -95.0]));
        // A stroke reaches half its width past its path, its round caps (kurbo's default) past its ends.
        let mut e = Extent::new();
        e.stroke(&Line::new((1.0, 1.0), (2.0, 1.0)).to_path(0.001), &Stroke::new(0.5), &black());
        assert_eq!(e.whole_pixels(), Some([71.0, -121.0, 217.0, -71.0]));
    }

    #[test]
    fn ink_a_clip_that_is_no_rectangle_takes_away_does_not_widen_the_box() {
        let mut triangle = BezPath::new();
        triangle.move_to((0.0, 0.0));
        triangle.line_to((2.0, 0.0));
        triangle.line_to((0.0, 2.0));
        triangle.close_path();
        let mut e = Extent::new();
        e.push_clip(&triangle);
        e.fill(&square(1.25, 1.25, 0.5), &black(), false);
        assert_eq!(e.whole_pixels(), None, "in the box of the triangle and outside it");
        // The part of this square inside the triangle runs from 0.5 to 1.5 in, both ways.
        e.fill(&square(0.5, 0.5, 1.5), &black(), false);
        assert_eq!(e.whole_pixels(), Some([47.0, -145.0, 145.0, -47.0]));
    }

    #[test]
    fn a_clip_past_its_points_holds_no_more_subpaths_than_points() {
        let mut path = BezPath::new();
        for n in 0..5_000 {
            path.move_to((f64::from(n), 0.0));
        }
        let (subpaths, past) = subpaths_of(&path);
        assert!(past && outline_of(&path).is_empty());
        assert!(subpaths.len() <= MAX_CLIP_POINTS, "{} subpaths held", subpaths.len());
    }

    #[test]
    fn a_clip_cuts_the_box_and_a_blur_widens_it() {
        let mut e = Extent::new();
        e.push_clip(&square(0.0, 0.0, 1.0));
        e.fill(&square(0.5, 0.5, 10.0), &black(), false);
        assert_eq!(e.whole_pixels(), Some([47.0, -97.0, 97.0, -47.0]), "cut to the clip");
        e.push_clip(&square(5.0, 5.0, 1.0));
        e.fill(&square(0.0, 0.0, 10.0), &black(), false);
        assert_eq!(e.whole_pixels(), Some([47.0, -97.0, 97.0, -47.0]), "two clips that do not meet leave nothing");
        e.rewind(0);
        e.blurred(0.1, |e| e.fill(&square(2.0, 2.0, 1.0), &black(), false));
        let [left, top, right, bottom] = e.whole_pixels().unwrap();
        // Three deviations of 0.1 in past the square at 2 to 3 in, beside the first square.
        assert!((left - 47.0).abs() <= 1.0 && (right - (3.3 * 96.0 + 1.0)).abs() <= 1.0, "{left} {right}");
        assert!((top - -(3.3 * 96.0 + 1.0)).abs() <= 1.0 && (bottom - -47.0).abs() <= 1.0, "{top} {bottom}");
        // A path that is no number marks nothing.
        let mut e = Extent::new();
        e.fill(&square(f64::NAN, 0.0, 1.0), &black(), false);
        assert_eq!(e.whole_pixels(), None);
    }
}
