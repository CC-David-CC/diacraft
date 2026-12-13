//! The title bar: the Quick Access Toolbar, the drawing's name followed by the application's, the search box,
//! the account, and the window buttons when the app draws its own frame.
//!
//! The order is (2024 to 2026) and R5 (the Quick Access Toolbar holds Save, Undo and Redo by
//! default). The account does nothing yet, so it is drawn quiet. The search box and its list are `help/search.rs`; a box
//! collapsed to a magnifier, or a window too narrow for the box, shows the magnifier at the right end.

use diacraft_help::tables::Place;
use egui::{Align, Align2, CornerRadius, Frame, Layout, Rect, Sense, Stroke, Ui, UiBuilder, Vec2, ViewportCommand, pos2, vec2};
use serde_json::json;

use crate::app::{DiacraftApp, TOP_BAR_MARGIN, TOP_BAR_ROW_HEIGHT, handed_to_os, window_button};
use crate::help::ScreenTips as _;
use crate::icons::{self, Base, Icon};
use crate::ribbon::keytips::Target;
use crate::theme::{self, Tokens, size};
use crate::widgets::{self, text_width, tip};

/// The application name, as the bar shows it after the drawing's.
pub const APP_NAME: &str = "DiaCraft";

/// The Quick Access Toolbar's default controls, with the engine command each runs (`None`: nothing yet).
pub const QAT: [(&str, Base, Option<&str>); 3] =
    [("Save", Base::Save, Some("file.save")), ("Undo", Base::Undo, Some("edit.undo")), ("Redo", Base::Redo, Some("edit.redo"))];

const QAT_BUTTON: f32 = 28.0;
const SEARCH_MAX: f32 = 300.0;
const SEARCH_MIN: f32 = 110.0;
const SEARCH_H: f32 = 26.0;
const MAGNIFIER: f32 = 28.0;

impl DiacraftApp {
    pub(crate) fn title_bar(&mut self, ui: &mut Ui, t: Tokens) {
        // A gallery the search box dropped is pressed once the ribbon has drawn its tab, which comes after this bar.
        self.search_advance_drop(ui.ctx());
        let frame = Frame::new().fill(t.top_bar_fill).inner_margin(TOP_BAR_MARGIN);
        let panel = egui::Panel::top("top_bar").show_separator_line(false).frame(frame).show(ui, |ui| {
            self.run_probe(crate::Stage::Panel("top_bar"));
            let (bar, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), TOP_BAR_ROW_HEIGHT), Sense::hover());
            if self.has_window_buttons() {
                // The whole strip, margin included; registered before the controls, which lie over it and take their own presses.
                let width = ui.ctx().content_rect().x_range();
                let (above, below) = (f32::from(TOP_BAR_MARGIN.top), f32::from(TOP_BAR_MARGIN.bottom));
                self.empty_title_bar(ui, Rect::from_x_y_ranges(width, (bar.top() - above)..=(bar.bottom() + below)));
            }
            self.title_bar_row(ui, &t, bar);
        });
        let rect = panel.response.rect;
        ui.painter().hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, t.separator));
    }

    fn empty_title_bar(&self, ui: &mut Ui, rect: Rect) {
        let id = ui.scope_id().with("empty_title_bar");
        // Sense only clicks: a draggable background would steal drags that started on a button, and the strip is not a Tab stop.
        let strip = ui.interact(rect, id, Sense::CLICK);
        if ui.input(|i| i.viewport().fullscreen == Some(true)) {
            return;
        }
        if strip.double_clicked()
            && let Some(action) = (self.title_bar_double_click)(ui.input(|i| i.viewport().maximized.unwrap_or(false)))
        {
            ui.ctx().send_viewport_cmd(action);
        }
        // A click-only widget can lose its response when a press turns into a drag. Remember who received the press.
        if ui.input(|i| i.pointer.primary_pressed()) {
            ui.data_mut(|d| d.insert_temp(id, strip.is_pointer_button_down_on()));
        }
        if ui.input(|i| i.pointer.primary_down() && i.pointer.is_decidedly_dragging() && i.pointer.delta() != Vec2::ZERO)
            && ui.data(|d| d.get_temp::<bool>(id).unwrap_or(false))
        {
            ui.data_mut(|d| d.remove::<bool>(id));
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
            handed_to_os(ui.ctx());
        }
    }

    fn title_bar_row(&mut self, ui: &mut Ui, t: &Tokens, bar: Rect) {
        let mut left = bar.left() + 2.0;
        // The window buttons of a frame the app draws, at the left or the right.
        let buttons = self.window_buttons_layout();
        if let Some(b) = &buttons {
            for button in &b.left {
                let r = Rect::from_min_size(pos2(left, bar.top()), vec2(32.0, bar.height()));
                ui.scope_builder(UiBuilder::new().max_rect(r).layout(Layout::left_to_right(Align::Center)), |ui| window_button(ui, *button, *t));
                left = r.right() + 2.0;
            }
        }
        // The Quick Access Toolbar starts directly after any left-side window buttons.
        left = self.quick_access(ui, t, left, bar);
        // The right end: the window buttons, then the account.
        let mut right = bar.right() - 2.0;
        if let Some(b) = &buttons {
            for button in b.right.iter().rev() {
                let r = Rect::from_min_size(pos2(right - 32.0, bar.top()), vec2(32.0, bar.height()));
                ui.scope_builder(UiBuilder::new().max_rect(r).layout(Layout::left_to_right(Align::Center)), |ui| window_button(ui, *button, *t));
                right = r.left() - 2.0;
            }
        }
        right = self.account(ui, t, right, bar);
        right = self.comments_button(ui, t, right, bar);
        self.name_and_search(ui, t, left + 6.0, right - 6.0, bar);
    }

    fn quick_access(&mut self, ui: &mut Ui, t: &Tokens, mut x: f32, bar: Rect) -> f32 {
        for (label, base, command) in QAT {
            let enabled = self.toolbar_enabled(label);
            // Undo and Redo name the step they would take; the element's id stays the button's own word.
            let name = self.step_name(label);
            let r = Rect::from_min_size(pos2(x, bar.center().y - QAT_BUTTON / 2.0), Vec2::splat(QAT_BUTTON));
            let resp = ui.interact(r, ui.scope_id().with(("qat", label)), if enabled { Sense::click() } else { Sense::hover() });
            widgets::name_button(&resp, enabled, &name);
            widgets::paint_button_bg(ui, r, &resp, enabled, false, t, 4);
            icons::paint(ui.painter(), r.shrink(5.0), Icon::of(base), t, enabled);
            self.note(format!("qat.{label}"), r, enabled);
            // A click, or the button's KeyTip (`ribbon/keytips.rs`).
            let keyed = self.keytips_take(Target::Toolbar(label)) && enabled;
            let places: Vec<Place> = command.map(|c| Place::Command(c.to_owned())).into_iter().collect();
            let clicked = resp.clicked();
            self.command_tip(&resp, &name, command, &places, enabled);
            if (clicked || keyed)
                && let Some(c) = command
            {
                if c == "file.save" {
                    // Save asks for a file first when the drawing has none.
                    self.save(ui.ctx());
                } else if let Err(e) = self.execute(c, &json!({})) {
                    self.set_notice(&e.to_string());
                }
            }
            x = r.right() + 1.0;
        }
        // The drop-down that customises the toolbar: nothing yet.
        let r = Rect::from_min_size(pos2(x, bar.center().y - 12.0), vec2(16.0, 24.0));
        let resp = ui.interact(r, ui.scope_id().with("qat_customise"), Sense::hover());
        widgets::name_button(&resp, false, "Customize Quick Access Toolbar");
        icons::chevron(ui.painter(), r.center(), 2.5, t.text_disabled);
        self.note("qat.customize", r, false);
        resp.menu_tip(tip("Customize Quick Access Toolbar", false));
        r.right() + 4.0
    }

    /// Whether the Quick Access Toolbar's button `button` can be used now.
    pub(crate) fn toolbar_enabled(&self, button: &str) -> bool {
        let command = QAT.iter().find(|(label, ..)| *label == button).and_then(|(.., command)| *command);
        command.is_some_and(|c| self.command_enabled(c).is_ok()) && (button != "Save" || self.can_save())
    }

    /// What the Quick Access Toolbar's button `button` is called: "Undo <label>" and "Redo <label>" with the name of the step the history would take back or put again (`History::next_undo_label`,
    /// `next_redo_label`), and the button's own word with no step, or for a button that names none.
    fn step_name(&self, button: &str) -> String {
        let history = self.session().history();
        let step = match button {
            "Undo" => history.and_then(|h| h.next_undo_label()),
            "Redo" => history.and_then(|h| h.next_redo_label()),
            _ => None,
        };
        step.map_or_else(|| button.to_owned(), |step| format!("{button} {step}"))
    }

    fn account(&mut self, ui: &mut Ui, t: &Tokens, right: f32, bar: Rect) -> f32 {
        let r = Rect::from_center_size(pos2(right - 14.0, bar.center().y), Vec2::splat(26.0));
        let resp = ui.interact(r, ui.scope_id().with("account"), Sense::hover());
        widgets::name_button(&resp, false, "Account");
        ui.painter().circle(r.center(), 12.0, t.icon_fill_disabled, Stroke::new(1.0, t.input_border));
        icons::paint(ui.painter(), r.shrink(6.0), Icon::of(Base::Person), t, false);
        self.note("titlebar.account", r, false);
        resp.screen_tip(tip("Account", false));
        r.left() - 8.0
    }

    /// The drawing's name and the application's, and the search box after them, in the room between `from` and `to`. A box collapsed to a magnifier, or a window with
    /// no room for it, has the magnifier at the right end instead: search is never missing.
    fn name_and_search(&mut self, ui: &mut Ui, t: &Tokens, from: f32, to: f32, bar: Rect) {
        let title = self.window_title();
        let font = theme::font(size::BAR + 0.5);
        let want = text_width(ui, &title, &font);
        let room = (to - from).max(0.0);
        // The name keeps what it needs while the search box is given the rest, but never less than its minimum.
        let search_w = (room - want - 24.0).clamp(0.0, SEARCH_MAX);
        let compact = self.search_collapsed() || search_w < SEARCH_MIN;
        let end = if compact { to - MAGNIFIER - 4.0 } else { to };
        let name_w = if compact { want.min(end - from) } else { want.min(room - search_w - 24.0) }.max(0.0);
        let name_rect = Rect::from_min_size(pos2(from, bar.top()), vec2(name_w, bar.height()));
        let painter = ui.painter().with_clip_rect(name_rect);
        painter.text(pos2(name_rect.left(), bar.center().y), Align2::LEFT_CENTER, &title, font, t.top_bar_text);
        // A label for the accessibility tree and tests, over the same rectangle.
        let resp = ui.interact(name_rect, ui.scope_id().with("window_title"), Sense::hover());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &title));
        self.note("titlebar.name", name_rect, true);
        if compact {
            let magnifier = Rect::from_center_size(pos2(to - MAGNIFIER / 2.0, bar.center().y), Vec2::splat(MAGNIFIER));
            self.search_compact(true, magnifier);
            if self.search_expanded() {
                self.search_over_bar(ui, t, magnifier.right(), bar);
            } else {
                self.search_magnifier(ui, t, magnifier);
            }
        } else {
            let free = Rect::from_min_max(pos2(name_rect.right() + 24.0, bar.top()), pos2(to, bar.bottom()));
            let w = search_w.min(free.width());
            let r = Rect::from_center_size(pos2(free.center().x, bar.center().y), vec2(w, SEARCH_H));
            self.search_compact(false, r);
            self.search_box(ui, t, r);
        }
    }

    /// The whole box over the title bar, ending where its magnifier does: what a collapsed or narrow bar opens.
    fn search_over_bar(&mut self, ui: &mut Ui, t: &Tokens, right: f32, bar: Rect) {
        let width = SEARCH_MAX.min(bar.width() - 8.0).max(0.0);
        let left = (right - width).max(bar.left() + 4.0);
        let r = Rect::from_min_size(pos2(left, bar.center().y - SEARCH_H / 2.0), vec2(width, SEARCH_H));
        // What lies under the box (the name) is covered; the box is drawn after it, so it takes the pointer and the keyboard before it. It is no area of its own,
        // which would be a sizing pass in which a box cannot take the keyboard.
        ui.painter().rect_filled(r.expand(3.0), CornerRadius::ZERO, t.top_bar_fill);
        self.search_box(ui, t, r);
    }
}
