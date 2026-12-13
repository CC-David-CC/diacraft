//! The External Data window below the drawing: across the drawing area's width, under its page tabs and a ShapeSheet docked below, over the status bar, with its
//! title running up its left edge and, at the top of that strip, its Close button (census) and its menu. The person drags its top edge to make it taller or shorter.

use egui::{Frame, Panel, Rect, Sense, Stroke, Ui, WidgetInfo, pos2, vec2};
use serde_json::json;

use super::{DataDock, HEADINGS_H, LINE_H, TITLE, tabs};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::theme::{self, Tokens, size};
use crate::widgets::{self, paint_button_bg};

/// The width of the strip that holds the title and the menu.
const STRIP_W: f32 = 24.0;
/// How many lines of the list the window shows when it opens, and the fewest it is dragged to.
const OPEN_LINES: f32 = 8.0;
const LEAST_LINES: f32 = 3.0;

/// What the menu button is called.
const MENU_WORDS: &str = "External Data options";
/// What the Close button is called, and says in its ScreenTip: the words a right-hand pane's close button has.
const CLOSE_WORDS: &str = "Close External Data";
/// The size of the two buttons of the strip and the step from one to the next, in points.
const BUTTON: f32 = 20.0;
const BUTTON_STEP: f32 = 22.0;

/// The heights the window has below the drawing in a middle band `band` points tall: the one it opens at (eight lines), the least (three lines) and the most (half the
/// band, and never less than the least). The headings are over the lines and the tabs under them.
fn below_sizes(band: f32) -> (f32, f32, f32) {
    let band = if band.is_finite() { band.max(0.0) } else { 0.0 };
    let around = HEADINGS_H + tabs::TABS_H;
    let least = around + LEAST_LINES * LINE_H;
    let most = (band * 0.5).max(least);
    ((around + OPEN_LINES * LINE_H).min(most), least, most)
}

impl DiacraftApp {
    /// The window below the drawing, when it is open and docks there. Drawn as a panel at the bottom of what is left of the window, so the order in which the window
    /// draws its panels says what is over it (`app.rs`).
    pub(crate) fn external_data_below(&mut self, ui: &mut Ui, t: Tokens) {
        if !(self.external_data_shown() && self.external_data_dock() == DataDock::Bottom) {
            return;
        }
        let (first, least, most) = below_sizes(ui.available_height());
        let panel = Panel::bottom("external_data_below")
            .resizable(true)
            .default_size(first)
            .size_range(least..=most)
            .show_separator_line(false)
            .frame(Frame::new().fill(t.panel_fill))
            .show(ui, |ui| {
                let rect = ui.max_rect();
                ui.set_min_size(rect.size());
                let strip = Rect::from_min_size(rect.min, vec2(STRIP_W, rect.height()));
                self.external_data_content(ui, &t, Rect::from_min_max(pos2(strip.right(), rect.top()), rect.max));
                self.external_data_strip(ui, &t, strip);
            });
        let rect = panel.response.rect;
        ui.painter().hline(rect.x_range(), rect.top(), Stroke::new(1.0, t.separator));
        self.note("externaldata", rect, true);
    }

    /// The strip at the left: the Close button, the menu button, and the title running up under them (census).
    fn external_data_strip(&mut self, ui: &mut Ui, t: &Tokens, strip: Rect) {
        ui.painter().rect_filled(strip, 0.0, t.panel_header_fill);
        ui.painter().vline(strip.right() - 0.5, strip.y_range(), Stroke::new(1.0, t.separator));
        let close = Rect::from_center_size(pos2(strip.center().x, strip.top() + 13.0), vec2(BUTTON, BUTTON));
        let menu = close.translate(vec2(0.0, BUTTON_STEP));
        // Close: an X drawn in code, as the panes at the right draw theirs, and it does what the menu's Close does.
        let resp = ui.interact(close, ui.scope_id().with("external_data_close"), Sense::click());
        widgets::name_button(&resp, true, CLOSE_WORDS);
        paint_button_bg(ui, close, &resp, true, false, t, 3);
        let (c, r) = (close.center(), 4.5);
        let stroke = Stroke::new(1.3, t.text);
        ui.painter().line_segment([c + vec2(-r, -r), c + vec2(r, r)], stroke);
        ui.painter().line_segment([c + vec2(-r, r), c + vec2(r, -r)], stroke);
        self.note("externaldata.close", close, true);
        if resp.screen_tip(CLOSE_WORDS).clicked() {
            // The command takes `shown`, and a window that is open can be closed.
            let _ = self.execute("window.externalData", &json!({ "shown": false }));
        }
        let resp = ui.interact(menu, ui.scope_id().with("external_data_menu"), Sense::click());
        widgets::name_button(&resp, true, MENU_WORDS);
        paint_button_bg(ui, menu, &resp, true, false, t, 3);
        for dx in [-4.5, 0.0, 4.5] {
            ui.painter().circle_filled(menu.center() + vec2(dx, 0.0), 1.4, t.text_dim);
        }
        self.note("externaldata.menu", menu, true);
        self.external_data_header_menu(&resp.screen_tip(MENU_WORDS));
        // The title, turned a quarter to the left about the corner it starts at, so that it runs up the middle of what the buttons leave of the strip. A window too short for the whole
        // of it shows it cut short with an ellipsis.
        let room = Rect::from_min_max(pos2(strip.left(), menu.bottom() + 2.0), strip.max);
        let galley = title_fitting(ui, t, room.height() - 4.0);
        let text = galley.size();
        let start = pos2(room.center().x - text.y / 2.0, (room.center().y + text.x / 2.0).min(room.bottom()));
        let turned = egui::epaint::TextShape::new(start, galley, t.text).with_angle(-std::f32::consts::FRAC_PI_2);
        ui.painter().with_clip_rect(room).add(egui::Shape::Text(turned));
        let resp = ui.interact(room, ui.scope_id().with("external_data_title"), Sense::hover());
        resp.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, TITLE));
        self.note("externaldata.title", room, true);
    }
}

/// The window's title laid out in one line no longer than `room` points: whole when it fits, else the most of its first letters that do with an ellipsis after them, and nothing
/// when not even one does.
fn title_fitting(ui: &Ui, t: &Tokens, room: f32) -> std::sync::Arc<egui::Galley> {
    let laid = |text: String| ui.painter().layout_no_wrap(text, theme::font(size::LABEL), t.text);
    let whole = laid(TITLE.to_owned());
    if whole.size().x <= room {
        return whole;
    }
    let letters: Vec<char> = TITLE.chars().collect();
    for take in (1..letters.len()).rev() {
        let shortened: String = letters[..take].iter().collect::<String>().trim_end().to_owned() + "\u{2026}";
        let galley = laid(shortened);
        if galley.size().x <= room {
            return galley;
        }
    }
    laid(String::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_opens_eight_lines_high_and_is_between_three_lines_and_half_the_band() {
        assert_eq!(below_sizes(800.0), (224.0, 114.0, 400.0));
        // A short band: what it opens at is held to half of it, and never under three lines.
        assert_eq!(below_sizes(300.0), (150.0, 114.0, 150.0));
        assert_eq!(below_sizes(100.0), (114.0, 114.0, 114.0));
        for odd in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -4.0, 0.0] {
            let (first, least, most) = below_sizes(odd);
            assert!(first.is_finite() && least <= first && first <= most, "{odd}: {first} {least} {most}");
        }
    }
}

#[cfg(kani)]
mod kani_proofs {
    //! The heights of the External Data window below the drawing (`below_sizes`). Harness:
    //! `the_window_below_is_three_to_eight_lines_and_at_most_half_its_band`.
    use super::*;

    /// `below_sizes` for a band of **any** height an `f32` holds, NaN and both infinities included: three finite heights; the least is three lines with the headings and the tabs
    /// (114 points); the window opens at eight lines (224) or at the most, if that is less; the most is half the band, never under the least. A band that is negative or no
    /// finite number counts as none: every height is then the least.
    #[kani::proof]
    fn the_window_below_is_three_to_eight_lines_and_at_most_half_its_band() {
        let band: f32 = kani::any();
        let (first, least, most) = below_sizes(band);
        assert!(first.is_finite() & least.is_finite() & most.is_finite());
        assert!(least == 114.0);
        assert!((least <= first) & (first <= most));
        assert!(first == most.min(224.0));
        if band.is_finite() & (band >= 0.0) {
            assert!(most == (band * 0.5).max(least));
            assert!((most == least) | (most == band * 0.5));
        } else {
            assert!((first == least) & (most == least));
        }
        kani::cover!(band.is_nan(), "a band of no number");
        kani::cover!(band == f32::INFINITY, "a band of infinite height");
        kani::cover!(first == 224.0, "room for eight lines");
        kani::cover!((least < first) & (first < 224.0), "a band that holds fewer than eight lines");
        kani::cover!(most == f32::MAX * 0.5, "the tallest band");
    }
}
