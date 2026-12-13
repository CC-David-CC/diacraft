//! The items of a shape's own in its right-click menu (item 1): the rows of its Actions section, as `shape.actions` answers them,
//! above the usual rows with a divider, and those whose text starts with a percent sign below all of them. An item DiaCraft cannot run is drawn quiet with the reason as its tip, so that it never
//! looks like a command that does nothing. The rows are
//! `menu.ShapeAction.<row>`. Choosing one runs `shape.run_action`, and the window opens what the answer says it opens (a program that calls the command opens nothing).

use diacraft_engine::draw::actions::row_dialog;
use egui::{Align2, CornerRadius, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use serde_json::{Value, json};

use super::controls::{self, Cx};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::theme::{self, size};
use crate::widgets::{self, label_colour, paint_button_bg, text_width};

/// The most items a menu draws: `shape.actions` reads at most 256 rows.
const MAX_ITEMS: usize = 256;

/// The most characters of a row, its label and its reason the menu keeps: the engine's cap on a row's text.
const MAX_TEXT_CHARS: usize = 256;

/// `text` cut to [`MAX_TEXT_CHARS`] before it is copied.
fn cut(text: &str) -> String {
    text.chars().take(MAX_TEXT_CHARS).collect()
}

/// One item of a shape's own.
#[derive(Clone, Debug)]
pub(crate) struct ShapeAction {
    row: String,
    label: String,
    enabled: bool,
    checked: bool,
    begins_group: bool,
    at_bottom: bool,
    why: String,
}

/// The items of the shape `id` of `page`, none where the engine refuses to list them.
pub(crate) fn read(app: &mut DiacraftApp, page: u32, id: u32) -> Vec<ShapeAction> {
    let Ok(answer) = app.session.execute("shape.actions", &json!({"page": page, "id": id})) else { return Vec::new() };
    let Some(items) = answer.get("items").and_then(Value::as_array) else { return Vec::new() };
    let text = |v: &Value, key: &str| cut(v.get(key).and_then(Value::as_str).unwrap_or(""));
    let flag = |v: &Value, key: &str| v.get(key).and_then(Value::as_bool).unwrap_or(false);
    items
        .iter()
        .take(MAX_ITEMS)
        .map(|item| ShapeAction {
            row: text(item, "row"),
            label: text(item, "label"),
            enabled: flag(item, "enabled"),
            checked: flag(item, "checked"),
            begins_group: flag(item, "begins_group"),
            at_bottom: flag(item, "at_bottom"),
            why: text(item, "why"),
        })
        .filter(|item| !item.row.is_empty() && !item.label.is_empty())
        .collect()
}

/// How wide the menu is made by the items: the widest label with room for a mark before it.
pub(crate) fn width(ui: &Ui, items: &[ShapeAction]) -> f32 {
    let font = theme::font(size::LABEL);
    items.iter().map(|item| 30.0 + text_width(ui, &item.label, &font) + 34.0).fold(0.0_f32, f32::max)
}

/// Draws the items that go above the usual rows, or with `bottom` those that go below them, with the divider between the two; nothing where there are none.
pub(crate) fn rows(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, page: u32, id: u32, items: &[ShapeAction], bottom: bool) {
    let mut drawn = 0_usize;
    for item in items.iter().filter(|item| item.at_bottom == bottom) {
        if (drawn == 0 && bottom) || (item.begins_group && drawn > 0) {
            ui.separator();
        }
        row(app, ui, cx, page, id, item);
        drawn += 1;
    }
    if drawn > 0 && !bottom {
        ui.separator();
    }
}

fn row(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, page: u32, id: u32, item: &ShapeAction) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), if item.enabled { Sense::click() } else { Sense::hover() });
    if item.checked {
        widgets::name_check(&resp, item.enabled, true, &item.label);
    } else {
        widgets::name_button(&resp, item.enabled, &item.label);
    }
    paint_button_bg(ui, rect, &resp, item.enabled, false, &cx.t, 3);
    let painter = ui.painter();
    if item.checked {
        let b = Rect::from_center_size(pos2(rect.left() + 12.0, rect.center().y), Vec2::splat(13.0));
        painter.rect(b, CornerRadius::same(2), cx.t.accent, Stroke::new(1.0, cx.t.input_border), StrokeKind::Inside);
        let (a, m, z) = (b.left_top() + vec2(2.5, 6.5), b.left_top() + vec2(5.5, 9.5), b.left_top() + vec2(10.5, 3.5));
        painter.line_segment([a, m], Stroke::new(1.6, cx.t.accent_text));
        painter.line_segment([m, z], Stroke::new(1.6, cx.t.accent_text));
    }
    let font = theme::font(size::LABEL);
    painter.text(pos2(rect.left() + 30.0, rect.center().y), Align2::LEFT_CENTER, &item.label, font, label_colour(&cx.t, item.enabled));
    app.note(format!("menu.ShapeAction.{}", item.row), rect, item.enabled);
    if !item.enabled {
        resp.menu_tip(item.why.clone());
    } else if resp.clicked() {
        run(app, page, id, &item.row);
        controls::chosen(app, ui);
    }
}

/// Chooses the item, and opens what the answer says it opens: the Shape Data window, or the dialog the shape's master declares for the row.
fn run(app: &mut DiacraftApp, page: u32, id: u32, row: &str) {
    match app.execute("shape.run_action", &json!({"page": page, "id": id, "row": row})) {
        Ok(answer) => match answer.get("opens").and_then(Value::as_str) {
            Some("shape_data") => {
                if let Err(e) = app.execute("window.pane", &json!({"pane": "shape_data", "shown": true})) {
                    app.set_notice(&crate::shape_data::words(&e));
                }
            }
            Some(_) => {
                let dialog = app.session.document().and_then(|doc| row_dialog(doc, page, id, row));
                if let Some(dialog) = dialog {
                    app.open_shape_dialog(page, id, dialog);
                }
            }
            None => {}
        },
        Err(e) => app.set_notice(&crate::shape_data::words(&e)),
    }
}
