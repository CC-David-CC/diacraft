//! The **New Theme Colors** dialog, and **Edit Theme Colors**.
//!
//! **What it shows.** Under **General**, a **Name** box; under **Theme colors**, nine colour buttons (Accent 1 to Accent 6, Dark, Light and Background) and, beside them, a
//! **Preview**: two shapes, a connector, a line of text and the six accents, all in the nine colours, drawn here on the Background (DiaCraft's own sample, no picture). A colour button
//! opens the window's palette (Theme Colors, Variant Colors, Standard and Recent Colors and More Colors..., with no Use Default and no No Fill): a swatch gives its plain colour to the
//! button, and More Colors... opens the Colors dialog over this one. Buttons **Apply**, **OK** and **Cancel**.
//!
//! **New.** The name proposed is "Custom Colors" and the least number from 1 that no master of the drawing has (the rule over sets, widened to masters because a set's name is
//! unique among all of them), and the nine colours are those the page on view has now (each as the cell `THEMEVAL` would answer there). The page must have a theme.
//!
//! **Edit.** The name and colours of the set, and the page on view takes the set when it has a theme and holds another.
//!
//! **What is sent.** Apply makes the set with `theme.colors_new` (which gives it to the page), and from then on changes the same one; Edit changes it with `theme.colors_edit`, and where the
//! page does not hold it yet also `theme.color_set`, both in one `command.batch` and so one undo step. An Apply that changes nothing is no step. OK does the same and closes; Cancel and
//! Escape send nothing, and what an earlier Apply did stays. An empty name, or the name of another set or master, keeps OK and Apply quiet and says why; a command's refusal is said in the
//! dialog, which stays.
//!
//! The window command is `window.themeColors {edit?, close?}`.

use std::collections::HashSet;

use diacraft_engine::doc::Document;
use diacraft_engine::formatting::Rgb;
use diacraft_engine::theme::{
    MAX_SET_NAME_CHARS, ThemePick, ThemeSlot, check_set_name, evaluate_picks, find_custom_set, name_taken, selection_of, set_of_page,
};
use diacraft_engine::{EngineError, Result};
use egui::{Align2, Context, CornerRadius, Id, Key, Modifiers, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::ribbon::controls::Cx;
use crate::ribbon::palette::{Chosen, WIDTH as PALETTE_WIDTH, chooser};
use crate::theme::{self, Tokens, size};
use crate::widgets::{self, paint_button_bg};

/// A colour of a set, as the dialog holds it: the theme slot it starts from, the word `theme.colors_new` takes it by and its caption.
struct Slot {
    slot: ThemeSlot,
    word: &'static str,
    label: &'static str,
    /// The colour used where the page's theme cannot say.
    otherwise: Rgb,
}

/// The nine colours in the dialog's order: the accents, Dark, Light and Background.
const SLOTS: [Slot; 9] = [
    Slot { slot: ThemeSlot::Accent(1), word: "accent1", label: "Accent 1", otherwise: Rgb(0x80, 0x80, 0x80) },
    Slot { slot: ThemeSlot::Accent(2), word: "accent2", label: "Accent 2", otherwise: Rgb(0x80, 0x80, 0x80) },
    Slot { slot: ThemeSlot::Accent(3), word: "accent3", label: "Accent 3", otherwise: Rgb(0x80, 0x80, 0x80) },
    Slot { slot: ThemeSlot::Accent(4), word: "accent4", label: "Accent 4", otherwise: Rgb(0x80, 0x80, 0x80) },
    Slot { slot: ThemeSlot::Accent(5), word: "accent5", label: "Accent 5", otherwise: Rgb(0x80, 0x80, 0x80) },
    Slot { slot: ThemeSlot::Accent(6), word: "accent6", label: "Accent 6", otherwise: Rgb(0x80, 0x80, 0x80) },
    Slot { slot: ThemeSlot::Dark, word: "dark", label: "Dark", otherwise: Rgb(0x00, 0x00, 0x00) },
    Slot { slot: ThemeSlot::Light, word: "light", label: "Light", otherwise: Rgb(0xFF, 0xFF, 0xFF) },
    Slot { slot: ThemeSlot::Background, word: "background", label: "Background", otherwise: Rgb(0xFF, 0xFF, 0xFF) },
];

/// The places of Dark, Light and Background among [`SLOTS`].
const DARK: usize = 6;
const LIGHT: usize = 7;
const BACKGROUND: usize = 8;

/// What the proposed names start with (DiaCraft's own words).
const PROPOSED: &str = "Custom Colors";

/// The height of a colour row, the width of its button and of its caption.
const ROW_H: f32 = 26.0;
const BUTTON: egui::Vec2 = vec2(56.0, 22.0);
const CAPTION_W: f32 = 84.0;
/// The size of the preview.
const PREVIEW: egui::Vec2 = vec2(232.0, 176.0);
/// The least width of the dialog at which the preview stands beside the colours, in points.
const TWO_COLUMNS_FROM: f32 = 420.0;

/// The New Theme Colors or Edit Theme Colors dialog while it is open.
#[derive(Clone, Debug)]
pub struct ThemeColoursDialog {
    /// The page the set is given to.
    page: u32,
    /// Whether it was opened to edit a set: it decides the title.
    editing: bool,
    /// The set the dialog changes: the one Edit opened, or the one the first Apply made; `None` while a new set has not been made.
    set: Option<String>,
    name: String,
    /// The nine colours, in the order of [`SLOTS`].
    colours: [Rgb; 9],
    /// What the engine said when Apply or OK failed.
    error: Option<String>,
    /// The Name box takes the keyboard in the next frame.
    focus_name: bool,
}

impl ThemeColoursDialog {
    fn title(&self) -> &'static str {
        if self.editing { "Edit Theme Colors" } else { "New Theme Colors" }
    }

    /// The `colors` object of the commands.
    fn colors_param(&self) -> Value {
        Value::Object(SLOTS.iter().zip(self.colours).map(|(s, c)| (s.word.to_owned(), json!(c.hex()))).collect::<Map<_, _>>())
    }
}

/// What a press in the dialog chose, taken after the card is drawn.
#[derive(Default)]
struct Press {
    apply: bool,
    ok: bool,
    cancel: bool,
    /// The slot whose More Colors... was pressed.
    more: Option<usize>,
}

fn bad(cmd: &str, msg: impl Into<String>) -> EngineError {
    EngineError::BadParams { cmd: cmd.to_owned(), msg: msg.into() }
}

/// The place of the slot a Colors dialog target names (`theme_accent1` to `theme_background`).
pub(crate) fn slot_of_target(target: &str) -> Option<(usize, &'static str)> {
    const TARGETS: [&str; 9] = [
        "theme_accent1",
        "theme_accent2",
        "theme_accent3",
        "theme_accent4",
        "theme_accent5",
        "theme_accent6",
        "theme_dark",
        "theme_light",
        "theme_background",
    ];
    TARGETS.iter().enumerate().find(|(_, word)| **word == target).map(|(i, word)| (i, *word))
}

/// "Custom Colors" and the least number from 1 that no master of the drawing is called by, whatever the letter case.
fn proposed_name(doc: &Document) -> String {
    let taken: HashSet<String> = doc.masters.iter().flat_map(|m| [&m.name, &m.name_u].into_iter().flatten().map(|n| n.to_lowercase())).collect();
    // One name for each name taken is not free, and one more is.
    let most = taken.len().saturating_add(1);
    (1..=most)
        .map(|n| format!("{PROPOSED} {n}"))
        .find(|candidate| !taken.contains(&candidate.to_lowercase()))
        .unwrap_or_else(|| format!("{PROPOSED} {}", most.saturating_add(1)))
}

impl DiacraftApp {
    /// The dialog for the window state and tests: `null` when it is closed.
    pub(crate) fn theme_colours_state(&self) -> Value {
        let Some(d) = &self.ui.theme_colours else { return Value::Null };
        let colours: Map<String, Value> = SLOTS.iter().zip(d.colours).map(|(s, c)| (s.word.to_owned(), json!(c.hex()))).collect();
        json!({
            "title": d.title(),
            "name": d.name,
            "set": d.set,
            "colors": colours,
            "why": self.theme_colours_refusal(d),
            "error": d.error,
        })
    }

    /// Why Apply and OK are quiet now: the name is none a set may have, or another set or master has it.
    fn theme_colours_refusal(&self, d: &ThemeColoursDialog) -> Option<String> {
        // A name left as the set has it is not asked about again: the colours of a set from a file with a name no new set may have can still be changed.
        if d.set.as_deref() == Some(d.name.as_str()) {
            return None;
        }
        if let Err(why) = check_set_name(&d.name) {
            return Some(why);
        }
        let doc = self.session.document()?;
        let own = d.set.as_deref().and_then(|name| find_custom_set(doc, name)).map(|set| set.master);
        name_taken(doc, &d.name, own).then(|| format!("the drawing already has a set or a master called `{}`", diacraft_engine::shown(&d.name, 64)))
    }

    /// Whether New Theme Colors can open now: a drawing is open and the page on view has a theme, because the dialog starts from its colours and gives it the set.
    pub(crate) fn theme_colours_enabled(&self) -> std::result::Result<(), String> {
        if self.session.document().is_none() {
            return Err("no document open".to_owned());
        }
        self.variant_refusal().map_or(Ok(()), Err)
    }

    /// Opens the dialog on the set called `edit`, or on a new one for the page on view (`window.themeColors`). One that is open stays as it is.
    pub(crate) fn open_theme_colours(&mut self, edit: Option<&str>) -> Result<()> {
        const ID: &str = "window.themeColors";
        if self.ui.theme_colours.is_some() {
            return Ok(());
        }
        let page = self.current_page().ok_or_else(|| bad(ID, "no document open"))?;
        let doc = self.session.document().ok_or_else(|| bad(ID, "no document open"))?;
        let dialog = match edit {
            Some(name) => {
                let set = find_custom_set(doc, name).ok_or_else(|| {
                    bad(ID, format!("the drawing has no theme colors called `{}` (see theme.list)", diacraft_engine::shown(name, 64)))
                })?;
                let c = set.colours;
                let [a1, a2, a3, a4, a5, a6] = c.accents;
                let colours = [a1, a2, a3, a4, a5, a6, c.dark, c.light, c.background].map(|v| Rgb(v.r, v.g, v.b));
                ThemeColoursDialog { page, editing: true, set: Some(set.name.clone()), name: set.name, colours, error: None, focus_name: true }
            }
            None => {
                let picks: Vec<ThemePick> = SLOTS.iter().map(|s| ThemePick { slot: s.slot, tint: 0 }).collect();
                // A page that has a theme answers all nine; a colour that cannot be worked out starts from its own fallback.
                let found = evaluate_picks(doc, page, &picks).unwrap_or_default();
                let mut colours = [Rgb(0, 0, 0); 9];
                for (i, (slot, held)) in SLOTS.iter().zip(&mut colours).enumerate() {
                    *held = found.get(i).copied().flatten().unwrap_or(slot.otherwise);
                }
                ThemeColoursDialog { page, editing: false, set: None, name: proposed_name(doc), colours, error: None, focus_name: true }
            }
        };
        self.ui.theme_colours = Some(dialog);
        Ok(())
    }

    /// Closes the dialog, and the Colors dialog and palette over it.
    pub(crate) fn close_theme_colours(&mut self) {
        self.ui.theme_colours = None;
        if self.colors_dialog_is_for_theme_colours() {
            self.close_colors_dialog();
        }
    }

    /// The colour the slot holds, while the dialog is open.
    pub(crate) fn theme_colour(&self, slot: usize) -> Option<Rgb> {
        self.ui.theme_colours.as_ref().and_then(|d| d.colours.get(slot).copied())
    }

    /// Gives the slot a colour picked in the palette or the Colors dialog.
    pub(crate) fn set_theme_colour(&mut self, slot: usize, colour: Rgb) {
        if let Some(d) = self.ui.theme_colours.as_mut()
            && let Some(held) = d.colours.get_mut(slot)
        {
            *held = colour;
            d.error = None;
        }
    }

    /// Apply: the set is made or changed, and given to the page. → whether it succeeded. A refusal stays in the dialog, in words.
    fn apply_theme_colours(&mut self) -> bool {
        let Some(d) = self.ui.theme_colours.clone() else { return false };
        if self.theme_colours_refusal(&d).is_some() {
            return false;
        }
        let (colors, page, name) = (d.colors_param(), d.page, d.name.clone());
        let result = match &d.set {
            None => self.execute("theme.colors_new", &json!({"name": name, "colors": colors, "page": page})),
            Some(old) => {
                let mut edit = Map::new();
                edit.insert("name".to_owned(), json!(old));
                edit.insert("colors".to_owned(), colors);
                if *old != name {
                    edit.insert("new_name".to_owned(), json!(name));
                }
                // A page that has a theme and does not hold this set takes it (a page with none cannot hold a set of its own).
                let give = self.session.document().is_some_and(|doc| {
                    selection_of(doc, page).is_some_and(|s| s.is_themed()) && set_of_page(doc, page).is_none_or(|held| held.name != *old)
                });
                if give {
                    let steps = json!([
                        {"command": "theme.colors_edit", "params": edit},
                        {"command": "theme.color_set", "params": {"set": format!("{}{name}", diacraft_engine::theme::CUSTOM_PREFIX), "page": page}},
                    ]);
                    self.execute("command.batch", &json!({"commands": steps, "label": "Edit Theme Colors"}))
                } else {
                    self.execute("theme.colors_edit", &Value::Object(edit))
                }
            }
        };
        let said = result.err().map(|e| e.to_string());
        let ok = said.is_none();
        if let Some(d) = self.ui.theme_colours.as_mut() {
            if ok {
                d.set = Some(name);
            }
            d.error = said;
        }
        ok
    }

    pub(crate) fn theme_colours_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.theme_colours.clone() else { return };
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(260.0, 520.0);
        // The title, the Name box, the words and the buttons stay in view in a short window, and the colours scroll between them.
        let content_h = (screen.height() - 230.0).clamp(80.0, 420.0);
        // A palette or the Colors dialog over this one takes Escape and Enter first.
        let popup_open = egui::Popup::is_any_open(ctx);
        let on_top = self.ui.colors_dialog.is_none() && !popup_open;
        let mut pressed = Press::default();
        // Enter is OK while no control has the keyboard (the Name box gives it up with the same key, below).
        if on_top && ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            pressed.ok = true;
        }
        let modal = egui::Modal::new(Id::unique("theme_colours_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new(dialog.title()).font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            ui.label(RichText::new("General").font(theme::font(size::LABEL)).color(t.text_dim));
            ui.horizontal(|ui| {
                ui.label(RichText::new("Name").font(theme::font(size::LABEL)).color(t.text));
                let box_ = ui.add(
                    egui::TextEdit::singleline(&mut dialog.name)
                        .desired_width((width - 70.0).max(120.0))
                        .char_limit(MAX_SET_NAME_CHARS)
                        .font(theme::font(size::LABEL)),
                );
                box_.widget_info(|| egui::WidgetInfo {
                    current_text_value: Some(dialog.name.clone()),
                    ..egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Name")
                });
                if std::mem::take(&mut dialog.focus_name) {
                    box_.request_focus();
                }
                if box_.changed() {
                    dialog.error = None;
                }
                if on_top && box_.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    pressed.ok = true;
                }
                self.note("themecolors.name", box_.rect, true);
            });
            ui.add_space(6.0);
            ui.label(RichText::new("Theme colors").font(theme::font(size::LABEL)).color(t.text_dim));
            egui::ScrollArea::vertical().id_salt("theme_colours_content").max_height(content_h).auto_shrink([false, true]).show(ui, |ui| {
                if ui.available_width() >= TWO_COLUMNS_FROM {
                    ui.horizontal_top(|ui| {
                        ui.vertical(|ui| self.colour_buttons(ui, t, &mut dialog, &mut pressed));
                        ui.add_space(18.0);
                        ui.vertical(|ui| self.preview_column(ui, t, &dialog));
                    });
                } else {
                    self.colour_buttons(ui, t, &mut dialog, &mut pressed);
                    ui.add_space(8.0);
                    self.preview_column(ui, t, &dialog);
                }
            });
            let why = self.theme_colours_refusal(&dialog);
            if let Some(error) = &dialog.error {
                ui.add_space(4.0);
                let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                self.note("themecolors.error", said.rect, true);
            } else if let Some(why) = &why {
                ui.add_space(4.0);
                let said = ui.add(egui::Label::new(RichText::new(why).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                self.note("themecolors.why", said.rect, true);
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::widgets::dialog_help(ui, "theme_colours", None);
                for (label, key, enabled) in
                    [("Apply", "themecolors.apply", why.is_none()), ("OK", "themecolors.ok", why.is_none()), ("Cancel", "themecolors.cancel", true)]
                {
                    let button =
                        ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    self.note(key, button.rect, enabled);
                    if button.clicked() {
                        match label {
                            "Apply" => pressed.apply = true,
                            "OK" => pressed.ok = true,
                            _ => pressed.cancel = true,
                        }
                    }
                    if let Some(why) = &why
                        && !enabled
                    {
                        button.disabled_screen_tip(why.clone());
                    }
                }
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        if on_top && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            pressed.cancel = true;
        }
        if self.ui.theme_colours.is_none() {
            return;
        }
        // What is done below, and a colour picked above after its swatch was painted, shows in the next frame. Nothing else asks for one: the window settles while the dialog waits.
        let changed = pressed.apply
            || pressed.ok
            || pressed.cancel
            || pressed.more.is_some()
            || self.ui.theme_colours.as_ref().is_some_and(|held| held.colours != dialog.colours);
        self.ui.theme_colours = Some(dialog);
        if let Some(word) = pressed.more.and_then(|slot| SLOTS.get(slot)).map(|s| s.word)
            && let Err(e) = self.execute("window.colorsDialog", &json!({ "target": format!("theme_{word}") }))
        {
            self.set_notice(&e.to_string());
        }
        if pressed.cancel {
            self.close_theme_colours();
        } else if pressed.ok {
            if self.apply_theme_colours() {
                self.close_theme_colours();
            }
        } else if pressed.apply {
            self.apply_theme_colours();
        }
        if changed {
            ctx.request_repaint();
        }
    }

    /// The nine colour buttons, one a row, each with its caption.
    fn colour_buttons(&mut self, ui: &mut Ui, t: Tokens, dialog: &mut ThemeColoursDialog, pressed: &mut Press) {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (at, slot) in SLOTS.iter().enumerate() {
            let Some(colour) = dialog.colours.get(at).copied() else { continue };
            ui.horizontal(|ui| {
                ui.set_height(ROW_H);
                let (caption, _) = ui.allocate_exact_size(vec2(CAPTION_W, ROW_H), Sense::hover());
                ui.painter().text(pos2(caption.left(), caption.center().y), Align2::LEFT_CENTER, slot.label, theme::font(size::LABEL), t.text);
                let (rect, resp) = ui.allocate_exact_size(BUTTON, Sense::click());
                widgets::name_button(&resp, true, &format!("{} color", slot.label));
                paint_button_bg(ui, rect, &resp, true, false, &t, 3);
                let swatch = Rect::from_min_max(rect.min + vec2(4.0, 4.0), pos2(rect.right() - 16.0, rect.bottom() - 4.0));
                ui.painter().rect_filled(swatch, CornerRadius::same(2), theme::document_colour(colour.0, colour.1, colour.2));
                ui.painter().rect_stroke(swatch, CornerRadius::same(2), Stroke::new(1.0, t.input_border), StrokeKind::Inside);
                crate::icons::chevron(ui.painter(), pos2(rect.right() - 8.0, rect.center().y), 2.5, t.text);
                self.note(format!("themecolors.{}", slot.word), rect, true);
                let resp = resp.screen_tip(format!("{} ({})", slot.label, colour.hex()));
                let key = format!("themecolors.{}", slot.word);
                let cx = Cx { t, tab: "dialog" };
                egui::Popup::menu(&resp).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                    ui.set_width(PALETTE_WIDTH);
                    let room = (ui.ctx().content_rect().height() - 24.0).max(112.0);
                    egui::ScrollArea::vertical().max_height(room).auto_shrink([true, true]).show(ui, |ui| {
                        match chooser(self, ui, cx, &key, colour) {
                            Some(Chosen::Colour(picked)) => {
                                if let Some(held) = dialog.colours.get_mut(at) {
                                    *held = picked;
                                }
                                dialog.error = None;
                                ui.close();
                            }
                            Some(Chosen::More) => {
                                pressed.more = Some(at);
                                ui.close();
                            }
                            None => {}
                        }
                    });
                });
            });
        }
    }

    /// The caption and the preview: two shapes, a connector, a line of text and the six accents on the Background, in the nine colours.
    fn preview_column(&mut self, ui: &mut Ui, t: Tokens, dialog: &ThemeColoursDialog) {
        ui.label(RichText::new("Preview").font(theme::font(size::LABEL)).color(t.text_dim));
        let wide = ui.available_width().min(PREVIEW.x);
        let (rect, _) = ui.allocate_exact_size(vec2(wide, PREVIEW.y), Sense::hover());
        paint_preview(ui.painter(), rect, t, &dialog.colours);
        self.note("themecolors.preview", rect, true);
    }
}

/// The sample drawn in `rect`: the Background, a line of text in Dark, a box in Accent 1 and an ellipse in Accent 2 with their words in Light, a connector in Dark between them, and the six
/// accents along the bottom.
fn paint_preview(painter: &egui::Painter, rect: Rect, t: Tokens, colours: &[Rgb; 9]) {
    let paint = |at: usize| {
        let Rgb(r, g, b) = colours.get(at).copied().unwrap_or(Rgb(0x80, 0x80, 0x80));
        theme::document_colour(r, g, b)
    };
    let (dark, light) = (paint(DARK), paint(LIGHT));
    let painter = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    painter.rect(rect, CornerRadius::same(3), paint(BACKGROUND), Stroke::new(1.0, t.input_border), StrokeKind::Inside);
    let at = |fx: f32, fy: f32| pos2(rect.left() + rect.width() * fx, rect.top() + rect.height() * fy);
    painter.text(at(0.06, 0.05), Align2::LEFT_TOP, "Sample text", theme::font(size::TAB), dark);
    let box_ = Rect::from_min_max(at(0.08, 0.24), at(0.46, 0.50));
    painter.rect(box_, CornerRadius::same(3), paint(0), Stroke::new(1.0, dark), StrokeKind::Inside);
    painter.text(box_.center(), Align2::CENTER_CENTER, "Aa", theme::font(size::TAB), light);
    let oval = Rect::from_min_max(at(0.56, 0.54), at(0.92, 0.78));
    painter.add(egui::Shape::ellipse_filled(oval.center(), oval.size() / 2.0, paint(1)));
    painter.add(egui::Shape::ellipse_stroke(oval.center(), oval.size() / 2.0, Stroke::new(1.0, dark)));
    painter.text(oval.center(), Align2::CENTER_CENTER, "Aa", theme::font(size::TAB), light);
    // The connector: out of the box to the right, down, and into the ellipse.
    let (from, turn, to) = (pos2(box_.right(), box_.center().y), pos2(oval.center().x, box_.center().y), pos2(oval.center().x, oval.top()));
    let line = Stroke::new(1.5, dark);
    painter.line_segment([from, turn], line);
    painter.line_segment([turn, to], line);
    painter.add(egui::Shape::convex_polygon(vec![to, to + vec2(-4.0, -7.0), to + vec2(4.0, -7.0)], dark, Stroke::NONE));
    for n in 0..6 {
        let chip = Rect::from_min_max(at(0.06 + 0.15 * n as f32, 0.84), at(0.06 + 0.15 * n as f32 + 0.12, 0.95));
        painter.rect(chip, CornerRadius::same(2), paint(n), Stroke::new(1.0, t.input_border), StrokeKind::Inside);
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn the_targets_of_the_colors_dialog_name_the_nine_slots_in_order() {
        for (at, slot) in SLOTS.iter().enumerate() {
            let target = format!("theme_{}", slot.word);
            assert_eq!(slot_of_target(&target).map(|(i, _)| i), Some(at), "{target}");
        }
        assert_eq!(slot_of_target("accent1"), None);
        assert_eq!(slot_of_target("theme_accent7"), None);
    }

    #[test]
    fn the_places_of_dark_light_and_background_are_theirs() {
        assert_eq!((SLOTS[DARK].word, SLOTS[LIGHT].word, SLOTS[BACKGROUND].word), ("dark", "light", "background"));
    }
}
