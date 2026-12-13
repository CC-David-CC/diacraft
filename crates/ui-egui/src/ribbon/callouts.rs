//! Insert, Diagram Parts, Callout: the gallery of callout tiles and the decorative designs under them.
//!
//! *"Gallery: 14 tiles in rows of four, four, four and two ... A hover previews; a click inserts."* The menu holds the engine's tiles (`callout.styles`) as pictures **of the callouts themselves**, drawn
//! by the renderer from the callout the command makes (`diacraft_engine::draw::callout_preview`), so a tile cannot show a figure the command does not make. The pictures are made when the menu opens, at the
//! screen's scale for the designs, and kept as textures; they are on white paper in either theme, as a page is. A press on a tile, or Enter on the tile the keyboard is on, sends the window command
//! `window.callout {style}` (`insert_callout.rs`), which adds a callout tied to the shape selected, or one at the middle of the view when none is, and closes the menu.
//!
//! **Three looks.** The pointer's tile has an accent ring inside it, the keyboard's tile a dashed ring round it, and the tile of the callout selected (the one shape selected, when it is a callout of a
//! tile) a heavier ring, a corner mark and, to a screen reader, "pressed". Choosing a tile adds another callout; it never changes the design of the one selected.
//!
//! **No live preview.** Pointing at a tile names the callout in a tooltip and nothing more: a preview on the page would be an edit and an undo step (as the Themes gallery's, `design.rs`).

use diacraft_engine::draw::callout_preview::{preview, preview_page};
use diacraft_engine::draw::callouts;
use diacraft_engine::stencil::{CALLOUT_STYLES, CalloutStyle};
use egui::{ColorImage, Context, CornerRadius, Rect, RichText, Sense, Shape, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, pos2, vec2};
use serde_json::json;

use super::controls::{Cx, chosen};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::theme::{self, size};
use crate::widgets;

/// The basic tiles in a row of the menu: four, four, four and two for the fourteen.
pub const COLUMNS: usize = 4;

/// The decorative designs in a row.
pub const DESIGN_COLUMNS: usize = 3;

/// A basic tile's size in the menu, in points: the picture is 120 by 70 pixels, shown at this size.
const TILE: egui::Vec2 = vec2(66.0, 40.0);

/// A design tile's size in points: the shape of its picture, a callout 160 by 90 with a little room round it (`callout_preview::DESIGN_PAGE`).
const DESIGN_TILE: egui::Vec2 = vec2(90.0, 54.0);

/// The room round a tile for the keyboard's ring, in points.
const PAD: f32 = 3.0;

/// The width the menu has for its tiles, in points.
pub(super) const WIDTH: f32 = COLUMNS as f32 * (TILE.x + 2.0 * PAD) + 16.0;

/// The pixels to an inch the basic pictures are drawn at: the page of a picture is 2.4 by 1.4 inches, a whole number of pixels at any multiple of 5.
const PICTURE_PPI: f64 = 50.0;

/// A tile: the id the command takes, its name, and its picture once made.
pub struct CalloutTile {
    pub id: &'static str,
    pub name: &'static str,
    /// Whether it is one of the decorative designs.
    pub design: bool,
    pub texture: Option<TextureHandle>,
}

/// What the style of the callout selected was asked of: the drawing, its revision, the page and the shape.
type Asked = (u64, u64, u32, u32);

/// What the window keeps of the gallery: the tiles, made for the screen's scale, and what the tile of the callout selected is.
#[derive(Default)]
pub struct CalloutsState {
    pub tiles: Vec<CalloutTile>,
    /// The pixels a design's tile was last drawn at: a screen of another scale draws them again. A tile that could not be drawn stays without a picture.
    made: Option<u32>,
    /// The style of the callout selected, and what it was asked of.
    selected: Option<(Asked, Option<String>)>,
}

/// The picture of the tile `style` at `ppi` pixels to an inch as a texture of `ctx`.
fn picture(ctx: &Context, style: &'static CalloutStyle, ppi: f64) -> Option<TextureHandle> {
    let picture = preview(style, ppi).ok()?;
    // The paper is opaque, so the straight bytes are the premultiplied ones.
    let image = ColorImage::from_rgba_premultiplied([picture.width as usize, picture.height as usize], &picture.rgba);
    Some(ctx.load_texture(format!("callout-tile-{}-{}", style.id, picture.width), image, TextureOptions::LINEAR))
}

impl CalloutsState {
    /// Makes the pictures when there are none, and the designs' again when the screen's scale changed.
    pub fn ensure(&mut self, ctx: &Context) {
        // The pixels a design's tile takes on this screen, so that a picture is as sharp as the screen is: a multiple of 5, so that both sides of the picture's page are whole.
        let pixels = ((DESIGN_TILE.x * ctx.pixels_per_point() / 5.0).round() * 5.0).clamp(35.0, 400.0) as u32;
        if self.made == Some(pixels) {
            return;
        }
        self.made = Some(pixels);
        let basic = std::mem::take(&mut self.tiles).into_iter().filter(|t| !t.design).collect::<Vec<_>>();
        self.tiles = if basic.is_empty() {
            CALLOUT_STYLES
                .iter()
                .map(|style| CalloutTile { id: style.id, name: style.name, design: false, texture: picture(ctx, style, PICTURE_PPI) })
                .collect()
        } else {
            basic
        };
        self.tiles.extend(CalloutStyle::decorative().iter().map(|style| {
            let (width, _) = preview_page(style);
            CalloutTile { id: style.id, name: style.name, design: true, texture: picture(ctx, style, f64::from(pixels) / width) }
        }));
    }
}

impl DiacraftApp {
    /// The style of the callout that is the one shape selected on the page on view, asked of the engine once for each revision, page and shape.
    fn selected_callout_style(&mut self) -> Option<String> {
        let page = self.current_page()?;
        let selected = if self.ui.edit.selection_page() == Some(page) { self.ui.edit.selection() } else { &[] };
        let &[id] = selected else { return None };
        let key = (self.ui.generation, self.session.revision(), page, id);
        if let Some((asked, style)) = &self.ui.callouts.selected
            && *asked == key
        {
            return style.clone();
        }
        let style = self.session.document().and_then(|doc| callouts::info(doc, page, id).ok()).and_then(|info| info.style);
        self.ui.callouts.selected = Some((key, style.clone()));
        style
    }
}

/// What a tile is drawn with.
#[derive(Clone, Copy)]
struct Look {
    id: &'static str,
    name: &'static str,
    texture: Option<egui::TextureId>,
    size: egui::Vec2,
    /// Whether it is the tile of the callout selected.
    current: bool,
    enabled: bool,
}

fn tile(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, look: Look) {
    let (area, resp) = ui.allocate_exact_size(look.size + vec2(2.0 * PAD, 2.0 * PAD), if look.enabled { Sense::click() } else { Sense::hover() });
    let rect = area.shrink(PAD);
    widgets::name_toggle(&resp, look.enabled, look.current, look.name);
    let t = &cx.t;
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(3), t.input_fill);
    // A tile that cannot be used is the bare tile: its picture is not drawn.
    if let Some(texture) = look.texture.filter(|_| look.enabled) {
        let inner = rect.shrink(1.0);
        painter.image(texture, inner, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), t.picture_tint);
    }
    let ring = if look.current {
        Stroke::new(2.5, t.accent)
    } else if resp.hovered() && look.enabled {
        Stroke::new(1.5, t.accent_hover)
    } else {
        Stroke::new(1.0, t.input_border)
    };
    painter.rect_stroke(rect, CornerRadius::same(3), ring, StrokeKind::Inside);
    if look.current {
        // A corner mark says the same without colour's help.
        let corner = rect.right_top();
        painter.add(Shape::convex_polygon(vec![corner + vec2(-11.0, 0.0), corner, corner + vec2(0.0, 11.0)], t.accent, Stroke::NONE));
    }
    if resp.has_focus() && look.enabled {
        let outer = rect.expand(PAD - 1.0);
        let corners = vec![outer.left_top(), outer.right_top(), outer.right_bottom(), outer.left_bottom(), outer.left_top()];
        painter.extend(Shape::dashed_line(&corners, Stroke::new(1.5, t.accent), 4.0, 2.5));
    }
    resp.clone().menu_tip(if look.enabled { look.name.to_owned() } else { format!("{} (no document open)", look.name) });
    app.note(format!("menu.callout.{}", look.id), rect, look.enabled);
    if resp.clicked() && look.enabled {
        app.run_ribbon_params(ui.ctx(), "window.callout", &json!({"style": look.id}));
        chosen(app, ui);
    }
}

/// The inside of the Callout menu: the basic tiles in rows of four, then the decorative designs three to a row under their heading.
pub(super) fn gallery_menu(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx) {
    app.ui.callouts.ensure(ui.ctx());
    let enabled = app.command_enabled("callout.insert").is_ok();
    let current = app.selected_callout_style();
    let shown: Vec<(&'static str, &'static str, bool, Option<egui::TextureId>)> =
        app.ui.callouts.tiles.iter().map(|t| (t.id, t.name, t.design, t.texture.as_ref().map(TextureHandle::id))).collect();
    ui.spacing_mut().item_spacing.y = 0.0;
    for design in [false, true] {
        let set: Vec<_> = shown.iter().filter(|t| t.2 == design).collect();
        if design {
            ui.add_space(4.0);
            ui.separator();
            ui.label(RichText::new("Decorative").font(theme::font(size::LABEL)).color(cx.t.text_dim));
        }
        let (columns, tile_size) = if design { (DESIGN_COLUMNS, DESIGN_TILE) } else { (COLUMNS, TILE) };
        for row in set.chunks(columns) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for (id, name, _, texture) in row.iter().map(|t| **t) {
                    let current = current.as_deref() == Some(id);
                    tile(app, ui, cx, Look { id, name, texture, size: tile_size, current, enabled });
                }
            });
        }
    }
}
