//! Dragging rows out of the External Data window (the replace choices; vectors).
//!
//! **A drag starts on a line of the grid** (`grid.rs`) and carries every row selected there, as the lines show them; one that starts on a row that is not selected takes that
//! row alone. From then on the window follows the pointer itself, not the line it began on: a line that scrolls out of view or a data set that changes does not lose the drag, and
//! the button coming up ends it wherever the pointer is.
//!
//! **Where the pointer is** decides what letting go does, and the pointer shows it (the cursor, and a note beside the pointer on the drawing):
//!
//! - **Over a shape** (the front-most shape a click there would meet, which is highlighted): the first row carried is linked to it by `window.linkRow`, one undo step, **Link Row to
//!   Shape**. That command asks the question of where the data set's rule is Prompt on existing link and the shape holds another of its rows, so the drag asks no
//!   question of its own. Under Never the shape keeps its row and the status bar says so, with no command sent; under Always the new row takes the place of the old.
//! - **Over blank space of the page**: one shape for each row, of the master selected in the Shapes window (the Rectangle with none), by `data.create_shapes` with the first shape
//!   centred where the pointer is and each of the next down and right of the one before, one undo step, **Drop On Page** for one row and **Drop Many Linked Shapes** for more (census
//!   2026-12-13). The shapes are selected.
//! - **Anywhere else** (the window itself, the ribbon, the status bar, outside the drawing): nothing happens.
//!
//! **Escape cancels** the drag. The drag then stays until the button comes up, so that letting go does nothing and the keys that act on the drawing leave it alone meanwhile. A drag
//! never edits the data set; a window command that opens a dialog over the drag ends it.

use diacraft_engine::doc::data_sets::LinkReplace;
use diacraft_engine::shown;
use egui::{Context, CursorIcon, Id, Key, LayerId, Modifiers, Order, Rect, Stroke, StrokeKind, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::edit::inch;
use crate::shape_data::words;
use crate::theme::{self, Tokens, size};

/// The most characters of a data set's name the status bar repeats.
const NAME_CHARS: usize = 40;
/// The room, in points, between the pointer and the note beside it.
const NOTE_GAP: f32 = 16.0;

/// What the pointer is over while rows are dragged, as the last frame found it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Over {
    /// Not over the drawing: letting go does nothing.
    Nothing,
    /// Over blank space of the page, at this point in inches: letting go makes shapes.
    Page((f64, f64)),
    /// Over this shape: letting go links the first row to it.
    Shape(u32),
}

impl Over {
    /// What the window state calls it.
    const fn word(self) -> &'static str {
        match self {
            Over::Nothing => "none",
            Over::Page(_) => "page",
            Over::Shape(_) => "shape",
        }
    }
}

/// Rows being dragged out of the grid.
#[derive(Clone, Debug)]
pub(super) struct RowDrag {
    /// The data set the rows are of.
    set: u32,
    /// The rows carried, in the order the grid shows them.
    rows: Vec<u32>,
    /// Escape was pressed: letting go does nothing.
    cancelled: bool,
    /// What the pointer was over at the end of the last frame.
    over: Over,
}

impl RowDrag {
    pub(super) fn new(set: u32, rows: Vec<u32>) -> Self {
        RowDrag { set, rows, cancelled: false, over: Over::Nothing }
    }

    /// What the window state says of the drag: the data set and rows, whether Escape cancelled it, and what the pointer is over (`none`, `page` or `shape`, with the shape).
    pub(super) fn state(&self) -> Value {
        let shape = match self.over {
            Over::Shape(id) => Some(id),
            _ => None,
        };
        json!({"set": self.set, "rows": self.rows, "cancelled": self.cancelled, "over": self.over.word(), "shape": shape})
    }
}

impl DiacraftApp {
    /// Escape during a drag of rows: the drag is cancelled, and the key is not the drawing's (its selection stays). Gives whether a drag took the key.
    pub(super) fn row_drag_escape(&mut self, ctx: &Context) -> bool {
        let Some(drag) = self.ui.external_data.drag.as_mut() else { return false };
        if !ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            return false;
        }
        drag.cancelled = true;
        ctx.request_repaint();
        true
    }

    /// Follows a drag of rows, once a frame, when the window has been drawn: what the pointer is over is found and shown while the button is down, and where it comes up the rows
    /// land. A data set that is gone, or a dialog that has opened over the drag, ends it with nothing done.
    pub(crate) fn external_data_drag_frame(&mut self, ctx: &Context) {
        let Some(mut drag) = self.ui.external_data.drag.take() else { return };
        let there = self.session.document().is_some_and(|doc| doc.data_sets.get(drag.set).is_some());
        if !there || self.is_modal_open() {
            return;
        }
        drag.over = if drag.cancelled { Over::Nothing } else { self.row_drag_over(ctx) };
        if ctx.input(|i| i.pointer.primary_down()) {
            self.paint_row_drag(ctx, &drag);
            self.ui.external_data.drag = Some(drag);
            return;
        }
        if !drag.cancelled {
            self.drop_rows(&drag);
        }
    }

    /// What the pointer is over: a shape of the page on view, blank space of it, or nothing of the drawing.
    fn row_drag_over(&mut self, ctx: &Context) -> Over {
        let Some((cx, at)) = self.canvas_page_point(ctx) else { return Over::Nothing };
        match self.shape_under(&cx, at) {
            Some(shape) => Over::Shape(shape),
            None => Over::Page(at),
        }
    }

    /// The rows let go where the pointer is.
    fn drop_rows(&mut self, drag: &RowDrag) {
        let Some(page) = self.current_page() else { return };
        match drag.over {
            Over::Nothing => {}
            Over::Shape(shape) => self.link_dropped_row(drag, page, shape),
            Over::Page(at) => self.create_dropped_rows(drag, page, at),
        }
        // Rows that reached the drawing give it the keyboard back.
        if drag.over != Over::Nothing {
            self.ui.external_data.grid.give_back_keys();
        }
    }

    /// The first row carried is linked to `shape`. A data set whose rule is Never keeps the old link, and the status bar says so.
    fn link_dropped_row(&mut self, drag: &RowDrag, page: u32, shape: u32) {
        let Some(&row) = drag.rows.first() else { return };
        let never = self.session.document().and_then(|doc| {
            let data = doc.data_sets.get(drag.set)?;
            data.row_of_shape(page, shape).filter(|&held| held != row)?;
            (data.settings().replace_links == LinkReplace::Never).then(|| shown(data.name(), NAME_CHARS))
        });
        if let Some(name) = never {
            self.set_notice(&format!("{name} never replaces an existing link, so the shape stays linked to its row."));
            return;
        }
        // The question of a data set that prompts is `window.linkRow`'s to ask, and a refusal is said in the status bar.
        let params = json!({"set": drag.set, "row": row, "shapes": [shape], "page": page});
        if let Err(e) = self.execute("window.linkRow", &params) {
            self.set_notice(&words(&e));
        }
    }

    /// One shape for each row carried, with the first centred at `at`, of the master selected in the Shapes window.
    fn create_dropped_rows(&mut self, drag: &RowDrag, page: u32, at: (f64, f64)) {
        let mut params = json!({"set": drag.set, "rows": drag.rows, "page": page, "at": {"x": inch(at.0), "y": inch(at.1)}});
        let masters = self.selected_masters();
        if let Some(master) = masters.first() {
            params["master"] = json!(master.id);
            if let Some(stencil) = master.stencil.as_ref().or(master.member_of.as_ref()) {
                params["stencil"] = json!(stencil);
            }
        }
        match self.execute("data.create_shapes", &params) {
            Ok(answer) => {
                let made: Vec<u32> = answer["ids"]
                    .as_array()
                    .map(|ids| ids.iter().filter_map(|id| id.as_u64().and_then(|id| u32::try_from(id).ok())).collect())
                    .unwrap_or_default();
                self.keep_preview(page, &made);
                self.select(&made);
            }
            Err(e) => self.set_notice(&words(&e)),
        }
    }

    /// The cursor, the shape the rows would link to, and a note beside the pointer, while the button is down.
    fn paint_row_drag(&mut self, ctx: &Context, drag: &RowDrag) {
        ctx.set_cursor_icon(match drag.over {
            Over::Nothing => CursorIcon::NoDrop,
            Over::Shape(_) => CursorIcon::Alias,
            Over::Page(_) => CursorIcon::Copy,
        });
        let note = match drag.over {
            Over::Nothing => return,
            Over::Shape(_) => "Link to this shape".to_owned(),
            Over::Page(_) if drag.rows.len() == 1 => "Make a shape from this row".to_owned(),
            Over::Page(_) => format!("Make {} shapes from these rows", drag.rows.len()),
        };
        let (Some(pointer), Some(page)) = (ctx.input(|i| i.pointer.latest_pos()), self.current_page()) else { return };
        let Some(cx) = self.cx_of(page) else { return };
        let t = Tokens::get(ctx);
        let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("external_data_row_drag")));
        if let Over::Shape(id) = drag.over
            && let Some((low, high)) = self.scene_box(id)
        {
            let shape = Rect::from_two_pos(cx.screen_at(low), cx.screen_at(high)).expand(2.0);
            let on_view = painter.with_clip_rect(cx.area);
            on_view.rect_filled(shape, 0.0, t.edit_fill);
            on_view.rect_stroke(shape, 0.0, Stroke::new(2.0, t.edit_line), StrokeKind::Outside);
        }
        let galley = painter.layout(note, theme::font(size::LABEL), t.text, 400.0);
        let pad = vec2(6.0, 3.0);
        let mut chip = Rect::from_min_size(pointer + vec2(NOTE_GAP, NOTE_GAP), galley.size() + pad * 2.0);
        // Beside the pointer, and inside the window: at the right or the bottom edge it goes to the left of the pointer or above it.
        let screen = ctx.content_rect();
        if chip.right() > screen.right() {
            chip = chip.translate(vec2(-(chip.width() + 2.0 * NOTE_GAP), 0.0));
        }
        if chip.bottom() > screen.bottom() {
            chip = chip.translate(vec2(0.0, -(chip.height() + 2.0 * NOTE_GAP)));
        }
        painter.rect_filled(chip, 3.0, t.panel_fill);
        painter.rect_stroke(chip, 3.0, Stroke::new(1.0, t.separator), StrokeKind::Inside);
        painter.galley(chip.min + pad, galley, t.text);
    }
}
