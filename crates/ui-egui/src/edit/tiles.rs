//! The tiles of the Shapes window: dragged onto the page they drop a shape; the masters selected are inserted by Ctrl+Enter at the middle of what is in
//! view. A click selects and places nothing (`shapes_window.rs`, and -35).
//!
//! A tile is enabled when it stands for a master that `stencil.list` gives and a drawing is open. The master is dropped by its id, whatever stencil it is in. The drop is `shape.drop`, one undo step; the new shape
//! is selected. **It is sent with `snap`**: the engine snaps the new shape's box by the document's Snap and Glue settings and holds it to
//! a guide it is pulled to, and the ghost that follows the pointer is shown where the engine's snap puts its box (`snapping.rs`), worked out once for
//! each place of the pointer ([`TileLanding`]), with the master's own connection points pulled with it as `shape.drop` pulls the new shape's. Alt held
//! drops it where it is.
//!
//! **The ghost is the shape's outline, dashed, at the size the drop makes**, except a page-sized master's, below.
//!
//! **A Member or a Separator over a classifier shows where it would join** (`list_place.rs`): the engine is asked with the ghost's middle and the categories the drop
//! preview names, once for each place of the pointer, and the insertion bar is drawn over the shapes. The release sends the same `shape.drop` as always. Over an AutoConnect arrow
//! the release places the shape beside the arrow's shape, so no bar shows there.
//!
//! **A title block's frame is as large as the page**: the drop stands it on the page's middle whatever the place. While it is held its ghost is a square of
//! [`PAGE_SIZED_GHOST`] inches on paper, centred on the pointer and not snapped, with the master's own figure at that size inside it: the master dropped on a copy of
//! the drawing whose page is that square, so that the margins the master holds stand in from the square. **No AutoConnect arrow takes it**: let go on one, it is
//! dropped as on the page and joined to nothing.
//!
//! **The ghost is the shape the drop makes** (U49). A master is not dropped at the size it is listed at: beyond the range of eight of the page's drawing scale it keeps its size
//! on paper, and a group whose height follows its text has the height of its text. So the engine drops the master on a copy of the document
//! (`snap::drop_preview`) and the window keeps what that made ([`TileShape`]): the box's size on paper, which the ghost is drawn at and the snap's box has, and the places the
//! master brings, moved with the pointer. It is worked out **once for a drag**, and again only when the drawing changes (its revision, which a change of the page's scale is) or, in the
//! browser, a stencil's file comes (the master dropped before it could not be), never for a frame.
//!
//! **A drop of a stencil whose file has not come waits** (`stencil_host.rs`), and is followed when it is made as one that did not wait ([`DiacraftApp::finish_drop`]).

use std::sync::Arc;

use diacraft_engine::doc::Document;
use diacraft_engine::draw::container::ListPlace;
use diacraft_engine::draw::units_per_inch;
use diacraft_engine::snap::{DropMaster, DropPreview, Extras, Rect as SnapRect, drop_copy, drop_preview, size_on_paper};
use egui::{CursorIcon, Id, LayerId, Order, Pos2, Rect, Response, Shape, Stroke, Ui, pos2, vec2};
use serde_json::{Value, json};

use super::geom::{self, P};
use super::list_place::paint_places;
use super::snapping::{Mark, sent, view_of};
use super::{HIT_REACH, inch};
use crate::app::DiacraftApp;
use crate::stencil_host::PersonDrop;
use crate::stencils::{Figure, MasterInfo};
use crate::theme::Tokens;

/// How many steps down and to the right an insert looks for a free place before it settles for the middle.
const FREE_PLACE_TRIES: u32 = 24;
/// How near, in inches, another shape's middle may be for a place to count as taken.
const TAKEN: f64 = 0.2;
/// The side, in inches on paper, of the square a page-sized master is previewed as while it is held: 4 in, 101.6 mm.
const PAGE_SIZED_GHOST: f64 = 4.0;
/// The dash and the gap of the preview's outline, in points.
const DASH: f32 = 4.0;
const GAP: f32 = 3.0;

/// The shape a `shape.drop` answered with.
fn new_shape(answer: &Value) -> Option<u32> {
    answer.get("id").and_then(Value::as_u64).and_then(|id| u32::try_from(id).ok())
}

/// What a drop of a report master said when it placed nothing: its message, or for a table that was placed none.
fn report_words(answer: &Value) -> Option<String> {
    (answer.get("id").is_none()).then(|| answer.get("message").and_then(Value::as_str).map(str::to_owned)).flatten()
}

/// Whether an AutoConnect arrow takes `master` let go on it: not a part of a structure, which is no shape to join, nor a page-sized master, whose drop stands on the page
/// wherever it is let go, nor the Raised Bed, which no connector joins. Each is dropped as a drop of it is.
fn joins_on_arrow(master: &MasterInfo, page_sized: bool) -> bool {
    !master.part && !page_sized && master.id != diacraft_engine::draw::garden::BED_MASTER
}

/// Where a point of `figure` (its longer side 1, y up) stands in `rect`, the figure's box stretched over it.
fn placed_in(figure: &Figure, rect: Rect) -> impl Fn(&P) -> Pos2 + use<> {
    let (across, up) = figure.aspect;
    move |p: &P| {
        let along = |value: f64, side: f64| if side > 1.0e-9 { (value / side) as f32 } else { 0.5 };
        pos2(rect.left() + along(p.0, across) * rect.width(), rect.bottom() - along(p.1, up) * rect.height())
    }
}

/// A tile being dragged from the Shapes window.
#[derive(Clone)]
pub struct TileDrag {
    pub master: MasterInfo,
}

/// Where a master dropped now would land: the page, its centre there, and what the snap pulled it to.
type DropLanding = (u32, P, Vec<Mark>);

/// The master, page, drawing generation and revision used for a preview, and how many stencil files had come.
type TileSource = (String, u32, u64, u64, u64);

/// The view parameters supplied to both the preview snap and the engine drop that commits it.
#[derive(Clone, Copy, PartialEq)]
struct DropView {
    zoom: f64,
    scaling: f64,
    bounds: [f64; 4],
}

/// What dropping the master of the tile being dragged would make, on one page: the box's size on paper (the engine's drop on a copy of the document: `preview`, or, when the drop
/// cannot be made there, the size the range of eight gives the master) and the preview, which gives the places the master brings.
#[derive(Clone)]
pub struct TileShape {
    preview: Option<Arc<DropPreview>>,
    /// The drop gives the shape the page's size and no snap pulls it, so none pulls the ghost, which is a small square instead.
    page_sized: bool,
    /// The figure a page-sized master draws at the size of that square, drawn inside it. `None` for any other master, and where it cannot be had.
    figure: Option<Arc<Figure>>,
    /// The size of the new shape's box, in paper inches.
    width: f64,
    height: f64,
}

/// A [`TileShape`] and what it was made for: the master, the page, the drawing's generation and revision, and the stencil files that had come. A frame with all of them as they
/// were makes no drop.
pub struct TileShapeKept {
    key: TileSource,
    shape: TileShape,
}

/// The inputs to a held frame's snap. An unchanged frame reuses the landing.
#[derive(PartialEq)]
struct LandingKey {
    source: TileSource,
    at: P,
    alt: bool,
    view: DropView,
    reads_done: u64,
}

/// The last page landing shown for the dragged tile.
pub struct TileLanding {
    key: LandingKey,
    landing: DropLanding,
    /// Whether the landing is the engine's snap, and not the drop as the pointer made it (Alt held, or the page not ready yet): **the release is sent with `snap` only when
    /// the ghost it shows was snapped**, since a release that snapped what the ghost did not would land somewhere the ghost never was.
    snapped: bool,
    /// Where the shape would join a classifier list if it were dropped at the landing (`list_place.rs`).
    place: Option<ListPlace>,
    /// The pointer is on an AutoConnect arrow, whose release places the shape beside the arrow's shape: no bar.
    on_arrow: bool,
}

impl TileLanding {
    /// The place whose insertion bar shows.
    pub(super) fn place(&self) -> Option<ListPlace> {
        self.place.filter(|_| !self.on_arrow)
    }
}

impl DiacraftApp {
    /// Where the tile being dragged would land, if it is over the page: the place of the new shape's middle in paper inches, as the ghost is drawn (and the
    /// release drops it), for the tests. `None` with no tile dragged, or one off the page.
    pub fn tile_preview(&self) -> Option<P> {
        self.ui.edit.tile_landing.as_ref().map(|t| t.landing.1)
    }

    /// The screen rectangle the ghost of the tile being dragged was drawn at in the last frame, for the tests. `None` with no tile dragged.
    pub fn tile_ghost_rect(&self) -> Option<Rect> {
        self.ui.edit.tile_ghost
    }

    /// The pointer's work on one tile: the drag begins, a ghost of the shape follows the pointer, and the release over the page drops it.
    pub(crate) fn tile_input(&mut self, ui: &Ui, response: &Response, master: &MasterInfo) {
        let ctx = ui.ctx().clone();
        if response.drag_started() {
            self.ui.edit.tile = Some(TileDrag { master: master.clone() });
        }
        if response.dragged() && self.ui.edit.tile.is_some() {
            let over = self.canvas_page_point(&ctx);
            ctx.set_cursor_icon(if over.is_some() { CursorIcon::Copy } else { CursorIcon::NoDrop });
            let shape = self.tile_shape(master, over.map(|(_, at)| (sent(at.0), sent(at.1))));
            let landing = over.map(|(cx, at)| self.drop_landing(&ctx, &cx, master, at, shape.as_ref()));
            if landing.is_none() {
                self.ui.edit.tile_landing = None;
            }
            let pointer = ctx.input(|i| i.pointer.latest_pos());
            let joins = joins_on_arrow(master, shape.as_ref().is_some_and(|s| s.page_sized));
            let on_arrow = joins && over.zip(pointer).is_some_and(|((cx, _), at)| self.auto_arrow_at(&cx, at).is_some());
            if let Some(kept) = self.ui.edit.tile_landing.as_mut() {
                kept.on_arrow = on_arrow;
            }
            self.ui.edit.tile_ghost = self.paint_tile_ghost(&ctx, master, landing.as_ref(), shape.as_ref());
        }
        if response.drag_stopped() && self.ui.edit.tile.take().is_some() {
            // Whether the drop of this master takes the page, as the drag's ghost was drawn by: read before what was kept for the drag goes.
            let page_sized = self.tile_shape(master, None).is_some_and(|s| s.page_sized);
            self.ui.edit.tile_ghost = None;
            self.ui.edit.tile_shape = None;
            let shown = self.ui.edit.tile_landing.take();
            // A master let go inside the Shapes window changes its group (across the divider), and is not dropped on the page.
            if self.drop_in_gallery(&ctx, master) {
                return;
            }
            // A master let go on a shape's AutoConnect arrow is placed beside the shape and joined to it.
            if joins_on_arrow(master, page_sized) && self.auto_drop_master(&ctx, master) {
                return;
            }
            if let Some((cx, at)) = self.canvas_page_point(&ctx) {
                let alt = ctx.input(|i| i.modifiers.alt);
                let (centre, snap) = match shown.filter(|t| !alt && t.key.source == self.tile_source(cx.page, master)) {
                    // The command repeats the last visible snap, even if the display changed on release.
                    // A ghost drawn before the reader was ready still goes without snap.
                    Some(t) => (t.key.at, t.snapped.then_some(t.key.view)),
                    None => ((sent(at.0), sent(at.1)), (!alt).then(|| self.drop_view(&cx))),
                };
                // A master that reached the page takes the keyboard with it: the search box stays as it is, and the keys that act on the drawing are the drawing's.
                if self.drop_master(cx.page, master, centre, snap) {
                    self.give_keyboard_to_drawing(&ctx);
                }
            }
        }
    }

    /// The page on view and the point of it under the pointer, if the pointer is over the drawing area.
    pub(crate) fn canvas_page_point(&mut self, ctx: &egui::Context) -> Option<(super::Cx, P)> {
        let page = self.current_page()?;
        let cx = self.cx_of(page)?;
        let pointer = ctx.input(|i| i.pointer.latest_pos())?;
        cx.area.contains(pointer).then(|| (cx, cx.page_at(pointer)))
    }

    /// The front-most shape of the page of `cx` at the page point `p`, as a click on the drawing meets it and with the reach of a click: what a row dragged out of the
    /// External Data window is let go on (`external_data/drag.rs`).
    pub(crate) fn shape_under(&mut self, cx: &super::Cx, p: P) -> Option<u32> {
        self.ensure_scene(cx.page);
        self.ui.edit.scene.as_ref().and_then(|scene| scene.hit(p, cx.reach(HIT_REACH))).map(|item| item.id)
    }

    /// The smallest box that holds shape `id` of the page on view, in inches of the page: lower left, then upper right. `None` for a shape the page's scene does not hold.
    pub(crate) fn scene_box(&self, id: u32) -> Option<(P, P)> {
        self.ui.edit.scene.as_ref()?.get(id).map(|item| item.bounds)
    }

    fn tile_source(&self, page: u32, master: &MasterInfo) -> TileSource {
        (master.key(), page, self.ui.generation, self.session.revision(), self.ui.stencil_files.arrivals)
    }

    fn drop_view(&self, cx: &super::Cx) -> DropView {
        DropView { zoom: cx.view.scale(), scaling: self.scaling(), bounds: view_of(cx) }
    }

    /// What dropping `master` on the page on view would make, worked out **once for a drag**: the engine drops the master on a copy of the document (`snap::drop_preview`, which
    /// counts it: `snap::counts`), and the box and the places it makes are kept while the master, the page and the drawing (its generation and revision, which a change of the
    /// page's scale is) stay as they are. `centre` is where the drop is made on the copy, the pointer's place over the page and the middle of the page elsewhere: the box and the
    /// places are the same wherever the shape goes, moved by the distance (`DropPreview::rect_at`, `points_at`). `None` with no drawing, or no page.
    fn tile_shape(&mut self, master: &MasterInfo, centre: Option<P>) -> Option<TileShape> {
        let page = self.current_page()?;
        let key = self.tile_source(page, master);
        if let Some(kept) = self.ui.edit.tile_shape.as_ref().filter(|kept| kept.key == key) {
            return Some(kept.shape.clone());
        }
        let doc = self.session.document()?;
        let centre = centre.or_else(|| self.page_settings_now(page).map(|s| (sent(s.size.0 / 2.0), sent(s.size.1 / 2.0))))?;
        let preview = self.ask_of_master(master, |doc, made| drop_preview(doc, page, made, centre));
        // A drop that cannot be made on the copy (a page that is full, a master with no shape) is drawn at the size the range of eight gives the master.
        let (width, height) = match &preview {
            Some(p) => (p.width(), p.height()),
            None => size_on_paper(master.width.max(0.0), master.height.max(0.0), units_per_inch(doc, page)),
        };
        let page_sized = preview.as_ref().is_some_and(DropPreview::page_sized);
        let figure = if page_sized { self.square_figure(page, master) } else { None };
        let shape = TileShape { preview: preview.map(Arc::new), page_sized, figure, width, height };
        self.ui.edit.tile_shape = Some(TileShapeKept { key, shape: shape.clone() });
        Some(shape)
    }

    /// Asks the engine something of `master` as `shape.drop` takes it, with the drawing: the built-in master, or the master of the stencil file the session has open. `None` with no drawing, and
    /// for a master that is not there.
    pub(super) fn ask_of_master<T>(&self, master: &MasterInfo, ask: impl FnOnce(&Document, DropMaster<'_>) -> Option<T>) -> Option<T> {
        let doc = self.session.document()?;
        match &master.stencil {
            None => ask(doc, DropMaster::Stock(diacraft_engine::stencil::find_master(&master.id)?)),
            Some(file) => ask(doc, DropMaster::File { stencil: self.session.stencils().get(file)?, key: &master.id }),
        }
    }

    /// The figure of `master`, a page-sized one, at the size of the square its ghost is held as: the master dropped on a copy of the drawing whose page is that square.
    fn square_figure(&self, page: u32, master: &MasterInfo) -> Option<Arc<Figure>> {
        let middle = (PAGE_SIZED_GHOST / 2.0, PAGE_SIZED_GHOST / 2.0);
        self.ask_of_master(master, |doc, made| {
            let (copy, id) = drop_copy(doc, page, made, middle, Some(PAGE_SIZED_GHOST))?;
            crate::stencils::figure_of_shape(&copy, page, id).map(Arc::new)
        })
    }

    /// Where a master dropped centred at `at` lands: its box (`shape`'s size, which is the size of the shape the drop makes) snapped by the engine's snap on the kept page, as `shape.drop`
    /// snaps it, with the master's own connection points pulled with it (the places the new shape will have, which the command reads off the shape it makes: `shape`'s preview, moved
    /// to `at`). Alt held leaves it where it is. Worked out again only when the pointer, Alt, the zoom, the view or the drawing changed.
    fn drop_landing(&mut self, ctx: &egui::Context, cx: &super::Cx, master: &MasterInfo, at: P, shape: Option<&TileShape>) -> DropLanding {
        let at = (sent(at.0), sent(at.1));
        let alt = ctx.input(|i| i.modifiers.alt);
        let page = cx.page;
        let view = self.drop_view(cx);
        let key = LandingKey { source: self.tile_source(page, master), at, alt, view, reads_done: self.ui.edit.reads_done };
        if let Some(kept) = self.ui.edit.tile_landing.as_ref().filter(|t| t.key == key) {
            return kept.landing.clone();
        }
        // A page-sized frame is not snapped by its drop, so its ghost is not pulled either.
        let (landing, snapped) = match (alt || shape.is_some_and(|s| s.page_sized), shape) {
            (false, Some(shape)) => {
                // The box of the shape the drop makes, on paper, where it will be, and the places it will have there: what the drop on a copy of the document made of the master (beyond
                // the range of eight of the page's scale its size on paper, and for a group of compartments that follow their text the height their text makes it).
                let (rect, own) = match &shape.preview {
                    Some(preview) => (preview.rect_at(at), preview.points_at(at)),
                    None => (
                        SnapRect {
                            x0: at.0 - shape.width / 2.0,
                            y0: at.1 - shape.height / 2.0,
                            x1: at.0 + shape.width / 2.0,
                            y1: at.1 + shape.height / 2.0,
                        },
                        Vec::new(),
                    ),
                };
                match self.snap_box(page, rect, &[], &own, view.zoom, Extras { view: Some(view.bounds), ..Extras::default() }) {
                    Some(snapped) => ((page, (at.0 + snapped.dx, at.1 + snapped.dy), snapped.marks), true),
                    None => ((page, at, Vec::new()), false),
                }
            }
            // Alt held leaves it where it is, and a drag with nothing to drop on a copy of (no drawing) has nothing to snap.
            _ => ((page, at, Vec::new()), false),
        };
        // Where the new shape, with its middle where the ghost is, would join a classifier list: asked once for each landing, with the categories the drop preview names.
        let place = shape.and_then(|s| s.preview.as_ref()).and_then(|p| self.tile_place(page, landing.1, p.categories()));
        self.ui.edit.tile_landing = Some(TileLanding { key, landing: landing.clone(), snapped, place, on_arrow: false });
        landing
    }

    /// Drops the master centred at `centre` on `page` and selects it; with `snap`, the engine snaps it by the document's settings in that view. → whether
    /// the drop made a shape. A drop that waits for its stencil's file is not made yet, and is followed when it is.
    fn drop_master(&mut self, page: u32, master: &MasterInfo, centre: P, snap: Option<DropView>) -> bool {
        let params = Self::drop_params(page, master, centre, snap);
        let Some(answer) = self.run_drop("shape.drop", &params, PersonDrop::One { page }) else { return false };
        self.finish_drop(page, &answer)
    }

    /// Runs `id`, a drop a person made: if it waits for a stencil's file, it is followed as a person's drop when it is made.
    pub(super) fn run_drop(&mut self, id: &str, params: &Value, drop: PersonDrop) -> Option<Value> {
        self.ui.stencil_files.person_drop = Some(drop);
        let answer = self.run_edit(id, params);
        self.ui.stencil_files.person_drop = None;
        answer
    }

    /// What the window does after a drop a person made on `page`, whose `shape.drop` answered `answer`: the snap it took, the words of a report with nothing to report, the
    /// preview kept until the picture shows the shape, the shape selected, and the dialog the drop asks for. → whether a shape was made.
    pub(crate) fn finish_drop(&mut self, page: u32, answer: &Value) -> bool {
        self.ui.edit.last_snap = answer.get("snap").cloned();
        // A report master that found nothing to report places nothing and says so: its words are the notice, set after the command that
        // took the last one away.
        if let Some(words) = report_words(answer) {
            self.set_notice(&words);
        }
        let Some(id) = new_shape(answer) else { return false };
        self.keep_preview(page, &[id]);
        self.select(&[id]);
        // The dialog the master declares, or the values it asks for on drop (`drop_dialogs.rs`).
        self.after_user_drop(page, &[id]);
        true
    }

    /// What `shape.drop` takes to drop `master` centred at `centre` on `page`.
    fn drop_params(page: u32, master: &MasterInfo, centre: P, snap: Option<DropView>) -> Value {
        let mut params = json!({"master": master.id, "page": page, "x": inch(centre.0), "y": inch(centre.1)});
        // A master of a stencil file is dropped from that stencil, and a built-in one whose membership differs from the stencil that lists it.
        if let (Some(stencil), Some(map)) = (master.stencil.as_ref().or(master.member_of.as_ref()), params.as_object_mut()) {
            map.insert("stencil".to_owned(), json!(stencil));
        }
        // `snap` carries the zoom, the display's scaling and the visible part of the page (`view`: a drop has no use for it, and the window sends it with every snapping
        // command).
        if let (Some(view), Some(map)) = (snap, params.as_object_mut()) {
            map.insert("snap".to_owned(), json!({"zoom": view.zoom, "scaling": view.scaling, "view": view.bounds}));
        }
        params
    }

    /// Inserts `masters` on the page on view (Ctrl+Enter), in **one undo step**: each at the middle of the part of the page in view, a
    /// step of the grid down and to the right of the one before while that place is taken (where the reference puts them is not known). The new
    /// shapes are selected.
    pub(crate) fn insert_masters(&mut self, masters: &[MasterInfo]) {
        let Some(page) = self.current_page() else { return };
        let Some(cx) = self.cx_of(page) else { return };
        let snap = Some(self.drop_view(&cx));
        let places = self.free_places(page, &cx, masters.len());
        if let ([master], [at]) = (masters, places.as_slice()) {
            self.drop_master(page, master, *at, snap);
            return;
        }
        let steps: Vec<Value> = masters
            .iter()
            .zip(&places)
            .map(|(master, at)| json!({"command": "shape.drop", "params": Self::drop_params(page, master, *at, snap)}))
            .collect();
        let params = json!({"commands": steps, "label": "Insert Shapes"});
        let Some(answer) = self.run_drop("command.batch", &params, PersonDrop::Many { page }) else { return };
        self.finish_insert(page, &answer);
    }

    /// What the window does after several masters were inserted at once on `page` (`command.batch` answered `answer`): the new shapes' preview kept and the shapes selected, and
    /// the dialog the drop asks for.
    pub(crate) fn finish_insert(&mut self, page: u32, answer: &Value) {
        let ids: Vec<u32> =
            answer.get("results").and_then(Value::as_array).map(|results| results.iter().filter_map(new_shape).collect()).unwrap_or_default();
        if let Some(words) = answer.get("results").and_then(Value::as_array).and_then(|results| results.iter().find_map(report_words)) {
            self.set_notice(&words);
        }
        if !ids.is_empty() {
            self.keep_preview(page, &ids);
            self.select(&ids);
            self.after_user_drop(page, &ids);
        }
    }

    /// `count` places on the page: the first free one from the middle of what is in view, stepping a grid pitch down and to the right, then the next
    /// free one after it, and so on. A place is taken by a shape whose middle, or by a place already chosen, lies within [`TAKEN`]. Once the steps
    /// run off the page the rest go to the middle. The walk looks at no more than [`FREE_PLACE_TRIES`] places more than it needs.
    fn free_places(&mut self, page: u32, cx: &super::Cx, count: usize) -> Vec<P> {
        self.ensure_scene(page);
        let (w, h) = cx.settings.size;
        let middle = cx.page_at(cx.area.center());
        let base = (sent(middle.0.clamp(0.0, w)), sent(middle.1.clamp(0.0, h)));
        let (gx, gy) = self.grid_pitch(cx);
        let taken = |p: P| self.ui.edit.scene.as_ref().is_some_and(|s| s.items.iter().any(|i| geom::distance(i.centre(), p) < TAKEN));
        let last = FREE_PLACE_TRIES.saturating_add(u32::try_from(count).unwrap_or(u32::MAX));
        let mut places: Vec<P> = Vec::with_capacity(count);
        let mut step = 0;
        for _ in 0..count {
            let mut chosen = base;
            while step < last {
                let p = (base.0 + f64::from(step) * gx, base.1 - f64::from(step) * gy);
                step += 1;
                if p.0 <= w && p.1 >= 0.0 && !taken(p) && !places.iter().any(|q| geom::distance(*q, p) < TAKEN) {
                    chosen = p;
                    break;
                }
            }
            places.push(chosen);
        }
        places
    }

    /// The preview of the shape that would be dropped: its outline at the page's zoom and the size the drop makes it, filled with the
    /// editing tint and drawn dashed; over the page where the snap puts it, with what it snapped to, elsewhere following the pointer.
    fn paint_tile_ghost(
        &mut self,
        ctx: &egui::Context,
        master: &MasterInfo,
        landing: Option<&DropLanding>,
        shape: Option<&TileShape>,
    ) -> Option<Rect> {
        let (Some(pointer), Some(scale)) = (ctx.input(|i| i.pointer.latest_pos()), self.current_scale()) else { return None };
        // A page-sized master is drawn as the square itself, and inside it the figure it draws at that size.
        let page_sized = shape.is_some_and(|s| s.page_sized);
        let outline = if master.directed_preview() || page_sized { None } else { self.outline_of(master) };
        let t = Tokens::get(ctx);
        // The size of the shape the drop makes, in paper inches (`tile_shape`): the master's own only when there is no drawing to drop it on. A page-sized master's drop
        // fills the page, and its ghost is a small square.
        let (width, height) =
            if page_sized { (PAGE_SIZED_GHOST, PAGE_SIZED_GHOST) } else { shape.map_or((master.width, master.height), |s| (s.width, s.height)) };
        let size = vec2(width as f32 * scale as f32, height as f32 * scale as f32);
        let over = landing.and_then(|(page, at, marks)| self.cx_of(*page).map(|cx| (cx, *at, marks)));
        let centre = over.as_ref().map_or(pointer, |(cx, at, _)| cx.screen_at(*at));
        let rect = Rect::from_center_size(centre, size);
        let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("tile_ghost")));
        // A page-sized master's ghost: over the page, it stays inside the drawing area.
        let painter = match (&over, page_sized) {
            (Some((cx, ..)), true) => painter.with_clip_rect(cx.area),
            _ => painter,
        };
        let colour = if over.is_some() { t.edit_line } else { t.text_disabled };
        let pen = Stroke::new(1.0, colour);
        let dashed = |path: &[Pos2]| painter.extend(Shape::dashed_line(path, pen, DASH, GAP));
        if master.directed_preview() {
            dashed(&[rect.left_center(), rect.right_center()]);
        } else if let Some(figure) = outline {
            let place = placed_in(&figure, rect);
            for (points, triangles) in &figure.areas {
                let mut mesh = egui::Mesh::default();
                for p in points {
                    mesh.colored_vertex(place(p), t.edit_fill);
                }
                for [a, b, c] in triangles {
                    if let (Ok(a), Ok(b), Ok(c)) = (u32::try_from(*a), u32::try_from(*b), u32::try_from(*c))
                        && [a, b, c].iter().all(|n| (*n as usize) < points.len())
                    {
                        mesh.add_triangle(a, b, c);
                    }
                }
                painter.add(Shape::mesh(mesh));
                dashed(&points.iter().map(&place).collect::<Vec<_>>());
            }
            for line in &figure.lines {
                dashed(&line.iter().map(&place).collect::<Vec<_>>());
            }
        } else {
            painter.rect_filled(rect, 2.0, t.edit_fill);
            dashed(&[rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom(), rect.left_top()]);
        }
        // The figure a page-sized master draws, inside its square: its outline alone, since the square is tinted already.
        if let Some(figure) = shape.and_then(|s| s.figure.as_deref()) {
            let place = placed_in(figure, rect);
            for path in figure.areas.iter().map(|(points, _)| points).chain(&figure.lines) {
                dashed(&path.iter().map(&place).collect::<Vec<_>>());
            }
        }
        if let Some((cx, _, marks)) = &over {
            let painter = painter.with_clip_rect(cx.area);
            super::paint::paint_marks(&painter, &t, cx, marks);
            // The insertion bar of a classifier, over the ghost and the shapes.
            let place: Option<ListPlace> = self.ui.edit.tile_landing.as_ref().and_then(TileLanding::place);
            paint_places(&painter, &t, cx, place.as_slice());
        }
        Some(rect)
    }

    /// Points to an inch on the page on view.
    fn current_scale(&self) -> Option<f64> {
        let page = self.ui.page?;
        self.ui.views.get(&page).map(crate::canvas::view::View::scale)
    }
}
