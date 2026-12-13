//! Glow, soft edges, reflection and inner shadow, the outlines of a hand-drawn sketch, and the report of the effects that are not drawn
//! (the FX, GLOW, SOFT, REFL and SKETCH rows of
//!
//! The effects are worked from the shape's **silhouette**: its filled paths, its stroke with its line ends, and the visible part of
//! its picture, all in paper inches. Each is a **masked layer** of the target ([`Target::push_mask`]):
//!
//! * a **reflection** is the fill, picture, line and text drawn again, mirrored across the bottom of the shape's box on
//!   the page, under a mask that fades from there, and then blurred. It is behind everything else of the shape;
//! * a **glow** is the silhouette grown by half the glow's size and blurred by a quarter of it, painted in the glow's colour and
//!   kept only **outside** the silhouette, behind the shape and over its shadow;
//! * **soft edges** keep the fill, the picture and the line only as far as the silhouette, shrunk by half their size and blurred by a
//!   quarter of it, covers them. The text stays whole;
//! * an **inner shadow** is the silhouette in the shadow's colour, kept only where the silhouette moved by the shadow's offsets,
//!   and blurred, does not cover it. It lies over the fill and the picture and under the line and the text.
//!
//! The looks are DiaCraft's own: no source gives the reference app's. A layer is bounded as a blurred shadow is (`MAX_BLUR_SPREAD_PX`,
//! `MAX_BLURS_PER_FRAME`, `MAX_BLUR_PIXELS_PER_FRAME`), and what is left out is reported, never dropped in silence.

use craft_pathops::{BoolOp, FillRule, Join as OpsJoin, Limits, try_boolean, try_offset_path, try_unite_all_with, with_limits};
use diacraft_color::Rgba;
use kurbo::{Affine, BezPath, Cap, Join, Point, Rect, Shape as _, Stroke, StrokeOpts};

use crate::dash;
use crate::ends::Ends;
use crate::frame::{Frame, PreparedLine, ShapeCtx};
use crate::geometry::ShapeGeometry;
use crate::limits::{
    DRAWN_PIXELS_PER_WORK, MAX_BLUR_PIXELS_PER_FRAME, MAX_BLUR_SPREAD_PX, MAX_BLURS_PER_FRAME, MAX_MASKED_LAYER_PIXELS, MAX_SILHOUETTE_CROSSINGS,
    MAX_SILHOUETTE_ELEMENTS, MAX_SILHOUETTE_SWEEP_WORK, WORK_PER_DRAWN_SHAPE, WORK_PER_SILHOUETTE_ELEMENT, WORK_PER_SKETCH_POINT,
};
use crate::sketch::{self, Channel, MAX_POINTS, Sketcher};
use crate::skips::SkipKind;
use crate::style::{EffectsLook, FillLook, GlowLook, LineLook, Looks, ReflectionLook, SHADOW_BLUR_DEVIATIONS, ShadowLook};
use crate::target::{Gradient, GradientKind, GradientStop, Layer, Paint, Refused, Target};
use crate::text::TextBlock;
use crate::three_d::{FrontArt, Solid};

/// How much bigger than paper a silhouette is when its outline is shrunk: `craft_pathops` refits to 0.01 of its units, which at this scale is a
/// hundred-thousandth of an inch (the scale the engine's Offset works at, `draw/shapeops/offset.rs`).
const SCALE: f64 = 1_000.0;

/// The mitre limit the shrinking is asked for. Its joins are round, so no mitre is made.
const MITRE_LIMIT: f64 = 4.0;

/// How far, in sizes of the effect, the blur of a glow or of soft edges reaches: three deviations of a quarter of the size.
const REACH_PER_SIZE: f64 = 0.75;

/// The most pixels past the view that a shape's paint is kept for an effect that brings it into the view. The cut of a path that reaches past
/// the coordinates a target takes is made this much around the view at most.
const MAX_EFFECT_MARGIN_PX: f64 = 100_000.0;

/// Which effects worked from the silhouette a shape asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Wanted {
    pub glow: bool,
    pub soft: bool,
    pub reflection: bool,
    pub inner: bool,
}

impl Wanted {
    pub(crate) fn any(self) -> bool {
        self.glow || self.soft || self.reflection || self.inner
    }
}

/// What became of the layer of an effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Taken {
    /// It is to be drawn, and has been counted against the frame.
    Yes,
    /// Nothing of it would be seen.
    Unseen,
    /// Left out, and the frame has said why (unless it is saying nothing: [`crate::read::Cx::quietly`]).
    LeftOut,
}

/// What a reflection copies of a shape.
pub(crate) struct Mirrored<'a, 'p> {
    pub sc: &'a ShapeCtx<'p>,
    pub geom: &'a ShapeGeometry,
    pub fill: &'a FillLook,
    /// The fill's path in the shape's frame.
    pub fill_local: &'a BezPath,
    pub line: Option<(&'a LineLook, &'a PreparedLine)>,
    /// The shape's frame to paper inches, and the page's scale, as the line is painted with.
    pub place: (Affine, f64),
    pub silhouette: &'a Silhouette,
    pub soft: Option<f64>,
    pub text: Option<&'a TextBlock>,
    /// The solid of a 3-D turn, which is then what is copied in place of the flat shape.
    pub solid: Option<(&'a Solid, &'a FrontArt<'a, 'p>)>,
}

/// The box of a shape on the page: its frame (`Width` by `Height`) as it lies, boxed along the page's axes. It does not turn with the shape.
pub(crate) fn box_on_page(width: f64, height: f64, to_paper: Affine) -> Rect {
    to_paper.transform_rect_bbox(Rect::new(0.0, 0.0, width, height).abs())
}

/// How far past the view, in pixels, a shape's paint can still be seen in its glow or in its reflection, in a box `high` paper inches high.
pub(crate) fn reach_margin(glow: Option<&GlowLook>, reflection: Option<&ReflectionLook>, high: f64, px_per_inch: f64) -> f64 {
    let glow = glow.map_or(0.0, |g| 1.25 * g.size);
    // The copy is as far below the box's bottom as the paint is above it, moved down, and blurred past that.
    let reflection = reflection.map_or(0.0, |r| 2.0 * high + r.dist + 3.0 * r.blur / SHADOW_BLUR_DEVIATIONS + 1.0);
    let margin = glow.max(reflection) * px_per_inch;
    if margin.is_finite() { margin.clamp(0.0, MAX_EFFECT_MARGIN_PX) } else { 0.0 }
}

/// What `craft_pathops` may spend on one outline of ours.
fn outline_limits() -> Limits {
    let mut limits = Limits::default();
    limits.elements = MAX_SILHOUETTE_ELEMENTS;
    limits.real_crossings = MAX_SILHOUETTE_CROSSINGS;
    limits.sweep_work = MAX_SILHOUETTE_SWEEP_WORK;
    limits
}

/// What a sketch draws in place of a shape's outlines, in the shape's frame.
pub(crate) struct Sketch {
    /// The wobbled fill outline, where a fill is painted.
    pub fill: Option<BezPath>,
    /// The wobbled stroke path, where a line is painted.
    pub stroke: Option<BezPath>,
    /// `SketchLineWeight` on paper: what the line widens by.
    pub widen: f64,
}

/// The silhouette of a shape: regions in paper inches, each with whether it is filled by the odd-crossings rule (else by the winding
/// rule). The silhouette is their union.
#[derive(Default)]
pub(crate) struct Silhouette {
    regions: Vec<(BezPath, bool)>,
}

impl Silhouette {
    pub(crate) fn add_fill(&mut self, path: BezPath, even_odd: bool) {
        if !path.is_empty() {
            self.regions.push((path, even_odd));
        }
    }

    /// The region `pen` covers along `path`, to within `tolerance`.
    pub(crate) fn add_stroke(&mut self, path: &BezPath, pen: &Stroke, tolerance: f64) {
        if path.is_empty() || !(pen.width > 0.0 && pen.width.is_finite()) {
            return;
        }
        self.add_fill(kurbo::stroke(path.iter(), pen, &StrokeOpts::default(), tolerance), false);
    }

    /// The line of a shape: its shaft as a solid stroke whatever its dashes, and the marks of its ends. The inside of a hollow mark
    /// counts when the shape has a fill, which is what is painted there.
    pub(crate) fn add_line(&mut self, line: &LineLook, drawn: (&BezPath, Option<&Ends>), widths: dash::Widths, filled: bool, px_per_inch: f64) {
        let (paper, ends) = drawn;
        let tolerance = 0.1 / px_per_inch;
        let pen = dash::plan(widths, 1, line.cap, 0.0, px_per_inch).stroke;
        self.add_stroke(ends.map_or(paper, |e| &e.shaft), &pen, tolerance);
        let Some(ends) = ends else { return };
        self.add_fill(ends.fill.clone(), false);
        self.add_fill(ends.fill_even_odd.clone(), true);
        if filled {
            for region in &ends.hollow {
                self.add_fill(region.clone(), false);
            }
        }
        let mark = Stroke::new(widths.drawn).with_caps(Cap::Round).with_join(Join::Round);
        self.add_stroke(&ends.strokes, &mark, tolerance);
        for part in &ends.parts {
            self.add_fill(part.fill.clone(), true);
            let width = if part.width > 0.0 { part.width } else { widths.drawn };
            let (cap, join) = dash::cap_and_join(part.cap);
            self.add_stroke(&part.stroke, &Stroke::new(width).with_caps(cap).with_join(join).with_miter_limit(dash::MITRE_LIMIT), tolerance);
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.regions.is_empty()
    }

    /// The silhouette taken through `by`, from paper inches to paper inches.
    pub(crate) fn moved(&self, by: Affine) -> Silhouette {
        Silhouette { regions: self.regions.iter().map(|(path, even_odd)| (by * path.clone(), *even_odd)).collect() }
    }

    pub(crate) fn elements(&self) -> usize {
        self.regions.iter().map(|(p, _)| p.elements().len()).fold(0, usize::saturating_add)
    }

    /// The box that holds every region.
    fn bounds(&self) -> Option<Rect> {
        self.regions.iter().map(|(p, _)| p.control_box()).reduce(|a, b| a.union(b))
    }

    /// Paints the silhouette in `paint`, grown by `grow / 2` on every side: each region filled, and for a `grow` above 0 stroked that wide with
    /// round joins and caps.
    fn paint<T: Target>(&self, target: &mut T, paint: &Paint, grow: f64) {
        for (region, even_odd) in &self.regions {
            target.fill(region, paint, *even_odd);
            if grow > 0.0 {
                target.stroke(region, &Stroke::new(grow).with_caps(Cap::Round).with_join(Join::Round), paint);
            }
        }
    }

    /// The silhouette as one path, to be filled by the winding rule. `None` if the library will not do it within its limits.
    pub(crate) fn united(&self) -> Option<BezPath> {
        let (to_work, parts) = self.to_work()?;
        let parts: Vec<(&BezPath, FillRule)> = parts.iter().map(|(p, rule)| (p, *rule)).collect();
        with_limits(outline_limits(), || try_unite_all_with(&parts, 0.01)).ok().map(|path| to_work.inverse() * path)
    }

    /// The regions as `craft_pathops` takes them, and the map there from paper inches.
    fn to_work(&self) -> Option<(Affine, Vec<(BezPath, FillRule)>)> {
        let centre = self.bounds()?.center();
        let to_work = Affine::scale(SCALE) * Affine::translate(-centre.to_vec2());
        let moved =
            self.regions.iter().map(|(p, even_odd)| (to_work * p.clone(), if *even_odd { FillRule::EvenOdd } else { FillRule::NonZero })).collect();
        Some((to_work, moved))
    }

    /// The silhouette shrunk inward by `by` paper inches (the inward offset `craft_pathops` makes), to be filled by the winding rule. A
    /// part narrower than twice `by` is gone, so the answer may be empty. `None` if the library will not do it within its limits.
    fn shrunk(&self, by: f64) -> Option<BezPath> {
        let (to_work, moved) = self.to_work()?;
        let parts: Vec<(&BezPath, FillRule)> = moved.iter().map(|(p, rule)| (p, *rule)).collect();
        let shrunk = with_limits(outline_limits(), || {
            let one = try_unite_all_with(&parts, 0.01)?;
            try_offset_path(&one, -by * SCALE, OpsJoin::Round, MITRE_LIMIT)
        });
        shrunk.ok().map(|path| to_work.inverse() * path)
    }
}

/// The visible part of a picture whose frame (or clipping path) is `clip`, filled by the odd-crossings rule, and whose image covers `image`, both in
/// the shape's frame.
pub(crate) fn visible_part(clip: BezPath, image: Rect) -> BezPath {
    let image = image.abs();
    let bounds = clip.bounding_box();
    let slack = 1.0e-9 * (1.0 + bounds.width().abs() + bounds.height().abs());
    let covers = image.x0 <= bounds.x0 + slack && image.y0 <= bounds.y0 + slack && image.x1 >= bounds.x1 - slack && image.y1 >= bounds.y1 - slack;
    if covers {
        return clip;
    }
    // The box of their common part stands in for a cut the library will not make within its limits.
    let boxed = || bounds.intersect(image).to_path(0.1);
    if clip.elements().len() > MAX_SILHOUETTE_ELEMENTS {
        return boxed();
    }
    with_limits(outline_limits(), || try_boolean(&clip, FillRule::EvenOdd, &image.to_path(0.1), FillRule::NonZero, BoolOp::Intersect, 1.0e-4))
        .unwrap_or_else(|_| boxed())
}

impl<T: Target> Frame<'_, '_, '_, T> {
    /// Says which of the shape's active effects are not drawn yet. A sketch stands alone: while it is on, no other effect draws, so
    /// none of them is missing from the drawing and none is said. A turn that is drawn as a solid says what it leaves out
    /// where the solid is drawn (`three_d.rs`), so that a shape has one row.
    pub(crate) fn note_undrawn_effects(&mut self, effects: &EffectsLook, who: &dyn Fn() -> String) {
        if effects.sketch {
            return;
        }
        let cx = self.cx;
        let say = |kind: SkipKind, what: &str| cx.note(kind, || format!("{}: {what}", who()));
        if let Some(what) = effects.turn.bevel_left_out {
            say(SkipKind::Bevel, what);
        }
        if let Some(what) = effects.turn.left_out.filter(|_| effects.turn.solid.is_none()) {
            say(SkipKind::Rotation3d, what);
        }
    }

    /// The sketch of the shape `sc`, whose sketch is on, for the outlines it paints: `fill` and `stroke`, each `None` when it is not painted
    /// The points are counted and charged as work before any is made. `None` draws the shape plain, with a row that says
    /// why: more points than a shape takes, or no work left in the frame.
    pub(crate) fn sketch_of(
        &mut self,
        sc: &ShapeCtx<'_>,
        page_scale: f64,
        (fill, stroke): (Option<&BezPath>, Option<&BezPath>),
        who: &dyn Fn() -> String,
    ) -> Option<Sketch> {
        let cx = self.cx;
        let cells = Looks::sketch(cx, &sc.sheet);
        // The seed the shape reads is mixed with the shape's ID, whoever holds the cell. A member a group's instance does not list is
        // the master's shape, and its cells and its ID are the master's.
        let id = cx.res.shape(&sc.at).map_or(0, |shape| shape.id);
        let sketcher = Sketcher { cells, seed: sketch::seed_for(cells.seed, id), paper_per_unit: page_scale };
        let plain = |why: &str| cx.note(SkipKind::Sketch, || format!("{}: a hand-drawn sketch drawn plain ({why})", who()));
        let count = |path: Option<&BezPath>, channel: Channel, allowed: usize| path.map_or(Ok(0), |p| sketcher.count_points(p, channel, allowed));
        // The cap is on the two paths together.
        let counted = count(stroke, Channel::Stroke, MAX_POINTS)
            .and_then(|line| count(fill, Channel::Fill, MAX_POINTS.saturating_sub(line)).map(|filled| (line, filled)));
        let Ok((for_stroke, for_fill)) = counted else {
            plain("points-cap");
            return None;
        };
        let points = for_stroke.saturating_add(for_fill);
        if points > 0 && !self.charge((points as u64).saturating_mul(WORK_PER_SKETCH_POINT), who) {
            plain("budget");
            return None;
        }
        let make = |path: Option<&BezPath>, channel: Channel, allowed: usize| {
            path.map(|p| sketcher.sketch(p, channel, allowed).map(|made| made.path)).transpose()
        };
        // Each path takes no more than it was counted at, so neither is refused here.
        let (Ok(stroke), Ok(fill)) = (make(stroke, Channel::Stroke, for_stroke), make(fill, Channel::Fill, for_fill)) else {
            plain("points-cap");
            return None;
        };
        Some(Sketch { fill, stroke, widen: cells.line_weight * page_scale })
    }

    /// Whether the effects `wanted` are to be worked from an outline of `pieces` pieces of path: the target draws such layers, the outline
    /// is within what is stroked, painted and shrunk, and the frame has the work for it. Asked before any of that is done; says which are
    /// left out when not.
    pub(crate) fn takes_effects(&mut self, wanted: Wanted, pieces: usize, who: &dyn Fn() -> String) -> bool {
        if !(self.canvas.can_mask() && self.canvas.can_blur()) {
            self.note_effects_left_out(wanted, "which this output does not draw", who);
            return false;
        }
        if pieces > MAX_SILHOUETTE_ELEMENTS {
            self.note_effects_left_out(wanted, &format!("left out: the outline has {pieces} pieces"), who);
            return false;
        }
        self.charge((pieces as u64).saturating_mul(WORK_PER_SILHOUETTE_ELEMENT), who)
    }

    /// A row for each effect that was wanted.
    pub(crate) fn note_effects_left_out(&mut self, wanted: Wanted, why: &str, who: &dyn Fn() -> String) {
        let Wanted { glow, soft, reflection, inner } = wanted;
        let rows = [
            (glow, SkipKind::Glow, "a glow"),
            (soft, SkipKind::SoftEdges, "soft edges"),
            (reflection, SkipKind::Reflection, "a reflection"),
            (inner, SkipKind::ShadowInner, "an inner shadow"),
        ];
        for (_, kind, what) in rows.into_iter().filter(|row| row.0) {
            self.cx.note(kind, || format!("{}: {what}, {why}", who()));
        }
    }

    /// The glow of a shape whose silhouette is `silhouette`.
    pub(crate) fn draw_glow(&mut self, glow: &GlowLook, silhouette: &Silhouette, who: &dyn Fn() -> String) {
        let size = self.within_spread(glow.size, SkipKind::Glow, "a glow", who);
        let Some(bounds) = silhouette.bounds() else { return };
        // Grown by half the size, and the blur's reach past that.
        let reach = size / 2.0 + REACH_PER_SIZE * size;
        let layer = Layer { area: bounds.inflate(reach, reach), reach: REACH_PER_SIZE * size, outside: true, opacity: glow.opacity };
        if self.take_layer(&layer, silhouette, SkipKind::Glow, "a glow", who) != Taken::Yes {
            return;
        }
        let paint = Paint::Solid(glow.color);
        self.canvas.push_mask(&layer);
        silhouette.paint(self.canvas, &Paint::Solid(Rgba::BLACK), 0.0);
        self.canvas.mask_content();
        self.canvas.blurred(size / 4.0, |t| silhouette.paint(t, &paint, size));
        self.canvas.pop_mask();
    }

    /// Opens soft edges of `size` paper inches round what is drawn next. On [`Taken::Yes`] a layer was opened, which the caller
    /// closes with [`Target::pop_mask`]; any other answer leaves the shape to be drawn with hard edges.
    pub(crate) fn open_soft_edges(&mut self, size: f64, silhouette: &Silhouette, who: &dyn Fn() -> String) -> Taken {
        let size = self.within_spread(size, SkipKind::SoftEdges, "soft edges", who);
        let Some(bounds) = silhouette.bounds() else { return Taken::Unseen };
        // The shrunk silhouette's blur reaches this far past the silhouette itself.
        let past = REACH_PER_SIZE * size - size / 2.0;
        let layer = Layer { area: bounds.inflate(past, past), reach: REACH_PER_SIZE * size, outside: false, opacity: 1.0 };
        let elements = silhouette.elements();
        if elements > MAX_SILHOUETTE_ELEMENTS {
            self.cx.note(SkipKind::SoftEdges, || format!("{}: soft edges left out: the outline has {elements} pieces", who()));
            return Taken::LeftOut;
        }
        match self.take_layer(&layer, silhouette, SkipKind::SoftEdges, "soft edges", who) {
            Taken::Yes => {}
            not => return not,
        }
        if !self.charge((elements as u64).saturating_mul(WORK_PER_SILHOUETTE_ELEMENT), who) {
            return Taken::LeftOut;
        }
        let Some(shrunk) = silhouette.shrunk(size / 2.0) else {
            self.cx.note(SkipKind::SoftEdges, || format!("{}: soft edges left out: the outline could not be shrunk", who()));
            return Taken::LeftOut;
        };
        self.canvas.push_mask(&layer);
        if !shrunk.is_empty() {
            self.canvas.blurred(size / 4.0, |t| t.fill(&shrunk, &Paint::Solid(Rgba::WHITE), false));
        }
        self.canvas.mask_content();
        Taken::Yes
    }

    /// The reflection of a shape: its fill, picture, line and text drawn again, mirrored across the bottom of its box on
    /// the page and moved down by the distance, under a mask that runs from the reflection's opacity at that line to nothing at its size times
    /// the box's height below, and the whole then blurred. The copy has no shadow, glow or reflection of its own, and notes nothing that the
    /// shape's own drawing notes.
    pub(crate) fn draw_reflection(&mut self, look: &ReflectionLook, shape: &Mirrored<'_, '_>, who: &dyn Fn() -> String) {
        let cx = self.cx;
        // A solid's box is the box of what it covers.
        let on_page = match shape.solid {
            Some((solid, _)) => solid.outline.bounding_box(),
            None => box_on_page(cx.num(&shape.sc.sheet, "Width"), cx.num(&shape.sc.sheet, "Height"), shape.sc.to_paper),
        };
        // The line the fade starts at, and how far below it the fade ends. A box of no height has no reflection.
        let line = on_page.y0 - look.dist;
        let depth = look.size * on_page.height();
        if !(depth > 0.0 && depth.is_finite() && line.is_finite()) {
            return;
        }
        // `y` goes to `2 * bottom - distance - y`: what is `h` above the box's bottom shows `h` below the line.
        let mirror = Affine::new([1.0, 0.0, 0.0, -1.0, 0.0, on_page.y0 + line]);
        let words = shape.text.and_then(TextBlock::bounds);
        let Some(paint) = [shape.silhouette.bounds(), words].into_iter().flatten().reduce(|a, b| a.union(b)) else {
            return;
        };
        let ppi = self.px_per_inch.max(1.0e-9);
        let copy = mirror.transform_rect_bbox(paint).inflate(1.0 / ppi, 1.0 / ppi);
        // Nothing shows past the end of the fade.
        let area = Rect::new(copy.x0, copy.y0.max(line - depth), copy.x1, copy.y1);
        if !(area.width() > 0.0 && area.height() > 0.0) {
            return;
        }
        let wanted = look.blur / SHADOW_BLUR_DEVIATIONS;
        let widest = MAX_BLUR_SPREAD_PX / (3.0 * self.blur_px_per_inch());
        let sigma = wanted.min(widest);
        let layer = Layer { area, reach: 3.0 * sigma, outside: false, opacity: 1.0 };
        if matches!(self.canvas.check(&area.to_path(0.1), 3.0 * sigma * ppi), Err(Refused::OutOfRange)) {
            cx.note(SkipKind::OutOfRange, || format!("{}: a reflection", who()));
            return;
        }
        let Some(pixels) = self.canvas.layer_pixels(&layer) else {
            return;
        };
        let blur_pixels = if sigma > 0.0 { self.canvas.blur_layer_pixels(area, 3.0 * sigma * ppi) } else { 0 };
        let blurs = 1 + usize::from(sigma > 0.0);
        if !self.room_for_layer(pixels, blur_pixels, blurs, SkipKind::Reflection, "a reflection", who) || !self.charge(WORK_PER_DRAWN_SHAPE, who) {
            return;
        }
        if wanted > widest {
            cx.note(SkipKind::Reflection, || {
                let at = widest * SHADOW_BLUR_DEVIATIONS;
                format!("{}: a reflection's blur of {:.3} inches drawn as one of {at:.3} to bound its cost", who(), look.blur)
            });
        }
        if sigma > 0.0 {
            self.canvas.push_blur(sigma);
        }
        self.canvas.push_mask(&layer);
        // Between 0 and 255, so the cast keeps it.
        let alpha = (look.opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
        let ramp = Gradient {
            kind: GradientKind::Linear { start: Point::new(area.x0, line), end: Point::new(area.x0, line - depth) },
            stops: vec![
                GradientStop { offset: 0.0, color: Rgba { a: alpha, ..Rgba::WHITE } },
                GradientStop { offset: 1.0, color: Rgba { a: 0, ..Rgba::WHITE } },
            ],
        };
        self.canvas.fill(&area.to_path(0.1), &Paint::Gradient(ramp), false);
        self.canvas.mask_content();
        self.canvas.push_transform(mirror);
        let hard = {
            let _quiet = cx.quietly();
            self.draw_copy(shape, who)
        };
        self.canvas.pop_transform();
        self.canvas.pop_mask();
        if sigma > 0.0 {
            self.canvas.pop_blur();
        }
        if hard {
            cx.note(SkipKind::Reflection, || format!("{}: a reflection drawn with hard edges: no room for its soft ones", who()));
        }
    }

    /// The fill, picture, line and text of a shape, as its reflection copies them. True when its soft edges were wanted and left out.
    fn draw_copy(&mut self, shape: &Mirrored<'_, '_>, who: &dyn Fn() -> String) -> bool {
        if let Some((solid, art)) = shape.solid {
            self.paint_solid(solid, art, None, who);
            if let Some(block) = shape.text {
                self.paint_block_outlined(block, who);
            }
            return false;
        }
        let soft = shape.soft.filter(|_| !shape.silhouette.is_empty());
        let faded = soft.map(|size| self.open_soft_edges(size, shape.silhouette, who));
        self.draw_fill(shape.fill, (shape.fill_local, None), shape.sc.to_paper, who);
        self.draw_picture(shape.sc, shape.geom, who);
        if let Some((line, ready)) = shape.line {
            self.paint_line(line, ready, shape.place, shape.fill, who);
        }
        if faded == Some(Taken::Yes) {
            self.canvas.pop_mask();
        }
        if let Some(block) = shape.text {
            self.paint_block_outlined(block, who);
        }
        faded == Some(Taken::LeftOut)
    }

    /// The inner shadow of a shape whose silhouette is `silhouette`: the shadow's colour, at its alpha, inside the silhouette and
    /// outside the silhouette moved by the shadow's offsets and scaled about its centre, that one blurred by the cell over 1.5.
    pub(crate) fn draw_inner_shadow(&mut self, shadow: &ShadowLook, silhouette: &Silhouette, who: &dyn Fn() -> String) {
        let Some(bounds) = silhouette.bounds() else { return };
        let cx = self.cx;
        let elements = silhouette.elements();
        if elements > MAX_SILHOUETTE_ELEMENTS {
            cx.note(SkipKind::ShadowInner, || format!("{}: an inner shadow left out: the outline has {elements} pieces", who()));
            return;
        }
        let centre = bounds.center().to_vec2();
        let by = Affine::translate(shadow.offset) * Affine::translate(centre) * Affine::scale(shadow.scale) * Affine::translate(-centre);
        if !by.as_coeffs().iter().all(|c| c.is_finite()) {
            cx.note(SkipKind::OutOfRange, || format!("{}: an inner shadow", who()));
            return;
        }
        let ppi = self.px_per_inch.max(1.0e-9);
        // A cell that is infinite is cut like any other.
        let wanted = shadow.blur / SHADOW_BLUR_DEVIATIONS;
        let widest = MAX_BLUR_SPREAD_PX / (3.0 * self.blur_px_per_inch());
        let sigma = wanted.min(widest);
        let reach = 3.0 * sigma;
        let layer = Layer { area: bounds.inflate(reach, reach), reach, outside: true, opacity: f64::from(shadow.color.a) / 255.0 };
        // The moved silhouette is painted too: its pieces are charged, and its place is one the target takes.
        if !self.charge((elements as u64).saturating_mul(WORK_PER_SILHOUETTE_ELEMENT), who) {
            return;
        }
        let moved = silhouette.moved(by);
        for (region, _) in &moved.regions {
            if matches!(self.canvas.check(region, reach * ppi), Err(Refused::OutOfRange)) {
                cx.note(SkipKind::OutOfRange, || format!("{}: an inner shadow", who()));
                return;
            }
        }
        if self.take_layer(&layer, silhouette, SkipKind::ShadowInner, "an inner shadow", who) != Taken::Yes {
            return;
        }
        if wanted > widest {
            cx.note(SkipKind::ShadowInner, || {
                let at = widest * SHADOW_BLUR_DEVIATIONS;
                format!("{}: an inner shadow's blur of {} inches drawn as one of {at:.3} to bound its cost", who(), shadow.blur)
            });
        }
        let black = Paint::Solid(Rgba::BLACK);
        self.canvas.push_mask(&layer);
        if sigma > 0.0 {
            self.canvas.blurred(sigma, |t| moved.paint(t, &black, 0.0));
        } else {
            moved.paint(self.canvas, &black, 0.0);
        }
        self.canvas.mask_content();
        silhouette.paint(self.canvas, &Paint::Solid(Rgba { a: u8::MAX, ..shadow.color }), 0.0);
        self.canvas.pop_mask();
    }

    /// The pixels a blur or a layer is made of, to a paper inch: the target's own, or finer where it rasterises them so.
    pub(crate) fn blur_px_per_inch(&self) -> f64 {
        self.px_per_inch.max(1.0e-9) * self.canvas.blur_pixels_per_unit()
    }

    /// `size`, or the largest size whose blur reaches no farther than `MAX_BLUR_SPREAD_PX` pixels, saying so when it is cut.
    fn within_spread(&mut self, size: f64, kind: SkipKind, what: &str, who: &dyn Fn() -> String) -> f64 {
        let widest = MAX_BLUR_SPREAD_PX / (REACH_PER_SIZE * self.blur_px_per_inch());
        if size <= widest {
            return size;
        }
        self.cx.note(kind, || format!("{}: {what} of {size:.3} inches drawn as one of {widest:.3} to bound the cost", who()));
        widest
    }

    /// Whether the layer is to be drawn, counted against the frame's budgets for soft layers when it is: not one nothing of which is seen,
    /// and not, with a report, one past the coordinates the target takes or past the budgets.
    fn take_layer(&mut self, layer: &Layer, silhouette: &Silhouette, kind: SkipKind, what: &str, who: &dyn Fn() -> String) -> Taken {
        let margin = layer.reach * self.px_per_inch.max(1.0e-9);
        for (region, _) in &silhouette.regions {
            if matches!(self.canvas.check(region, margin), Err(Refused::OutOfRange)) {
                self.cx.note(SkipKind::OutOfRange, || format!("{}: {what}", who()));
                return Taken::LeftOut;
            }
        }
        let Some(cost) = self.canvas.layer_pixels(layer) else {
            return Taken::Unseen;
        };
        if self.room_for_layer(cost, 0, 1, kind, what, who) { Taken::Yes } else { Taken::LeftOut }
    }

    /// Whether the frame has room for a masked layer of `pixels` pixels, with `beside` pixels of a blur of its own and `blurs` layers in all,
    /// counting them and the work of them when it has, and saying why when it has not. A masked layer holds its mask and its content beside what
    /// is kept while it is made, so one is held to half of the frame's budget.
    fn room_for_layer(&mut self, pixels: u64, beside: u64, blurs: usize, kind: SkipKind, what: &str, who: &dyn Fn() -> String) -> bool {
        if pixels > MAX_MASKED_LAYER_PIXELS {
            self.cx.note(kind, || format!("{}: {what} left out: its layer would take {pixels} pixels", who()));
            return false;
        }
        let cost = pixels.saturating_add(beside);
        if self.blurs.saturating_add(blurs) > MAX_BLURS_PER_FRAME || self.blur_pixels.saturating_add(cost) > MAX_BLUR_PIXELS_PER_FRAME {
            self.cx.note(kind, || format!("{}: {what} left out: the frame holds no more soft layers", who()));
            return false;
        }
        if !self.charge(cost.div_ceil(DRAWN_PIXELS_PER_WORK).saturating_add(1), who) {
            return false;
        }
        self.blurs += blurs;
        self.blur_pixels = self.blur_pixels.saturating_add(cost);
        true
    }
}
