//! The list of Data, **Show Linked Row** in a shape's right-click menu, for a shape linked to rows of several data sets:
//! the data sets by their names, in the order of the External Data window's tabs, each live, as census read it (2026-12-13). Choosing one goes to the shape's row in that data
//! set. A shape linked to a row of one data set keeps the plain row, which goes there at once: what the reference shows then was not read. The rows are
//! `menu.CanvasShowLinkedRow.<set id>`.

use egui::{Align2, Sense, Ui, pos2, vec2};
use serde_json::json;

use super::controls::{self, Cx};
use crate::app::DiacraftApp;
use crate::external_data::LinkedRow;
use crate::theme::{self, size};
use crate::widgets::{self, label_colour, paint_button_bg, text_width};

/// The room before a name, as the other rows of the menu leave for their icons, and after it.
const BEFORE: f32 = 30.0;
const AFTER: f32 = 12.0;
/// The widest the list is: a longer name is cut, and the tab it leads to has the whole of it in its tooltip.
const MOST_W: f32 = 320.0;

/// The rows the list shows for the shape right-clicked: none unless it is linked to rows of several data sets.
pub(crate) fn read(app: &DiacraftApp) -> Vec<LinkedRow> {
    let found = app.linked_rows_of(app.ui.edit.context_hit(), None).unwrap_or_default();
    if found.len() > 1 { found } else { Vec::new() }
}

/// How wide the names make the list.
pub(crate) fn width(ui: &Ui, found: &[LinkedRow]) -> f32 {
    let font = theme::font(size::LABEL);
    found.iter().map(|linked| BEFORE + text_width(ui, &linked.name, &font) + AFTER).fold(0.0_f32, f32::max).min(MOST_W)
}

/// Draws the list.
pub(crate) fn rows(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx) {
    let font = theme::font(size::LABEL);
    for linked in read(app) {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
        widgets::name_button(&resp, true, &linked.name);
        paint_button_bg(ui, rect, &resp, true, false, &cx.t, 3);
        let shown = controls::elided(ui, &linked.name, &font, rect.width() - BEFORE - AFTER);
        ui.painter().text(pos2(rect.left() + BEFORE, rect.center().y), Align2::LEFT_CENTER, shown, font.clone(), label_colour(&cx.t, true));
        app.note(format!("menu.CanvasShowLinkedRow.{}", linked.set), rect, true);
        if resp.clicked() {
            let mut params = json!({"set": linked.set});
            if let Some(shape) = app.ui.edit.context_hit() {
                params["id"] = json!(shape);
            }
            if let Err(e) = app.execute("window.showLinkedRow", &params) {
                app.set_notice(&e.to_string());
            }
            controls::chosen(app, ui);
        }
    }
}
