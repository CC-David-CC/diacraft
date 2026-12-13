//! File > New shows the catalogue and its Featured links. The chosen template and units travel
//! together through the unsaved-changes prompt to the engine.

use std::sync::Arc;

use egui::text::LayoutJob;
use egui::{Align2, CornerRadius, Painter, Pos2, Rect, Role, Sense, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo, pos2, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::icons::{self, Base, Icon};
use crate::template_art;
use crate::template_previews;
use crate::theme::{self, Tokens, folio, size};
use crate::widgets::{self, paint_button_bg, text_width, tip};

use diacraft_engine::stencil::Units;

/// The most templates the page lists: the list is the engine's, and a gallery of thousands is not one a person scrolls.
const MAX_TEMPLATES: usize = 256;

/// The words in the search box before anything is typed (they are also its name), and the name of the magnifier button after it.
const SEARCH_WORDS: &str = "Search templates";
const SEARCH_START: &str = "Start searching";
/// The widest the search box grows, the narrowest it shrinks to, and the side of the magnifier button, in points.
const SEARCH_W: f32 = 330.0;
const SEARCH_MIN_W: f32 = 80.0;
const SEARCH_BUTTON: f32 = 28.0;

/// A tile's size, and the gap between tiles, in points.
const TILE_W: f32 = 156.0;
const TILE_H: f32 = 156.0;
const GAP: f32 = 18.0;
/// The height of a row of headings when they wrap, in points.
const HEADING_ROW: f32 = 32.0;
/// A tile of a template's variants: its size and the gap between two, in points. The most variants a detail shows.
const VARIANT_W: f32 = 124.0;
const VARIANT_H: f32 = 118.0;
const VARIANT_GAP: f32 = 10.0;
const MAX_VARIANTS: usize = 8;

/// The headings of the New page, in order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NewTab {
    Personal,
    #[default]
    Featured,
    Templates,
    Samples,
}

impl NewTab {
    const ALL: [NewTab; 4] = [NewTab::Featured, NewTab::Templates, NewTab::Personal, NewTab::Samples];

    /// The heading's words.
    pub const fn heading(self) -> &'static str {
        match self {
            NewTab::Personal => "Personal",
            NewTab::Templates => "Templates",
            NewTab::Featured => "Featured",
            NewTab::Samples => "Sample Diagrams",
        }
    }

    /// Whether the heading has anything behind it: Personal needs a folder of the person's own templates, which the window has no setting for yet.
    const fn works(self) -> bool {
        !matches!(self, NewTab::Personal)
    }
}

/// A template as a tile shows it: what `template.list` says of it, and the first colours of its theme.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Card {
    pub id: String,
    starts: Vec<CardStart>,
    units: Units,
    pub name: String,
    pub category: String,
    pub description: String,
    /// The page's width and height in paper inches, as the template starts it (turned to its orientation).
    pub page: (f64, f64),
    /// The first colours of the template's theme as `(r, g, b)`; none for a template with no theme.
    pub accents: Vec<(u8, u8, u8)>,
    /// The variants of the template, each its id and name, in the order the engine lists them: the first is its own drawing. Empty for a template with none.
    choices: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq)]
struct CardStart {
    units: Units,
    page: (f64, f64),
    accents: Vec<(u8, u8, u8)>,
}

/// What the window remembers of the New page: the heading on view, and the templates the engine listed.
#[derive(Default)]
pub struct NewPageState {
    pub tab: NewTab,
    pub(crate) wizard: Option<crate::startup_wizard::Setup>,
    pub(crate) wizard_worker: std::sync::Weak<()>,
    pub(crate) initial_blank: Option<u64>,
    pub(crate) employee_picker: Option<crate::FilePicker>,
    pub(crate) query: String,
    /// The last search: its words and the ids of the templates they found, so that a frame searches again only when the words change.
    found: Option<(String, Vec<&'static str>)>,
    /// The magnifier was pressed with words in the box: the next frame puts the keyboard on the first result.
    first_result: bool,
    category: Option<String>,
    units: Option<Units>,
    /// The units of the last drawing made from a template in this run of the program, which every detail opens on; `None` before the first, when a
    /// detail opens on the system's.
    made_units: Option<Units>,
    /// The variant marked in the open detail; `None` for its first.
    variant: Option<String>,
    cards: Option<Arc<Vec<Card>>>,
    /// The id of the template whose detail is open, in place of the gallery.
    pub detail: Option<String>,
    /// The Sample Diagrams page.
    pub samples: crate::sample_page::SamplePageState,
}

impl NewPageState {
    /// Closes what is open over a gallery: the detail of a template and the information pane of a sample. → whether anything was open.
    pub(crate) fn close_detail(&mut self) -> bool {
        let template = self.detail.take().is_some();
        let sample = self.samples.selected.take().is_some();
        template || sample
    }

    /// Clears the words of the search box where the box is on view: the Featured and Templates headings. → whether there were words to clear. Words left in the
    /// box of another heading are not on view, so Escape there does not spend itself on them.
    pub(crate) fn clear_search(&mut self) -> bool {
        if !matches!(self.tab, NewTab::Featured | NewTab::Templates) || self.query.is_empty() {
            return false;
        }
        self.query.clear();
        true
    }

    /// The ids of the templates the words of the box find, in the catalogue's order: searched again only when the words have changed since the last frame.
    fn found(&mut self) -> &[&'static str] {
        if self.found.as_ref().is_none_or(|(words, _)| *words != self.query) {
            let ids = diacraft_engine::template::search(&self.query).unwrap_or_default().iter().map(|t| t.id).collect();
            self.found = Some((self.query.clone(), ids));
        }
        self.found.as_ref().map(|(_, ids)| ids.as_slice()).unwrap_or_default()
    }

    /// Keeps the units of a drawing made from a template, `answer` being `file.new`'s, for the details opened after it. A blank drawing with no template, a sample and a template
    /// file say none, and change nothing.
    pub(crate) fn remember_units(&mut self, answer: &Value) {
        match answer["template"]["units"].as_str() {
            Some("metric") => self.made_units = Some(Units::Metric),
            Some("us") => self.made_units = Some(Units::Us),
            _ => {}
        }
    }
}

/// `#rrggbb` as bytes. Six hexadecimal digits and nothing else: `u8::from_str_radix` takes a sign before a digit, so a pair is checked to be two digits first.
pub(crate) fn parse_hex(text: &str) -> Option<(u8, u8, u8)> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |at: usize| digits.get(at..at + 2).and_then(|pair| u8::from_str_radix(pair, 16).ok());
    Some((byte(0)?, byte(2)?, byte(4)?))
}

/// The cards `template.list` answers with, and (from `theme.list`) the first accents of each one's theme. An entry that has no `id` or no `name` is left out.
pub(crate) fn cards_from(list: &Value, themes: Option<&Value>) -> Vec<Card> {
    let Some(entries) = list.get("templates").and_then(Value::as_array) else { return Vec::new() };
    let accents_of = |theme: &str| -> Vec<(u8, u8, u8)> {
        let found = themes
            .and_then(|t| t.get("themes"))
            .and_then(Value::as_array)
            .and_then(|all| all.iter().find(|t| t.get("id").and_then(Value::as_str) == Some(theme)));
        found
            .and_then(|t| t.get("colours"))
            .and_then(|c| c.get("accents"))
            .and_then(Value::as_array)
            .map(|colours| colours.iter().filter_map(Value::as_str).filter_map(parse_hex).take(3).collect())
            .unwrap_or_default()
    };
    entries
        .iter()
        .take(MAX_TEMPLATES)
        .filter_map(|entry| {
            let text = |key: &str| entry.get(key).and_then(Value::as_str).map(str::to_owned);
            let read_start = |entry: &Value| {
                let page = entry.get("page");
                let inches = |key: &str| page.and_then(|p| p.get(key)).and_then(Value::as_f64).filter(|v| v.is_finite() && *v > 0.0).unwrap_or(0.0);
                let theme = entry.get("theme").and_then(|t| t.get("id")).and_then(Value::as_str);
                let units = if entry["units"] == "metric" { Units::Metric } else { Units::Us };
                CardStart { units, page: (inches("width"), inches("height")), accents: theme.map(accents_of).unwrap_or_default() }
            };
            let default = read_start(entry);
            Some(Card {
                id: text("id")?,
                name: text("name")?,
                category: text("category").unwrap_or_default(),
                description: text("description").unwrap_or_default(),
                page: default.page,
                accents: default.accents,
                units: default.units,
                starts: entry["starts"].as_array().into_iter().flatten().take(2).map(read_start).collect(),
                choices: entry["variant_choices"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .take(MAX_VARIANTS)
                    .filter_map(|v| Some((v.get("id")?.as_str()?.to_owned(), v.get("name")?.as_str()?.to_owned())))
                    .collect(),
            })
        })
        .collect()
}

/// The width of the search box in a row `available` points wide, beside the magnifier button and the gap `spacing` before it: what the row leaves, from
/// [`SEARCH_MIN_W`] to [`SEARCH_W`] points.
fn search_box_width(available: f32, spacing: f32) -> f32 {
    (available - SEARCH_BUTTON - spacing).clamp(SEARCH_MIN_W, SEARCH_W)
}

/// `text` shortened with an ellipsis so that it is at most `max` points wide.
fn fitted(ui: &Ui, text: &str, font: &egui::FontId, max: f32) -> String {
    if text_width(ui, text, font) <= max {
        return text.to_owned();
    }
    let mut kept: Vec<char> = text.chars().take(64).collect();
    while !kept.is_empty() {
        kept.pop();
        let shorter: String = kept.iter().collect::<String>() + "\u{2026}";
        if text_width(ui, &shorter, font) <= max {
            return shorter;
        }
    }
    "\u{2026}".to_owned()
}

impl DiacraftApp {
    /// The templates the engine lists, read once for the window.
    pub(crate) fn template_cards(&mut self) -> Arc<Vec<Card>> {
        if let Some(cards) = &self.ui.new_page.cards {
            return cards.clone();
        }
        let list = self.execute("template.list", &json!({}));
        // The theme list only colours the pictures: a refusal of it is no reason to show none.
        let themes = self.execute("theme.list", &json!({})).ok();
        let cards = match list {
            Ok(list) => cards_from(&list, themes.as_ref()),
            Err(e) => {
                self.set_notice(&e.to_string());
                Vec::new()
            }
        };
        let cards = Arc::new(cards);
        self.ui.new_page.cards = Some(cards.clone());
        cards
    }

    /// The New page: its headings and the tiles of the one chosen.
    pub(crate) fn new_page(&mut self, ui: &mut Ui, t: &Tokens, body: Rect) {
        ui.painter().text(body.left_top(), Align2::LEFT_TOP, "New", theme::font(26.0), t.text);
        // The headings run along a row and wrap to the next when the window is narrow, so that none lies outside it.
        let mut x = body.left();
        let mut y = body.top() + 56.0;
        for tab in NewTab::ALL {
            let heading = tab.heading();
            let font = theme::font(size::TAB + 1.0);
            let w = text_width(ui, heading, &font);
            if x > body.left() && x + w + 8.0 > body.right() {
                x = body.left();
                y += HEADING_ROW;
            }
            let r = Rect::from_min_size(pos2(x, y), vec2(w + 8.0, 26.0));
            let enabled = tab.works();
            let on = self.ui.new_page.tab == tab;
            let resp = ui.interact(r, ui.scope_id().with(("new_heading", heading)), if enabled { Sense::click() } else { Sense::hover() });
            widgets::name_toggle(&resp, enabled, on, heading);
            let colour = if !enabled {
                t.text_disabled
            } else if on {
                t.text
            } else {
                t.text_dim
            };
            ui.painter().text(pos2(r.left() + 4.0, r.center().y), Align2::LEFT_CENTER, heading, font, colour);
            if on {
                ui.painter().hline(r.left()..=r.right(), y + 29.0, Stroke::new(2.0, t.accent));
            }
            self.note(format!("backstage.heading.{heading}"), r, enabled);
            if resp.menu_tip(tip(heading, enabled)).clicked() && enabled {
                self.ui.new_page.tab = tab;
                self.ui.new_page.close_detail();
                if tab == NewTab::Samples {
                    self.ui.new_page.query.clear();
                }
            }
            x += w + 36.0;
        }
        ui.painter().hline(body.left()..=body.right(), y + 30.0, Stroke::new(1.0, t.separator));
        let area = Rect::from_min_max(pos2(body.left(), y + 42.0), body.max);
        let tab = self.ui.new_page.tab;
        let cards = self.template_cards();
        // The detail of a template, in place of the gallery (a template the engine no longer lists has none to show).
        let detail = self.ui.new_page.detail.clone().and_then(|id| cards.iter().find(|c| c.id == id).cloned());
        if self.ui.new_page.detail.is_some() && (detail.is_none() || !matches!(tab, NewTab::Featured | NewTab::Templates)) {
            self.ui.new_page.detail = None;
        }
        if let Some(card) = detail.filter(|_| matches!(tab, NewTab::Featured | NewTab::Templates)) {
            self.template_detail(ui, t, area, &card);
            return;
        }
        // The samples have their own scroll areas: the tiles, and the information pane beside them.
        if tab == NewTab::Samples {
            self.sample_page(ui, t, area);
            return;
        }
        ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
            let focus_first = self.template_search_row(ui, t);
            if !self.ui.new_page.query.trim().is_empty() {
                self.template_search_results(ui, t, &cards, focus_first);
                return;
            }
            egui::ScrollArea::vertical().id_salt("new_scroll").auto_shrink([false, false]).show(ui, |ui| match tab {
                NewTab::Featured => self.template_tiles(
                    ui,
                    t,
                    diacraft_engine::template::FEATURED.iter().filter_map(|id| cards.iter().find(|c| c.id == *id)).collect(),
                    focus_first,
                ),
                NewTab::Templates => {
                    let mut categories = Vec::new();
                    for card in cards.iter() {
                        if !categories.contains(&card.category.as_str()) {
                            categories.push(card.category.as_str());
                        }
                    }
                    let selected = &mut self.ui.new_page.category;
                    let combo =
                        egui::ComboBox::from_label("Category").selected_text(selected.as_deref().unwrap_or("All templates")).show_ui(ui, |ui| {
                            ui.selectable_value(selected, None, "All templates");
                            for category in categories {
                                ui.selectable_value(selected, Some(category.to_owned()), category);
                            }
                        });
                    ui.add_space(GAP);
                    let filtered = cards.iter().filter(|c| selected.as_deref().is_none_or(|category| category == c.category)).collect();
                    self.note("backstage.template.category", combo.response.rect, true);
                    self.template_tiles(ui, t, filtered, focus_first);
                }
                NewTab::Samples | NewTab::Personal => {}
            });
        });
    }

    /// The search row above the Featured and Templates galleries: the box, with its words in it until something is typed, and the magnifier button after it
    /// (the owner's ruling of 2026-12-12). The templates are searched as the words are typed. → whether the person asked to go on to the
    /// first result: Down in the box, or the magnifier with words typed. The magnifier with none puts the keyboard in the box.
    fn template_search_row(&mut self, ui: &mut Ui, t: &Tokens) -> bool {
        let search_id = ui.scope_id().with("template-search");
        let go_on = std::mem::take(&mut self.ui.new_page.first_result)
            || (ui.memory(|memory| memory.has_focus(search_id))
                && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)));
        let (search, button) = ui
            .horizontal(|ui| {
                let width = search_box_width(ui.available_width(), ui.spacing().item_spacing.x);
                let search = ui.add(
                    egui::TextEdit::singleline(&mut self.ui.new_page.query)
                        .id(search_id)
                        .hint_text(SEARCH_WORDS)
                        .char_limit(diacraft_engine::template::MAX_SEARCH_CHARS)
                        .desired_width(width),
                );
                search.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, SEARCH_WORDS));
                let button = ui.allocate_response(vec2(SEARCH_BUTTON, search.rect.height()), Sense::click());
                (search, button)
            })
            .inner;
        widgets::name_button(&button, true, SEARCH_START);
        paint_button_bg(ui, button.rect, &button, true, false, t, 4);
        // The title bar's magnifier: a 28-point square less 6 points each side, centred in the button, which is only as tall as the box.
        let icon = Rect::from_center_size(button.rect.center(), vec2(SEARCH_BUTTON - 12.0, SEARCH_BUTTON - 12.0));
        icons::paint(ui.painter(), icon, Icon::of(Base::Magnifier), t, true);
        self.note("backstage.template.search", search.rect, true);
        self.note("backstage.template.search_button", button.rect, true);
        self.keytips_row("backstage.template.search", search.id, true);
        self.keytips_row("backstage.template.search_button", button.id, true);
        if button.menu_tip(tip(SEARCH_START, true)).clicked() {
            if self.ui.new_page.query.trim().is_empty() {
                ui.memory_mut(|memory| memory.request_focus(search_id));
            } else {
                // A click takes the keyboard from every widget it misses in the frame it lands, and the first result is drawn after the button: it gets the
                // keyboard in the next frame.
                self.ui.new_page.first_result = true;
                ui.ctx().request_repaint();
            }
        }
        ui.add_space(GAP);
        go_on
    }

    /// The tiles of the templates the query finds, or the words that none does.
    fn template_search_results(&mut self, ui: &mut Ui, t: &Tokens, cards: &[Card], focus_first: bool) {
        let found = self.ui.new_page.found();
        let results: Vec<_> = cards.iter().filter(|card| found.contains(&card.id.as_str())).collect();
        egui::ScrollArea::vertical().id_salt("new_search_scroll").auto_shrink([false, false]).show(ui, |ui| {
            if results.is_empty() {
                let label = ui.label("No templates match");
                self.note("backstage.template.no_matches", label.rect, false);
            } else {
                self.template_tiles(ui, t, results, focus_first);
            }
        });
    }

    /// Lay out the chosen inventory in catalogue or Featured order. With no card to lay out (`template.list` failed, and the notice says why) the Blank drawing tile of
    /// the Home page stays: a blank drawing needs no list.
    fn template_tiles(&mut self, ui: &mut Ui, t: &Tokens, cards: Vec<&Card>, focus_first: bool) {
        if cards.is_empty() {
            let (tile, _) = ui.allocate_exact_size(vec2(TILE_W, TILE_H), Sense::hover());
            self.blank_tile(ui, t, tile);
            return;
        }
        let count = cards.len();
        let width = ui.available_width().max(TILE_W);
        let columns = (((width + GAP) / (TILE_W + GAP)).floor() as usize).max(1);
        let rows = count.div_ceil(columns);
        let (grid, _) = ui.allocate_exact_size(vec2(width, rows as f32 * (TILE_H + GAP) - GAP), Sense::hover());
        let cell = |n: usize| {
            Rect::from_min_size(grid.min + vec2((n % columns) as f32 * (TILE_W + GAP), (n / columns) as f32 * (TILE_H + GAP)), vec2(TILE_W, TILE_H))
        };
        let enabled = self.command_enabled("file.new").is_ok();
        for (n, card) in cards.into_iter().enumerate() {
            let key = if card.id == "blank_drawing" { "blank".to_owned() } else { format!("template.{}", card.id) };
            if n == 0 && focus_first && enabled {
                let id = ui.scope_id().with(("new_tile", &key));
                ui.memory_mut(|memory| memory.request_focus(id));
            }
            let words = if card.description.is_empty() { card.name.clone() } else { format!("{}: {}", card.name, card.description) };
            let picture = |painter: &Painter, pic: Rect, _: &Tokens| paint_preview(painter, pic, card);
            if self.tile(ui, t, cell(n), &key, &card.name, Some(&card.category), &words, enabled, picture) {
                self.ui.new_page.detail = Some(card.id.clone());
                self.ui.new_page.units = None;
                self.ui.new_page.variant = None;
            }
        }
    }

    /// One tile of the gallery: its picture over its name, and under that its category when it has one. → whether it was pressed.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn tile(
        &mut self,
        ui: &mut Ui,
        t: &Tokens,
        r: Rect,
        key: &str,
        title: &str,
        category: Option<&str>,
        hover: &str,
        enabled: bool,
        picture: impl FnOnce(&Painter, Rect, &Tokens),
    ) -> bool {
        let resp = ui.interact(r, ui.scope_id().with(("new_tile", key)), if enabled { Sense::click() } else { Sense::hover() });
        widgets::name_button(&resp, enabled, title);
        if resp.gained_focus() {
            resp.scroll_to_me(None);
        }
        let painter = ui.painter();
        let border = if (resp.hovered() || resp.has_focus()) && enabled { Stroke::new(2.0, t.accent) } else { Stroke::new(1.0, t.tile_border) };
        painter.rect(r, CornerRadius::same(6), t.backstage_tile, border, StrokeKind::Inside);
        // Room for the frame at 128 by 96 points, clear of the tile's border above and of the name below.
        picture(painter, Rect::from_center_size(pos2(r.center().x, r.top() + 57.0), vec2(TILE_W - 24.0, 96.0)), t);
        let font = theme::font(size::LABEL + 1.0);
        let max = TILE_W - 16.0;
        let name = fitted(ui, title, &font, max);
        ui.painter().text(pos2(r.center().x, r.bottom() - 36.0), Align2::CENTER_CENTER, name, font, t.text);
        if let Some(category) = category {
            let small = theme::font(size::LABEL);
            let words = fitted(ui, category, &small, max);
            ui.painter().text(pos2(r.center().x, r.bottom() - 17.0), Align2::CENTER_CENTER, words, small, t.text_dim);
        }
        let element = format!("backstage.tile.{key}");
        self.keytips_row(&element, resp.id, enabled);
        self.note(element, r, enabled);
        resp.menu_tip(tip(hover, enabled)).clicked() && enabled
    }
}

impl DiacraftApp {
    /// `window.templateDetail`: opens the File view on New with the detail of the template named (an id of `template.list`), or goes back to the gallery with `close`.
    pub(crate) fn template_detail_command(&mut self, p: &serde_json::Map<String, Value>) -> diacraft_engine::Result<()> {
        let bad = |msg: String| diacraft_engine::EngineError::BadParams { cmd: "window.templateDetail".to_owned(), msg };
        if matches!(p.get("close"), Some(Value::Bool(true))) {
            self.close_wizard();
            self.ui.new_page.detail = None;
            return Ok(());
        }
        let Some(Value::String(id)) = p.get("template") else { return Err(bad("give `template`, or `close: true`".to_owned())) };
        let cards = self.template_cards();
        let Some(card) = cards.iter().find(|c| c.id.eq_ignore_ascii_case(id)) else {
            let ids: Vec<&str> = cards.iter().map(|c| c.id.as_str()).collect();
            return Err(bad(format!("no template `{}`; the templates are: {}", diacraft_engine::shown(id, 32), ids.join(", "))));
        };
        self.close_wizard();
        self.ui.new_page.units = None;
        self.ui.new_page.variant = None;
        self.ui.new_page.tab = NewTab::Templates;
        self.ui.new_page.detail = Some(card.id.clone());
        self.ui.backstage = Some(crate::state::BackstagePage::New);
        Ok(())
    }

    /// The detail of one template in `area` (the gallery's place): its name, its category, its description, a picture of its page, the tiles of its variants where it has some (the
    /// name above is the marked one's) and the **Create** and **Close** buttons.
    /// A wide area puts the picture at the left of the words and a narrow one over them; either way the buttons are under the words and inside the area, which scrolls
    /// when the window is too short for all of it.
    fn template_detail(&mut self, ui: &mut Ui, t: &Tokens, area: Rect, card: &Card) {
        let enabled = self.command_enabled("file.new").is_ok();
        // The units of the last drawing made from a template, where this one has them, else the system's.
        let made = self.ui.new_page.made_units.filter(|made| card.starts.iter().any(|v| v.units == *made));
        let mut selected = self.ui.new_page.units.or(made).unwrap_or(card.units);
        let mut marked = self.ui.new_page.variant.as_deref().and_then(|id| card.choices.iter().position(|(c, _)| c == id)).unwrap_or(0);
        let title = card.choices.get(marked).map_or_else(|| card.name.clone(), |(_, name)| name.clone());
        let mut preview = card.clone();
        if let Some(start) = card.starts.iter().find(|v| v.units == selected) {
            preview.page = start.page;
            preview.accents.clone_from(&start.accents);
        }
        let mut create = false;
        let mut close = false;
        ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
            egui::ScrollArea::vertical().id_salt("new_detail_scroll").auto_shrink([false, false]).show(ui, |ui| {
                let width = ui.available_width().max(1.0);
                let wide = width >= 560.0;
                let side = if wide { 220.0_f32 } else { width.min(220.0) };
                let words_w = if wide { (width - side - 28.0).max(160.0) } else { width };
                let (picture, _) = ui.allocate_exact_size(vec2(side, side * 0.8), Sense::hover());
                ui.painter().rect(picture, CornerRadius::same(6), t.backstage_tile, Stroke::new(1.0, t.tile_border), StrokeKind::Inside);
                paint_preview(ui.painter(), picture.shrink(10.0), &preview);
                self.note("backstage.detail.picture", picture, true);
                let words_at = if wide { pos2(picture.right() + 28.0, picture.top()) } else { pos2(picture.left(), picture.bottom() + 14.0) };
                let words = Rect::from_min_size(words_at, vec2(words_w, 400.0));
                let inner = ui.scope_builder(UiBuilder::new().max_rect(words), |ui| {
                    ui.set_width(words_w);
                    ui.add(egui::Label::new(egui::RichText::new(&title).font(theme::font(size::TAB + 8.0)).color(t.text)).wrap());
                    ui.add_space(2.0);
                    if !card.category.is_empty() {
                        ui.add(egui::Label::new(egui::RichText::new(&card.category).font(theme::font(size::LABEL + 1.0)).color(t.text_dim)).wrap());
                        ui.add_space(8.0);
                    }
                    if !card.description.is_empty() {
                        ui.add(egui::Label::new(egui::RichText::new(&card.description).font(theme::font(size::LABEL + 1.0)).color(t.text)).wrap());
                        ui.add_space(8.0);
                    }
                    for start in &card.starts {
                        let label = match start.units {
                            Units::Metric => "Metric Units",
                            Units::Us => "US Units",
                        };
                        let response = ui.radio_value(&mut selected, start.units, label);
                        self.note(format!("backstage.detail.units.{}", start.units.word()), response.rect, true);
                    }
                    let (w, h) = card.starts.iter().find(|v| v.units == selected).map_or(card.page, |v| v.page);
                    if w > 0.0 && h > 0.0 {
                        let (w, h, unit) = match selected {
                            Units::Metric => {
                                (diacraft_units::Unit::Millimetre.from_internal(w), diacraft_units::Unit::Millimetre.from_internal(h), "mm")
                            }
                            Units::Us => (w, h, "in"),
                        };
                        let page = format!("Page {} × {} {unit}", number_words(w), number_words(h));
                        ui.add(egui::Label::new(egui::RichText::new(page).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
                    }
                });
                let mut below = inner.response.rect.bottom().max(picture.bottom()) + 18.0;
                if !card.choices.is_empty() {
                    below = self.variant_tiles(ui, t, pos2(picture.left(), below), width, &card.choices, &mut marked) + 18.0;
                }
                let buttons = Rect::from_min_size(pos2(picture.left(), below), vec2(width.min(260.0), 34.0));
                for (n, (label, key, primary)) in
                    [("Create", "backstage.detail.create", true), ("Close", "backstage.detail.close", false)].into_iter().enumerate()
                {
                    let r = Rect::from_min_size(buttons.min + vec2(n as f32 * 100.0, 0.0), vec2(92.0, 34.0));
                    let usable = enabled || !primary;
                    let text = egui::RichText::new(label).font(theme::font(size::LABEL + 1.0));
                    let mut button = egui::Button::new(text);
                    if primary {
                        button = button.fill(t.accent_soft).stroke(Stroke::new(1.5, t.accent));
                    }
                    let resp = ui.put(r, button.sense(if usable { Sense::click() } else { Sense::hover() }));
                    widgets::name_button(&resp, usable, label);
                    self.note(key, r, usable);
                    if resp.menu_tip(tip(label, usable)).clicked() && usable {
                        if primary { create = true } else { close = true }
                    }
                }
                ui.allocate_rect(Rect::from_min_max(picture.min, pos2(picture.left() + width, buttons.bottom() + 8.0)), Sense::hover());
            });
        });
        self.note("backstage.detail", area, true);
        self.ui.new_page.units = Some(selected);
        self.ui.new_page.variant = card.choices.get(marked).map(|(id, _)| id.clone());
        if create {
            // The detail stays open until the drawing is made: a question about unsaved changes can still be cancelled, and Cancel leaves the detail as it was.
            if let Some(setup) = crate::startup_wizard::Setup::new(self, &card.id, selected, None) {
                self.ui.new_page.wizard = Some(setup);
                self.ui.backstage = None;
            } else {
                // The first variant is the template's own drawing, which needs no word.
                let variant = card.choices.get(marked).filter(|_| marked > 0).map(|(id, _)| id.clone());
                self.ask_then(ui.ctx(), crate::save::Then::Template(card.id.clone(), selected, variant));
            }
        } else if close {
            self.ui.new_page.detail = None;
        }
    }

    /// The variants of a template at `at`, `width` points wide: a row of tiles that wraps, each a small picture over its name. The one marked wears the accent; the one the
    /// pointer is on is highlighted only while it is there. A press marks it. → where the last row ends.
    fn variant_tiles(&mut self, ui: &mut Ui, t: &Tokens, at: Pos2, width: f32, choices: &[(String, String)], marked: &mut usize) -> f32 {
        let tile = vec2(VARIANT_W.min(width), VARIANT_H);
        let columns = (((width + VARIANT_GAP) / (tile.x + VARIANT_GAP)).floor() as usize).max(1);
        let mut bottom = at.y;
        for (n, (id, name)) in choices.iter().enumerate() {
            let step = vec2((n % columns) as f32 * (tile.x + VARIANT_GAP), (n / columns) as f32 * (tile.y + VARIANT_GAP));
            let r = Rect::from_min_size(at + step, tile);
            let resp = ui.interact(r, ui.scope_id().with(("new_variant", id)), Sense::click());
            if resp.clicked() {
                *marked = n;
                ui.ctx().request_repaint();
            }
            if resp.gained_focus() {
                resp.scroll_to_me(None);
            }
            let on = *marked == n;
            widgets::name_toggle(&resp, true, on, name);
            let lit = resp.hovered() || resp.has_focus();
            let border = if on || lit { Stroke::new(if on { 2.0 } else { 1.0 }, t.accent) } else { Stroke::new(1.0, t.tile_border) };
            let fill = if on || lit { t.accent_soft } else { t.backstage_tile };
            ui.painter().rect(r, CornerRadius::same(6), fill, border, StrokeKind::Inside);
            let picture = Rect::from_min_size(r.min + vec2(10.0, 8.0), vec2((r.width() - 20.0).max(1.0), 52.0));
            variant_picture(ui.painter(), picture, id, t);
            let mut job = LayoutJob::simple(name.clone(), theme::font(size::LABEL), t.text, (r.width() - 8.0).max(1.0));
            job.halign = egui::Align::Center;
            let words = ui.fonts_mut(|fonts| fonts.layout_job(job));
            ui.painter().galley(pos2(r.center().x, picture.bottom() + 6.0), words, t.text);
            self.note(format!("backstage.detail.variant.{id}"), r, true);
            resp.menu_tip(tip(name, true));
            bottom = r.bottom();
        }
        bottom
    }
}

/// The picture of a variant of the cross-functional flowchart: its lanes, each with its title strip, and a few steps joined across them.
fn variant_picture(painter: &Painter, area: Rect, id: &str, t: &Tokens) {
    let ink = Stroke::new(1.0, t.text_dim);
    let vertical = id == "vertical";
    let lanes: u8 = if vertical { 4 } else { 3 };
    painter.rect(area, CornerRadius::ZERO, t.backstage_tile, ink, StrokeKind::Inside);
    for i in 0..lanes {
        let (from, to) = (f32::from(i) / f32::from(lanes), f32::from(i + 1) / f32::from(lanes));
        let lane = if vertical {
            Rect::from_min_max(pos2(area.left() + from * area.width(), area.top()), pos2(area.left() + to * area.width(), area.bottom()))
        } else {
            Rect::from_min_max(pos2(area.left(), area.top() + from * area.height()), pos2(area.right(), area.top() + to * area.height()))
        };
        painter.rect_stroke(lane, CornerRadius::ZERO, ink, StrokeKind::Inside);
        let strip = if vertical { vec2(lane.width(), 6.0) } else { vec2(8.0, lane.height()) };
        painter.rect_filled(Rect::from_min_size(lane.min, strip), CornerRadius::ZERO, t.accent);
    }
    // Each step as shares of the picture: its left, its top, its width and its height.
    let steps: &[[f32; 4]] = match id {
        "vertical" => &[[0.04, 0.2, 0.17, 0.16], [0.29, 0.42, 0.17, 0.16], [0.54, 0.62, 0.17, 0.16], [0.79, 0.8, 0.17, 0.16]],
        "shared_process" => &[[0.18, 0.08, 0.17, 0.18], [0.44, 0.1, 0.17, 0.48], [0.72, 0.74, 0.17, 0.18]],
        "horizontal" => &[[0.18, 0.08, 0.17, 0.18], [0.44, 0.41, 0.17, 0.18], [0.72, 0.74, 0.17, 0.18]],
        _ => &[[0.26, 0.08, 0.17, 0.18], [0.64, 0.41, 0.17, 0.18]],
    };
    let at = |s: &[f32; 4]| {
        let min = pos2(area.left() + s[0] * area.width(), area.top() + s[1] * area.height());
        Rect::from_min_size(min, vec2(s[2] * area.width(), s[3] * area.height()))
    };
    for pair in steps.windows(2) {
        if let [a, b] = pair {
            painter.line_segment([at(a).center(), at(b).center()], ink);
        }
    }
    for step in steps {
        painter.rect(at(step), CornerRadius::same(1), t.accent_soft, Stroke::new(1.0, t.accent), StrokeKind::Inside);
    }
    // The template's own drawing has its separators.
    if !matches!(id, "horizontal" | "shared_process" | "vertical") {
        let x = area.center().x;
        painter.line_segment([pos2(x, area.top()), pos2(x, area.bottom())], ink);
    }
}

/// A length in inches as words: whole when it is, else to two places with no trailing zero.
fn number_words(v: f64) -> String {
    if (v - v.round()).abs() < 1.0e-9 { format!("{}", v.round() as i64) } else { format!("{}", (v * 100.0).round() / 100.0) }
}

/// A template's picture, fitted into `area`: the Quayside Folio frame with, in its window, the template's own picture (a diagram of its kind made of its own
/// masters, drawn with no words when it was built: [`template_previews`]), or, for a template with none, the diagram the frame's design
/// gives it, or the plain picture of its category.
fn paint_preview(painter: &Painter, area: Rect, card: &Card) {
    if card.id == "blank_drawing" {
        let page = Rect::from_center_size(area.center(), vec2(area.height() * 0.52, area.height() * 0.76));
        painter.rect(page, CornerRadius::ZERO, folio::PAPER, Stroke::new(1.0, folio::INK), StrokeKind::Inside);
        return;
    }
    if template_previews::png(&card.id).is_some() {
        let Some((window, ink)) = template_art::paint_empty(painter, area) else { return };
        // A picture that does not read leaves the plain picture in its place.
        if !template_previews::paint(painter, window, &card.id) {
            plain(painter, window, card, ink);
        }
        return;
    }
    if let Some(subject) = template_art::subject_for(&card.id, &card.category) {
        template_art::paint(painter, area, subject);
        return;
    }
    let Some((window, ink)) = template_art::paint_empty(painter, area) else { return };
    plain(painter, window, card, ink);
}

/// The plain picture of a template in the frame's `window`: boxes in the colours of the template's theme, where it has one (the first for a shape's fill, the
/// second for the second shape's).
fn plain(painter: &Painter, window: Rect, card: &Card, ink: Stroke) {
    let colour = |n: usize, fallback: egui::Color32| card.accents.get(n).map_or(fallback, |(r, g, b)| theme::document_colour(*r, *g, *b));
    let inner = window.shrink2(vec2(window.width() * 0.16, window.height() * 0.14));
    boxes(painter, inner, colour(0, folio::MIST), colour(1, folio::TEAL), ink);
}

/// Two boxes side by side joined by a line, and a third under them.
fn boxes(painter: &Painter, inner: Rect, first: egui::Color32, second: egui::Color32, ink: Stroke) {
    let (w, h) = (inner.width() * 0.38, inner.height() * 0.32);
    let left = Rect::from_min_size(inner.left_top(), vec2(w, h));
    let right = Rect::from_min_size(pos2(inner.right() - w, inner.top()), vec2(w, h));
    let low = Rect::from_min_size(pos2(inner.center().x - w / 2.0, inner.bottom() - h), vec2(w, h));
    painter.line_segment([left.right_center(), right.left_center()], ink);
    painter.line_segment([left.center_bottom(), pos2(left.center().x, low.center().y)], ink);
    painter.line_segment([pos2(left.center().x, low.center().y), low.left_center()], ink);
    painter.rect(left, CornerRadius::same(2), first, ink, StrokeKind::Inside);
    painter.rect(right, CornerRadius::same(2), second, ink, StrokeKind::Inside);
    painter.rect(low, CornerRadius::same(2), first, ink, StrokeKind::Inside);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hex_colour_is_read_and_anything_else_is_not() {
        assert_eq!(parse_hex("#336699"), Some((0x33, 0x66, 0x99)));
        assert_eq!(parse_hex("#FFffFF"), Some((255, 255, 255)));
        for bad in ["336699", "#33669", "#3366999", "#gg0000", "", "#", "#33 699"] {
            assert_eq!(parse_hex(bad), None, "{bad:?}");
        }
    }

    /// A pair of digits is two hexadecimal digits, and not a sign and one digit: `u8::from_str_radix` takes `+f` for 15, so `#+f+f+f` was read as a grey (
    /// the counterexample of `a_tiles_colour_is_read_exactly_from_a_hash_and_six_hexadecimal_digits`).
    #[test]
    fn a_sign_among_the_digits_is_no_colour() {
        for bad in ["#+f+f+f", "#+0+0+0", "#33+699", "#3366+9", "#-1-1-1"] {
            assert_eq!(parse_hex(bad), None, "{bad:?}");
        }
    }

    /// The cards follow the engine's list: its order, names, categories and page shapes, with the colours of the template's theme and none for a template with no theme;
    /// an entry without an id or a name is left out and a list that is no list is empty.
    #[test]
    fn the_cards_follow_the_engines_list() {
        let list = json!({"templates": [
            {"id": "a", "name": "Alpha", "category": "General", "description": "d", "page": {"width": 11.0, "height": 8.5}, "theme": null},
            {"id": "b", "name": "Beta", "category": "Flowchart", "description": "e", "page": {"width": 8.5, "height": 11.0}, "theme": {"id": "t1", "name": "T", "variant": 0}},
            {"name": "No id"},
            {"id": "c"},
        ]});
        let themes = json!({"themes": [{"id": "t1", "colours": {"accents": ["#102030", "#405060", "#708090", "#a0b0c0"]}}, {"id": "t2", "colours": {"accents": ["#000000"]}}]});
        let cards = cards_from(&list, Some(&themes));
        assert_eq!(cards.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
        assert_eq!((cards[0].name.as_str(), cards[0].category.as_str(), cards[0].page), ("Alpha", "General", (11.0, 8.5)));
        assert!(cards[0].accents.is_empty(), "no theme, no colours");
        assert_eq!(cards[1].accents, [(0x10, 0x20, 0x30), (0x40, 0x50, 0x60), (0x70, 0x80, 0x90)], "the first three accents of the theme");
        assert_eq!(cards_from(&list, None)[1].accents, [], "and none when the themes could not be listed");
        assert!(cards_from(&json!({}), None).is_empty() && cards_from(&json!({"templates": 3}), None).is_empty());
    }

    /// A gallery is capped: a list of thousands is cut at the most the page shows.
    #[test]
    fn the_list_is_capped() {
        let many: Vec<Value> = (0..MAX_TEMPLATES + 40).map(|n| json!({"id": format!("t{n}"), "name": format!("T{n}")})).collect();
        assert_eq!(cards_from(&json!({ "templates": many }), None).len(), MAX_TEMPLATES);
    }

    /// CodeRabbit s5-13 #8: a `template.list` that fails leaves no card. The New page still offers its Blank drawing tile, which starts a blank drawing.
    #[test]
    fn a_failed_template_list_leaves_the_blank_drawing_tile() {
        let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
        // What a failed `template.list` leaves: no card.
        app.ui.new_page.cards = Some(Arc::new(Vec::new()));
        app.ui.backstage = Some(crate::state::BackstagePage::New);
        let mut window = egui_kittest::Harness::builder().with_size([1200.0, 800.0]).build_eframe(|_| app);
        window.run_steps(4);
        for tab in [NewTab::Templates, NewTab::Featured] {
            window.state_mut().ui.new_page.tab = tab;
            window.run_steps(3);
            let tile = window.state().element("backstage.tile.blank").unwrap_or_else(|| panic!("{}: no Blank drawing tile", tab.heading()));
            assert!(tile.enabled, "{}", tab.heading());
        }
        let at = window.state().element("backstage.tile.blank").unwrap().rect.center();
        window.input_mut().events.push(egui::Event::PointerMoved(at));
        window.run_steps(2);
        for pressed in [true, false] {
            window.input_mut().events.push(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            window.run_steps(1);
        }
        window.run_steps(3);
        assert!(window.state().ui.backstage.is_none(), "the File view closes");
        assert!(window.state().session().document().is_some(), "on a new drawing");
    }
}

#[cfg(kani)]
mod kani_proofs;
