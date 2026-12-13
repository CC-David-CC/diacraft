//! The tiles of the Variants menu's Effects and Connectors sub-menus (the design of the
//! theme schemes).
//!
//! The window is thin: the list is `theme.list`'s `schemes`, so a scheme the engine adds shows with no change here, and a press sends `theme.effects`
//! or `theme.connectors` for the page on view. **A tile's picture is the renderer's picture of the engine's sample** (`theme::scheme_sample`): the page's
//! theme, colours, fonts and variant with the scheme's number, so a tile cannot show a look that a press does not give. The tile of the page's own scheme
//! is marked (a page whose scheme is none of the list marks none), and a tile under the pointer is shown on the page (`theme_preview.rs`), except the
//! page's own, a press on which changes nothing.
//!
//! **A picture is made once**, the first time its tile is on view, and kept while what it is made from is the same: the page's seven theme numbers, the
//! drawing's theme parts, the master of the page's custom colour set and the pixels of a tile. Those are looked at once for each revision and page.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_engine::doc::{Document, Master, Theme};
use diacraft_engine::theme::{self as schemes, ListKind, PreviewRequest};
use diacraft_render::{Renderer, View, page_paper_size};
use egui::{Align2, ColorImage, Context, CornerRadius, Rect, RichText, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, pos2, vec2};
use serde_json::{Value, json};

use super::controls::{Cx, chosen};
use super::design::{CAPTION_H, MENU_TILE};
use super::spec::Body;
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::theme::{self, size};
use crate::widgets::{self, label_colour};

/// The tiles in a row where the menu has room for them, and the gap between two.
const COLUMNS: usize = 4;
const GAP: f32 = 6.0;

/// The width the sub-menus have for their tiles, in points.
pub(super) const WIDTH: f32 = COLUMNS as f32 * MENU_TILE.x + (COLUMNS as f32 - 1.0) * GAP + 16.0;

/// Which tiles a menu with this body holds.
pub(super) fn kind_of(body: Body) -> Option<ListKind> {
    match body {
        Body::ThemeEffects => Some(ListKind::Effects),
        Body::ThemeConnectors => Some(ListKind::Connectors),
        _ => None,
    }
}

/// What the pictures are made from. The parts and the master are held, so that one that was replaced is never taken for the one before it.
struct Source {
    numbers: [u32; 7],
    parts: Vec<Arc<Theme>>,
    set: Option<Arc<Master>>,
}

impl Source {
    fn of(doc: &Document, page: u32) -> Option<Source> {
        let numbers = schemes::selection_of(doc, page)?.numbers();
        let set = schemes::set_of_page(doc, page).and_then(|set| doc.masters.iter().find(|m| m.id == set.master).map(Arc::clone));
        Some(Source { numbers, parts: doc.themes.iter().map(Arc::clone).collect(), set })
    }

    fn same(&self, other: &Source) -> bool {
        let set = match (&self.set, &other.set) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        set && self.numbers == other.numbers
            && self.parts.len() == other.parts.len()
            && self.parts.iter().zip(&other.parts).all(|(a, b)| Arc::ptr_eq(a, b))
    }
}

/// What the window keeps of the tiles.
#[derive(Default)]
pub struct SchemeTiles {
    /// The drawing's generation and revision and the page that `source` was last read for.
    read_for: Option<(u64, u64, u32)>,
    source: Option<Source>,
    /// The pixels across a tile that the pictures were made for.
    pixels: u32,
    /// The picture of each tile asked for, by whether it is a Connectors tile and by its scheme: at most two for each scheme of the list. `None`: its
    /// sample could not be made or drawn, which is not tried again while the source is the same.
    pictures: HashMap<(bool, String), Option<TextureHandle>>,
    /// How many pictures were made since the window began: for tests and the window's state.
    made: u64,
}

/// The picture of a sample drawing, as large as a tile of `pixels` across holds it, or `None` when it could not be drawn.
fn draw(ctx: &Context, renderer: &mut Renderer, sample: &Document, pixels: u32, name: String) -> Option<TextureHandle> {
    let page = sample.first_foreground_page()?.id;
    let (width, height) = page_paper_size(sample, page)?;
    let across = f64::from(pixels);
    let down = across * f64::from(MENU_TILE.y) / f64::from(MENU_TILE.x);
    let view = View::fit_page(sample, page, (across / width).min(down / height))?;
    let rendered = renderer.render(sample, page, &view);
    let size = [usize::try_from(rendered.width).ok()?, usize::try_from(rendered.height).ok()?];
    if rendered.rgba_premul.len() != size[0].checked_mul(size[1])?.checked_mul(4)? {
        return None;
    }
    Some(ctx.load_texture(name, ColorImage::from_rgba_premultiplied(size, &rendered.rgba_premul), TextureOptions::LINEAR))
}

impl DiacraftApp {
    /// Lets the pictures go when what they are made from has changed: the page's theme, its parts or colour set, or the screen's scale.
    fn keep_scheme_pictures(&mut self, page: u32, pixels: u32) {
        if self.ui.scheme_tiles.pixels != pixels {
            self.ui.scheme_tiles.pictures.clear();
            self.ui.scheme_tiles.pixels = pixels;
        }
        let key = (self.ui.generation, self.session.revision(), page);
        if self.ui.scheme_tiles.read_for == Some(key) {
            return;
        }
        let source = self.session.document().and_then(|doc| Source::of(doc, page));
        let tiles = &mut self.ui.scheme_tiles;
        tiles.read_for = Some(key);
        if !tiles.source.as_ref().zip(source.as_ref()).is_some_and(|(a, b)| a.same(b)) {
            tiles.pictures.clear();
            tiles.source = source;
        }
    }

    /// The picture of the tile of scheme `id` in the sub-menu of `kind`, made the first time it is asked for.
    fn scheme_picture(&mut self, ctx: &Context, renderer: &mut Option<Renderer>, page: u32, kind: ListKind, id: &str) -> Option<TextureHandle> {
        let key = (kind == ListKind::Connectors, id.to_owned());
        if let Some(kept) = self.ui.scheme_tiles.pictures.get(&key) {
            return kept.clone();
        }
        let pixels = self.ui.scheme_tiles.pixels;
        let name = format!("theme-tile-{kind:?}-{id}");
        let made = self
            .session
            .document()
            .zip(schemes::find_scheme(id))
            .and_then(|(doc, scheme)| schemes::scheme_sample(doc, page, kind, scheme).ok())
            .and_then(|sample| draw(ctx, renderer.get_or_insert_with(Renderer::new), &sample, pixels, name));
        let tiles = &mut self.ui.scheme_tiles;
        tiles.made = tiles.made.saturating_add(u64::from(made.is_some()));
        tiles.pictures.insert(key, made.clone());
        made
    }

    /// How many tile pictures the window has made and how many it keeps, for the window's state.
    pub(crate) fn scheme_tiles_state(&self) -> Value {
        json!({ "made": self.ui.scheme_tiles.made, "kept": self.ui.scheme_tiles.pictures.len() })
    }
}

/// One tile to draw.
struct Tile<'a> {
    /// The element's name, for tests and agents.
    element: String,
    name: &'a str,
    picture: Option<TextureHandle>,
    /// Whether it is the scheme the page has.
    current: bool,
    enabled: bool,
}

/// Draws `tile` and its caption in `cell`, and says what the pointer did on it. The picture is the document's; the outline, the hover and quiet
/// colours are tokens.
fn draw_tile(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, cell: Rect, tile: &Tile<'_>) -> egui::Response {
    let rect = Rect::from_min_size(cell.min, MENU_TILE);
    let resp = ui.interact(rect, ui.scope_id().with(("scheme.tile", &tile.element)), if tile.enabled { Sense::click() } else { Sense::hover() });
    widgets::name_toggle(&resp, tile.enabled, tile.current, tile.name);
    let t = &cx.t;
    let painter = ui.painter();
    // The paper the sample is drawn on, which fills what its picture leaves of the tile.
    painter.rect_filled(rect, CornerRadius::same(3), if tile.enabled { theme::document_colour(255, 255, 255) } else { t.icon_fill_disabled });
    if tile.enabled
        && let Some(picture) = &tile.picture
    {
        let at = Rect::from_center_size(rect.center(), picture.size_vec2() / ui.ctx().pixels_per_point());
        painter.with_clip_rect(rect).image(picture.id(), at, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), t.picture_tint);
    }
    let ring = if tile.current {
        Stroke::new(2.0, t.accent)
    } else if tile.enabled && resp.hovered() {
        Stroke::new(1.5, t.accent_hover)
    } else {
        Stroke::new(1.0, t.input_border)
    };
    painter.rect_stroke(rect, CornerRadius::same(3), ring, StrokeKind::Inside);
    // The tile the keyboard is on: a ring of the text colour outside the other, so that it is not taken for the mark of the page's scheme.
    if tile.enabled && resp.has_focus() {
        painter.rect_stroke(rect, CornerRadius::same(4), Stroke::new(2.0, t.text), StrokeKind::Outside);
    }
    let caption = Rect::from_min_size(pos2(cell.left(), cell.top() + MENU_TILE.y), vec2(MENU_TILE.x, CAPTION_H));
    painter.with_clip_rect(caption).text(
        pos2(caption.center().x, caption.center().y + 1.0),
        Align2::CENTER_CENTER,
        tile.name,
        theme::font(size::GROUP),
        label_colour(t, tile.enabled),
    );
    app.note(&tile.element, rect, tile.enabled);
    resp.clone().menu_tip(if tile.enabled { tile.name.to_owned() } else { format!("{} (apply a theme first)", tile.name) });
    resp
}

/// The inside of the Effects or the Connectors sub-menu: the heading Built-In and a tile for each scheme `theme.list` offers, four across where
/// there is room.
pub(super) fn tiles(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, kind: ListKind) {
    let (command, prefix, held) = match kind {
        ListKind::Effects => ("theme.effects", "effects", app.ui.design.effects),
        ListKind::Connectors => ("theme.connectors", "connectors", app.ui.design.connector_scheme),
    };
    let Some(page) = app.current_page() else { return };
    let enabled = app.command_enabled(command).is_ok();
    let offered = Arc::clone(&app.ui.design.schemes);
    // The pixels a picture takes on this screen, so that it is as sharp as the screen is.
    let pixels = (MENU_TILE.x * ui.ctx().pixels_per_point()).round().clamp(32.0, 512.0) as u32;
    app.keep_scheme_pictures(page, pixels);
    let mut renderer = None;
    ui.label(RichText::new("Built-In").font(theme::font(size::GROUP)).color(cx.t.text_dim));
    let columns = (((ui.available_width() + GAP) / (MENU_TILE.x + GAP)).floor() as usize).clamp(1, COLUMNS);
    for row in offered.chunks(columns) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for entry in row {
                let (cell, _) = ui.allocate_exact_size(vec2(MENU_TILE.x, MENU_TILE.y + CAPTION_H), Sense::hover());
                // A tile below the part of the menu on view has no picture until it is brought into view.
                let picture =
                    (enabled && ui.is_rect_visible(cell)).then(|| app.scheme_picture(ui.ctx(), &mut renderer, page, kind, &entry.id)).flatten();
                let current = enabled && entry.number == held;
                let tile = Tile { element: format!("menu.{prefix}.{}", entry.id), name: &entry.name, picture, current, enabled };
                let resp = draw_tile(app, ui, cx, cell, &tile);
                if enabled && !current && resp.hovered() {
                    let id = entry.id.clone();
                    app.ask_theme_preview(match kind {
                        ListKind::Effects => PreviewRequest::Effects { id },
                        ListKind::Connectors => PreviewRequest::Connectors { id },
                    });
                }
                if enabled && resp.clicked() {
                    app.run_ribbon_params(ui.ctx(), command, &json!({"scheme": entry.id, "page": page}));
                    chosen(app, ui);
                }
            }
        });
    }
}
