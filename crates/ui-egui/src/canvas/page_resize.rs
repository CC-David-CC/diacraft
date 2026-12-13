//! Resizing the paper by a Ctrl drag. The page and all its shapes stay untouched until release.

use diacraft_engine::draw::{MAX_PAGE_INCHES, MIN_PAGE_INCHES};
use egui::{Context, CursorIcon, Id, Key, Modifiers, PointerButton, Pos2, Rect, Response, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::json;

use crate::app::DiacraftApp;
use crate::edit::{Cx, Tool, held_keys};
use crate::theme::{self, Tokens, size};

use super::page_drawing::PageSettings;
use super::view::View;

const EDGE_REACH: f32 = 6.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Near,
    Far,
}

#[derive(Clone, Copy)]
struct Edges {
    x: Option<Side>,
    y: Option<Side>,
}

impl Edges {
    fn at(page: Rect, at: Pos2) -> Option<Self> {
        if !page.is_finite() || !page.expand(EDGE_REACH).contains(at) {
            return None;
        }
        let edge = |at: f32, near: f32, far: f32| {
            let (a, b) = ((at - near).abs(), (at - far).abs());
            (a.min(b) <= EDGE_REACH).then_some(if a <= b { Side::Near } else { Side::Far })
        };
        // Y is up in paper coordinates: the near edge is the bottom rather than the top.
        let result = Self { x: edge(at.x, page.left(), page.right()), y: edge(at.y, page.bottom(), page.top()) };
        (result.x.is_some() || result.y.is_some()).then_some(result)
    }

    fn cursor(self) -> CursorIcon {
        match (self.x, self.y) {
            (Some(x), Some(y)) if x == y => CursorIcon::ResizeNeSw,
            (Some(_), Some(_)) => CursorIcon::ResizeNwSe,
            (Some(_), None) => CursorIcon::ResizeHorizontal,
            _ => CursorIcon::ResizeVertical,
        }
    }

    fn changed(self, before: (f64, f64), delta: (f64, f64)) -> Dimensions {
        let one = |old: f64, change: f64, side| match side {
            Some(Side::Near) => {
                let size = (old - change).clamp(MIN_PAGE_INCHES, MAX_PAGE_INCHES);
                (old - size, size)
            }
            Some(Side::Far) => (0.0, (old + change).clamp(MIN_PAGE_INCHES, MAX_PAGE_INCHES)),
            None => (0.0, old),
        };
        let (x, w) = one(before.0, delta.0, self.x);
        let (y, h) = one(before.1, delta.1, self.y);
        Dimensions { origin: (x, y), size: (w, h) }
    }
}

#[derive(Clone, Copy)]
struct Dimensions {
    origin: (f64, f64),
    size: (f64, f64),
}

#[derive(Clone, Copy)]
struct Gesture {
    drawing: u64,
    revision: u64,
    page: u32,
    edges: Edges,
    // Use this view through the drag, so a change of window or paint does not change the paper delta.
    view: View,
    area: Rect,
    initial: (f64, f64),
    start: (f64, f64),
    last: Pos2,
    cancelled: bool,
}

impl Gesture {
    fn dimensions(self) -> Dimensions {
        let at = self.view.to_page(self.area, self.last);
        self.edges.changed(self.initial, (at.0 - self.start.0, at.1 - self.start.1))
    }
}

pub(super) struct Preview {
    rect: Rect,
    size: (f64, f64),
}

impl Preview {
    /// The paper `draft` on the screen, on the page as this frame draws it in `area`: the window can change its size during the drag.
    fn of(draft: Dimensions, view: &View, area: Rect) -> Self {
        let (x, y) = draft.origin;
        let (w, h) = draft.size;
        let top_left = view.to_screen(area, (x, y + h));
        let bottom_right = view.to_screen(area, (x + w, y));
        Self { rect: Rect::from_min_max(top_left, bottom_right), size: draft.size }
    }
}

#[derive(Default)]
pub(super) struct Input {
    pub captured: bool,
    pub committed: bool,
    pub cursor: Option<CursorIcon>,
    pub preview: Option<Preview>,
}

fn drag_id() -> Id {
    Id::unique("page_edge_resize")
}

pub(super) fn active(ctx: &Context) -> bool {
    ctx.data(|data| data.get_temp::<Gesture>(drag_id()).is_some())
}

/// What one frame's input says to a resize: where the pointer is, the keys held and the buttons.
struct Frame {
    pointer: Option<Pos2>,
    mods: Modifiers,
    pressed: bool,
    released: bool,
    down: bool,
    escape: bool,
    lost_focus: bool,
}

impl Frame {
    fn read(ctx: &Context) -> Self {
        ctx.input(|i| Self {
            pointer: i.pointer.latest_pos().filter(|p| p.x.is_finite() && p.y.is_finite()),
            mods: held_keys(i),
            pressed: i.pointer.button_pressed(PointerButton::Primary),
            released: i.pointer.primary_released(),
            down: i.pointer.primary_down(),
            escape: i.key_pressed(Key::Escape),
            lost_focus: i.events.iter().any(|event| matches!(event, egui::Event::WindowFocused(false))),
        })
    }
}

impl DiacraftApp {
    /// The page's edge as the pointer meets it this frame: a drag in progress goes on, or a press on an edge with Ctrl held begins one.
    pub(super) fn resize_page_input(&mut self, response: &Response, page: u32, area: Rect, settings: PageSettings, view: &mut View) -> Input {
        let ctx = &response.ctx;
        let frame = Frame::read(ctx);
        match ctx.data(|d| d.get_temp::<Gesture>(drag_id())) {
            Some(gesture) => self.go_on_resizing(ctx, gesture, &frame, page, area, view),
            None => self.begin_resizing(response, &frame, page, area, settings, view),
        }
    }

    /// A drag is on: follow the pointer, and on its end commit it, or drop it when it was cancelled.
    fn go_on_resizing(&mut self, ctx: &Context, mut gesture: Gesture, frame: &Frame, page: u32, area: Rect, view: &mut View) -> Input {
        if let Some(pointer) = frame.pointer {
            gesture.last = pointer;
        }
        gesture.cancelled |= frame.escape
            || self.is_modal_open()
            || gesture.drawing != self.ui.generation
            || gesture.revision != self.session().revision()
            || gesture.page != page;
        let mut answer = Input { captured: true, ..Default::default() };
        if frame.lost_focus || frame.released || !frame.down {
            ctx.data_mut(|d| d.remove::<Gesture>(drag_id()));
            // A focus or pointer capture loss is a cancellation, not a deliberate release.
            if frame.released && !frame.lost_focus && !gesture.cancelled {
                answer.committed = self.commit_resizing(&gesture, page, view);
            }
        } else {
            if !gesture.cancelled {
                answer.cursor = Some(gesture.edges.cursor());
                answer.preview = Some(Preview::of(gesture.dimensions(), view, area));
            }
            ctx.data_mut(|d| d.insert_temp(drag_id(), gesture));
        }
        answer
    }

    /// The release of a drag: Auto Size off and the new size, with the new origin, as one undo step. → whether the page changed.
    fn commit_resizing(&mut self, gesture: &Gesture, page: u32, view: &mut View) -> bool {
        let draft = gesture.dimensions();
        if draft.size == gesture.initial {
            return false;
        }
        let ((origin_x, origin_y), (width, height)) = (draft.origin, draft.size);
        let params = json!({
            "commands": [
                {"command": "page.auto_size", "params": {"page": page, "on": false}},
                {"command": "page.size", "params": {"page": page, "width": width, "height": height, "origin_x": origin_x, "origin_y": origin_y}}
            ],
            "label": "Resize page",
        });
        match self.execute("command.batch", &params) {
            Ok(_) => {
                // The paper's new origin and all carried content stay under the pointer's old view.
                view.center.0 -= origin_x;
                view.center.1 -= origin_y;
                view.fitted = false;
                true
            }
            Err(why) => {
                self.set_notice(&diacraft_engine::shown(&why.to_string(), 300));
                false
            }
        }
    }

    /// No drag is on: with Ctrl held over an edge the cursor says so, and a press there begins one. What the drawing takes a press on keeps it: a shape
    /// under the pointer (Ctrl on a shape copies it, wherever it lies), a handle of the selection, an open text box (`DiacraftApp::drawing_owns_press`).
    fn begin_resizing(&mut self, response: &Response, frame: &Frame, page: u32, area: Rect, settings: PageSettings, view: &mut View) -> Input {
        let can_resize = (frame.mods.command || frame.mods.ctrl)
            && !frame.mods.shift
            && !frame.mods.alt
            && !frame.lost_focus
            && !self.is_modal_open()
            && !self.ui.edit.dragging()
            && self.tool() == Tool::Pointer
            && response.hovered();
        let Some(at) = frame.pointer.filter(|_| can_resize) else { return Input::default() };
        let size = settings.size;
        let Some(edges) = Edges::at(view.page_rect(area, size), at) else { return Input::default() };
        if self.drawing_owns_press(&Cx { area, view: *view, page, settings }, at) {
            return Input::default();
        }
        if frame.pressed {
            let gesture = Gesture {
                drawing: self.ui.generation,
                revision: self.session().revision(),
                page,
                edges,
                view: *view,
                area,
                initial: size,
                start: view.to_page(area, at),
                last: at,
                cancelled: false,
            };
            response.ctx.data_mut(|d| d.insert_temp(drag_id(), gesture));
        }
        Input { captured: frame.pressed, cursor: Some(edges.cursor()), ..Default::default() }
    }

    pub(super) fn paint_page_resize(&mut self, ui: &Ui, area: Rect, t: &Tokens, draft: Preview) {
        let painter = ui.painter_at(area);
        painter.rect_filled(draft.rect, 0.0, t.accent_wash());
        painter.rect_stroke(draft.rect, 0.0, Stroke::new(1.5, t.accent), StrokeKind::Inside);
        let (width, height) = draft.size;
        let label = painter.layout_no_wrap(format!("{width:.2} × {height:.2} in"), theme::font(size::LABEL), t.accent_text);
        let bounds = label.size() + vec2(12.0, 6.0);
        let x = draft.rect.right().min(area.right() - bounds.x).max(area.left());
        let y = (draft.rect.top() - bounds.y - 5.0).clamp(area.top(), (area.bottom() - bounds.y).max(area.top()));
        let box_rect = Rect::from_min_size(pos2(x, y), bounds);
        painter.rect_filled(box_rect, 3.0, t.accent);
        painter.galley(box_rect.min + vec2(6.0, 3.0), label, t.accent_text);
        self.note("canvas.resizePage", box_rect, true);
    }
}

#[cfg(kani)]
mod kani_proofs;
