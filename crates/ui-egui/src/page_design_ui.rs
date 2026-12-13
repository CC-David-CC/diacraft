//! The Design tab's Backgrounds and Borders & Titles galleries.
//!
//! The window is thin: a tile sends `page.design_background` or `page.design_border` for the page on view, and the blank tile sends it with `none`. The mark of the tile the page shows and
//! the pictures are the engine's.
//!
//! **A tile's picture is the design itself**, drawn by the renderer from `draw::decor::sample`: a page of 4 by 3 inches with the design put on it, its title words left out. So a tile cannot
//! show a design the command does not make, and no picture file is in the program. The pictures are made when a gallery first opens at a screen's scale and are kept.
//!
//! **Background Color** is the last row of the Backgrounds menu. It opens the colour palette of the Fill menu (`ribbon/palette.rs`)
//! beside its row, without No Fill and Fill Options, and a pick sends `format.backgroundColor`, which sends `page.design_background_color` for the page on view. The row is quiet, and its arrow
//! opens nothing, while the page on view shows no background design of DiaCraft's or its design has no ground (**provisional**: the census saw the entry greyed on a blank drawing, and
//! when it is enabled is not known); its tooltip says which. The theme colours it shows are those of the design page the ground is drawn on, since a theme swatch follows that page's theme.

use std::collections::HashMap;

use diacraft_engine::draw::decor::{self, Family, GroundOf};
use diacraft_engine::{EngineError, Result};
use diacraft_render::{Renderer, View};
use egui::{ColorImage, Context, CornerRadius, Rect, RichText, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, pos2, vec2};
use serde_json::{Map, Value, json};

/// The key of Background Color's palette: the parameter `format.backgroundColor` takes the colour under, and the part of the palette's element names (`palette.background_color.*`).
pub(crate) const BACKGROUND_KEY: &str = "background_color";

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::ribbon::controls::{Cx, chosen};
use crate::theme::{self, size};
use crate::widgets;

/// The tiles in a row of a gallery, and a tile's size in points (a page of 4 by 3).
const COLUMNS: usize = 4;
const TILE: egui::Vec2 = vec2(72.0, 54.0);
const GAP: f32 = 6.0;

/// The width a gallery's menu has for its tiles, in points.
pub(crate) const WIDTH: f32 = COLUMNS as f32 * TILE.x + (COLUMNS as f32 - 1.0) * GAP + 16.0;

/// The pictures of the tiles, by design and by the pixels they were drawn at.
#[derive(Default)]
pub struct Pictures {
    kept: HashMap<(Family, &'static str, u32), TextureHandle>,
}

impl Pictures {
    /// How many pictures are kept.
    pub fn len(&self) -> usize {
        self.kept.len()
    }

    /// Whether no picture is kept.
    pub fn is_empty(&self) -> bool {
        self.kept.is_empty()
    }
}

impl std::fmt::Debug for Pictures {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Pictures").field("kept", &self.kept.len()).finish()
    }
}

/// The picture of the design `id` of `family`, `width` pixels wide, or `None` when it could not be drawn.
fn draw_picture(ctx: &Context, renderer: &mut Renderer, family: Family, id: &str, width: u32) -> Option<TextureHandle> {
    let doc = decor::sample(family, id).ok()?;
    let page = doc.first_foreground_page()?.id;
    let view = View::fit_page(&doc, page, f64::from(width) / decor::SAMPLE_WIDTH)?;
    let rendered = renderer.render(&doc, page, &view);
    let size = [usize::try_from(rendered.width).ok()?, usize::try_from(rendered.height).ok()?];
    if rendered.rgba_premul.len() != size[0].checked_mul(size[1])?.checked_mul(4)? {
        return None;
    }
    let image = ColorImage::from_rgba_premultiplied(size, &rendered.rgba_premul);
    Some(ctx.load_texture(format!("design-tile-{id}-{width}"), image, TextureOptions::LINEAR))
}

impl DiacraftApp {
    /// The pictures of the tiles of `family` at `width` pixels, drawing those that are not kept.
    fn design_pictures(&mut self, ctx: &Context, family: Family, width: u32) -> Vec<Option<TextureHandle>> {
        let mut renderer = None;
        let mut out = Vec::with_capacity(decor::designs(family).len());
        for design in decor::designs(family) {
            let key = (family, design.id, width);
            let picture = match self.ui.page_designs.kept.get(&key) {
                Some(picture) => Some(picture.clone()),
                None => {
                    let made = draw_picture(ctx, renderer.get_or_insert_with(Renderer::new), family, design.id, width);
                    if let Some(picture) = &made {
                        self.ui.page_designs.kept.insert(key, picture.clone());
                    }
                    made
                }
            };
            out.push(picture);
        }
        out
    }
}

impl DiacraftApp {
    /// The ground Background Color paints on the page on view, or the words that say why there is none: the engine's, so that the tooltip of the quiet row and the refusal of
    /// the command say the same.
    pub(crate) fn background_ground(&self) -> std::result::Result<GroundOf, String> {
        let doc = self.session.document().ok_or_else(|| "no document open".to_owned())?;
        let page = self.page_on_view().ok_or_else(|| "no page is shown".to_owned())?;
        decor::ground_of(doc, page).map_err(|problem| problem.message)
    }

    /// `format.backgroundColor`: `page.design_background_color` with the colour, for the page on view.
    pub(crate) fn format_background_colour(&mut self, p: &Map<String, Value>) -> Result<()> {
        const ID: &str = "format.backgroundColor";
        let colour = match p.get(BACKGROUND_KEY) {
            Some(Value::String(word)) => word.clone(),
            Some(_) => return Err(EngineError::BadParams { cmd: ID.to_owned(), msg: format!("`{BACKGROUND_KEY}` must be text") }),
            None => return Err(EngineError::BadParams { cmd: ID.to_owned(), msg: format!("missing `{BACKGROUND_KEY}`") }),
        };
        let page = self.page_on_view().ok_or_else(|| EngineError::BadParams { cmd: ID.to_owned(), msg: "no page is shown".to_owned() })?;
        self.execute("page.design_background_color", &json!({ "color": colour, "page": page })).map(|_| ())
    }

    /// Whether the page on view shows the Sketch Paper design.
    fn page_has_paper(&self) -> bool {
        let shown = self.session.document().zip(self.page_on_view()).and_then(|(doc, page)| decor::shown(doc, page).background);
        shown.as_deref() == Some(decor::SKETCH_PAPER)
    }

    /// What the row that runs `format.paper` reads now: Remove Paper on a page that shows the paper, else Add Paper.
    pub fn paper_caption(&self) -> &'static str {
        if self.page_has_paper() { "Remove Paper" } else { "Add Paper" }
    }

    /// `format.paper`: the Sketch Paper behind the page on view, or taken off it, with `page.design_background`. `wanted` says which; without it the page turns the other way
    /// from how it is. A page that is as wanted is left alone, so another background design stays when the paper is to come off.
    pub(crate) fn format_paper(&mut self, wanted: Option<bool>) -> Result<()> {
        const ID: &str = "format.paper";
        let page = self.page_on_view().ok_or_else(|| EngineError::BadParams { cmd: ID.to_owned(), msg: "no page is shown".to_owned() })?;
        let on = self.page_has_paper();
        let wanted = wanted.unwrap_or(!on);
        if wanted == on {
            return Ok(());
        }
        let design = if wanted { decor::SKETCH_PAPER } else { "none" };
        self.execute("page.design_background", &json!({ "design": design, "page": page })).map(|_| ())
    }
}

/// The words of a family's gallery: its command, the element names' part, and the two headings.
struct Words {
    command: &'static str,
    element: &'static str,
    blank: &'static str,
    heading: &'static str,
}

fn words(family: Family) -> Words {
    match family {
        Family::Background => Words { command: "page.design_background", element: "background", blank: "No Background", heading: "Backgrounds" },
        Family::Border => Words { command: "page.design_border", element: "border", blank: "No Border and Title", heading: "Borders and Titles" },
    }
}

/// One tile: a press on it sends the family's command with `design`.
struct Tile<'a> {
    design: &'a str,
    name: &'a str,
    picture: Option<TextureHandle>,
    current: bool,
}

fn tile(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, words: &Words, enabled: bool, spec: &Tile<'_>) {
    let (rect, resp) = ui.allocate_exact_size(TILE, if enabled { Sense::click() } else { Sense::hover() });
    widgets::name_toggle(&resp, enabled, spec.current, spec.name);
    let t = &cx.t;
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(3), t.input_fill);
    if let Some(picture) = &spec.picture {
        let inner = rect.shrink(1.0);
        // A quiet tile shows no design, only the quiet fill, as the Themes tiles do.
        if enabled {
            painter.image(picture.id(), inner, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), t.picture_tint);
        } else {
            painter.rect_filled(inner, CornerRadius::same(2), t.icon_fill_disabled);
        }
    }
    let focused = enabled && resp.has_focus();
    let ring = if focused && !spec.current {
        Stroke::new(1.5, t.accent)
    } else if spec.current {
        Stroke::new(2.0, t.accent)
    } else if resp.hovered() && enabled {
        Stroke::new(1.5, t.accent_hover)
    } else {
        Stroke::new(1.0, t.input_border)
    };
    painter.rect_stroke(rect, CornerRadius::same(3), ring, StrokeKind::Inside);
    if focused && spec.current {
        painter.rect_stroke(rect.shrink(3.0), CornerRadius::same(1), Stroke::new(1.5, t.accent), StrokeKind::Inside);
    }
    resp.clone().menu_tip(if enabled { spec.name.to_owned() } else { format!("{} (no document open)", spec.name) });
    app.note(format!("menu.design.{}.{}", words.element, spec.design), rect, enabled);
    if resp.clicked() && enabled {
        if let Some(page) = app.page_on_view() {
            app.run_ribbon_params(ui.ctx(), words.command, &json!({"design": spec.design, "page": page}));
        }
        chosen(app, ui);
    }
}

fn heading(ui: &mut Ui, cx: Cx, text: &str) {
    ui.label(RichText::new(text).font(theme::font(size::LABEL)).color(cx.t.text_dim));
}

/// The inside of the Backgrounds or Borders & Titles menu: the blank tile and the designs, four across.
pub(crate) fn gallery_menu(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, family: Family) {
    let words = words(family);
    let enabled = app.command_enabled(words.command).is_ok();
    let shown = app.page_on_view().and_then(|page| app.session.document().map(|doc| decor::shown(doc, page)));
    let current = shown.and_then(|s| match family {
        Family::Background => s.background,
        Family::Border => s.border,
    });
    // The pixels a tile takes on this screen, so that a picture is as sharp as the screen is.
    let pixels = (TILE.x * ui.ctx().pixels_per_point()).round().clamp(32.0, 512.0) as u32;
    let pictures = app.design_pictures(ui.ctx(), family, pixels);
    heading(ui, cx, words.blank);
    let blank = Tile { design: "none", name: words.blank, picture: None, current: current.is_none() };
    ui.horizontal(|ui| tile(app, ui, cx, &words, enabled, &blank));
    ui.add_space(4.0);
    heading(ui, cx, words.heading);
    let mut tiles: Vec<Tile<'_>> = decor::designs(family)
        .iter()
        .zip(pictures)
        .map(|(d, picture)| Tile { design: d.id, name: d.name, picture, current: current.as_deref() == Some(d.id) })
        .collect();
    while !tiles.is_empty() {
        let row: Vec<Tile<'_>> = tiles.drain(..tiles.len().min(COLUMNS)).collect();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for spec in &row {
                tile(app, ui, cx, &words, enabled, spec);
            }
        });
        ui.add_space(2.0);
    }
}
