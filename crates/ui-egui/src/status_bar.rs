//! The status bar: the page number and count, the Snap mark, the language, the Zoom to Fit, Pan & Zoom Window, Switch Windows and Presentation Mode buttons,
//! a zoom-out button, the zoom slider, a zoom-in button and the zoom percentage.
//!
//! Width, Height and Angle of the one selected shape follow the page count, and show the size a handle's drag is making. The
//! macro recorder's button does nothing yet, so it is drawn quiet. The slider, the two zoom buttons and the fit button work (`view.zoom`, from 10% to 400% as
//! the reference application's do, and `view.fitPage`), and the percentage opens the Zoom dialog (`window.zoomDialog`: Office-like apps do, and no page says so for the
//! reference application).
//!
//! **The language is the one gives** ([`DiacraftApp::status_language`]): of the run at the caret while a shape's text is
//! edited, else of the first selected shape's first run, else of the drawing. A click on it does nothing: the Language dialog is not built.
//!
//! **The Snap mark is DiaCraft's own** (the reference application's status bar has none, the list): the magnet and "Snap on" or "Snap
//! off", read from the document's own Snap switch each frame, and a click is `snap.set` with the switch the other way, as the View tab's Snap box sends it.
//!
//! **A right click anywhere on the bar opens Customize Status Bar** (`status_menu.rs`), whose items show and hide the bar's parts: each part
//! below is drawn only while its item is ticked. The Snap mark, the findings mark and the notice are DiaCraft's own and in no item, so they are always drawn.

use std::sync::Arc;

use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{Align2, Color32, CornerRadius, FontId, Frame, Galley, Margin, Rect, Sense, Stroke, Ui, pos2, vec2};
use serde_json::json;

use diacraft_engine::doc::lang;
use diacraft_engine::formatting::text_settings;

use crate::app::DiacraftApp;
use crate::canvas::view;
use crate::findings::{self, Finding};
use crate::help::ScreenTips as _;
use crate::icons::{self, Base, Icon};
use crate::panes::Pane;
use crate::theme::{self, Tokens, size};
use crate::widgets::{self, paint_button_bg, text_width, tip};

/// The status bar's row height.
pub const ROW_H: f32 = 26.0;

/// The tip of the language: a click does nothing until the Language dialog is built.
const LANGUAGE_TIP: &str = "The language of the text. The Language dialog comes later";

/// What the language was read for: the drawing's generation and revision, and the page, shape and character it is of, or `None` for the drawing's own.
pub(crate) type LanguageKey = (u64, u64, Option<(u32, u32, Option<usize>)>);

const SLIDER_W: f32 = 120.0;

/// The words at the end of the notice after an update that a click opens (`help/update.rs`).
const UPDATE_LINK: &str = "What's new";

/// The status bar's width, in points, from which it shows the view buttons, and from which it shows the slider.
const WIDE_BAR: f32 = 760.0;
const MEDIUM_BAR: f32 = 540.0;
const BUTTON: f32 = 22.0;

/// `text` on one line cut to `room` points: whole when it fits, else its start and an ellipsis, laid out once (egui keeps the layout of a text it has seen).
pub(crate) fn elided(ui: &Ui, text: &str, font: &FontId, colour: Color32, room: f32) -> Arc<Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), font.clone(), colour);
    job.wrap = TextWrapping::truncate_at_width(room.max(1.0));
    ui.fonts_mut(|f| f.layout_job(job))
}

/// As [`elided`], with the end of `text` that is `link` underlined as a link is.
fn elided_link(ui: &Ui, text: &str, link: &str, font: &FontId, colour: Color32, room: f32) -> Arc<Galley> {
    let Some(before) = text.strip_suffix(link) else { return elided(ui, text, font, colour, room) };
    let mut job = LayoutJob::default();
    job.append(before, 0.0, TextFormat::simple(font.clone(), colour));
    job.append(link, 0.0, TextFormat { underline: Stroke::new(1.0, colour), ..TextFormat::simple(font.clone(), colour) });
    job.wrap = TextWrapping::truncate_at_width(room.max(1.0));
    job.break_on_newline = false;
    ui.fonts_mut(|f| f.layout_job(job))
}

impl DiacraftApp {
    pub(crate) fn status_bar(&mut self, ui: &mut Ui, t: Tokens) {
        let frame = Frame::new().fill(t.status_bar_fill).inner_margin(Margin::symmetric(8, 2));
        self.refresh_status_language();
        let panel = egui::Panel::bottom("status_bar").show_separator_line(false).frame(frame).show(ui, |ui| {
            self.run_probe(crate::Stage::Panel("status_bar"));
            let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
            let right_start = self.status_right(ui, &t, bar);
            self.status_left(ui, &t, bar, right_start);
        });
        let rect = panel.response.rect;
        ui.painter().hline(rect.x_range(), rect.top(), Stroke::new(1.0, t.separator));
        self.status_menu(ui, &t, rect);
    }

    /// The page number and count, a notice if there is one, and the language: in the room left of `limit`.
    fn status_left(&mut self, ui: &mut Ui, t: &Tokens, bar: Rect, limit: f32) {
        let font = theme::font(size::BAR);
        let area = Rect::from_min_max(bar.min, pos2(limit - 8.0, bar.max.y));
        let painter = ui.painter().with_clip_rect(area);
        let mut x = bar.left() + 2.0;
        let shown = self.status_bar_prefs();
        if shown.page_number
            && let Some((n, of)) = self.page_position()
        {
            let text = format!("Page {n} of {of}");
            let w = text_width(ui, &text, &font);
            painter.text(pos2(x, bar.center().y), Align2::LEFT_CENTER, &text, font.clone(), t.status_bar_text);
            let resp = ui.interact(Rect::from_min_size(pos2(x, bar.top()), vec2(w, bar.height())), ui.scope_id().with("page_count"), Sense::hover());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &text));
            self.note("status.page", resp.rect, true);
            x += w + 18.0;
        }
        x = self.snap_mark(ui, t, x, bar, area.right());
        x = self.findings_mark(ui, t, x, bar, area.right());
        // Width, Height and Angle, or a 1-D shape's Length and Angle: each an item of the menu, and the fields of the ones that are ticked.
        if let Some(text) = self.selection_summary().and_then(|s| shown.size_fields(&s)) {
            let w = text_width(ui, &text, &font);
            if x + w + 8.0 < area.right() {
                painter.text(pos2(x, bar.center().y), Align2::LEFT_CENTER, &text, font.clone(), t.status_bar_text);
                let r = Rect::from_min_size(pos2(x, bar.top()), vec2(w, bar.height()));
                let resp = ui.interact(r, ui.scope_id().with("selection_size"), Sense::hover());
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &text));
                self.note("status.selection", r, true);
                x += w + 18.0;
            }
        }
        if let Some(notice) = self.notice().map(str::to_owned) {
            // A notice too long for the room ends in an ellipsis, its whole words are in a tooltip, in the accessible label and in `ui.inspect`: it was cut at the
            // room's edge, in the middle of a letter, and nothing said that more had been said.
            let update = self.is_update_notice(&notice);
            let galley = if update {
                elided_link(ui, &notice, UPDATE_LINK, &font, t.notice_text, area.right() - x)
            } else {
                elided(ui, &notice, &font, t.notice_text, area.right() - x)
            };
            painter.galley(pos2(x, bar.center().y - galley.size().y * 0.5), Arc::clone(&galley), t.notice_text);
            let r = Rect::from_min_size(pos2(x, bar.top()), vec2(galley.size().x, bar.height()));
            // The words that say a browser could not be started are pressed to copy the address, by a person only: a program puts nothing on the person's clipboard.
            let address = self.address_to_copy(&notice).map(str::to_owned);
            let sense = if address.is_some() || update { Sense::click() } else { Sense::hover() };
            let mut resp = ui.interact(r, ui.scope_id().with("notice"), sense);
            let role = if update { egui::Role::Link } else { egui::Role::Label };
            resp.widget_info(|| egui::WidgetInfo::labeled(role, true, &notice));
            self.note("status.notice", r, true);
            if galley.elided {
                resp = resp.screen_tip(&notice);
            }
            if update {
                // It opens a topic of the program's own, in the program: a program's click does what a person's does.
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                    && let Err(e) = self.execute("window.help", &json!({"topic": "whats-new"}))
                {
                    self.set_notice(&e.to_string());
                }
            } else if let Some(address) = address
                && resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                && !self.automated()
            {
                ui.ctx().copy_text(address);
                self.set_notice("The address was copied.");
            }
            // Its time runs from here, and it then gives the language its room back (`notice.rs`).
            self.notice_shown();
        } else {
            // The language and the macro recorder's mark, each while its item is ticked, and both or neither where the room is short.
            let language = if shown.language { self.status_language() } else { None };
            let w = language.as_deref().map_or(0.0, |name| text_width(ui, name, &font));
            let language_w = if language.is_some() { w + 12.0 } else { 0.0 };
            let macro_w = if shown.macro_recording { BUTTON } else { 0.0 };
            if (language.is_some() || shown.macro_recording) && x + language_w + macro_w < area.right() {
                if let Some(name) = &language {
                    painter.text(pos2(x, bar.center().y), Align2::LEFT_CENTER, name, font.clone(), t.status_bar_text);
                    let r = Rect::from_min_size(pos2(x, bar.top()), vec2(w, bar.height()));
                    let resp = ui.interact(r, ui.scope_id().with("language"), Sense::hover());
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, name));
                    self.note("status.language", r, true);
                    resp.screen_tip(LANGUAGE_TIP);
                    x += language_w;
                }
                if shown.macro_recording {
                    let r = Rect::from_center_size(pos2(x + BUTTON / 2.0, bar.center().y), vec2(BUTTON, BUTTON));
                    self.quiet_button(ui, t, r, Icon::of(Base::Play), "Macro Recording", "status.macro");
                }
            }
        }
    }

    /// The Snap mark: a magnet with "Snap on" or "Snap off" (struck through when off), pressed while the document's Snap switch is on; a click turns the switch the
    /// other way (`snap.set`, no undo step). It is as wide for either word, so that the parts after it do not move as it is pressed. Nothing is drawn with no
    /// document, or where the room left of `limit` is too small for it. → the room used, as an x past the mark.
    fn snap_mark(&mut self, ui: &mut Ui, t: &Tokens, x: f32, bar: Rect, limit: f32) -> f32 {
        let Some(on) = self.snap_settings_now().map(|s| s.snap) else { return x };
        let enabled = self.command_enabled("snap.set").is_ok();
        let font = theme::font(size::BAR);
        let words = if on { "Snap on" } else { "Snap off" };
        let text_w = text_width(ui, "Snap on", &font).max(text_width(ui, "Snap off", &font));
        let r = Rect::from_min_size(pos2(x, bar.top() + 2.0), vec2(6.0 + 14.0 + 4.0 + text_w + 6.0, bar.height() - 4.0));
        if r.right() > limit {
            return x;
        }
        let resp = ui.interact(r, ui.scope_id().with("snap_mark"), if enabled { Sense::click() } else { Sense::hover() });
        widgets::name_toggle(&resp, enabled, on, words);
        paint_button_bg(ui, r, &resp, enabled, on, t, 4);
        let icon = Rect::from_center_size(pos2(r.left() + 6.0 + 7.0, r.center().y), vec2(14.0, 14.0));
        icons::paint(ui.painter(), icon, Icon::of(Base::Magnet), t, enabled);
        if !on {
            // Struck through, so that "off" does not rest on a colour alone.
            ui.painter().line_segment([icon.left_bottom() + vec2(1.0, -1.0), icon.right_top() + vec2(-1.0, 1.0)], Stroke::new(1.4, t.text_dim));
        }
        let ink = if !enabled {
            t.text_disabled
        } else if on {
            t.status_bar_text
        } else {
            t.text_dim
        };
        ui.painter().text(pos2(r.left() + 6.0 + 14.0 + 4.0, r.center().y), Align2::LEFT_CENTER, words, font, ink);
        self.note("status.snap", r, enabled);
        let tooltip = if on { "Snap is on: shapes snap to what Snap & Glue names. Click to turn it off" } else { "Snap is off. Click to turn it on" };
        if resp.screen_tip(tooltip).clicked()
            && enabled
            && let Some(params) = self.snap_box_toggle(r#"{"snap":true}"#)
            && let Err(e) = self.execute("snap.set", &params)
        {
            self.set_notice(&e.to_string());
        }
        r.right() + 10.0
    }

    /// The small mark that says some of the drawing is not shown as the file has it, and the list it opens: what the renderer left out
    /// or drew approximately on this page, and what the reader of the file said. Nothing is drawn when there is nothing to say.
    /// → the room used, as an x past the mark.
    fn findings_mark(&mut self, ui: &mut Ui, t: &Tokens, x: f32, bar: Rect, limit: f32) -> f32 {
        let lines = self.findings();
        if lines.is_empty() {
            return x;
        }
        let font = theme::font(size::BAR);
        let count = lines.len().to_string();
        let w = text_width(ui, &count, &font);
        let r = Rect::from_min_size(pos2(x, bar.top() + 2.0), vec2(22.0 + w + 8.0, bar.height() - 4.0));
        if r.right() > limit {
            return x;
        }
        let label = format!("{} {} about how the drawing is shown", lines.len(), if lines.len() == 1 { "note" } else { "notes" });
        let resp = ui.interact(r, ui.scope_id().with("findings"), Sense::click());
        widgets::name_button(&resp, true, &label);
        paint_button_bg(ui, r, &resp, true, false, t, 4);
        let c = pos2(r.left() + 11.0, r.center().y);
        let ink = Stroke::new(1.3, t.text_dim);
        ui.painter().circle_stroke(c, 6.5, ink);
        ui.painter().line_segment([c + vec2(0.0, -3.0), c + vec2(0.0, 0.8)], ink);
        ui.painter().circle_filled(c + vec2(0.0, 3.2), 0.9, t.text_dim);
        ui.painter().text(pos2(r.left() + 22.0, r.center().y), Align2::LEFT_CENTER, &count, font, t.text_dim);
        self.note("status.findings", r, true);
        let resp = resp.screen_tip(label);
        egui::Popup::menu(&resp).align(egui::RectAlign::TOP_START).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            ui.set_min_width(300.0);
            ui.set_max_width(460.0);
            egui::Frame::new().inner_margin(egui::Margin::symmetric(8, 6)).show(ui, |ui| {
                egui::ScrollArea::vertical().max_height(320.0).auto_shrink([true, true]).show(ui, |ui| {
                    let mut group = None;
                    for line in &lines {
                        if group != Some(line.group) {
                            group = Some(line.group);
                            ui.add_space(2.0);
                            ui.label(egui::RichText::new(line.group.heading()).strong().color(t.text));
                        }
                        let shown = ui.label(egui::RichText::new(format!("\u{2022} {}", line.text)).color(t.text_dim));
                        if let Some(detail) = &line.detail {
                            shown.screen_tip(detail);
                        }
                    }
                });
            });
        });
        r.right() + 10.0
    }

    /// The lines behind the status bar's mark for the page on view.
    pub(crate) fn findings(&self) -> Vec<Finding> {
        let from_page = self.ui.page.map(|p| findings::from_render(self.ui.pictures.skipped(p))).unwrap_or_default();
        let mut lines = from_page;
        lines.extend(self.opening.reading.iter().cloned());
        lines
    }

    /// The list for `ui.inspect`: how many lines, and their words.
    pub(crate) fn findings_summary(&self) -> serde_json::Value {
        let lines = self.findings();
        json!({ "count": lines.len(), "lines": lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>() })
    }

    /// A button that does nothing yet.
    fn quiet_button(&mut self, ui: &mut Ui, t: &Tokens, r: Rect, icon: Icon, label: &str, name: &str) {
        let resp = ui.interact(r, ui.scope_id().with(name), Sense::hover());
        widgets::name_button(&resp, false, label);
        icons::paint(ui.painter(), r.shrink(4.0), icon, t, false);
        self.note(name, r, false);
        resp.screen_tip(tip(label, false));
    }

    /// The right end: the percentage, the slider with its buttons, Presentation Mode, Switch Windows, Pan & Zoom and then Zoom to Fit. → the left edge of it all.
    fn status_right(&mut self, ui: &mut Ui, t: &Tokens, bar: Rect) -> f32 {
        // A narrow bar gives up the view buttons, then the slider and its buttons, before it gives up room for the page count.
        let (buttons, slider) = (bar.width() >= WIDE_BAR, bar.width() >= MEDIUM_BAR);
        let shown = self.status_bar_prefs();
        let font = theme::font(size::BAR);
        let percent = format!("{:.0}%", self.zoom() * 100.0);
        let pct_w = text_width(ui, "400%", &font).max(text_width(ui, &percent, &font));
        let mut right = bar.right() - 2.0;
        // The percentage.
        if shown.zoom {
            right = self.zoom_percent(ui, t, bar, right, (&percent, pct_w));
        }
        // The slider between its minus and plus buttons: the menu's Zoom Slider.
        if slider && shown.zoom_slider {
            let plus = Rect::from_center_size(pos2(right - BUTTON / 2.0, bar.center().y), vec2(BUTTON, BUTTON));
            self.zoom_button(ui, t, plus, true);
            right = plus.left() - 2.0;
            let slider = Rect::from_min_size(pos2(right - SLIDER_W, bar.top()), vec2(SLIDER_W, bar.height()));
            self.zoom_slider(ui, t, slider);
            right = slider.left() - 2.0;
            let minus = Rect::from_center_size(pos2(right - BUTTON / 2.0, bar.center().y), vec2(BUTTON, BUTTON));
            self.zoom_button(ui, t, minus, false);
            right = minus.left() - 10.0;
        }
        // The view buttons, right to left: Presentation Mode (the menu's View Shortcuts, `window.presentation`), then Switch Windows, then
        // Pan & Zoom Window, each while its item is ticked.
        if buttons {
            let square = |right: f32| Rect::from_center_size(pos2(right - BUTTON / 2.0, bar.center().y), vec2(BUTTON, BUTTON));
            if shown.view_shortcuts {
                let present = square(right);
                self.status_command_button(ui, t, present, Icon::of(Base::Play), ("Presentation Mode", "window.presentation", "status.presentation"));
                right = present.left() - 1.0;
            }
            if shown.switch_windows {
                let switch = square(right);
                self.switch_windows_button(ui, t, switch);
                right = switch.left() - 1.0;
            }
            if shown.pan_zoom_window {
                let pan = square(right);
                self.pan_zoom_button(ui, t, pan);
                right = pan.left() - 1.0;
            }
        }
        // Zoom to Fit, first of the right group and left of the rest; the bar never gives it up.
        if shown.zoom_to_fit {
            let fit = Rect::from_center_size(pos2(right - BUTTON / 2.0, bar.center().y), vec2(BUTTON, BUTTON));
            self.status_command_button(ui, t, fit, Icon::of(Base::Fit), ("Zoom to Fit", "view.fitPage", "status.fit"));
            right = fit.left() - 1.0;
        }
        right - 6.0
    }

    /// The Switch Windows button and the menu it opens above it (the menu of View, Window, Switch Windows): the open
    /// drawing windows, the active one marked. DiaCraft has one, so the menu holds that one, and choosing it does nothing more. Quiet with no drawing open.
    fn switch_windows_button(&mut self, ui: &mut Ui, t: &Tokens, r: Rect) {
        const LABEL: &str = "Switch Windows";
        let enabled = self.session().document().is_some();
        let resp = ui.interact(r, ui.scope_id().with("switch_windows"), if enabled { Sense::click() } else { Sense::hover() });
        widgets::name_button(&resp, enabled, LABEL);
        paint_button_bg(ui, r, &resp, enabled, false, t, 4);
        icons::paint(ui.painter(), r.shrink(4.0), Icon::of(Base::Window), t, enabled);
        self.note("status.switch_windows", r, enabled);
        let resp = resp.screen_tip(tip(LABEL, enabled));
        if enabled {
            let name = self.display_name();
            egui::Popup::menu(&resp).align(egui::RectAlign::TOP_END).show(|ui| self.switch_windows_row(ui, t, &name));
        }
    }

    /// The Pan & Zoom Window button: pressed while the pane is open, and a click turns the pane (`window.pane`).
    fn pan_zoom_button(&mut self, ui: &mut Ui, t: &Tokens, r: Rect) {
        const LABEL: &str = "Pan & Zoom Window";
        let enabled = self.command_enabled("window.pane").is_ok();
        let open = self.ui.panes.is_open(Pane::PanZoom);
        let resp = ui.interact(r, ui.scope_id().with("pan_zoom"), if enabled { Sense::click() } else { Sense::hover() });
        widgets::name_toggle(&resp, enabled, open, LABEL);
        paint_button_bg(ui, r, &resp, enabled, open, t, 4);
        icons::paint(ui.painter(), r.shrink(4.0), Icon::of(Base::Magnifier), t, enabled);
        self.note("status.pan_zoom", r, enabled);
        if resp.screen_tip(tip(LABEL, enabled)).clicked()
            && enabled
            && let Err(e) = self.execute("window.pane", &json!({"pane": "pan_zoom"}))
        {
            self.set_notice(&e.to_string());
        }
    }

    /// The zoom percentage, a button that opens the Zoom dialog, ending at `right`: `text` is the percentage and `w` its room. → the x left of it.
    fn zoom_percent(&mut self, ui: &mut Ui, t: &Tokens, bar: Rect, right: f32, (text, w): (&str, f32)) -> f32 {
        let pct = Rect::from_min_size(pos2(right - w, bar.top()), vec2(w, bar.height()));
        let zoom_enabled = self.command_enabled("window.zoomDialog").is_ok();
        let resp = ui.interact(pct, ui.scope_id().with("zoom_percent"), if zoom_enabled { Sense::click() } else { Sense::hover() });
        paint_button_bg(ui, pct.expand2(vec2(2.0, -2.0)), &resp, zoom_enabled, false, t, 4);
        ui.painter().text(pct.right_center(), Align2::RIGHT_CENTER, text, theme::font(size::BAR), t.status_bar_text);
        widgets::name_button(&resp, zoom_enabled, text);
        self.note("status.zoom_percent", pct, zoom_enabled);
        if resp.screen_tip(tip("Zoom", zoom_enabled)).clicked()
            && zoom_enabled
            && let Err(e) = self.execute("window.zoomDialog", &json!({}))
        {
            self.set_notice(&e.to_string());
        }
        pct.left() - 6.0
    }

    fn status_command_button(&mut self, ui: &mut Ui, t: &Tokens, r: Rect, icon: Icon, what: (&str, &str, &str)) {
        let (label, command, name) = what;
        let enabled = self.command_enabled(command).is_ok();
        let resp = ui.interact(r, ui.scope_id().with(name), if enabled { Sense::click() } else { Sense::hover() });
        widgets::name_button(&resp, enabled, label);
        paint_button_bg(ui, r, &resp, enabled, false, t, 4);
        icons::paint(ui.painter(), r.shrink(4.0), icon, t, enabled);
        self.note(name, r, enabled);
        if resp.screen_tip(tip(label, enabled)).clicked()
            && let Err(e) = self.execute(command, &json!({}))
        {
            self.set_notice(&e.to_string());
        }
    }

    /// The zoom slider's plus (`up`) and minus buttons: each runs `view.zoom` to the next zoom of the sequences the reference application was seen to step
    /// through, from 10% to 400% (`view::button_step`; the rule between those sequences is DiaCraft's provisional one), about the
    /// middle of the drawing area. They are not the zoom keys, which step to presets over the whole range (`view.zoomIn`, `view.zoomOut`).
    fn zoom_button(&mut self, ui: &mut Ui, t: &Tokens, r: Rect, up: bool) {
        let (label, icon, name) = if up { ("Zoom In", Base::Plus, "status.zoom_in") } else { ("Zoom Out", Base::Minus, "status.zoom_out") };
        let enabled = self.command_enabled("view.zoom").is_ok();
        let resp = ui.interact(r, ui.scope_id().with(name), if enabled { Sense::click() } else { Sense::hover() });
        widgets::name_button(&resp, enabled, label);
        paint_button_bg(ui, r, &resp, enabled, false, t, 4);
        icons::paint(ui.painter(), r.shrink(4.0), Icon::of(icon), t, enabled);
        self.note(name, r, enabled);
        if resp.screen_tip(tip(label, enabled)).clicked() {
            let target = view::button_step(self.zoom(), up, ui.ctx().pixels_per_point()) * 100.0;
            if let Err(e) = self.execute("view.zoom", &json!({ "percent": target })) {
                self.set_notice(&e.to_string());
            }
        }
    }

    /// The zoom slider: a track from 10% to 400% and a thumb; a press or a drag on it sets the zoom, about the middle of the drawing area. Its two halves meet at
    /// 100% in the middle, and each place gives a whole percentage (observed; `view::slider_zoom`).
    fn zoom_slider(&mut self, ui: &mut Ui, t: &Tokens, r: Rect) {
        let enabled = self.command_enabled("view.zoom").is_ok();
        let resp = ui.interact(r, ui.scope_id().with("zoom_slider"), if enabled { Sense::click_and_drag() } else { Sense::hover() });
        let percent = self.zoom() * 100.0;
        resp.widget_info(|| egui::WidgetInfo::drag_value(enabled, percent));
        let track = Rect::from_min_max(pos2(r.left() + 7.0, r.center().y - 1.5), pos2(r.right() - 7.0, r.center().y + 1.5));
        if enabled
            && (resp.dragged() || resp.clicked())
            && let Some(p) = resp.interact_pointer_pos()
        {
            let f = f64::from(((p.x - track.left()) / track.width()).clamp(0.0, 1.0));
            let target = view::slider_zoom(f) * 100.0;
            let _ = self.execute("view.zoom", &json!({ "percent": target }));
        }
        let painter = ui.painter();
        painter.rect_filled(track, CornerRadius::same(2), t.input_border);
        let f = view::slider_place(self.zoom()) as f32;
        let x = track.left() + f * track.width();
        painter.rect_filled(
            Rect::from_min_max(track.min, pos2(x, track.max.y)),
            CornerRadius::same(2),
            if enabled { t.accent } else { t.text_disabled },
        );
        painter.circle(
            pos2(x, r.center().y),
            6.0,
            if enabled { t.page_fill } else { t.icon_fill_disabled },
            Stroke::new(1.5, if enabled { t.accent } else { t.text_disabled }),
        );
        self.note("status.zoom_slider", r, enabled);
        resp.screen_tip(tip("Zoom", enabled));
    }

    /// What the bar's language is read for now: the run at the caret while a shape's text is edited, else the first selected shape's first run,
    /// else the drawing's language. `None` with no drawing open.
    fn language_key(&self) -> Option<LanguageKey> {
        let doc = self.session().document()?;
        let of = match self.open_text_selection() {
            // A caret is in the run before it, the one that what is typed joins, as the Font box shows it.
            Some(open) => {
                let at = open.range.map(|(from, to)| if from == to { from.saturating_sub(1) } else { from });
                Some((open.page, open.id, at))
            }
            None => {
                let shown = self.ui.page.filter(|p| doc.page(*p).is_some()).or_else(|| crate::page_tabs::tab_order(doc).first().map(|(id, _)| *id));
                let page = self.ui.edit.selection_page().filter(|page| Some(*page) == shown);
                page.zip(self.ui.edit.selection().first().copied()).map(|(page, id)| (page, id, None))
            }
        };
        Some((self.ui.generation, self.session().revision(), of))
    }

    /// The language the key names, in the words gives it (the English name of the tag). A run in no language (`x-none` and the
    /// like, which the engine gives as an empty tag) reads the drawing's, as the reference application does.
    fn read_language(&self, of: Option<(u32, u32, Option<usize>)>) -> Option<String> {
        let doc = self.session().document()?;
        // A shape that is not there any more (the selection is pruned a frame later) reads the drawing's language too.
        let of_run = of.and_then(|(page, id, at)| text_settings(doc, page, &[id], at).ok()?.into_iter().next());
        let tag = of_run.and_then(|settings| lang::parse(&settings.language).ok()).unwrap_or_else(|| lang::document_language(doc, None));
        Some(lang::english_name(&tag))
    }

    /// The language the bar and the menu's Language item name, or `None` with no drawing open. While characters typed have not been sent, the
    /// drawing has not the characters the caret counts, so the name read last stays.
    pub(crate) fn status_language(&self) -> Option<String> {
        if self.has_unsent_text()
            && let Some((_, name)) = &self.ui.status_language
        {
            return Some(name.clone());
        }
        let key = self.language_key()?;
        match &self.ui.status_language {
            Some((held, name)) if *held == key => Some(name.clone()),
            _ => self.read_language(key.2),
        }
    }

    /// Reads the language again when the drawing, the selection or the caret has moved since it was read, so that the frames in between read nothing.
    fn refresh_status_language(&mut self) {
        if self.has_unsent_text() && self.ui.status_language.is_some() {
            return;
        }
        let Some(key) = self.language_key() else {
            self.ui.status_language = None;
            return;
        };
        if self.ui.status_language.as_ref().is_some_and(|(held, _)| *held == key) {
            return;
        }
        self.ui.status_language = self.read_language(key.2).map(|name| (key, name));
    }

    /// Which page of how many the drawing area shows → `(n, of)`, counting from 1.
    pub fn page_position(&mut self) -> Option<(usize, usize)> {
        let current = self.current_page()?;
        let doc = self.session().document()?;
        // Counted in the order of the tabs: foreground pages, then background pages.
        let order = crate::page_tabs::tab_order(doc);
        let n = order.iter().position(|(id, _)| *id == current).map_or(1, |i| i + 1);
        Some((n, order.len()))
    }
}
