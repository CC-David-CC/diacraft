//! The theme colour sets in the Design tab's Variants gallery, Colors menu (`docs/editing-commands.md`).
//!
//! Under the four colour variants of the page's theme the menu lists, under **Built-In**, the 24 sets of the engine (`diacraft_engine::theme::color_sets`). A row shows the set's name, its
//! landscape (drawn from `color_set_art.rs`, in the set's own inks, never a picture), its six accents and its two pairs: the light background with the text that goes on it, and the dark
//! one with its own. A press sends `theme.color_set` for the page on view, the set the page has is marked, and the pointer on a row shows the set on the page (`theme_preview.rs`: a preview
//! is no edit). The window holds nothing of a set: the colours are the engine's and the page's choice is read from the drawing.
//!
//! **Custom**, above Built-In and drawn only when the drawing has sets of its own, lists them in the drawing's order: each a
//! sample (its Background, "Aa" in Dark and a shape in Accent 1), its name, its six accents and two pairs (Light with Dark text, Dark with Light), pressed, marked and previewed as a built-in
//! set is, with the id `custom:<name>`. A right click shows under the row (egui cannot open a context menu inside a menu): Apply to All Pages, Apply to Current Page (ticked when the page has
//! the set), Edit... (`window.themeColors`), Duplicate and Delete. Delete of a set in use is refused by the command, and the refusal is said in the window's notice.

use diacraft_engine::formatting::Rgb;
use diacraft_engine::theme::{CUSTOM_PREFIX, ColorSet, PreviewRequest, Selection, color_sets, selection_of};
use egui::epaint::{Mesh, Shape};
use egui::{Align2, Color32, CornerRadius, Painter, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::json;

use super::color_set_art::{ART_HEIGHT, ART_WIDTH, Piece, motif};
use super::controls::{Cx, chosen, elided};
use super::design::CustomTile;
use crate::app::DiacraftApp;
use crate::edit::geom::triangulate;
use crate::help::ScreenTips as _;
use crate::theme::{self, size};
use crate::widgets::{self, label_colour, paint_button_bg};

/// The width the Colors menu is at least, in points: a row's landscape, its six accents and its two pairs.
pub(super) const WIDTH: f32 = 276.0;

/// The height of a row.
const ROW_HEIGHT: f32 = 44.0;
/// The landscape of a row, in points, at the full width: the shape of a board's picture.
const ART: egui::Vec2 = vec2(104.0, 104.0 * ART_HEIGHT / ART_WIDTH);
/// The side of an accent's swatch and the gap between two.
const SWATCH: f32 = 10.0;
const SWATCH_GAP: f32 = 2.0;
/// The size of the chip that holds a pair.
const PAIR: egui::Vec2 = vec2(24.0, 14.0);

fn colour(Rgb(r, g, b): Rgb) -> Color32 {
    theme::document_colour(r, g, b)
}

/// The colour of the set's accent `n` (1 to 6): the sky's for a number past them.
fn ink(set: &ColorSet, n: u8) -> Color32 {
    colour(set.accents().get(usize::from(n.saturating_sub(1))).copied().unwrap_or_else(|| set.light_background()))
}

/// A filled simple polygon: cut into triangles, with an outline of its own colour that softens its edges.
fn fill_polygon(painter: &Painter, points: Vec<Pos2>, fill: Color32) {
    let corners: Vec<(f64, f64)> = points.iter().map(|p| (f64::from(p.x), f64::from(p.y))).collect();
    let mut mesh = Mesh::default();
    for p in &points {
        mesh.colored_vertex(*p, fill);
    }
    for [a, b, c] in triangulate(&corners) {
        if let (Ok(a), Ok(b), Ok(c)) = (u32::try_from(a), u32::try_from(b), u32::try_from(c)) {
            mesh.add_triangle(a, b, c);
        }
    }
    painter.add(Shape::mesh(mesh));
    painter.add(Shape::closed_line(points, Stroke::new(0.75, fill)));
}

/// The landscape of `set` in `area`: its sky, then its pieces back to front, clipped to the area.
fn paint_motif(painter: &Painter, area: Rect, set: &ColorSet) {
    let painter = painter.with_clip_rect(area);
    painter.rect_filled(area, CornerRadius::ZERO, colour(set.light_background()));
    let (sx, sy) = (area.width() / ART_WIDTH, area.height() / ART_HEIGHT);
    let at = |(x, y): (i16, i16)| pos2(area.left() + f32::from(x) * sx, area.top() + f32::from(y) * sy);
    let radius = |(x, y): (i16, i16)| vec2(f32::from(x) * sx, f32::from(y) * sy);
    for piece in motif(set.id()).unwrap_or_default() {
        match *piece {
            Piece::Area(i, points) => fill_polygon(&painter, points.iter().map(|p| at(*p)).collect(), ink(set, i)),
            Piece::Disc(i, centre, r) => {
                painter.add(Shape::ellipse_filled(at(centre), radius(r), ink(set, i)));
            }
            Piece::Ring(i, centre, r, width) => {
                painter.add(Shape::ellipse_stroke(at(centre), radius(r), Stroke::new((f32::from(width) * sy).max(0.6), ink(set, i))));
            }
        }
    }
}

/// A pair: a chip of the background with "Aa" in the text colour that goes on it.
fn paint_pair(painter: &Painter, chip: Rect, background: Color32, text: Color32, outline: Color32, font: f32) {
    painter.rect(chip, CornerRadius::same(2), background, Stroke::new(1.0, outline), StrokeKind::Outside);
    painter.text(chip.center(), Align2::CENTER_CENTER, "Aa", theme::font(font), text);
}

/// The six accents and the two pairs of a row, the middle of them at `bottom` and the first at `left`.
fn paint_chips(painter: &Painter, cx: Cx, left: f32, bottom: f32, scale: f32, accents: [Rgb; 6], pairs: [(Rgb, Rgb); 2]) {
    let mut x = left;
    for accent in accents {
        let chip = Rect::from_min_size(pos2(x, bottom - SWATCH * scale / 2.0), vec2(SWATCH, SWATCH) * scale);
        painter.rect(chip, CornerRadius::same(1), colour(accent), Stroke::new(1.0, cx.t.input_border), StrokeKind::Outside);
        x += (SWATCH + SWATCH_GAP) * scale;
    }
    x += 6.0 * scale;
    for (background, text) in pairs {
        let chip = Rect::from_min_size(pos2(x, bottom - PAIR.y * scale / 2.0), PAIR * scale);
        paint_pair(painter, chip, colour(background), colour(text), cx.t.input_border, size::GROUP * scale);
        x += (PAIR.x + 3.0) * scale;
    }
}

/// One row: its place, its states and what is drawn of the set. The row shrinks with a menu narrower than [`WIDTH`] (one cut to the room beside its parent), so that nothing runs past it.
fn row(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, set: &ColorSet, held: Option<Selection>, enabled: bool) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), if enabled { Sense::click() } else { Sense::hover() });
    let current = enabled && held.is_some_and(|s| s.colours == set.scheme());
    widgets::name_toggle(&resp, enabled, current, set.name());
    paint_button_bg(ui, rect, &resp, enabled, current, &cx.t, 3);
    let scale = (rect.width() / WIDTH).min(1.0);
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    let art = Rect::from_min_size(pos2(rect.left() + 6.0 * scale, rect.center().y - ART.y * scale / 2.0), ART * scale);
    paint_motif(&painter, art, set);
    painter.rect_stroke(art, CornerRadius::ZERO, Stroke::new(1.0, cx.t.input_border), StrokeKind::Outside);
    let left = art.right() + 8.0 * scale;
    painter.text(
        pos2(left, rect.top() + 13.0),
        Align2::LEFT_CENTER,
        set.name(),
        theme::font(size::LABEL * scale.max(0.8)),
        label_colour(&cx.t, enabled),
    );
    let pairs = [(set.light_background(), set.text_on_light()), (set.dark_background(), set.text_on_dark())];
    paint_chips(&painter, cx, left, rect.top() + 31.0, scale, set.accents(), pairs);
    app.note(format!("menu.colorset.{}", set.id()), rect, enabled);
    app.note(format!("menu.colorset.{}.art", set.id()), art, enabled);
    // A press on the page's own set, at its own order of accents, changes nothing, and nothing is previewed.
    if enabled && resp.hovered() && !(current && held.is_some_and(|s| s.variation_colours == 0)) {
        app.ask_theme_preview(PreviewRequest::ColorSet { id: set.id().to_owned() });
    }
    let pressed = resp.clicked() && enabled;
    resp.menu_tip(format!("{}: {}", set.name(), set.motif));
    if pressed && let Some(page) = app.current_page() {
        app.run_ribbon_params(ui.ctx(), "theme.color_set", &json!({"set": set.id(), "page": page}));
        chosen(app, ui);
    }
}

/// The row of a set of the drawing: a press gives it to the page on view, the pointer shows it on the page, and a right click shows its rows under it.
fn custom_row(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, set: &CustomTile, held: bool, enabled: bool) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click());
    let current = enabled && held;
    let picked = app.ui.design.picked_set.as_deref() == Some(set.name.as_str());
    widgets::name_toggle(&resp, enabled, current, &set.label);
    // The ground of a chosen row is the page's set alone. The set a right click picked keeps the ground of the pointer, so that the two are not read alike.
    if picked && !current {
        ui.painter().rect_filled(rect, CornerRadius::same(3), cx.t.hover);
    }
    paint_button_bg(ui, rect, &resp, enabled, current, &cx.t, 3);
    // A drawing may hold a thousand sets: only a row on the screen is painted.
    if ui.is_rect_visible(rect) {
        let scale = (rect.width() / WIDTH).min(1.0);
        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        let art = Rect::from_min_size(pos2(rect.left() + 6.0 * scale, rect.center().y - ART.y * scale / 2.0), ART * scale);
        let [first, ..] = set.accents;
        painter.rect_filled(art, CornerRadius::ZERO, colour(set.background));
        painter.text(
            pos2(art.left() + 10.0 * scale, art.center().y),
            Align2::LEFT_CENTER,
            "Aa",
            theme::font(size::TAB * scale.max(0.8)),
            colour(set.dark),
        );
        let shape = Rect::from_min_max(
            pos2(art.center().x, art.top() + art.height() * 0.2),
            pos2(art.right() - 8.0 * scale, art.bottom() - art.height() * 0.2),
        );
        painter.rect(shape, CornerRadius::same(2), colour(first), Stroke::new(1.0, colour(set.dark)), StrokeKind::Inside);
        painter.rect_stroke(art, CornerRadius::ZERO, Stroke::new(1.0, cx.t.input_border), StrokeKind::Outside);
        let left = art.right() + 8.0 * scale;
        let font = theme::font(size::LABEL * scale.max(0.8));
        let name = elided(ui, &set.label, &font, rect.right() - left - 4.0);
        painter.text(pos2(left, rect.top() + 13.0), Align2::LEFT_CENTER, name, font, label_colour(&cx.t, enabled));
        let pairs = [(set.light, set.dark), (set.dark, set.light)];
        paint_chips(&painter, cx, left, rect.top() + 31.0, scale, set.accents, pairs);
    }
    app.note(format!("menu.custom.{}", set.label), rect, enabled);
    if enabled && !current && resp.hovered() {
        app.ask_theme_preview(PreviewRequest::ColorSet { id: format!("{CUSTOM_PREFIX}{}", set.name) });
    }
    if resp.secondary_clicked() {
        app.ui.design.picked_set = Some(set.name.clone());
        ui.ctx().request_repaint();
    }
    let pressed = resp.clicked() && enabled;
    resp.menu_tip(set.label.clone());
    if pressed && let Some(page) = app.current_page() {
        app.run_ribbon_params(ui.ctx(), "theme.color_set", &json!({"set": format!("{CUSTOM_PREFIX}{}", set.name), "page": page}));
        chosen(app, ui);
    }
}

/// A row of those a right click on a set shows, set in under it; `ticked` when it stands for what the page has. → whether it was pressed.
fn action_row(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, element: &str, label: &str, enabled: bool, ticked: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), if enabled { Sense::click() } else { Sense::hover() });
    if ticked {
        widgets::name_toggle(&resp, enabled, true, label);
    } else {
        widgets::name_button(&resp, enabled, label);
    }
    paint_button_bg(ui, rect, &resp, enabled, false, &cx.t, 3);
    if ticked {
        let at = pos2(rect.left() + 16.0, rect.center().y - 6.0);
        let (a, m, z) = (at + vec2(0.0, 6.5), at + vec2(3.0, 9.5), at + vec2(8.0, 3.0));
        let ink = Stroke::new(1.6, label_colour(&cx.t, enabled));
        ui.painter().line_segment([a, m], ink);
        ui.painter().line_segment([m, z], ink);
    }
    ui.painter().text(pos2(rect.left() + 32.0, rect.center().y), Align2::LEFT_CENTER, label, theme::font(size::LABEL), label_colour(&cx.t, enabled));
    app.note(element, rect, enabled);
    resp.clicked() && enabled
}

/// What a right click on a set of the drawing offers (without Add Gallery to Quick Access Toolbar): both applications, Edit..., Duplicate and Delete. A row chosen closes the menu,
/// and a refusal (Delete of a set in use) is said in the window's notice.
fn custom_actions(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, set: &CustomTile, held: bool) {
    let apply = app.command_enabled("theme.color_set").is_ok();
    let id = format!("{CUSTOM_PREFIX}{}", set.name);
    let mut run: Option<(&str, serde_json::Value)> = None;
    if action_row(app, ui, cx, "menu.customaction.apply_all", "Apply to All Pages", apply, false) {
        run = Some(("theme.color_set", json!({"set": id, "scope": "all"})));
    }
    if action_row(app, ui, cx, "menu.customaction.apply_page", "Apply to Current Page", apply, apply && held)
        && let Some(page) = app.current_page()
    {
        run = Some(("theme.color_set", json!({"set": id, "page": page})));
    }
    let edit = app.command_enabled("theme.colors_edit").is_ok();
    if action_row(app, ui, cx, "menu.customaction.edit", "Edit...", edit, false) {
        run = Some(("window.themeColors", json!({"edit": set.name})));
    }
    let duplicate = app.command_enabled("theme.colors_duplicate").is_ok();
    if action_row(app, ui, cx, "menu.customaction.duplicate", "Duplicate", duplicate, false) {
        run = Some(("theme.colors_duplicate", json!({"name": set.name})));
    }
    let delete = app.command_enabled("theme.colors_delete").is_ok();
    if action_row(app, ui, cx, "menu.customaction.delete", "Delete", delete, false) {
        run = Some(("theme.colors_delete", json!({"name": set.name})));
    }
    if let Some((command, params)) = run {
        app.run_ribbon_params(ui.ctx(), command, &params);
        chosen(app, ui);
    }
}

/// A heading over a group of the menu, recorded under `element`.
fn heading(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, text: &str, element: &str) {
    let said = ui.label(RichText::new(text).font(theme::font(size::GROUP)).color(cx.t.text_dim));
    app.note(element, said.rect, false);
}

/// The colour sets under the colour variants of the Colors menu: the drawing's own under Custom, when it has any, and the engine's under Built-In.
pub(super) fn rows(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx) {
    let enabled = app.command_enabled("theme.color_set").is_ok();
    let held = app.page_on_view().and_then(|page| app.session.document().and_then(|doc| selection_of(doc, page))).filter(Selection::is_themed);
    let custom = app.ui.design.custom_sets.clone();
    if !custom.is_empty() {
        heading(app, ui, cx, "Custom", "menu.colors.custom");
        let page_custom = app.ui.design.page_custom.clone();
        for set in custom.iter() {
            let current = page_custom.as_deref() == Some(set.name.as_str());
            custom_row(app, ui, cx, set, current, enabled);
            if app.ui.design.picked_set.as_deref() == Some(set.name.as_str()) {
                custom_actions(app, ui, cx, set, current);
            }
        }
    }
    heading(app, ui, cx, "Built-In", "menu.colors.builtin");
    for set in color_sets() {
        row(app, ui, cx, set, held, enabled);
    }
}
