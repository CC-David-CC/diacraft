//! The tabs along the bottom edge of the External Data window: one for each data set, in the stored order, labelled with its name. A row too long for the
//! window scrolls sideways, and the tab in front is brought on view when it changes. Data Source's Rename types the name in the tab itself (`data_source.rs`).

use std::sync::Arc;

use diacraft_engine::doc::data_sets::DataSet;
use egui::{CornerRadius, Layout, Rect, Sense, Stroke, Ui, UiBuilder, scroll_area::ScrollBarVisibility, vec2};

use super::elided;
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::theme::Tokens;
use crate::widgets;

/// The height of the row of tabs, in points.
pub(super) const TABS_H: f32 = 26.0;
/// The widest a tab is, and the room at each side of its name.
const MOST_W: f32 = 200.0;
/// The least a tab is wide while its name is typed in it, so that a short name leaves room for a longer one.
const RENAME_W: f32 = 140.0;
const PAD: f32 = 12.0;

impl DiacraftApp {
    /// Draws the tabs of `sets` in `row`, with `front` the one in front. Gives the id of a tab pressed that was not in front.
    pub(super) fn external_data_tabs(&mut self, ui: &mut Ui, t: &Tokens, row: Rect, sets: &[Arc<DataSet>], front: u32) -> Option<u32> {
        ui.painter().rect_filled(row, 0.0, t.panel_header_fill);
        ui.painter().hline(row.x_range(), row.top(), Stroke::new(1.0, t.separator));
        let bring = self.ui.external_data.tab_on_view != Some(front);
        self.ui.external_data.tab_on_view = Some(front);
        let mut inner = ui.new_child(UiBuilder::new().max_rect(row).layout(Layout::left_to_right(egui::Align::Min)));
        inner.set_clip_rect(row);
        let mut pressed = None;
        egui::ScrollArea::horizontal()
            .id_salt("external_data_tabs")
            .auto_shrink([false, false])
            .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden)
            .show(&mut inner, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
                    for set in sets {
                        let id = set.id();
                        let active = id == front;
                        let name = set.name();
                        let ink = if active { t.text } else { t.text_dim };
                        let galley = elided(ui, name, ink, MOST_W - 2.0 * PAD);
                        let cut = galley.elided;
                        let width = galley.size().x + 2.0 * PAD;
                        if let Some(rename) = self.ui.external_data.rename.as_ref().filter(|rename| rename.set() == id) {
                            let bring = rename.is_fresh();
                            let (rect, room) = ui.allocate_exact_size(vec2(width.max(RENAME_W), TABS_H - 1.0), Sense::hover());
                            if bring {
                                room.scroll_to_me(None);
                            }
                            self.rename_in_tab(ui, t, rect.shrink2(vec2(2.0, 2.0)));
                            self.note(format!("externaldata.tab.{id}"), rect, true);
                            continue;
                        }
                        let (rect, resp) = ui.allocate_exact_size(vec2(width, TABS_H - 1.0), Sense::click());
                        widgets::name_toggle(&resp, true, active, name);
                        let round = CornerRadius { nw: 0, ne: 0, sw: 4, se: 4 };
                        if active {
                            ui.painter().rect_filled(rect, round, t.panel_fill);
                            ui.painter().rect_stroke(rect, round, Stroke::new(1.0, t.ribbon_border), egui::StrokeKind::Inside);
                        } else if resp.hovered() {
                            ui.painter().rect_filled(rect, round, t.hover);
                        }
                        ui.painter().galley(egui::pos2(rect.left() + PAD, rect.center().y - galley.size().y / 2.0), galley, ink);
                        self.note(format!("externaldata.tab.{id}"), rect, true);
                        if active && bring {
                            resp.scroll_to_me(None);
                        }
                        if resp.clicked() && !active {
                            pressed = Some(id);
                        }
                        if cut {
                            // A name cut short is whole in its tooltip.
                            resp.screen_tip(name.to_owned());
                        }
                    }
                });
            });
        pressed
    }
}
