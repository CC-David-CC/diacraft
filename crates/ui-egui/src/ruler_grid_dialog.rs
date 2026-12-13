//! The Ruler & Grid dialog: View > Show's launcher (`RulerAndGridDialog`).
//!
//! **What the specification gives** (and the census row of R259): a dialog titled "Ruler & Grid" whose fields, top to bottom, each have a Horizontal and a
//! Vertical column: **Rulers**, Subdivisions (Fine, Normal or Coarse) and Ruler zero (a length); **Grid**, Grid spacing (Fine, Normal, Coarse or Fixed), Minimum
//! spacing (a length) and Grid origin (a length); then OK and Cancel. The number boxes carry the drawing's units (and "mm"): a length is shown
//! in the page's drawing unit, and a number typed with no unit is in it. The dialog has **no help button**: the window has no help to open yet (`zoom_dialog.rs` says
//! the same).
//!
//! **It opens with the page's values** (Fine and 0 in a blank drawing, a page that holds no cell; the Normal, from the cells'
//! reference pages, is what observed not to be the case). **Nothing is sent until OK**, and OK sends one `page.ruler_grid` with the fields that
//! were changed and nothing else: a choice taken and given back, and a box whose text is as it opened, send nothing, so a length the box shows rounded is never
//! written back rounded, and a density no list names (10, 20) stays while its field is not touched. A dialog that changed nothing closes and writes nothing. Cancel
//! and Escape change nothing; Enter is OK while no box has the keyboard.
//!
//! **A value out of range is refused in words, and the dialog stays open:** a text that is no length (the words of `measure.rs`), a Minimum spacing below 0, a fixed
//! grid with a Minimum spacing of 0, and a length too large; the range is the engine's own rule (`draw::ruler_grid::check`), which the
//! command applies again.

use diacraft_engine::EngineError;
use diacraft_engine::draw::ruler_grid::{self, AxisChange, GridKind, LengthField, RulerGrid, Subdivisions};
use diacraft_engine::draw::units_per_inch;
use diacraft_units::Unit;
use egui::{Context, Id, Key, Modifiers, Rect, RichText, Ui, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::measure::{length_text, parse_length};
use crate::theme::{self, Tokens, size};

/// The most characters a length box takes: a length with its unit, or a short sum, and a longer text is no length the dialog could use.
const FIELD_CHARS: usize = 32;

/// The width of a column of boxes, in points, in a window wide enough for it; a narrower one narrows the columns down to [`COLUMN_LEAST`].
const COLUMN_W: f32 = 120.0;
const COLUMN_LEAST: f32 = 64.0;

/// The room the captions' column and the spaces take beside the two columns of boxes, in points.
const CAPTIONS_W: f32 = 150.0;

/// One axis of the dialog: what each field holds.
#[derive(Clone, Debug, PartialEq)]
struct AxisDraft {
    grid: GridKind,
    min_spacing: String,
    grid_origin: String,
    subdivisions: Subdivisions,
    ruler_zero: String,
}

/// The Ruler & Grid dialog while it is open: the page it opened on, the unit its lengths are shown in, what it opened with and what it holds now.
pub struct RulerGridDialog {
    page: u32,
    unit: Unit,
    /// Drawing inches to a paper inch on the page (`draw::units_per_inch`): the command takes paper inches.
    k: f64,
    start: [AxisDraft; 2],
    draft: [AxisDraft; 2],
    error: Option<String>,
    /// The width of a column of boxes in this frame.
    column: f32,
}

/// A length field's caption.
fn caption(field: LengthField) -> &'static str {
    match field {
        LengthField::MinSpacing => "Minimum spacing",
        LengthField::GridOrigin => "Grid origin",
        LengthField::RulerZero => "Ruler zero",
    }
}

/// An axis's column caption.
fn axis_caption(vertical: bool) -> &'static str {
    if vertical { "Vertical" } else { "Horizontal" }
}

/// The name an axis is known by in the elements and the command's keys.
fn axis_word(vertical: bool) -> &'static str {
    if vertical { "y" } else { "x" }
}

impl AxisDraft {
    fn of(a: &ruler_grid::AxisSettings, unit: Unit) -> AxisDraft {
        AxisDraft {
            grid: a.grid,
            min_spacing: length_text(a.min_spacing, unit),
            grid_origin: length_text(a.grid_origin, unit),
            subdivisions: a.subdivisions,
            ruler_zero: length_text(a.ruler_zero, unit),
        }
    }

    fn json(&self) -> Value {
        json!({
            "grid": self.grid.word(),
            "min_spacing": self.min_spacing,
            "grid_origin": self.grid_origin,
            "subdivisions": self.subdivisions.word(),
            "ruler_zero": self.ruler_zero,
        })
    }

    fn text(&self, field: LengthField) -> &str {
        match field {
            LengthField::MinSpacing => &self.min_spacing,
            LengthField::GridOrigin => &self.grid_origin,
            LengthField::RulerZero => &self.ruler_zero,
        }
    }
}

impl RulerGridDialog {
    /// What the person changed on one axis, lengths in drawing inches; `Err` holds the words that refuse a text that is no length.
    fn change(&self, vertical: bool) -> Result<AxisChange, String> {
        let index = usize::from(vertical);
        let (Some(start), Some(now)) = (self.start.get(index), self.draft.get(index)) else { return Ok(AxisChange::default()) };
        let length = |field: LengthField| -> Result<Option<f64>, String> {
            let (was, is) = (start.text(field).trim(), now.text(field).trim());
            if was == is {
                return Ok(None);
            }
            parse_length(is, self.unit).map(Some).map_err(|words| format!("{} ({}): {words}", caption(field), axis_caption(vertical)))
        };
        Ok(AxisChange {
            grid: (now.grid != start.grid).then_some(now.grid),
            min_spacing: length(LengthField::MinSpacing)?,
            grid_origin: length(LengthField::GridOrigin)?,
            subdivisions: (now.subdivisions != start.subdivisions).then_some(now.subdivisions),
            ruler_zero: length(LengthField::RulerZero)?,
        })
    }
}

/// The parameters of `page.ruler_grid` for one axis's change, lengths in paper inches.
fn axis_params(map: &mut Map<String, Value>, axis: &str, change: &AxisChange, k: f64) {
    let k = if k.is_finite() && k > 0.0 { k } else { 1.0 };
    if let Some(grid) = change.grid {
        map.insert(format!("grid_{axis}"), json!(grid.word()));
    }
    if let Some(subdivisions) = change.subdivisions {
        map.insert(format!("subdivisions_{axis}"), json!(subdivisions.word()));
    }
    for (key, value) in [("min_spacing", change.min_spacing), ("grid_origin", change.grid_origin), ("ruler_zero", change.ruler_zero)] {
        if let Some(v) = value {
            map.insert(format!("{key}_{axis}"), json!(v / k));
        }
    }
}

impl DiacraftApp {
    /// The Ruler & Grid dialog as tests and agents see it: `null` while it is closed, else what each field of each axis holds, the unit and the words of a refusal.
    pub fn ruler_grid_state(&self) -> Value {
        match self.ui.ruler_grid.as_ref() {
            None => Value::Null,
            Some(d) => json!({
                "page": d.page,
                "unit": d.unit.code(),
                "x": d.draft.first().map(AxisDraft::json),
                "y": d.draft.get(1).map(AxisDraft::json),
                "error": d.error,
            }),
        }
    }

    /// Opens the dialog on the page on view with what its cells say; one that is open stays as it is.
    pub(crate) fn open_ruler_grid(&mut self) -> diacraft_engine::Result<()> {
        if self.ui.ruler_grid.is_some() {
            return Ok(());
        }
        let refuse = |msg: &str| EngineError::BadParams { cmd: "window.rulerGrid".to_owned(), msg: msg.to_owned() };
        let page = self.current_page().ok_or_else(|| refuse("no document open"))?;
        let doc = self.session().document().ok_or_else(|| refuse("no document open"))?;
        let now = ruler_grid::ruler_grid(doc, page).map_err(|e| e.into_engine("window.rulerGrid"))?;
        let k = units_per_inch(doc, page);
        let start = [AxisDraft::of(&now.x, now.unit), AxisDraft::of(&now.y, now.unit)];
        self.ui.ruler_grid = Some(RulerGridDialog { page, unit: now.unit, k, draft: start.clone(), start, error: None, column: COLUMN_W });
        Ok(())
    }

    pub(crate) fn close_ruler_grid(&mut self) {
        self.ui.ruler_grid = None;
    }

    /// The page's fields now, to check a change against.
    fn ruler_grid_now(&self, page: u32) -> Option<RulerGrid> {
        ruler_grid::ruler_grid(self.session().document()?, page).ok()
    }

    /// OK: one `page.ruler_grid` with what was changed, or nothing when nothing was. A text that is no length, or a value out of range, is refused in words and the
    /// dialog stays open.
    fn apply_ruler_grid(&mut self) {
        let Some(d) = self.ui.ruler_grid.as_ref() else { return };
        let (page, k) = (d.page, d.k);
        let changes = d.change(false).and_then(|x| d.change(true).map(|y| (x, y)));
        let result = match changes {
            Err(words) => Err(words),
            Ok((x, y)) if x.is_empty() && y.is_empty() => Ok(()),
            Ok((x, y)) => match self.ruler_grid_now(page).map(|now| ruler_grid::check(&now, &x, &y)) {
                Some(Err(r)) => Err(format!("{} ({}) {}.", caption(r.field), axis_caption(r.vertical), r.why)),
                _ => {
                    let mut map = Map::new();
                    map.insert("page".to_owned(), json!(page));
                    axis_params(&mut map, axis_word(false), &x, k);
                    axis_params(&mut map, axis_word(true), &y, k);
                    self.execute("page.ruler_grid", &Value::Object(map)).map(|_| ()).map_err(|e| match e {
                        EngineError::BadParams { msg, .. } => msg,
                        other => other.to_string(),
                    })
                }
            },
        };
        match result {
            Ok(()) => self.close_ruler_grid(),
            Err(words) => {
                if let Some(d) = self.ui.ruler_grid.as_mut() {
                    d.error = Some(words);
                }
            }
        }
    }

    pub(crate) fn ruler_grid_dialog(&mut self, ctx: &Context, t: Tokens) {
        // Enter is OK, but not while a box has the keyboard: there Enter ends the typing.
        let typing = ctx.text_edit_focused();
        // Escape with a list open closes the list and not the dialog: egui closes the list on the key in this frame, so whether one was open is read first.
        let list_was_open = egui::Popup::is_any_open(ctx);
        let Some(mut d) = self.ui.ruler_grid.take() else { return };
        let (mut ok, mut cancel) = (false, false);
        let width_now = (ctx.content_rect().width() - 60.0).clamp(240.0, 380.0);
        d.column = ((width_now - CAPTIONS_W) / 2.0).clamp(COLUMN_LEAST, COLUMN_W);
        let mut seen: Vec<(String, Rect, bool)> = Vec::new();
        let width = width_now;
        let modal = egui::Modal::new(Id::unique("ruler_grid_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Ruler & Grid").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            // One grid for both groups, so that the Horizontal and Vertical columns line up.
            egui::Grid::new("rulergrid.fields").num_columns(3).spacing(vec2(10.0, 6.0)).show(ui, |ui| {
                ui.label("");
                for vertical in [false, true] {
                    ui.label(RichText::new(axis_caption(vertical)).font(theme::font(size::LABEL)).color(t.text_dim));
                }
                ui.end_row();
                heading(ui, &t, "Rulers");
                choices_row(ui, &t, "Subdivisions", "subdivisions", &mut d, &mut seen);
                length_row(ui, &t, LengthField::RulerZero, &mut d, &mut seen);
                heading(ui, &t, "Grid");
                choices_row(ui, &t, "Grid spacing", "grid", &mut d, &mut seen);
                length_row(ui, &t, LengthField::MinSpacing, &mut d, &mut seen);
                length_row(ui, &t, LengthField::GridOrigin, &mut d, &mut seen);
            });
            ui.add_space(8.0);
            if let Some(error) = &d.error {
                let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("rulergrid.error".to_owned(), said.rect, true));
                ui.add_space(4.0);
            }
            ui.horizontal(|ui| {
                crate::widgets::dialog_help(ui, "ruler_grid", None);
                for (label, key, primary) in [("OK", "rulergrid.ok", true), ("Cancel", "rulergrid.cancel", false)] {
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
        if !list_was_open && !egui::Popup::is_any_open(ctx) {
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                cancel = true;
            }
            if !typing && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
                ok = true;
            }
        }
        self.ui.ruler_grid = Some(d);
        if cancel {
            self.close_ruler_grid();
        } else if ok {
            self.apply_ruler_grid();
        }
    }
}

/// The heading of a group of rows, Rulers or Grid, in a row of its own.
fn heading(ui: &mut Ui, t: &Tokens, words: &str) {
    ui.label(RichText::new(words).font(theme::font(size::LABEL)).strong().color(t.text_dim));
    ui.end_row();
}

/// A row of two lists, Subdivisions (`key` `subdivisions`) or Grid spacing (`grid`): each is known by `rulergrid.<key>.<x|y>` and its rows, while it is open, by
/// `rulergrid.<key>.<x|y>.<word>`.
fn choices_row(ui: &mut Ui, t: &Tokens, label: &str, key: &str, d: &mut RulerGridDialog, seen: &mut Vec<(String, Rect, bool)>) {
    ui.label(RichText::new(label).font(theme::font(size::LABEL)).color(t.text));
    for vertical in [false, true] {
        let name = format!("rulergrid.{key}.{}", axis_word(vertical));
        let Some(axis) = d.draft.get_mut(usize::from(vertical)) else { continue };
        let rows: Vec<(&'static str, &'static str)> = if key == "grid" {
            GridKind::ALL.iter().map(|k| (k.word(), k.caption())).collect()
        } else {
            Subdivisions::ALL.iter().map(|k| (k.word(), k.caption())).collect()
        };
        let (current, shown) =
            if key == "grid" { (axis.grid.word(), axis.grid.caption()) } else { (axis.subdivisions.word(), axis.subdivisions.caption()) };
        let mut picked: Option<&'static str> = None;
        let combo = egui::ComboBox::from_id_salt(&name).width(d.column).selected_text(RichText::new(shown).font(theme::font(size::LABEL))).show_ui(
            ui,
            |ui| {
                for (word, words) in &rows {
                    let item = ui.selectable_label(current == *word, RichText::new(*words).font(theme::font(size::LABEL)));
                    seen.push((format!("{name}.{word}"), item.rect, true));
                    if item.clicked() {
                        picked = Some(word);
                    }
                }
            },
        );
        let words = format!("{label}, {}", axis_caption(vertical));
        combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, &words));
        seen.push((name, combo.response.rect, true));
        if let Some(word) = picked {
            if key == "grid" {
                if let Some(kind) = GridKind::from_word(word) {
                    axis.grid = kind;
                }
            } else if let Some(kind) = Subdivisions::from_word(word) {
                axis.subdivisions = kind;
            }
            d.error = None;
        }
    }
    ui.end_row();
}

/// A row of two length boxes, each known by `rulergrid.<field>.<x|y>`.
fn length_row(ui: &mut Ui, t: &Tokens, field: LengthField, d: &mut RulerGridDialog, seen: &mut Vec<(String, Rect, bool)>) {
    let key = match field {
        LengthField::MinSpacing => "min_spacing",
        LengthField::GridOrigin => "grid_origin",
        LengthField::RulerZero => "ruler_zero",
    };
    ui.label(RichText::new(caption(field)).font(theme::font(size::LABEL)).color(t.text));
    for vertical in [false, true] {
        let name = format!("rulergrid.{key}.{}", axis_word(vertical));
        let Some(axis) = d.draft.get_mut(usize::from(vertical)) else { continue };
        let text = match field {
            LengthField::MinSpacing => &mut axis.min_spacing,
            LengthField::GridOrigin => &mut axis.grid_origin,
            LengthField::RulerZero => &mut axis.ruler_zero,
        };
        let edit =
            ui.add(egui::TextEdit::singleline(text).id_salt(&name).desired_width(d.column).char_limit(FIELD_CHARS).font(theme::font(size::LABEL)));
        let words = format!("{}, {}", caption(field), axis_caption(vertical));
        edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, &words));
        if edit.changed() {
            d.error = None;
        }
        seen.push((name, edit.rect, true));
    }
    ui.end_row();
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn axis(grid: GridKind, spacing: &str) -> AxisDraft {
        AxisDraft {
            grid,
            min_spacing: spacing.to_owned(),
            grid_origin: "0 in".to_owned(),
            subdivisions: Subdivisions::Fine,
            ruler_zero: "0 in".to_owned(),
        }
    }

    fn dialog(x: AxisDraft, unit: Unit) -> RulerGridDialog {
        let start = [axis(GridKind::Fine, "0 in"), axis(GridKind::Fine, "0 in")];
        RulerGridDialog { page: 1, unit, k: 1.0, draft: [x, start[1].clone()], start, error: None, column: COLUMN_W }
    }

    #[test]
    fn only_what_was_changed_is_sent() {
        let d = dialog(axis(GridKind::Fine, " 0 in "), Unit::Inch);
        assert!(d.change(false).unwrap().is_empty(), "a text as it opened, give or take spaces, is no change");
        let d = dialog(axis(GridKind::Fixed, "0.5"), Unit::Inch);
        let x = d.change(false).unwrap();
        assert_eq!(x.grid, Some(GridKind::Fixed));
        assert_eq!(x.min_spacing, Some(0.5));
        assert_eq!((x.grid_origin, x.subdivisions, x.ruler_zero), (None, None, None));
        assert!(d.change(true).unwrap().is_empty());
    }

    #[test]
    fn a_number_with_no_unit_is_in_the_pages_unit_and_a_text_that_is_no_length_is_refused_in_words() {
        let d = dialog(axis(GridKind::Fine, "5"), Unit::Millimetre);
        let x = d.change(false).unwrap();
        assert!((x.min_spacing.unwrap() - 5.0 / 25.4).abs() < 1e-12);
        let d = dialog(axis(GridKind::Fine, "abc"), Unit::Inch);
        let words = d.change(false).unwrap_err();
        assert!(words.starts_with("Minimum spacing (Horizontal): "), "{words}");
    }

    #[test]
    fn the_params_are_paper_inches_with_the_axis_in_each_key() {
        let mut map = Map::new();
        let change = AxisChange { grid: Some(GridKind::Fixed), min_spacing: Some(3.0), ruler_zero: Some(-6.0), ..AxisChange::default() };
        axis_params(&mut map, "y", &change, 12.0);
        assert_eq!(Value::Object(map), json!({"grid_y": "fixed", "min_spacing_y": 0.25, "ruler_zero_y": -0.5}));
    }
}
