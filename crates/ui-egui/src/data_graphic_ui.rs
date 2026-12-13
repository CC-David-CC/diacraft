//! Data, Data Graphics, the gallery (owner rulings (a) and -4 (a)).
//!
//! The window is thin. **With a field highlighted in Data Graphic Fields** the gallery reads as the census read the reference's (part 22, ask 1): **This Document (n)** (No Data Graphic, then
//! the styles the drawing's data graphics use), **Callout (n)**, **Icon Set (n)**, **Data Bar (n)** and **Color by Value (2)** (each color represents a unique value, or a range of values), each
//! with its tiles in the census's order, each tile's tip its name. A tile is shown when the engine draws its style: the window finds that out by giving the rectangle of a scratch drawing an
//! item of the style, as the tile does, so a style the engine builds later is offered with no change here. The styles are the engine's style table's (`definition::ItemType::styles`); the
//! census says which of them the reference's gallery shows and in what order, and the **More styles (n)** heading holds the other styles the engine draws (Sail Tag, Estuary Gauge, Ink
//! Reservoir, Tidal Orbit, Harbor Dial, the traffic signals and the rest), so that every style is reachable from the gallery ((a), -4 (a)). A tile gives the highlighted
//! field an item of its type and style on the shapes selected, or with none selected on the page's shapes that hold the field (`data_graphic.field` with `type` and `style`), in
//! one undo step, "Apply Callout for Recordset field" (census F1739). **With no field highlighted** the type headings are not there: the gallery has This Document (No Data Graphic alone),
//! Available Data Graphics and DiaCraft designs, and says what the headings wait for.
//!
//! * **Available Data Graphics (n)**: a tile for each data graphic of the drawing that is not hidden. A press applies it to the shapes selected, or with none selected to the shapes of the page
//!   that hold its fields (`data_graphic.apply`). **A right click on a tile** opens the tile's menu under the tiles, in the census's order: **Edit...** (`window.editDataGraphic {name}`, the Edit Data Graphic
//!   dialog of on that data graphic), **Rename...** (the Rename Data Graphic dialog, `window.renameDataGraphic`, `data_graphic_rename.rs`; its OK sends `data_graphic.rename`), **Duplicate**, **Delete** (a data graphic that shapes use is asked about first, Yes or No; `window.deleteDataGraphic`, then `data_graphic.delete`) and
//!   **Select Shapes that use this Graphic** (`window.dataGraphicSelect`). The toolbar's **Add Gallery to Quick Access Toolbar** is not there: DiaCraft's Quick Access Toolbar is a fixed
//!   list and takes no gallery.
//! * **DiaCraft designs (11)**: the eleven decorative styles of 0.2.6 (`data_graphic.apply` with a `design`).
//! * **No Data Graphic** is the first tile of This Document and takes the graphic off the shapes selected (`data_graphic.remove`). **Create New Data Graphic...** opens the New Data Graphic
//!   dialog (`window.newDataGraphic`; the Advanced Data Graphics menu holds its own row). The control's own **More Data Graphics** row follows the menu's body and opens the same dialog.
//!
//! **A tile's picture is the thing itself**, made by the engine and drawn by the renderer: the rectangle of a scratch drawing with the item or the data graphic on it, cut to what is drawn.
//! The pictures are made the first time the menu opens at a screen's scale and are kept.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_engine::doc::Owner;
use diacraft_engine::draw::data_graphic::catalog;
use diacraft_engine::draw::data_graphic::data_fields::PageField;
use diacraft_engine::draw::data_graphic::definition::{self, ItemType};
use diacraft_engine::draw::data_graphic::{self, Design};
use diacraft_engine::{EngineError, Session};
use diacraft_render::{Renderer, View, page_paper_size};
use egui::{ColorImage, Context, CornerRadius, Rect, RichText, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, pos2, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::ask::Card;
use crate::help::ScreenTips as _;
use crate::ribbon::controls::{Cx, chosen};
use crate::theme::{self, Tokens, size};
use crate::widgets;

/// The tiles in a row of the gallery, and a tile's size in points.
const COLUMNS: usize = 4;
const TILE: egui::Vec2 = vec2(84.0, 48.0);
const GAP: f32 = 6.0;
/// The most data graphics of the drawing the gallery shows.
const MAX_GRAPHICS_SHOWN: usize = 48;
/// The most pictures of data graphics kept.
const MAX_GRAPHIC_PICTURES: usize = 256;
/// How many times a tile's width a picture is made across before it is cut to what is drawn and fitted in the tile.
const PICTURE_SCALE: f32 = 2.5;
/// The field of the scratch drawing's rectangle, and the value it holds when it holds a number.
const SAMPLE_FIELD: &str = "Sample";
const SAMPLE_NUMBER: &str = "75";

/// The styles the census read in the reference's gallery, with their order (part 22, ask 1): the names are looked up in the engine's style table, so the spelling is the table's.
const CALLOUTS: [&str; 15] = [
    "Text callout",
    "Text callout 3",
    "Mobile callout",
    "Email callout",
    "Time callout",
    "Phone callout",
    "Location callout",
    "Dollar callout",
    "Euro callout",
    "Date callout",
    "Currency callout",
    "Icon callout 1",
    "Icon callout 2",
    "Icon callout 3",
    "Icon callout 4",
];
const ICON_SETS: [&str; 10] =
    ["Icon set 1", "Icon set 2", "Icon set 3", "Icon set 4", "Boxes", "Filled circles", "Flags", "Status icons", "Colored shapes", "Lights"];
const DATA_BARS: [&str; 10] = [
    "Data bar 1",
    "Data bar 2",
    "Data bar 3",
    "Data bar 4",
    "Progress bar",
    "Progress circle",
    "Star rating",
    "People rating",
    "Speedometer",
    "Thermometer",
];
/// The two tiles of Color by Value: the method each names, and its words (those of Edit Item's Coloring method list).
const COLOUR_TILES: [(&str, &str); 2] = [("unique", "Each color represents a unique value"), ("range", "Each color represents a range of values")];

/// The width the menu has for its tiles, in points.
pub(crate) const WIDTH: f32 = COLUMNS as f32 * TILE.x + (COLUMNS as f32 - 1.0) * GAP + 16.0;

/// What a probe of a style or of a data graphic found.
enum Probe {
    /// It is drawn, and this is its picture.
    Image(ColorImage),
    /// It is drawn, and there is no picture: a stencil it needs is not loaded, or the picture could not be made.
    NoPicture,
    /// The engine draws nothing for it.
    Nothing,
}

/// A probe as the window keeps it.
#[derive(Clone)]
enum Made {
    Picture(TextureHandle),
    NoPicture,
    Nothing,
}

impl Made {
    fn of(ctx: &Context, name: String, probe: Probe) -> Made {
        match probe {
            Probe::Image(image) => Made::Picture(ctx.load_texture(name, image, TextureOptions::LINEAR)),
            Probe::NoPicture => Made::NoPicture,
            Probe::Nothing => Made::Nothing,
        }
    }

    fn picture(&self) -> Option<TextureHandle> {
        match self {
            Made::Picture(texture) => Some(texture.clone()),
            Made::NoPicture | Made::Nothing => None,
        }
    }
}

/// What a listing was read for: the drawing, its revision and the page.
type Key3 = (u64, u64, u32);

/// What the window keeps of the gallery.
#[derive(Default)]
pub struct DataGraphicsState {
    /// The pictures of the designs' tiles, by style and by the pixels across they were drawn at.
    pictures: HashMap<(&'static str, u32), TextureHandle>,
    /// The pictures of the styles' tiles, by type, style and pixels.
    styles: HashMap<(&'static str, &'static str, u32), Made>,
    /// The pictures of the data graphics' tiles, by name, definition and pixels.
    graphics: HashMap<(String, String, u32), Made>,
    /// The drawing's data graphics and the shapes that have them, read again when the drawing, its revision or the page changes.
    listed: RefCell<Option<(Key3, Arc<Listing>)>>,
    /// The data graphic whose tile menu is open.
    picked: Option<String>,
    /// The Rename Data Graphic dialog (`data_graphic_rename.rs`).
    pub(crate) renaming: Option<crate::data_graphic_rename::RenameDialog>,
    /// The data graphic a Yes or No question is about to delete, and how many shapes have it.
    pub(crate) asking_delete: Option<(String, usize)>,
}

impl DataGraphicsState {
    /// How many pictures are kept.
    pub fn pictures_kept(&self) -> usize {
        self.pictures.len()
            + self.styles.values().filter(|m| matches!(m, Made::Picture(_))).count()
            + self.graphics.values().filter(|m| matches!(m, Made::Picture(_))).count()
    }

    /// How many styles have been tried for the gallery.
    pub fn styles_tried(&self) -> usize {
        self.styles.len()
    }
}

impl std::fmt::Debug for DataGraphicsState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DataGraphicsState")
            .field("designs", &self.pictures.len())
            .field("styles", &self.styles.len())
            .field("graphics", &self.graphics.len())
            .field("picked", &self.picked)
            .finish()
    }
}

/// The data graphics of the drawing, and which shape of the page has which.
#[derive(Default)]
struct Listing {
    graphics: Vec<GraphicTile>,
    /// Each shape of the page that has a data graphic of the drawing, and its name.
    hosts: Vec<(u32, String)>,
}

/// A data graphic of the drawing, as `data_graphic.list` answers it.
struct GraphicTile {
    name: String,
    hidden: bool,
    json: Value,
}

impl Listing {
    /// How many shapes of the page have the data graphic `name`.
    fn users_of(&self, name: &str) -> usize {
        self.hosts.iter().filter(|(_, held)| held.eq_ignore_ascii_case(name)).count()
    }
}

/// What the gallery works on: the shapes selected and what the first one has.
#[derive(Default)]
struct Selected {
    page: Option<u32>,
    ids: Vec<u32>,
    /// The id of the design (one of the eleven) the first shape selected has.
    design: Option<String>,
    /// Whether a shape selected has a design or a data graphic of the drawing.
    has_graphic: bool,
    /// The data graphic of the drawing the first shape selected has.
    graphic: Option<String>,
}

impl Selected {
    /// The method of the Color by Value item of `label` that the first shape selected has, as the commands say it.
    fn colouring_of(&self, listing: &Listing, label: &str) -> Option<&'static str> {
        let braced = format!("{{{label}}}");
        let found = self.graphic.as_deref().and_then(|name| listing.graphics.iter().find(|g| g.name.eq_ignore_ascii_case(name)))?;
        let item = found.json["items"].as_array()?.iter().find(|i| i["type"] == "color_by_value" && i["field"] == braced.as_str())?;
        COLOUR_TILES.iter().map(|(method, _)| *method).find(|method| item["coloring_method"] == *method)
    }
}

/// What a tile gives when it is pressed.
enum Gives {
    /// The highlighted field an item of this type and style; for Color by Value the method of its colours.
    Style { kind: ItemType, style: &'static str, method: Option<&'static str> },
    /// No Data Graphic: the graphic off the shapes selected.
    Remove,
    /// A data graphic of the drawing.
    Graphic(String),
    /// One of DiaCraft's designs.
    Design(&'static str),
}

/// One tile: a press on it gives what it stands for.
struct Tile {
    /// The element's name after `menu.datagraphic.`.
    element: String,
    /// What it is called, for its tip and the screen reader.
    name: String,
    picture: Option<TextureHandle>,
    /// The tile of what the first shape selected has.
    current: bool,
    /// Why the tile is quiet, when it is.
    quiet: Option<&'static str>,
    gives: Gives,
}

/// A name as an element's id: small letters and digits, the rest dashes.
fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_owned()
}

// ---- the pictures --------------------------------------------------------------------------------------------------------------

/// A scratch drawing with one rectangle that holds the fields given, each a label and whether it holds a number. With `bare` the rectangle has no line and no fill, so that a picture shows what is
/// drawn on it and no more. → the session, its page and the rectangle.
fn scratch(fields: &[(String, bool)], bare: bool) -> Option<(Session, u32, u32)> {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).ok()?;
    let page = session.document()?.first_foreground_page()?.id;
    let dropped = session.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 4.0, "y": 4.0})).ok()?;
    let id = u32::try_from(dropped.get("id")?.as_u64()?).ok()?;
    if bare {
        for cell in ["LinePattern", "FillPattern"] {
            // A picture with a rectangle behind it is no worse: a refusal here leaves it so.
            let _ = session.execute("sheet.set_cell", &json!({"id": id, "page": page, "cell": cell, "formula": "0"}));
        }
    }
    if !fields.is_empty() {
        let rows: Vec<Value> = fields
            .iter()
            .enumerate()
            .map(|(n, (label, number))| {
                json!({"label": label, "type": if *number { "number" } else { "string" }, "value": if *number { SAMPLE_NUMBER } else { "Text" }, "sort_key": n.to_string()})
            })
            .collect();
        session.execute("shapedata.define", &json!({"id": id, "page": page, "fields": rows})).ok()?;
    }
    Some((session, page, id))
}

/// Whether the rectangle has members now: something is drawn on it.
fn is_drawn(session: &Session, page: u32, id: u32) -> bool {
    let Some(doc) = session.document() else { return false };
    doc.find_shape(Owner::Page(page), id).and_then(|at| doc.shape(&at)).is_some_and(|shape| shape.children.iter().any(|c| !c.del))
}

/// The scratch page drawn `pixels` across and cut to what is drawn.
fn render_trimmed(session: &Session, page: u32, pixels: u32) -> Option<ColorImage> {
    let doc = session.document()?;
    let (width, height) = page_paper_size(doc, page)?;
    let view = View::fit_page(doc, page, f64::from(pixels) / width.max(height).max(0.01))?;
    let rendered = Renderer::new().render(doc, page, &view);
    let size = [usize::try_from(rendered.width).ok()?, usize::try_from(rendered.height).ok()?];
    if rendered.rgba_premul.len() != size[0].checked_mul(size[1])?.checked_mul(4)? {
        return None;
    }
    Some(trimmed(ColorImage::from_rgba_premultiplied(size, &rendered.rgba_premul)))
}

/// The picture of the scratch page cut to what is drawn, `pixels` across before it was cut. A figure that comes out much smaller than a tile is drawn again larger, so that it fills the tile.
fn image_of(session: &mut Session, page: u32, pixels: u32) -> Option<ColorImage> {
    session.execute("page.fit_to_drawing", &json!({"page": page})).ok()?;
    let first = render_trimmed(session, page, pixels)?;
    // What a tile can show of it, in the pixels the page was drawn at.
    let tile_w = pixels as f32 / PICTURE_SCALE;
    let (want_w, want_h) = (tile_w * 0.92, tile_w * TILE.y / TILE.x * 0.85);
    let [across, down] = first.size;
    if across == 0 || down == 0 {
        return Some(first);
    }
    let grow = (want_w / across as f32).min(want_h / down as f32);
    if grow < 1.25 {
        return Some(first);
    }
    let larger = (pixels as f32 * grow.min(6.0)).round().clamp(1.0, 2048.0) as u32;
    Some(render_trimmed(session, page, larger).unwrap_or(first))
}

/// The picture cut to the smallest rectangle that holds every pixel that is not the paper's, which a pixel just inside its edge gives: the edge itself holds the line the page's border is, which
/// is left out of the cut. A picture of paper alone is kept whole.
fn trimmed(image: ColorImage) -> ColorImage {
    let [width, height] = image.size;
    let edge = (width / 4).min(height / 4).min(3);
    let Some(paper) = image.pixels.get(edge.saturating_mul(width).saturating_add(edge)).copied() else { return image };
    let (mut left, mut top, mut right, mut bottom) = (width, height, 0, 0);
    for (y, row) in image.pixels.chunks_exact(width.max(1)).enumerate().skip(edge).take(height.saturating_sub(2 * edge)) {
        for (x, _) in row.iter().enumerate().skip(edge).take(width.saturating_sub(2 * edge)).filter(|(_, pixel)| **pixel != paper) {
            left = left.min(x);
            top = top.min(y);
            right = right.max(x + 1);
            bottom = bottom.max(y + 1);
        }
    }
    if left >= right || top >= bottom {
        return image;
    }
    image.region_by_pixels([left, top], [right - left, bottom - top])
}

/// Makes the first rule of the item of an icon set hold for the sample, so that the picture shows an icon.
fn first_icon_shows(session: &mut Session, page: u32) -> Option<()> {
    let listed = session.execute("data_graphic.list", &json!({"page": page})).ok()?;
    let definition = listed["definitions"].as_array()?.first()?.clone();
    let mut item = definition["items"].as_array()?.first()?.clone();
    *item.get_mut("rules")?.get_mut(0)? = json!({"operator": "equals", "operands": [SAMPLE_NUMBER]});
    session.execute("data_graphic.item", &json!({"name": definition["name"], "index": 1, "item": item})).ok()?;
    Some(())
}

/// What an item of `kind` and `style` draws on a shape: the picture, found by giving a scratch rectangle the item as the tile does.
fn probe_style(kind: ItemType, style: &str, pixels: u32) -> Probe {
    let Some((mut session, page, id)) = scratch(&[(SAMPLE_FIELD.to_owned(), kind != ItemType::Text)], kind != ItemType::ColorByValue) else {
        return Probe::Nothing;
    };
    let given = json!({"field": SAMPLE_FIELD, "on": true, "ids": [id], "page": page, "type": kind.word(), "style": style});
    match session.execute("data_graphic.field", &given) {
        Ok(_) => {}
        // The stencil of an icon set that is not loaded yet: the style is the engine's, and there is no picture of it.
        Err(EngineError::StencilUnavailable { .. } | EngineError::NotLoaded { .. }) => return Probe::NoPicture,
        Err(_) => return Probe::Nothing,
    }
    // Color by Value colours the rectangle and draws no member.
    if kind != ItemType::ColorByValue && !is_drawn(&session, page, id) {
        return Probe::Nothing;
    }
    if kind == ItemType::IconSet {
        let _ = first_icon_shows(&mut session, page);
    }
    image_of(&mut session, page, pixels).map_or(Probe::NoPicture, Probe::Image)
}

/// The fields a data graphic reads: the labels in braces of its items, and whether each is read as a number.
fn fields_read(graphic: &Value) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();
    for item in graphic["items"].as_array().into_iter().flatten() {
        let Some(label) = item["field"].as_str().and_then(|f| f.strip_prefix('{')).and_then(|f| f.strip_suffix('}')) else { continue };
        let number = item["type"] != "text";
        match out.iter_mut().find(|(known, _)| known == label) {
            Some(found) => found.1 |= number,
            None => out.push((label.to_owned(), number)),
        }
    }
    out
}

/// What a data graphic of the drawing draws: the picture, found by giving a scratch rectangle that holds its fields the data graphic.
fn probe_graphic(graphic: &Value, pixels: u32) -> Probe {
    let Some(name) = graphic["name"].as_str() else { return Probe::Nothing };
    let Some((mut session, page, id)) = scratch(&fields_read(graphic), false) else { return Probe::Nothing };
    if session.execute("data_graphic.define", graphic).is_err() {
        return Probe::Nothing;
    }
    match session.execute("data_graphic.apply", &json!({"graphic": name, "ids": [id], "page": page})) {
        Ok(_) => {}
        Err(EngineError::StencilUnavailable { .. } | EngineError::NotLoaded { .. }) => return Probe::NoPicture,
        Err(_) => return Probe::Nothing,
    }
    image_of(&mut session, page, pixels).map_or(Probe::NoPicture, Probe::Image)
}

/// The picture of a design that fits a tile of `pixels` across and down, or `None` when it could not be drawn.
fn draw_picture(ctx: &Context, renderer: &mut Renderer, design: &Design, pixels: (u32, u32)) -> Option<TextureHandle> {
    let doc = data_graphic::sample(design.id).ok()?;
    let page = doc.first_foreground_page()?.id;
    // The sample's page is the style's field and a margin round it, in inches.
    let across = (design.size.0 + 12.0) / data_graphic::UNITS_PER_INCH;
    let down = (design.size.1 + 12.0) / data_graphic::UNITS_PER_INCH;
    let per_inch = (f64::from(pixels.0) / across).min(f64::from(pixels.1) / down);
    let view = View::fit_page(&doc, page, per_inch)?;
    let rendered = renderer.render(&doc, page, &view);
    let size = [usize::try_from(rendered.width).ok()?, usize::try_from(rendered.height).ok()?];
    if rendered.rgba_premul.len() != size[0].checked_mul(size[1])?.checked_mul(4)? {
        return None;
    }
    let image = ColorImage::from_rgba_premultiplied(size, &rendered.rgba_premul);
    Some(ctx.load_texture(format!("data-graphic-tile-{}-{}", design.id, pixels.0), image, TextureOptions::LINEAR))
}

// ---- what the window reads -----------------------------------------------------------------------------------------------------

impl DiacraftApp {
    /// How many pictures of data graphic tiles are kept.
    pub fn data_graphic_pictures_kept(&self) -> usize {
        self.ui.data_graphics.pictures_kept()
    }

    /// How many styles the gallery has tried so far.
    pub fn data_graphic_styles_tried(&self) -> usize {
        self.ui.data_graphics.styles_tried()
    }

    fn data_graphic_selection(&self, listing: &Listing) -> Selected {
        let Some(page) = self.page_on_view() else { return Selected::default() };
        let ids: Vec<u32> = if self.ui.edit.selection_page() == Some(page) { self.ui.edit.selection().to_vec() } else { Vec::new() };
        let mut out = Selected { page: Some(page), ids, ..Selected::default() };
        let (Some(doc), Some(first)) = (self.session.document(), out.ids.first().copied()) else { return out };
        // The page's designs, in one walk of it for each frame the menu is open.
        let graphics = data_graphic::list(doc, page, None).unwrap_or_default();
        let shown = graphics.iter().find(|g| g.graphic == first || g.shape == Some(first));
        out.design = shown.map(|g| g.design.clone());
        let named: HashSet<u32> = out.ids.iter().copied().collect();
        out.graphic = listing.hosts.iter().find(|(shape, _)| *shape == first).map(|(_, name)| name.clone());
        out.has_graphic = graphics.iter().any(|g| named.contains(&g.graphic) || g.shape.is_some_and(|s| named.contains(&s)))
            || listing.hosts.iter().any(|(shape, _)| named.contains(shape));
        out
    }

    /// The drawing's data graphics and the page's shapes that have one, read again only when the drawing, its revision or the page is not the last answer's.
    fn data_graphic_listing(&mut self) -> Arc<Listing> {
        let Some(page) = self.page_on_view() else { return Arc::new(Listing::default()) };
        let key = (self.ui.generation, self.session.revision(), page);
        if let Some((read_for, listing)) = self.ui.data_graphics.listed.borrow().as_ref()
            && *read_for == key
        {
            return listing.clone();
        }
        let answer = self.session.execute("data_graphic.list", &json!({"page": page})).unwrap_or(Value::Null);
        let graphics = answer["definitions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|d| {
                Some(GraphicTile { name: d["name"].as_str()?.to_owned(), hidden: d["hidden"].as_bool().unwrap_or(false), json: d.clone() })
            })
            .collect();
        let hosts = answer["shapes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|h| Some((u32::try_from(h["shape"].as_u64()?).ok()?, h["definition"].as_str()?.to_owned())))
            .collect();
        let listing = Arc::new(Listing { graphics, hosts });
        *self.ui.data_graphics.listed.borrow_mut() = Some((key, listing.clone()));
        listing
    }

    /// The `(type, style)` of each item of the field `label` that the data graphic `graphic` has.
    fn data_graphic_items_of(listing: &Listing, graphic: Option<&str>, label: &str) -> HashSet<(String, String)> {
        let braced = format!("{{{label}}}");
        let found = graphic.and_then(|name| listing.graphics.iter().find(|g| g.name.eq_ignore_ascii_case(name)));
        let items = found.and_then(|g| g.json["items"].as_array());
        items
            .into_iter()
            .flatten()
            .filter(|i| i["field"] == braced.as_str())
            .map(|i| (i["type"].as_str().unwrap_or_default().to_owned(), i["style"].as_str().unwrap_or_default().to_owned()))
            .collect()
    }

    /// The tile of the style `style` of `kind` at `pixels`, made when it is not kept.
    fn data_graphic_style_made(&mut self, ctx: &Context, kind: ItemType, style: &'static str, pixels: u32) -> Made {
        let key = (kind.word(), style, pixels);
        if let Some(made) = self.ui.data_graphics.styles.get(&key) {
            return made.clone();
        }
        let made = Made::of(ctx, format!("data-graphic-style-{}-{}-{pixels}", kind.word(), slug(style)), probe_style(kind, style, pixels));
        self.ui.data_graphics.styles.insert(key, made.clone());
        made
    }

    /// The tile of the data graphic `tile` at `pixels`, made when it is not kept.
    fn data_graphic_graphic_made(&mut self, ctx: &Context, tile: &GraphicTile, pixels: u32) -> Made {
        let key = (tile.name.clone(), tile.json.to_string(), pixels);
        if let Some(made) = self.ui.data_graphics.graphics.get(&key) {
            return made.clone();
        }
        if self.ui.data_graphics.graphics.len() >= MAX_GRAPHIC_PICTURES {
            self.ui.data_graphics.graphics.clear();
        }
        let made = Made::of(ctx, format!("data-graphic-graphic-{}-{pixels}", slug(&tile.name)), probe_graphic(&tile.json, pixels));
        self.ui.data_graphics.graphics.insert(key, made.clone());
        made
    }

    /// The pictures of the eleven designs' tiles at `pixels`, drawing those not kept.
    fn data_graphic_pictures(&mut self, ctx: &Context, pixels: (u32, u32)) -> Vec<(&'static Design, Option<TextureHandle>)> {
        let mut renderer = None;
        let mut out = Vec::new();
        for design in data_graphic::designs().iter().filter(|d| d.follows.is_none()) {
            let key = (design.id, pixels.0);
            let picture = match self.ui.data_graphics.pictures.get(&key) {
                Some(picture) => Some(picture.clone()),
                None => {
                    let made = draw_picture(ctx, renderer.get_or_insert_with(Renderer::new), design, pixels);
                    if let Some(picture) = &made {
                        self.ui.data_graphics.pictures.insert(key, picture.clone());
                    }
                    made
                }
            };
            out.push((design, picture));
        }
        out
    }

    /// `window.deleteDataGraphic`: Delete of a data graphic's tile. A data graphic that shapes use is asked about first, Yes or No (the census); one that no shape uses is
    /// deleted at once (provisional: the census did not read what happens then).
    pub(crate) fn delete_data_graphic_command(&mut self, name: &str) -> diacraft_engine::Result<()> {
        const ID: &str = "window.deleteDataGraphic";
        let Some(doc) = self.session.document() else {
            return Err(EngineError::Disabled { cmd: ID.to_owned(), reason: "no drawing is open".to_owned() });
        };
        let Some(found) = definition::find(doc, name) else {
            return Err(EngineError::BadParams {
                cmd: ID.to_owned(),
                msg: format!("the drawing has no data graphic called `{}`", diacraft_engine::shown(name, 64)),
            });
        };
        let used: usize = catalog::users_of(doc, &found.name).map_err(|e| e.into_engine(ID))?.iter().map(|(_, ids)| ids.len()).sum();
        if used == 0 {
            return self.execute("data_graphic.delete", &json!({"name": found.name})).map(|_| ());
        }
        self.commit_pending_text();
        self.ui.data_graphics.asking_delete = Some((found.name, used));
        Ok(())
    }

    pub(crate) fn close_delete_data_graphic(&mut self) {
        self.ui.data_graphics.asking_delete = None;
    }

    /// The question before a data graphic that shapes use is deleted.
    pub(crate) fn data_graphic_delete_card(&mut self, ctx: &Context, t: Tokens) {
        let Some((name, used)) = self.ui.data_graphics.asking_delete.clone() else { return };
        let heading = format!("Delete the data graphic \"{}\"?", diacraft_engine::shown(&name, 40));
        let detail = if used == 1 {
            "1 shape has it. It is taken off that shape; the shape and its data stay.".to_owned()
        } else {
            format!("{used} shapes have it. It is taken off those shapes; the shapes and their data stay.")
        };
        let card = Card {
            id: "card_delete_data_graphic",
            heading: &heading,
            detail: &detail,
            buttons: &[("Yes", "dgdelete.yes", true), ("No", "dgdelete.no", true)],
            cancel: 1,
        };
        let Some(answer) = self.show_card(ctx, t, &card) else { return };
        self.close_delete_data_graphic();
        if answer == 0
            && let Err(e) = self.execute("data_graphic.delete", &json!({"name": name}))
        {
            self.set_notice(&crate::shape_data::words(&e));
        }
        ctx.request_repaint();
    }

    /// `window.dataGraphicSelect`: selects the shapes of the page on view that have the data graphic `name`.
    pub(crate) fn data_graphic_select_command(&mut self, name: &str) -> diacraft_engine::Result<()> {
        const ID: &str = "window.dataGraphicSelect";
        let disabled = |reason: &str| EngineError::Disabled { cmd: ID.to_owned(), reason: reason.to_owned() };
        let Some(page) = self.page_on_view() else { return Err(disabled("no drawing is open")) };
        let Some(doc) = self.session.document() else { return Err(disabled("no drawing is open")) };
        let hosts = definition::hosts_on(doc, page, None).map_err(|e| e.into_engine(ID))?;
        let ids: Vec<u32> = hosts.into_iter().filter(|h| h.definition.eq_ignore_ascii_case(name)).map(|h| h.shape).collect();
        if ids.is_empty() {
            return Err(EngineError::BadParams {
                cmd: ID.to_owned(),
                msg: format!("no shape of the page has the data graphic `{}`", diacraft_engine::shown(name, 64)),
            });
        }
        self.select(&ids);
        Ok(())
    }
}

// ---- the menu --------------------------------------------------------------------------------------------------------------------

/// Presses a tile: what it gives, to the shapes selected or the page.
fn give(app: &mut DiacraftApp, ctx: &Context, selected: &Selected, field: Option<&PageField>, gives: &Gives) {
    let named = |mut params: Value| {
        if let Some(map) = params.as_object_mut() {
            if !selected.ids.is_empty() {
                map.insert("ids".to_owned(), json!(selected.ids));
            }
            map.insert("page".to_owned(), json!(selected.page));
        }
        params
    };
    match gives {
        Gives::Style { kind, style, method } => {
            let Some(field) = field else { return };
            let mut params = named(json!({"field": field.label, "on": true, "type": kind.word(), "style": style}));
            if let (Some(method), Some(map)) = (method, params.as_object_mut()) {
                map.insert("coloring_method".to_owned(), json!(method));
            }
            app.run_ribbon_params(ctx, "data_graphic.field", &params);
        }
        Gives::Remove => app.run_ribbon_params(ctx, "data_graphic.remove", &json!({"ids": selected.ids, "page": selected.page})),
        Gives::Graphic(name) => app.run_ribbon_params(ctx, "data_graphic.apply", &named(json!({"graphic": name}))),
        Gives::Design(id) => app.run_ribbon_params(ctx, "data_graphic.apply", &json!({"design": id, "ids": selected.ids, "page": selected.page})),
    }
}

fn tile(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, selected: &Selected, field: Option<&PageField>, spec: &Tile) {
    let enabled = spec.quiet.is_none();
    let (rect, resp) = ui.allocate_exact_size(TILE, if enabled { Sense::click() } else { Sense::hover() });
    widgets::name_toggle(&resp, enabled, spec.current, &spec.name);
    let t = &cx.t;
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(3), t.input_fill);
    // A quiet tile shows no figure, only the quiet fill, as the other galleries' quiet tiles do.
    if !enabled && spec.picture.is_some() {
        painter.rect_filled(rect.shrink(2.0), CornerRadius::same(2), t.icon_fill_disabled);
    } else if let (true, Some(picture)) = (enabled, &spec.picture) {
        let drawn = picture.size_vec2() / ui.ctx().pixels_per_point();
        let fit = (rect.shrink(2.0).size() / drawn.max(vec2(1.0, 1.0))).min_elem().min(1.0);
        let at = Rect::from_center_size(rect.center(), drawn * fit);
        painter.image(picture.id(), at, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), t.picture_tint);
    } else {
        // No picture: the name stands in the tile, on as many lines as it needs.
        let shown: String = spec.name.chars().take(40).collect();
        let colour = if enabled { t.text } else { t.text_disabled };
        let words = painter.layout(shown, theme::font(size::LABEL), colour, rect.width() - 8.0);
        painter.galley(rect.center() - words.size() * 0.5, words, colour);
    }
    let ring = if spec.current {
        Stroke::new(2.0, t.accent)
    } else if resp.hovered() && enabled {
        Stroke::new(1.5, t.accent_hover)
    } else {
        Stroke::new(1.0, t.input_border)
    };
    painter.rect_stroke(rect, CornerRadius::same(3), ring, StrokeKind::Inside);
    // The keyboard's focus is a second ring inside the first, so that it shows on the style the shape has as on any other.
    if resp.has_focus() {
        painter.rect_stroke(rect.shrink(3.0), CornerRadius::same(2), Stroke::new(1.5, t.accent), StrokeKind::Inside);
    }
    let words = match spec.quiet {
        None => spec.name.clone(),
        Some(why) => format!("{} ({why})", spec.name),
    };
    resp.clone().menu_tip(words);
    app.note(format!("menu.datagraphic.{}", spec.element), rect, enabled);
    if enabled
        && resp.secondary_clicked()
        && let Gives::Graphic(name) = &spec.gives
    {
        app.ui.data_graphics.picked = Some(name.clone());
        ui.ctx().request_repaint();
    }
    if enabled && resp.clicked() {
        give(app, ui.ctx(), selected, field, &spec.gives);
        chosen(app, ui);
    }
}

fn heading(ui: &mut Ui, cx: Cx, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).font(theme::font(size::LABEL)).color(cx.t.text_dim)).wrap());
}

/// A heading of a group of tiles with how many tiles it has in brackets, as the census read the reference's; the window records it as an element so that a test can read it.
fn counted(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, title: &str, count: usize) {
    ui.add_space(4.0);
    let text = format!("{title} ({count})");
    let said = ui.add(egui::Label::new(RichText::new(&text).font(theme::font(size::LABEL)).color(cx.t.text_dim)).wrap());
    app.note(format!("menu.datagraphic.heading.{text}"), said.rect, false);
}

/// A row of the menu that is a button: its caption, whether it is the one on, and what a press does.
fn row(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, name: &str, caption: &str, enabled: bool, on: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(WIDTH - 16.0, 22.0), if enabled { Sense::click() } else { Sense::hover() });
    widgets::name_toggle(&resp, enabled, on, caption);
    widgets::paint_button_bg(ui, rect, &resp, enabled, on, &cx.t, 3);
    let colour = if enabled { cx.t.text } else { cx.t.text_disabled };
    let shown: String = caption.chars().take(48).collect();
    ui.painter().text(pos2(rect.left() + 8.0, rect.center().y), egui::Align2::LEFT_CENTER, shown, theme::font(size::LABEL), colour);
    app.note(name.to_owned(), rect, enabled);
    resp.clicked() && enabled
}

/// A grid of tiles, four across.
fn grid(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, selected: &Selected, field: Option<&PageField>, tiles: &[Tile]) {
    for line in tiles.chunks(COLUMNS) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for spec in line {
                tile(app, ui, cx, selected, field, spec);
            }
        });
        ui.add_space(2.0);
    }
}

/// Everything a frame of the menu reads, taken once.
struct Frame {
    selected: Selected,
    listing: Arc<Listing>,
    field: Option<PageField>,
    /// Whether the engine's `data_graphic.field` can run now.
    can_give: bool,
    /// Whether the engine's `data_graphic.apply` can run now.
    can_apply: bool,
    /// The pixels a tile's picture is made across at this screen's scale.
    pixels: u32,
    /// The screen's pixels for a point.
    scale: f32,
}

/// Why the tiles of `kind` for `field` are quiet, if they are.
fn quiet_for(frame: &Frame, kind: ItemType, field: &PageField) -> Option<&'static str> {
    if !frame.can_give {
        Some("not available now")
    } else if kind == ItemType::DataBar && !field.number {
        Some("choose a number or currency field")
    } else {
        None
    }
}

/// The tile of the style `style` of `kind`, when the engine draws it. `used` makes it a tile of This Document.
fn style_tile(
    app: &mut DiacraftApp,
    ctx: &Context,
    frame: &Frame,
    (kind, style): (ItemType, &'static str),
    field: &PageField,
    used: bool,
) -> Option<Tile> {
    let made = app.data_graphic_style_made(ctx, kind, style, frame.pixels);
    if matches!(made, Made::Nothing) {
        return None;
    }
    let held = DiacraftApp::data_graphic_items_of(&frame.listing, frame.selected.graphic.as_deref(), &field.label);
    let element = format!("{}.{}.{}", if used { "used" } else { "style" }, kind.word(), slug(style));
    Some(Tile {
        element,
        name: style.to_owned(),
        picture: made.picture(),
        current: held.contains(&(kind.word().to_owned(), style.to_owned())),
        quiet: quiet_for(frame, kind, field),
        gives: Gives::Style { kind, style, method: None },
    })
}

/// The styles of `kind` the census read in the reference's gallery, in its order, as the style table spells them; and the others of the table, in the table's order.
fn census_split(kind: ItemType) -> (Vec<&'static str>, Vec<&'static str>) {
    let read: &[&str] = match kind {
        ItemType::Text => &CALLOUTS,
        ItemType::IconSet => &ICON_SETS,
        ItemType::DataBar => &DATA_BARS,
        ItemType::ColorByValue => &[],
    };
    let table = kind.styles();
    let named: Vec<&'static str> = read.iter().filter_map(|name| table.iter().copied().find(|s| s.eq_ignore_ascii_case(name))).collect();
    let others = table.iter().copied().filter(|s| !named.contains(s)).collect();
    (named, others)
}

/// The styles the drawing's data graphics use, in the order they first come, each once: the styles in use that This Document lists.
fn styles_in_use(listing: &Listing) -> Vec<(ItemType, &'static str)> {
    let mut out: Vec<(ItemType, &'static str)> = Vec::new();
    for graphic in &listing.graphics {
        for item in graphic.json["items"].as_array().into_iter().flatten() {
            let Some(kind) = item["type"].as_str().and_then(ItemType::parse).filter(|k| *k != ItemType::ColorByValue) else { continue };
            let Some(style) = item["style"].as_str().and_then(|name| kind.styles().iter().copied().find(|s| s.eq_ignore_ascii_case(name))) else {
                continue;
            };
            if !out.contains(&(kind, style)) {
                out.push((kind, style));
            }
        }
    }
    out
}

/// The two tiles of Color by Value, each naming how its colours are picked.
fn colour_tiles(app: &mut DiacraftApp, ctx: &Context, frame: &Frame, field: &PageField) -> Vec<Tile> {
    let made = app.data_graphic_style_made(ctx, ItemType::ColorByValue, "", frame.pixels);
    if matches!(made, Made::Nothing) {
        return Vec::new();
    }
    let held = DiacraftApp::data_graphic_items_of(&frame.listing, frame.selected.graphic.as_deref(), &field.label);
    let have = held.contains(&(ItemType::ColorByValue.word().to_owned(), String::new()));
    COLOUR_TILES
        .iter()
        .map(|(method, words)| Tile {
            element: format!("style.color_by_value.{method}"),
            name: (*words).to_owned(),
            picture: made.picture(),
            current: have && frame.selected.colouring_of(&frame.listing, &field.label) == Some(*method),
            quiet: quiet_for(frame, ItemType::ColorByValue, field),
            gives: Gives::Style { kind: ItemType::ColorByValue, style: "", method: Some(*method) },
        })
        .collect()
}

/// The tiles of the drawing's data graphics.
fn graphic_tiles(app: &mut DiacraftApp, ctx: &Context, frame: &Frame) -> Vec<Tile> {
    let quiet = if frame.can_apply { None } else { Some("not available now") };
    let listing = frame.listing.clone();
    let mut tiles = Vec::new();
    for graphic in listing.graphics.iter().filter(|g| !g.hidden).take(MAX_GRAPHICS_SHOWN) {
        let made = app.data_graphic_graphic_made(ctx, graphic, frame.pixels);
        let current = frame.selected.graphic.as_deref().is_some_and(|name| name.eq_ignore_ascii_case(&graphic.name));
        tiles.push(Tile {
            element: format!("graphic.{}", graphic.name),
            name: graphic.name.clone(),
            picture: made.picture(),
            current,
            quiet,
            gives: Gives::Graphic(graphic.name.clone()),
        });
    }
    tiles
}

/// The tiles of the eleven designs.
fn design_tiles(app: &mut DiacraftApp, ctx: &Context, frame: &Frame) -> Vec<Tile> {
    let across = |points: f32| (points * frame.scale).round().clamp(16.0, 512.0) as u32;
    let pictures = app.data_graphic_pictures(ctx, (across(TILE.x - 4.0), across(TILE.y - 4.0)));
    let quiet = if !frame.can_apply {
        Some("not available now")
    } else if frame.selected.ids.is_empty() {
        Some("select a shape")
    } else {
        None
    };
    pictures
        .into_iter()
        .map(|(design, picture)| Tile {
            element: design.id.to_owned(),
            name: design.name.to_owned(),
            picture,
            current: frame.selected.design.as_deref() == Some(design.id),
            quiet,
            gives: Gives::Design(design.id),
        })
        .collect()
}

/// What a right click on a data graphic's tile offers, under the tiles.
fn graphic_menu(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, frame: &Frame, name: &str) {
    heading(ui, cx, &format!("{name}:"));
    let known = |id: &str| crate::commands::known(id) && app.command_enabled(id).is_ok();
    let (edit, rename, duplicate, delete) = (
        crate::commands::known("window.editDataGraphic") && app.command_enabled("data_graphic.edit").is_ok(),
        known("window.renameDataGraphic"),
        known("data_graphic.duplicate"),
        known("window.deleteDataGraphic"),
    );
    let select = known("window.dataGraphicSelect") && frame.listing.users_of(name) > 0;
    let mut run: Option<(&str, Value)> = None;
    if row(app, ui, cx, "menu.datagraphic.action.edit", "Edit...", edit, false) {
        run = Some(("window.editDataGraphic", json!({"name": name})));
    }
    if row(app, ui, cx, "menu.datagraphic.action.rename", "Rename...", rename, false) {
        run = Some(("window.renameDataGraphic", json!({"name": name})));
    }
    if row(app, ui, cx, "menu.datagraphic.action.duplicate", "Duplicate", duplicate, false) {
        run = Some(("data_graphic.duplicate", json!({"name": name})));
    }
    if row(app, ui, cx, "menu.datagraphic.action.delete", "Delete", delete, false) {
        run = Some(("window.deleteDataGraphic", json!({"name": name})));
    }
    if row(app, ui, cx, "menu.datagraphic.action.select", "Select Shapes that use this Graphic", select, false) {
        run = Some(("window.dataGraphicSelect", json!({"name": name})));
    }
    if let Some((command, params)) = run {
        app.ui.data_graphics.picked = None;
        app.run_ribbon_params(ui.ctx(), command, &params);
        chosen(app, ui);
    }
}

/// A group of tiles under a heading with its count; nothing for a group with none.
fn group(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, frame: &Frame, title: &str, tiles: &[Tile]) {
    if tiles.is_empty() {
        return;
    }
    counted(app, ui, cx, title, tiles.len());
    grid(app, ui, cx, &frame.selected, frame.field.as_ref(), tiles);
}

/// The inside of the Data Graphics menu.
pub(crate) fn gallery_menu(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, create_row: bool) {
    let listing = app.data_graphic_listing();
    let selected = app.data_graphic_selection(&listing);
    let field = app.highlighted_field();
    let scale = ui.ctx().pixels_per_point();
    let pixels = (TILE.x * scale * PICTURE_SCALE).round().clamp(64.0, 1024.0) as u32;
    let frame = Frame {
        selected,
        listing,
        field,
        can_give: app.command_enabled("data_graphic.field").is_ok(),
        can_apply: app.command_enabled("data_graphic.apply").is_ok(),
        pixels,
        scale,
    };
    let ctx = ui.ctx().clone();
    let Some(field) = frame.field.clone() else {
        // No field: This Document holds No Data Graphic alone, and the headings of the types wait for a field.
        heading(ui, cx, "Choose a field in Data Graphic Fields to give it a style: a callout, an icon set, a data bar or colours.");
        group(app, ui, cx, &frame, "This Document", &[remove_tile(&frame)]);
        rest_of_menu(app, ui, cx, &ctx, &frame, create_row);
        return;
    };
    heading(ui, cx, &format!("Field: {}", field.label));
    // This Document: No Data Graphic, then the styles the drawing's data graphics use.
    let mut here = vec![remove_tile(&frame)];
    for used in styles_in_use(&frame.listing) {
        here.extend(style_tile(app, &ctx, &frame, used, &field, true));
    }
    group(app, ui, cx, &frame, "This Document", &here);
    // The census's headings and tiles, and after them the other styles the engine draws.
    let mut more = Vec::new();
    for (title, kind) in [("Callout", ItemType::Text), ("Icon Set", ItemType::IconSet), ("Data Bar", ItemType::DataBar)] {
        let (named, others) = census_split(kind);
        let tiles: Vec<Tile> = named.into_iter().filter_map(|style| style_tile(app, &ctx, &frame, (kind, style), &field, false)).collect();
        group(app, ui, cx, &frame, title, &tiles);
        more.extend(others.into_iter().filter_map(|style| style_tile(app, &ctx, &frame, (kind, style), &field, false)));
    }
    let colours = colour_tiles(app, &ctx, &frame, &field);
    group(app, ui, cx, &frame, "Color by Value", &colours);
    group(app, ui, cx, &frame, "More styles", &more);
    rest_of_menu(app, ui, cx, &ctx, &frame, create_row);
}

/// No Data Graphic, the first tile of This Document: it takes the graphic off the shapes selected.
fn remove_tile(frame: &Frame) -> Tile {
    let quiet = if !frame.can_apply {
        Some("not available now")
    } else if !frame.selected.has_graphic {
        Some("select a shape that has a data graphic")
    } else {
        None
    };
    Tile { element: "none".to_owned(), name: "No Data Graphic".to_owned(), picture: None, current: false, quiet, gives: Gives::Remove }
}

/// Available Data Graphics, DiaCraft designs and Create New Data Graphic..., which the menu has with a field highlighted or without.
fn rest_of_menu(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, ctx: &Context, frame: &Frame, create_row: bool) {
    let graphics = graphic_tiles(app, ctx, frame);
    if !graphics.is_empty() {
        group(app, ui, cx, frame, "Available Data Graphics", &graphics);
        let picked = app.ui.data_graphics.picked.clone().filter(|name| frame.listing.graphics.iter().any(|g| g.name.eq_ignore_ascii_case(name)));
        match picked {
            Some(name) => graphic_menu(app, ui, cx, frame, &name),
            None => app.ui.data_graphics.picked = None,
        }
    }
    let designs = design_tiles(app, ctx, frame);
    group(app, ui, cx, frame, "DiaCraft designs", &designs);
    // The Advanced Data Graphics menu holds its own Create New Data Graphic... row under the body.
    if !create_row {
        return;
    }
    ui.add_space(4.0);
    let create = crate::commands::known("window.newDataGraphic") && app.command_enabled("window.newDataGraphic").is_ok();
    if row(app, ui, cx, "menu.datagraphic.new", "Create New Data Graphic...", create, false) {
        app.run_ribbon_params(ctx, "window.newDataGraphic", &json!({}));
        chosen(app, ui);
    }
}
