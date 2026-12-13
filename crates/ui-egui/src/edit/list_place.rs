//! The insertion bar of a classifier list: where a Member or a Separator being dragged would go. That it shows is a project rule: no census row measured its look.
//!
//! **The window holds no rule of where a shape joins.** While a shape of the Shapes window (`tiles.rs`) or shapes on the page (`gesture.rs`) are dragged, the window asks the engine,
//! `draw::container::list_place`, where a shape of those categories with its middle there would go, and draws the bar of the answer, 2 points wide in the theme's accent, over the
//! shapes; with no answer, nothing. The bar is a hint: the drop and the release send `shape.drop` and `shape.move` as always, and the engine decides.
//!
//! **One answer for each place of the pointer and revision.** The answers are kept with the landing they were asked for (a tile's `TileLanding`, a move's `Landing`), which is worked
//! out again only when the pointer, the keys, the view or the drawing changed. What is dragged is read once for a drag: a tile's categories off the one drop on a copy that a drag makes
//! (`snap::DropPreview::categories`), a moved shape's, with what the move may not do to it, off the engine's `draw::container::list_drag` at the first frame of the move ([`Dragged`]).
//!
//! **The bar agrees with the drop**: the engine leaves out the shapes that never join (a list, a callout, a connector or a line, a pin a formula holds) and the items a list keeps;
//! a shape whose move lock holds an axis is asked about where the lock lets it go; and a move the engine would refuse whole (Lock Container, a pin a `GUARD` holds) has no bar.
//!
//! **Only a shape that names `Member`, `Separator`, `DbListItem` (a database entity's attribute or key separator) or `Interaction operand` (an alternative fragment's operand)
//! is asked about**, at most [`MAX_ASKED`] of the shapes moved, found among the first [`MAX_DRAGGED`](diacraft_engine::draw::container::MAX_DRAGGED)
//! of them: a move of thousands of members does not read the page thousands of times a frame.

use std::cell::Cell;
use std::sync::Arc;

use diacraft_engine::doc::Document;
use diacraft_engine::draw::container::{ListDrag, ListPlace, list_drag, list_place};
use egui::{Painter, Stroke};

use super::Cx;
use super::geom::P;
use crate::app::DiacraftApp;
use crate::theme::Tokens;

/// The most moved shapes asked about at one place of the pointer.
const MAX_ASKED: usize = 16;
/// The bar's width, in points.
const WIDTH: f32 = 2.0;

thread_local! {
    static QUERIES: Cell<u64> = const { Cell::new(0) };
}

/// How many times the engine was asked where a dragged shape would join, on this thread: what a test holds a drag to.
pub fn queries() -> u64 {
    QUERIES.with(Cell::get)
}

/// Starts [`queries`] again.
pub fn reset_queries() {
    QUERIES.with(|q| q.set(0));
}

/// The categories of the shapes that can be an item of a list DiaCraft lays out as a classifier's: a classifier's own, an entity's and an alternative fragment's.
const ITEM_CATEGORIES: [&str; 4] = ["Member", "Separator", "DbListItem", "Interaction operand"];

/// Whether a shape that names these categories can be an item of such a list.
fn may_join(categories: &[String]) -> bool {
    categories.iter().any(|c| ITEM_CATEGORIES.iter().any(|item| c.eq_ignore_ascii_case(item)))
}

/// Where a shape of these categories whose middle is at `centre` would join, as the engine says. `None` for a shape that can join none, and for a page the engine cannot read in the
/// work one command may take: the drop or the release answers for itself.
fn ask(doc: &Document, page: u32, centre: P, categories: &[String], moving: &[u32]) -> Option<ListPlace> {
    if !may_join(categories) {
        return None;
    }
    QUERIES.with(|q| q.set(q.get().saturating_add(1)));
    let words: Vec<&str> = categories.iter().map(String::as_str).collect();
    list_place(doc, page, centre, &words, moving).ok().flatten()
}

/// One answer for each list, the earliest place: the shapes that join a list go there together, where the first of them goes.
fn one_for_each_list(found: impl IntoIterator<Item = ListPlace>) -> Vec<ListPlace> {
    let mut places: Vec<ListPlace> = Vec::new();
    for found in found {
        match places.iter_mut().find(|p| p.list == found.list) {
            Some(kept) if found.at < kept.at => *kept = found,
            Some(_) => {}
            None => places.push(found),
        }
    }
    places
}

/// What a move's drag asks about, read once for the drag and again only when the drawing changes.
#[derive(Clone, Debug)]
pub(super) struct Dragged {
    /// The drawing's generation and revision it was read at.
    key: (u64, u64),
    /// The shapes that may join (those that name `Member` or `Separator`, at most [`MAX_ASKED`]), and what refuses the move.
    drag: Arc<ListDrag>,
    /// The shapes that move: never a target, and left out of the places. None for a copy-drag, whose originals stay.
    moving: Arc<[u32]>,
}

impl Dragged {
    pub(super) fn is_for(&self, key: (u64, u64)) -> bool {
        self.key == key
    }
}

impl DiacraftApp {
    /// The insertion bars that are up: a tile's, or those of the shapes being moved. What the tests read.
    pub fn list_places(&self) -> Vec<ListPlace> {
        if let Some(tile) = self.ui.edit.tile_landing.as_ref() {
            return tile.place().into_iter().collect();
        }
        self.ui.edit.gesture.as_ref().filter(|g| g.active).map(|g| g.landing.places.clone()).unwrap_or_default()
    }

    /// Where a master that names these categories, dropped with its middle at `at` on `page`, would join.
    pub(super) fn tile_place(&self, page: u32, at: P, categories: &[String]) -> Option<ListPlace> {
        ask(self.session.document()?, page, at, categories, &[])
    }

    /// What the move of `ids` on `page` asks about; with `copy` (a Ctrl-drag) the originals stay and are targets, and no shape is left out.
    pub(super) fn dragged_shapes(&self, page: u32, ids: &[u32], copy: bool) -> Dragged {
        let key = (self.ui.generation, self.session.revision());
        let moved: Vec<u32> = if copy { ids.to_vec() } else { self.moving_of(ids) };
        let moving: Arc<[u32]> = if copy { Arc::from(Vec::new()) } else { Arc::from(moved.clone()) };
        // A page the engine cannot read in the work one command may take gives no bar: the release answers for itself.
        let mut drag = self.session.document().and_then(|doc| list_drag(doc, page, &moved, copy).ok()).unwrap_or_default();
        drag.movers.retain(|m| may_join(&m.categories));
        drag.movers.truncate(MAX_ASKED);
        Dragged { key, drag: Arc::new(drag), moving }
    }

    /// Where the shapes of a move that has gone `delta` would join.
    pub(super) fn move_places(&self, page: u32, dragged: &Dragged, delta: P) -> Vec<ListPlace> {
        let Some(doc) = self.session.document() else { return Vec::new() };
        if dragged.drag.refused_at(delta) {
            return Vec::new();
        }
        one_for_each_list(dragged.drag.movers.iter().filter_map(|m| ask(doc, page, m.goes(delta)?, &m.categories, &dragged.moving)))
    }
}

/// Draws the bars of `places` over the shapes.
pub(super) fn paint_places(painter: &Painter, t: &Tokens, cx: &Cx, places: &[ListPlace]) {
    for place in places {
        let (a, b) = (cx.screen_at(place.bar.0), cx.screen_at(place.bar.1));
        if [a, b].iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
            painter.line_segment([a, b], Stroke::new(WIDTH, t.accent));
        }
    }
}
