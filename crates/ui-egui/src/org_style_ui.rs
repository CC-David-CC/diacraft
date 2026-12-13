//! Org Chart > Shapes > Card Styles: the gallery of the default and the twelve style families. Its label
//! and its control id (`OrgChartCardStyles`) are DiaCraft's own: the reference's Change Style is the gallery of the families (owner ruling Q39-B (a), `org_family_ui.rs`).
//!
//! The window is thin: a tile sends `window.orgChartDo {op: "style", value: id}`, which runs `orgchart.change_style` on the page on view. The list and the names are the engine's
//! (`orgchart.styles`), and **a tile's picture is the family itself**, drawn by the renderer from `org_style::sample`: a chart of three cards put through the very command, so a tile cannot
//! show a look the command does not make. The pictures are made the first time the menu opens at a screen's scale and kept until a screen of another scale asks for others.
//!
//! The tile of the family the page wears has the accent's ring and a tint; the tile the keyboard is on has a second ring outside it in the text colour, so that the two are told apart when they
//! are the same tile and when they are not. The menu scrolls and follows the focus in a short window (`widgets::menu_scroll`).

use std::collections::HashMap;

use diacraft_engine::draw::relayout::org_style;
use diacraft_render::{Renderer, View};
use egui::{
    ColorImage, Context, CornerRadius, EventFilter, Id, Key, Modifiers, Rect, RichText, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui,
    pos2, vec2,
};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::ribbon::controls::{Cx, chosen};
use crate::theme::{self, size};
use crate::widgets;

/// The tiles in a row of the gallery, a tile's size in points, and the height of the picture in it.
const COLUMNS: usize = 4;
const TILE: egui::Vec2 = vec2(96.0, 76.0);
const PICTURE_HEIGHT: f32 = 58.0;
const GAP: f32 = 6.0;

/// The width the menu has for its tiles, in points.
pub(crate) const WIDTH: f32 = COLUMNS as f32 * TILE.x + (COLUMNS as f32 - 1.0) * GAP + 16.0;

/// What the window keeps of the gallery: the families as the engine lists them and the pictures of the tiles, by id and by the pixels they were drawn at (one set of
/// pixels at a time).
#[derive(Default)]
pub struct Gallery {
    list: Vec<(String, String)>,
    /// Why the list could not be read: the next opening asks again and the menu says why meanwhile.
    error: Option<String>,
    pictures: HashMap<(String, u32), TextureHandle>,
}

impl Gallery {
    /// The menu closed after a failed list: the next opening asks the engine again.
    pub(crate) fn forget_failure(&mut self) {
        if self.error.take().is_some() {
            self.list.clear();
        }
    }
}

impl std::fmt::Debug for Gallery {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Gallery").field("list", &self.list.len()).field("error", &self.error).field("pictures", &self.pictures.len()).finish()
    }
}

/// The picture of the family `id`, `width` pixels wide, or `None` when it could not be drawn.
fn draw_picture(ctx: &Context, renderer: &mut Renderer, id: &str, width: u32) -> Option<TextureHandle> {
    let doc = org_style::sample(id).ok()?;
    let page = doc.first_foreground_page()?.id;
    let view = View::fit_page(&doc, page, f64::from(width) / org_style::SAMPLE_WIDTH)?;
    let rendered = renderer.render(&doc, page, &view);
    let size = [usize::try_from(rendered.width).ok()?, usize::try_from(rendered.height).ok()?];
    if rendered.rgba_premul.len() != size[0].checked_mul(size[1])?.checked_mul(4)? {
        return None;
    }
    let image = ColorImage::from_rgba_premultiplied(size, &rendered.rgba_premul);
    Some(ctx.load_texture(format!("org-style-tile-{id}-{width}"), image, TextureOptions::LINEAR))
}

impl DiacraftApp {
    /// The families the engine lists, asked once, after the default. A failure is not kept as the list: the next opening asks again.
    fn org_style_list(&mut self) -> Vec<(String, String)> {
        if self.ui.org_styles.list.is_empty() {
            let mut list = vec![(org_style::DEFAULT.to_owned(), "Default".to_owned())];
            match self.session.execute("orgchart.styles", &json!({})) {
                Ok(answer) => {
                    for style in answer["styles"].as_array().into_iter().flatten() {
                        if let (Some(id), Some(name)) = (style["id"].as_str(), style["name"].as_str()) {
                            list.push((id.to_owned(), name.to_owned()));
                        }
                    }
                    self.ui.org_styles.error = None;
                }
                Err(e) => self.ui.org_styles.error = Some(e.to_string()),
            }
            self.ui.org_styles.list = list;
        }
        self.ui.org_styles.list.clone()
    }

    /// The picture of the tile of family `id` at `width` pixels, drawn when it is not kept.
    fn org_style_picture(&mut self, ctx: &Context, renderer: &mut Option<Renderer>, id: &str, width: u32) -> Option<TextureHandle> {
        let key = (id.to_owned(), width);
        if let Some(kept) = self.ui.org_styles.pictures.get(&key) {
            return Some(kept.clone());
        }
        // A zoom or a screen of another scale asks for another width: the pictures of the width before are let go, so that the cache holds one set.
        self.ui.org_styles.pictures.retain(|(_, kept), _| *kept == width);
        let made = draw_picture(ctx, renderer.get_or_insert_with(Renderer::new), id, width)?;
        self.ui.org_styles.pictures.insert(key, made.clone());
        Some(made)
    }
}

/// One tile.
struct Tile<'a> {
    id: &'a str,
    name: &'a str,
    picture: Option<TextureHandle>,
    current: bool,
}

fn tile(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, enabled: bool, spec: &Tile<'_>) -> Id {
    let (rect, resp) = ui.allocate_exact_size(TILE, if enabled { Sense::click() } else { Sense::hover() });
    widgets::name_toggle(&resp, enabled, spec.current, spec.name);
    let t = &cx.t;
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(3), if spec.current { t.accent_soft } else { t.input_fill });
    let picture_box = Rect::from_min_size(rect.min + vec2(2.0, 2.0), vec2(rect.width() - 4.0, PICTURE_HEIGHT - 2.0));
    if let Some(picture) = &spec.picture {
        if enabled {
            // A quiet tile shows no picture, only the quiet fill, as the Themes tiles do.
            painter.image(picture.id(), picture_box, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), t.picture_tint);
        } else {
            painter.rect_filled(picture_box, CornerRadius::same(2), t.icon_fill_disabled);
        }
    }
    let colour = if enabled { t.text } else { t.text_disabled };
    painter.text(pos2(rect.center().x, rect.bottom() - 9.0), egui::Align2::CENTER_CENTER, spec.name, theme::font(size::LABEL), colour);
    let ring = if spec.current {
        Stroke::new(2.0, t.accent)
    } else if resp.hovered() && enabled {
        Stroke::new(1.5, t.accent_hover)
    } else {
        Stroke::new(1.0, t.input_border)
    };
    painter.rect_stroke(rect, CornerRadius::same(3), ring, StrokeKind::Inside);
    // The tile the keyboard is on: a ring of the text colour outside the other, so that it is not taken for the mark of the family the page wears.
    if enabled && resp.has_focus() {
        painter.rect_stroke(rect, CornerRadius::same(4), Stroke::new(2.0, t.text), StrokeKind::Outside);
    }
    resp.clone().menu_tip(if enabled { spec.name.to_owned() } else { format!("{} (the drawing has no org chart)", spec.name) });
    app.note(format!("menu.orgchart.style.{}", spec.id), rect, enabled);
    if resp.clicked() && enabled {
        app.run_ribbon_params(ui.ctx(), "window.orgChartDo", &json!({"op": "style", "value": spec.id}));
        chosen(app, ui);
    }
    resp.id
}

/// Where the keyboard's focus goes from the tile `at` of `count` tiles in rows of [`COLUMNS`] for an arrow `key`: Left and Right go along the tiles, Up and Down between the rows (to the
/// last tile when the row below is short), and a key that leads out of the grid stays.
fn walked(at: usize, count: usize, key: Key) -> usize {
    let last = count.saturating_sub(1);
    match key {
        Key::ArrowLeft => at.saturating_sub(1),
        Key::ArrowRight => at.saturating_add(1).min(last),
        Key::ArrowUp => at.checked_sub(COLUMNS).unwrap_or(at),
        Key::ArrowDown if at / COLUMNS < last / COLUMNS => at.saturating_add(COLUMNS).min(last),
        _ => at,
    }
}

/// Walks the tiles by the arrow keys while one has the focus, and keeps the keys from the page behind. The focus moves in the order of the grid, not by where egui finds the nearest widget.
fn walk(ui: &mut Ui, tiles: &[Id]) {
    let Some(focused) = ui.memory(|m| m.focused()) else { return };
    let Some(at) = tiles.iter().position(|id| *id == focused) else { return };
    let filter = EventFilter { horizontal_arrows: true, vertical_arrows: true, ..EventFilter::default() };
    ui.memory_mut(|m| m.set_focus_lock_filter(focused, filter));
    for key in [Key::ArrowLeft, Key::ArrowRight, Key::ArrowUp, Key::ArrowDown] {
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, key))
            && let Some(next) = tiles.get(walked(at, tiles.len(), key)).filter(|next| **next != focused)
        {
            ui.memory_mut(|m| m.request_focus(*next));
            ui.ctx().request_repaint();
            return;
        }
    }
}

/// The inside of the Card Styles menu: the default and the twelve style families, four across.
pub(crate) fn gallery_menu(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx) {
    let enabled = app.command_enabled("orgchart.change_style").is_ok();
    let worn: Option<Value> = app.org_state().get("style").cloned();
    let worn = worn.as_ref().and_then(Value::as_str).map(str::to_owned);
    let list = app.org_style_list();
    // The pixels a picture takes on this screen, so that it is as sharp as the screen is.
    let pixels = ((TILE.x - 4.0) * ui.ctx().pixels_per_point()).round().clamp(32.0, 512.0) as u32;
    let mut renderer = None;
    let mut tiles = Vec::with_capacity(list.len());
    for (id, name) in &list {
        let picture = app.org_style_picture(ui.ctx(), &mut renderer, id, pixels);
        tiles.push(Tile { id, name, picture, current: worn.as_deref() == Some(id.as_str()) });
    }
    ui.label(RichText::new("Styles").font(theme::font(size::LABEL)).color(cx.t.text_dim));
    if let Some(error) = app.ui.org_styles.error.clone() {
        ui.add_space(2.0);
        let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(cx.t.notice_text)).wrap());
        app.note("menu.orgchart.style.error", said.rect, true);
        ui.add_space(2.0);
    }
    let mut ids = Vec::with_capacity(tiles.len());
    for row in tiles.chunks(COLUMNS) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for spec in row {
                ids.push(tile(app, ui, cx, enabled, spec));
            }
        });
        ui.add_space(4.0);
    }
    walk(ui, &ids);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrows_walk_the_grid_and_stay_inside_it() {
        // 13 tiles in rows of 4: the last row holds one.
        assert_eq!((walked(0, 13, Key::ArrowRight), walked(0, 13, Key::ArrowLeft), walked(0, 13, Key::ArrowUp)), (1, 0, 0));
        assert_eq!((walked(0, 13, Key::ArrowDown), walked(9, 13, Key::ArrowDown), walked(12, 13, Key::ArrowDown)), (4, 12, 12));
        assert_eq!((walked(12, 13, Key::ArrowRight), walked(12, 13, Key::ArrowUp), walked(3, 13, Key::ArrowRight)), (12, 8, 4));
        assert_eq!((walked(0, 0, Key::ArrowRight), walked(0, 1, Key::ArrowDown)), (0, 0));
    }

    #[test]
    fn a_failed_list_is_asked_again_on_the_next_opening() {
        let mut gallery = Gallery {
            list: vec![(org_style::DEFAULT.to_owned(), "Default".to_owned())],
            error: Some("the list failed".to_owned()),
            ..Gallery::default()
        };
        gallery.forget_failure();
        assert!(gallery.list.is_empty(), "the list is asked again");
        assert!(gallery.error.is_none(), "and the failure is over");
    }

    /// CodeRabbit s5-13 #7: a zoom draws the pictures at a new width. The set of the width before is let go, so the cache holds one set.
    #[test]
    fn the_cache_holds_the_pictures_of_one_width() {
        let ctx = egui::Context::default();
        let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
        let ids: Vec<String> = app.org_style_list().into_iter().map(|(id, _)| id).take(4).collect();
        assert_eq!(ids.len(), 4);
        let mut renderer = None;
        for width in [64_u32, 80, 96, 64] {
            for id in &ids {
                assert!(app.org_style_picture(&ctx, &mut renderer, id, width).is_some(), "{id} at {width}");
            }
            assert_eq!(app.ui.org_styles.pictures.len(), ids.len(), "after drawing at {width}");
        }
    }
}
