//! Shift+F10 and the Menu key on the drawing: the menu a right click on the first shape selected opens, at the middle of its box, or with nothing selected the empty
//! page's menu at the last press on the drawing area, a little lower, or in the middle of the drawing window when there has been none. They are the drawing's keys, so they stand aside while a
//! text box, a pane, a ribbon control or a dialog has the keyboard (`keys.rs`, `keyboard_taken`). Escape closes the menu as it closes a right click's, and the keyboard is the drawing's again.

use egui::{Context, Key, Modifiers, Pos2, Response, vec2};

use super::geom::P;
use crate::app::DiacraftApp;

/// How far below the last press on the drawing area the keyboard's menu opens with nothing selected, in logical pixels (the census saw 27 at 125 %).
const BELOW_LAST_PRESS: f32 = 22.0;

/// A menu the keyboard asked for: where on the screen it opens, and whether it is still to open.
#[derive(Clone, Copy, Debug)]
pub(super) struct KeyMenu {
    at: Pos2,
    fresh: bool,
}

impl DiacraftApp {
    /// Shift+F10 or the Menu key: asks for the drawing's menu on page `page`. → whether one of the two was pressed.
    pub(super) fn run_menu_key(&mut self, ctx: &Context, page: u32) -> bool {
        let pressed = ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::F10) || i.consume_key(Modifiers::NONE, Key::Menu));
        if pressed {
            self.ask_drawing_menu(ctx, page);
        }
        pressed
    }

    /// The menu of the first shape selected, as a right click at the middle of its box would open it, or the page's where nothing is selected, at the last press on the drawing area a little
    /// lower, or in the middle of the drawing window when there has been none. A shape that is scrolled off the drawing window has its menu at the window's nearest edge.
    fn ask_drawing_menu(&mut self, ctx: &Context, page: u32) {
        let Some(cx) = self.cx_of(page) else { return };
        self.ensure_scene(page);
        let selected = self.ui.edit.selection.first().copied().filter(|_| self.ui.edit.selection_page == Some(page));
        let first = selected.and_then(|id| self.scene_corners(id).map(|corners| (id, middle(corners))));
        let (hit, at) = match first {
            Some((id, centre)) => (Some(id), cx.screen_at(centre)),
            None => {
                let at = self.ui.edit.last_press.map_or_else(|| cx.area.center(), |p| cx.screen_at(p) + vec2(0.0, BELOW_LAST_PRESS));
                (None, at)
            }
        };
        let at = if at.x.is_finite() && at.y.is_finite() { cx.area.clamp(at) } else { cx.area.center() };
        // What a right click keeps: Paste goes where the menu is, and the menu's rows are about the shape named.
        self.ui.edit.context = Some(cx.page_at(at));
        self.ui.edit.context_hit = hit;
        self.ui.edit.key_menu = Some(KeyMenu { at, fresh: true });
        ctx.request_repaint();
    }

    /// The popup of the drawing's menu: a right click's, at the pointer, or the keyboard's, at the place it asked for. `response` is the drawing area's.
    pub(crate) fn drawing_menu_popup<'a>(&mut self, response: &Response) -> egui::Popup<'a> {
        let popup = egui::Popup::context_menu(response);
        // A click takes the menu over: a right click opens it at the pointer, and a left click closes it.
        if response.secondary_clicked() || response.clicked() {
            self.ui.edit.key_menu = None;
        }
        let Some(menu) = self.ui.edit.key_menu else { return popup };
        if menu.fresh {
            self.ui.edit.key_menu = Some(KeyMenu { fresh: false, ..menu });
            popup.at_position(menu.at).open_memory(Some(egui::SetOpenCommand::Bool(true)))
        } else if egui::Popup::is_id_open(&response.ctx, egui::Popup::default_response_id(response)) {
            popup.at_position(menu.at)
        } else {
            self.ui.edit.key_menu = None;
            popup
        }
    }
}

/// The middle of a box given by its four corners: the middle of a turned box as of a straight one.
fn middle(corners: [P; 4]) -> P {
    let (x, y) = corners.iter().fold((0.0, 0.0), |(x, y), corner| (x + corner.0, y + corner.1));
    (x / 4.0, y / 4.0)
}
