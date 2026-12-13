//! The **Customize Status Bar** menu: a right click anywhere on the status bar opens it,
//! and it lists fifteen items in the census's order, each ticked or clear, with a value at the right of Page Number, Language,
//! Permissions, Macro Recording and Zoom, and of Length while a 1-D shape is selected. A click on an item turns it (`window.statusBar`) and the menu
//! stays open; Escape or a click outside it closes it.
//!
//! **Length** is the field a 1-D shape selected shows in place of Width and Height. **Permissions** and **Upload Status** are ticked
//! and cleared as the others are and show nothing on the bar: DiaCraft restricts no drawing, so Permissions reads Off, and it uploads nothing
//! **View Shortcuts** is the Presentation Mode button alone, **Switch Windows** the button that opens the menu of
//! the open drawing windows (DiaCraft has one, marked), **Pan & Zoom Window** the button that opens and closes that pane, and **Zoom
//! Slider** the slider with its minus and plus buttons.
//!
//! **The choice is one of the person's settings** (`[interface.status_bar]` of `config.toml`, [`StatusBarPrefs`]), kept through the window's settings
//! store, and never the drawing's: no cell, no undo step and no unsaved mark. A window with no settings keeps it for as long as it runs. A first run
//! ticks every item but Pan & Zoom Window.

use egui::{Align2, Rect, Response, Sense, Stroke, Ui, WidgetInfo, pos2, vec2};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::theme::{self, Tokens, size};
use crate::widgets::{self, label_colour, paint_button_bg};

/// The title of the menu.
pub const TITLE: &str = "Customize Status Bar";

/// What the Macro Recording item says: DiaCraft records no macros (the owner's ruling).
const NOT_RECORDING: &str = "Not Recording";

/// What the Permissions item says: DiaCraft restricts no drawing.
const PERMISSIONS_OFF: &str = "Off";

/// The height of a row of the menu, and its width.
const ROW: f32 = 24.0;
const MENU_W: f32 = 290.0;

/// The room at a row's left for its check mark.
const MARK: f32 = 28.0;

/// The least and most the Switch Windows menu is wide: a long file name ends in an ellipsis.
const SWITCH_MIN_W: f32 = 180.0;
const SWITCH_MAX_W: f32 = 320.0;

/// An item of the menu, in the menu's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatusItem {
    PageNumber,
    Width,
    Height,
    Length,
    Angle,
    Language,
    Permissions,
    MacroRecording,
    UploadStatus,
    ZoomToFit,
    PanZoomWindow,
    SwitchWindows,
    ViewShortcuts,
    ZoomSlider,
    Zoom,
}

impl StatusItem {
    /// Every item, in the menu's order. The bar's own order from left to right is another one.
    pub const ALL: [StatusItem; 15] = [
        StatusItem::PageNumber,
        StatusItem::Width,
        StatusItem::Height,
        StatusItem::Length,
        StatusItem::Angle,
        StatusItem::Language,
        StatusItem::Permissions,
        StatusItem::MacroRecording,
        StatusItem::UploadStatus,
        StatusItem::ZoomToFit,
        StatusItem::PanZoomWindow,
        StatusItem::SwitchWindows,
        StatusItem::ViewShortcuts,
        StatusItem::ZoomSlider,
        StatusItem::Zoom,
    ];

    /// The item's key: its name in the settings, in `window.statusBar` and in the window's state.
    pub const fn key(self) -> &'static str {
        match self {
            StatusItem::PageNumber => "page_number",
            StatusItem::Width => "width",
            StatusItem::Height => "height",
            StatusItem::Length => "length",
            StatusItem::Angle => "angle",
            StatusItem::Language => "language",
            StatusItem::MacroRecording => "macro_recording",
            StatusItem::Permissions => "permissions",
            StatusItem::UploadStatus => "upload_status",
            StatusItem::ViewShortcuts => "view_shortcuts",
            StatusItem::Zoom => "zoom",
            StatusItem::ZoomSlider => "zoom_slider",
            StatusItem::ZoomToFit => "zoom_to_fit",
            StatusItem::PanZoomWindow => "pan_zoom_window",
            StatusItem::SwitchWindows => "switch_windows",
        }
    }

    /// The item's name, as the menu shows it.
    pub const fn label(self) -> &'static str {
        match self {
            StatusItem::PageNumber => "Page Number",
            StatusItem::Width => "Width",
            StatusItem::Height => "Height",
            StatusItem::Length => "Length",
            StatusItem::Angle => "Angle",
            StatusItem::Language => "Language",
            StatusItem::MacroRecording => "Macro Recording",
            StatusItem::Permissions => "Permissions",
            StatusItem::UploadStatus => "Upload Status",
            StatusItem::ViewShortcuts => "View Shortcuts",
            StatusItem::Zoom => "Zoom",
            StatusItem::ZoomSlider => "Zoom Slider",
            StatusItem::ZoomToFit => "Zoom to Fit",
            StatusItem::PanZoomWindow => "Pan & Zoom Window",
            StatusItem::SwitchWindows => "Switch Windows",
        }
    }

    /// The item `name` names, by its key or by its name as the menu shows it, in any case of letters.
    pub fn find(name: &str) -> Option<StatusItem> {
        StatusItem::ALL.into_iter().find(|item| item.key().eq_ignore_ascii_case(name) || item.label().eq_ignore_ascii_case(name))
    }
}

/// `[interface.status_bar]`: which items of the menu are ticked, one key for each. A key a file does not have reads its first-run state: ticked, but for
/// `pan_zoom_window`, which is clear. `permissions` and `upload_status` have no part on the bar to show.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StatusBarPrefs {
    pub page_number: bool,
    pub width: bool,
    pub height: bool,
    pub length: bool,
    pub angle: bool,
    pub language: bool,
    pub permissions: bool,
    pub macro_recording: bool,
    pub upload_status: bool,
    pub zoom_to_fit: bool,
    pub pan_zoom_window: bool,
    pub switch_windows: bool,
    pub view_shortcuts: bool,
    pub zoom_slider: bool,
    pub zoom: bool,
}

impl Default for StatusBarPrefs {
    fn default() -> StatusBarPrefs {
        StatusBarPrefs {
            page_number: true,
            width: true,
            height: true,
            length: true,
            angle: true,
            language: true,
            permissions: true,
            macro_recording: true,
            upload_status: true,
            zoom_to_fit: true,
            pan_zoom_window: false,
            switch_windows: true,
            view_shortcuts: true,
            zoom_slider: true,
            zoom: true,
        }
    }
}

impl StatusBarPrefs {
    /// The setting of `item`.
    fn slot(&mut self, item: StatusItem) -> &mut bool {
        match item {
            StatusItem::PageNumber => &mut self.page_number,
            StatusItem::Width => &mut self.width,
            StatusItem::Height => &mut self.height,
            StatusItem::Length => &mut self.length,
            StatusItem::Angle => &mut self.angle,
            StatusItem::Language => &mut self.language,
            StatusItem::Permissions => &mut self.permissions,
            StatusItem::MacroRecording => &mut self.macro_recording,
            StatusItem::UploadStatus => &mut self.upload_status,
            StatusItem::ZoomToFit => &mut self.zoom_to_fit,
            StatusItem::PanZoomWindow => &mut self.pan_zoom_window,
            StatusItem::SwitchWindows => &mut self.switch_windows,
            StatusItem::ViewShortcuts => &mut self.view_shortcuts,
            StatusItem::ZoomSlider => &mut self.zoom_slider,
            StatusItem::Zoom => &mut self.zoom,
        }
    }

    /// Whether `item` is ticked.
    pub fn shown(mut self, item: StatusItem) -> bool {
        *self.slot(item)
    }

    /// Ticks `item` or clears it.
    pub fn set(&mut self, item: StatusItem, on: bool) {
        *self.slot(item) = on;
    }

    /// The size the bar gives of the one selected shape, `summary` ("Width: …   Height: …   Angle: …", R4, or a 1-D shape's "Length: …   Angle: …"),
    /// with only the fields whose items are ticked, in their order; `None` when none is left. A field that is no item of the menu (the
    /// place of a guide selected) is always kept.
    pub fn size_fields(self, summary: &str) -> Option<String> {
        let kept: Vec<&str> = summary
            .split(SIZE_GAP)
            .filter(|field| {
                let field = field.trim_start();
                [("Width:", StatusItem::Width), ("Height:", StatusItem::Height), ("Length:", StatusItem::Length), ("Angle:", StatusItem::Angle)]
                    .into_iter()
                    .find(|(head, _)| field.starts_with(head))
                    .is_none_or(|(_, item)| self.shown(item))
            })
            .filter(|field| !field.trim().is_empty())
            .collect();
        (!kept.is_empty()).then(|| kept.join(SIZE_GAP))
    }
}

/// The room between the fields of a shape's size on the bar (`edit::selection_summary`).
const SIZE_GAP: &str = "   ";

impl DiacraftApp {
    /// Which items of the status bar's menu are ticked: the person's settings, or the window's own when it has none.
    pub(crate) fn status_bar_prefs(&self) -> StatusBarPrefs {
        self.prefs().map_or(self.ui.status_bar, |profile| profile.get().interface.status_bar)
    }

    /// Ticks `item`, or clears it, or with no `on` turns it: one of the person's settings, saved shortly after and when the window closes, and nothing of
    /// the drawing (`window.statusBar`).
    pub(crate) fn turn_status_item(&mut self, item: StatusItem, on: Option<bool>) {
        let on = on.unwrap_or(!self.status_bar_prefs().shown(item));
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.status_bar.set(item, on));
            }
            None => self.ui.status_bar.set(item, on),
        }
    }

    /// Which page of how many the drawing area shows, counting from 1 in the order of the tabs, without choosing the page as [`DiacraftApp::page_position`] does.
    fn page_of_pages(&self) -> Option<(usize, usize)> {
        let doc = self.session().document()?;
        let order = crate::page_tabs::tab_order(doc);
        let current = self.ui.page.filter(|p| doc.page(*p).is_some()).or_else(|| order.first().map(|(id, _)| *id))?;
        let n = order.iter().position(|(id, _)| *id == current).map_or(1, |i| i.saturating_add(1));
        Some((n, order.len()))
    }

    /// The value the menu shows at the right of `item`: the page number, a selected 1-D shape's length, the language, the permissions, the
    /// recorder and the zoom.
    pub(crate) fn status_value(&self, item: StatusItem) -> Option<String> {
        match item {
            StatusItem::PageNumber => self.page_of_pages().map(|(n, of)| format!("{n} of {of}")),
            StatusItem::Length => self.selected_length(),
            StatusItem::Language => self.status_language(),
            StatusItem::MacroRecording => Some(NOT_RECORDING.to_owned()),
            StatusItem::Permissions => Some(PERMISSIONS_OFF.to_owned()),
            StatusItem::Zoom => Some(format!("{:.0}%", self.zoom() * 100.0)),
            _ => None,
        }
    }

    /// What the window's state says of the bar (`statusBar`): the menu's items in order, each with its key, its name, whether it is ticked, and its value.
    pub(crate) fn status_bar_state(&self) -> Value {
        let prefs = self.status_bar_prefs();
        let items: Vec<Value> = StatusItem::ALL
            .into_iter()
            .map(|item| {
                json!({
                    "item": item.key(),
                    "label": item.label(),
                    "shown": prefs.shown(item),
                    "value": self.status_value(item),
                })
            })
            .collect();
        Value::Array(items)
    }

    /// The Customize Status Bar menu: opened by a right click anywhere on `bar` (the status bar's place, under no other layer), and drawn at the pointer,
    /// upward where it fits. An item chosen runs `window.statusBar`, and the menu stays open until Escape or a click outside it.
    pub(crate) fn status_menu(&mut self, ui: &Ui, t: &Tokens, bar: Rect) {
        let ctx = ui.ctx().clone();
        let id = egui::Id::unique("status_bar.customize");
        let pressed = ui.input(|i| i.pointer.secondary_clicked()) && ctx.rect_contains_pointer(ui.layer_id(), bar);
        let mut chosen: Option<(StatusItem, bool)> = None;
        egui::Popup::new(id, ctx, egui::PopupAnchor::PointerFixed, ui.layer_id())
            .kind(egui::PopupKind::Menu)
            .layout(egui::Layout::top_down_justified(egui::Align::Min))
            .style(egui::containers::menu::menu_style)
            .align(egui::RectAlign::TOP_START)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .accessible_name(TITLE)
            .open_memory(pressed.then_some(egui::SetOpenCommand::Bool(true)))
            .show(|ui| {
                // As wide as its rows, and as tall as the window lets a menu be: a short window scrolls it (`menu_scroll`).
                let width = MENU_W.min((ui.ctx().content_rect().width() - 16.0).max(160.0));
                widgets::menu_scroll::tall_menu(ui, t, width, |ui| {
                    self.status_menu_title(ui, t);
                    let prefs = self.status_bar_prefs();
                    for item in StatusItem::ALL {
                        let on = prefs.shown(item);
                        if self.status_menu_row(ui, t, item, on).clicked() {
                            chosen = Some((item, on));
                        }
                    }
                });
            });
        if let Some((item, on)) = chosen
            && let Err(e) = self.execute("window.statusBar", &json!({ "item": item.key(), "shown": !on }))
        {
            self.set_notice(&e.to_string());
        }
    }

    /// The menu's title, over its items.
    fn status_menu_title(&mut self, ui: &mut Ui, t: &Tokens) {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
        resp.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, TITLE));
        ui.painter().text(pos2(rect.left() + 8.0, rect.center().y), Align2::LEFT_CENTER, TITLE, theme::font(size::LABEL), t.text_dim);
        ui.painter().hline(rect.left() + 6.0..=rect.right() - 6.0, rect.bottom() - 1.0, Stroke::new(1.0, t.separator));
        self.note("status.menu.title", rect, false);
    }

    /// A row of the menu: a check mark while `item` is ticked (`on`), its name, and its value at the right.
    fn status_menu_row(&mut self, ui: &mut Ui, t: &Tokens, item: StatusItem, on: bool) -> Response {
        let value = self.status_value(item);
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
        resp.widget_info(|| {
            let mut info = WidgetInfo::selected(egui::Role::CheckBox, true, on, item.label());
            info.current_text_value.clone_from(&value);
            info
        });
        paint_button_bg(ui, rect, &resp, true, false, t, 3);
        let painter = ui.painter();
        if on {
            paint_tick(painter, rect, t);
        }
        let font = theme::font(size::LABEL);
        let ink = label_colour(t, true);
        let name_w = widgets::text_width(ui, item.label(), &font);
        painter.text(pos2(rect.left() + MARK, rect.center().y), Align2::LEFT_CENTER, item.label(), font.clone(), ink);
        if let Some(value) = &value {
            // The value takes the room right of the name, and gives up its start before it would run over the name.
            let room = rect.right() - 10.0 - (rect.left() + MARK + name_w + 16.0);
            let shown = crate::status_bar::elided(ui, value, &font, t.text_dim, room);
            let at = pos2(rect.right() - 10.0 - shown.size().x, rect.center().y - shown.size().y * 0.5);
            ui.painter().galley(at, shown, t.text_dim);
        }
        self.note(format!("status.menu.{}", item.key()), rect, true);
        resp
    }

    /// The row of the Switch Windows menu for the one drawing window, named `name` and marked as the active one. A press on it closes the
    /// menu, as a press on a row of a menu does, and does nothing more.
    pub(crate) fn switch_windows_row(&mut self, ui: &mut Ui, t: &Tokens, name: &str) {
        let font = theme::font(size::LABEL);
        let width = (MARK + widgets::text_width(ui, name, &font) + 24.0).clamp(SWITCH_MIN_W, SWITCH_MAX_W);
        let (rect, resp) = ui.allocate_exact_size(vec2(width, ROW), Sense::click());
        resp.widget_info(|| WidgetInfo::selected(egui::Role::CheckBox, true, true, name));
        paint_button_bg(ui, rect, &resp, true, false, t, 3);
        paint_tick(ui.painter(), rect, t);
        let shown = crate::status_bar::elided(ui, name, &font, label_colour(t, true), rect.right() - 10.0 - (rect.left() + MARK));
        let at = pos2(rect.left() + MARK, rect.center().y - shown.size().y * 0.5);
        ui.painter().galley(at, shown, label_colour(t, true));
        self.note("status.switch_windows.window", rect, true);
    }
}

/// The check mark at the left of the menu's row `rect`.
fn paint_tick(painter: &egui::Painter, rect: Rect, t: &Tokens) {
    let c = pos2(rect.left() + MARK / 2.0, rect.center().y);
    painter.line_segment([c + vec2(-4.0, 0.0), c + vec2(-1.0, 3.0)], Stroke::new(1.5, t.accent));
    painter.line_segment([c + vec2(-1.0, 3.0), c + vec2(5.0, -4.0)], Stroke::new(1.5, t.accent));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_items_are_fifteen_with_unique_keys_and_names() {
        assert_eq!(StatusItem::ALL.len(), 15);
        for (i, a) in StatusItem::ALL.iter().enumerate() {
            for b in StatusItem::ALL.iter().skip(i + 1) {
                assert_ne!(a.key(), b.key());
                assert_ne!(a.label(), b.label());
            }
            assert_eq!(StatusItem::find(a.key()), Some(*a));
            assert_eq!(StatusItem::find(a.label()), Some(*a));
            assert_eq!(StatusItem::find(&a.label().to_uppercase()), Some(*a));
        }
        assert_eq!(StatusItem::find(""), None);
        assert_eq!(StatusItem::find("ruler"), None);
    }

    #[test]
    fn every_item_but_pan_and_zoom_is_ticked_at_first_and_set_reaches_each_alone() {
        let first = StatusBarPrefs::default();
        for item in StatusItem::ALL {
            assert_eq!(first.shown(item), item != StatusItem::PanZoomWindow, "{item:?}");
            let mut one = with_all(false);
            one.set(item, true);
            for other in StatusItem::ALL {
                assert_eq!(one.shown(other), other == item, "{item:?} ticked: {other:?}");
            }
        }
        let mut every = with_all(true);
        every.set(StatusItem::PanZoomWindow, false);
        assert_eq!(every, first);
    }

    /// Settings with every item ticked, or every one clear.
    fn with_all(on: bool) -> StatusBarPrefs {
        let mut prefs = StatusBarPrefs::default();
        for item in StatusItem::ALL {
            prefs.set(item, on);
        }
        prefs
    }

    #[test]
    fn the_size_keeps_the_fields_that_are_ticked() {
        let summary = "Width: 1.5 in.   Height: 1 in.   Angle: 0 deg";
        let all = StatusBarPrefs::default();
        assert_eq!(all.size_fields(summary).as_deref(), Some(summary));
        let mut prefs = all;
        prefs.set(StatusItem::Height, false);
        assert_eq!(prefs.size_fields(summary).as_deref(), Some("Width: 1.5 in.   Angle: 0 deg"));
        prefs.set(StatusItem::Width, false);
        assert_eq!(prefs.size_fields(summary).as_deref(), Some("Angle: 0 deg"));
        prefs.set(StatusItem::Angle, false);
        assert_eq!(prefs.size_fields(summary), None);
        assert_eq!(prefs.size_fields("Vertical guide at 4 in").as_deref(), Some("Vertical guide at 4 in"), "a guide's place is no item");
        let line = "Length: 2.236 in.   Angle: 26.57 deg";
        assert_eq!(all.size_fields(line).as_deref(), Some(line));
        let mut prefs = all;
        prefs.set(StatusItem::Width, false);
        prefs.set(StatusItem::Height, false);
        assert_eq!(prefs.size_fields(line).as_deref(), Some(line), "Width and Height are no fields of a 1-D shape");
        prefs.set(StatusItem::Length, false);
        assert_eq!(prefs.size_fields(line).as_deref(), Some("Angle: 26.57 deg"));
        assert_eq!(all.size_fields(""), None);
    }

    #[test]
    fn a_file_with_no_keys_reads_the_first_run_states_and_one_key_reads_alone() {
        let read: StatusBarPrefs = serde_json::from_value(json!({})).unwrap_or_else(|_| with_all(false));
        assert_eq!(read, StatusBarPrefs::default());
        assert!(read.switch_windows && read.permissions && read.upload_status && read.length && !read.pan_zoom_window);
        let read: StatusBarPrefs = serde_json::from_value(json!({"language": false})).unwrap_or_default();
        assert!(!read.shown(StatusItem::Language));
        assert!(read.shown(StatusItem::Zoom) && read.shown(StatusItem::SwitchWindows));
        let read: StatusBarPrefs = serde_json::from_value(json!({"pan_zoom_window": true, "switch_windows": false})).unwrap_or_default();
        assert!(read.shown(StatusItem::PanZoomWindow) && !read.shown(StatusItem::SwitchWindows));
    }
}
