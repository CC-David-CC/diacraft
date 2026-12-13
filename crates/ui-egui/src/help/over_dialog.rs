//! The Help pane while a dialog is up (design §4.4). egui's `Modal` senses nothing under its shade, so while a dialog is up the pane
//! is drawn in an area of its own at its place in the dock, kept above the dialog's layer (`Context::set_layer_order`): the wheel scrolls it, its links and
//! buttons work, and a click in it gives it the keyboard until a click in the dialog takes it back. A press in the pane is no press outside the dialog, and
//! the dialog keeps what was typed or chosen in it. The File view and Presentation Mode have no dock, so over them the pane is at the right edge of the window.

use egui::{Context, Id, LayerId, Order, Rect, Sense, UiBuilder, pos2};

use crate::app::DiacraftApp;
use crate::panes::Pane;
use crate::splash::SplashKind;
use crate::theme::Tokens;

/// The area the pane is drawn in over a dialog.
fn area_id() -> Id {
    Id::unique("help.over_dialog")
}

/// The layer of that area.
pub(super) fn layer() -> LayerId {
    LayerId::new(Order::Foreground, area_id())
}

/// How wide the pane is over the File view, which has no dock to take its width from, and how far below the top of the window it starts.
const FILE_VIEW_WIDTH: f32 = 300.0;
const FILE_VIEW_TOP: f32 = 34.0;

impl DiacraftApp {
    /// Whether a dialog is up: a card or a dialog, the About panel too, and not the splash at the start of the window.
    pub(crate) fn help_dialog_up(&self) -> bool {
        self.modal_besides_splash() || self.ui.splash.as_ref().is_some_and(|splash| splash.kind() == SplashKind::About)
    }

    /// Where the dock leaves the Help pane for the area above the dialog; the dock calls this in place of drawing the pane.
    pub(crate) fn help_leave_to_dialog(&mut self, area: Rect) {
        self.ui.help.over = Some(area);
    }

    /// Draws the pane above the dialog, before the dialogs of the frame are drawn.
    pub(crate) fn help_over_dialog(&mut self, ctx: &Context, t: Tokens) {
        let from_dock = self.ui.help.over.take();
        let Some(rect) = from_dock.or_else(|| self.help_over_file_view(ctx)) else { return };
        self.help_area(Some(rect));
        let first = !ctx.memory(|m| m.areas().visible_last_frame(&layer()));
        egui::Area::new(area_id()).order(Order::Foreground).fixed_pos(rect.min).constrain(false).fade_in(false).movable(false).show(ctx, |ui| {
            let mut pane = ui.new_child(UiBuilder::new().max_rect(rect).scope_id(Id::unique("help.pane")));
            pane.set_clip_rect(rect);
            pane.painter().rect_filled(rect, 0.0, t.panel_fill);
            // The pane takes every press in its rectangle: none of them reaches the shade of the dialog under it.
            pane.interact(rect, area_id().with("ground"), Sense::click_and_drag());
            self.help_space(&mut pane, &t, rect);
            ui.expand_to_include_rect(rect);
        });
        // Above the dialog on view, and above that the menus the dialog has open.
        let dialog = ctx.memory(|m| m.top_modal_layer());
        let mut order: Vec<LayerId> = dialog.into_iter().chain([layer()]).collect();
        if let Some(dialog) = dialog {
            order.extend(ctx.memory(|m| m.areas().child_layers(dialog).collect::<Vec<_>>()));
        }
        ctx.set_layer_order(&order);
        // With the keyboard on the pane, Enter is the pane's: a focused link or button has read it above, and no dialog takes it for its OK.
        if self.help_keys_held() {
            ctx.input_mut(|i| crate::shortcuts::consume_exact(i, egui::Modifiers::NONE, egui::Key::Enter));
        }
        if first {
            // The order is known to the next frame, which is the first the pane takes input in.
            ctx.request_repaint();
        }
    }

    /// The pane's place over a window with no dock (the File view, Presentation Mode), when a dialog is up there and the pane is open and on top of its space.
    fn help_over_file_view(&self, ctx: &Context) -> Option<Rect> {
        if (self.ui.backstage.is_none() && !self.presenting()) || !self.help_dialog_up() || !self.help_on_top() {
            return None;
        }
        let screen = ctx.content_rect();
        let width = FILE_VIEW_WIDTH.min(screen.width() * 0.45);
        Some(Rect::from_min_max(pos2(screen.right() - width, screen.top() + FILE_VIEW_TOP), screen.max))
    }

    /// Opens the Help pane and puts it on top of its space. A pane is not drawn in the File view, so the File view closes, unless a dialog is up over it.
    pub(crate) fn help_bring_up(&mut self) {
        if !self.help_dialog_up() {
            self.ui.backstage = None;
        }
        self.ui.panes.open(Pane::Help);
        self.ui.panes.raise(Pane::Help);
    }
}
