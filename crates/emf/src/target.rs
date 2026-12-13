//! The EMF writer: a [`Target`] that writes what the walk of a page says as EMF records.
//!
//! **State**. The writer keeps its own copy of the drawing state the file sets (the fill rule, the text colour, the
//! mitre limit and the objects selected), and a stack of it in step with the file's saves. Pens use slots 1 and 2, brushes 3 and 4 and fonts 5
//! and 6: a new object goes in its kind's other slot, is selected, and only then is the old one deleted, so a selected object is never deleted.
//! Before every save, every restore and the end, the stock objects are selected and the live ones deleted, so no saved state names an object
//! the writer has deleted.
//!
//! **A fill and its line as one**: an opaque solid fill is held back until the next call, so that the outline that follows it on
//! the same path is painted with it by one `EMR_POLYGON16`.
//!
//! **Lines are not stroked paths**: a program that breaks the picture into shapes drops `EMR_STROKEPATH` and
//! `EMR_STROKEANDFILLPATH`, so the writer writes neither. A line whose caps and join are all round and that has no dashes is drawn by a LOGPEN
//! (`EMR_CREATEPEN`), which the reference diagramming program keeps when it ungroups the picture (owner ruling 2026-11-30, Q41
//! (a)): a `EMR_POLYLINE16` (or `EMR_POLYLINE` when a point needs 32 bits), a curve an `EMR_POLYBEZIER16`, and a closed, line-only shape both
//! filled and outlined an `EMR_POLYGON16` with the brush and the pen selected.
//!
//! **Every other line is its filled outline** (owner ruling 2026-11-30, Q47 (a)): a flat or square cap, a mitre or bevel join, or a
//! dash pattern needs a geometric pen, whose shapes that program's Ungroup drops. The line's path (a dashed line's dashes laid out by kurbo's
//! dashing as the renderer lays them out, all of them the open figures of one path) is stroked by kurbo, made free of overlaps by the
//! path library's union under the non-zero rule (within the budget it shares), flattened, rounded to whole twips and put in fixed
//! bytes (`path::outline`), then written as one `EMR_POLYGON16` or `EMR_POLYPOLYGON16` (or their 32-bit forms) with a brush of the line's
//! colour, `WINDING` and the stock `NULL_PEN`; past 16,000 points as a path bracket filled by `EMR_FILLPATH`. No pen is geometric: the
//! writer writes no `EMR_EXTCREATEPEN` and no `EMR_SETMITERLIMIT`. A see-through or gradient line is the same outline, filled.
//!
//! **EMF+ Dual** (section I, `dual`): each call writes its EMF+ records in a comment before its GDI records, or opens a GetDC section for an
//! item drawn by GDI only. The GDI records are the same as in a file that is not Dual, so a reader without EMF+ draws the same picture.

use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_render::export::{ExportError, TextMode};
use diacraft_render::{Paint, Pixmap, Target, TextRun};
use kurbo::{Affine, BezPath, Cap, Join, PathEl, Stroke, StrokeOpts};

use crate::dual::{Dual, PlusFill, Unions};
use crate::limits::{
    MAX_BYTES, MAX_CLIP_POINTS, MAX_CLIPS, MAX_CURVE_POINTS, MAX_INCHES, MAX_LINE_POINTS, MAX_OUTLINE_POINTS, MAX_SAVES, PIXELS_PER_INCH,
    TWIPS_PER_INCH, TWIPS_PER_PIXEL,
};
use crate::num::{color_ref, frame_edge, next_slot, over, round_within};
use crate::path::{self, Figure, Outline, Plan, in_twips};
use crate::records::{Out, ty};
use crate::scene::{ClipArea, Piece, Scene, Under, over_gradient};
use crate::text::Written;
use crate::{EmfArea, EmfOptions, NOTHING_DRAWN, Refusal};

/// Stock objects (MS-EMF §2.1.31).
pub(crate) const NULL_PEN: u32 = 0x8000_0008;
pub(crate) const NULL_BRUSH: u32 = 0x8000_0005;
pub(crate) const DEVICE_DEFAULT_FONT: u32 = 0x8000_000E;

/// The first slot of each kind of object; the second is the next.
const PEN_SLOT: u32 = 1;
const BRUSH_SLOT: u32 = 3;
pub(crate) const FONT_SLOT: u32 = 5;

/// `ALTERNATE` and `WINDING` (MS-EMF §2.1.27).
const ALTERNATE: u32 = 1;
const WINDING: u32 = 2;

/// The pen style of the one kind of pen the writer makes (MS-EMF §2.1.25): a LOGPEN's, whose caps and join are round.
const PS_SOLID: u32 = 0;

/// How finely a line's outline follows its curves, in twips.
const OUTLINE_TOLERANCE: f64 = 0.25;

/// The shortest dash period the writer dashes a line by, in twips: a pattern shorter than this is drawn solid.
const MIN_DASH_PERIOD: f64 = 0.01;

/// The shortest mark of a dash under a round or square cap, in twips. A dot (a mark of 0, or nearly) is written this long, so that its ends
/// round to two points (a dash of at least √2 twips does, whatever its angle) and every program draws its cap: a path of one point may draw
/// nothing.
const MIN_DOT: f64 = 2.0;

/// The fewest points of a line's outline a dash gives: a dash counts as this many before the outline is made.
pub(crate) const OUTLINE_POINTS_PER_DASH: u64 = 4;

/// The state the file sets that the writer keeps a copy of. `None` is not known: the player's own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct State {
    fill_mode: Option<u32>,
    text_color: Option<u32>,
}

/// A save of the file (`EMR_SAVEDC`): the state to bring back at its restore, whether the stock `NULL_PEN` and `NULL_BRUSH` were selected
/// (a restore selects again the objects selected at the save), and the points of the clip set under it.
struct Saved {
    state: State,
    null_pen: bool,
    null_brush: bool,
    clip_points: u64,
}

/// A clip pushed and not yet popped.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Clip {
    /// A save and a clip path in the file.
    Saved,
    /// A clip that leaves nothing: nothing is written for it, and nothing until its pop.
    Nothing,
}

/// A pen: its width in twips and colour. Every pen is a LOGPEN of `PS_SOLID`, whose caps and join are round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PenKey {
    width: u32,
    color: u32,
}

/// An opaque solid fill held back for the line that may follow it, and its EMF+ form, which goes in the line's comment.
struct Held {
    path: BezPath,
    plan: Plan,
    color: Rgba,
    even_odd: bool,
    /// The one piece of a see-through fill, its colour already mixed: it hides no run of text.
    see_through: bool,
    plus: PlusFill,
}

/// How a line's dashes are drawn.
pub(crate) enum Dashing {
    Solid,
    /// Dashed by the writer: the pattern (an even number of entries) and its offset, in twips.
    Dashed(Vec<f64>, f64),
}

/// The writer. See the module documentation.
pub struct EmfTarget {
    pub(crate) out: Out,
    /// The EMF+ half of a Dual file, or `None`.
    pub(crate) dual: Option<Dual>,
    pub(crate) to_px: Affine,
    width: u32,
    height: u32,
    /// Twips to a paper inch.
    pub(crate) scale: f64,
    pub(crate) text: TextMode,
    pen: Option<(u32, PenKey)>,
    brush: Option<(u32, u32)>,
    /// Whether the stock `NULL_BRUSH` is selected: a polygon that is only outlined must not fill.
    null_brush: bool,
    /// Whether the stock `NULL_PEN` is selected: a line's outline is filled and must not be outlined again.
    null_pen: bool,
    pub(crate) font: Option<(u32, crate::text::FontKey)>,
    state: State,
    saved: Vec<Saved>,
    clips: Vec<Clip>,
    nothing: usize,
    held: Option<Held>,
    pub(crate) clips_written: u64,
    clip_points: u64,
    pub(crate) picture_pixels: u64,
    pub(crate) painted: bool,
    /// What has been drawn, for the see-through fills to come (as amends it).
    pub(crate) scene: Scene,
    /// The budget of the unions of fills and of lines' outlines.
    pub(crate) unions: Unions,
}

impl EmfTarget {
    /// A writer of `area`: the header and the prologue are written at once. Refused when the area is past
    /// [`MAX_INCHES`] a side.
    pub fn new(area: &EmfArea, options: &EmfOptions) -> Result<EmfTarget, ExportError> {
        let (w, h) = area.pixels().ok_or(ExportError::NoPageSize)?;
        let side = f64::from(MAX_INCHES * PIXELS_PER_INCH);
        if w > side || h > side {
            let ppi = f64::from(PIXELS_PER_INCH);
            return Err(ExportError::TooLarge(Refusal::Area(w / ppi, h / ppi).words()));
        }
        // Within 19,200, so the casts hold.
        let (width, height) = (w as u32, h as u32);
        let cap = options.max_bytes.min(MAX_BYTES);
        let mut t = EmfTarget {
            out: if options.dual { Out::new_dual(cap) } else { Out::new(cap) },
            dual: options.dual.then(Dual::default),
            to_px: area.to_twips(),
            width,
            height,
            scale: TWIPS_PER_INCH,
            text: options.text,
            pen: None,
            brush: None,
            null_brush: false,
            null_pen: false,
            font: None,
            state: State::default(),
            saved: Vec::new(),
            clips: Vec::new(),
            nothing: 0,
            held: None,
            clips_written: 0,
            clip_points: 0,
            picture_pixels: 0,
            painted: false,
            scene: Scene::default(),
            unions: Unions::default(),
        };
        t.header();
        if t.dual.is_some() {
            // The EMF+ header alone in the first comment, the prologue, the settings and the first GetDC section.
            let dpi = if options.logical_dpi == 0 { PIXELS_PER_INCH } else { options.logical_dpi.min(100_000) };
            t.plus_start(dpi);
        } else {
            t.prologue();
        }
        Ok(t)
    }

    /// The picture's width and height in pixels of the reference device.
    pub fn pixels(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// The width and height in twips: 15 to a pixel.
    pub(crate) fn twips(&self) -> (u32, u32) {
        (self.width.saturating_mul(TWIPS_PER_PIXEL), self.height.saturating_mul(TWIPS_PER_PIXEL))
    }

    fn header(&mut self) {
        let (w, h) = (self.width, self.height);
        let Some(mut r) = self.out.rec(ty::HEADER, 100) else {
            return;
        };
        r.i32(0).i32(0).i32(w.saturating_sub(1) as i32).i32(h.saturating_sub(1) as i32);
        r.i32(0).i32(0).i32(frame_edge(w)).i32(frame_edge(h));
        // ` EMF`, the version, and the bytes and records written at the end.
        r.u32(0x464D_4520).u32(0x0001_0000).u32(0).u32(0);
        r.u16(7).u16(0);
        r.u32(0).u32(0).u32(0);
        // The reference device: 1920 by 1440 pixels in 508 by 381 millimetres, 96 to the inch.
        r.i32(1920).i32(1440).i32(508).i32(381);
        r.u32(0).u32(0).u32(0);
        r.u32(508_000).u32(381_000);
    }

    /// The prologue: written after the header, and again at the start of each GetDC section.
    pub(crate) fn prologue(&mut self) {
        let (tw, th) = self.twips();
        let (w, h) = (self.width, self.height);
        self.out.simple(ty::SETMAPMODE, &[8]);
        self.out.simple(ty::SETWINDOWEXTEX, &[tw, th]);
        self.out.simple(ty::SETWINDOWORGEX, &[0, 0]);
        self.out.simple(ty::SETVIEWPORTEXTEX, &[w, h]);
        self.out.simple(ty::SETVIEWPORTORGEX, &[0, 0]);
        self.out.simple(ty::SETBKMODE, &[1]);
        self.out.simple(ty::SETTEXTALIGN, &[0x18]);
        self.out.simple(ty::SETSTRETCHBLTMODE, &[3]);
    }

    /// The file, or why there is none.
    pub fn finish(mut self) -> Result<Vec<u8>, ExportError> {
        self.flush();
        self.rewind(0);
        self.plus_close();
        self.clean_up();
        self.plus_end();
        self.out.simple(ty::EOF, &[0, 16, 20]);
        if let Some(why) = self.out.refused.take() {
            return Err(ExportError::TooLarge(why.words()));
        }
        if !self.painted {
            return Err(ExportError::Encode(NOTHING_DRAWN.to_owned()));
        }
        let (bytes, records) = (u32::try_from(self.out.len()).unwrap_or(u32::MAX), self.out.records());
        self.out.patch(48, bytes);
        self.out.patch(52, records);
        Ok(self.out.into_bytes())
    }

    /// Whether anything can be drawn now: the file is not refused and no clip leaves nothing.
    pub(crate) fn drawing(&self) -> bool {
        self.out.ok() && self.nothing == 0
    }

    // ---- State ----

    /// The fill rule, the text colour and the stock objects selected are the player's own again: at the start of a GetDC section,
    /// which a player of EMF+ starts in its own state, so `NULL_PEN` and `NULL_BRUSH` are selected again when needed.
    pub(crate) fn forget_state(&mut self) {
        self.state = State::default();
        self.null_pen = false;
        self.null_brush = false;
    }

    fn set_fill_mode(&mut self, even_odd: bool) {
        let m = if even_odd { ALTERNATE } else { WINDING };
        if self.state.fill_mode != Some(m) {
            self.out.simple(ty::SETPOLYFILLMODE, &[m]);
            self.state.fill_mode = Some(m);
        }
    }

    pub(crate) fn set_text_color(&mut self, color: u32) {
        if self.state.text_color != Some(color) {
            self.out.simple(ty::SETTEXTCOLOR, &[color]);
            self.state.text_color = Some(color);
        }
    }

    fn select_brush(&mut self, color: u32) {
        if !self.null_brush && matches!(self.brush, Some((_, c)) if c == color) {
            return;
        }
        let old = self.brush.map(|b| b.0);
        let slot = next_slot(BRUSH_SLOT, old);
        self.out.simple(ty::CREATEBRUSHINDIRECT, &[slot, 0, color, 0]);
        self.out.simple(ty::SELECTOBJECT, &[slot]);
        if let Some(old) = old {
            self.out.simple(ty::DELETEOBJECT, &[old]);
        }
        self.brush = Some((slot, color));
        self.null_brush = false;
    }

    /// Selects the stock `NULL_BRUSH` and deletes the live brush, so that a shape drawn for its pen alone is not filled.
    fn select_brush_null(&mut self) {
        if self.null_brush {
            return;
        }
        let old = self.brush.take().map(|b| b.0);
        self.out.simple(ty::SELECTOBJECT, &[NULL_BRUSH]);
        if let Some(old) = old {
            self.out.simple(ty::DELETEOBJECT, &[old]);
        }
        self.null_brush = true;
    }

    fn select_pen(&mut self, key: PenKey) {
        if matches!(&self.pen, Some((_, k)) if *k == key) {
            return;
        }
        let old = self.pen.as_ref().map(|p| p.0);
        let slot = next_slot(PEN_SLOT, old);
        // A round cap and join is what `CreatePen` makes itself, and the reference diagramming program keeps its LOGPEN when it ungroups the
        // picture (owner ruling 2026-11-30, Q41 (a)). The width is in twips; GDI reads 1 (or 0) as a cosmetic one-pixel pen, which
        // is the hairline the renderer draws.
        if let Some(mut r) = self.out.rec(ty::CREATEPEN, 20) {
            r.u32(slot).u32(PS_SOLID).i32(i32::try_from(key.width).unwrap_or(i32::MAX)).i32(0).u32(key.color);
        }
        self.out.simple(ty::SELECTOBJECT, &[slot]);
        if let Some(old) = old {
            self.out.simple(ty::DELETEOBJECT, &[old]);
        }
        self.pen = Some((slot, key));
        self.null_pen = false;
    }

    /// Selects the stock `NULL_PEN`, unless it is selected already, and deletes the live pen, so that a line's outline is filled and not
    /// outlined and the writer never holds a pen it does not have selected.
    fn select_pen_null(&mut self) {
        if self.null_pen {
            return;
        }
        let old = self.pen.take().map(|p| p.0);
        self.out.simple(ty::SELECTOBJECT, &[NULL_PEN]);
        if let Some(old) = old {
            self.out.simple(ty::DELETEOBJECT, &[old]);
        }
        self.null_pen = true;
    }

    /// Selects `key`'s font, made in the other font slot if it is not the one in use.
    pub(crate) fn select_font(&mut self, key: crate::text::FontKey) {
        if matches!(&self.font, Some((_, k)) if *k == key) {
            return;
        }
        let old = self.font.as_ref().map(|f| f.0);
        let slot = next_slot(FONT_SLOT, old);
        crate::text::write_font(&mut self.out, slot, &key);
        self.out.simple(ty::SELECTOBJECT, &[slot]);
        if let Some(old) = old {
            self.out.simple(ty::DELETEOBJECT, &[old]);
        }
        self.font = Some((slot, key));
    }

    /// Selects the stock object of each kind held live and deletes the live one, pen, brush, font.
    pub(crate) fn clean_up(&mut self) {
        if let Some((slot, _)) = self.pen.take() {
            self.out.simple(ty::SELECTOBJECT, &[NULL_PEN]);
            self.out.simple(ty::DELETEOBJECT, &[slot]);
            self.null_pen = true;
        }
        if let Some((slot, _)) = self.brush.take() {
            self.out.simple(ty::SELECTOBJECT, &[NULL_BRUSH]);
            self.out.simple(ty::DELETEOBJECT, &[slot]);
            self.null_brush = true;
        }
        self.release_font();
    }

    /// Selects the stock font and deletes the live one, if one is live (the font's part). A run above 12 pt is written with a
    /// font of its own on each side of a change of the map.
    pub(crate) fn release_font(&mut self) {
        if let Some((slot, _)) = self.font.take() {
            self.out.simple(ty::SELECTOBJECT, &[DEVICE_DEFAULT_FONT]);
            self.out.simple(ty::DELETEOBJECT, &[slot]);
        }
    }

    /// `EMR_SETVIEWPORTEXTEX` for units of `twips` twips each: the picture's size in pixels times `twips`, which maps the window extent in
    /// twips so that one unit is `twips` / 15 pixels on each axis. `twips` 1 gives the prologue's map back. The most `twips` is 202 and
    /// the longest side 19,200 pixels, so nothing wraps.
    pub(crate) fn set_text_units(&mut self, twips: u32) {
        let extent = [self.width.saturating_mul(twips), self.height.saturating_mul(twips)];
        self.out.simple(ty::SETVIEWPORTEXTEX, &extent);
    }

    /// `EMR_SAVEDC` after the clean-up, or false (the file refused) past [`MAX_SAVES`].
    pub(crate) fn save(&mut self) -> bool {
        if self.saved.len() >= MAX_SAVES {
            self.out.refuse(Refusal::Saves);
            return false;
        }
        self.clean_up();
        self.out.simple(ty::SAVEDC, &[]);
        self.saved.push(Saved { state: self.state, null_pen: self.null_pen, null_brush: self.null_brush, clip_points: 0 });
        self.out.ok()
    }

    /// `EMR_RESTOREDC` of the last save, after the clean-up; the state is the save's again.
    pub(crate) fn restore(&mut self) {
        self.clean_up();
        if let Some(mut r) = self.out.rec(ty::RESTOREDC, 4) {
            r.i32(-1);
        }
        if let Some(s) = self.saved.pop() {
            self.state = s.state;
            (self.null_pen, self.null_brush) = (s.null_pen, s.null_brush);
            self.clip_points = self.clip_points.saturating_sub(s.clip_points);
        }
    }

    /// Clips what follows to `path` through `m` (by odd crossings when `even_odd`), under the save just made: the clip's caps, then the fill
    /// rule, the path and `EMR_SELECTCLIPPATH` with `RGN_AND`. False when a cap refused it.
    pub(crate) fn clip_to(&mut self, path: &BezPath, m: Affine, plan: &Plan, even_odd: bool) -> bool {
        if self.clips_written.saturating_add(2) > MAX_CLIPS {
            self.out.refuse(Refusal::Clips);
            return false;
        }
        let in_force = self.clip_points.saturating_add(plan.points);
        if in_force > MAX_CLIP_POINTS {
            self.out.refuse(Refusal::ClipPoints);
            return false;
        }
        self.set_fill_mode(even_odd);
        if !self.write_path(path.elements(), m, plan) {
            return false;
        }
        // The reader keeps each new clip with all its parts: charged again here, so that it reads back with no cap reached. It keeps the clip
        // once as it is set and once more when an item is cut by it, and works through the path and through both clips it combines.
        if !self.out.charge_points(in_force)
            || !self.out.charge_reader(in_force.saturating_mul(2), plan.points.saturating_mul(2).saturating_add(self.clip_points).saturating_add(2))
        {
            return false;
        }
        self.out.simple(ty::SELECTCLIPPATH, &[1]);
        self.clips_written += 1;
        self.clip_points = in_force;
        if let Some(s) = self.saved.last_mut() {
            s.clip_points = s.clip_points.saturating_add(plan.points);
        }
        self.out.ok()
    }

    /// Charges and writes the path of `els` through `m` as a path bracket. False when its points pass the cap.
    pub(crate) fn write_path(&mut self, els: &[PathEl], m: Affine, plan: &Plan) -> bool {
        if !self.out.charge_points(plan.points) {
            return false;
        }
        path::write(&mut self.out, els.iter().copied(), m);
        self.out.ok()
    }

    /// Writes a painting record of type `kind` with a box, for a path of `points`.
    fn paint(&mut self, kind: u32, bbox: [i32; 4], points: u64) {
        // The reader keeps the path's points again for the item, and works through the path.
        if !self.out.charge_reader(points, points.saturating_add(1)) {
            return;
        }
        if let Some(mut r) = self.out.rec(kind, 16) {
            r.i32(bbox[0]).i32(bbox[1]).i32(bbox[2]).i32(bbox[3]);
        }
        self.painted = true;
    }

    // ---- Fills ----

    /// Writes the fill held back, if there is one.
    fn flush(&mut self) {
        if let Some(h) = self.held.take() {
            self.begin_fill(&h.plus);
            self.held_fill(&h);
        }
    }

    /// The GDI records of a held fill written alone.
    fn held_fill(&mut self, h: &Held) {
        if h.see_through {
            self.scene.begin_pieces();
        }
        self.solid_fill(&h.path, self.to_px, &h.plan, h.color, h.even_odd);
        if h.see_through {
            self.scene.end_pieces();
        }
    }

    /// An opaque solid fill: the fill rule, the brush, the path, `EMR_FILLPATH`; kept in the scene.
    fn solid_fill(&mut self, path: &BezPath, m: Affine, plan: &Plan, color: Rgba, even_odd: bool) {
        let Some(bbox) = plan.bbox else {
            return;
        };
        self.set_fill_mode(even_odd);
        self.select_brush(color_ref(color));
        if self.write_path(path.elements(), m, plan) {
            self.paint(ty::FILLPATH, bbox, plan.points);
            self.scene.fill(in_twips(path, m), even_odd, Under::Solid(color));
        }
    }

    /// A see-through fill as it was before a change, kept only for its piece over a picture, which has no one colour to mix over: a
    /// save, the path as a clip, one pixel of the colour blended over the path's box, and the restore.
    fn blended(&mut self, path: &BezPath, m: Affine, plan: &Plan, c: Rgba, even_odd: bool) {
        let Some(bbox) = plan.bbox else {
            return;
        };
        if !self.save() {
            return;
        }
        if self.clip_to(path, m, plan, even_odd) {
            crate::picture::blend_pixel(self, bbox, c);
        }
        self.restore();
    }

    /// A see-through fill (as amends it): opaque pieces, each its colour mixed over what lies under it
    /// ([`crate::scene`]), then the text under it drawn again over it. Past a cap it is one piece, its colour over white (the stopgap). With
    /// `hold` (a fill the walk asked for, and its EMF+ form), a fill that is one piece of one colour, with no text to draw again, waits for its
    /// line as an opaque fill does; any other writes its EMF+ form before its pieces. Without, it is a part of another item.
    fn see_through(&mut self, path: &BezPath, m: Affine, plan: &Plan, c: Rgba, even_odd: bool, hold: Option<PlusFill>) {
        let twips = in_twips(path, m);
        let pieces = self.scene.cut(&twips, even_odd).unwrap_or_else(|_| vec![Piece { path: None, under: None }]);
        let texts = self.scene.texts_under(&twips);
        if let Some(plus) = hold {
            if texts.is_empty()
                && let [Piece { path: None, under }] = pieces.as_slice()
                && let Some(color) = solid_over(c, under.as_ref())
            {
                self.held = Some(Held { path: path.clone(), plan: *plan, color, even_odd, see_through: true, plus });
                return;
            }
            // The EMF+ fill blends the see-through colour over what lies under it; the GDI pieces follow.
            self.begin_fill(&plus);
        }
        // What lies over nothing first, then up the layers: the pieces do not overlap, so the order is the painter's. No piece hides a run of
        // text.
        self.scene.begin_pieces();
        for piece in pieces.iter().rev() {
            match &piece.path {
                None => self.piece(path, m, plan, piece.under.as_ref(), c, even_odd),
                Some(p) => {
                    if let Some(pp) = path::plan(p.iter(), Affine::IDENTITY) {
                        self.piece(p, Affine::IDENTITY, &pp, piece.under.as_ref(), c, even_odd);
                    }
                }
            }
        }
        self.scene.end_pieces();
        if !texts.is_empty() {
            self.redraw_texts(&twips, even_odd, c, &texts);
        }
    }

    /// One piece of a see-through fill of `c`, over `under`.
    fn piece(&mut self, path: &BezPath, m: Affine, plan: &Plan, under: Option<&Under>, c: Rgba, even_odd: bool) {
        match under {
            Some(Under::Gradient(g, paint_m)) => crate::gradient::fill(self, path, m, plan, &over_gradient(c, g), even_odd, *paint_m),
            Some(Under::Picture) => self.blended(path, m, plan, c, even_odd),
            _ => {
                if let Some(color) = solid_over(c, under) {
                    self.solid_fill(path, m, plan, color, even_odd);
                }
            }
        }
    }

    /// The runs of text under a see-through fill `f` (twips), drawn again over it, clipped to it, each in its colour with the fill's laid over.
    fn redraw_texts(&mut self, f: &BezPath, even_odd: bool, c: Rgba, texts: &[Arc<Written>]) {
        let Some(plan) = path::plan(f.iter(), Affine::IDENTITY) else {
            return;
        };
        if plan.bbox.is_none() || !self.save() {
            return;
        }
        if self.clip_to(f, Affine::IDENTITY, &plan, even_odd) {
            for w in texts {
                crate::text::redraw(self, w, over(c, w.color));
            }
        }
        self.restore();
    }

    /// Fills `path` (taken to twips by `m`) with a colour: nothing for alpha 0, opaque, or see-through by its alpha.
    pub(crate) fn fill_color(&mut self, path: &BezPath, m: Affine, c: Rgba, even_odd: bool) {
        if c.a == 0 || !self.drawing() {
            return;
        }
        let Some(plan) = path::plan(path.iter(), m) else {
            return;
        };
        if c.a == 255 {
            self.solid_fill(path, m, &plan, c, even_odd);
        } else {
            self.see_through(path, m, &plan, c, even_odd, None);
        }
    }

    /// Fills `path` (taken to twips by `m`) with `paint`, a gradient's own space taken to twips by `paint_m`.
    fn fill_in(&mut self, path: &BezPath, m: Affine, paint: &Paint, even_odd: bool, paint_m: Affine) {
        match paint {
            Paint::Solid(c) => self.fill_color(path, m, *c, even_odd),
            Paint::Gradient(g) => {
                if !self.drawing() {
                    return;
                }
                let Some(plan) = path::plan(path.iter(), m) else {
                    return;
                };
                crate::gradient::fill(self, path, m, &plan, g, even_odd, paint_m);
            }
        }
    }

    fn fill_target(&mut self, path: &BezPath, paint: &Paint, even_odd: bool, paint_transform: Affine) {
        self.flush();
        if !self.drawing() {
            return;
        }
        if let Paint::Solid(c) = paint
            && c.a > 0
        {
            let Some(plan) = path::plan(path.iter(), self.to_px).filter(|p| p.bbox.is_some()) else {
                return;
            };
            let plus = self.plus_fill(path, self.to_px, even_odd, *c);
            if c.a == 255 {
                // Held back for a line on the same path.
                self.held = Some(Held { path: path.clone(), plan, color: *c, even_odd, see_through: false, plus });
            } else {
                self.see_through(path, self.to_px, &plan, *c, even_odd, Some(plus));
            }
            return;
        }
        if let Paint::Gradient(_) = paint {
            // A gradient is GDI only, in a GetDC section.
            self.gdi_only();
        }
        self.fill_in(path, self.to_px, paint, even_odd, self.to_px * paint_transform);
    }

    // ---- Lines ----

    /// How a line's dashes go: the pattern and its offset in twips, or solid. A pattern with an entry that is not a number or is
    /// negative, whose sum is not positive, or whose offset is not a number, is solid.
    fn dashing(&self, stroke: &Stroke) -> Dashing {
        let pattern = &stroke.dash_pattern;
        if pattern.is_empty() {
            return Dashing::Solid;
        }
        let sum: f64 = pattern.iter().sum();
        if pattern.iter().any(|d| !d.is_finite() || *d < 0.0) || !(sum.is_finite() && sum * self.scale >= MIN_DASH_PERIOD) {
            return Dashing::Solid;
        }
        let offset = stroke.dash_offset * self.scale;
        if !offset.is_finite() {
            return Dashing::Solid;
        }
        // An odd pattern is written twice over, as SVG repeats it, so that its marks and gaps pair up.
        let mut twips: Vec<f64> = pattern.iter().map(|d| d * self.scale).collect();
        if twips.len() % 2 == 1 {
            twips.extend_from_within(..);
        }
        Dashing::Dashed(twips, offset)
    }

    /// The LOGPEN of a line `EMR_CREATEPEN` draws: its width in twips, at least 1, and its colour; `None` for a width past range.
    fn pen_of(&self, stroke: &Stroke, c: Rgba) -> Option<PenKey> {
        let width = round_within(stroke.width * self.scale, 1.0e9)?.max(1) as u32;
        Some(PenKey { width, color: color_ref(c) })
    }

    /// The pen and the outline of `els` as GDI shape records, with the fill when `fill` is given. A single closed figure of
    /// 3 to 1,360 points, all lines, is one `EMR_POLYGON16` with the brush and the pen; anything else is filled by `EMR_FILLPATH` and outlined
    /// by a polygon, polyline or polybezier record per figure.
    fn pen_stroke(&mut self, els: &[PathEl], m: Affine, plan: &Plan, key: PenKey, fill: Option<(Rgba, bool)>) {
        let Some(bbox) = plan.bbox else {
            return;
        };
        let grow = i32::try_from(key.width.div_ceil(2)).unwrap_or(i32::MAX);
        let Some(figures) = path::figures(els.iter().copied(), m) else {
            return;
        };
        if let Some((color, even_odd)) = fill {
            self.set_fill_mode(even_odd);
            self.select_brush(color_ref(color));
        } else {
            self.select_brush_null();
        }
        self.select_pen(key);
        if fill.is_some() {
            if let [figure] = figures.as_slice()
                && figure.closed
                && figure.line_only()
            {
                let pts = figure.line_points();
                // At most 1,360 points to a polygon (MS-EMF §2.3.5.22): a longer one is filled and outlined apart.
                if (3..=MAX_LINE_POINTS).contains(&pts.len()) {
                    let b = grow_box(box_of(&pts), grow);
                    self.write_points(ty::POLYGON16, ty::POLYGON, &pts, b);
                    return;
                }
            }
            if !self.write_path(els, m, plan) {
                return;
            }
            self.paint(ty::FILLPATH, bbox, plan.points);
            self.select_brush_null();
        }
        for figure in &figures {
            if !self.write_figure(figure, grow) {
                return;
            }
        }
    }

    /// One figure as GDI shape records: a closed figure of lines is a polygon, any other figure of lines a polyline, and a figure with
    /// curves a polybezier (its lines raised to cubics, joined back to the start when it closes).
    fn write_figure(&mut self, figure: &Figure, grow: i32) -> bool {
        if figure.line_only() {
            let mut pts = figure.line_points();
            // A closed figure of more points than a polygon may hold is polylines, its start repeated at the end.
            if figure.closed && (3..=MAX_LINE_POINTS).contains(&pts.len()) {
                let b = grow_box(box_of(&pts), grow);
                return self.write_points(ty::POLYGON16, ty::POLYGON, &pts, b);
            }
            if figure.closed {
                pts.push(figure.start);
            }
            self.write_polyline(&pts, grow)
        } else {
            let pts = figure.bezier_points();
            self.write_bezier(&pts, grow)
        }
    }

    /// The points as `EMR_POLYLINE16` records (or `EMR_POLYLINE` when a point needs 32 bits), cut at the points one record may hold and
    /// going on from the last point.
    fn write_polyline(&mut self, pts: &[[i32; 2]], grow: i32) -> bool {
        if pts.len() < 2 {
            return true;
        }
        let mut at = 0usize;
        loop {
            let end = at.saturating_add(MAX_LINE_POINTS).min(pts.len());
            let b = grow_box(box_of(&pts[at..end]), grow);
            if !self.write_points(ty::POLYLINE16, ty::POLYLINE, &pts[at..end], b) {
                return false;
            }
            if end == pts.len() {
                return true;
            }
            at = end - 1;
        }
    }

    /// The points of cubics (a start, then three to a curve) as `EMR_POLYBEZIER16` records, cut at 453 curves and going on from the last.
    fn write_bezier(&mut self, pts: &[[i32; 2]], grow: i32) -> bool {
        if pts.len() < 2 {
            return true;
        }
        let mut at = 0usize;
        loop {
            let curves = ((pts.len() - at - 1) / 3).min(MAX_CURVE_POINTS / 3);
            let end = at + 1 + curves * 3;
            let b = grow_box(box_of(&pts[at..end]), grow);
            if !self.write_points(ty::POLYBEZIER16, ty::POLYBEZIER, &pts[at..end], b) {
                return false;
            }
            if end == pts.len() {
                return true;
            }
            at = end - 1;
        }
    }

    /// One points record: its box and its points, 16-bit (`small`) when they fit or 32-bit (`wide`) otherwise.
    fn write_points(&mut self, small: u32, wide: u32, pts: &[[i32; 2]], bbox: [i32; 4]) -> bool {
        if pts.len() < 2 {
            return true;
        }
        let sixteen = pts.iter().all(|p| fits16(p[0]) && fits16(p[1]));
        let n = pts.len();
        let step = if sixteen { 4 } else { 8 };
        if !self.out.charge_points(n as u64) || !self.out.charge_reader(n as u64 + 1, n as u64) {
            return false;
        }
        let Some(mut r) = self.out.rec(if sixteen { small } else { wide }, 20usize.saturating_add(n.saturating_mul(step))) else {
            return false;
        };
        r.i32(bbox[0]).i32(bbox[1]).i32(bbox[2]).i32(bbox[3]).u32(n as u32);
        for p in pts {
            if sixteen {
                r.u16(p[0] as u16).u16(p[1] as u16);
            } else {
                r.i32(p[0]).i32(p[1]);
            }
        }
        self.painted = true;
        drop(r);
        self.out.ok()
    }

    /// `path` (twips) dashed by `pattern` (made ready) from `offset`, all its dashes the open figures of one path in the order they
    /// lie, or `None` (the file refused) when they would pass the points left: each dash is counted as [`OUTLINE_POINTS_PER_DASH`] points of
    /// the outline before any is made.
    fn own_dashes(&mut self, path: &BezPath, pattern: &[f64], offset: f64) -> Option<BezPath> {
        let left = self.out.points_left();
        let most = left / OUTLINE_POINTS_PER_DASH;
        let (mut count, mut run) = (0u64, Vec::new());
        for figure in figures(path.elements()) {
            each_dash(figure, pattern, offset, &mut run, &mut |_| {
                count += 1;
                count <= most
            });
            if count > most {
                self.out.refuse(Refusal::Points);
                return None;
            }
        }
        let Some(dashed) = dash(path, pattern, offset, usize::try_from(left).unwrap_or(usize::MAX)) else {
            self.out.refuse(Refusal::Points);
            return None;
        };
        Some(dashed)
    }

    fn stroke_target(&mut self, path: &BezPath, stroke: &Stroke, paint: &Paint) {
        if !(stroke.width.is_finite() && stroke.width >= 0.0) {
            self.flush();
            return;
        }
        let dashing = self.dashing(stroke);
        let kind = LineKind::of(stroke, paint, &dashing);
        let visible = !matches!(paint, Paint::Solid(c) if c.a == 0);
        let same = visible && matches!(&self.held, Some(h) if h.path.elements() == path.elements());
        if !same {
            self.flush();
        }
        if !self.drawing() || !visible {
            return;
        }
        let line = self.plus_line(path, stroke, paint, &dashing);
        if same && let Some(h) = self.held.take() {
            // The GDI records paint a fill and its round solid line together; the EMF+ records do whenever both are EMF+ items
            // A fill under a line that is its outline, or a fill or a line drawn by GDI only, goes apart from the
            // other, the fill first.
            let plus_pairs = !self.is_dual() || self.begin_pair(&h.plus, &line);
            if plus_pairs {
                match kind {
                    LineKind::Pen(c) => self.gdi_pair(h, stroke, c),
                    _ => {
                        self.held_fill(&h);
                        self.gdi_line(path, stroke, paint, dashing, kind);
                    }
                }
                return;
            }
            self.begin_fill(&h.plus);
            self.held_fill(&h);
        }
        self.begin_line(&line);
        self.gdi_line(path, stroke, paint, dashing, kind);
    }

    /// The GDI records of a fill held for this very path and its round solid line, painted together.
    fn gdi_pair(&mut self, h: Held, stroke: &Stroke, c: Rgba) {
        if let Some(key) = self.pen_of(stroke, c) {
            self.pen_stroke(h.path.elements(), self.to_px, &h.plan, key, Some((h.color, h.even_odd)));
            if self.out.ok() {
                let twips = in_twips(&h.path, self.to_px);
                if h.see_through {
                    self.scene.begin_pieces();
                }
                self.scene.fill(twips.clone(), h.even_odd, Under::Solid(h.color));
                if h.see_through {
                    self.scene.end_pieces();
                }
                // The line the pen draws covers, whatever its fill is.
                self.scene.line(twips, kept_stroke(stroke, key), c);
            }
        } else {
            self.held_fill(&h);
        }
    }

    /// The GDI records of a line.
    fn gdi_line(&mut self, path: &BezPath, stroke: &Stroke, paint: &Paint, dashing: Dashing, kind: LineKind) {
        match kind {
            LineKind::Pen(c) => self.pen_line(path, self.to_px, stroke, c),
            LineKind::Outline(c) => self.outline_line(path, stroke, c, dashing),
            LineKind::Area => self.outline(path, stroke, paint, dashing),
        }
    }

    /// A round solid line, drawn by its LOGPEN.
    fn pen_line(&mut self, path: &BezPath, m: Affine, stroke: &Stroke, c: Rgba) {
        let Some(plan) = path::plan(path.iter(), m) else {
            return;
        };
        if let Some(key) = self.pen_of(stroke, c) {
            self.pen_stroke(path.elements(), m, &plan, key, None);
            if self.out.ok() {
                self.scene.line(in_twips(path, m), kept_stroke(stroke, key), c);
            }
        }
    }

    /// Steps 1 to 3: the area a line covers, in twips, and the tolerance it was made within; `None` when the line is left out
    /// or the file refused. (1) The line's path, or its dashes laid out as lays them (the pattern made ready, the offset,
    /// the dots of round and square caps), all the open figures of one path; their points counted first. (2) kurbo's stroke of it by the
    /// line's width (at least 1 twip), caps, join and mitre limit. (3) The union of that outline alone under the non-zero rule, within the
    /// budget; when the path library refuses or the budget is spent, the stroke as it is.
    fn line_area(&mut self, path: &BezPath, stroke: &Stroke, dashing: Dashing) -> Option<(BezPath, f64)> {
        // A path out of range is left out before anything is made of it.
        let plan = path::plan(path.iter(), self.to_px)?;
        let bbox = plan.bbox?;
        // A line whose width takes it past the coordinates a file holds is left out too: its outline could only be cut.
        let width = (stroke.width * self.scale).max(1.0);
        let far = |v: i32| f64::from(v).abs() + width > crate::limits::MAX_TWIPS;
        if bbox.iter().any(|v| far(*v)) {
            return None;
        }
        let twips = self.to_px * path.clone();
        // A quarter of a twip, or a ten-millionth of the line's extent on a line far larger than any picture, so that the work stays bounded:
        // a round join or cap is made of more pieces the larger it is against the tolerance.
        let extent = f64::from(bbox[2].abs_diff(bbox[0]).max(bbox[3].abs_diff(bbox[1]))) + width;
        let tolerance = OUTLINE_TOLERANCE.max(extent * 1.0e-7);
        let style = Stroke {
            width,
            join: stroke.join,
            miter_limit: stroke.miter_limit,
            start_cap: stroke.start_cap,
            end_cap: stroke.end_cap,
            dash_pattern: Default::default(),
            dash_offset: 0.0,
        };
        let input = match dashing {
            Dashing::Solid => {
                if plan.points > self.out.points_left() {
                    self.out.refuse(Refusal::Points);
                    return None;
                }
                twips
            }
            Dashing::Dashed(pattern, offset) => {
                let ready = visible_dots(&pattern, stroke.start_cap);
                self.own_dashes(&twips, &ready, offset)?
            }
        };
        // Each element of what is stroked gives at least two points of the outline: more than are left refuses the picture before it is made.
        if (input.elements().len() as u64).saturating_mul(2) > self.out.points_left() {
            self.out.refuse(Refusal::Points);
            return None;
        }
        let stroked = kurbo::stroke(input.iter(), &style, &StrokeOpts::default(), tolerance);
        let area = self.unions.unite(&stroked).unwrap_or(stroked);
        Some((area, tolerance))
    }

    /// An opaque line of one colour that needs a geometric pen, as its filled outline: steps 1 to 3 ([`Self::line_area`]), then
    /// flattened, rounded and in fixed bytes (`path::outline`), and written by [`Self::outline_records`].
    fn outline_line(&mut self, path: &BezPath, stroke: &Stroke, c: Rgba, dashing: Dashing) {
        let Some((area, tolerance)) = self.line_area(path, stroke, dashing) else {
            return;
        };
        // The points flattening may give before they are reduced: twice the points left, so that a refusal never comes of points the fixed
        // bytes would drop. The points written are charged as they are written.
        let cap = self.out.points_left().saturating_mul(2).saturating_add(1_024);
        match path::outline(&area, tolerance, cap) {
            Outline::Figures(figures) => self.outline_records(&figures, c),
            Outline::OutOfRange => {}
            Outline::TooMany => self.out.refuse(Refusal::Points),
        }
    }

    /// The records of a line's outline: `WINDING`, a brush of the line's colour, the stock `NULL_PEN` (the live pen deleted), then
    /// one `EMR_POLYGON16` for one figure or `EMR_POLYPOLYGON16` for more (their 32-bit forms past 16 bits); past [`MAX_OUTLINE_POINTS`] a
    /// path bracket of all the figures filled by `EMR_FILLPATH`. The outline as written is the layer a see-through fill is cut over.
    fn outline_records(&mut self, figures: &[Vec<[i32; 2]>], c: Rgba) {
        let total = figures.iter().fold(0usize, |n, f| n.saturating_add(f.len()));
        if total == 0 {
            return;
        }
        self.set_fill_mode(false);
        self.select_brush(color_ref(c));
        self.select_pen_null();
        let shape = path::of_figures(figures);
        let written = if total > MAX_OUTLINE_POINTS {
            // Not cut into records: a hole written apart from its outer edge would be filled.
            match path::plan(shape.iter(), Affine::IDENTITY) {
                Some(plan @ Plan { bbox: Some(bbox), .. }) if self.write_path(shape.elements(), Affine::IDENTITY, &plan) => {
                    self.paint(ty::FILLPATH, bbox, plan.points);
                    self.out.ok()
                }
                _ => false,
            }
        } else if let [one] = figures {
            self.write_points(ty::POLYGON16, ty::POLYGON, one, box_of(one))
        } else {
            self.write_polypolygon(figures, total)
        };
        if written {
            self.scene.fill(shape, false, Under::Solid(c));
        }
    }

    /// One `EMR_POLYPOLYGON16` of `figures` (`total` points, at most [`MAX_OUTLINE_POINTS`]), or `EMR_POLYPOLYGON` when a point needs 32 bits:
    /// the box of all the points, the number of figures and of points, each figure's count, then the points. Its size is 32 + 4 × figures +
    /// 4 × points bytes (8 × points in the 32-bit form).
    fn write_polypolygon(&mut self, figures: &[Vec<[i32; 2]>], total: usize) -> bool {
        let sixteen = figures.iter().flatten().all(|p| fits16(p[0]) && fits16(p[1]));
        let step = if sixteen { 4 } else { 8 };
        // The reader keeps the points once, as it paints them, and works through them.
        if !self.out.charge_points(total as u64) || !self.out.charge_reader(total as u64, total as u64 + 1) {
            return false;
        }
        let Some(fields) = polypolygon_fields(figures.len(), total, step) else {
            self.out.refuse(Refusal::Points);
            return false;
        };
        let mut b = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
        for p in figures.iter().flatten() {
            b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
        }
        let Some(mut r) = self.out.rec(if sixteen { ty::POLYPOLYGON16 } else { ty::POLYPOLYGON }, fields) else {
            return false;
        };
        // At most 16,000 points, so the counts fit.
        r.i32(b[0]).i32(b[1]).i32(b[2]).i32(b[3]).u32(figures.len() as u32).u32(total as u32);
        for f in figures {
            r.u32(f.len() as u32);
        }
        for p in figures.iter().flatten() {
            if sixteen {
                r.u16(p[0] as u16).u16(p[1] as u16);
            } else {
                r.i32(p[0]).i32(p[1]);
            }
        }
        self.painted = true;
        drop(r);
        self.out.ok()
    }

    /// A see-through or gradient line, as the area it covers ([`Self::line_area`]), filled by the non-zero rule: its pieces mixed
    /// over what lies under it, or bands.
    fn outline(&mut self, path: &BezPath, stroke: &Stroke, paint: &Paint, dashing: Dashing) {
        let Some((area, _)) = self.line_area(path, stroke, dashing) else {
            return;
        };
        let paint_m = self.to_px;
        self.fill_in(&area, Affine::IDENTITY, paint, false, paint_m);
    }

    // ---- Clips ----

    fn push_clip_target(&mut self, path: &BezPath) {
        self.flush();
        if !self.drawing() {
            self.push_nothing();
            return;
        }
        let plan = clip_plan(path, self.to_px);
        let Some((plan, clamped)) = plan.filter(|(p, _)| p.bbox.is_some()) else {
            self.push_nothing();
            return;
        };
        // The clip's path in twips, as the GDI records write it: the EMF+ records write the same, and a GetDC section lays it again.
        let twips = Arc::new(clamped.unwrap_or_else(|| in_twips(path, self.to_px)));
        if !self.plus_push_clip(&twips, &plan) {
            self.push_nothing();
            return;
        }
        if !self.save() {
            self.plus_unpush();
            self.push_nothing();
            return;
        }
        let ok = self.clip_to(&twips, Affine::IDENTITY, &plan, true);
        // Refused or not, the save stands, and is restored at the pop. The scene knows the clip only when it is in the file.
        let area = ok.then(|| ClipArea::new(BezPath::clone(&twips), true));
        self.clips.push(Clip::Saved);
        self.scene.push_clip(area);
    }

    fn push_nothing(&mut self) {
        self.clips.push(Clip::Nothing);
        self.plus_push_nothing();
        self.scene.push_clip(None);
        self.nothing += 1;
    }

    fn pop_top(&mut self) {
        let popped = self.clips.pop();
        if popped.is_some() {
            self.scene.pop_clip();
            self.plus_pop();
        }
        match popped {
            Some(Clip::Saved) => self.restore(),
            Some(Clip::Nothing) => self.nothing = self.nothing.saturating_sub(1),
            None => {}
        }
    }
}

/// `path` dashed by `pattern` from `offset` (SVG's meaning: the pattern starts again at each figure), as open figures in the order they lie
/// along each figure, or `None` past `limit` elements. kurbo holds a figure's first dash back to its end (to join it with a dash through the
/// close): on a figure that does not join it, the dash is put back first.
fn dash(path: &BezPath, pattern: &[f64], offset: f64, limit: usize) -> Option<BezPath> {
    let mut out: Vec<PathEl> = Vec::new();
    for figure in figures(path.elements()) {
        let start = match figure.first() {
            Some(PathEl::MoveTo(p)) => Some(*p),
            _ => None,
        };
        let room = limit.saturating_sub(out.len()).saturating_add(1);
        let mut dashed: Vec<PathEl> = kurbo::dash(figure.iter().copied(), offset, pattern).take(room).collect();
        // What comes before the first start has nowhere to begin: it is left out.
        let lead = dashed.iter().position(|e| matches!(e, PathEl::MoveTo(_))).unwrap_or(dashed.len());
        dashed.drain(..lead);
        let last = dashed.iter().rposition(|e| matches!(e, PathEl::MoveTo(_)));
        if let (Some(k), Some(start)) = (last, start)
            && k > 0
            && dashed.get(k) == Some(&PathEl::MoveTo(start))
        {
            let n = dashed.len() - k;
            dashed.rotate_right(n);
        }
        out.extend(dashed);
        if out.len() > limit {
            return None;
        }
    }
    Some(BezPath::from_vec(out))
}

/// The figures of a path's elements: each from a start to the element before the next start (the first from the path's first element).
pub(crate) fn figures(els: &[PathEl]) -> impl Iterator<Item = &[PathEl]> {
    els.chunk_by(|_, b| !matches!(b, PathEl::MoveTo(_)))
}

/// Hands `each` the dashes kurbo makes of `figure` (twips) by `pattern` from `offset` (SVG's meaning: the pattern starts again at the figure's
/// start), each a start and the segments after it, in the order kurbo gives them, until `each` answers false. What comes before the first
/// start has nowhere to begin, and a start with no segment after it draws nothing: both are left out. `run` holds one dash at a time.
pub(crate) fn each_dash(figure: &[PathEl], pattern: &[f64], offset: f64, run: &mut Vec<PathEl>, each: &mut impl FnMut(&[PathEl]) -> bool) {
    run.clear();
    let mut segment = false;
    for el in kurbo::dash(figure.iter().copied(), offset, pattern) {
        if let PathEl::MoveTo(_) = el {
            if segment && !each(run) {
                return;
            }
            run.clear();
            run.push(el);
            segment = false;
        } else if !run.is_empty() {
            run.push(el);
            segment |= !matches!(el, PathEl::ClosePath);
        }
    }
    if segment {
        each(run);
    }
}

/// Hands `each` the dashes of `figure` (twips) in the order they lie along it, until it answers false, one at a time, as
/// [`EmfTarget`]'s own dashes are written: kurbo gives a figure's first dash last when it does not join it to a dash through the close, so the
/// dashes are made twice, the first time to count them and keep the last, which is handed first when it starts at the figure's start.
pub(crate) fn ordered_dashes(figure: &[PathEl], pattern: &[f64], offset: f64, run: &mut Vec<PathEl>, each: &mut impl FnMut(&[PathEl]) -> bool) {
    let mut count = 0u64;
    let mut last: Vec<PathEl> = Vec::new();
    each_dash(figure, pattern, offset, run, &mut |d| {
        count += 1;
        last.clear();
        last.extend_from_slice(d);
        true
    });
    let start = match figure.first() {
        Some(PathEl::MoveTo(p)) => Some(PathEl::MoveTo(*p)),
        _ => None,
    };
    let held = count > 1 && start.is_some() && last.first() == start.as_ref();
    if held && !each(&last) {
        return;
    }
    let mut k = 0u64;
    each_dash(figure, pattern, offset, run, &mut |d| {
        k += 1;
        if held && k == count { true } else { each(d) }
    });
}

/// The pattern (twips, an even number of entries) a pen's dashes are laid out by: under a round or square cap a mark shorter than
/// [`MIN_DOT`] is made that long, and the gap after it as much shorter (never below 0), so that a dot is drawn by every program. Under a flat
/// cap such a mark draws nothing, in DiaCraft as in the file, and the pattern is kept.
pub(crate) fn visible_dots(pattern: &[f64], cap: Cap) -> Vec<f64> {
    let mut out = pattern.to_vec();
    if cap != Cap::Butt {
        for [mark, gap] in out.as_chunks_mut::<2>().0 {
            if *mark < MIN_DOT {
                *gap = (*gap - (MIN_DOT - *mark)).max(0.0);
                *mark = MIN_DOT;
            }
        }
    }
    out
}

/// The plan of a clip path, with the path clamped into range (in twips) when a coordinate lies past [`crate::limits::MAX_TWIPS`]: a clip far
/// past the picture keeps what it lets through inside it. `None` for a path with a coordinate that is not a number.
fn clip_plan(path: &BezPath, m: Affine) -> Option<(Plan, Option<BezPath>)> {
    if let Some(plan) = path::plan(path.iter(), m) {
        return Some((plan, None));
    }
    let limit = crate::limits::MAX_TWIPS;
    let clamp = |p: kurbo::Point| -> Option<kurbo::Point> {
        let q = m * p;
        (q.x.is_finite() && q.y.is_finite()).then(|| kurbo::Point::new(q.x.clamp(-limit, limit), q.y.clamp(-limit, limit)))
    };
    let mut out = BezPath::new();
    for el in path.iter() {
        out.push(match el {
            PathEl::MoveTo(p) => PathEl::MoveTo(clamp(p)?),
            PathEl::LineTo(p) => PathEl::LineTo(clamp(p)?),
            PathEl::QuadTo(a, p) => PathEl::QuadTo(clamp(a)?, clamp(p)?),
            PathEl::CurveTo(a, b, p) => PathEl::CurveTo(clamp(a)?, clamp(b)?, clamp(p)?),
            PathEl::ClosePath => PathEl::ClosePath,
        });
    }
    let plan = path::plan(out.iter(), Affine::IDENTITY)?;
    Some((plan, Some(out)))
}

/// The colour of a see-through colour `c` over an opaque colour, or over nothing (white); `None` over a gradient or a picture.
fn solid_over(c: Rgba, under: Option<&Under>) -> Option<Rgba> {
    match under {
        None => Some(over(c, Rgba::WHITE)),
        Some(Under::Solid(d)) => Some(over(c, *d)),
        Some(Under::Gradient(..) | Under::Picture) => None,
    }
}

/// The line a LOGPEN draws, in twips, as the scene keeps it: the pen's width, round caps and a round join.
fn kept_stroke(stroke: &Stroke, key: PenKey) -> Stroke {
    Stroke::new(f64::from(key.width)).with_join(stroke.join).with_caps(stroke.start_cap)
}

/// How the GDI records draw a line.
#[derive(Clone, Copy, Debug, PartialEq)]
enum LineKind {
    /// An opaque solid colour, no dashes, round caps and a round join: its LOGPEN.
    Pen(Rgba),
    /// Any other opaque line of one colour: its filled outline in one polygon record.
    Outline(Rgba),
    /// A see-through or gradient line: the area it covers, filled.
    Area,
}

impl LineKind {
    fn of(stroke: &Stroke, paint: &Paint, dashing: &Dashing) -> LineKind {
        match paint {
            Paint::Solid(c) if c.a == 255 => {
                let round = stroke.start_cap == Cap::Round && stroke.end_cap == Cap::Round && stroke.join == Join::Round;
                if round && matches!(dashing, Dashing::Solid) { LineKind::Pen(*c) } else { LineKind::Outline(*c) }
            }
            _ => LineKind::Area,
        }
    }
}

/// The bytes after the type and size of a polypolygon record of `figures` and `points`, each point `step` bytes: the box, the two counts,
/// each figure's count and the points; `None` past `usize`.
fn polypolygon_fields(figures: usize, points: usize, step: usize) -> Option<usize> {
    figures.checked_mul(4)?.checked_add(points.checked_mul(step)?)?.checked_add(24)
}

/// Whether a coordinate fits the 16-bit point records.
fn fits16(v: i32) -> bool {
    (-32_768..=32_767).contains(&v)
}

/// The box of a set of points: left, top, right and bottom, both edges in.
fn box_of(pts: &[[i32; 2]]) -> [i32; 4] {
    let mut b = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
    for p in pts {
        b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
    }
    b
}

/// A box grown by `grow` on every side, as a stroked record's box is by half the pen's width.
fn grow_box(b: [i32; 4], grow: i32) -> [i32; 4] {
    [b[0].saturating_sub(grow), b[1].saturating_sub(grow), b[2].saturating_add(grow), b[3].saturating_add(grow)]
}

impl Target for EmfTarget {
    fn to_px(&self) -> Affine {
        self.to_px
    }

    fn size(&self) -> (f64, f64) {
        let (w, h) = self.twips();
        (f64::from(w), f64::from(h))
    }

    fn fill(&mut self, path: &BezPath, paint: &Paint, even_odd: bool) {
        self.fill_target(path, paint, even_odd, Affine::IDENTITY);
    }

    fn fill_with_paint_transform(&mut self, path: &BezPath, paint: &Paint, even_odd: bool, paint_transform: Affine) {
        self.fill_target(path, paint, even_odd, paint_transform);
    }

    fn stroke(&mut self, path: &BezPath, stroke: &Stroke, paint: &Paint) {
        self.stroke_target(path, stroke, paint);
    }

    fn blurred<F: FnOnce(&mut Self)>(&mut self, _sigma: f64, draw: F) {
        // Never asked ([`Target::can_blur`] is false); drawn hard-edged if it were.
        draw(self);
    }

    fn can_blur(&self) -> bool {
        false
    }

    fn push_clip(&mut self, path: &BezPath) {
        self.push_clip_target(path);
    }

    fn pop_clip(&mut self) {
        self.flush();
        self.pop_top();
    }

    fn image(&mut self, image: &Arc<Pixmap>, place: Affine) {
        self.flush();
        if self.drawing() {
            // A picture is GDI only, in a GetDC section.
            self.gdi_only();
            let m = self.to_px * place;
            crate::picture::image(self, image, m);
            // The picture's corners: a layer with no one colour under a see-through fill.
            let (w, h) = (f64::from(image.width()), f64::from(image.height()));
            let mut quad = BezPath::new();
            quad.move_to(m * kurbo::Point::ZERO);
            quad.line_to(m * kurbo::Point::new(w, 0.0));
            quad.line_to(m * kurbo::Point::new(w, h));
            quad.line_to(m * kurbo::Point::new(0.0, h));
            quad.close_path();
            self.scene.fill(quad, false, Under::Picture);
        }
    }

    fn mark(&self) -> usize {
        self.clips.len()
    }

    fn rewind(&mut self, mark: usize) {
        self.flush();
        while self.clips.len() > mark {
            self.pop_top();
        }
    }

    fn wants_text(&self) -> bool {
        self.text == TextMode::AsText
    }

    fn text_run(&mut self, run: &TextRun<'_>) -> bool {
        self.flush();
        if self.text != TextMode::AsText {
            return false;
        }
        if !self.drawing() {
            // Nothing can be seen (or the picture is refused), and nothing is left to draw.
            return true;
        }
        crate::text::write_run(self, run, self.to_px)
    }
}

#[cfg(kani)]
mod kani_k10;
