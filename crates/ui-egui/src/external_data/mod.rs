//! The External Data window (and A2): the rows of the data sets the drawing holds, one tab a
//! data set.
//!
//! **Where it docks** (the owner's ruling): below the drawing area, across its width, with its title running up its left edge (`dock.rs`, the default), or as
//! [`Pane::ExternalData`] of the right-hand dock (`panes.rs`), where it stacks and shares a space as the other panes do. Its header menu moves it from one to the other
//! (`menu.rs`). Whether it shows and how tall it is are the window's, not the drawing's. Where it docks is kept with the person's settings too, so that a new window uses
//! the place chosen last.
//!
//! **The drawing holds its view** (`data.view`): the order of the tabs, the tab in front and the order each data set's rows are arranged in. The window reads them
//! every frame and keeps no copy of them: `data.view` moves no revision, so a copy kept for a revision would go stale.
//!
//! **An import opens it**. No command of the window is part of an import: the window sees that the drawing has a data set it did not have, whatever
//! made it (a dialog, a script, an agent, a Redo of an import), shows itself and brings that set's tab to the front ([`DiacraftApp::external_data_follow_imports`]).
//!
//! The tab in front shows its rows as a grid (`grid.rs`), which marks the rows linked to shapes and holds the selection. Arrange by is `sort.rs`, and Show Linked Row, which
//! goes from a shape to its row, `linked.rs`. **A row is dragged out of the grid** onto a shape, which links it, or onto blank space of the page, which makes shapes from the rows
//! (`drag.rs`). Column Settings (`column_settings.rs`) shows, orders, renames and sizes the columns, and Types and Units (`types_units.rs`)
//! says how a column's values become shape data.

use std::sync::Arc;

use diacraft_engine::doc::Document;
use diacraft_engine::doc::data_sets::DataSet;
use egui::text::LayoutJob;
use egui::{Color32, Context, Galley, Rect, Ui, UiBuilder, pos2, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::comments_ui;
use crate::panes::Pane;
use crate::theme::{self, Tokens, size};
use crate::widgets;

mod column_settings;
mod currency_names;
mod data_source;
mod dock;
mod drag;
mod grid;
mod linked;
mod menu;
mod row_menu;
mod sort;
mod source_properties;
mod tabs;
mod types_units;

pub(crate) use linked::LinkedRow;

/// The height of a line of the grid, and of the headings over it, in points.
const LINE_H: f32 = 22.0;
const HEADINGS_H: f32 = 22.0;
/// The most characters of a value that are laid out: a longer one is cut with an ellipsis long before.
const SHOWN_CHARS: usize = 512;

/// The window's title.
const TITLE: &str = "External Data";
/// The one button the window shows for a drawing with no data set (census). It sends `window.quickImport`: what the reference's button opens was not read.
const QUICK_LINK_WORDS: &str = "Quick Link Data to Shapes...";

/// Where the External Data window docks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum DataDock {
    /// Below the drawing area.
    #[default]
    Bottom,
    /// A pane of the right-hand dock.
    Right,
}

impl DataDock {
    /// The word the command, the settings and the window state call it.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            DataDock::Bottom => "bottom",
            DataDock::Right => "right",
        }
    }

    pub(crate) fn from_word(word: &str) -> Option<DataDock> {
        [DataDock::Bottom, DataDock::Right].into_iter().find(|d| d.word() == word)
    }
}

/// What the window keeps of the External Data window.
#[derive(Default)]
pub(crate) struct ExternalDataState {
    /// The place chosen in this window; `None` while none has been, and then it is the one of the settings, or the bottom.
    dock: Option<DataDock>,
    /// Whether it shows while it docks below the drawing; at the right it shows while its pane is open.
    below: bool,
    /// The drawing's generation and the id its next data set would take, as the last frame saw them: a higher id since then is a data set made.
    seen: Option<(u64, u32)>,
    /// The tab brought on view last, so that a tab off the end of the row is scrolled to once and then the row stays where the person leaves it.
    tab_on_view: Option<u32>,
    /// The grid: the rows selected, whether it has the keyboard, and what is worked out for it.
    grid: grid::GridState,
    /// Column Settings, while it is open.
    columns: Option<column_settings::ColumnSettings>,
    /// The menu of the grid (`row_menu.rs`), while one is open.
    menu: Option<row_menu::Menu>,
    /// How many menus of the grid have been opened, which names the next one.
    menus: u32,
    /// The name being typed in a tab (`data_source.rs`), while the editor is open.
    rename: Option<data_source::Rename>,
    /// Source Properties (`source_properties.rs`), while it is open.
    properties: Option<source_properties::SourceProperties>,
    /// The rows being dragged out of the grid, from the press that began the drag to the button coming up (`drag.rs`).
    drag: Option<drag::RowDrag>,
}

impl ExternalDataState {
    /// Closes the menu and the dialogs of a drawing that is no longer on view: they are about its data sets.
    fn forget_dialogs(&mut self) {
        self.columns = None;
        self.rename = None;
        self.properties = None;
        self.menu = None;
    }
}

/// The data sets that have a tab, in the order of the tabs, and the one in front. A data set a file marks as not shown has no tab, an id of the stored order that
/// names no data set is skipped, and a data set the order does not name comes after the others (`DataSets::tab_order`). The tab in front is the one the drawing says,
/// and the first when it says none that has a tab.
pub(crate) fn tabs_of(doc: &Document) -> (Vec<Arc<DataSet>>, Option<u32>) {
    let sets = &doc.data_sets;
    let tabs: Vec<Arc<DataSet>> =
        sets.tab_order().into_iter().filter_map(|id| sets.get(id)).filter(|set| set.settings().shown_in_window()).cloned().collect();
    let front = sets.active().filter(|id| tabs.iter().any(|set| set.id() == *id)).or_else(|| tabs.first().map(|set| set.id()));
    (tabs, front)
}

/// A text of one line cut to `width` points with an ellipsis. A control character is a space, so that no value breaks the line.
fn elided(ui: &Ui, text: &str, colour: Color32, width: f32) -> Arc<Galley> {
    let shown: String = text.chars().take(SHOWN_CHARS).map(|c| if c.is_control() { ' ' } else { c }).collect();
    let mut job = LayoutJob::simple(shown, theme::font(size::LABEL), colour, width.max(1.0));
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    job.wrap.overflow_character = Some('\u{2026}');
    ui.fonts_mut(|f| f.layout_job(job))
}

impl DiacraftApp {
    /// Where the External Data window docks.
    pub(crate) fn external_data_dock(&self) -> DataDock {
        self.ui
            .external_data
            .dock
            .unwrap_or_else(|| self.prefs().and_then(|p| DataDock::from_word(&p.get().interface.external_data_dock)).unwrap_or_default())
    }

    /// Whether the External Data window is open.
    pub(crate) fn external_data_shown(&self) -> bool {
        match self.external_data_dock() {
            DataDock::Bottom => self.ui.external_data.below,
            DataDock::Right => self.ui.panes.is_open(Pane::ExternalData),
        }
    }

    /// Opens or closes the window where it docks.
    pub(crate) fn set_external_data_shown(&mut self, shown: bool) {
        match self.external_data_dock() {
            DataDock::Bottom => self.ui.external_data.below = shown,
            DataDock::Right => {
                if shown {
                    self.ui.panes.open(Pane::ExternalData);
                } else {
                    self.ui.panes.close(Pane::ExternalData);
                }
            }
        }
    }

    /// Docks the window at `to`, open or closed as it was, and keeps the place with the person's settings.
    pub(crate) fn set_external_data_dock(&mut self, to: DataDock) {
        let shown = self.external_data_shown();
        let moves = self.external_data_dock() != to;
        if moves {
            self.set_external_data_shown(false);
        }
        self.ui.external_data.dock = Some(to);
        if let Some(profile) = self.prefs_mut() {
            profile.update(|prefs| prefs.interface.external_data_dock = to.word().to_owned());
        }
        if moves {
            self.set_external_data_shown(shown);
        }
    }

    /// `window.externalData`: shows or closes the External Data window, and docks it. With neither `shown` nor `dock` it is toggled; with `dock` alone it stays open or
    /// closed as it was.
    pub(crate) fn external_data_command(&mut self, shown: Option<bool>, dock: Option<&str>) -> diacraft_engine::Result<()> {
        const ID: &str = "window.externalData";
        let dock = dock
            .map(|word| {
                DataDock::from_word(word).ok_or_else(|| diacraft_engine::EngineError::BadParams {
                    cmd: ID.to_owned(),
                    msg: format!("no dock `{}`; `dock` is bottom or right", diacraft_engine::shown(word, 32)),
                })
            })
            .transpose()?;
        if let Some(to) = dock {
            self.set_external_data_dock(to);
        }
        if let Some(on) = shown.or_else(|| dock.is_none().then(|| !self.external_data_shown())) {
            self.set_external_data_shown(on);
        }
        Ok(())
    }

    /// Shows the window with the tab of the data set `set` in front and on view. `set` is one of the tabs'.
    fn external_data_bring(&mut self, set: u32) -> diacraft_engine::Result<()> {
        self.set_external_data_shown(true);
        if self.external_data_dock() == DataDock::Right {
            self.ui.panes.raise(Pane::ExternalData);
        }
        if self.session.document().and_then(|doc| doc.data_sets.active()) != Some(set) {
            self.execute("data.view", &json!({ "active": set }))?;
        }
        Ok(())
    }

    /// Shows the window on a data set that has been made since the last frame. The data sets of a drawing that was opened, or that replaced the one on view,
    /// are that drawing's: nothing was imported, and the window stays as it was. So does a removal that Undo takes back, whose data set has an id the drawing had given.
    pub(crate) fn external_data_follow_imports(&mut self) {
        // A name being typed goes with the window that showed it, however that was closed.
        if !self.external_data_shown() {
            self.ui.external_data.rename = None;
        }
        let Some(doc) = self.session.document() else {
            self.ui.external_data.seen = None;
            self.ui.external_data.grid.forget_drawing();
            self.ui.external_data.forget_dialogs();
            self.ui.external_data.drag = None;
            return;
        };
        let (generation, next) = (self.ui.generation, doc.data_sets.next_id());
        let Some((was_generation, was_next)) = self.ui.external_data.seen.replace((generation, next)) else { return };
        if generation != was_generation {
            // A drawing that replaced the one on view: its data sets are its own, and no row of them is selected.
            self.ui.external_data.grid.forget_drawing();
            self.ui.external_data.forget_dialogs();
            self.ui.external_data.drag = None;
            return;
        }
        if next <= was_next {
            return;
        }
        let made = doc.data_sets.iter().filter(|set| set.id() >= was_next && set.settings().shown_in_window()).map(|set| set.id()).max();
        let Some(made) = made else { return };
        let in_front = doc.data_sets.active() == Some(made);
        self.set_external_data_shown(true);
        if self.external_data_dock() == DataDock::Right {
            self.ui.panes.raise(Pane::ExternalData);
        }
        if !in_front {
            // `data.view` fails only for a data set that is not there, and this one is.
            let _ = self.execute("data.view", &json!({ "active": made }));
        }
    }

    /// Closes Column Settings, and Types and Units over it, without sending anything.
    pub(crate) fn close_column_settings(&mut self) {
        self.ui.external_data.columns = None;
    }

    /// Whether a dialog of the window is on the screen: Column Settings or Source Properties. The name typed in a tab is no dialog.
    pub(crate) fn external_data_dialog_open(&self) -> bool {
        let state = &self.ui.external_data;
        state.columns.is_some() || state.properties.is_some()
    }

    /// The dialogs of the External Data window, over the window: Column Settings, and Types and Units over it, and Source Properties.
    pub(crate) fn external_data_dialogs(&mut self, ctx: &Context, t: Tokens) {
        self.column_settings_dialogs(ctx, t);
        self.source_properties_dialog(ctx, t);
    }

    /// The data set whose tab is in front.
    pub(crate) fn external_data_front(&self) -> Option<u32> {
        self.session.document().and_then(|doc| tabs_of(doc).1)
    }

    /// What the window state says of the window: whether it is open, where it docks, the data sets of its tabs in order and the one in front, and of that one the order its
    /// rows are arranged in, the rows selected and the focus row; Column Settings, while it is open; and the rows being dragged, with what the pointer is over, while a drag is on.
    pub(crate) fn external_data_state(&self) -> Value {
        let doc = self.session.document();
        let (tabs, front) = doc.map(tabs_of).unwrap_or_default();
        let sort = front.and_then(|set| doc?.data_sets.sort_of(set)).map(|s| json!({"column": &*s.column, "ascending": s.ascending}));
        let (selected, focus) = front.map(|set| self.ui.external_data.grid.selection_of(set)).unwrap_or_default();
        let mut state = json!({
            "shown": self.external_data_shown(),
            "dock": self.external_data_dock().word(),
            "tabs": tabs.iter().map(|set| set.id()).collect::<Vec<_>>(),
            "activeSet": front,
            "sort": sort,
            "selectedRows": selected,
            "focusRow": focus,
            "columnSettings": self.ui.external_data.columns.as_ref().map(column_settings::ColumnSettings::state),
        });
        // The menu, the name being typed and Source Properties, `null` while closed (`row_menu.rs`, `data_source.rs`, `source_properties.rs`), and the rows being dragged (`drag.rs`).
        if let Value::Object(map) = &mut state {
            let open = &self.ui.external_data;
            map.insert("menu".to_owned(), open.menu.as_ref().map_or(Value::Null, row_menu::Menu::state));
            map.insert("rename".to_owned(), open.rename.as_ref().map_or(Value::Null, data_source::Rename::state));
            map.insert("sourceProperties".to_owned(), open.properties.as_ref().map_or(Value::Null, source_properties::SourceProperties::state));
            map.insert("drag".to_owned(), open.drag.as_ref().map_or(Value::Null, drag::RowDrag::state));
        }
        state
    }

    /// The inside of the window in `area`, whichever dock holds it: the grid of the tab in front and the tabs along the bottom, or the one button of a drawing with no data set.
    pub(crate) fn external_data_content(&mut self, ui: &mut Ui, t: &Tokens, area: Rect) {
        let (sets, front) = self.session.document().map(tabs_of).unwrap_or_default();
        let Some(set) = sets.iter().find(|set| Some(set.id()) == front) else {
            self.external_data_empty(ui, t, area);
            return;
        };
        // A script or an agent can take the data set away while its name is typed.
        if self.ui.external_data.rename.as_ref().is_some_and(|rename| !sets.iter().any(|set| set.id() == rename.set())) {
            self.ui.external_data.rename = None;
        }
        let row = Rect::from_min_max(pos2(area.left(), (area.bottom() - tabs::TABS_H).max(area.top())), area.max);
        let list = Rect::from_min_max(area.min, pos2(area.right(), row.top()));
        self.external_data_grid(ui, t, list, set);
        if let Some(chosen) = self.external_data_tabs(ui, t, row, &sets, set.id()) {
            // `data.view` fails only for a data set that is not there, and a tab's is.
            let _ = self.execute("data.view", &json!({ "active": chosen }));
            ui.ctx().request_repaint();
        }
    }

    /// The window of a drawing with no data set (census): one button, Quick Link Data to Shapes..., in the middle of the area. It is live while Quick Import is,
    /// and it sends `window.quickImport`.
    fn external_data_empty(&mut self, ui: &mut Ui, t: &Tokens, area: Rect) {
        let live = self.command_enabled("window.quickImport").is_ok();
        let width = widgets::text_width(ui, QUICK_LINK_WORDS, &theme::font(size::LABEL)) + 18.0;
        let room = Rect::from_center_size(area.center(), vec2(width, 24.0));
        let mut inner = ui.new_child(UiBuilder::new().max_rect(room));
        inner.set_clip_rect(area);
        let resp = comments_ui::text_button(&mut inner, t, QUICK_LINK_WORDS, live, "externaldata.empty.quick_link");
        self.note("externaldata.empty.quick_link", resp.rect, live);
        if live
            && resp.clicked()
            && let Err(e) = self.execute("window.quickImport", &json!({}))
        {
            self.set_notice(&e.to_string());
        }
    }
}
