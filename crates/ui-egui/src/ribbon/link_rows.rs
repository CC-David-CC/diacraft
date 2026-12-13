//! The links of the shape right-clicked, listed by name in its menu ((a); item 6; vector V19).
//! A shape with links shows them in place of **Hyperlink...**, in the engine's order (`hyperlink.list`'s `menu`: not the invisible ones, lowest
//! `SortKey` first, then row order), each by its `menu_label` (its Description, or where it goes when it has none), and **Edit Hyperlinks...** after them. Choosing one follows that link as a
//! Ctrl+click follows the default one, for a person's click only. The rows are `menu.Link.<row>`.

use diacraft_sort::SharedSort as _;
use egui::{Align2, Sense, Ui, pos2, vec2};
use serde_json::{Value, json};

use super::controls::{self, Cx};
use crate::app::DiacraftApp;
use crate::theme::{self, size};
use crate::widgets::{self, label_colour, paint_button_bg, text_width};

/// The most links a menu lists: a shape holds at most 256.
const MAX_ROWS: usize = diacraft_engine::draw::links::MAX_LINKS;

/// A link the menu lists.
#[derive(Clone, Debug)]
pub(crate) struct LinkRow {
    /// The row of the Hyperlinks section.
    name: String,
    label: String,
}

/// The links of shape `id` of `page` the menu lists, in its order, or `None` for a shape with no link (which keeps **Hyperlink...**).
pub(crate) fn read(app: &mut DiacraftApp, page: u32, id: u32) -> Option<Vec<LinkRow>> {
    let answer = app.session.execute("hyperlink.list", &json!({"id": id, "page": page})).ok()?;
    let links = answer.get("links").and_then(Value::as_array).filter(|l| !l.is_empty())?;
    let mut listed: Vec<(u64, LinkRow)> = links
        .iter()
        .take(MAX_ROWS)
        .filter_map(|link| {
            let place = link.get("menu").and_then(Value::as_u64)?;
            let name = link.get("name").and_then(Value::as_str)?.to_owned();
            let label = link.get("menu_label").and_then(Value::as_str)?.to_owned();
            Some((place, LinkRow { name, label }))
        })
        .collect();
    listed.shared_sort_by_key(|(place, _)| *place);
    Some(listed.into_iter().map(|(_, row)| row).collect())
}

/// How wide the menu is made by the links: the widest label with room before it, as a shape's own actions are.
pub(crate) fn width(ui: &Ui, rows: &[LinkRow]) -> f32 {
    let font = theme::font(size::LABEL);
    rows.iter().map(|row| 30.0 + text_width(ui, &row.label, &font) + 34.0).fold(0.0_f32, f32::max)
}

/// Draws the links of shape `id`.
pub(crate) fn rows(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, page: u32, id: u32, links: &[LinkRow]) {
    for link in links {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
        widgets::name_button(&resp, true, &link.label);
        paint_button_bg(ui, rect, &resp, true, false, &cx.t, 3);
        let font = theme::font(size::LABEL);
        ui.painter().text(pos2(rect.left() + 30.0, rect.center().y), Align2::LEFT_CENTER, &link.label, font, label_colour(&cx.t, true));
        app.note(format!("menu.Link.{}", link.name), rect, true);
        if resp.clicked() {
            app.follow_named_link(page, id, &link.name);
            controls::chosen(app, ui);
        }
    }
}
