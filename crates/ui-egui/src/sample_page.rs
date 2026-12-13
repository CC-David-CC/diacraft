//! File > New > Sample Diagrams: a tile for each of the engine's sample diagrams, its picture drawn from the drawing
//! its script makes, and an information pane at the right with the sample's description and **Open**, which makes a new unsaved drawing (`file.new {sample}`).
//!
//! The pictures are drawn once for the window, one in a frame, so that the page is never held up by the five scripts together.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_engine::sample;
use diacraft_engine::stencil::Units;
use diacraft_render::{Renderer, View};
use egui::{ColorImage, Context, CornerRadius, Painter, Rect, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, UiBuilder, pos2, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::save::Then;
use crate::theme::{self, Tokens, folio, size};
use crate::widgets::{self, tip};

/// A tile's size and the gap between tiles, in points: those of the templates' tiles.
const TILE_W: f32 = 156.0;
const TILE_H: f32 = 156.0;
const GAP: f32 = 18.0;
/// The room a tile's picture has, in points (the tiles' own, `new_page.rs`).
const PICTURE: egui::Vec2 = vec2(TILE_W - 24.0, 96.0);
/// The width of the information pane, and the narrowest page that keeps the tiles beside it.
const PANE_W: f32 = 300.0;
const WIDE: f32 = 640.0;
/// The tallest the information pane is, in points.
const PANE_MAX_H: f32 = 330.0;
/// The most samples the page lists: the list is the engine's.
const MAX_SAMPLES: usize = 64;

/// A sample as a tile shows it: what `sample.list` says of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SampleCard {
    pub id: String,
    pub name: String,
    pub description: String,
}

/// What the window remembers of the Sample Diagrams page.
#[derive(Default)]
pub struct SamplePageState {
    cards: Option<Arc<Vec<SampleCard>>>,
    /// The id of the sample whose information pane is open.
    pub selected: Option<String>,
    /// The tiles' pictures by sample, at the pixels they were drawn at: `None` for one that could not be drawn, which is not tried again.
    pictures: HashMap<(String, u32), Option<TextureHandle>>,
    renderer: Option<Box<Renderer>>,
}

impl SamplePageState {
    /// How many samples have had their picture drawn (or found that it cannot be).
    pub fn pictures_kept(&self) -> usize {
        self.pictures.len()
    }
}

/// The cards `sample.list` answers with. An entry that has no `id` or no `name` is left out.
pub(crate) fn cards_from(list: &Value) -> Vec<SampleCard> {
    let Some(entries) = list.get("samples").and_then(Value::as_array) else { return Vec::new() };
    entries
        .iter()
        .take(MAX_SAMPLES)
        .filter_map(|entry| {
            let text = |key: &str| entry.get(key).and_then(Value::as_str).map(str::to_owned);
            Some(SampleCard { id: text("id")?, name: text("name")?, description: text("description").unwrap_or_default() })
        })
        .collect()
}

/// The picture of the sample `id`: the drawing its script makes, its first page fitted into `pixels` across, or `None` when it cannot be drawn.
fn draw_picture(app: &DiacraftApp, ctx: &Context, renderer: &mut Renderer, id: &str, pixels: u32) -> Option<TextureHandle> {
    let found = sample::find(id)?;
    let script = sample::parse(found.script).ok()?;
    let doc = sample::build(app.session().budget(), &script, Units::Us).ok()?;
    let page = doc.first_foreground_page()?.id;
    let (width, height) = diacraft_render::page_paper_size(&doc, page)?;
    let across = f64::from(pixels) / width.max(0.01);
    let down = f64::from(pixels) * f64::from(PICTURE.y / PICTURE.x) / height.max(0.01);
    let view = View::fit_page(&doc, page, across.min(down))?;
    let rendered = renderer.render(&doc, page, &view);
    let size = [usize::try_from(rendered.width).ok()?, usize::try_from(rendered.height).ok()?];
    if size[0] == 0 || size[1] == 0 || rendered.rgba_premul.len() != size[0].checked_mul(size[1])?.checked_mul(4)? {
        return None;
    }
    let image = ColorImage::from_rgba_premultiplied(size, &rendered.rgba_premul);
    Some(ctx.load_texture(format!("sample-tile-{id}-{pixels}"), image, TextureOptions::LINEAR))
}

/// A sample's picture, fitted into `area`: the paper and the drawing on it, or the paper alone while it is being drawn.
fn paint_picture(painter: &Painter, area: Rect, tint: egui::Color32, picture: Option<&TextureHandle>) {
    let drawn = picture.map_or(vec2(PICTURE.y * 11.0 / 8.5, PICTURE.y), |p| p.size_vec2());
    let fit = (area.size() / drawn.max(vec2(1.0, 1.0))).min_elem();
    let paper = Rect::from_center_size(area.center(), drawn * fit);
    painter.rect(paper, CornerRadius::ZERO, folio::PAPER, Stroke::new(1.0, folio::INK), StrokeKind::Outside);
    if let Some(picture) = picture {
        painter.image(picture.id(), paper, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
    }
}

impl DiacraftApp {
    /// How many samples have had their tile's picture drawn.
    pub fn sample_pictures_kept(&self) -> usize {
        self.ui.new_page.samples.pictures_kept()
    }

    /// The samples the engine lists, read once for the window.
    pub(crate) fn sample_cards(&mut self) -> Arc<Vec<SampleCard>> {
        if let Some(cards) = &self.ui.new_page.samples.cards {
            return cards.clone();
        }
        let cards = match self.execute("sample.list", &json!({})) {
            Ok(list) => cards_from(&list),
            Err(e) => {
                self.set_notice(&e.to_string());
                Vec::new()
            }
        };
        let cards = Arc::new(cards);
        self.ui.new_page.samples.cards = Some(cards.clone());
        cards
    }

    /// Draws the picture of the first sample that has none yet and asks for another frame while one is left.
    fn draw_next_sample(&mut self, ctx: &Context, cards: &[SampleCard], pixels: u32) {
        let waiting =
            |app: &Self| cards.iter().find(|c| !app.ui.new_page.samples.pictures.contains_key(&(c.id.clone(), pixels))).map(|c| c.id.clone());
        let Some(id) = waiting(self) else {
            self.ui.new_page.samples.renderer = None;
            return;
        };
        let mut renderer = self.ui.new_page.samples.renderer.take().unwrap_or_else(|| Box::new(Renderer::new()));
        let picture = draw_picture(self, ctx, &mut renderer, &id, pixels);
        self.ui.new_page.samples.pictures.insert((id, pixels), picture);
        if waiting(self).is_some() {
            self.ui.new_page.samples.renderer = Some(renderer);
            ctx.request_repaint();
        }
    }

    /// The Sample Diagrams page in `area`: the tiles, and beside them (or, in a narrow window, in their place) the information pane of the one chosen.
    pub(crate) fn sample_page(&mut self, ui: &mut Ui, t: &Tokens, area: Rect) {
        let cards = self.sample_cards();
        if cards.is_empty() {
            return;
        }
        let scale = ui.ctx().pixels_per_point();
        // A scale that is not a number draws at one pixel to the point: no NaN reaches the cast.
        let pixels = (PICTURE.x * if scale.is_finite() { scale } else { 1.0 }).round().clamp(64.0, 1024.0) as u32;
        self.draw_next_sample(ui.ctx(), &cards, pixels);
        let selected = self.ui.new_page.samples.selected.clone().and_then(|id| cards.iter().find(|c| c.id == id).cloned());
        if selected.is_none() {
            self.ui.new_page.samples.selected = None;
        }
        let wide = area.width() >= WIDE;
        let gallery = match &selected {
            Some(_) if wide => Some(Rect::from_min_max(area.min, pos2(area.right() - PANE_W - GAP, area.bottom()))),
            Some(_) => None,
            None => Some(area),
        };
        if let Some(gallery) = gallery {
            ui.scope_builder(UiBuilder::new().max_rect(gallery), |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("sample_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.sample_tiles(ui, t, &cards, pixels));
            });
        }
        if let Some(card) = selected {
            let pane = if wide { Rect::from_min_max(pos2(area.right() - PANE_W, area.top()), area.max) } else { area };
            self.sample_pane(ui, t, pane, &card);
        }
    }

    fn sample_tiles(&mut self, ui: &mut Ui, t: &Tokens, cards: &[SampleCard], pixels: u32) {
        let width = ui.available_width().max(TILE_W);
        let columns = (((width + GAP) / (TILE_W + GAP)).floor() as usize).max(1);
        let rows = cards.len().div_ceil(columns);
        let (grid, _) = ui.allocate_exact_size(vec2(width, rows as f32 * (TILE_H + GAP) - GAP), Sense::hover());
        let enabled = self.command_enabled("file.new").is_ok();
        for (n, card) in cards.iter().enumerate() {
            let at = grid.min + vec2((n % columns) as f32 * (TILE_W + GAP), (n / columns) as f32 * (TILE_H + GAP));
            let tile = Rect::from_min_size(at, vec2(TILE_W, TILE_H));
            let key = format!("sample.{}", card.id);
            let words = format!("{}: {}", card.name, card.description);
            let picture = self.ui.new_page.samples.pictures.get(&(card.id.clone(), pixels)).cloned().flatten();
            let draw = |painter: &Painter, area: Rect, t: &Tokens| paint_picture(painter, area, t.picture_tint, picture.as_ref());
            if self.tile(ui, t, tile, &key, &card.name, None, &words, enabled, draw) {
                self.ui.new_page.samples.selected = Some(card.id.clone());
            }
        }
    }

    /// The information pane of one sample: its name, its description and the **Open** and **Close** buttons.
    fn sample_pane(&mut self, ui: &mut Ui, t: &Tokens, pane: Rect, card: &SampleCard) {
        let enabled = self.command_enabled("file.new").is_ok();
        let (mut open, mut close) = (false, false);
        let width = pane.width().min(PANE_W);
        // The pane is at most PANE_MAX_H tall: a long description scrolls inside it.
        let inside = Rect::from_min_size(pane.min, vec2(width, pane.height().min(PANE_MAX_H)));
        ui.painter().rect(inside, CornerRadius::same(6), t.backstage_tile, Stroke::new(1.0, t.tile_border), StrokeKind::Inside);
        let inner = inside.shrink(14.0);
        ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
            ui.set_width(inner.width().max(1.0));
            // The words scroll and the buttons stay in view; in a narrow pane the two buttons are on two rows.
            let buttons = if inner.width() < 200.0 { 80.0 } else { 40.0 };
            let room = (inner.height() - buttons - 10.0).max(0.0);
            egui::ScrollArea::vertical().id_salt("sample_pane_scroll").max_height(room).auto_shrink([false, true]).show(ui, |ui| {
                ui.add(egui::Label::new(egui::RichText::new(&card.name).font(theme::font(size::TAB + 8.0)).color(t.text)).wrap());
                ui.add_space(8.0);
                ui.add(egui::Label::new(egui::RichText::new(&card.description).font(theme::font(size::LABEL + 1.0)).color(t.text)).wrap());
            });
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                for (label, key, primary) in [("Open", "backstage.sample.open", true), ("Close", "backstage.sample.close", false)] {
                    let usable = enabled || !primary;
                    let mut button = egui::Button::new(egui::RichText::new(label).font(theme::font(size::LABEL + 1.0))).min_size(vec2(92.0, 34.0));
                    if primary {
                        button = button.fill(t.accent_soft).stroke(Stroke::new(1.5, t.accent));
                    }
                    let response = ui.add(button.sense(if usable { Sense::click() } else { Sense::hover() }));
                    widgets::name_button(&response, usable, label);
                    self.note(key, response.rect, usable);
                    if response.menu_tip(tip(label, usable)).clicked() && usable {
                        if primary { open = true } else { close = true }
                    }
                }
            });
        });
        self.note("backstage.sample.detail", inside, true);
        if open {
            // The pane stays open until the drawing is made: the question about unsaved changes can still be cancelled.
            self.ask_then(ui.ctx(), Then::Sample(card.id.clone()));
        } else if close {
            self.ui.new_page.samples.selected = None;
        }
    }

    /// `window.sampleDetail`: opens the File view on New, Sample Diagrams, with the information pane of the sample named (an id of `sample.list`), or closes the pane with `close`.
    pub(crate) fn sample_detail_command(&mut self, p: &serde_json::Map<String, Value>) -> diacraft_engine::Result<()> {
        let bad = |msg: String| diacraft_engine::EngineError::BadParams { cmd: "window.sampleDetail".to_owned(), msg };
        if matches!(p.get("close"), Some(Value::Bool(true))) {
            self.ui.new_page.samples.selected = None;
            return Ok(());
        }
        let Some(Value::String(id)) = p.get("sample") else { return Err(bad("give `sample`, or `close: true`".to_owned())) };
        let cards = self.sample_cards();
        let Some(card) = cards.iter().find(|c| c.id.eq_ignore_ascii_case(id)) else {
            let ids: Vec<&str> = cards.iter().map(|c| c.id.as_str()).collect();
            return Err(bad(format!("no sample `{}`; the samples are: {}", diacraft_engine::shown(id, 32), ids.join(", "))));
        };
        let id = card.id.clone();
        self.close_wizard();
        self.ui.new_page.close_detail();
        self.ui.new_page.tab = crate::new_page::NewTab::Samples;
        self.ui.new_page.samples.selected = Some(id);
        self.ui.backstage = Some(crate::state::BackstagePage::New);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cards_follow_the_engines_list() {
        let list = json!({"samples": [
            {"id": "a", "name": "Alpha", "description": "d"},
            {"name": "No id"},
            {"id": "c"},
            {"id": "b", "name": "Beta"},
        ]});
        let cards = cards_from(&list);
        assert_eq!(cards.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
        assert_eq!((cards[0].name.as_str(), cards[0].description.as_str(), cards[1].description.as_str()), ("Alpha", "d", ""));
        assert!(cards_from(&json!({})).is_empty() && cards_from(&json!({"samples": 1})).is_empty());
        let many: Vec<Value> = (0..MAX_SAMPLES + 9).map(|n| json!({"id": format!("s{n}"), "name": "S"})).collect();
        assert_eq!(cards_from(&json!({ "samples": many })).len(), MAX_SAMPLES);
    }

    /// Every built-in sample draws a picture that shows something: a script that failed would leave a tile with bare paper.
    #[test]
    fn every_sample_draws_a_picture() {
        let app = DiacraftApp::new(diacraft_engine::Session::new(), None);
        let ctx = Context::default();
        let mut renderer = Renderer::new();
        for found in &sample::SAMPLES {
            let picture = draw_picture(&app, &ctx, &mut renderer, found.id, 132).unwrap_or_else(|| panic!("{}: no picture", found.id));
            assert!(picture.size()[0] > 60 && picture.size()[1] > 40, "{}: {:?}", found.id, picture.size());
        }
        assert!(draw_picture(&app, &ctx, &mut renderer, "nothing", 132).is_none());
    }
}
