//! The Options dialog: File, Options, **Customize Ribbon**, and in it the box that turns the Developer tab on.
//!
//! "the Developer tab is hidden until turned on under File, Options, Customize Ribbon": the
//! Options dialog has a list of ten sections (General, Proofing, Save, Language, Accessibility, Advanced, Customize Ribbon, Quick Access Toolbar, Add-ins,
//! Trust Center), and its Main Tabs list orders the tabs as they sit on the row, with Developer unticked. **The Developer tab is off in a new window**, and
//! until this dialog the only way to turn it on was the window command `window.developer` (the control channel): the Operations menu is on it.
//!
//! **What works, and what is drawn quiet.** General, Advanced and Customize Ribbon are the three sections with anything behind them, and **Save** is a fourth on the desktop (one row, AutoRecover's, in
//! `options_dialog/save.rs`), so they are the sections that are not quiet and that a click chooses; the other six (seven in the browser) are listed and say in a tooltip that they are not available yet. **General holds the first rows of its page**, under the group User Interface options:
//! the **ScreenTip style** (Show feature descriptions in ScreenTips, Don't show feature descriptions in ScreenTips, Don't show ScreenTips; `help/tips.rs`) and **Collapse the Search box by default**; both are kept with the person's settings. In Customize Ribbon's Main Tabs list the Developer tab's box is the one that can be
//! changed; the other tabs are ticked, because they always show, and quiet, because the window cannot hide them yet. **Advanced holds one box**, under the group Editing options:
//! "Select shapes partially within area" (off at first, and the window's own, not saved); the rest of that page is not built.
//! Under the group Display it holds "Show Shapes window ScreenTips" (saved with the settings), "Show other ScreenTips" and "Show shortcut keys in ScreenTips"
//! (saved with the settings) and, after the number of recent drawings, "Show New screen
//! on launch" (off at first, saved with the settings, and it takes effect at the next start). **On a Mac desktop alone** it then holds "Show KeyTips with" (keyboard shortcuts
//!): Off, Option or Shift+Option, off at first and saved with the settings. Last, under the group General (**ours:** names the page only), it holds
//! "Run in developer mode": off at first, saved with the settings, and no part of a drawing. It is not the Developer tab's box of Customize Ribbon.
//! **OK sends one `window.developer`** when the Developer box was changed, one `window.recoveryInterval` when the Save page's choice was, one `window.screentipStyle` when the style was, one `window.selectPartially`, `window.shapesTips`, `window.otherTips`,
//! `window.tipKeys`, `window.collapseSearch`, `window.newScreenOnLaunch` and `window.developerMode` each when its box was, one `window.macKeyTips` when the Mac's choice was, and nothing when none was; Cancel and Escape send nothing. The dialog opens from the File view's Options (the File view closes behind it, as the Office
//! apps' does) and from `window.options`.
//!
//! **The minimum distance between doubled connection points** is a box on the Advanced page, under Editing options: a length with a unit, in millimetres
//! at first (3 mm, the owner's default), refused in words outside 0.254 mm to 50.8 mm (0.01 in to 2 in); OK sends one `window.connectionMinGap` when it was changed, and a distance that is refused keeps the dialog open.
//! **The distance is saved** with the person's settings (`InterfacePrefs::connection_min_gap`), so the next window starts with it.
//!
//! **The window setting is not saved** (a tab shown is the window's, as the View tab's toggles are: `state.rs`); a new window starts with the tab off. The
//! captions are ours, from the words of no source read gives the dialog's own. **Ours:** the dialog's layout, and that the other tabs are listed
//! at all (R32 says only that the Options dialog's list orders the tabs as the row does).

use egui::{Context, CornerRadius, Id, Key, Modifiers, RichText, Sense, Stroke, StrokeKind, Ui, vec2};
use serde_json::json;

use diacraft_engine::draw::conn_points::{MAX_MIN_GAP, MIN_MIN_GAP};
use diacraft_units::Unit;

use crate::app::DiacraftApp;
use crate::help::ScreenTipStyle;
use crate::help::ScreenTips as _;
use crate::measure::{length_text, parse_length};
use crate::ribbon::keytips::MacKeyTips;
use crate::theme::{self, Tokens, size};
use crate::widgets::tip;

#[cfg(not(target_arch = "wasm32"))]
mod save;

/// The sections of the dialog's list, in the order.
pub const SECTIONS: [&str; 10] =
    ["General", "Proofing", "Save", "Language", "Accessibility", "Advanced", "Customize Ribbon", "Quick Access Toolbar", "Add-ins", "Trust Center"];

/// The section the dialog opens on.
const WORKING: &str = "Customize Ribbon";

/// The tabs of the dialog: the sections that have something behind them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionsTab {
    General,
    /// AutoRecover's row; the browser writes no recovery copies and has no such page.
    #[cfg(not(target_arch = "wasm32"))]
    Save,
    CustomizeRibbon,
    Advanced,
}

impl OptionsTab {
    /// Every tab that works, in the order of the list of sections.
    pub const ALL: &'static [OptionsTab] = &[
        OptionsTab::General,
        #[cfg(not(target_arch = "wasm32"))]
        OptionsTab::Save,
        OptionsTab::Advanced,
        OptionsTab::CustomizeRibbon,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            OptionsTab::General => "General",
            #[cfg(not(target_arch = "wasm32"))]
            OptionsTab::Save => "Save",
            OptionsTab::CustomizeRibbon => WORKING,
            OptionsTab::Advanced => "Advanced",
        }
    }

    pub fn from_name(name: &str) -> Option<OptionsTab> {
        OptionsTab::ALL.iter().copied().find(|t| t.name().eq_ignore_ascii_case(name.trim()))
    }
}

/// The Options dialog while it is open.
pub struct OptionsDialog {
    tab: OptionsTab,
    /// Whether the Developer tab was on when the dialog opened.
    start: bool,
    /// What the Developer box shows now.
    developer: bool,
    /// Whether "Select shapes partially within area" was on when the dialog opened, and what its box shows now.
    partial_start: bool,
    partial: bool,
    /// Whether "Show Shapes window ScreenTips" was on when the dialog opened, and what its box shows now.
    tips_start: bool,
    tips: bool,
    /// Whether "Show New screen on launch" was on when the dialog opened, and what its box shows now.
    new_screen_start: bool,
    new_screen: bool,
    /// Whether "Run in developer mode" was on when the dialog opened, and what its box shows now.
    developer_mode_start: bool,
    developer_mode: bool,
    /// The ScreenTip style when the dialog opened, and what it shows now.
    style_start: ScreenTipStyle,
    style: ScreenTipStyle,
    /// "Collapse the Search box by default", "Show other ScreenTips" and "Show shortcut keys in ScreenTips" when the dialog opened, and what their boxes show now.
    collapse_start: bool,
    collapse: bool,
    other_tips_start: bool,
    other_tips: bool,
    tip_keys_start: bool,
    tip_keys: bool,
    /// What "Show KeyTips with" showed when the dialog opened, and what it shows now: `None` but on a Mac desktop, where alone the row is drawn.
    mac_keytips: Option<(MacKeyTips, MacKeyTips)>,
    /// The minimum distance between doubled connection points as the box showed it when the dialog opened, and as it shows now (a length with a unit, millimetres at first).
    min_gap_start: String,
    min_gap: String,
    /// Why OK was refused: the box holds no distance in the range. Said under the box, and the dialog stays open.
    error: Option<String>,
    /// Show this number of Recent Documents as the box showed it when the dialog opened, and as it shows now.
    recent_start: String,
    recent: String,
    /// Why OK was refused: the box of the number of recent drawings holds no whole number from 0 to 50. Said under the box, and the dialog stays open.
    recent_error: Option<String>,
    /// Save AutoRecover information every [n] minutes: the Save page's check box and box, and what the window had when the dialog opened.
    #[cfg(not(target_arch = "wasm32"))]
    recovery: save::RecoveryDraft,
}

impl OptionsDialog {
    /// The window commands OK sends for the tip settings and the search box: one for each that was changed.
    fn tip_changes(&self) -> Vec<(&'static str, serde_json::Value)> {
        let mut out = Vec::new();
        if self.style != self.style_start {
            out.push(("window.screentipStyle", json!({"style": self.style.word()})));
        }
        if self.collapse != self.collapse_start {
            out.push(("window.collapseSearch", json!({"on": self.collapse})));
        }
        if self.other_tips != self.other_tips_start {
            out.push(("window.otherTips", json!({"shown": self.other_tips})));
        }
        if self.tip_keys != self.tip_keys_start {
            out.push(("window.tipKeys", json!({"shown": self.tip_keys})));
        }
        out
    }

    /// The words OK was refused with, on whichever page they are said.
    fn refusal(&self) -> Option<&str> {
        #[cfg(not(target_arch = "wasm32"))]
        let recovery = self.recovery.error.as_deref();
        #[cfg(target_arch = "wasm32")]
        let recovery = None;
        self.error.as_deref().or(self.recent_error.as_deref()).or(recovery)
    }
}

/// What a press in the dialog chose, taken after the card is drawn.
#[derive(Default)]
struct Pressed {
    ok: bool,
    cancel: bool,
}

impl DiacraftApp {
    /// Whether the Options dialog is open, and on which tab.
    pub fn options_dialog_tab(&self) -> Option<&'static str> {
        self.ui.options_dialog.as_ref().map(|d| d.tab.name())
    }

    /// What the dialog's Developer box shows now (`None`: the dialog is closed). For tests and agents.
    pub fn options_dialog_shows_developer(&self) -> Option<bool> {
        self.ui.options_dialog.as_ref().map(|d| d.developer)
    }

    /// What the dialog's box "Select shapes partially within area" shows now (`None`: the dialog is closed). For tests and agents.
    pub fn options_dialog_shows_partial(&self) -> Option<bool> {
        self.ui.options_dialog.as_ref().map(|d| d.partial)
    }

    /// What the dialog's box "Minimum distance between doubled connection points" shows now (`None`: the dialog is closed). For tests and agents.
    pub fn options_dialog_min_gap_text(&self) -> Option<String> {
        self.ui.options_dialog.as_ref().map(|d| d.min_gap.clone())
    }

    /// What the dialog's box "Show Shapes window ScreenTips" shows now (`None`: the dialog is closed). For tests and agents.
    pub fn options_dialog_shows_tips(&self) -> Option<bool> {
        self.ui.options_dialog.as_ref().map(|d| d.tips)
    }

    /// What the dialog's box "Show New screen on launch" shows now (`None`: the dialog is closed). For tests and agents.
    pub fn options_dialog_shows_new_screen(&self) -> Option<bool> {
        self.ui.options_dialog.as_ref().map(|d| d.new_screen)
    }

    /// The words OK was refused with, if it was (`None`: it was not, or the dialog is closed). For tests and agents.
    pub fn options_dialog_error(&self) -> Option<&str> {
        self.ui.options_dialog.as_ref().and_then(OptionsDialog::refusal)
    }

    /// What the Save page's check box and box of minutes show now (`None`: the dialog is closed). For tests and agents.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn options_dialog_recovery(&self) -> Option<(bool, String)> {
        self.ui.options_dialog.as_ref().map(|d| d.recovery.shown())
    }

    /// What the dialog's box "Show this number of Recent Documents" shows now (`None`: the dialog is closed). For tests and agents.
    pub fn options_dialog_recent_text(&self) -> Option<String> {
        self.ui.options_dialog.as_ref().map(|d| d.recent.clone())
    }

    /// Opens the dialog on `tab`, with the boxes as the window has them. One that is open keeps what was chosen. The File view closes behind it.
    pub(crate) fn open_options_dialog(&mut self, tab: OptionsTab) {
        self.ui.backstage = None;
        match self.ui.options_dialog.as_mut() {
            Some(dialog) => dialog.tab = tab,
            None => {
                let (on, partial) = (self.ui.developer_tab, self.ui.select_partial);
                let gap = length_text(self.connection_min_gap(), Unit::Millimetre);
                let tips = self.shapes_tips();
                let (style, collapse, other_tips, tip_keys) = (self.screentip_style(), self.search_collapsed(), self.other_tips(), self.tip_keys());
                let new_screen = self.new_screen_on_launch();
                let developer_mode = self.developer_mode();
                let mac_keytips = self.on_a_mac_desktop().then(|| (self.mac_keytips(), self.mac_keytips()));
                let recent = self.recent_count().to_string();
                #[cfg(not(target_arch = "wasm32"))]
                let recovery = save::RecoveryDraft::of(self.recovery_interval());
                self.ui.options_dialog = Some(OptionsDialog {
                    tab,
                    start: on,
                    developer: on,
                    partial_start: partial,
                    partial,
                    tips_start: tips,
                    tips,
                    new_screen_start: new_screen,
                    new_screen,
                    developer_mode_start: developer_mode,
                    developer_mode,
                    style_start: style,
                    style,
                    collapse_start: collapse,
                    collapse,
                    other_tips_start: other_tips,
                    other_tips,
                    tip_keys_start: tip_keys,
                    tip_keys,
                    mac_keytips,
                    min_gap_start: gap.clone(),
                    min_gap: gap,
                    error: None,
                    recent_start: recent.clone(),
                    recent,
                    recent_error: None,
                    #[cfg(not(target_arch = "wasm32"))]
                    recovery,
                });
            }
        }
    }

    pub(crate) fn close_options_dialog(&mut self) {
        self.ui.options_dialog = None;
    }

    /// OK: one `window.developer` if the Developer box was changed, one `window.selectPartially` if the Advanced box was and one `window.connectionMinGap` if the distance was, and the dialog closes. **A
    /// distance that is no length in the range keeps the dialog open** with the words under the box, and sends nothing.
    fn apply_options_dialog(&mut self) {
        let Some((start, now, partial_start, partial)) = self.ui.options_dialog.as_ref().map(|d| (d.start, d.developer, d.partial_start, d.partial))
        else {
            return;
        };
        let typed = self.ui.options_dialog.as_ref().filter(|d| d.min_gap.trim() != d.min_gap_start.trim()).map(|d| parse_min_gap(&d.min_gap));
        let gap = match typed {
            Some(Err(words)) => {
                if let Some(dialog) = self.ui.options_dialog.as_mut() {
                    dialog.error = Some(words);
                    dialog.tab = OptionsTab::Advanced;
                }
                return;
            }
            Some(Ok(inches)) => Some(inches),
            None => None,
        };
        let typed = self.ui.options_dialog.as_ref().filter(|d| d.recent.trim() != d.recent_start.trim()).map(|d| parse_recent_count(&d.recent));
        let recent = match typed {
            Some(Err(words)) => {
                if let Some(dialog) = self.ui.options_dialog.as_mut() {
                    dialog.recent_error = Some(words);
                    dialog.tab = OptionsTab::Advanced;
                }
                return;
            }
            Some(Ok(count)) => Some(count),
            None => None,
        };
        #[cfg(not(target_arch = "wasm32"))]
        let recovery = self.recovery_choice();
        #[cfg(not(target_arch = "wasm32"))]
        if recovery == save::Choice::Refused {
            return;
        }
        let tips = self.ui.options_dialog.as_ref().filter(|d| d.tips != d.tips_start).map(|d| d.tips);
        let tip_changes = self.ui.options_dialog.as_ref().map(OptionsDialog::tip_changes).unwrap_or_default();
        let new_screen = self.ui.options_dialog.as_ref().filter(|d| d.new_screen != d.new_screen_start).map(|d| d.new_screen);
        let developer_mode = self.ui.options_dialog.as_ref().filter(|d| d.developer_mode != d.developer_mode_start).map(|d| d.developer_mode);
        let mac_keytips = self.ui.options_dialog.as_ref().and_then(|d| d.mac_keytips).filter(|(start, now)| start != now).map(|(_, now)| now);
        self.close_options_dialog();
        #[cfg(not(target_arch = "wasm32"))]
        self.send_recovery_choice(recovery);
        for (command, params) in tip_changes {
            if let Err(e) = self.execute(command, &params) {
                self.set_notice(&e.to_string());
            }
        }
        if let Some(choice) = mac_keytips
            && let Err(e) = self.execute("window.macKeyTips", &json!({"key": choice.word()}))
        {
            self.set_notice(&e.to_string());
        }
        if let Some(count) = recent
            && let Err(e) = self.execute("window.recentNumber", &json!({"count": count}))
        {
            self.set_notice(&e.to_string());
        }
        if let Some(shown) = tips
            && let Err(e) = self.execute("window.shapesTips", &json!({"shown": shown}))
        {
            self.set_notice(&e.to_string());
        }
        if let Some(on) = new_screen
            && let Err(e) = self.execute("window.newScreenOnLaunch", &json!({"on": on}))
        {
            self.set_notice(&e.to_string());
        }
        if let Some(on) = developer_mode
            && let Err(e) = self.execute("window.developerMode", &json!({"on": on}))
        {
            self.set_notice(&e.to_string());
        }
        if start != now
            && let Err(e) = self.execute("window.developer", &json!({"on": now}))
        {
            self.set_notice(&e.to_string());
        }
        if partial_start != partial
            && let Err(e) = self.execute("window.selectPartially", &json!({"on": partial}))
        {
            self.set_notice(&e.to_string());
        }
        if let Some(inches) = gap
            && let Err(e) = self.execute("window.connectionMinGap", &json!({"inches": inches}))
        {
            self.set_notice(&e.to_string());
        }
    }

    pub(crate) fn options_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.options_dialog.take() else { return };
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(280.0, 560.0);
        let content_h = (screen.height() - 190.0).clamp(140.0, 400.0);
        let mut pressed = Pressed::default();
        // Enter is OK while no control has the keyboard; one that has it (reached by Tab) takes Enter as a press of its own.
        if !egui::Popup::is_any_open(ctx) && ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            pressed.ok = true;
        }
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("options_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Options").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(8.0);
            ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
            egui::ScrollArea::vertical()
                .id_salt("options_content")
                .min_scrolled_height(content_h)
                .max_height(content_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let inner = ui.available_width();
                    ui.set_width(inner);
                    body(ui, &t, &mut dialog, &mut seen);
                });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::widgets::dialog_help(ui, "options", Some(dialog.tab.name()));
                for (label, key, ok) in [("OK", "options.ok", true), ("Cancel", "options.cancel", false)] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        if ok { pressed.ok = true } else { pressed.cancel = true }
                    }
                }
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !egui::Popup::is_any_open(ctx) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            pressed.cancel = true;
        }
        self.ui.options_dialog = Some(dialog);
        if pressed.cancel {
            self.close_options_dialog();
        } else if pressed.ok {
            self.apply_options_dialog();
        }
    }
}

/// The least width the list of sections and the page beside it need, in points; a narrower dialog shows the page alone.
const BESIDE_FROM: f32 = 440.0;

/// The width of the list of sections, in points.
const LIST_W: f32 = 150.0;

/// The height of a row of a list, in points.
const ROW_H: f32 = 24.0;

/// The list of sections beside the page of the one open, or the page alone in a narrow window.
fn body(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let width = ui.available_width();
    if width < BESIDE_FROM {
        // The list of sections does not fit beside the page: the ones that work are a row of buttons over it, so that a narrow window reaches both (`options.page.<name>`: the list itself, `options.section.<name>`, is left out there).
        ui.horizontal_wrapped(|ui| {
            for tab in OptionsTab::ALL.iter().copied() {
                let button = ui.selectable_label(dialog.tab == tab, RichText::new(tab.name()).font(theme::font(size::LABEL)).color(t.text));
                seen.push((format!("options.page.{}", tab.name()), button.rect, true));
                if button.clicked() {
                    dialog.tab = tab;
                }
            }
        });
        ui.add_space(6.0);
        page(ui, t, dialog, seen);
        return;
    }
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.vertical(|ui| {
            ui.set_width(LIST_W);
            if let Some(chosen) = sections(ui, t, dialog.tab, seen) {
                dialog.tab = chosen;
            }
        });
        ui.add_space(12.0);
        ui.vertical(|ui| {
            ui.set_width(width - LIST_W - 12.0);
            page(ui, t, dialog, seen);
        });
    });
}

/// The list of the ten sections: the three that work can be chosen (the open one is shaded), and the rest are quiet and say they are not available yet. → the section a click chose.
fn sections(ui: &mut Ui, t: &Tokens, open: OptionsTab, seen: &mut Vec<(String, egui::Rect, bool)>) -> Option<OptionsTab> {
    ui.spacing_mut().item_spacing.y = 2.0;
    let mut chosen = None;
    for name in SECTIONS {
        let tab = OptionsTab::from_name(name);
        let works = tab.is_some();
        let (rect, resp) = ui.allocate_exact_size(vec2(LIST_W, ROW_H), if works { Sense::click() } else { Sense::hover() });
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, works, tab == Some(open), name));
        let painter = ui.painter_at(rect);
        if tab == Some(open) {
            painter.rect_filled(rect, CornerRadius::same(3), t.hover);
        }
        let colour = if works { t.text } else { t.text_disabled };
        painter.text(egui::pos2(rect.left() + 8.0, rect.center().y), egui::Align2::LEFT_CENTER, name, theme::font(size::LABEL), colour);
        seen.push((format!("options.section.{name}"), rect, works));
        if !works {
            resp.screen_tip(tip(name, false));
        } else if resp.clicked() {
            chosen = tab;
        }
    }
    chosen
}

/// The page of the section that is open.
fn page(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    match dialog.tab {
        OptionsTab::General => general_page(ui, t, dialog, seen),
        #[cfg(not(target_arch = "wasm32"))]
        OptionsTab::Save => save::save_page(ui, t, dialog, seen),
        OptionsTab::CustomizeRibbon => ribbon_page(ui, t, dialog, seen),
        OptionsTab::Advanced => advanced_page(ui, t, dialog, seen),
    }
}

/// The page of General: the group User Interface options, with the ScreenTip style and the box of the search box.
fn general_page(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.label(RichText::new("General").font(theme::font(size::TAB)).color(t.text));
    ui.add_space(4.0);
    ui.label(RichText::new("User Interface options").font(theme::font(size::LABEL)).color(t.text_dim));
    ui.spacing_mut().item_spacing.y = 2.0;
    ui.add_space(4.0);
    ui.label(RichText::new("ScreenTip style").font(theme::font(size::LABEL)).color(t.text));
    for choice in ScreenTipStyle::ALL {
        let radio = ui.radio_value(&mut dialog.style, choice, RichText::new(choice.label()).font(theme::font(size::LABEL)).color(t.text));
        seen.push((format!("options.screentip.{}", choice.word()), radio.rect, true));
    }
    ui.add_space(6.0);
    if check_row(ui, t, "Collapse the Search box by default", dialog.collapse, true, "options.collapseSearch".to_owned(), "", seen) {
        dialog.collapse = !dialog.collapse;
    }
    ui.add_space(8.0);
    let words = "The ScreenTip style says what the tips of the ribbon, the Quick Access Toolbar, menus and the File view show: the description of a command and a link to its help, the name alone, or no tip. With Collapse the Search box by default on, the title bar shows a magnifier in place of the search box. Both are kept with your settings. The rest of this page is not built yet.";
    let said = ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    seen.push(("options.note".to_owned(), said.rect, true));
}

/// The page of Advanced: the group Editing options, with the one box that works.
fn advanced_page(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.label(RichText::new("Advanced").font(theme::font(size::TAB)).color(t.text));
    ui.add_space(4.0);
    ui.label(RichText::new("Editing options").font(theme::font(size::LABEL)).color(t.text_dim));
    ui.spacing_mut().item_spacing.y = 2.0;
    if check_row(ui, t, "Select shapes partially within area", dialog.partial, true, "options.partial".to_owned(), "", seen) {
        dialog.partial = !dialog.partial;
    }
    ui.add_space(6.0);
    min_gap_row(ui, t, dialog, seen);
    ui.add_space(8.0);
    ui.label(RichText::new("Display").font(theme::font(size::LABEL)).color(t.text_dim));
    if check_row(ui, t, "Show Shapes window ScreenTips", dialog.tips, true, "options.shapesTips".to_owned(), "", seen) {
        dialog.tips = !dialog.tips;
    }
    if check_row(ui, t, "Show other ScreenTips", dialog.other_tips, true, "options.otherTips".to_owned(), "", seen) {
        dialog.other_tips = !dialog.other_tips;
    }
    if check_row(ui, t, "Show shortcut keys in ScreenTips", dialog.tip_keys, true, "options.tipKeys".to_owned(), "", seen) {
        dialog.tip_keys = !dialog.tip_keys;
    }
    ui.add_space(6.0);
    recent_count_row(ui, t, dialog, seen);
    ui.add_space(6.0);
    if check_row(ui, t, "Show New screen on launch", dialog.new_screen, true, "options.newScreen".to_owned(), "", seen) {
        dialog.new_screen = !dialog.new_screen;
    }
    let mut mac_words = "";
    if let Some((_, choice)) = dialog.mac_keytips.as_mut() {
        ui.add_space(6.0);
        mac_keytips_row(ui, t, choice, seen);
        mac_words = "Show KeyTips with chooses what shows the letters over the ribbon: nothing, a tap of Option, or a tap of Option with Shift. Esc or the same tap hides them. The choice is kept with your settings. ";
    }
    ui.add_space(8.0);
    ui.label(RichText::new("General").font(theme::font(size::LABEL)).color(t.text_dim));
    if check_row(ui, t, "Run in developer mode", dialog.developer_mode, true, "options.developerMode".to_owned(), "", seen) {
        dialog.developer_mode = !dialog.developer_mode;
    }
    ui.add_space(8.0);
    let words = "On, a net, Area Select and Lasso Select also select the shapes they touch, and not only the shapes wholly inside them. Doubling connection points (Ctrl+Alt+K) puts no point closer to another than the distance in the box, and leaves an edge with no room as it is. The distance is kept with your settings. Select shapes partially within area is for this window only and is not saved. With Show Shapes window ScreenTips on, a shape in the Shapes window shows its name under the pointer. Show other ScreenTips governs the tips that neither it nor the ScreenTip style does, such as the status bar's, the panes' and the page tabs'. Show shortcut keys in ScreenTips puts a command's key in the title of its tip. All three are kept with your settings. Show this number of Recent Documents sets how many recent drawings the File view shows, from 0 to 50 (Home shows ten at most): 0 shows none, and the list keeps them, so a larger number shows them again. It is kept with your settings. With Show New screen on launch on, DiaCraft starts on the File view's Home page, and Back shows the new drawing. Off, it starts on the drawing. The choice is kept with your settings and takes effect at the next start. ";
    let developer_words = "Run in developer mode is kept with your settings and changes nothing in a drawing. It does not show the Developer tab, which is a box of Customize Ribbon. With it on, the Define Shape Data dialog shows the Name and Sort key boxes and Move Up and Move Down. ";
    let words = [words, mac_words, developer_words, "The rest of this page is not built yet."].concat();
    let said = ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    seen.push(("options.note".to_owned(), said.rect, true));
}

/// The row "Show KeyTips with" of a Mac desktop (keyboard shortcuts): what shows the ribbon's KeyTips there. **Ours:** its place under Display, its words and its three
/// buttons.
fn mac_keytips_row(ui: &mut Ui, t: &Tokens, now: &mut MacKeyTips, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal_wrapped(|ui| {
        // The dialog's body packs its pieces with no room between them: three buttons in a row need some, or each reads as the next one's.
        ui.spacing_mut().item_spacing.x = 12.0;
        ui.label(RichText::new("Show KeyTips with").font(theme::font(size::LABEL)).color(t.text));
        for (choice, words) in [(MacKeyTips::Off, "Off"), (MacKeyTips::Option, "Option"), (MacKeyTips::ShiftOption, "Shift+Option")] {
            let radio = ui.radio_value(now, choice, RichText::new(words).font(theme::font(size::LABEL)).color(t.text));
            seen.push((format!("options.macKeyTips.{}", choice.word()), radio.rect, true));
        }
    });
}

/// The longest text the box of the number of recent drawings takes, in characters.
const RECENT_CHARS: usize = 8;

/// The row "Show this number of Recent Documents": a box that takes a whole number from 0 to 50, with **Less** and **More** beside it, which take one off and add
/// one, and the words that refused what was typed. **Ours:** the buttons' look (a minus and a plus); the census saw Less and More beside the box.
fn recent_count_row(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    const CAPTION: &str = "Show this number of Recent Documents";
    // The box and its two buttons are one piece, which goes under the caption in a dialog too narrow for both in one row.
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(CAPTION).font(theme::font(size::LABEL)).color(t.text));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let edit =
                ui.add(egui::TextEdit::singleline(&mut dialog.recent).desired_width(40.0).char_limit(RECENT_CHARS).font(theme::font(size::LABEL)));
            edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, CAPTION));
            seen.push(("options.recentCount".to_owned(), edit.rect, true));
            if edit.changed() {
                dialog.recent_error = None;
            }
            let now = parse_recent_count(&dialog.recent).ok();
            let most = crate::recent_menu::MOST_RECENT_COUNT;
            for (glyph, name, key, step) in [("-", "Less", "options.recentCount.less", -1_i64), ("+", "More", "options.recentCount.more", 1)] {
                let next = now.map(|n| i64::from(n) + step).filter(|n| (0..=i64::from(most)).contains(n));
                let button =
                    ui.add_enabled(next.is_some(), egui::Button::new(RichText::new(glyph).font(theme::font(size::LABEL))).min_size(vec2(22.0, 20.0)));
                button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, next.is_some(), name));
                seen.push((key.to_owned(), button.rect, next.is_some()));
                if button.screen_tip(name).clicked()
                    && let Some(n) = next
                {
                    dialog.recent = n.to_string();
                    dialog.recent_error = None;
                }
            }
        });
    });
    if let Some(error) = &dialog.recent_error {
        let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("options.recentCount.error".to_owned(), said.rect, true));
    }
}

/// The number the box of recent drawings holds: a whole number of digits, of which the box keeps **the longest run of leading digits whose value is 50 at most** (999
/// gives 9, as observed; 51 gives 5 and 120 gives 12, ours until RQ6 answers), else the words that say what the box takes.
fn parse_recent_count(text: &str) -> Result<u32, String> {
    let most = crate::recent_menu::MOST_RECENT_COUNT;
    let typed = text.trim();
    let words = || format!("Type a whole number from 0 to {most}.");
    if typed.is_empty() || !typed.bytes().all(|b| b.is_ascii_digit()) {
        return Err(words());
    }
    let mut value: u32 = 0;
    for digit in typed.bytes().map(|b| u32::from(b - b'0')) {
        match value.checked_mul(10).and_then(|v| v.checked_add(digit)) {
            Some(next) if next <= most => value = next,
            _ => break,
        }
    }
    Ok(value)
}

/// The longest text the box of the minimum distance takes, in characters.
const MIN_GAP_CHARS: usize = 32;

/// The row "Minimum distance between doubled connection points": a box that takes a length with a unit (a plain number is in millimetres, the unit the box
/// shows), and the words that refused it. **Ours:** the box's place under Editing options and its caption; the box shows millimetres at first, since the dialog has no choice of units yet.
fn min_gap_row(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    const CAPTION: &str = "Minimum distance between doubled connection points";
    ui.label(RichText::new(CAPTION).font(theme::font(size::LABEL)).color(t.text));
    let edit = ui.add(egui::TextEdit::singleline(&mut dialog.min_gap).desired_width(120.0).char_limit(MIN_GAP_CHARS).font(theme::font(size::LABEL)));
    edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, CAPTION));
    seen.push(("options.min_gap".to_owned(), edit.rect, true));
    if edit.changed() {
        dialog.error = None;
    }
    if let Some(error) = &dialog.error {
        let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("options.error".to_owned(), said.rect, true));
    }
}

/// The distance the box holds, in paper inches: a length in the range of the setting (a plain number is in millimetres), else the words that say what the box takes.
fn parse_min_gap(text: &str) -> Result<f64, String> {
    let range = format!("Type a distance {}.", crate::edit::min_gap_range());
    // A hair of room at both ends: 0.254 mm typed is the least distance, and its inches come out a rounding away from 0.01.
    const SLACK: f64 = 1.0e-9;
    match parse_length(text, Unit::Millimetre) {
        Ok(inches) if inches.is_finite() && (MIN_MIN_GAP - SLACK..=MAX_MIN_GAP + SLACK).contains(&inches) => {
            Ok(inches.clamp(MIN_MIN_GAP, MAX_MIN_GAP))
        }
        Ok(_) => Err(range),
        Err(words) => Err(format!("{words} {range}")),
    }
}

/// The page of Customize Ribbon: the Main Tabs, with the Developer tab's box.
fn ribbon_page(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.label(RichText::new("Customize the ribbon").font(theme::font(size::TAB)).color(t.text));
    ui.add_space(4.0);
    ui.label(RichText::new("Main Tabs").font(theme::font(size::LABEL)).color(t.text_dim));
    ui.spacing_mut().item_spacing.y = 2.0;
    let tabs = crate::ribbon::spec::visible_tabs(crate::ribbon::spec::TabContext {
        developer: true,
        org_chart: false,
        ..crate::ribbon::spec::TabContext::default()
    });
    for tab in tabs {
        let working = tab.label == "Developer";
        let on = if working { dialog.developer } else { true };
        let quiet = format!("{} always shows: the window cannot hide it yet", tab.label);
        if check_row(ui, t, tab.label, on, working, format!("options.tab.{}", tab.label), &quiet, seen) {
            dialog.developer = !dialog.developer;
        }
    }
    ui.add_space(8.0);
    let words = "Tick Developer to show its tab on the ribbon, for this window only: the choice is not saved, so the next window starts with the tab off. The other tabs always show: the window cannot hide them yet.";
    let said = ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    seen.push(("options.note".to_owned(), said.rect, true));
}

/// A check box row for `label`, known to tests as `key`: ticked or not, and whether a press can change it (when it cannot, `quiet` is its tooltip). → whether it was pressed.
#[allow(clippy::too_many_arguments)]
fn check_row(
    ui: &mut Ui,
    t: &Tokens,
    label: &str,
    on: bool,
    works: bool,
    key: String,
    quiet: &str,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) -> bool {
    let width = ui.available_width().max(60.0);
    check_row_width(ui, t, label, on, works, key, quiet, seen, width)
}

/// [`check_row`] over a row of `width` points, for a check box that has others of its row beside it (the Save page's).
#[expect(clippy::too_many_arguments, reason = "the arguments of check_row and the row's width, which only this row gives")]
fn check_row_width(
    ui: &mut Ui,
    t: &Tokens,
    label: &str,
    on: bool,
    works: bool,
    key: String,
    quiet: &str,
    seen: &mut Vec<(String, egui::Rect, bool)>,
    width: f32,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, ROW_H), if works { Sense::click() } else { Sense::hover() });
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, works, on, label));
    let painter = ui.painter_at(rect);
    if works && resp.hovered() {
        painter.rect_filled(rect, CornerRadius::same(3), t.hover);
    }
    if resp.has_focus() {
        painter.rect_stroke(rect.shrink(0.5), CornerRadius::same(3), Stroke::new(1.0, t.accent), StrokeKind::Inside);
    }
    let b = egui::Rect::from_center_size(egui::pos2(rect.left() + 11.0, rect.center().y), vec2(14.0, 14.0));
    let (fill, edge) = if works { (if on { t.accent } else { t.input_fill }, t.input_border) } else { (t.input_fill, t.text_disabled) };
    painter.rect(b, CornerRadius::same(2), fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    if on {
        let ink = if works { t.accent_text } else { t.text_disabled };
        let (p, m, q) = (b.left_top() + vec2(3.0, 7.0), b.left_top() + vec2(6.0, 10.0), b.left_top() + vec2(11.0, 4.0));
        painter.line_segment([p, m], Stroke::new(1.6, ink));
        painter.line_segment([m, q], Stroke::new(1.6, ink));
    }
    let colour = if works { t.text } else { t.text_disabled };
    painter.text(egui::pos2(rect.left() + 26.0, rect.center().y), egui::Align2::LEFT_CENTER, label, theme::font(size::LABEL), colour);
    seen.push((key, rect, works));
    if !works {
        resp.screen_tip(quiet);
        return false;
    }
    resp.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_is_the_one_the_specification_gives_and_the_built_sections_work() {
        assert_eq!(SECTIONS.len(), 10);
        assert!(SECTIONS.contains(&WORKING));
        for tab in OptionsTab::ALL {
            assert!(SECTIONS.contains(&tab.name()), "{} is in the list", tab.name());
        }
        #[cfg(not(target_arch = "wasm32"))]
        assert_eq!(OptionsTab::from_name("save"), Some(OptionsTab::Save));
        assert_eq!(OptionsTab::from_name(" customize ribbon "), Some(OptionsTab::CustomizeRibbon));
        assert_eq!(OptionsTab::from_name("advanced"), Some(OptionsTab::Advanced));
        assert_eq!(OptionsTab::from_name("General"), Some(OptionsTab::General));
        assert_eq!(OptionsTab::from_name("Proofing"), None);
    }

    #[test]
    fn the_number_of_recent_drawings_keeps_the_leading_digits_up_to_50() {
        assert_eq!(parse_recent_count("0"), Ok(0));
        assert_eq!(parse_recent_count(" 50 "), Ok(50));
        assert_eq!(parse_recent_count("12"), Ok(12));
        // 999 stores 9 (observed); 51 gives 5 and 120 gives 12 (ours).
        assert_eq!(parse_recent_count("999"), Ok(9));
        assert_eq!(parse_recent_count("51"), Ok(5));
        assert_eq!(parse_recent_count("120"), Ok(12));
        assert_eq!(parse_recent_count("4294967296"), Ok(42));
        assert_eq!(parse_recent_count("007"), Ok(7));
        for bad in ["-1", "1.5", "", "ten", "12a", "+3"] {
            assert_eq!(parse_recent_count(bad), Err("Type a whole number from 0 to 50.".to_owned()), "{bad:?}");
        }
    }

    #[test]
    fn a_refused_ok_moves_to_the_tab_that_shows_the_error() {
        let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
        app.execute("file.new", &json!({})).expect("a drawing");
        app.open_options_dialog(OptionsTab::CustomizeRibbon);
        if let Some(dialog) = app.ui.options_dialog.as_mut() {
            dialog.min_gap = "not a distance".to_owned();
        }
        app.apply_options_dialog();
        let dialog = app.ui.options_dialog.as_ref().expect("the dialog stays open");
        assert_eq!(dialog.tab, OptionsTab::Advanced, "the tab that shows the refusal opens");
        assert!(dialog.error.is_some());
    }
}
