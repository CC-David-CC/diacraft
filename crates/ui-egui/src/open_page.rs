//! The File view's Open page: a column of places at the left,
//! **Recent**, **This PC** and **Browse**, and at the right what the place chosen shows. Recent shows the list of recent drawings in its **Drawings** tab, the favourites by file name under a heading of their own above the recent rows
//! (`recent.rs` draws the rows); This PC says that a drawing on this computer is opened with the Open dialog and offers Browse (ours, until the place is observed); Browse
//! shows the system's Open dialog, as Ctrl+F12 does. The cloud places and Add a Place need an account and are not DiaCraft's; the Folders tab is later work.
//!
//! Ctrl+O opens the File view here with Recent chosen and the first row focused (`window.openView`). The browser version has no Open page: its rail's
//! Open is the page's chooser.

use egui::{CornerRadius, Rect, Sense, Stroke, Ui, UiBuilder, pos2, vec2};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::icons::{self, Base, Icon};
use crate::recent::{ListTab, NO_RECENT};
use crate::recent_menu::RowList;
use crate::state::OpenPlace;
use crate::theme::{self, Tokens, size};
use crate::widgets;

/// The places column's width, and its least on a narrow window.
const PLACES_W: f32 = 200.0;
const MIN_PLACES_W: f32 = 130.0;

/// One place's height.
const PLACE_H: f32 = 40.0;

/// What a place of the column does.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Show(OpenPlace),
    Browse,
}

impl DiacraftApp {
    pub(crate) fn open_page(&mut self, ui: &mut Ui, t: &Tokens, body: Rect) {
        self.read_recent_for_file_view();
        ui.scope_builder(UiBuilder::new().max_rect(body), |ui| {
            ui.label(egui::RichText::new("Open").font(theme::font(26.0)).color(t.text));
            ui.add_space(12.0);
            let top = ui.cursor().top();
            let column = (body.width() * 0.28).clamp(MIN_PLACES_W, PLACES_W);
            let places = Rect::from_min_max(pos2(body.left(), top), pos2(body.left() + column, body.bottom()));
            let right = Rect::from_min_max(pos2((places.right() + 24.0).min(body.right()), top), pos2(body.right(), body.bottom()));
            self.places(ui, t, places);
            ui.scope_builder(UiBuilder::new().max_rect(right), |ui| match self.ui.open_place {
                OpenPlace::Recent => self.open_recent_place(ui, t),
                OpenPlace::ThisPc => self.this_pc(ui, t),
            });
        });
    }

    fn places(&mut self, ui: &mut Ui, t: &Tokens, column: Rect) {
        let entries = [
            ("Recent", "open.place.Recent", Icon::of(Base::Pages), Place::Show(OpenPlace::Recent)),
            ("This PC", "open.place.ThisPC", Icon::of(Base::Window), Place::Show(OpenPlace::ThisPc)),
            ("Browse", "open.place.Browse", Icon::of(Base::FolderOpen), Place::Browse),
        ];
        let mut y = column.top();
        for (n, (label, name, icon, place)) in entries.into_iter().enumerate() {
            // A divider before Browse, as the reference's column has one.
            if n == 2 {
                ui.painter().hline(column.x_range().shrink(6.0), y + 6.0, Stroke::new(1.0, t.separator));
                y += 12.0;
            }
            let r = Rect::from_min_size(pos2(column.left(), y), vec2(column.width(), PLACE_H));
            y += PLACE_H + 2.0;
            let enabled = match place {
                Place::Browse => self.can_pick_file(),
                Place::Show(_) => true,
            };
            let chosen = place == Place::Show(self.ui.open_place);
            let resp = ui.interact(r, ui.scope_id().with(("open_place", name)), if enabled { Sense::click() } else { Sense::hover() });
            widgets::name_toggle(&resp, enabled, chosen, label);
            if chosen {
                ui.painter().rect_filled(r, CornerRadius::same(4), t.accent_soft);
                ui.painter().vline(r.left() + 1.5, r.y_range().shrink(6.0), Stroke::new(3.0, t.accent));
            } else if enabled && (resp.hovered() || resp.has_focus()) {
                ui.painter().rect_filled(r, CornerRadius::same(4), t.hover);
            }
            icons::paint(ui.painter(), Rect::from_center_size(pos2(r.left() + 22.0, r.center().y), vec2(22.0, 22.0)), icon, t, enabled);
            let colour = if enabled { t.text } else { t.text_disabled };
            ui.painter().text(pos2(r.left() + 42.0, r.center().y), egui::Align2::LEFT_CENTER, label, theme::font(size::TAB), colour);
            self.keytips_row(name, resp.id, enabled);
            self.note(name, r, enabled);
            let tip = match place {
                Place::Browse => "Browse for a drawing with the Open dialog (Ctrl+F12)",
                Place::Show(OpenPlace::Recent) => "The drawings you opened and saved last",
                Place::Show(OpenPlace::ThisPc) => "Drawings on this computer",
            };
            if resp.menu_tip(widgets::tip(tip, enabled)).clicked() {
                match place {
                    Place::Show(p) => self.ui.open_place = p,
                    Place::Browse => {
                        let ctx = ui.ctx().clone();
                        self.pick_and_open(&ctx);
                    }
                }
            }
        }
    }

    /// The Recent place: its Drawings tab, with the favourites under a heading of their own above the recent rows (DiaCraft until RQ7 answers), by file
    /// name, and the recent rows newest first (caps them at the Options number), in a list that scrolls.
    fn open_recent_place(&mut self, ui: &mut Ui, t: &Tokens) {
        self.list_tabs(ui, t, "open", &[(ListTab::Recent, "Drawings")], ListTab::Recent);
        ui.add_space(6.0);
        let favorites = self.recent_rows(ListTab::Favorites, usize::MAX);
        let rows = self.recent_rows(ListTab::Recent, usize::MAX);
        let focus_first = std::mem::take(&mut self.ui.recent_focus_first);
        if rows.is_empty() && favorites.is_empty() {
            self.list_words(ui, t, NO_RECENT, "open.recent.empty");
            ui.add_space(10.0);
            self.browse_button(ui, t);
            return;
        }
        egui::ScrollArea::vertical().id_salt("open_recent_scroll").auto_shrink([false, false]).show(ui, |ui| {
            if !favorites.is_empty() {
                let heading = ui.label(egui::RichText::new("Favorites").font(theme::font(size::TAB)).color(t.text_dim));
                self.note("open.favorites.heading", heading.rect, false);
                self.recent_list(ui, t, &favorites, "open.favorites", RowList::OpenFavorites, false);
                ui.add_space(10.0);
                if !rows.is_empty() {
                    let heading = ui.label(egui::RichText::new("Recent").font(theme::font(size::TAB)).color(t.text_dim));
                    self.note("open.recent.heading", heading.rect, false);
                }
            }
            // The first recent row takes the focus on Ctrl+O, the favourites above it or not.
            self.recent_list(ui, t, &rows, "open.recent", RowList::OpenDrawings, focus_first);
        });
    }
}
