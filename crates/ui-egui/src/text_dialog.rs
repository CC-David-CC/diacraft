//! The Text dialog ("F11 or the group's launcher opens the Text dialog for further settings"; `FontDialog` and `ParagraphDialog`).
//!
//! Six tabs, in the order:
//! - **Font**: the face, the size (typed, or chosen from the census's list of 6 to 60 points), bold, italic, underline, strikethrough, Case, Position,
//!   the colour, Language and Transparency;
//! - **Character**: Scale (typed, or from the list 200% to 33%) and Spacing Normal, Expanded or Condensed by an amount in points;
//! - **Paragraph**: the horizontal alignment, the indents Before text, After text and First line, and the spacing Before, After and Line;
//! - **Text Block**: the vertical alignment and the four margins; the text background is drawn quiet with its name, as no command sets it;
//! - **Tabs**: the stops of the whole text with their alignment, Add, Modify, Remove and Remove All, and the distance between the default stops. The list opens as the
//!   first shape's (a selected group's own stops), and OK sends **the slot change** (`tabs_slots {from, to}`): the list the dialog opened with and the list at
//!   OK, and each shape takes the stops of each slot that changed and keeps its own in the others (the slot law of (c)); the same list
//!   writes nothing. Remove All asked of shapes whose stops differ, on a list that opened empty, still gives every shape the list (`tabs`). **A selected group is one shape**,
//!   so it is never mixed: the list is the group's own stops (`text.settings` reads them from the group, not its first member), and the slot change goes to the group and
//!   every shape inside it;
//! - **Bullets**: None and the seven marks of the table, the bullet's characters, its size and where the text after it starts, greyed while None is chosen.
//!
//! **The dialog works on a draft and applies on OK** (ours, as Page Setup does): what was changed goes in **one `text.format`** (the window's `format.text`), so
//! one undo step, and nothing for what was left alone or set back to what it was. Cancel and Escape write nothing. **With a text box open the dialog formats the
//! characters selected in it**: `format.text` sends what was typed, formats the range and opens the box again with the same selection. What a
//! control shows is what the selection has, read when the dialog opens (a style that some of the shapes or characters have is half pressed, a value
//! they differ in is blank). The values `shape.formatting` does not give are read by `text.settings` (`diacraft_engine::formatting::text_settings`).
//!
//! **Units** (ours): the indents, the tab stops, the default stop distance and the text position after a bullet are lengths on paper, shown in millimetres
//! on a page whose rulers are metric and in inches on any other (the census's metric drawing showed 0 mm and 15 mm); the spacing, the margins and an
//! exact line height in points; a scale, a transparency, a line spacing and a bullet size in percent. Any unit may be typed.

use diacraft_engine::formatting::{BulletSize, LineSpacing, MAX_TAB_STOPS, Position, Rgb, TabAlign, TabSlots, TabStop, TextSettings, text_settings};
use diacraft_engine::undo_label;
use diacraft_sort::SharedSort as _;
use diacraft_units::Unit;
use egui::{Context, Id, Key, Modifiers, RichText, Sense, Stroke, StrokeKind, Ui, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::format::{MAX_LOOKED_AT, Mix, Pressed};
use crate::help::ScreenTips as _;
use crate::language_list::{LanguageBox, language_box};
use crate::measure::{length_text, number_text, parse_length};
use crate::ribbon::pickers::palette_colours;
use crate::ribbon::spec::Press;
use crate::theme::{self, Tokens, size};

/// The Size list of the Font tab, in points.
pub const SIZE_LIST: [u32; 14] = [6, 8, 9, 10, 11, 12, 14, 16, 18, 24, 30, 36, 48, 60];
/// The Scale list of the Character tab, in percent.
pub const SCALE_LIST: [u32; 8] = [200, 150, 100, 90, 80, 66, 50, 33];
/// The Case choices: the word `text.format` takes and the caption.
const CASES: [(&str, &str); 4] = [("normal", "Normal"), ("all_caps", "All Caps"), ("initial_caps", "Initial Caps"), ("small_caps", "Small Caps")];
/// The Position choices.
const POSITIONS: [(Position, &str); 3] = [(Position::Normal, "Normal"), (Position::Superscript, "Superscript"), (Position::Subscript, "Subscript")];
/// The bullet styles: the number of `Bullet` and the name a screen reader says, after the Home tab's Bullets menu's captions
/// with "bullet" added, as the boxes show only the mark.
const BULLETS: [(u8, &str); 8] = [
    (0, "No bullet"),
    (1, "Round bullet"),
    (2, "Circle bullet"),
    (3, "Square bullet"),
    (4, "Hollow square bullet"),
    (5, "Diamond bullet"),
    (6, "Arrow bullet"),
    (7, "Check mark bullet"),
];
/// The most characters a box of the dialog takes.
const BOX_CHARS: usize = 64;

/// The tabs of the dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextTab {
    Font,
    Character,
    Paragraph,
    TextBlock,
    Tabs,
    Bullets,
}

impl TextTab {
    pub const ALL: [TextTab; 6] = [TextTab::Font, TextTab::Character, TextTab::Paragraph, TextTab::TextBlock, TextTab::Tabs, TextTab::Bullets];

    pub const fn name(self) -> &'static str {
        match self {
            TextTab::Font => "Font",
            TextTab::Character => "Character",
            TextTab::Paragraph => "Paragraph",
            TextTab::TextBlock => "Text Block",
            TextTab::Tabs => "Tabs",
            TextTab::Bullets => "Bullets",
        }
    }

    pub fn from_name(name: &str) -> Option<TextTab> {
        TextTab::ALL.into_iter().find(|t| t.name().eq_ignore_ascii_case(name.trim()))
    }
}

/// The Character tab's Spacing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spacing {
    Normal,
    Expanded,
    Condensed,
}

impl Spacing {
    fn of(points: f64) -> Spacing {
        if points > 0.0 {
            Spacing::Expanded
        } else if points < 0.0 {
            Spacing::Condensed
        } else {
            Spacing::Normal
        }
    }
}

/// What the selection has, read when the dialog opens: what each control starts from. `None` is a value the shapes differ in (shown blank).
#[derive(Clone, Debug)]
struct Start {
    font: Option<String>,
    size: Option<f64>,
    colour: Option<Rgb>,
    bold: Pressed,
    italic: Pressed,
    underline: Pressed,
    strike: Pressed,
    align: Option<&'static str>,
    valign: Option<&'static str>,
    case: Option<&'static str>,
    position: Option<Position>,
    language: Option<String>,
    transparency: Option<f64>,
    scale: Option<f64>,
    spacing: Option<f64>,
    ind_left: Option<f64>,
    ind_right: Option<f64>,
    ind_first: Option<f64>,
    space_before: Option<f64>,
    space_after: Option<f64>,
    line: Option<LineSpacing>,
    margins: [Option<f64>; 4],
    /// The shapes read have different tab stops: the list opens on the first shape's (`tabs_first`).
    tabs_differ: bool,
    /// The stops of the first shape read, the first selected, DiaCraft's primary: the list the dialog opens with, which OK sends the change from (`tabs_params`).
    tabs_first: Vec<TabStop>,
    default_tab: Option<f64>,
    bullet: Option<u8>,
    bullet_chars: Option<String>,
    bullet_size: Option<BulletSize>,
    text_position: Option<f64>,
}

/// What the person changed: `None` is left alone. Boxes hold the text typed, read on OK.
#[derive(Clone, Debug, Default)]
struct Draft {
    font: Option<String>,
    size: Option<String>,
    colour: Option<String>,
    bold: Option<bool>,
    italic: Option<bool>,
    underline: Option<bool>,
    strike: Option<bool>,
    align: Option<&'static str>,
    valign: Option<&'static str>,
    case: Option<&'static str>,
    position: Option<Position>,
    language: Option<String>,
    transparency: Option<String>,
    scale: Option<String>,
    spacing: Option<Spacing>,
    spacing_by: Option<String>,
    ind_left: Option<String>,
    ind_right: Option<String>,
    ind_first: Option<String>,
    space_before: Option<String>,
    space_after: Option<String>,
    line: Option<String>,
    margins: [Option<String>; 4],
    tabs: Option<Vec<TabStop>>,
    /// Whether Remove All was pressed.
    tabs_removed_all: bool,
    default_tab: Option<String>,
    bullet: Option<u8>,
    bullet_chars: Option<String>,
    bullet_size: Option<String>,
    text_position: Option<String>,
}

/// The Tabs tab's own boxes: the place typed, the alignment chosen for it and the stop selected in the list.
#[derive(Clone, Debug)]
struct TabsBox {
    position: String,
    align: TabAlign,
    selected: Option<usize>,
    /// Whether the person changed the position box since the stop was selected: a change of alignment alone keeps the stored position.
    position_changed: bool,
}

/// The Text dialog while it is open.
pub struct TextDialog {
    pub(crate) tab: TextTab,
    start: Start,
    draft: Draft,
    filter: String,
    language_filter: String,
    /// Every language a person may pick: the tag and its English name, by name.
    languages: Vec<(String, String)>,
    /// The unit the paper lengths are shown in.
    unit: Unit,
    stops: TabsBox,
    error: Option<String>,
}

/// How a tri-state style shows and what a press makes of it: half pressed (the shapes differ) goes on, on goes off, off goes on.
fn next(state: Pressed) -> bool {
    state != Pressed::On
}

/// The one value every shape's settings agree on, or `None`.
fn agree<T: PartialEq>(all: &[TextSettings], f: impl Fn(&TextSettings) -> T) -> Option<T> {
    let mut values = all.iter().map(f);
    let first = values.next()?;
    values.all(|v| v == first).then_some(first)
}

/// The unit the dialog shows a length on paper in: millimetres on a page whose rulers are metric, inches on any other.
fn paper_unit(ruler: Unit) -> Unit {
    if matches!(ruler, Unit::Millimetre | Unit::Centimetre | Unit::Metre | Unit::Kilometre) { Unit::Millimetre } else { Unit::Inch }
}

/// A percentage as a box shows it: `120%`.
fn percent_text(n: f64) -> String {
    format!("{}%", number_text(n))
}

/// Points as a box shows them: `4 pt`.
fn points_text(points: f64) -> String {
    length_text(points / 72.0, Unit::Point)
}

/// A number typed as a percentage (`80`, `80%`, ` 80 % `). Words for anything else.
fn parse_percent(text: &str, what: &str) -> Result<f64, String> {
    let number = text.trim().trim_end_matches('%').trim();
    number.parse::<f64>().ok().filter(|n| n.is_finite()).ok_or_else(|| format!("{what} is a number of percent, like 80%."))
}

/// A length typed in points (a number with no unit is points; any unit may be typed), in points.
fn parse_points(text: &str, what: &str) -> Result<f64, String> {
    parse_length(text, Unit::Point).map(|inches| inches * 72.0).map_err(|words| format!("{what}: {words}"))
}

/// A length on paper typed in `unit` (a number with no unit is in it), in inches.
fn parse_paper(text: &str, unit: Unit, what: &str) -> Result<f64, String> {
    parse_length(text, unit).map_err(|words| format!("{what}: {words}"))
}

/// A share or a size typed as `80%` or `14 pt`: a percentage when it ends with `%`, else a length in points.
fn parse_share_or_points(text: &str, what: &str) -> Result<(bool, f64), String> {
    if text.trim().ends_with('%') { parse_percent(text, what).map(|n| (true, n)) } else { parse_points(text, what).map(|n| (false, n)) }
}

fn same(a: f64, b: Option<f64>) -> bool {
    b.is_some_and(|b| (a - b).abs() < 1.0e-9)
}

impl DiacraftApp {
    /// Whether the Text dialog is open, and on which tab.
    pub fn text_dialog_tab(&self) -> Option<&'static str> {
        self.ui.text_dialog.as_ref().map(|d| d.tab.name())
    }

    /// Opens the Text dialog on `tab`; one that is open changes tab.
    pub(crate) fn open_text_dialog(&mut self, tab: TextTab) -> diacraft_engine::Result<()> {
        if let Some(dialog) = self.ui.text_dialog.as_mut() {
            dialog.tab = tab;
            return Ok(());
        }
        self.command_enabled("format.text")
            .map_err(|reason| diacraft_engine::EngineError::Disabled { cmd: "window.textDialog".to_owned(), reason })?;
        self.refresh_format_view();
        let rgb = match self.text_colour_mix() {
            Mix::One(c) => Some(c),
            _ => None,
        };
        let font = match self.font_mix() {
            Mix::One(f) => f,
            _ => None,
        };
        let size = match self.size_mix() {
            Mix::One(t) => Some(t as f64 / 1000.0),
            _ => None,
        };
        let one = |p: Press| self.press_state(p);
        let pressed_one = |list: &[(Press, &'static str)]| list.iter().find(|(p, _)| self.press_state(*p) == Pressed::On).map(|(_, w)| *w);
        let align = pressed_one(&[
            (Press::Left, "left"),
            (Press::Center, "center"),
            (Press::Right, "right"),
            (Press::Justify, "justify"),
            (Press::Distributed, "distributed"),
        ]);
        let valign = pressed_one(&[(Press::Top, "top"), (Press::Middle, "middle"), (Press::Bottom, "bottom")]);
        let case = match (self.press_state(Press::AllCaps), self.press_state(Press::SmallCaps)) {
            (Pressed::On, _) => Some("all_caps"),
            (_, Pressed::On) => Some("small_caps"),
            (Pressed::Off, Pressed::Off) => self.case_of_view(),
            _ => None,
        };
        let mut start = Start {
            font,
            size,
            colour: rgb,
            bold: one(Press::Bold),
            italic: one(Press::Italic),
            underline: one(Press::Underline),
            strike: one(Press::Strike),
            align,
            valign,
            case,
            position: None,
            language: None,
            transparency: None,
            scale: None,
            spacing: None,
            ind_left: None,
            ind_right: None,
            ind_first: None,
            space_before: None,
            space_after: None,
            line: None,
            margins: [None; 4],
            tabs_differ: false,
            tabs_first: Vec::new(),
            default_tab: None,
            bullet: None,
            bullet_chars: None,
            bullet_size: None,
            text_position: None,
        };
        let mut unit = Unit::Inch;
        if let Some((page, ids, at)) = self.text_dialog_target() {
            if let Some(settings) = self.page_settings_now(page) {
                unit = paper_unit(settings.ruler_unit);
            }
            let doc = self
                .session
                .document()
                .ok_or_else(|| diacraft_engine::EngineError::Failed { cmd: "window.textDialog".to_owned(), msg: "no document open".to_owned() })?;
            let read = text_settings(doc, page, &ids, at).map_err(|problem| problem.into_engine("window.textDialog"))?;
            fill_start(&mut start, &read);
        }
        self.ui.text_dialog = Some(TextDialog {
            tab,
            start,
            draft: Draft::default(),
            filter: String::new(),
            language_filter: String::new(),
            languages: crate::language_list::languages(),
            unit,
            stops: TabsBox { position: String::new(), align: TabAlign::Left, selected: None, position_changed: false },
            error: None,
        });
        Ok(())
    }

    /// The case the shapes' first runs agree on, from the format view (Initial Caps has no button of its own).
    fn case_of_view(&self) -> Option<&'static str> {
        let view = self.format_view()?;
        let first = view.looks.first()?.case;
        view.looks.iter().all(|l| l.case == first).then(|| first.word())
    }

    /// The page, the shapes and the character the dialog reads its values from: the open text box's shape at the start of its selection, or the shapes selected.
    fn text_dialog_target(&mut self) -> Option<(u32, Vec<u32>, Option<usize>)> {
        if let Some(open) = self.open_text_selection() {
            return Some((open.page, vec![open.id], open.range.map(|(from, _)| from)));
        }
        let (page, mut ids) = self.selection_here()?;
        ids.truncate(MAX_LOOKED_AT);
        Some((page, ids, None))
    }

    pub(crate) fn close_text_dialog(&mut self) {
        self.ui.text_dialog = None;
    }

    /// The `format.text` parameters of what was changed. Words for a value that is not one the box takes.
    fn text_dialog_params(&self) -> Result<Map<String, Value>, String> {
        let Some(dialog) = &self.ui.text_dialog else { return Ok(Map::new()) };
        let (d, s, unit) = (&dialog.draft, &dialog.start, dialog.unit);
        let mut p = Map::new();
        for part in [font_params, character_params, paragraph_params, block_params, tabs_params, bullets_params] {
            part(d, s, unit, &mut p)?;
        }
        Ok(p)
    }

    fn apply_text_dialog(&mut self) {
        let params = match self.text_dialog_params() {
            Ok(p) => p,
            Err(words) => {
                if let Some(d) = self.ui.text_dialog.as_mut() {
                    d.error = Some(words);
                }
                return;
            }
        };
        if params.is_empty() {
            self.close_text_dialog();
            return;
        }
        let mut params = params;
        // The OK is named as the reference app names it, where it was read to: after a change on a tab it was not read for alone, the command keeps its own name.
        if params.keys().any(|key| !UNREAD_TAB_KEYS.contains(&key.as_str())) {
            params.insert("label".to_owned(), json!(undo_label::CHARACTER_PROPERTIES));
        }
        match self.execute("format.text", &Value::Object(params)) {
            Ok(_) => self.close_text_dialog(),
            Err(e) => {
                if let Some(d) = self.ui.text_dialog.as_mut() {
                    d.error = Some(e.to_string());
                }
            }
        }
    }

    pub(crate) fn text_dialog(&mut self, ctx: &Context, t: Tokens) {
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(280.0, 470.0);
        // The Font tab (the face, its list, the size, the styles, Case, Position, the whole palette, Language and Transparency) is about 560 points tall and the
        // card's frame about 130 more: it shows whole in a window of about 700 points or more. In a shorter window the tab scrolls, and the scroll bar is drawn (not
        // the one that shows only when the pointer is over it), so that nothing is hidden without a sign.
        let content_h = (screen.height() - 170.0).clamp(150.0, 520.0);
        let typing = ctx.text_edit_focused();
        // A list open in the dialog takes Escape for itself: read before the dialog is drawn, as egui closes the list in this frame.
        let list_open = egui::Popup::is_any_open(ctx);
        // The machine's faces are found on a thread of their own the first time they are wanted (`font_list.rs`).
        self.ui.format.fonts.start(ctx);
        let Some(mut dialog) = self.ui.text_dialog.take() else { return };
        // The face the shapes are drawn in is read again when the machine's faces come in while the dialog is open (the view's key holds whether they are in
        // hand), unless the person has chosen a face: the box names what is drawn, not what it named when the dialog opened.
        if dialog.draft.font.is_none()
            && let Mix::One(font) = self.font_mix()
        {
            dialog.start.font = font;
        }
        let (mut ok, mut cancel) = (false, false);
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let fonts = self.ui.format.fonts.families();
        let modal = egui::Modal::new(Id::unique("text_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Text").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for tab in TextTab::ALL {
                    let r =
                        ui.add(egui::Button::selectable(dialog.tab == tab, RichText::new(tab.name()).font(theme::font(size::LABEL)).color(t.text)));
                    seen.push((format!("textdialog.tab.{}", tab.name()), r.rect, true));
                    if r.clicked() {
                        dialog.tab = tab;
                    }
                }
            });
            ui.add_space(6.0);
            ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
            let content = egui::ScrollArea::vertical()
                .id_salt("text_dialog_content")
                .min_scrolled_height(content_h)
                .max_height(content_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(width - 14.0);
                    match dialog.tab {
                        TextTab::Font => font_tab(ui, &t, &mut dialog, fonts.as_deref().map(Vec::as_slice), &mut seen),
                        TextTab::Character => character_tab(ui, &t, &mut dialog, &mut seen),
                        TextTab::Paragraph => paragraph_tab(ui, &t, &mut dialog, &mut seen),
                        TextTab::TextBlock => block_tab(ui, &t, &mut dialog, &mut seen),
                        TextTab::Tabs => tabs_tab(ui, &t, &mut dialog, &mut seen),
                        TextTab::Bullets => bullets_tab(ui, &t, &mut dialog, &mut seen),
                    }
                });
            seen.push(("textdialog.content".to_owned(), content.inner_rect, true));
            ui.add_space(6.0);
            if let Some(error) = &dialog.error {
                ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                ui.add_space(4.0);
            }
            ui.horizontal(|ui| {
                crate::widgets::dialog_help(ui, "text", Some(dialog.tab.name()));
                for (label, key, primary) in [("OK", "textdialog.ok", true), ("Cancel", "textdialog.cancel", false)] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        if primary { ok = true } else { cancel = true }
                    }
                }
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !list_open && !egui::Popup::is_any_open(ctx) {
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                cancel = true;
            }
            if !typing && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
                ok = true;
            }
        }
        self.ui.text_dialog = Some(dialog);
        if cancel {
            self.close_text_dialog();
        } else if ok {
            self.apply_text_dialog();
        }
    }
}

/// The keys the Font tab and the Paragraph tab write: an OK that changes only these keeps `text.format`'s own name, for the reference's was not read for those two tabs (census question
const UNREAD_TAB_KEYS: [&str; 19] = [
    "font",
    "size",
    "color",
    "bold",
    "italic",
    "underline",
    "strike",
    "case",
    "position",
    "language",
    "transparency",
    "align",
    "ind_left",
    "ind_right",
    "ind_first",
    "space_before",
    "space_after",
    "line_spacing",
    "line_height",
];

/// The Font tab's parameters of what was changed.
fn font_params(d: &Draft, s: &Start, _unit: Unit, p: &mut Map<String, Value>) -> Result<(), String> {
    if let Some(font) = d.font.as_deref().map(str::trim).filter(|f| !f.is_empty()) {
        p.insert("font".to_owned(), json!(font));
    }
    if let Some(text) = &d.size {
        let points: f64 = text.trim().parse().map_err(|_| "A size is a number of points, from more than 0 to 1000.".to_owned())?;
        if !(points.is_finite() && points > 0.0 && points <= diacraft_engine::formatting::MAX_SIZE_POINTS) {
            return Err("A size is a number of points, from more than 0 to 1000.".to_owned());
        }
        if !same(points, s.size) {
            p.insert("size".to_owned(), json!(points));
        }
    }
    if let Some(colour) = &d.colour {
        let rgb =
            Rgb::parse(colour.trim()).ok_or_else(|| "A colour is written #RRGGBB: three pairs of hexadecimal digits (like #3C78D8).".to_owned())?;
        if Some(rgb) != s.colour {
            p.insert("color".to_owned(), json!(rgb.hex()));
        }
    }
    for (key, value) in [("bold", d.bold), ("italic", d.italic), ("underline", d.underline), ("strike", d.strike)] {
        if let Some(on) = value {
            p.insert(key.to_owned(), json!(on));
        }
    }
    for (key, value, was) in [("align", d.align, s.align), ("valign", d.valign, s.valign), ("case", d.case, s.case)] {
        if let Some(word) = value.filter(|w| Some(*w) != was) {
            p.insert(key.to_owned(), json!(word));
        }
    }
    if let Some(position) = d.position.filter(|v| Some(*v) != s.position) {
        p.insert("position".to_owned(), json!(position.word()));
    }
    if let Some(tag) = d.language.as_ref().filter(|v| Some(*v) != s.language.as_ref()) {
        p.insert("language".to_owned(), json!(tag));
    }
    Ok(())
}

/// The percentages of the Font tab and the Character tab, and the spacing.
fn character_params(d: &Draft, s: &Start, _unit: Unit, p: &mut Map<String, Value>) -> Result<(), String> {
    // The Font tab's and the Character tab's percentages.
    if let Some(text) = &d.transparency {
        let n = parse_percent(text, "Transparency")?;
        if !(0.0..=100.0).contains(&n) {
            return Err("Transparency is from 0% to 100%.".to_owned());
        }
        if !same(n, s.transparency) {
            p.insert("transparency".to_owned(), json!(n));
        }
    }
    if let Some(text) = &d.scale {
        let n = parse_percent(text, "Scale")?;
        if !(1.0..=600.0).contains(&n) {
            return Err("Scale is from 1% to 600%.".to_owned());
        }
        if !same(n, s.scale) {
            p.insert("scale".to_owned(), json!(n));
        }
    }
    let kind = d.spacing.or_else(|| s.spacing.map(Spacing::of)).unwrap_or(Spacing::Normal);
    if kind != Spacing::Normal || d.spacing.is_some() {
        let by = match kind {
            Spacing::Normal => 0.0,
            _ => match &d.spacing_by {
                Some(text) => parse_points(text, "By")?.abs(),
                None => s.spacing.map_or(0.0, f64::abs),
            },
        };
        let points = match kind {
            Spacing::Normal => 0.0,
            Spacing::Expanded => by,
            Spacing::Condensed => -by,
        };
        if points.abs() > 1584.0 {
            return Err("By is at most 1584 points.".to_owned());
        }
        if !same(points, s.spacing) {
            p.insert("spacing".to_owned(), json!(points));
        }
    }
    Ok(())
}

/// The Paragraph tab's indents and spacing.
fn paragraph_params(d: &Draft, s: &Start, unit: Unit, p: &mut Map<String, Value>) -> Result<(), String> {
    // The Paragraph tab.
    for (key, text, was, what) in [
        ("ind_left", &d.ind_left, s.ind_left, "Before text"),
        ("ind_right", &d.ind_right, s.ind_right, "After text"),
        ("ind_first", &d.ind_first, s.ind_first, "First line"),
    ] {
        if let Some(text) = text {
            let inches = parse_paper(text, unit, what)?;
            if !same(inches, was) {
                p.insert(key.to_owned(), json!(inches));
            }
        }
    }
    for (key, text, was, what) in
        [("space_before", &d.space_before, s.space_before, "Before"), ("space_after", &d.space_after, s.space_after, "After")]
    {
        if let Some(text) = text {
            let points = parse_points(text, what)?;
            if !same(points, was) {
                p.insert(key.to_owned(), json!(points));
            }
        }
    }
    if let Some(text) = &d.line {
        let (share, n) = parse_share_or_points(text, "Line")?;
        let unchanged = match s.line {
            Some(LineSpacing::Percent(was)) => share && same(n, Some(was)),
            Some(LineSpacing::Points(was)) => !share && same(n, Some(was)),
            None => false,
        };
        if !unchanged {
            p.insert(if share { "line_spacing" } else { "line_height" }.to_owned(), json!(n));
        }
    }
    Ok(())
}

/// The Text Block tab's margins.
fn block_params(d: &Draft, s: &Start, _unit: Unit, p: &mut Map<String, Value>) -> Result<(), String> {
    // The Text Block tab's margins.
    for ((key, text), was) in ["margin_left", "margin_right", "margin_top", "margin_bottom"].into_iter().zip(&d.margins).zip(s.margins) {
        if let Some(text) = text {
            let points = parse_points(text, "A margin")?;
            if !same(points, was) {
                p.insert(key.to_owned(), json!(points));
            }
        }
    }
    Ok(())
}

/// A list of stops as `format.text` takes it: a place in paper inches and an alignment word each.
fn stops_value(stops: &[TabStop]) -> Value {
    Value::Array(stops.iter().map(|stop| json!({"position": stop.position, "alignment": stop.align.word()})).collect())
}

/// The Tabs tab's stops and default distance.
fn tabs_params(d: &Draft, s: &Start, unit: Unit, p: &mut Map<String, Value>) -> Result<(), String> {
    // The Tabs tab. What goes is the change of the list from the one the dialog opened with, slot by slot: each shape takes the slots that changed and keeps its own
    // stops in the others, and nothing goes when the list ends as it opened.
    if let Some(list) = &d.tabs {
        let slots = TabSlots { from: s.tabs_first.clone(), to: list.clone() };
        if s.tabs_differ && d.tabs_removed_all && slots.from.is_empty() {
            // Remove All asked of shapes whose stops differ, on a list that opened empty, changes no slot of that list, and still gives every shape the one list (ours).
            p.insert("tabs".to_owned(), stops_value(list));
        } else if !slots.is_unchanged() {
            p.insert("tabs_slots".to_owned(), json!({"from": stops_value(&slots.from), "to": stops_value(&slots.to)}));
        }
    }
    if let Some(text) = &d.default_tab {
        let inches = parse_paper(text, unit, "Default tab stops")?;
        if !same(inches, s.default_tab) {
            p.insert("default_tab".to_owned(), json!(inches));
        }
    }
    Ok(())
}

/// The Bullets tab's style, characters, size and text position.
fn bullets_params(d: &Draft, s: &Start, unit: Unit, p: &mut Map<String, Value>) -> Result<(), String> {
    // The Bullets tab.
    if let Some(bullet) = d.bullet.filter(|b| Some(*b) != s.bullet) {
        p.insert("bullet".to_owned(), json!(bullet));
    }
    if let Some(chars) = d.bullet_chars.as_ref().filter(|c| Some(*c) != s.bullet_chars.as_ref()) {
        p.insert("bullet_chars".to_owned(), json!(chars));
    }
    if let Some(text) = &d.bullet_size {
        let (share, n) = parse_share_or_points(text, "Font size")?;
        let unchanged = match s.bullet_size {
            Some(BulletSize::Percent(was)) => share && same(n, Some(was)),
            Some(BulletSize::Points(was)) => !share && same(n, Some(was)),
            None => false,
        };
        if !unchanged {
            p.insert(if share { "bullet_size" } else { "bullet_points" }.to_owned(), json!(n));
        }
    }
    if let Some(text) = &d.text_position {
        let inches = parse_paper(text, unit, "Text position")?;
        if !same(inches, s.text_position) {
            p.insert("text_position".to_owned(), json!(inches));
        }
    }
    Ok(())
}

/// The values every shape read agrees on, into the dialog's starting state.
fn fill_start(start: &mut Start, all: &[TextSettings]) {
    if all.is_empty() {
        return;
    }
    start.position = agree(all, |s| s.position);
    start.language = agree(all, |s| s.language.clone());
    start.transparency = agree(all, |s| s.transparency);
    start.scale = agree(all, |s| s.scale);
    start.spacing = agree(all, |s| s.spacing);
    start.ind_left = agree(all, |s| s.ind_left);
    start.ind_right = agree(all, |s| s.ind_right);
    start.ind_first = agree(all, |s| s.ind_first);
    start.space_before = agree(all, |s| s.space_before);
    start.space_after = agree(all, |s| s.space_after);
    start.line = agree(all, |s| s.line);
    for (n, slot) in start.margins.iter_mut().enumerate() {
        *slot = agree(all, |s| s.margins.get(n).copied().unwrap_or(0.0));
    }
    start.tabs_differ = agree(all, |s| s.tabs.clone()).is_none();
    start.tabs_first = all.first().map(|s| s.tabs.clone()).unwrap_or_default();
    start.default_tab = agree(all, |s| s.default_tab);
    start.bullet = agree(all, |s| s.bullet);
    start.bullet_chars = agree(all, |s| s.bullet_chars.clone());
    start.bullet_size = agree(all, |s| s.bullet_size);
    start.text_position = agree(all, |s| s.text_position);
}

fn heading(ui: &mut Ui, t: &Tokens, words: &str) {
    ui.label(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim));
}

/// The caption of a box, in a column of one width so the boxes line up.
fn caption(ui: &mut Ui, t: &Tokens, words: &str, enabled: bool) {
    ui.allocate_ui_with_layout(vec2(110.0, 22.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_size(vec2(110.0, 22.0));
        ui.label(RichText::new(words).font(theme::font(size::LABEL)).color(if enabled { t.text } else { t.text_dim }));
    });
}

/// A box that holds what the person typed, or `shown` until they type: `label` is its caption and accessible name. → the text when it changed.
#[allow(clippy::too_many_arguments)]
fn text_box(
    ui: &mut Ui,
    t: &Tokens,
    label: &str,
    name: &str,
    shown: String,
    draft: &mut Option<String>,
    enabled: bool,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) {
    ui.horizontal(|ui| {
        caption(ui, t, label, enabled);
        boxed(ui, label, name, shown, draft, enabled, 90.0, seen);
    });
}

/// The box of [`text_box`] with no caption.
#[allow(clippy::too_many_arguments)]
fn boxed(
    ui: &mut Ui,
    label: &str,
    name: &str,
    shown: String,
    draft: &mut Option<String>,
    enabled: bool,
    width: f32,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) -> egui::Response {
    let mut text = draft.clone().unwrap_or(shown);
    let r = ui.add_enabled(enabled, egui::TextEdit::singleline(&mut text).desired_width(width).char_limit(BOX_CHARS).font(theme::font(size::LABEL)));
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, enabled, label));
    seen.push((name.to_owned(), r.rect, enabled));
    if r.changed() {
        *draft = Some(text);
    }
    r
}

/// A radio button with an accessible name of its own (`label`), which may say more than its caption.
#[allow(clippy::too_many_arguments)]
fn radio(
    ui: &mut Ui,
    t: &Tokens,
    on: bool,
    caption: &str,
    label: &str,
    name: &str,
    enabled: bool,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) -> bool {
    let r = ui.add_enabled(enabled, egui::RadioButton::new(on, RichText::new(caption).font(theme::font(size::LABEL)).color(t.text)));
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, enabled, on, label));
    seen.push((name.to_owned(), r.rect, enabled));
    r.clicked()
}

/// A drop-down list of choices: the box shows `shown`, a press opens the list, and a row chosen is returned.
fn choice<T: Copy + PartialEq>(
    ui: &mut Ui,
    label: &str,
    name: &str,
    shown: &str,
    choices: &[(T, &str, String)],
    now: Option<T>,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) -> Option<T> {
    let mut picked = None;
    let combo =
        egui::ComboBox::from_id_salt(name).width(150.0).selected_text(RichText::new(shown).font(theme::font(size::LABEL))).show_ui(ui, |ui| {
            for (value, key, caption) in choices {
                let r = ui.add(egui::Button::selectable(now == Some(*value), RichText::new(caption.as_str()).font(theme::font(size::LABEL))));
                seen.push((format!("{name}.item.{key}"), r.rect, true));
                if r.clicked() {
                    picked = Some(*value);
                }
            }
        });
    combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, label));
    seen.push((name.to_owned(), combo.response.rect, true));
    picked
}

/// A small button that opens a list of numbers below it; the number chosen is returned.
fn number_list(ui: &mut Ui, label: &str, name: &str, list: &[u32], suffix: &str, seen: &mut Vec<(String, egui::Rect, bool)>) -> Option<u32> {
    let button = ui.add(egui::Button::new(RichText::new("\u{25be}").font(theme::font(size::LABEL))).min_size(vec2(22.0, 20.0)));
    button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    seen.push((name.to_owned(), button.rect, true));
    let mut picked = None;
    egui::Popup::menu(&button).close_behavior(egui::PopupCloseBehavior::CloseOnClick).show(|ui| {
        ui.set_min_width(70.0);
        for n in list {
            let r = ui
                .add(egui::Button::new(RichText::new(format!("{n}{suffix}")).font(theme::font(size::LABEL))).frame(false).min_size(vec2(64.0, 18.0)));
            seen.push((format!("{}.item.{n}", name.trim_end_matches(".list")), r.rect, true));
            if r.clicked() {
                picked = Some(*n);
            }
        }
    });
    picked
}

/// A style box that has three states: pressed, not pressed and half pressed (some of the shapes have it). A press makes it on, or off when it was on.
fn style_box(ui: &mut Ui, t: &Tokens, label: &str, name: &str, start: Pressed, draft: &mut Option<bool>, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let state = match draft {
        Some(true) => Pressed::On,
        Some(false) => Pressed::Off,
        None => start,
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(122.0, 22.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, state == Pressed::On, label));
    let b = egui::Rect::from_center_size(egui::pos2(rect.left() + 9.0, rect.center().y), vec2(14.0, 14.0));
    ui.painter().rect(b, 2.0, if state == Pressed::On { t.accent } else { t.input_fill }, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
    match state {
        Pressed::On => {
            let (a, m, z) = (b.left_top() + vec2(3.0, 7.0), b.left_top() + vec2(6.0, 10.0), b.left_top() + vec2(11.0, 4.0));
            ui.painter().line_segment([a, m], Stroke::new(1.6, t.accent_text));
            ui.painter().line_segment([m, z], Stroke::new(1.6, t.accent_text));
        }
        Pressed::Part => {
            ui.painter().line_segment([b.left_center() + vec2(3.0, 0.0), b.right_center() - vec2(3.0, 0.0)], Stroke::new(2.0, t.text_dim));
        }
        Pressed::Off => {}
    }
    ui.painter().text(egui::pos2(rect.left() + 24.0, rect.center().y), egui::Align2::LEFT_CENTER, label, theme::font(size::LABEL), t.text);
    seen.push((name.to_owned(), rect, true));
    if resp.clicked() {
        *draft = Some(next(state));
    }
}

fn font_tab(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, fonts: Option<&[String]>, seen: &mut Vec<(String, egui::Rect, bool)>) {
    heading(ui, t, "Font");
    let shown = d.draft.font.clone().or_else(|| d.start.font.clone()).unwrap_or_default();
    let mut face = if d.filter.is_empty() && d.draft.font.is_none() { shown.clone() } else { d.draft.font.clone().unwrap_or_default() };
    let r = ui.add(egui::TextEdit::singleline(&mut face).desired_width(240.0).hint_text("Face").font(theme::font(size::LABEL)));
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Font face"));
    seen.push(("textdialog.font".to_owned(), r.rect, true));
    if r.gained_focus() {
        // What is typed replaces the face the box names.
        let mut state = egui::text_edit::TextEditState::load(ui.ctx(), r.id).unwrap_or_default();
        state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(face.chars().count()))));
        state.store(ui.ctx(), r.id);
    }
    if r.changed() {
        d.filter = face.clone();
        d.draft.font = Some(face.clone());
    }
    // The list is narrowed by what the person typed, never by the face the box names (which is the face the shapes are drawn in, always, and would leave a list of
    // the one face).
    let needle = d.filter.trim().to_lowercase();
    let list = egui::ScrollArea::vertical().id_salt("text_dialog_fonts").min_scrolled_height(90.0).max_height(90.0).auto_shrink([false, false]).show(
        ui,
        |ui| match fonts {
            None => {
                ui.label(RichText::new("Loading fonts").font(theme::font(size::LABEL)).color(t.text_dim));
            }
            Some(all) => {
                let matching: Vec<&String> = all.iter().filter(|name| needle.is_empty() || name.to_lowercase().contains(&needle)).take(200).collect();
                if matching.is_empty() {
                    ui.label(RichText::new("No font has that in its name").font(theme::font(size::LABEL)).color(t.text_dim));
                }
                for name in matching {
                    let selected =
                        d.draft.font.as_deref() == Some(name.as_str()) || (d.draft.font.is_none() && d.start.font.as_deref() == Some(name.as_str()));
                    let row = ui.add(
                        egui::Button::selectable(selected, RichText::new(name).font(theme::font(size::LABEL)).color(t.text))
                            .min_size(vec2(ui.available_width(), 20.0)),
                    );
                    seen.push((format!("textdialog.font.item.{name}"), row.rect, true));
                    if row.clicked() {
                        d.draft.font = Some(name.clone());
                        d.filter = name.clone();
                    }
                }
            }
        },
    );
    seen.push(("textdialog.font.list".to_owned(), list.inner_rect, true));
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        caption(ui, t, "Size (points)", true);
        let shown = d.start.size.map(number_text).unwrap_or_default();
        boxed(ui, "Font size", "textdialog.size", shown, &mut d.draft.size, true, 60.0, seen);
        if let Some(n) = number_list(ui, "Sizes", "textdialog.size.list", &SIZE_LIST, " pt", seen) {
            d.draft.size = Some(n.to_string());
        }
    });
    ui.add_space(6.0);
    heading(ui, t, "Style");
    ui.horizontal(|ui| {
        style_box(ui, t, "Bold", "textdialog.bold", d.start.bold, &mut d.draft.bold, seen);
        style_box(ui, t, "Italic", "textdialog.italic", d.start.italic, &mut d.draft.italic, seen);
    });
    ui.horizontal(|ui| {
        style_box(ui, t, "Underline", "textdialog.underline", d.start.underline, &mut d.draft.underline, seen);
        style_box(ui, t, "Strikethrough", "textdialog.strike", d.start.strike, &mut d.draft.strike, seen);
    });
    ui.add_space(6.0);
    heading(ui, t, "General");
    ui.horizontal(|ui| {
        caption(ui, t, "Case", true);
        let now = d.draft.case.or(d.start.case);
        let shown = CASES.iter().find(|(w, _)| Some(*w) == now).map_or("", |(_, c)| c);
        let choices: Vec<(&'static str, &str, String)> = CASES.iter().map(|(w, c)| (*w, *w, (*c).to_owned())).collect();
        if let Some(word) = choice(ui, "Case", "textdialog.case", shown, &choices, now, seen) {
            d.draft.case = Some(word);
        }
    });
    ui.horizontal(|ui| {
        caption(ui, t, "Position", true);
        let now = d.draft.position.or(d.start.position);
        let shown = POSITIONS.iter().find(|(p, _)| Some(*p) == now).map_or("", |(_, c)| c);
        let choices: Vec<(Position, &str, String)> = POSITIONS.iter().map(|(p, c)| (*p, p.word(), (*c).to_owned())).collect();
        if let Some(position) = choice(ui, "Position", "textdialog.position", shown, &choices, now, seen) {
            d.draft.position = Some(position);
        }
    });
    ui.horizontal(|ui| {
        caption(ui, t, "Language", true);
        language_list(ui, d, seen);
    });
    ui.horizontal(|ui| {
        caption(ui, t, "Transparency", true);
        let shown = d.start.transparency.map(percent_text).unwrap_or_default();
        let r = boxed(ui, "Text transparency", "textdialog.transparency", shown, &mut d.draft.transparency, true, 60.0, seen);
        // The slider beside the box moves in whole percents and writes the box.
        let mut value =
            d.draft.transparency.as_deref().and_then(|text| parse_percent(text, "").ok()).or(d.start.transparency).unwrap_or(0.0).clamp(0.0, 100.0);
        let slider = ui.add(egui::Slider::new(&mut value, 0.0..=100.0).show_value(false));
        slider.widget_info(|| egui::WidgetInfo::slider(true, value, "Transparency slider"));
        seen.push(("textdialog.transparency.slider".to_owned(), slider.rect, true));
        if slider.changed() && !r.has_focus() {
            d.draft.transparency = Some(percent_text(value.round()));
        }
    });
    ui.add_space(6.0);
    heading(ui, t, "Color");
    let current = d.draft.colour.clone().or_else(|| d.start.colour.map(|c| c.hex()));
    let colours = palette_colours();
    egui::Grid::new("text_dialog_palette").spacing(vec2(2.0, 2.0)).show(ui, |ui| {
        for (n, rgb) in colours.iter().enumerate() {
            let (rect, resp) = ui.allocate_exact_size(vec2(15.0, 15.0), Sense::click());
            let hex = rgb.hex();
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &hex));
            ui.painter().rect_filled(rect, 2.0, theme::document_colour(rgb.0, rgb.1, rgb.2));
            ui.painter().rect_stroke(rect, 2.0, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
            if current.as_deref() == Some(hex.as_str()) {
                ui.painter().rect_stroke(rect.expand(2.0), 3.0, Stroke::new(2.0, t.accent), StrokeKind::Inside);
            }
            seen.push((format!("textdialog.colour.{hex}"), rect, true));
            if resp.clicked() {
                d.draft.colour = Some(hex);
            }
            if (n + 1) % 10 == 0 {
                ui.end_row();
            }
        }
    });
    ui.horizontal(|ui| {
        heading(ui, t, "Other");
        let mut text = d.draft.colour.clone().unwrap_or_default();
        let r = ui.add(egui::TextEdit::singleline(&mut text).desired_width(86.0).hint_text("#RRGGBB").font(theme::font(size::LABEL)));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Other colour"));
        seen.push(("textdialog.colour.hex".to_owned(), r.rect, true));
        if r.changed() {
            d.draft.colour = if text.trim().is_empty() { None } else { Some(text) };
        }
    });
}

/// The Language list: the language's English name in the box; the list opens with a box that narrows it by a name or a tag.
fn language_list(ui: &mut Ui, d: &mut TextDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let now = d.draft.language.clone().or_else(|| d.start.language.clone());
    let this =
        LanguageBox { name: "textdialog.language", languages: &d.languages, kept: [None, None], chosen: now.as_deref(), enabled: true, width: 190.0 };
    if let Some(tag) = language_box(ui, &this, &mut d.language_filter, seen) {
        d.draft.language = Some(tag);
    }
}

fn character_tab(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal(|ui| {
        caption(ui, t, "Scale", true);
        let shown = d.start.scale.map(percent_text).unwrap_or_default();
        boxed(ui, "Scale", "textdialog.scale", shown, &mut d.draft.scale, true, 70.0, seen);
        if let Some(n) = number_list(ui, "Scales", "textdialog.scale.list", &SCALE_LIST, "%", seen) {
            d.draft.scale = Some(format!("{n}%"));
        }
    });
    ui.add_space(6.0);
    let now = d.draft.spacing.or_else(|| d.start.spacing.map(Spacing::of));
    ui.horizontal(|ui| {
        caption(ui, t, "Spacing", true);
        for (kind, word, caption) in
            [(Spacing::Normal, "normal", "Normal"), (Spacing::Expanded, "expanded", "Expanded"), (Spacing::Condensed, "condensed", "Condensed")]
        {
            if radio(ui, t, now == Some(kind), caption, &format!("{caption} spacing"), &format!("textdialog.spacing.{word}"), true, seen) {
                d.draft.spacing = Some(kind);
            }
        }
    });
    let by_enabled = matches!(now, Some(Spacing::Expanded | Spacing::Condensed));
    let shown = d.start.spacing.map(|n| points_text(n.abs())).unwrap_or_default();
    text_box(ui, t, "Spacing by", "textdialog.spacing.by", shown, &mut d.draft.spacing_by, by_enabled, seen);
    ui.add_space(6.0);
    ui.add(
        egui::Label::new(
            RichText::new(
                "Scale makes the characters narrower below 100% and wider above it. Spacing moves the letters apart or together by the amount in By.",
            )
            .font(theme::font(size::LABEL))
            .color(t.text_dim),
        )
        .wrap(),
    );
}

fn paragraph_tab(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    heading(ui, t, "Alignment");
    let now = d.draft.align.or(d.start.align);
    ui.horizontal_wrapped(|ui| {
        for (word, label) in [("left", "Left"), ("center", "Centered"), ("right", "Right"), ("justify", "Justified"), ("distributed", "Distributed")]
        {
            if radio(ui, t, now == Some(word), label, label, &format!("textdialog.align.{word}"), true, seen) {
                d.draft.align = Some(word);
            }
        }
    });
    ui.add_space(6.0);
    heading(ui, t, "Indentation");
    let unit = d.unit;
    let length = |n: Option<f64>| n.map(|inches| length_text(inches, unit)).unwrap_or_default();
    let (left, right, first) = (length(d.start.ind_left), length(d.start.ind_right), length(d.start.ind_first));
    text_box(ui, t, "Before text", "textdialog.ind_left", left, &mut d.draft.ind_left, true, seen);
    text_box(ui, t, "After text", "textdialog.ind_right", right, &mut d.draft.ind_right, true, seen);
    text_box(ui, t, "First line", "textdialog.ind_first", first, &mut d.draft.ind_first, true, seen);
    ui.add_space(6.0);
    heading(ui, t, "Spacing");
    let before = d.start.space_before.map(points_text).unwrap_or_default();
    let after = d.start.space_after.map(points_text).unwrap_or_default();
    let line = match d.start.line {
        Some(LineSpacing::Percent(n)) => percent_text(n),
        Some(LineSpacing::Points(n)) => points_text(n),
        None => String::new(),
    };
    text_box(ui, t, "Space before", "textdialog.space_before", before, &mut d.draft.space_before, true, seen);
    text_box(ui, t, "Space after", "textdialog.space_after", after, &mut d.draft.space_after, true, seen);
    text_box(ui, t, "Line spacing", "textdialog.line", line, &mut d.draft.line, true, seen);
    ui.add(
        egui::Label::new(
            RichText::new("Line is a percentage of the text's size, like 120%, or an exact height, like 14 pt.")
                .font(theme::font(size::LABEL))
                .color(t.text_dim),
        )
        .wrap(),
    );
}

fn block_tab(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    heading(ui, t, "Vertical alignment");
    let now = d.draft.valign.or(d.start.valign);
    ui.horizontal(|ui| {
        for (word, label) in [("top", "Top"), ("middle", "Middle"), ("bottom", "Bottom")] {
            if radio(ui, t, now == Some(word), label, label, &format!("textdialog.valign.{word}"), true, seen) {
                d.draft.valign = Some(word);
            }
        }
    });
    ui.add_space(8.0);
    heading(ui, t, "Margins");
    for (n, (label, name)) in
        [("Left margin", "left"), ("Right margin", "right"), ("Top margin", "top"), ("Bottom margin", "bottom")].into_iter().enumerate()
    {
        let shown = d.start.margins.get(n).copied().flatten().map(points_text).unwrap_or_default();
        if let Some(slot) = d.draft.margins.get_mut(n) {
            text_box(ui, t, label, &format!("textdialog.margin.{name}"), shown, slot, true, seen);
        }
    }
    ui.add_space(8.0);
    heading(ui, t, "Text background: no command sets it yet");
    ui.add_enabled_ui(false, |ui| {
        ui.horizontal(|ui| {
            for (caption, name) in [("None", "none"), ("Solid color", "solid")] {
                let r = ui.radio(false, caption);
                seen.push((format!("textdialog.background.{name}"), r.rect, false));
            }
        });
    });
}

fn tabs_tab(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let unit = d.unit;
    // The list opens on the first shape's stops, which are every shape's unless they differ; OK sends its change slot by slot.
    let differ = d.start.tabs_differ;
    let stops: Vec<TabStop> = d.draft.tabs.as_ref().unwrap_or(&d.start.tabs_first).clone();
    heading(ui, t, "Tab stops");
    egui::Frame::new().stroke(Stroke::new(1.0, t.input_border)).inner_margin(4.0).show(ui, |ui| {
        egui::ScrollArea::vertical().id_salt("text_dialog_stops").min_scrolled_height(90.0).max_height(90.0).auto_shrink([false, false]).show(
            ui,
            |ui| {
                if stops.is_empty() {
                    ui.label(RichText::new("No tab stops").font(theme::font(size::LABEL)).color(t.text_dim));
                }
                for (n, stop) in stops.iter().enumerate() {
                    let words = format!("{}    {}", length_text(stop.position, unit), align_caption(stop.align));
                    let r = ui.add(
                        egui::Button::selectable(d.stops.selected == Some(n), RichText::new(words).font(theme::font(size::LABEL)).color(t.text))
                            .min_size(vec2(ui.available_width(), 18.0)),
                    );
                    seen.push((format!("textdialog.tabs.stop.{n}"), r.rect, true));
                    if r.clicked() {
                        d.stops.selected = Some(n);
                        d.stops.position = length_text(stop.position, unit);
                        d.stops.align = stop.align;
                        d.stops.position_changed = false;
                    }
                }
            },
        );
    });
    if differ {
        let words = "The shapes' tab stops differ, so this is the list of the first shape selected. On OK each shape takes each stop of this list that you changed or added, slot by slot from the left, and keeps its other stops.";
        ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    }
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        caption(ui, t, "Tab stop position", true);
        let mut text = d.stops.position.clone();
        let r = ui.add(egui::TextEdit::singleline(&mut text).desired_width(90.0).char_limit(BOX_CHARS).font(theme::font(size::LABEL)));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Tab stop position"));
        seen.push(("textdialog.tabs.position".to_owned(), r.rect, true));
        if r.changed() {
            d.stops.position = text;
            d.stops.position_changed = true;
        }
    });
    ui.horizontal_wrapped(|ui| {
        caption(ui, t, "Alignment", true);
        for align in TabAlign::ALL {
            let caption = align_caption(align);
            if radio(
                ui,
                t,
                d.stops.align == align,
                caption,
                &format!("{caption} tab"),
                &format!("textdialog.tabs.align.{}", align.word()),
                true,
                seen,
            ) {
                d.stops.align = align;
            }
        }
    });
    ui.add_space(4.0);
    let mut action: Option<&str> = None;
    ui.horizontal_wrapped(|ui| {
        let selected = d.stops.selected.is_some_and(|n| n < stops.len());
        for (label, key, enabled) in [
            ("Add", "add", stops.len() < MAX_TAB_STOPS),
            ("Modify", "modify", selected),
            ("Remove", "remove", selected),
            ("Remove All", "remove_all", (differ && !d.draft.tabs_removed_all) || !stops.is_empty()),
        ] {
            let b = ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(70.0, 22.0)));
            seen.push((format!("textdialog.tabs.{key}"), b.rect, enabled));
            if b.clicked() {
                action = Some(key);
            }
        }
    });
    if let Some(action) = action {
        d.error = None;
        let mut list = stops.clone();
        let mut moved: Option<f64> = None;
        let stored = d.stops.selected.and_then(|n| stops.get(n)).map(|stop| stop.position);
        let place = || match (action, d.stops.position_changed, stored) {
            ("modify", false, Some(position)) => Ok(position),
            _ => parse_paper(&d.stops.position, unit, "Tab stop position"),
        };
        match action {
            "add" | "modify" => match place() {
                Ok(position) if (0.0..=100.0).contains(&position) => {
                    let stop = TabStop { position, align: d.stops.align };
                    let duplicate = match action {
                        "modify" => list.iter().enumerate().any(|(n, s)| Some(n) != d.stops.selected && (s.position - position).abs() < 1.0e-9),
                        _ => list.iter().any(|s| (s.position - position).abs() < 1.0e-9),
                    };
                    if duplicate {
                        d.error = Some("There is a tab stop at that position already.".to_owned());
                    } else if action == "modify"
                        && let Some(slot) = d.stops.selected.and_then(|n| list.get_mut(n))
                    {
                        *slot = stop;
                        moved = Some(position);
                    } else {
                        list.push(stop);
                    }
                }
                Ok(_) => d.error = Some(format!("A tab stop is from 0 to {} from the edge of the block.", length_text(100.0, unit))),
                Err(words) => d.error = Some(words),
            },
            "remove" => {
                if let Some(n) = d.stops.selected.filter(|n| *n < list.len()) {
                    list.remove(n);
                }
                d.stops.selected = None;
            }
            _ => {
                list.clear();
                d.stops.selected = None;
            }
        }
        list.shared_sort_by(|a, b| a.position.total_cmp(&b.position));
        list.dedup_by(|a, b| (a.position - b.position).abs() < 1.0e-9);
        if let Some(position) = moved {
            d.stops.selected = list.iter().position(|s| (s.position - position).abs() < 1.0e-9);
        }
        // A refused Add or Modify leaves the draft as it was. What the list comes to is judged on OK (`tabs_params`).
        if d.error.is_none() {
            d.draft.tabs = Some(list);
            d.draft.tabs_removed_all |= action == "remove_all";
        }
    }
    ui.add_space(8.0);
    let shown = d.start.default_tab.map(|inches| length_text(inches, unit)).unwrap_or_default();
    text_box(ui, t, "Default tab stops", "textdialog.tabs.default", shown, &mut d.draft.default_tab, true, seen);
    ui.add(
        egui::Label::new(
            RichText::new(
                "The stops are those of the whole text. Pressing Tab past the last stop goes to the next multiple of the default distance.",
            )
            .font(theme::font(size::LABEL))
            .color(t.text_dim),
        )
        .wrap(),
    );
}

fn align_caption(align: TabAlign) -> &'static str {
    match align {
        TabAlign::Left => "Left",
        TabAlign::Center => "Center",
        TabAlign::Right => "Right",
        TabAlign::Decimal => "Decimal",
    }
}

fn bullets_tab(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    heading(ui, t, "Style");
    let now = d.draft.bullet.or(d.start.bullet);
    ui.horizontal_wrapped(|ui| {
        for (n, label) in BULLETS {
            let (rect, resp) = ui.allocate_exact_size(vec2(44.0, 36.0), Sense::click());
            let on = now == Some(n);
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, label));
            let painter = ui.painter();
            painter.rect(
                rect,
                3.0,
                if on { t.accent_soft } else { t.input_fill },
                Stroke::new(if on { 2.0 } else { 1.0 }, if on { t.accent } else { t.input_border }),
                StrokeKind::Inside,
            );
            paint_mark(painter, rect.shrink(8.0), n, t);
            seen.push((format!("textdialog.bullet.{n}"), rect, true));
            let resp = resp.screen_tip(label);
            if resp.clicked() {
                d.draft.bullet = Some(n);
            }
        }
    });
    ui.add_space(8.0);
    // The boxes say nothing of a paragraph with no bullet, so they are greyed while None is chosen.
    let enabled = now.is_some_and(|n| n != 0);
    let chars = d.start.bullet_chars.clone().unwrap_or_default();
    text_box(ui, t, "Bullet characters", "textdialog.bullet.chars", chars, &mut d.draft.bullet_chars, enabled, seen);
    let size = match d.start.bullet_size {
        Some(BulletSize::Percent(n)) => percent_text(n),
        Some(BulletSize::Points(n)) => points_text(n),
        None => String::new(),
    };
    text_box(ui, t, "Bullet font size", "textdialog.bullet.size", size, &mut d.draft.bullet_size, enabled, seen);
    let unit = d.unit;
    let position = d.start.text_position.map(|inches| length_text(inches, unit)).unwrap_or_default();
    text_box(ui, t, "Text position", "textdialog.bullet.position", position, &mut d.draft.text_position, enabled, seen);
    ui.add(
        egui::Label::new(
            RichText::new("Font size is a percentage of the paragraph's first character, like 80%, or a size, like 14 pt. Bullet characters stand in for the mark.")
                .font(theme::font(size::LABEL))
                .color(t.text_dim),
        )
        .wrap(),
    );
}

/// Draws the mark of bullet style `n` in `rect`, in the text colour: none is a dash, and 1 to 7 the marks of `Bullet`'s table (the last column).
fn paint_mark(painter: &egui::Painter, rect: egui::Rect, n: u8, t: &Tokens) {
    let c = rect.center();
    let r = rect.height().min(rect.width()) * 0.32;
    let ink = t.text;
    let thin = Stroke::new(1.4, ink);
    match n {
        1 => {
            painter.circle_filled(c, r * 0.7, ink);
        }
        2 => {
            painter.circle_stroke(c, r * 0.8, thin);
        }
        3 => {
            painter.rect_filled(egui::Rect::from_center_size(c, vec2(r * 1.4, r * 1.4)), 0.0, ink);
        }
        4 => {
            painter.rect_stroke(egui::Rect::from_center_size(c, vec2(r * 1.6, r * 1.6)), 0.0, thin, StrokeKind::Inside);
        }
        5 => {
            let diamond = vec![c + vec2(0.0, -r * 1.1), c + vec2(r * 1.1, 0.0), c + vec2(0.0, r * 1.1), c + vec2(-r * 1.1, 0.0)];
            painter.add(egui::Shape::convex_polygon(diamond, ink, Stroke::NONE));
        }
        6 => {
            painter.add(egui::Shape::convex_polygon(vec![c + vec2(-r, -r), c + vec2(r * 1.1, 0.0), c + vec2(-r, r)], ink, Stroke::NONE));
        }
        7 => {
            let s = Stroke::new(2.0, ink);
            painter.line_segment([c + vec2(-r, 0.0), c + vec2(-r * 0.25, r * 0.8)], s);
            painter.line_segment([c + vec2(-r * 0.25, r * 0.8), c + vec2(r, -r * 0.9)], s);
        }
        _ => {
            painter.text(c, egui::Align2::CENTER_CENTER, "None", theme::font(size::LABEL), t.text_dim);
        }
    }
}
