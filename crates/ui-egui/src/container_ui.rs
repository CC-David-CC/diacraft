//! Containers in the window: the Insert tab's Container gallery, the Container Format tab that shows while a container is selected, the right-click row that adds a
//! shape to the container beneath it, and the light a container gives when one of its members is selected.
//!
//! **A container that holds `User.msvSDContainerNoRibbon` TRUE gets no Container Format tab**: the reference's Swimlane List, and the frame, the lanes, the phases and the
//! separators of a cross-functional flowchart, a pool and its lane, a UML activity's containers and a legend's containers (census); a UML classifier gets none either. The
//! engine says so for each container selected (`container.info`'s `format_tab`); the tab shows only while one that brings it is selected ([`DiacraftApp::container_selected`]). **The commands
//! act all the same**: the engine says too (`window_acts`) which containers the window's commands leave out, a list that holds the row and a classifier, and those it says it of are left out of
//! what the tab shows and acts on.
//!
//! **The window holds no container state of its own.** What the tab shows (the style, the heading's side, the resizing, the margin, the lock) is read from the engine with
//! `container.info` for the shapes selected, once for each revision of the drawing, page and selection ([`DiacraftApp::refresh_container_view`]); and every press is a command of
//! the engine (`container.add`, `container.style`, `container.heading`, `container.margin`, `container.fit`, `container.auto_resize`, `container.lock`, `container.disband`,
//! `container.select_contents`, `container.add_member`) sent by the window command `window.containerAdd` or `window.containerDo`, which add what only the window knows: the shapes
//! selected, the page on view and the middle of the view (an empty container is dropped there).
//!
//! **The gallery** has the older styles, whose tiles are drawn here in the theme's colours from the engine's table (`diacraft_engine::draw::container::GALLERY`): a frame, a strip and a mark for the
//! heading; and the designs, whose tiles are **pictures of the designs themselves**, drawn by the renderer from `draw::container::design_sample` when the gallery first opens at a
//! screen's scale and then kept. No picture file is in the program, and no picture of another application is copied. The keyboard walks the tiles (the menu's arrows), the tile that has the focus has a
//! ring inside it, and Enter chooses it.

use std::collections::{HashMap, HashSet};

use diacraft_engine::EngineError;
use diacraft_engine::draw::container::{DESIGNS, DesignSpec, Frame, GALLERY, SAMPLE_UNITS, StyleSpec, design_sample};
use diacraft_engine::stencil::Units;
use diacraft_render::{Renderer, View};
use egui::{
    ColorImage, Context, CornerRadius, Painter, Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, pos2, vec2,
};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::edit::Cx as Canvas;
use crate::help::ScreenTips as _;
use crate::ribbon::controls::{Cx, chosen};
use crate::ribbon::spec::{CONTAINER_MARGIN_ITEMS_METRIC, CONTAINER_MARGIN_ITEMS_US, Ctl, Mark};
use crate::theme::{self, Tokens, size};
use crate::widgets;

/// The most shapes the tab asks the engine about at once (a selection of more is not one a container's tab is read for).
const MAX_ASKED: usize = 4_096;

/// The lengths of the Margins menu in a metric drawing, in paper inches, them: each matches the label of the same
/// row of [`CONTAINER_MARGIN_ITEMS_METRIC`].
pub(crate) const MARGIN_PRESETS_METRIC: [(&str, f64); 9] = [
    ("0 mm", 0.0),
    ("2.5 mm", 0.098425),
    ("5 mm", 0.19685),
    ("7.5 mm", 0.295276),
    ("10 mm", 0.393701),
    ("15 mm", 0.590551),
    ("20 mm", 0.787402),
    ("30 mm", 1.181102),
    ("40 mm", 1.574803),
];

/// The lengths of the Margins menu in a drawing of US units, in paper inches: each matches the label of the same row of [`CONTAINER_MARGIN_ITEMS_US`].
pub(crate) const MARGIN_PRESETS_US: [(&str, f64); 9] = [
    ("0 in", 0.0),
    ("0.0625 in", 0.0625),
    ("0.125 in", 0.125),
    ("0.1875 in", 0.1875),
    ("0.25 in", 0.25),
    ("0.375 in", 0.375),
    ("0.5 in", 0.5),
    ("0.75 in", 0.75),
    ("1 in", 1.0),
];

/// Both lists, for the row a container's margin stands for (`Mark::ContainerMargin`).
pub(crate) const MARGIN_PRESETS: [&[(&str, f64)]; 2] = [&MARGIN_PRESETS_METRIC, &MARGIN_PRESETS_US];

/// The size of a tile of the older styles, the room between two, and the tiles in a row.
const TILE: egui::Vec2 = egui::vec2(60.0, 42.0);
const GAP: f32 = 6.0;
const COLUMNS: usize = 4;
/// The size of a design's tile (the shape of the page its picture is) and the designs in a row: three, as the boards show them.
const DESIGN_TILE: egui::Vec2 = egui::vec2(82.0, 47.0);
const DESIGN_COLUMNS: usize = 3;

/// What the engine says of one container selected.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Facts {
    pub id: u32,
    pub style: Option<String>,
    pub heading: String,
    pub resize: String,
    /// In paper inches.
    pub margin: f64,
    pub locked: bool,
    pub members: Vec<u32>,
    /// Whether a design can be put on it.
    pub takes_designs: bool,
    /// Whether its Lock Container is fixed (`container.info`'s `lock_fixed`: a cross-functional flowchart's frame).
    pub lock_fixed: bool,
    /// Whether a selection of it brings the Container Format tab (`container.info`'s `format_tab`): not a container that holds `User.msvSDContainerNoRibbon` TRUE, a cross-functional
    /// flowchart's frame, lane or phase for one, nor a classifier. Its commands act all the same.
    pub tab: bool,
}

/// What the Container Format tab shows of the selection.
#[derive(Debug, Default)]
pub struct ContainerView {
    /// The drawing's revision, the page and the selection this was read for.
    key: Option<(u64, u32, Vec<u32>)>,
    /// The containers among the shapes selected.
    pub(crate) containers: Vec<Facts>,
    /// For a shape selected that is no container, the containers that hold it (they are lit).
    pub(crate) held_by: Vec<(u32, Vec<u32>)>,
    /// The pictures of the designs' tiles: kept while the selection changes.
    pictures: Pictures,
}

/// The pictures of the tiles of the designs, by design and by the pixels they were drawn at.
#[derive(Default)]
struct Pictures {
    kept: HashMap<(&'static str, u32), TextureHandle>,
}

impl std::fmt::Debug for Pictures {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Pictures").field("kept", &self.kept.len()).finish()
    }
}

/// The picture of the design `id`, `width` pixels wide, or `None` when it could not be drawn.
fn draw_picture(ctx: &Context, renderer: &mut Renderer, id: &str, width: u32) -> Option<TextureHandle> {
    let doc = design_sample(id).ok()?;
    let page = doc.first_foreground_page()?.id;
    let inches = SAMPLE_UNITS.0 / 72.0;
    let view = View::fit_page(&doc, page, f64::from(width) / inches)?;
    let rendered = renderer.render(&doc, page, &view);
    let size = [usize::try_from(rendered.width).ok()?, usize::try_from(rendered.height).ok()?];
    if rendered.rgba_premul.len() != size[0].checked_mul(size[1])?.checked_mul(4)? {
        return None;
    }
    let image = ColorImage::from_rgba_premultiplied(size, &rendered.rgba_premul);
    Some(ctx.load_texture(format!("container-tile-{id}-{width}"), image, TextureOptions::LINEAR))
}

fn ids_in(list: &Value) -> Vec<u32> {
    list.as_array().map(|a| a.iter().filter_map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok())).collect()).unwrap_or_default()
}

fn refused(cmd: &str, msg: &str) -> EngineError {
    EngineError::BadParams { cmd: cmd.to_owned(), msg: msg.to_owned() }
}

impl DiacraftApp {
    /// Reads what the Container Format tab shows, if the drawing, the page or the selection has changed since it was read. Called before the ribbon is drawn.
    pub(crate) fn refresh_container_view(&mut self) {
        let Some(page) = self.current_page() else {
            let pictures = std::mem::take(&mut self.ui.container.pictures);
            self.ui.container = ContainerView { pictures, ..ContainerView::default() };
            return;
        };
        let selection: Vec<u32> = self.selection().iter().copied().take(MAX_ASKED).collect();
        let key = (self.session.revision(), page, selection.clone());
        if self.ui.container.key.as_ref() == Some(&key) {
            return;
        }
        let mut view = ContainerView { key: Some(key), ..ContainerView::default() };
        if !selection.is_empty()
            && self.session.document().is_some()
            && let Ok(answer) = self.session.execute("container.info", &json!({"ids": selection, "page": page}))
        {
            for c in answer["containers"].as_array().into_iter().flatten() {
                // A list that asks for no tab, and a classifier, are no container to the window's commands; any other container is, whether or not it brings the tab.
                if c["window_acts"].as_bool() == Some(false) {
                    continue;
                }
                let id = c["id"].as_u64().and_then(|n| u32::try_from(n).ok()).unwrap_or(0);
                view.containers.push(Facts {
                    id,
                    style: c["style"].as_str().map(str::to_owned),
                    heading: c["heading"].as_str().unwrap_or("top").to_owned(),
                    resize: c["resize"].as_str().unwrap_or("expand").to_owned(),
                    margin: c["margin"].as_f64().unwrap_or(0.0),
                    locked: c["locked"].as_bool().unwrap_or(false),
                    members: ids_in(&c["members"]),
                    takes_designs: c["takes_designs"].as_bool().unwrap_or(false),
                    lock_fixed: c["lock_fixed"].as_bool().unwrap_or(false),
                    tab: c["format_tab"].as_bool().unwrap_or(true),
                });
            }
            for h in answer["held_by"].as_array().into_iter().flatten() {
                if let Some(id) = h["id"].as_u64().and_then(|n| u32::try_from(n).ok()) {
                    view.held_by.push((id, ids_in(&h["containers"])));
                }
            }
        }
        view.pictures = std::mem::take(&mut self.ui.container.pictures);
        self.ui.container = view;
    }

    /// The pictures of the designs' tiles at `width` pixels, in the designs' order, drawing those that are not kept.
    fn design_tiles(&mut self, ctx: &Context, width: u32) -> Vec<Option<TextureHandle>> {
        let mut renderer = None;
        DESIGNS
            .iter()
            .map(|d| {
                let key = (d.id, width);
                if let Some(kept) = self.ui.container.pictures.kept.get(&key) {
                    return Some(kept.clone());
                }
                let made = draw_picture(ctx, renderer.get_or_insert_with(Renderer::new), d.id, width);
                if let Some(picture) = &made {
                    self.ui.container.pictures.kept.insert(key, picture.clone());
                }
                made
            })
            .collect()
    }

    /// What the window knows of containers, for the window state: the containers among the shapes selected, and for a member selected the containers that hold it.
    pub(crate) fn container_state(&self) -> Value {
        let held: Vec<Value> = self.ui.container.held_by.iter().map(|(id, holders)| json!({"id": id, "containers": holders})).collect();
        json!({"selected": self.ui.container.containers.iter().map(|c| c.id).collect::<Vec<_>>(), "heldBy": held})
    }

    /// Whether a container that brings the Container Format tab is selected: what makes the tab show. A container that holds `User.msvSDContainerNoRibbon` TRUE brings
    /// none, though the commands act on it.
    pub(crate) fn container_selected(&self) -> bool {
        self.ui.container.containers.iter().any(|c| c.tab)
    }

    /// `window.containerAdd`: a container of the gallery's `style` (the default style when `None`) round the shapes selected, or an empty one in the middle of the view; the
    /// container is selected, so that its tab shows.
    pub(crate) fn container_add(&mut self, style: Option<&str>) -> diacraft_engine::Result<()> {
        const ID: &str = "window.containerAdd";
        let page = self.current_page().ok_or_else(|| refused(ID, "no document open"))?;
        let ids: Vec<u32> = self.selection().to_vec();
        let mut params = json!({"page": page});
        if let (Some(map), Some(style)) = (params.as_object_mut(), style) {
            map.insert("style".to_owned(), json!(style));
        }
        if ids.is_empty() {
            let mut middle = (0.0, 0.0);
            self.with_view(|view, _| middle = view.center);
            if let Some(map) = params.as_object_mut() {
                map.insert("x".to_owned(), json!(middle.0));
                map.insert("y".to_owned(), json!(middle.1));
            }
        } else if let Some(map) = params.as_object_mut() {
            map.insert("ids".to_owned(), json!(ids));
        }
        let answer = self.execute("container.add", &params)?;
        if let Some(id) = answer["id"].as_u64().and_then(|n| u32::try_from(n).ok()) {
            self.select(&[id]);
        }
        Ok(())
    }

    /// `window.containerDo`: what the Container Format tab and the right-click row do, to the containers selected (or the shapes, for `add_member`).
    pub(crate) fn container_do(&mut self, op: &str, value: Option<&str>) -> diacraft_engine::Result<()> {
        const ID: &str = "window.containerDo";
        let page = self.current_page().ok_or_else(|| refused(ID, "no document open"))?;
        let shapes: Vec<u32> = self.selection().to_vec();
        let containers: Vec<u32> = self.ui.container.containers.iter().map(|c| c.id).collect();
        let named = |what: &str| value.ok_or_else(|| refused(ID, &format!("`{op}` needs a `value`: {what}")));
        if op != "add_member" && containers.is_empty() {
            return Err(refused(ID, "no container is selected"));
        }
        match op {
            "style" => self.execute("container.style", &json!({"ids": containers, "style": named("a style of the gallery")?, "page": page}))?,
            "heading" if value == Some("rotate") => self.execute("container.heading", &json!({"ids": containers, "rotate": true, "page": page}))?,
            "heading" => {
                self.execute("container.heading", &json!({"ids": containers, "side": named("top, right, bottom, left or rotate")?, "page": page}))?
            }
            "margin" => {
                let margin = match named("a margin: none, narrow, medium, wide or inches")?.parse::<f64>() {
                    Ok(inches) => json!(inches),
                    Err(_) => json!(value),
                };
                self.execute("container.margin", &json!({"ids": containers, "margin": margin, "page": page}))?
            }
            "fit" => self.execute("container.fit", &json!({"ids": containers, "page": page}))?,
            "auto_resize" => {
                self.execute("container.auto_resize", &json!({"ids": containers, "mode": named("none, expand or fit")?, "page": page}))?
            }
            "lock" => self.execute("container.lock", &json!({"ids": containers, "page": page}))?,
            "disband" => {
                // The shapes the frames held are left selected.
                let held: Vec<u32> = self.ui.container.containers.iter().flat_map(|c| c.members.iter().copied()).collect();
                let answer = self.execute("container.disband", &json!({"ids": containers, "page": page}))?;
                self.select(&held);
                answer
            }
            "select_contents" => {
                let answer = self.execute("container.select_contents", &json!({"ids": containers, "page": page}))?;
                self.select(&ids_in(&answer["ids"]));
                answer
            }
            "add_member" => {
                if shapes.is_empty() {
                    return Err(refused(ID, "nothing is selected"));
                }
                self.execute("container.add_member", &json!({"ids": shapes, "page": page}))?
            }
            other => {
                return Err(refused(
                    ID,
                    &format!("no operation `{other}`: style, heading, margin, fit, auto_resize, lock, disband, select_contents or add_member"),
                ));
            }
        };
        Ok(())
    }

    /// `window.containerDo` and `window.containerAdd` from a map of parameters.
    pub(crate) fn container_window_command(&mut self, id: &str, p: &Map<String, Value>) -> diacraft_engine::Result<()> {
        let text = |key: &str| p.get(key).and_then(Value::as_str);
        if id == "window.containerAdd" {
            return self.container_add(text("style"));
        }
        let op = text("op").ok_or_else(|| refused(id, "missing `op`"))?;
        self.container_do(op, text("value"))
    }

    /// Whether every container selected is locked (what Lock Container shows pressed).
    pub(crate) fn container_locked(&self) -> bool {
        let c = &self.ui.container.containers;
        !c.is_empty() && c.iter().all(|f| f.locked)
    }

    /// Whether `window.containerDo` with the parameters `args` (a control's, as JSON text) can run now, and if not why. Fit to Contents and Select Contents
    /// need a container that holds a shape, and Lock Container none whose lock is fixed, a cross-functional flowchart's frame
    /// Every other operation is as the command is.
    pub(crate) fn container_verdict_for(&self, args: &str) -> std::result::Result<(), String> {
        let op = serde_json::from_str::<Value>(args).ok().and_then(|v| v.get("op").and_then(Value::as_str).map(str::to_owned));
        self.command_enabled("window.containerDo")?;
        if op.as_deref() == Some("lock")
            && let Some(frame) = self.ui.container.containers.iter().find(|c| c.lock_fixed)
        {
            return Err(format!("container {} is the frame of a cross-functional flowchart, whose Lock Container is fixed", frame.id));
        }
        if !matches!(op.as_deref(), Some("fit" | "select_contents")) {
            return Ok(());
        }
        let containers = &self.ui.container.containers;
        if containers.is_empty() {
            return Err("no container is selected".to_owned());
        }
        if containers.iter().all(|c| c.members.is_empty()) {
            return Err("the container holds no shapes".to_owned());
        }
        Ok(())
    }

    /// Whether the row of a menu that names a setting of the containers selected is the setting they all have.
    pub(crate) fn container_mark_is_current(&self, mark: Mark) -> bool {
        let c = &self.ui.container.containers;
        if c.is_empty() {
            return false;
        }
        match mark {
            Mark::ContainerResize(word) => c.iter().all(|f| f.resize == word),
            Mark::ContainerHeading(word) => c.iter().all(|f| f.heading == word),
            Mark::ContainerMargin(label) => MARGIN_PRESETS
                .iter()
                .flat_map(|p| p.iter())
                .find(|(name, _)| *name == label)
                .is_some_and(|(_, inches)| c.iter().all(|f| (f.margin - inches).abs() < 1.0e-6)),
            _ => false,
        }
    }

    /// The light a container gives while one of its members is selected: its frame in the edit colour, over the picture.
    pub(crate) fn paint_container_glow(&self, painter: &Painter, t: &Tokens, cx: &Canvas) {
        if self.ui.edit.scene().is_none_or(|s| s.page != cx.page) {
            return;
        }
        let mut lit: HashSet<u32> = HashSet::new();
        for (_, holders) in &self.ui.container.held_by {
            for c in holders {
                if !lit.insert(*c) {
                    continue;
                }
                if let Some(corners) = self.scene_corners(*c) {
                    let corners: Vec<Pos2> = corners.iter().map(|p| cx.screen_at(*p)).collect();
                    painter.add(Shape::closed_line(corners, Stroke::new(3.0, t.edit_line)));
                }
            }
        }
    }
}

// ---- the tiles ---------------------------------------------------------------------------------------------------------------------------------

/// The rings of a tile: the accent round the look the container has or the one under the pointer, a quiet line otherwise, and inside the tile the keyboard's focus is on a pair of rings (the accent
/// and the colour that stands on it) that no picture on the tile can be taken for, and that the mark of the look the container has does not hide.
fn rings(painter: &Painter, t: &Tokens, r: Rect, current: bool, hovered: bool, focused: bool) {
    let ring = if current {
        Stroke::new(2.0, t.accent)
    } else if hovered {
        Stroke::new(1.5, t.accent_hover)
    } else {
        Stroke::new(1.0, t.input_border)
    };
    painter.rect_stroke(r, CornerRadius::same(3), ring, StrokeKind::Inside);
    if focused {
        painter.rect_stroke(r.shrink(2.0), CornerRadius::same(2), Stroke::new(2.0, t.accent), StrokeKind::Inside);
        painter.rect_stroke(r.shrink(4.0), CornerRadius::same(1), Stroke::new(1.0, t.accent_text), StrokeKind::Inside);
    }
}

/// Draws the tile of `style` in `r`: the frame, the strip with its divider and the mark where the heading goes, in the theme's ink.
fn paint_style(painter: &Painter, t: &Tokens, r: Rect, style: &StyleSpec, enabled: bool) {
    let ink = if enabled { t.icon_ink } else { t.icon_ink_disabled };
    painter.rect_filled(r, CornerRadius::same(3), t.input_fill);
    let inner = r.shrink2(vec2(7.0, 6.0));
    if style.tint {
        painter.rect_filled(inner, 0.0, t.edit_fill);
    }
    let weight = if style.frame == Frame::Heavy { 2.2 } else { 1.0 };
    let stroke = Stroke::new(weight, ink);
    let corners = [inner.left_top(), inner.right_top(), inner.right_bottom(), inner.left_bottom()];
    match style.frame {
        Frame::Plain | Frame::Heavy => {
            painter.rect_stroke(inner, 0.0, stroke, StrokeKind::Inside);
        }
        Frame::Dashed => {
            let mut line = corners.to_vec();
            line.push(corners[0]);
            painter.extend(Shape::dashed_line(&line, Stroke::new(1.0, ink), 3.0, 2.0));
        }
        Frame::Brackets => {
            let arm = 7.0;
            for (corner, dx, dy) in [(corners[0], 1.0, 1.0), (corners[1], -1.0, 1.0), (corners[2], -1.0, -1.0), (corners[3], 1.0, -1.0)] {
                painter.line_segment([corner + vec2(dx * arm, 0.0), corner], stroke);
                painter.line_segment([corner, corner + vec2(0.0, dy * arm)], stroke);
            }
        }
        // The gallery has no style with only an edge (that look is the phase's of a cross-functional flowchart).
        Frame::Open | Frame::Edge => {}
    }
    let band = 8.0;
    if style.strip {
        let y = inner.top() + band;
        painter.line_segment([pos2(inner.left(), y), pos2(inner.right(), y)], Stroke::new(1.0, ink));
    }
    // The heading: a short bar in the strip's place, at the left or in the middle.
    let bar = vec2(16.0, 2.5);
    let at_y = inner.top() + band / 2.0 - bar.y / 2.0 + if style.strip { 0.0 } else { 1.5 };
    let x = if style.centred { inner.center().x - bar.x / 2.0 } else { inner.left() + 4.0 };
    painter.rect_filled(Rect::from_min_size(pos2(x, at_y), bar), 1.0, ink);
}

/// What a tile of a gallery does when it is chosen.
struct Choice<'a> {
    ctl: &'a Ctl,
    adds: bool,
}

impl Choice<'_> {
    /// Sends the control's command with the look `id`, and closes the menu.
    fn press(&self, app: &mut DiacraftApp, ui: &Ui, id: &str) {
        let params = if self.adds { json!({"style": id}) } else { json!({"op": "style", "value": id}) };
        if let Some(command) = self.ctl.command {
            app.run_ribbon_params(ui.ctx(), command, &params);
        }
        chosen(app, ui);
    }
}

/// A tile's place and response: pressed by the pointer or by Enter while it can be used.
fn allocate(ui: &mut Ui, size: egui::Vec2, enabled: bool, current: bool, name: &str) -> (Rect, egui::Response) {
    let (r, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    widgets::name_toggle(&resp, enabled, current, name);
    (r, resp)
}

/// The rows of the Margins menu for a page of `units`: the census's nine lengths, in millimetres or in inches.
fn margin_items(units: Units) -> &'static [Ctl] {
    match units {
        Units::Metric => CONTAINER_MARGIN_ITEMS_METRIC,
        Units::Us => CONTAINER_MARGIN_ITEMS_US,
    }
}

/// The units of the page on view, which choose the lengths the Margins menu lists; US with no page.
fn page_units(app: &DiacraftApp) -> Units {
    app.session.document().map_or(Units::Us, |doc| app.page_on_view().map_or(Units::Us, |page| Units::of_page(doc, page)))
}

/// The Margins menu of the Container Format tab: the nine lengths of the page's units, the one every container selected has marked (`container_ui.rs`).
pub(crate) fn margins_menu(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx) {
    for item in margin_items(page_units(app)) {
        crate::ribbon::controls::menu_row(app, ui, cx, item);
    }
}

/// The gallery's tiles in a menu, under a control: a press on one sends the control's command with its style. The Insert tab's control adds a container (`window.containerAdd`); the
/// Container Format tab's changes the look of the containers selected (`window.containerDo`), and marks the one they have. The older styles come first, then the designs.
pub(crate) fn style_menu(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, ctl: &Ctl) {
    let adds = ctl.command == Some("window.containerAdd");
    let enabled = ctl.command.is_some_and(|c| app.command_enabled(c).is_ok());
    let current: Option<String> = if adds {
        None
    } else {
        app.ui.container.containers.first().filter(|_| app.ui.container.containers.len() == 1).and_then(|f| f.style.clone())
    };
    let designs_enabled = enabled && (adds || app.ui.container.containers.iter().all(|f| f.takes_designs));
    let choice = Choice { ctl, adds };
    heading(ui, cx, "Styles");
    for row in GALLERY.chunks(COLUMNS) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for style in row {
                let marked = current.as_deref() == Some(style.id);
                let (r, resp) = allocate(ui, TILE, enabled, marked, style.name);
                paint_style(ui.painter(), &cx.t, r, style, enabled);
                rings(ui.painter(), &cx.t, r, marked || (resp.hovered() && enabled), false, resp.has_focus());
                app.note(format!("menu.container.{}", style.id), r, enabled);
                let resp = resp.menu_tip(style.name);
                if resp.clicked() && enabled {
                    choice.press(app, ui, style.id);
                }
            }
        });
        ui.add_space(GAP / 2.0);
    }
    ui.add_space(2.0);
    heading(ui, cx, "Designs");
    // The pixels a tile takes on this screen, so that a picture is as sharp as the screen is.
    let pixels = (DESIGN_TILE.x * ui.ctx().pixels_per_point()).round().clamp(32.0, 512.0) as u32;
    let pictures = app.design_tiles(ui.ctx(), pixels);
    let mut tiles = DESIGNS.iter().zip(pictures).peekable();
    while tiles.peek().is_some() {
        let row: Vec<(&DesignSpec, Option<TextureHandle>)> = tiles.by_ref().take(DESIGN_COLUMNS).collect();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for (design, picture) in row {
                design_tile(app, ui, cx, &choice, design, picture, designs_enabled, current.as_deref() == Some(design.id));
            }
        });
        ui.add_space(GAP / 2.0);
    }
}

/// One design's tile: its picture, quiet when a design cannot be put on what is selected.
#[allow(clippy::too_many_arguments, reason = "what one tile is drawn from")]
fn design_tile(
    app: &mut DiacraftApp,
    ui: &mut Ui,
    cx: Cx,
    choice: &Choice<'_>,
    design: &DesignSpec,
    picture: Option<TextureHandle>,
    enabled: bool,
    current: bool,
) {
    let (r, resp) = allocate(ui, DESIGN_TILE, enabled, current, design.name);
    let t = &cx.t;
    ui.painter().rect_filled(r, CornerRadius::same(3), t.input_fill);
    let inner = r.shrink(1.0);
    match picture {
        Some(picture) if enabled => {
            ui.painter().image(picture.id(), inner, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), t.picture_tint);
        }
        // A quiet tile shows no design, only the quiet fill, as the Themes tiles do.
        _ => {
            ui.painter().rect_filled(inner, CornerRadius::same(2), t.icon_fill_disabled);
        }
    }
    rings(ui.painter(), t, r, current, resp.hovered() && enabled, resp.has_focus());
    app.note(format!("menu.container.{}", design.id), r, enabled);
    let words = if enabled { design.name.to_owned() } else { format!("{} (not for the shape selected)", design.name) };
    let resp = resp.menu_tip(words);
    if resp.clicked() && enabled {
        choice.press(app, ui, design.id);
    }
}

fn heading(ui: &mut Ui, cx: Cx, text: &str) {
    ui.label(RichText::new(text).font(theme::font(size::LABEL)).color(cx.t.text_dim));
}

/// The width the gallery's menu needs, in points.
pub(crate) const fn menu_width() -> f32 {
    let older = COLUMNS as f32 * TILE.x + (COLUMNS as f32 - 1.0) * GAP;
    let designs = DESIGN_COLUMNS as f32 * DESIGN_TILE.x + (DESIGN_COLUMNS as f32 - 1.0) * GAP;
    (if older > designs { older } else { designs }) + 16.0
}
