//! One frame: the shapes of a page walked in drawing order, each drawn with its shadow, fill, outline and text.
//!
//! **Order**: the document's order is the display order, a later shape in front of an earlier one. A group's
//! own drawing sits behind its members at `DisplayMode` 1 and in front at 2, and is not drawn at 0.
//! Within a shape: shadow, fill, outline, text. The walk is iterative with an explicit stack, so a
//! group nested to the document's limit cannot overflow the stack.
//!
//! **Frames.** A shape's cells place it: minus the local pin, flipped, turned, plus the pin, in its
//! parent's frame; a member's parent is its group, so the steps repeat up the tree. The page's scale (`PageScale` over `DrawingScale`)
//! takes drawing units to paper inches at the end, and the view takes paper inches to pixels.
//! Line weights, text sizes and shadow offsets are on paper already and do not meet the scale.

use std::borrow::Cow;
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Duration;

use diacraft_color::Rgba;
use diacraft_doc::{Member, Owner, ShapeRef, ShapeType, SheetRef};
use diacraft_fonts::FontDb;
use diacraft_geom::{combined_fill, kurbo::Size};
use kurbo::{Affine, BezPath, ParamCurveArclen, Rect, Shape as _};

use crate::clock::Clock;
use crate::corners;
use crate::custom_end::{self, Refusal, Sizing};
use crate::custom_pattern::{self, Tile, Tiling, Why};
use crate::dash;
use crate::effects::{Mirrored, Silhouette, Sketch, Taken, Wanted, box_on_page, reach_margin, visible_part};
use crate::ends;
use crate::geometry::{self, ShapeGeometry};
use crate::gradient::{self, GradFill};
use crate::layers::{LayerColour, LayerTable, Verdict, members_of};
use crate::limits::{
    Cancel, DRAWN_PIXELS_PER_WORK, Limits, MAX_BLUR_PIXELS_PER_FRAME, MAX_BLUR_SPREAD_PX, MAX_BLURS_PER_FRAME, MAX_PATTERN_PIECES_PER_FRAME,
    MAX_STROKE_PX, RECT_GRADIENT_BANDS, WORK_PER_DASH, WORK_PER_DRAWN_SHAPE, WORK_PER_END_FILL, WORK_PER_END_ROW, WORK_PER_MARK,
    WORK_PER_PATTERN_COPY, WORK_PER_SHAPE,
};
use crate::read::{Cx, sheet_of};
use crate::share::Tally;
use crate::skips::SkipKind;
use crate::style::{EffectsLook, FillLook, GradientSpec, LineLook, Looks, SHADOW_BLUR_DEVIATIONS, ShadowKind, ShadowLook};
use crate::target::{Paint, Refused, ShapeLabel, Target};
use crate::text::{Caches, TextBlock};
use crate::three_d::{self, Around, FrontArt, TextMove};

/// The deepest group the walk enters: `diacraft_doc::MAX_SHAPE_DEPTH`, the limit the document itself holds shapes to.
const MAX_DEPTH: usize = diacraft_doc::MAX_SHAPE_DEPTH;

/// What the walk of a page knows about the page it is on.
struct PageCtx {
    /// The page's sheet: its shadow defaults, its scale.
    sheet: SheetRef,
    /// Paper inches over drawing units (`s`).
    scale: f64,
    layers: LayerTable,
    master_layers: HashMap<u32, LayerTable>,
}

/// The flips of the shapes above a shape, one bit for each axis: a shape flipped on an axis toggles it, so two flips of one axis cancel.
///
/// A shape's own flip is cancelled for its text by its own text transform. A flip of a group above it has
/// no such second place to cancel in, so the walk carries these bits down and the text path cancels them in the block's frame
/// (`text.rs`; text is mirrored by none of the flips above it).
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(crate) struct Flips {
    pub x: bool,
    pub y: bool,
}

impl Flips {
    /// These flips and then `other`'s.
    pub(crate) fn then(self, other: Flips) -> Flips {
        Flips { x: self.x != other.x, y: self.y != other.y }
    }

    /// The flips a shape's own cells say.
    pub(crate) fn of(cx: &Cx<'_, '_>, at: &SheetRef) -> Flips {
        Flips { x: cx.flag(at, "FlipX", false), y: cx.flag(at, "FlipY", false) }
    }
}

/// The work a frame has done, in the units of `Limits::max_work`, each piece charged before it was done, and whether the budget has said no: **once it
/// has, it says no to every charge after**, so the frame is cut at one point and no smaller piece of work slips in after it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct WorkMeter {
    done: u64,
    out: bool,
}

impl WorkMeter {
    /// The units charged and added so far.
    pub(crate) fn done(self) -> u64 {
        self.done
    }

    /// Charges `units` within a budget of `max` before the work is done: true when they fit what is left, and they are added. False when they do not, or the
    /// budget said no before: nothing is charged, and the meter says no from then on.
    pub(crate) fn charge(&mut self, units: u64, max: u64) -> bool {
        if self.out {
            return false;
        }
        match self.done.checked_add(units) {
            Some(done) if done <= max => {
                self.done = done;
                true
            }
            _ => {
                self.out = true;
                false
            }
        }
    }

    /// The budget has said no for a reason of its own (a decode its room cut short): every charge after says no.
    pub(crate) fn cut(&mut self) {
        self.out = true;
    }

    /// What is left of a budget of `max`.
    pub(crate) fn left(self, max: u64) -> u64 {
        max.saturating_sub(self.done)
    }

    /// Adds `units` of work that was done within what [`WorkMeter::left`] said was left: it never passes the budget, nor goes down.
    pub(crate) fn add(&mut self, units: u64, max: u64) {
        self.done = self.done.saturating_add(units).min(max.max(self.done));
    }
}

/// A step of the walk.
enum Work<'a> {
    /// Visit a shape: place it, and queue its members and its own drawing in order. `flips` are those of the groups above it.
    Enter { at: ShapeRef, parent: Affine, flips: Flips, depth: usize },
    /// Draw a shape's own geometry and text. `flips` are those of the groups above it, not its own.
    Draw { at: ShapeRef, affine: Affine, flips: Flips, depth: usize, verdict: Verdict },
    /// The shape whose drawing and members' follow begins, for a target that writes what a shape says of itself ([`Target::wants_labels`]). Queued before them and closed by [`Work::Close`] after them.
    Open { label: ShapeLabel<'a> },
    /// The shape of the last [`Work::Open`] ends.
    Close,
}

pub(crate) struct Frame<'f, 'a, 'c, T: Target> {
    pub cx: &'f Cx<'a, 'c>,
    /// What the page is drawn on: the raster canvas, or an export's writer (`target.rs`).
    pub canvas: &'f mut T,
    pub fonts: &'f FontDb,
    pub caches: &'f mut Caches,
    pub limits: Limits,
    /// Where the frame reads the time (the renderer's [`Clock`]), and the reading it began at.
    pub(crate) clock: Clock,
    pub(crate) start: Duration,
    /// Pixels in a paper inch (the square root of the view's area scale).
    pub px_per_inch: f64,
    drawn: usize,
    rows: usize,
    /// Steps of the walk queued so far, nested ones counted: what a parallel walk adds up to know that no count could have stopped the frame.
    pushed: usize,
    /// Blurred shadows, glows and soft edges drawn so far.
    pub(crate) blurs: usize,
    /// Pixels the layers of those hold, as counted by `Target::blur_layer_pixels` and `Target::layer_pixels`.
    pub(crate) blur_pixels: u64,
    pub text_chars: usize,
    pub text_time: Duration,
    /// What the labels of placeholders have used of their own budget (`Limits::max_label_chars`, `Limits::label_time`).
    pub label_chars: usize,
    pub label_time: Duration,
    /// Items of metafile pictures drawn so far in the frame (`limits::MAX_METAFILE_ITEMS_PER_FRAME`).
    pub meta_items: usize,
    /// Whether the frame's one forced decode of a metafile's bitmap is still to be used (`metafile.rs`, `DecodeRoom`).
    pub decode_forced_unused: bool,
    /// The work done so far, in the units of `Limits::max_work`, each charged before it was done ([`Frame::charge`]).
    work: WorkMeter,
    /// Set when the work budget ended the frame's drawing (and what it cut was counted as left out).
    worked_out: bool,
    /// Set when a budget ends the frame's drawing.
    stopped: bool,
    /// A newer request for a picture: the frame stops when it comes (checked with the budget, between shapes).
    pub cancel: Option<Cancel>,
    /// Set when `cancel` ended the frame's drawing.
    cancelled: bool,
    /// The walk is a print's: a shape with `NonPrinting` 1 is left off with its members, and a layer's `Print` counts and its `Visible` does
    /// not (`print.rs`).
    pub print: bool,
    pub(crate) snap_strokes: bool,
    /// The shape whose text is left out, with its page ([`crate::Renderer::set_omitted_text`]).
    pub omit_text: Option<(u32, u32)>,
    /// Whether any shape's text is drawn ([`crate::Renderer::set_words`]).
    pub words: bool,
    /// Starts a transparent foreground at the omitted label's place in the serial raster walk.
    pub(crate) split_at_text: Option<TextSplit<'f, T>>,
    /// A print of a selection (`print.rs`, `Sheet::shapes`): the top shapes of the page (by `ID`, sorted) the walk draws, each with what is in
    /// it; the page's other top shapes are not entered. `None`: all of them.
    pub only: Option<std::sync::Arc<[u32]>>,
    /// This is a share of a parallel walk (`share.rs`): it has the cache and the counters of its own, so what depends on the shapes before it
    /// (a picture, which the frame's one forced decode and the kept pictures serve in order) is not done here. A share that meets such a shape sets
    /// [`Frame::bailed`] and stops, and the whole walk is done again on one thread.
    pub(crate) speculative: bool,
    /// Set by a speculative share that met something only the walk in order can draw.
    pub(crate) bailed: bool,
    /// What the shares of a parallel walk spend together, which each share adds to as it goes and which stops them all when it passes a budget.
    pub(crate) tally: Option<&'f Tally>,
    /// What the share has added to the tally so far, and how many steps ago it did.
    published: Counts,
    since_publish: u32,
    /// The scale of the page being walked (paper inches to a drawing unit): what a pattern that scales with the page is sized by (`custom_pattern.rs`).
    page_scale_now: f64,
    /// The rows of pattern tiles drawn so far ([`MAX_PATTERN_PIECES_PER_FRAME`]).
    pattern_pieces: usize,
}

pub(crate) struct TextSplit<'f, T> {
    pub shape: &'f ShapeRef,
    pub rear: &'f mut Option<T>,
    pub empty: &'f dyn Fn() -> T,
}

/// How many steps of the walk a share takes between two times it says what it has spent to the tally.
const PUBLISH_EVERY: u32 = 8;

/// What a frame spent, for a parallel walk to add up and judge (`share.rs`).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Counts {
    pub drawn: usize,
    pub rows: usize,
    pub pushed: usize,
    pub blurs: usize,
    pub blur_pixels: u64,
    pub text_chars: usize,
    pub label_chars: usize,
    /// Steps recorded, for a target that records (`Target::recorded`).
    pub nodes: usize,
    /// Units of work charged (`Limits::max_work`).
    pub work: u64,
    /// The time budget (or a count) ended the drawing.
    pub stopped: bool,
    /// A newer request ended it.
    pub cancelled: bool,
    pub bailed: bool,
}

impl<'f, 'a, 'c, T: Target> Frame<'f, 'a, 'c, T> {
    pub(crate) fn new(cx: &'f Cx<'a, 'c>, canvas: &'f mut T, fonts: &'f FontDb, caches: &'f mut Caches, limits: Limits) -> Self {
        let px_per_inch = canvas.to_px().determinant().abs().sqrt();
        let clock = Clock::system();
        Frame {
            cx,
            canvas,
            fonts,
            caches,
            limits,
            start: clock.now(),
            clock,
            px_per_inch,
            drawn: 0,
            rows: 0,
            pushed: 0,
            blurs: 0,
            blur_pixels: 0,
            text_chars: 0,
            text_time: Duration::ZERO,
            label_chars: 0,
            label_time: Duration::ZERO,
            meta_items: 0,
            decode_forced_unused: true,
            work: WorkMeter::default(),
            worked_out: false,
            stopped: false,
            cancel: None,
            cancelled: false,
            print: false,
            snap_strokes: true,
            omit_text: None,
            words: true,
            split_at_text: None,
            only: None,
            speculative: false,
            bailed: false,
            tally: None,
            published: Counts::default(),
            since_publish: 0,
            page_scale_now: 1.0,
            pattern_pieces: 0,
        }
    }

    /// Notes that this share met what only the walk in order can draw, and stops the others: the page is walked in order.
    pub(crate) fn bail(&mut self) {
        self.bailed = true;
        if let Some(tally) = self.tally {
            tally.abort();
        }
    }

    /// Adds what the share has spent since it last said to the tally.
    pub(crate) fn publish(&mut self) {
        let Some(tally) = self.tally else { return };
        let now = self.counts();
        let before = self.published;
        tally.add(&Counts {
            drawn: now.drawn.saturating_sub(before.drawn),
            rows: now.rows.saturating_sub(before.rows),
            pushed: now.pushed.saturating_sub(before.pushed),
            blurs: now.blurs.saturating_sub(before.blurs),
            blur_pixels: now.blur_pixels.saturating_sub(before.blur_pixels),
            text_chars: now.text_chars.saturating_sub(before.text_chars),
            label_chars: now.label_chars.saturating_sub(before.label_chars),
            nodes: now.nodes.saturating_sub(before.nodes),
            work: now.work.saturating_sub(before.work),
            ..Counts::default()
        });
        self.published = now;
        self.since_publish = 0;
    }

    /// What the frame has spent.
    pub(crate) fn counts(&self) -> Counts {
        Counts {
            drawn: self.drawn,
            rows: self.rows,
            pushed: self.pushed,
            blurs: self.blurs,
            blur_pixels: self.blur_pixels,
            text_chars: self.text_chars,
            label_chars: self.label_chars,
            nodes: self.canvas.recorded(),
            work: self.work.done(),
            stopped: self.stopped,
            cancelled: self.cancelled,
            bailed: self.bailed,
        }
    }

    /// The narrowest stroke the target draws, in paper inches (0 for a target with none): its minimum in its own units over its units to a
    /// paper inch.
    pub(crate) fn hairline(&self) -> f64 {
        self.canvas.min_stroke() / self.px_per_inch.max(1.0e-9)
    }

    /// `PageScale` over `DrawingScale`, each read as 1 when missing, zero, negative or not a number.
    pub(crate) fn page_scale(&self, page: &SheetRef) -> f64 {
        let positive = |name: &str| {
            let n = self.cx.num(page, name);
            if n.is_finite() && n > 0.0 { n } else { 1.0 }
        };
        let s = positive("PageScale") / positive("DrawingScale");
        if s.is_finite() && s > 0.0 { s } else { 1.0 }
    }

    /// The paper of a page: its rectangle in paper inches filled with `color` (`PageWidth` and `PageHeight` are in drawing units).
    pub(crate) fn paper(&mut self, page_id: u32, color: Rgba) {
        let sheet = SheetRef::Page(page_id);
        let s = self.page_scale(&sheet);
        let (w, h) = (self.cx.num(&sheet, "PageWidth") * s, self.cx.num(&sheet, "PageHeight") * s);
        if !(w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0) {
            return;
        }
        let path = Rect::new(0.0, 0.0, w, h).to_path(0.1);
        if let Ok(true) = self.canvas.check(&path, 0.0) {
            self.canvas.fill(&path, &Paint::Solid(color), false);
        }
    }

    /// Whether the frame's time or count budget is spent.
    /// What the frame has left of its time, for work that is done between two looks at the clock (a metafile's bitmaps are decoded in one
    /// go). `None` is no limit.
    pub(crate) fn time_left(&self) -> Option<Duration> {
        self.limits.frame_time.map(|limit| limit.saturating_sub(self.clock.since(self.start)))
    }

    /// Charges `units` of work **before it is done** (`Limits::max_work`): true when they fit what is left, and the work may be done. When they do not,
    /// nothing is charged and the work is not done: the frame stops drawing at its next look at its budgets, and what was to be done for `who` is counted as left
    /// out. A share of a parallel walk that meets the budget bails, so that the walk in order cuts the frame where it would: the cut is a point the drawing sets.
    pub(crate) fn charge(&mut self, units: u64, who: &dyn Fn() -> String) -> bool {
        // Once the budget has said no, it says no to everything after (the meter): the frame is cut at one point, and no smaller piece of work slips in after it.
        if self.work.charge(units, self.limits.max_work) {
            return true;
        }
        self.out_of_work(who);
        false
    }

    /// The work budget has no room for what was to be done for `who`: it is counted as left out, the frame stops drawing at its next look at its budgets, and
    /// every charge after says no. A share of a parallel walk bails, so that the walk in order cuts the frame where it would.
    pub(crate) fn out_of_work(&mut self, who: &dyn Fn() -> String) {
        if self.worked_out {
            return;
        }
        self.work.cut();
        if self.speculative {
            self.bail();
        }
        self.cx.note(SkipKind::WorkLimit, who);
        self.worked_out = true;
        self.stopped = true;
    }

    /// The work of drawing a picture of `width` by `height` of its own pixels, placed on paper by `place`: the device pixels it can cover, the target's whole
    /// view at most, and 1 for the call.
    pub(crate) fn image_work(&self, width: f64, height: f64, place: Affine) -> u64 {
        let (vw, vh) = self.canvas.size();
        let covers = (self.canvas.to_px() * place).transform_rect_bbox(Rect::new(0.0, 0.0, width, height)).intersect(Rect::new(0.0, 0.0, vw, vh));
        let area = covers.width().max(0.0) * covers.height().max(0.0);
        // A box that is no number covers nothing the target draws (a placement past what it takes is refused before a picture is drawn).
        let area = if area.is_finite() { area } else { 0.0 };
        // At most the view's pixels, which the target caps, so the cast keeps it.
        (area / DRAWN_PIXELS_PER_WORK as f64).ceil() as u64 + 1
    }

    /// The work left before the budget, in its units.
    pub(crate) fn work_left(&self) -> u64 {
        self.work.left(self.limits.max_work)
    }

    /// Adds `units` of work that was done within what [`Frame::work_left`] said was left (a decode that its room held to it): it never passes the budget.
    pub(crate) fn add_work(&mut self, units: u64) {
        self.work.add(units, self.limits.max_work);
    }

    pub(crate) fn over_budget(&mut self) -> bool {
        if self.stopped {
            return true;
        }
        // A share says what it has spent every few steps, and stops when the shares together have spent a budget (or one of them bailed).
        if let Some(tally) = self.tally {
            self.since_publish += 1;
            if self.since_publish >= PUBLISH_EVERY {
                self.publish();
            }
            if tally.aborted() {
                self.stopped = true;
                return true;
            }
        }
        if self.drawn >= self.limits.max_shapes {
            self.stopped = true;
            return true;
        }
        if self.rows >= self.limits.max_rows {
            self.stopped = true;
            return true;
        }
        // A newer request makes the rest of this frame pointless. One atomic read: cheaper than the clock below.
        if self.cancel.as_ref().is_some_and(Cancel::is_stale) {
            self.stopped = true;
            self.cancelled = true;
            return true;
        }
        if let Some(limit) = self.limits.frame_time
            && self.clock.since(self.start) > limit
        {
            self.stopped = true;
            return true;
        }
        false
    }

    /// Draws the shapes of the page `page_id`.
    pub(crate) fn draw_page(&mut self, page_id: u32) {
        self.draw_page_part(page_id, None);
    }

    /// Draws the top shapes `part` of the page `page_id` (all of them for `None`), each with what is in it. A share of a parallel walk is
    /// the shapes of one range, in order, drawn in a frame of its own (`share.rs`).
    pub(crate) fn draw_page_part(&mut self, page_id: u32, part: Option<std::ops::Range<usize>>) {
        self.walk_part(page_id, part);
        // What was spent since the last time the share said, so that the tally holds every share's whole.
        self.publish();
    }

    fn walk_part(&mut self, page_id: u32, part: Option<std::ops::Range<usize>>) {
        let sheet = SheetRef::Page(page_id);
        #[cfg(test)]
        crate::fault::strike(self.cx, 0, crate::fault::At::Page);
        let scale = self.page_scale(&sheet);
        self.page_scale_now = scale;
        let mut ctx = PageCtx { layers: LayerTable::read(self.cx, &sheet), sheet, scale, master_layers: HashMap::new() };
        let owner = Owner::Page(page_id);
        let Some(top) = self.cx.res.shapes(owner) else {
            return;
        };
        let range = match part {
            Some(r) => r.start.min(top.len())..r.end.min(top.len()),
            None => 0..top.len(),
        };
        let mut stack: Vec<Work<'a>> = Vec::new();
        // The walk holds a step for each shape it has yet to visit, so the shapes it will visit are bounded by the frame's count before
        // they are queued (a page may hold a million, and a group of a million members costs 90 ms to list: the Task 4 review).
        let room = self.limits.max_shapes.saturating_sub(self.drawn);
        // The places of the shapes to visit, in the page's order, and how many past the room are left out. A print of a selection takes the selected shapes of the whole range, so that
        // the count holds the shapes it draws and not the ones it passes by.
        let (places, past): (Vec<usize>, usize) = match &self.only {
            None => (range.clone().take(room).collect(), range.len().saturating_sub(room)),
            Some(only) => {
                let mut selected = range.clone().filter(|&i| top.get(i).is_some_and(|shape| only.binary_search(&shape.id).is_ok()));
                let places: Vec<usize> = selected.by_ref().take(room).collect();
                (places, selected.count())
            }
        };
        if past > 0 {
            self.cx.note_n(SkipKind::ShapeLimit, past, || "shapes of the page past the count a frame draws".to_owned());
        }
        for i in places.into_iter().rev() {
            if let Ok(i) = u32::try_from(i) {
                stack.push(Work::Enter { at: ShapeRef::top(owner, i), parent: Affine::IDENTITY, flips: Flips::default(), depth: 0 });
            }
        }
        self.pushed = self.pushed.saturating_add(stack.len());
        while let Some(work) = stack.pop() {
            if self.bailed {
                return;
            }
            match work {
                Work::Enter { at, parent, flips, depth } => {
                    if self.over_budget() {
                        self.note_left_out(stack.len() + 1);
                        return;
                    }
                    // A shape entered is work whether or not it is drawn: placing it reads its cells. One the budget has no room for is not
                    // entered, and the next look at the budget ends the walk.
                    let cx = self.cx;
                    if !self.charge(WORK_PER_SHAPE, &|| cx.res.shape(&at).map_or_else(|| "a shape".to_owned(), |s| format!("shape {}", s.id))) {
                        continue;
                    }
                    let place = at.clone();
                    self.contain(&place, |frame| frame.enter(&mut ctx, &mut stack, at, parent, flips, depth));
                }
                Work::Draw { at, affine, flips, depth, verdict } => {
                    if self.over_budget() {
                        self.note_left_out(stack.len() + 1);
                        return;
                    }
                    self.contain(&at, |frame| frame.draw_shape(&ctx, &at, affine, flips, depth, &verdict));
                    // Split after the shape's own drawing (even if culled), wherever its group's display order put it.
                    // The edited page follows its backgrounds. A final label needs no foreground surface.
                    if !stack.is_empty()
                        && self.split_at_text.as_ref().is_some_and(|split| split.shape == &at)
                        && let Some(split) = self.split_at_text.take()
                    {
                        *split.rear = Some(std::mem::replace(self.canvas, (split.empty)()));
                    }
                }
                // A group of the target's own, which the budget does not stop: the walk that does stop leaves it open and the target closes it with the rest (`Target::rewind`).
                Work::Open { label } => self.canvas.begin_shape(&label),
                Work::Close => self.canvas.end_shape(),
            }
        }
    }

    fn note_left_out(&mut self, count: usize) {
        let kind = if self.worked_out {
            SkipKind::WorkLimit
        } else if self.drawn >= self.limits.max_shapes {
            SkipKind::ShapeLimit
        } else if self.rows >= self.limits.max_rows {
            SkipKind::RowLimit
        } else if self.cancelled {
            SkipKind::Cancelled
        } else {
            SkipKind::FrameBudget
        };
        self.cx.note_n(kind, count, || "the shapes after the last one drawn".to_owned());
    }

    /// Runs one step of one shape's drawing (placing it, or drawing it) so that a bug in it costs that shape and not the page.
    ///
    /// A panic is caught here, the clips and layers it left open on the canvas are closed, and the shape is counted as
    /// [`SkipKind::ShapeFailed`] with the bug's own words; what the shape drew before the panic stays, and the walk goes on with the next
    /// step. Nothing else needs undoing: a `RefCell` guard held by the panicking code is released as it unwinds (a `RefCell` has no
    /// poison), the counters of the frame are plain numbers, and a kept layout or outline is added in one step. The evaluator may have
    /// been cut off mid-cell, which a later read of the same cell asks again.
    fn contain(&mut self, at: &ShapeRef, step: impl FnOnce(&mut Self)) {
        let mark = self.canvas.mark();
        if let Err(payload) = catch_unwind(AssertUnwindSafe(|| step(self))) {
            self.canvas.rewind(mark);
            let bug = panic_message(payload.as_ref());
            // The shape's `ID` is looked up now, outside the step that failed.
            let id = self.cx.res.shape(at).map(|s| s.id);
            self.cx.note(SkipKind::ShapeFailed, || match id {
                Some(id) => format!("shape {id}: {bug}"),
                None => format!("a shape: {bug}"),
            });
        }
    }

    /// Places a shape and queues what is drawn for it, in order.
    fn enter(&mut self, ctx: &mut PageCtx, stack: &mut Vec<Work<'a>>, at: ShapeRef, parent: Affine, flips: Flips, depth: usize) {
        let cx = self.cx;
        let Some(shape) = cx.res.shape(&at) else {
            return;
        };
        let id = shape.id;
        #[cfg(test)]
        crate::fault::strike(cx, id, crate::fault::At::Enter);
        if shape.del {
            return;
        }
        // A guide is an editing aid and is not part of a drawing (the spec's list of what an export leaves out).
        if shape.kind == ShapeType::Guide {
            cx.note(SkipKind::Guide, || format!("shape {id}"));
            return;
        }
        if shape.master.is_some() && cx.res.master_step(&at).is_err() {
            cx.note(SkipKind::DanglingLink, || format!("shape {id}: a master that is not there"));
        }
        let sheet = sheet_of(&at);
        // A print leaves a non-printing shape off with everything in it.
        if self.print && cx.flag(&sheet, "NonPrinting", false) {
            return;
        }
        let affine = parent * local_transform(cx, &sheet);
        // What the members see above them: the flips above this shape, and this shape's own.
        let members_flips = flips.then(Flips::of(cx, &sheet));
        let verdict = if ctx.layers.is_empty() {
            Verdict::PLAIN
        } else {
            let members = members_of(cx, &sheet, &ctx.layers, &mut ctx.master_layers);
            ctx.layers.verdict(&members, self.print)
        };
        let mode = cx.num_or(&sheet, "DisplayMode", 2.0);
        // Members: only where there can be some (a group, a shape with a master or standing for a shape of one).
        let members = if !shape.children.is_empty() || shape.master.is_some() || shape.master_shape.is_some() {
            cx.res.effective_members(&at).unwrap_or_default()
        } else {
            Vec::new()
        };
        let mut members = members;
        let room = self.limits.max_shapes.saturating_sub(self.drawn).saturating_sub(stack.len());
        if members.len() > room {
            cx.note_n(SkipKind::ShapeLimit, members.len() - room, || format!("members of shape {id} past the count a frame draws"));
            members.truncate(room);
        }
        let own = || Work::Draw { at: at.clone(), affine, flips, depth, verdict };
        // A path is at most `MAX_DEPTH` long, so a shape at depth `d` has a path of `d + 1` and its members `d + 2`.
        let members_ok = depth + 2 <= MAX_DEPTH;
        if !members.is_empty() && !members_ok {
            cx.note_n(SkipKind::TooDeep, members.len(), || format!("members of shape {id}"));
        }
        // A shape that is drawn is a group of the target's, for one that says what a shape says of itself: its alt text, and its name (`Target::wants_labels`).
        let label = (verdict.drawn && self.canvas.wants_labels()).then(|| {
            let alt = diacraft_doc::alt_text::read(&cx.res, &sheet);
            let name = shape.name.as_deref().filter(|n| !n.is_empty()).or_else(|| shape.name_u.as_deref().filter(|n| !n.is_empty())).unwrap_or("");
            let page = match at.owner {
                Owner::Page(page) => Some(page),
                Owner::Master(_) => None,
            };
            ShapeLabel { title: alt.title.text, description: alt.description.text, name, page, id }
        });
        // The stack pops the last pushed first: push what draws last first.
        let queued = stack.len();
        if label.is_some() {
            stack.push(Work::Close);
        }
        let draw_in_front = mode >= 1.5;
        let draw_behind = (0.5..1.5).contains(&mode);
        if draw_in_front {
            stack.push(own());
        }
        if members_ok {
            for member in members.into_iter().rev() {
                let (Member::Local(child) | Member::Omitted(child)) = member;
                stack.push(Work::Enter { at: child, parent: affine, flips: members_flips, depth: depth + 1 });
            }
        }
        if draw_behind {
            stack.push(own());
        }
        if let Some(label) = label {
            stack.push(Work::Open { label });
        }
        self.pushed = self.pushed.saturating_add(stack.len().saturating_sub(queued));
    }

    /// Draws one shape's own geometry and text.
    fn draw_shape(&mut self, page: &PageCtx, at: &ShapeRef, affine: Affine, flips: Flips, depth: usize, verdict: &Verdict) {
        if !verdict.drawn {
            return;
        }
        let cx = self.cx;
        let Some(shape) = cx.res.shape(at) else {
            return;
        };
        let id = shape.id;
        #[cfg(test)]
        crate::fault::strike(cx, id, crate::fault::At::Draw);
        let who = move || format!("shape {id}");
        let sheet = sheet_of(at);
        let (width, height) = (cx.num(&sheet, "Width"), cx.num(&sheet, "Height"));
        let to_paper = Affine::scale(page.scale) * affine;
        if self.is_off_view(to_paper, width, height, 0.0) {
            // A 3-D turn can bring a shape whose frame is far off the view into it: the area looked at grows to what the solid can reach.
            let reach = three_d::reach(cx, &sheet, to_paper, Rect::new(0.0, 0.0, width, height).abs());
            if reach <= 0.0 || self.is_off_view(to_paper, width, height, reach) {
                return;
            }
        }
        // Drawing it is work beside placing it.
        if !self.charge(WORK_PER_DRAWN_SHAPE, &who) {
            return;
        }
        self.drawn += 1;
        let rows_left = self.limits.max_rows.saturating_sub(self.rows);
        let Some(geom) = geometry::build(cx, &sheet, Size::new(width, height), rows_left, &who) else {
            self.rows = self.limits.max_rows;
            return;
        };
        self.rows += geom.rows;
        let sc = ShapeCtx { page, at: at.clone(), sheet, to_paper, depth, layer: verdict.colour };
        let effects = Looks::effects(cx, &sc.sheet);
        let words = self.words
            && self.split_at_text.as_ref().is_none_or(|split| split.shape != at)
            && self.omit_text.is_none_or(|(on, shape)| shape != id || page.sheet != SheetRef::Page(on));
        // A reflection copies the text, and is behind everything: its block is laid out before the shape is drawn.
        let copied = words && !effects.sketch && effects.reflection.is_some();
        let block = if copied { self.text_block(at, affine, flips, page.scale, sc.layer.as_ref(), &who) } else { None };
        let turn = self.draw_geometry(&sc, &geom, &effects, block.as_ref(), &who);
        self.draw_object_placeholder(&sc, flips, page.scale, &who);
        if copied {
            if let Some(block) = &block {
                self.paint_text(block, turn.as_ref(), &who);
            }
        } else if words {
            self.draw_text(at, (affine, flips, page.scale), sc.layer.as_ref(), turn.as_ref(), &who);
        }
    }

    /// Whether a shape's frame, with a margin, is wholly outside the view (a shortcut before building its geometry; paths that leave their
    /// frame by more than the margin are not drawn when the frame is off the view, which is rare). `further` widens the margin, in paper
    /// inches.
    fn is_off_view(&self, to_paper: Affine, width: f64, height: f64, further: f64) -> bool {
        let frame = Rect::new(0.0, 0.0, width, height).abs();
        let margin_paper = further + 3.0 + 3.0 * (width.abs().max(height.abs()) * to_paper.determinant().abs().sqrt());
        let det = to_paper.determinant().abs().sqrt().max(1.0e-12);
        let m = (margin_paper / det).min(1.0e12);
        let px = self.canvas.to_px().transform_rect_bbox(to_paper.transform_rect_bbox(frame.inflate(m, m)));
        if !(px.x0.is_finite() && px.y0.is_finite() && px.x1.is_finite() && px.y1.is_finite()) {
            // Not drawable: let `check` report it where the paths are.
            return false;
        }
        let view = self.canvas.pixel_rect();
        px.x1 < view.x0 || px.x0 > view.x1 || px.y1 < view.y0 || px.y0 > view.y1
    }

    /// Draws a shape's geometry and picture with its effects, from the back: reflection, shadow, glow, then the fill, the picture, the
    /// inner shadow and the line, under the soft edges. `text` is the shape's block, laid out when a reflection is to copy it. Gives how a 3-D
    /// turn of the shape places its text, for a shape that is turned.
    fn draw_geometry(
        &mut self,
        sc: &ShapeCtx<'_>,
        geom: &ShapeGeometry,
        effects: &EffectsLook,
        text: Option<&TextBlock>,
        who: &dyn Fn() -> String,
    ) -> Option<TextMove> {
        let cx = self.cx;
        let layer = sc.layer.as_ref();
        let fill = Looks::fill(cx, &sc.sheet, layer, who);
        let line = Looks::line(cx, &sc.sheet, layer, who);
        let rounding = cx.num(&sc.sheet, "Rounding").max(0.0);
        // Fill ring and stroke path of the shape, in its own frame, corners rounded.
        let rounded = |p: &BezPath| if rounding > 0.0 { corners::round(p, rounding) } else { p.clone() };
        let no_fill = matches!(fill, FillLook::None);
        let fill_local = rounded(&combined_fill(geom.sections.iter().filter(|s| s.flags.paint(no_fill).fill).map(|s| (&s.fill, s.flags))));
        let mut stroke_local = BezPath::new();
        for section in geom.sections.iter().filter(|s| s.flags.paint(false).stroke) {
            stroke_local.extend(rounded(&section.stroke).elements().iter().copied());
        }
        let paths = Paths { fill: fill_local, stroke: stroke_local, even_odd: true };
        // The effects. A sketch stands alone: no shadow, glow, soft edges or reflection with it.
        self.note_undrawn_effects(effects, who);
        // A sketch draws the fill's outline and the line's path anew, each on its own, and widens the line. Only
        // what is painted is sketched; the picture, the text and everything outside the drawing keep the true path.
        let sketch = if effects.sketch {
            let fills = !matches!(fill, FillLook::None) && !paths.fill.is_empty();
            let strokes = line.as_ref().is_some_and(|l| l.color.a != 0 || l.gradient.is_some()) && !paths.stroke.is_empty();
            self.sketch_of(sc, sc.page.scale, (fills.then_some(&paths.fill), strokes.then_some(&paths.stroke)), who)
        } else {
            None
        };
        let shadow = Looks::shadow(cx, &sc.sheet, &sc.page.sheet, layer).filter(|shadow| {
            !effects.sketch
                && geom.has_geometry
                && (sc.depth == 0
                    || shadow.show != 1
                    || sc.at.parent().is_some_and(|parent| {
                        let show = cx.num(&sheet_of(&parent), "ShapeShdwShow");
                        show.is_finite() && show.abs() < 1.0e9 && show.round() >= 1.0
                    }))
        });
        // An inner shadow is drawn inside the shape, the other kinds behind it. One that is see-through, or whose moved
        // silhouette is scaled to nothing, shows nothing.
        let (inner, behind) = match shadow {
            Some(shadow) if shadow.kind == ShadowKind::Inner => (Some(shadow).filter(|s| s.color.a > 0 && s.scale > 0.0), None),
            other => (None, other),
        };
        let place = (sc.to_paper, sc.page.scale);
        let glow = effects.glow.as_ref().filter(|_| !effects.sketch);
        // A bevel or a 3-D turn leaves the soft edges out.
        let soft = effects.soft_edges.filter(|_| !(effects.sketch || effects.bevel || effects.turned));
        let reflection = effects.reflection.as_ref().filter(|_| !effects.sketch);
        // A turned shape is drawn as a solid, with its shadow, glow and reflection those of the solid.
        let mut turned: Option<TextMove> = None;
        if let Some(look) = effects.turn.solid.as_ref().filter(|_| !effects.sketch) {
            let art = FrontArt { sc, geom, fill: &fill, fill_local: &paths.fill, stroke_local: &paths.stroke, line: line.as_ref() };
            let around = Around { shadow: behind.as_ref(), inner: inner.as_ref(), glow, reflection, text };
            let done = self.draw_turned((look, effects.turn.left_out), &art, &around, who);
            if done.drawn {
                return done.text;
            }
            turned = done.text;
        }
        // What is drawn flat of a shape whose face is somewhere else still copies its text as the turn places it.
        let placed = match (&turned, text) {
            (Some(turn), Some(block)) => turn.of(block),
            _ => text.map(Cow::Borrowed),
        };
        let text = placed.as_deref();
        // They are worked from the silhouette. A shape that paints no fill, line or picture has none, and the effects draw nothing for
        // it, but for a text block's reflection, which draws its text. The pieces of path it would be made from are bounded and
        // charged before any of them is stroked or cut.
        let asked = glow.is_some() || soft.is_some() || reflection.is_some() || inner.is_some();
        let picture = if asked { self.picture_box(sc, geom) } else { None };
        let filled = !matches!(fill, FillLook::None) && !paths.fill.is_empty();
        let lined = line.is_some() && !paths.stroke.is_empty();
        let outlined = filled || lined || picture.is_some();
        let words = reflection.and(text).is_some_and(|block| block.bounds().is_some());
        let wanted = Wanted {
            glow: outlined && glow.is_some(),
            soft: outlined && soft.is_some(),
            reflection: (outlined || words) && reflection.is_some(),
            inner: outlined && inner.is_some(),
        };
        // A group made with Group has no geometry of its own, and its members' outline is not taken for it: what it asks for is said to be left out.
        if asked && !outlined && !geom.has_geometry && cx.res.shape(&sc.at).is_some_and(|shape| shape.kind == ShapeType::Group) {
            let missing = Wanted { glow: glow.is_some(), soft: soft.is_some(), reflection: reflection.is_some() && !words, inner: false };
            self.note_effects_left_out(missing, "left out: a group has no outline of its own", who);
        }
        let pieces = [filled.then_some(&paths.fill), lined.then_some(&paths.stroke), picture.as_ref().map(|(clip, _)| clip)]
            .into_iter()
            .flatten()
            .fold(0usize, |sum, path| sum.saturating_add(path.elements().len()));
        if !(wanted.any() && self.takes_effects(wanted, pieces, who)) {
            self.draw_plain(sc, geom, &paths, (&fill, line.as_ref()), (behind.as_ref(), sketch.as_ref()), who);
            return turned;
        }
        // The line is made ready once, before anything is painted. A shape just off the view whose glow or reflection reaches into it keeps
        // its silhouette: the margin is the farthest either reaches.
        let high = reflection.map_or(0.0, |_| box_on_page(cx.num(&sc.sheet, "Width"), cx.num(&sc.sheet, "Height"), sc.to_paper).height());
        let margin = reach_margin(glow, reflection, high, self.px_per_inch);
        let prepared = match &line {
            Some(line) => self.prepare_line(line, &paths.stroke, place, (margin, 0.0), who),
            None => None,
        };
        let drawn_line = line.as_ref().zip(prepared.as_ref());
        let silhouette = self.silhouette(sc, picture, (&fill, &paths.fill), drawn_line, margin);
        if wanted.reflection
            && let Some(look) = reflection
        {
            let copy = Mirrored {
                sc,
                geom,
                fill: &fill,
                fill_local: &paths.fill,
                line: drawn_line,
                place,
                silhouette: &silhouette,
                soft: soft.filter(|_| wanted.soft),
                text,
                solid: None,
            };
            self.draw_reflection(look, &copy, who);
        }
        if let Some(shadow) = &behind {
            self.draw_shadow(sc, shadow, &paths, (&fill, line.as_ref()), prepared.as_ref(), who);
        }
        // A shape with no fill and no line has no silhouette, and the effects draw nothing for it.
        if let Some(glow) = glow
            && wanted.glow
            && !silhouette.is_empty()
        {
            self.draw_glow(glow, &silhouette, who);
        }
        let faded = soft.is_some_and(|size| wanted.soft && !silhouette.is_empty() && self.open_soft_edges(size, &silhouette, who) == Taken::Yes);
        self.draw_fill(&fill, (&paths.fill, None), sc.to_paper, who);
        self.draw_picture(sc, geom, who);
        // Over the fill and the picture, under the line.
        if let Some(shadow) = &inner
            && wanted.inner
        {
            self.draw_inner_shadow(shadow, &silhouette, who);
        }
        if let (Some(line), Some(prepared)) = (&line, &prepared) {
            self.paint_line(line, prepared, place, &fill, who);
        }
        if faded {
            self.canvas.pop_mask();
        }
        turned
    }

    /// A shape with no effect worked from its silhouette: its shadow, fill, picture and line, from the back.
    fn draw_plain(
        &mut self,
        sc: &ShapeCtx<'_>,
        geom: &ShapeGeometry,
        paths: &Paths,
        (fill, line): (&FillLook, Option<&LineLook>),
        (behind, sketch): (Option<&ShadowLook>, Option<&Sketch>),
        who: &dyn Fn() -> String,
    ) {
        let place = (sc.to_paper, sc.page.scale);
        // The shadow of a line with marks at its ends takes the line's shortened shaft and its marks, so that line is made ready before the shadow is drawn. A line with none is made
        // ready where it is painted. A sketch has no shadow, so there is no wobbled path or added weight here.
        let marked = line.filter(|line| behind.is_some() && line.has_ends());
        let ready = marked.and_then(|line| self.prepare_line(line, &paths.stroke, place, (0.0, 0.0), who));
        if let Some(shadow) = behind {
            self.draw_shadow(sc, shadow, paths, (fill, line), ready.as_ref(), who);
        }
        let wobbled = sketch.and_then(|s| s.fill.as_ref());
        self.draw_fill(fill, (&paths.fill, wobbled), sc.to_paper, who);
        self.draw_picture(sc, geom, who);
        let Some(line) = line else { return };
        if marked.is_none() {
            let (stroke, widen) = match sketch {
                Some(Sketch { stroke: Some(wobbled), widen, .. }) => (wobbled, *widen),
                _ => (&paths.stroke, 0.0),
            };
            self.draw_line(line, stroke, place, fill, widen, who);
        } else if let Some(ready) = &ready {
            self.paint_line(line, ready, place, fill, who);
        }
    }

    /// The silhouette of a shape on paper: its fill, whatever its transparency, its picture, and its line with its ends.
    pub(crate) fn silhouette(
        &self,
        sc: &ShapeCtx<'_>,
        picture: Option<(BezPath, Rect)>,
        fill: (&FillLook, &BezPath),
        line: Option<(&LineLook, &PreparedLine)>,
        margin_px: f64,
    ) -> Silhouette {
        let (look, local) = fill;
        let filled = !matches!(look, FillLook::None);
        let mut out = Silhouette::default();
        // A fill that is out of range is reported where it is painted.
        if filled
            && !local.is_empty()
            && let Ok(Some((paper, _))) = self.canvas.bring_in(sc.to_paper * local.clone(), false, margin_px)
        {
            out.add_fill(paper, true);
        }
        if let Some((clip, image)) = picture {
            out.add_fill(sc.to_paper * visible_part(clip, image), true);
        }
        if let Some((line, ready)) = line {
            out.add_line(line, (&ready.paper, ready.ends.as_ref()), ready.widths, filled, self.px_per_inch.max(1.0e-9));
        }
        out
    }

    pub(crate) fn draw_fill(&mut self, fill: &FillLook, outlines: Outlines<'_>, to_paper: Affine, who: &dyn Fn() -> String) {
        let (local, wobbled) = outlines;
        if local.is_empty() {
            return;
        }
        let paper = match self.canvas.bring_in(to_paper * wobbled.unwrap_or(local).clone(), false, 0.0) {
            Ok(Some((path, _))) => path,
            Ok(None) => return,
            Err(Refused::OutOfRange) => {
                self.cx.note(SkipKind::OutOfRange, || format!("{}: a fill", who()));
                return;
            }
        };
        self.paint_fill(fill, outlines, &paper, to_paper, who);
    }

    /// Paints `fill` in `paper` (paper inches), which is the second of `outlines` or, with none, the first (in the frame `to_paper` takes to paper inches): the colour, the gradient over the first one's
    /// box, or the pattern. A shape's own fill and the inside of a hollow line end are painted by this one function, so that the end follows what the fill does.
    fn paint_fill(&mut self, fill: &FillLook, outlines: Outlines<'_>, paper: &BezPath, to_paper: Affine, who: &dyn Fn() -> String) {
        match fill {
            FillLook::None => {}
            FillLook::Solid(color) => self.canvas.fill(paper, &Paint::Solid(*color), true),
            FillLook::Gradient(spec) => self.draw_gradient(spec, outlines, paper, to_paper, who),
            FillLook::Pattern { number, fore, back } => {
                // The lines of a hatch are work, counted before they are made.
                let marks = crate::pattern::marks(&*self.canvas, *number, paper);
                if self.charge(marks.saturating_mul(WORK_PER_MARK), who) {
                    crate::pattern::draw(&mut *self.canvas, *number, *fore, *back, paper);
                }
            }
            // A master as the pattern; one that cannot be drawn paints the foreground and says why. One the budget has no room for draws nothing.
            FillLook::Custom { used, fore } => match self.custom_fill(used.as_ref(), *fore, outlines, paper, to_paper, who) {
                Ok(()) | Err(Why::Budget) => {}
                Err(why) => {
                    self.cx.note(SkipKind::CustomPattern, || format!("{}: fill pattern 254 painted plain: {}", who(), why.words()));
                    self.canvas.fill(paper, &Paint::Solid(*fore), true);
                }
            },
        }
    }

    /// The master `used` names, built and charged as work, for a pattern of the kind `kind` reads from its flags (`custom_pattern.rs`).
    fn pattern_tile<M>(
        &mut self,
        used: Option<&std::sync::Arc<str>>,
        kind: fn(u32) -> Option<M>,
        who: &dyn Fn() -> String,
    ) -> Result<(Tile, M), Why> {
        let cx = self.cx;
        let master = custom_pattern::find(cx.doc, used)?;
        let mode = kind(master.pattern_flags.unwrap_or(0)).ok_or(Why::NotThatKind)?;
        let counted = custom_pattern::count(cx, master)?;
        let units =
            (counted.shapes as u64).saturating_mul(WORK_PER_DRAWN_SHAPE).saturating_add((counted.rows as u64).saturating_mul(WORK_PER_END_ROW));
        if !self.charge(units, who) {
            return Err(Why::Budget);
        }
        let tile = custom_pattern::build(cx, master, self.limits.max_rows.saturating_sub(self.rows))?;
        self.rows = self.rows.saturating_add(tile.rows);
        Ok((tile, mode))
    }

    /// Charges `copies` copies of `tile` before they are drawn, within the frame's count of tile rows.
    fn charge_copies(&mut self, tile: &Tile, copies: usize, who: &dyn Fn() -> String) -> Result<(), Why> {
        let pieces = copies.saturating_mul(tile.rows_each());
        if self.pattern_pieces.saturating_add(pieces) > MAX_PATTERN_PIECES_PER_FRAME {
            return Err(Why::TooMany);
        }
        let units = (copies as u64).saturating_mul(WORK_PER_PATTERN_COPY).saturating_add((pieces as u64).saturating_mul(WORK_PER_END_ROW));
        if !self.charge(units, who) {
            return Err(Why::Budget);
        }
        self.pattern_pieces = self.pattern_pieces.saturating_add(pieces);
        Ok(())
    }

    /// A fill whose pattern is a master: the copies of its tile that cover the fill (`outlines`, in the shape's frame, which `to_paper` takes to paper inches), clipped to `paper`,
    /// each shape in its own colours under the foreground's transparency.
    fn custom_fill(
        &mut self,
        used: Option<&std::sync::Arc<str>>,
        fore: Rgba,
        (local, wobbled): Outlines<'_>,
        paper: &BezPath,
        to_paper: Affine,
        who: &dyn Fn() -> String,
    ) -> Result<(), Why> {
        let (tile, mode) = self.pattern_tile(used, custom_pattern::fill_mode, who)?;
        // The part of the shape's frame the target shows: only the copies there are drawn.
        let view = self.canvas.paper_view().filter(|_| to_paper.determinant().abs() > 1.0e-18).map(|v| to_paper.inverse().transform_rect_bbox(v));
        // One centred or stretched copy is placed by the true path's box. Repeated copies are laid from the shape's origin whatever the box, and have to reach as far as a sketch's outline does.
        let laid = match (mode.0, wobbled) {
            (Tiling::Repeat, Some(wobbled)) => wobbled,
            _ => local,
        };
        let copies = tile.fill_copies(mode, self.page_scale_now, laid.control_box(), view)?;
        self.charge_copies(&tile, copies.len(), who)?;
        self.canvas.push_clip(paper);
        for copy in &copies {
            self.draw_tile(&tile, to_paper * *copy, &Ink::Own(fore.a), who);
        }
        self.canvas.pop_clip();
        Ok(())
    }

    /// A line whose pattern is a master: copies of its tile along `shaft` (paper inches), in the line's paint and as wide as the line.
    fn custom_line(&mut self, line: &LineLook, shaft: &BezPath, page_scale: f64, ink: &Ink<'_>, who: &dyn Fn() -> String) -> Result<(), Why> {
        let (tile, mode) = self.pattern_tile(line.pattern_use.as_ref(), custom_pattern::line_mode, who)?;
        // As true as a quarter of a pixel of the target, and never finer than a ten-thousandth of an inch.
        let tolerance = (0.25 / self.px_per_inch.max(1.0e-9)).max(1.0e-4);
        let copies = tile.line_copies(mode, page_scale, shaft, tolerance)?;
        self.charge_copies(&tile, copies.len(), who)?;
        for (place, cut) in copies {
            let clipped = match cut {
                Some(rect) => {
                    let clip = place * rect.to_path(0.1);
                    if !matches!(self.canvas.check(&clip, 0.0), Ok(true)) {
                        continue;
                    }
                    self.canvas.push_clip(&clip);
                    true
                }
                None => false,
            };
            self.draw_tile(&tile, place, ink, who);
            if clipped {
                self.canvas.pop_clip();
            }
        }
        Ok(())
    }

    /// One copy of a tile, placed on paper by `place`: each shape's fill and outline, in the paint `ink` says.
    fn draw_tile(&mut self, tile: &Tile, place: Affine, ink: &Ink<'_>, who: &dyn Fn() -> String) {
        let ppi = self.px_per_inch.max(1.0e-9);
        for part in &tile.parts {
            let (fill, stroke, width) = match ink {
                Ink::Own(alpha) => {
                    let tint = |c: Rgba| Paint::Solid(Rgba { a: u8::try_from(u16::from(c.a) * u16::from(*alpha) / 255).unwrap_or(u8::MAX), ..c });
                    (part.fill_colour.map(tint), part.stroke_colour.map(tint), dash::Widths::of(part.weight, self.hairline()).drawn)
                }
                Ink::Line(paint, width) => (part.fill_colour.map(|_| (*paint).clone()), part.stroke_colour.map(|_| (*paint).clone()), *width),
            };
            if let Some(paint) = fill.filter(|_| !part.fill.is_empty()) {
                let path = place * part.fill.clone();
                match self.canvas.check(&path, 0.0) {
                    Ok(true) => self.canvas.fill(&path, &paint, true),
                    Ok(false) => {}
                    Err(Refused::OutOfRange) => self.cx.note(SkipKind::OutOfRange, || format!("{}: a copy of a pattern's tile", who())),
                }
            }
            if let Some(paint) = stroke.filter(|_| !part.stroke.is_empty()) {
                let width = width.min(MAX_STROKE_PX / ppi);
                let path = place * part.stroke.clone();
                match self.canvas.check(&path, width * ppi) {
                    Ok(true) => {
                        let (cap, join) = dash::cap_and_join(part.cap);
                        let pen = kurbo::Stroke::new(width).with_caps(cap).with_join(join).with_miter_limit(dash::MITRE_LIMIT);
                        self.canvas.stroke(&path, &pen, &paint);
                    }
                    Ok(false) => {}
                    Err(Refused::OutOfRange) => self.cx.note(SkipKind::OutOfRange, || format!("{}: a copy of a pattern's tile", who())),
                }
            }
        }
    }

    /// The inside of one closed part of a hollow line end (`region`, paper inches), painted with the shape's own fill before the outline is stroked (the owner's ruling of
    /// 2026-11-26, which supersedes). Its colour and transparency, its pattern and its gradient are the shape's, painted by [`Frame::paint_fill`] as the shape's own fill is. **A gradient is
    /// measured over the mark's own box, in the shape's frame** (`to_paper` takes it to paper inches): the rule of a shape's own fill (the gradient turns with the shape unless
    /// `RotateGradientWithShape` says it does not), with the mark's closed part for the shape's path. A shape with no fill, and a fill that paints nothing, leave the inside as it was.
    /// The work is counted before it is done: [`WORK_PER_END_FILL`], and a rectangular gradient's bands.
    fn draw_end_fill(&mut self, fill: &FillLook, region: &BezPath, to_paper: Affine, margin_px: f64, who: &dyn Fn() -> String) {
        if matches!(fill, FillLook::None) || matches!(fill, FillLook::Solid(color) if color.a == 0) {
            return;
        }
        match self.canvas.check(region, margin_px) {
            Ok(true) => {}
            // Wholly outside what the target shows: nothing to paint.
            Ok(false) => return,
            Err(Refused::OutOfRange) => {
                self.cx.note(SkipKind::OutOfRange, || format!("{}: the inside of a line end", who()));
                return;
            }
        }
        let bands = match fill {
            FillLook::Gradient(spec) if spec.dir >= 8 && spec.stops.len() > 1 => RECT_GRADIENT_BANDS as u64,
            _ => 0,
        };
        if !self.charge(WORK_PER_END_FILL.saturating_add(bands), who) {
            return;
        }
        // The closed part in the shape's own frame, for a gradient that turns with the shape. A frame that cannot be turned back (a shape of no size) measures it as it stands.
        let local = if to_paper.determinant().abs() > 1.0e-18 { to_paper.inverse() * region.clone() } else { region.clone() };
        self.paint_fill(fill, (&local, None), region, to_paper, who);
    }

    fn draw_gradient(&mut self, spec: &GradientSpec, (local, wobbled): Outlines<'_>, paper: &BezPath, to_paper: Affine, who: &dyn Fn() -> String) {
        // The box and the frame: the shape's own when the gradient turns with it, the page's when not. A sketch keeps the box of the
        // true path.
        let (frame_box, frame_to_paper) = if spec.rotate_with_shape {
            (local.control_box(), to_paper)
        } else if wobbled.is_some() {
            ((to_paper * local.clone()).control_box(), Affine::IDENTITY)
        } else {
            (paper.control_box(), Affine::IDENTITY)
        };
        if spec.dir >= 8 {
            self.cx.note(SkipKind::GradientApproximate, || format!("{}: gradient direction {}", who(), spec.dir));
        }
        match gradient::build(spec, frame_box, frame_to_paper) {
            GradFill::Flat(color) => self.canvas.fill(paper, &Paint::Solid(color), true),
            GradFill::Paint { paint, paint_transform } => self.canvas.fill_with_paint_transform(paper, &paint, true, paint_transform),
            GradFill::Bands { rects, unit_to_paper } => {
                self.canvas.push_clip(paper);
                // A sketch's outline passes the true box here and there: the outermost rectangle reaches as far as it does.
                let reach = (wobbled.is_some() && unit_to_paper.determinant().abs() > 1.0e-18)
                    .then(|| unit_to_paper.inverse().transform_rect_bbox(paper.control_box()));
                for (i, (rect, color)) in rects.into_iter().enumerate() {
                    let rect = match reach {
                        Some(reach) if i == 0 => rect.union(reach),
                        _ => rect,
                    };
                    let band = unit_to_paper * rect.to_path(0.1);
                    self.canvas.fill(&band, &Paint::Solid(color), false);
                }
                self.canvas.pop_clip();
            }
        }
    }

    /// The stroke of a shape's outline, `weight` wide on paper. `place` is the shape's frame to paper inches and the page's scale (paper inches to a drawing inch: what a scaled custom end
    /// follows). `fill` is the shape's own fill, which the inside of a hollow line end takes. `widen` is what a sketch adds to the width, on paper.
    pub(crate) fn draw_line(
        &mut self,
        line: &LineLook,
        local: &BezPath,
        place: (Affine, f64),
        fill: &FillLook,
        widen: f64,
        who: &dyn Fn() -> String,
    ) {
        if line.color.a == 0 && line.gradient.is_none() {
            return;
        }
        if let Some(ready) = self.prepare_line(line, local, place, (0.0, widen), who) {
            self.paint_line(line, &ready, place, fill, who);
        }
    }

    /// The stroke of a shape's outline made ready: its path on paper, its widths and the marks of its ends. `None` when there is nothing of it
    /// within `margin_px` of the view. The stroke is the line's weight and `widen` wide.
    pub(crate) fn prepare_line(
        &mut self,
        line: &LineLook,
        local: &BezPath,
        place: (Affine, f64),
        (margin_px, widen): (f64, f64),
        who: &dyn Fn() -> String,
    ) -> Option<PreparedLine> {
        let (to_paper, page_scale) = place;
        if local.is_empty() {
            return None;
        }
        let paper_full = to_paper * local.clone();
        let ppi = self.px_per_inch.max(1.0e-9);
        let asked = line.weight + widen;
        let mut weight = asked;
        if weight * ppi > MAX_STROKE_PX {
            weight = MAX_STROKE_PX / ppi;
            self.cx.note(SkipKind::StrokeClamped, || format!("{}: line weight {} inches", who(), asked));
        }
        // A line thinner than the target can show is drawn as wide as it can, and a weight of 0 is the thinnest line
        // there is; the weight itself stays what sizes the line ends and the dashes.
        let widths = dash::Widths::of(weight, self.hairline());
        // The marks at the ends are sized and outlined by the drawn width, so a sketch's added weight grows them with the line.
        let end_widths = widths;
        let (paper, clipped) = match self.canvas.bring_in(paper_full, true, widths.drawn * ppi + margin_px) {
            Ok(Some(brought)) => brought,
            Ok(None) => return None,
            Err(Refused::OutOfRange) => {
                self.cx.note(SkipKind::OutOfRange, || format!("{}: an outline", who()));
                return None;
            }
        };
        // Line ends: the shaft is shortened under each mark, and the marks are drawn once, solid, whatever the pattern.
        // A path that was cut to the view has its ends somewhere else, so it has no line ends.
        let wants_ends = line.has_ends() && !clipped;
        let ends = if wants_ends { self.plan_ends(line, &paper, (end_widths, page_scale), who) } else { None };
        Some(PreparedLine { paper, weight, widths, end_widths, ends })
    }

    /// Paints a line made ready by [`Frame::prepare_line`]; nothing for a line of no ink.
    pub(crate) fn paint_line(&mut self, line: &LineLook, ready: &PreparedLine, place: (Affine, f64), fill: &FillLook, who: &dyn Fn() -> String) {
        if line.color.a == 0 && line.gradient.is_none() {
            return;
        }
        let (to_paper, page_scale) = place;
        let ppi = self.px_per_inch.max(1.0e-9);
        let PreparedLine { paper, weight, widths, end_widths, ends } = ready;
        let (weight, widths, end_widths) = (*weight, *widths, *end_widths);
        let shaft = ends.as_ref().map_or(paper, |e| &e.shaft);
        let length = if line.pattern > 1 { path_length(shaft) } else { 0.0 };
        let plan = match line.dash {
            Some(style) => dash::plan_style(widths, style, line.cap, length, ppi),
            None => dash::plan(widths, line.pattern, line.cap, length, ppi),
        };
        // A compound line is a stroke for each band, along the path offset to the band's side. The dashes of each band and the offset of the path are work, counted
        // before they are done.
        let bands = dash::bands(line.compound, widths.drawn);
        let strokes = u64::try_from(bands.len().max(1)).unwrap_or(1);
        // Only the screen centres thin, single-band shafts on pixels. Exports keep the paper coordinates.
        let thin = weight * ppi <= dash::SNAP_MAX_PX + 1.0e-9;
        let snap = self.snap_strokes && thin && bands.is_empty() && self.hairline() > 0.0;
        let path_work = if snap { dash::snap_work(dash::snap_elements(shaft)) } else { dash::offset_work(shaft, bands.len()) };
        let work = plan.dashes.saturating_mul(WORK_PER_DASH).saturating_mul(strokes).saturating_add(path_work);
        if !self.charge(work, who) {
            return;
        }
        // How bands behave with a dash pattern or a line end is where no source says: the bands take the stroke's dashes and the end is drawn once at the line's full size, our rule, and
        // the frame says so.
        if !bands.is_empty() && (plan.dashes > 0 || ends.is_some()) {
            self.cx.note(SkipKind::CompoundApproximate, || format!("{}: compound line {} with a dash pattern or a line end", who(), line.compound));
        }
        if plan.solid_for_count {
            self.cx.note(SkipKind::DashesTooMany, || format!("{}: pattern {} on a path {length:.1} inches long", who(), line.pattern));
        }
        let paint = match &line.gradient {
            Some(spec) => match gradient::build(spec, paper.control_box(), Affine::IDENTITY) {
                GradFill::Paint { paint, .. } => paint,
                GradFill::Flat(c) => Paint::Solid(c),
                GradFill::Bands { rects, .. } => Paint::Solid(rects.first().map_or(line.color, |(_, c)| *c)),
            },
            None => Paint::Solid(line.color),
        };
        // A master as the pattern is drawn in place of the stroke; one that cannot be is a solid line, and the frame says why.
        let custom = line.pattern == 254
            && !shaft.is_empty()
            && match self.custom_line(line, shaft, page_scale, &Ink::Line(&paint, widths.drawn), who) {
                Ok(()) | Err(Why::Budget) => true,
                Err(why) => {
                    self.cx.note(SkipKind::CustomPattern, || format!("{}: line pattern 254 drawn solid: {}", who(), why.words()));
                    false
                }
            };
        if !shaft.is_empty() && !custom {
            let snapped = if snap { dash::on_pixel_middles(shaft, self.canvas.to_px()) } else { None };
            self.stroke_shaft(snapped.as_ref().unwrap_or(shaft), &plan, &bands, &paint);
        }
        if let Some(ends) = ends {
            if !ends.fill.is_empty() {
                self.canvas.fill(&ends.fill, &paint, false);
            }
            if !ends.fill_even_odd.is_empty() {
                self.canvas.fill(&ends.fill_even_odd, &paint, true);
            }
            // The inside of a hollow mark takes the shape's fill, under its outline; the fill is whole whatever the line's pattern (nothing of a mark is dashed).
            for region in &ends.hollow {
                self.draw_end_fill(fill, region, to_paper, end_widths.drawn * ppi, who);
            }
            if !ends.strokes.is_empty() {
                self.canvas.stroke(&ends.strokes, &mark_pen(end_widths), &paint);
            }
            self.draw_end_parts(&ends.parts, line, &paint, (end_widths, ppi), who);
        }
    }

    /// The shapes of DiaCraft line ends (`custom_end.rs`), one after the other: each filled, then outlined at its own width (no narrower than the target can show), in its own colour
    /// under the line's transparency, or in the line's paint when it keeps none. A layer's colour paints them as the line.
    fn draw_end_parts(&mut self, parts: &[ends::EndPart], line: &LineLook, paint: &Paint, size: (dash::Widths, f64), who: &dyn Fn() -> String) {
        let (widths, ppi) = size;
        for part in parts {
            // The line's transparency over the part's own.
            let tinted = |own: Option<diacraft_color::Rgba>| match own.filter(|_| !line.layered) {
                Some(c) => {
                    let alpha = u16::from(c.a) * u16::from(line.color.a) / 255;
                    Paint::Solid(diacraft_color::Rgba { a: u8::try_from(alpha).unwrap_or(u8::MAX), ..c })
                }
                None => paint.clone(),
            };
            if !part.fill.is_empty() {
                self.canvas.fill(&part.fill, &tinted(part.fill_color), true);
            }
            if !part.stroke.is_empty() {
                let (pen, clamped) = self.part_pen(part, widths, ppi);
                if clamped {
                    self.cx.note(SkipKind::StrokeClamped, || format!("{}: a line end's outline {} inches", who(), part.width));
                }
                self.canvas.stroke(&part.stroke, &pen, &tinted(part.stroke_color));
            }
        }
    }

    /// The pen of the outline of one shape of a DiaCraft line end, and whether its width was held to the widest a stroke is drawn: no narrower than the target can show, and a part of
    /// no width is drawn as the line's thinnest.
    fn part_pen(&self, part: &ends::EndPart, widths: dash::Widths, ppi: f64) -> (kurbo::Stroke, bool) {
        let mut width = part.width.max(self.hairline());
        let clamped = width * ppi > MAX_STROKE_PX;
        if clamped {
            width = MAX_STROKE_PX / ppi;
        }
        let width = if width > 0.0 { width } else { widths.drawn };
        let (cap, join) = dash::cap_and_join(part.cap);
        (kurbo::Stroke::new(width).with_caps(cap).with_join(join).with_miter_limit(dash::MITRE_LIMIT), clamped)
    }

    /// The shaft of a line: one stroke, or for a compound line a stroke for each band along the shaft offset to the band's side, as wide as the band and with the stroke's dashes and cap.
    fn stroke_shaft(&mut self, shaft: &BezPath, plan: &dash::StrokePlan, bands: &[dash::Band], paint: &Paint) {
        if bands.is_empty() {
            self.canvas.stroke(shaft, &plan.stroke, paint);
            return;
        }
        // The offset is as true as a tenth of a pixel.
        let tolerance = 0.1 / self.px_per_inch.max(1.0e-9);
        for band in bands {
            let path = dash::offset_path(shaft, band.offset, tolerance);
            if !path.is_empty() {
                let mut stroke = plan.stroke.clone();
                stroke.width = band.width;
                self.canvas.stroke(&path, &stroke, paint);
            }
        }
    }

    /// The line ends of a stroke whose path is `paper` (paper inches): the marks of the numbers, and the custom ends drawn from their masters.
    fn plan_ends(&mut self, line: &LineLook, paper: &BezPath, sizes: (dash::Widths, f64), who: &dyn Fn() -> String) -> Option<ends::Ends> {
        let widths = sizes.0;
        // A master as the end that cannot be drawn is number 4 at the cell's size, and says so.
        let custom = |n: i64| if n == 254 { 4 } else { n };
        if [line.begin_arrow, line.end_arrow].iter().any(|n| ends::is_unmeasured(*n)) {
            self.cx.note(SkipKind::LineEndApproximate, || format!("{}: a line end whose box no source measures", who()));
        }
        // A size class outside 0 to 6 is drawn as class 2, and the frame says so. A size with no mark to size is nothing to say: number 0, and any
        // number no art is drawn for, draw nothing (the custom end is drawn as a master, or as 4).
        let bad_size = |number: i64, size: i64| ends::size_is_standin(size) && ends::is_drawn(custom(number));
        if bad_size(line.begin_arrow, line.begin_size) || bad_size(line.end_arrow, line.end_size) {
            self.cx.note(SkipKind::LineEndApproximate, || format!("{}: a line end size class outside 0 to 6, drawn as class 2", who()));
        }
        let begin = self.choose_end(line.begin_arrow, line.begin_use.as_ref(), line.begin_size, sizes, who);
        let end = self.choose_end(line.end_arrow, line.end_use.as_ref(), line.end_size, sizes, who);
        let request = ends::Request {
            begin: begin.number,
            end: end.number,
            begin_size: line.begin_size,
            end_size: line.end_size,
            weight: widths.weight,
            see_through: line.color.a < 255,
            begin_custom: begin.custom,
            end_custom: end.custom,
        };
        let planned = ends::plan(paper, &request);
        // A path with no direction anywhere (every segment of no length) can hold no mark, and the frame says why.
        self.cx.note_n(SkipKind::LineEndNoDirection, planned.directionless, || {
            format!("{}: a line end left off a path with no direction (every segment has no length)", who())
        });
        let mut ends = planned.ends?;
        // A custom end is sized by the master and not by a table: it is held to what a target takes, as any path is.
        let margin = widths.drawn * self.px_per_inch.max(1.0e-9);
        let part_paths = ends.parts.iter_mut().flat_map(|p| {
            let margin = (p.width * self.px_per_inch.max(1.0e-9)).max(margin);
            [(&mut p.fill, margin), (&mut p.stroke, margin)]
        });
        for (path, margin) in [(&mut ends.fill_even_odd, margin), (&mut ends.strokes, margin)].into_iter().chain(part_paths) {
            if !path.is_empty() && matches!(self.canvas.check(path, margin), Err(Refused::OutOfRange)) {
                self.cx.note(SkipKind::OutOfRange, || format!("{}: a line end", who()));
                *path = BezPath::new();
            }
        }
        Some(ends)
    }

    /// What an end of a line is drawn as: its number, or a custom end drawn from its master. A custom end whose master cannot be drawn is number 4 and the frame says so
    /// One whose box has no height draws nothing and says nothing; one the work budget has no room for draws nothing.
    fn choose_end(
        &mut self,
        number: i64,
        used: Option<&std::sync::Arc<str>>,
        size: i64,
        sizes: (dash::Widths, f64),
        who: &dyn Fn() -> String,
    ) -> EndChoice {
        if number != 254 {
            return EndChoice { number, custom: None };
        }
        match self.custom_end(used, size, sizes, who) {
            Ok(custom) => EndChoice { number: 0, custom },
            Err(Refusal::Budget) => EndChoice { number: 0, custom: None },
            Err(_) => {
                self.cx.note(SkipKind::CustomLineEnd, || format!("{}: a master as a line end", who()));
                EndChoice { number: 4, custom: None }
            }
        }
    }

    /// The custom end `used` names, sized for a line of this weight at size class `size`: `Ok(None)` for an end that is not drawn (a weight of 0). The master's rows are counted before
    /// they are built and charged as work (a custom end is built again for each line that holds it), and a master past the caps costs nothing (`custom_end::survey`).
    fn custom_end(
        &mut self,
        used: Option<&std::sync::Arc<str>>,
        size: i64,
        sizes: (dash::Widths, f64),
        who: &dyn Fn() -> String,
    ) -> Result<Option<ends::CustomEnd>, Refusal> {
        let (widths, page_scale) = sizes;
        let master = used.and_then(|name| custom_end::master_named(self.cx.doc, name)).ok_or(Refusal::NotAnEnd)?;
        let survey = custom_end::survey(self.cx, master)?;
        if widths.weight <= 0.0 && !survey.scaled() {
            return Ok(None);
        }
        let units = (survey.shapes as u64).saturating_mul(WORK_PER_DRAWN_SHAPE).saturating_add((survey.rows as u64).saturating_mul(WORK_PER_END_ROW));
        if !self.charge(units, who) {
            return Err(Refusal::Budget);
        }
        let form = custom_end::build(self.cx, &survey, self.limits.max_rows.saturating_sub(self.rows))?;
        self.rows = self.rows.saturating_add(form.rows);
        match form.sizing(size, widths.weight, page_scale)? {
            Sizing::Nothing => Ok(None),
            Sizing::By(factor) => form.sized(factor).map(Some).ok_or(Refusal::Unusable),
        }
    }

    /// The shadow of the solid of a 3-D turn: of everything it covers, `outline` on paper.
    pub(crate) fn draw_solid_shadow(&mut self, sc: &ShapeCtx<'_>, shadow: &ShadowLook, outline: &BezPath, who: &dyn Fn() -> String) {
        // A shape of no size has no frame for the shadow to be placed by.
        if sc.to_paper.determinant().abs() <= 1.0e-12 {
            return;
        }
        let paths = Paths { fill: sc.to_paper.inverse() * outline.clone(), stroke: BezPath::new(), even_odd: false };
        self.draw_shadow(sc, shadow, &paths, (&FillLook::Solid(Rgba::BLACK), None), None, who);
    }

    /// A shadow behind the shape: its fill and its line, placed as the shadow says. **The shadow of a line with marks at its ends is the line as it is drawn** (the owner's ruling of
    /// 2026-12-08, our rule until the reference app's look is measured): the shaft shortened under each mark, and the marks. `ready` is the line made ready to be painted; it is `None`
    /// for a line with no marks, which casts its whole path, and for one that is out of view.
    fn draw_shadow(
        &mut self,
        sc: &ShapeCtx<'_>,
        shadow: &ShadowLook,
        paths: &Paths,
        look: (&FillLook, Option<&LineLook>),
        ready: Option<&PreparedLine>,
        who: &dyn Fn() -> String,
    ) {
        let cx = self.cx;
        let (fill, line) = look;
        let pin = (cx.num(&sc.sheet, "LocPinX"), cx.num(&sc.sheet, "LocPinY"));
        let local_shear = match shadow.kind {
            // A shear and squash that leaves the base line of the frame fixed.
            ShadowKind::Oblique => {
                let (sin, cos) = shadow.oblique.sin_cos();
                Affine::new([1.0, 0.0, shadow.scale * sin, shadow.scale * cos, 0.0, 0.0])
            }
            _ => Affine::IDENTITY,
        };
        let scale = if shadow.kind == ShadowKind::Oblique { 1.0 } else { shadow.scale };
        let pin_paper = sc.to_paper * kurbo::Point::new(pin.0, pin.1);
        // Scaled about the pin, then moved along the page's axes. The offset is on paper.
        let about_pin = Affine::translate((shadow.offset.0, shadow.offset.1))
            * Affine::translate(pin_paper.to_vec2())
            * Affine::scale(scale)
            * Affine::translate(-pin_paper.to_vec2());
        let place = about_pin * sc.to_paper * local_shear;
        // The same placement for what is on paper already, as the marks and the shortened shaft are: an oblique shadow's shear is in the shape's frame, so it is taken there and back.
        // A frame that cannot be turned back (a page of no scale to speak of) is not leaned.
        let on_paper = if shadow.kind == ShadowKind::Oblique && sc.to_paper.determinant().abs() > 1.0e-18 {
            about_pin * sc.to_paper * local_shear * sc.to_paper.inverse()
        } else {
            about_pin
        };
        let ppi = self.px_per_inch.max(1.0e-9);
        // A blur is a Gaussian whose standard deviation is the cell over 1.5 (a project rule: SHADOW_BLUR_DEVIATIONS). Its reach,
        // three deviations, is what the rasteriser pads the layer by, and so what the layer costs: it is cut to MAX_BLUR_SPREAD_PX pixels.
        // An infinite cell is cut the same way (`f64::min` of an infinity is the other number), and a cell that is not a number was read as 0.
        let wanted = shadow.blur / SHADOW_BLUR_DEVIATIONS;
        let widest = MAX_BLUR_SPREAD_PX / (3.0 * self.blur_px_per_inch());
        let cut = wanted > widest;
        let sigma = wanted.min(widest);
        let reach_px = 3.0 * sigma * ppi;
        let even_odd = paths.even_odd;
        let filled = !matches!(fill, FillLook::None);
        let fill_path = (filled && !paths.fill.is_empty()).then(|| place * paths.fill.clone());
        let fill_path = fill_path.filter(|p| matches!(self.canvas.check(p, reach_px), Ok(true)));
        let (stroke_path, marks) = match line.filter(|_| !paths.stroke.is_empty()) {
            Some(line) => self.shadow_of_line(sc, line, &paths.stroke, (place, on_paper), (ready, filled, reach_px), who),
            None => (None, Vec::new()),
        };
        if fill_path.is_none() && stroke_path.is_none() && marks.is_empty() {
            return;
        }
        let paint = Paint::Solid(shadow.color);
        let draw = |canvas: &mut T| {
            #[cfg(test)]
            crate::fault::strike(cx, cx.res.shape(&sc.at).map_or(0, |s| s.id), crate::fault::At::InLayer);
            if let Some(p) = &fill_path {
                canvas.fill(p, &paint, even_odd);
            }
            if let Some((p, s)) = &stroke_path {
                canvas.stroke(p, s, &paint);
            }
            for mark in &marks {
                match mark {
                    Cast::Fill(p, even_odd) => canvas.fill(p, &paint, *even_odd),
                    Cast::Stroke(p, pen) => canvas.stroke(p, pen, &paint),
                }
            }
        };
        // What the layer would cost, counted against the frame's pixels: the rasteriser keeps every layer until the frame is finished. A target
        // that cannot blur (an EMF) pays nothing, and an SVG's filter is a cost to the viewer much as a raster layer is to us.
        let cost = if sigma > 0.0 {
            let boxes = fill_path
                .iter()
                .map(|p| p.control_box())
                .chain(stroke_path.iter().map(|(p, s)| p.control_box().inflate(s.width, s.width)))
                .chain(marks.iter().map(Cast::bounds));
            let area = boxes.reduce(|a, b| a.union(b));
            area.map_or(0, |a| self.canvas.blur_layer_pixels(a, reach_px))
        } else {
            0
        };
        let room = self.blur_pixels.saturating_add(cost) <= MAX_BLUR_PIXELS_PER_FRAME;
        if sigma > 0.0 && sigma.is_finite() && self.blurs < MAX_BLURS_PER_FRAME && room && self.canvas.can_blur() {
            self.blurs += 1;
            self.blur_pixels = self.blur_pixels.saturating_add(cost);
            if cut {
                cx.note(SkipKind::ShadowApproximate, || {
                    let at = widest * SHADOW_BLUR_DEVIATIONS;
                    format!("{}: a blur of {} inches drawn as one of {at:.3} to bound its cost", who(), shadow.blur)
                });
            }
            self.canvas.blurred(sigma, draw);
        } else {
            if sigma > 0.0 {
                // A target that cannot blur flattens every blur; one that can runs out of room.
                let kind = if self.canvas.can_blur() { SkipKind::ShadowApproximate } else { SkipKind::BlurFlattened };
                cx.note(kind, || format!("{}: a blurred shadow drawn hard-edged", who()));
            }
            draw(self.canvas);
        }
    }

    /// What a shape's line (`local`, in the shape's frame) casts: the stroke of its path and, for a line with marks at its ends, of its shortened shaft instead, with what the marks
    /// cast. `placing` puts the shape's frame and what is on paper already where the shadow lies; `ready` is the line made ready, `filled` whether the shape has a fill and `reach_px`
    /// how far a blur reaches. What the target would not show is left out.
    fn shadow_of_line(
        &mut self,
        sc: &ShapeCtx<'_>,
        line: &LineLook,
        local: &BezPath,
        (place, on_paper): (Affine, Affine),
        (ready, filled, reach_px): (Option<&PreparedLine>, bool, f64),
        who: &dyn Fn() -> String,
    ) -> (Option<(BezPath, kurbo::Stroke)>, Vec<Cast>) {
        let ppi = self.px_per_inch.max(1.0e-9);
        // The line's own widths (the marks are outlined by them) and the pen its shadow is stroked with.
        let widths = dash::Widths::of(line.weight.min(MAX_STROKE_PX / ppi), self.hairline());
        let pen = dash::plan(widths, 1, line.cap, 0.0, ppi).stroke;
        let margin = pen.width * ppi + reach_px;
        let whole = place * local.clone();
        let whole_seen = matches!(self.canvas.check(&whole, margin), Ok(true));
        // A line out of view was not made ready, and its shadow may be in view all the same.
        let planned = if ready.is_none() && whole_seen { self.ends_out_of_view(sc, line, local, widths, who) } else { None };
        let ends = match ready {
            Some(ready) => ready.ends.as_ref(),
            None => planned.as_ref(),
        };
        let Some(ends) = ends else {
            return (whole_seen.then_some((whole, pen)), Vec::new());
        };
        let shaft = on_paper * ends.shaft.clone();
        let shaft = matches!(self.canvas.check(&shaft, margin), Ok(true)).then_some((shaft, pen));
        (shaft, self.shadow_marks(ends, on_paper, filled, (widths, reach_px), who))
    }

    /// The marks of a line that is wholly out of view, which [`Frame::prepare_line`] left unplanned, for the shadow that is not out of view. `None` for a line with no marks and for one
    /// that is not just out of view (an out-of-range outline has none, and its painting has said it is left out).
    fn ends_out_of_view(
        &mut self,
        sc: &ShapeCtx<'_>,
        line: &LineLook,
        local: &BezPath,
        widths: dash::Widths,
        who: &dyn Fn() -> String,
    ) -> Option<ends::Ends> {
        if !line.has_ends() {
            return None;
        }
        let paper = sc.to_paper * local.clone();
        if !matches!(self.canvas.check(&paper, widths.drawn * self.px_per_inch.max(1.0e-9)), Ok(false)) {
            return None;
        }
        self.plan_ends(line, &paper, (widths, sc.page.scale), who)
    }

    /// What the marks at a line's ends cast, in the order [`Frame::paint_line`] paints them: the solid parts, the filled sections of a custom end, the insides of the hollow parts, the
    /// outlines, and the shapes of a DiaCraft end. **A hollow part's inside casts only where the shape has a fill** (`filled`); with none, what is behind shows inside the mark, and only
    /// its outline casts. Each is put on paper as the shadow places the shape (`on_paper`) and dropped when the target would not show it within `reach_px`, the blur's reach. `widths`
    /// are the line's own, which the marks are outlined by.
    fn shadow_marks(
        &mut self,
        ends: &ends::Ends,
        on_paper: Affine,
        filled: bool,
        (widths, reach_px): (dash::Widths, f64),
        who: &dyn Fn() -> String,
    ) -> Vec<Cast> {
        let ppi = self.px_per_inch.max(1.0e-9);
        let place = |path: &BezPath| on_paper * path.clone();
        let mut casts = vec![Cast::Fill(place(&ends.fill), false), Cast::Fill(place(&ends.fill_even_odd), true)];
        // One fill for each closed part, as when the line is painted, and counted as work before it is made.
        if filled && !ends.hollow.is_empty() {
            let parts = u64::try_from(ends.hollow.len()).unwrap_or(u64::MAX);
            if self.charge(parts.saturating_mul(WORK_PER_END_FILL), who) {
                casts.extend(ends.hollow.iter().map(|region| Cast::Fill(place(region), true)));
            }
        }
        casts.push(Cast::Stroke(place(&ends.strokes), mark_pen(widths)));
        for part in &ends.parts {
            casts.push(Cast::Fill(place(&part.fill), true));
            if !part.stroke.is_empty() {
                // A width that is held to the widest a stroke is drawn is said where the line is painted.
                let (pen, _) = self.part_pen(part, widths, ppi);
                casts.push(Cast::Stroke(place(&part.stroke), pen));
            }
        }
        casts.retain(|cast| {
            let (path, margin) = match cast {
                Cast::Fill(path, _) => (path, reach_px),
                Cast::Stroke(path, pen) => (path, pen.width * ppi + reach_px),
            };
            matches!(self.canvas.check(path, margin), Ok(true))
        });
        casts
    }
}

/// One piece of the shadow of a line's marks, on paper.
enum Cast {
    /// A path to fill, by the odd-crossings rule when the flag is set.
    Fill(BezPath, bool),
    Stroke(BezPath, kurbo::Stroke),
}

impl Cast {
    /// The box of what is painted, in paper inches, for the cost of a blurred layer.
    fn bounds(&self) -> Rect {
        match self {
            Cast::Fill(path, _) => path.control_box(),
            Cast::Stroke(path, pen) => path.control_box().inflate(pen.width, pen.width),
        }
    }
}

/// The pen of the outlines of a numbered mark: round, as wide as the line's own widths say.
fn mark_pen(widths: dash::Widths) -> kurbo::Stroke {
    kurbo::Stroke::new(widths.drawn).with_caps(kurbo::Cap::Round).with_join(kurbo::Join::Round)
}

/// A line made ready to paint, and to be part of a silhouette.
pub(crate) struct PreparedLine {
    /// The path on paper, cut to the view if it had to be.
    paper: BezPath,
    /// The weight drawn, in paper inches: the cell's (and a sketch's added weight), or the widest a stroke is drawn.
    weight: f64,
    widths: dash::Widths,
    /// The widths the marks at the ends are sized and outlined by: the drawn width, a sketch's added weight included.
    end_widths: dash::Widths,
    ends: Option<ends::Ends>,
}

/// What an end of a line is drawn as: the number of a mark, or a custom end drawn from its master in place of one (`plan_ends`).
struct EndChoice {
    number: i64,
    custom: Option<ends::CustomEnd>,
}

/// What the drawing of one shape needs to know about it.
pub(crate) struct ShapeCtx<'p> {
    page: &'p PageCtx,
    pub(crate) at: ShapeRef,
    pub(crate) sheet: SheetRef,
    /// The shape's frame to paper inches.
    pub(crate) to_paper: Affine,
    depth: usize,
    layer: Option<LayerColour>,
}

impl<'p> ShapeCtx<'p> {
    /// The page's scale: paper inches to a drawing unit.
    pub(crate) fn page_scale(&self) -> f64 {
        self.page.scale
    }

    /// The same shape, its frame taken to paper inches by `to_paper`: a turned face.
    pub(crate) fn placed(&self, to_paper: Affine) -> ShapeCtx<'p> {
        ShapeCtx { page: self.page, at: self.at.clone(), sheet: self.sheet.clone(), to_paper, depth: self.depth, layer: self.layer }
    }
}

/// The outlines of a fill in the shape's frame: the true one, whose box lays a gradient and places a pattern, and the one a sketch paints in its place
/// where there is one.
type Outlines<'a> = (&'a BezPath, Option<&'a BezPath>);

/// What a copy of a pattern's tile is painted with: its shapes' own colours under an alpha (a fill pattern), or the line's paint at the line's width.
enum Ink<'p> {
    Own(u8),
    Line(&'p Paint, f64),
}

/// The fill ring and the stroke path of a shape, in its own frame, and whether the fill is by the odd-crossings rule (else the winding rule).
struct Paths {
    fill: BezPath,
    stroke: BezPath,
    even_odd: bool,
}

/// The length of a path, in its own units.
fn path_length(path: &BezPath) -> f64 {
    path.segments().map(|seg| seg.arclen(1.0e-3)).sum()
}

/// A shape's transform to its parent's frame: minus the local pin, flipped, turned counterclockwise, plus the pin.
pub(crate) fn local_transform(cx: &Cx<'_, '_>, at: &SheetRef) -> Affine {
    let finite = |n: f64| if n.is_finite() { n } else { 0.0 };
    let (pin_x, pin_y) = (finite(cx.num(at, "PinX")), finite(cx.num(at, "PinY")));
    let (loc_x, loc_y) = (finite(cx.num(at, "LocPinX")), finite(cx.num(at, "LocPinY")));
    let angle = finite(cx.num(at, "Angle"));
    let flip_x = if cx.flag(at, "FlipX", false) { -1.0 } else { 1.0 };
    let flip_y = if cx.flag(at, "FlipY", false) { -1.0 } else { 1.0 };
    Affine::translate((pin_x, pin_y)) * Affine::rotate(angle) * Affine::scale_non_uniform(flip_x, flip_y) * Affine::translate((-loc_x, -loc_y))
}

/// The most characters of a panic's own words that a sample keeps.
const MAX_BUG_CHARS: usize = 200;

/// What a caught panic said: its message when it had one, cut short.
pub(crate) fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    let text = payload.downcast_ref::<&str>().map(|s| (*s).to_owned()).or_else(|| payload.downcast_ref::<String>().cloned());
    match text {
        Some(text) => text.chars().take(MAX_BUG_CHARS).collect(),
        None => "a panic with no message".to_owned(),
    }
}
