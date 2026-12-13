//! The menu of the External Data window's grid: the row menu that a right click on a row opens, and the same menu with no row selected for a right click on
//! blank grid space or on a column heading (census: a heading has no menu of its own).
//!
//! **The row menu** holds twelve entries in the order, in five groups with a separator between each two (Select All; Data Graphic Fields to Link Data...; Refresh Data...
//! and Configure Refresh...; Column Settings..., Arrange by and Data Source; Help), and each entry is live or greyed. Every entry sends the command that does what it names, and the
//! menu does nothing a command cannot do: Select All is `window.externalDataSelect`, Link to Selected Shapes is `window.linkRow` (which asks the replace question, once),
//! Unlink is `data.unlink`, Linked Shapes is `window.showLinkedShapes`, Link Data... is `window.linkData`, Column Settings... is `window.columnSettings`, Arrange by is
//! `window.externalDataArrange`, and Data Source (`data_source.rs`, `source_properties.rs`) is `window.dataSelector`, `window.renameDataSet`, `data.set` and
//! `window.sourceProperties`.
//!
//! **Refresh Data... and Configure Refresh...** open dialogs that another task builds. They are live exactly when the window command that opens each is registered
//! (`window.refreshData {set?}` and `window.configureRefresh {set?}`), and greyed with a word that says so until then.
//!
//! **Linked Shapes** lists the shapes the focus row is linked to, in the order of the pages and then the shapes, at most 64 of them and then **More...**.
//!
//! The menu is a popup over the window. It is the window's state, not the drawing's: a right click opens it, a choice or a click outside it or Escape closes it.

use std::sync::Arc;

use diacraft_engine::doc::data_sets::DataSet;
use diacraft_engine::doc::{Document, Owner};
use diacraft_engine::{EngineError, Result};
use egui::containers::menu::{MenuConfig, SubMenu};
use egui::{Align, Align2, Id, Layout, Popup, PopupCloseBehavior, PopupKind, Pos2, Rect, Response, Sense, SetOpenCommand, Stroke, Ui, pos2, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::panes::Pane;
use crate::theme::{self, Tokens, size};
use crate::widgets::{self, label_colour, paint_button_bg};

/// The width of the menu and of the lists that open from it, in points, and the height of a row.
const MENU_WIDTH: f32 = 260.0;
const ROW_H: f32 = 24.0;
/// The most shapes Linked Shapes lists before More....
pub(super) const MAX_LINKED: usize = 64;
/// The height of the gap a separator makes between two groups of entries, in points: the line is in its middle.
const SEPARATOR_H: f32 = 7.0;
/// The most characters of a shape's name or a page's name an entry shows.
const NAME_CHARS: usize = 40;
/// The most rows one `data.unlink` takes.
const UNLINK_AT_A_TIME: usize = 4096;
/// The name of the help topic and of the section of it that the Help entry opens.
const HELP_TOPIC: &str = "external-data-window";
const HELP_ANCHOR: &str = "menus";

/// The menu that is open: for which data set, and where it opened.
#[derive(Clone, Copy, Debug)]
pub(super) struct Menu {
    set: u32,
    at: Pos2,
    /// How many menus the window has opened: each opening is a popup of its own, so that a right click on another row, which egui reads as a click that closes the menu in
    /// front, moves the menu to the new place and does not close it.
    serial: u32,
    /// Whether the menu was opened since it was last drawn.
    fresh: bool,
}

impl Menu {
    pub(super) fn new(set: u32, at: Pos2, serial: u32) -> Menu {
        Menu { set, at, serial, fresh: true }
    }

    /// What the window state says of the menu.
    pub(super) fn state(&self) -> Value {
        json!({"set": self.set})
    }
}

/// Whether an entry can be used now, and why not in words when it cannot.
type Verdict = std::result::Result<(), String>;

/// What the right end of an entry shows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Trail {
    None,
    /// A chevron: the entry opens a list.
    Opens,
}

/// One entry of a menu.
struct Row<'a> {
    label: &'a str,
    /// The name the window gives the entry: the elements of a frame list it.
    name: String,
    trail: Trail,
    /// `Some` for an entry that says whether it is the choice made, with a tick.
    ticked: Option<bool>,
    enabled: bool,
    /// Why a greyed entry is greyed, said when the pointer rests on it.
    why: Option<&'a str>,
}

/// What an entry asks.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Choice {
    SelectAll,
    /// Data Graphic Fields: whether its pane is to show (census, 2026-12-13).
    DataGraphicFields(bool),
    LinkSelected,
    Unlink,
    /// Linked Shapes: a shape (its page and its id), or More... with none.
    Shape(Option<(u32, u32)>),
    LinkData,
    RefreshData,
    ConfigureRefresh,
    ColumnSettings,
    /// Arrange by: a column by its identity, or Original Order with none.
    Arrange(Option<Arc<str>>),
    AddSource,
    RenameSource,
    RemoveSource,
    SourceProperties,
    Help,
}

/// One shape in Linked Shapes' list.
struct Linked {
    page: u32,
    shape: u32,
    label: String,
}

/// One column in Arrange by's list: its place among a row's values, its identity and its name.
struct Arranged {
    place: usize,
    identity: Arc<str>,
    name: String,
}

/// What the menu needs to draw its entries, worked out before it is drawn: whether each entry is live and why not, and what the lists hold.
struct Facts {
    select_all: bool,
    data_graphic_fields: bool,
    /// Whether the Data Graphic Fields pane shows: the entry is ticked while it does (census, 2026-12-13).
    data_graphic_fields_shown: bool,
    link_selected: bool,
    unlink: bool,
    linked_shapes: bool,
    link_data: bool,
    refresh: Verdict,
    configure_refresh: Verdict,
    column_settings: bool,
    arrange_by: bool,
    linked: Vec<Linked>,
    /// Whether the focus row is linked to more shapes than the list holds.
    more: bool,
    columns: Vec<Arranged>,
    /// The column the rows are arranged by, by its identity: none for Original Order.
    sorted_by: Option<Arc<str>>,
}

/// The shapes a row is linked to, as Linked Shapes lists them: in the order of the pages, then of the shapes. The first [`MAX_LINKED`] of them, and how many there are.
fn linked_in_order(doc: &Document, data: &DataSet, row: u32) -> (Vec<(u32, u32)>, usize) {
    let mut found = data.shapes_of_row(row);
    let total = found.len();
    let place = |page: u32| doc.pages.iter().position(|p| p.id == page).unwrap_or(usize::MAX);
    found.sort_by_key(|&(page, shape)| (place(page), page, shape));
    found.truncate(MAX_LINKED);
    (found, total)
}

/// The words of a Linked Shapes entry: the shape's name, a space and the page's name in round brackets, `Sheet.1 (Page-1)` (census, 2026-12-13).
fn linked_words(doc: &Document, page: u32, shape: u32) -> String {
    let shape_name = doc
        .find_shape(Owner::Page(page), shape)
        .and_then(|at| doc.shape(&at))
        .and_then(|found| found.name.as_deref().or(found.name_u.as_deref()).filter(|n| !n.is_empty()).map(str::to_owned))
        .unwrap_or_else(|| format!("Sheet.{shape}"));
    let page_name = doc.page(page).map_or_else(|| format!("Page {page}"), |p| p.name.to_string());
    format!("{} ({})", diacraft_engine::shown(&shape_name, NAME_CHARS), diacraft_engine::shown(&page_name, NAME_CHARS))
}

impl DiacraftApp {
    /// Opens the menu for the tab of data set `set`, at `at`.
    pub(super) fn external_data_open_menu(&mut self, set: u32, at: Pos2) {
        let state = &mut self.ui.external_data;
        state.menus = state.menus.wrapping_add(1);
        state.menu = Some(Menu::new(set, at, state.menus));
    }

    /// Opens the menu that a right click asked for: of a row, at the pointer; or, with no row selected, of the blank space under the rows or of a column heading, which the census
    /// read as one menu.
    pub(super) fn external_data_right_click(&mut self, ui: &Ui, set: u32, on_row: bool, blank: Option<Pos2>, heading: Option<Pos2>) {
        if on_row {
            if let Some(at) = ui.input(|i| i.pointer.interact_pos()) {
                self.external_data_open_menu(set, at);
            }
        } else if let Some(at) = blank.or(heading) {
            self.ui.external_data.grid.clear_selection(set);
            self.external_data_open_menu(set, at);
        }
    }

    /// Whether a window command is registered and can run now; why not, in words, when not.
    fn registered_and_live(&self, id: &str) -> Verdict {
        if crate::commands::find_ui_command(id).is_none() {
            return Err("this dialog is not available yet".to_owned());
        }
        self.command_enabled(id)
    }

    /// Works out what the menu of the tab `set` draws, for the rows `rows` selected and the focus row `focus`.
    fn external_data_menu_facts(&self, set: &DataSet, rows: &[u32], focus: Option<u32>) -> Facts {
        let doc = self.session.document();
        let by_row = set.shapes_by_row();
        let any_linked = rows.iter().any(|row| by_row.contains_key(row));
        let focus_linked = focus.is_some_and(|row| by_row.contains_key(&row));
        let (shapes, total) = match (doc, focus) {
            (Some(doc), Some(row)) if focus_linked => linked_in_order(doc, set, row),
            _ => (Vec::new(), 0),
        };
        let linked: Vec<Linked> = doc
            .map(|doc| shapes.iter().map(|&(page, shape)| Linked { page, shape, label: linked_words(doc, page, shape) }).collect())
            .unwrap_or_default();
        // The active page holds a shape (Link Data... is greyed on a page with none).
        let page_has_shape = doc
            .zip(self.ui.page)
            .and_then(|(doc, page)| doc.page(page))
            .or_else(|| doc.and_then(Document::first_foreground_page).map(|p| &**p))
            .is_some_and(|p| !p.shapes.is_empty());
        let columns: Vec<Arranged> = set
            .columns_in_window()
            .into_iter()
            .filter(|column| column.visible)
            .filter_map(|column| {
                let place = set.columns().iter().position(|c| c.identity == column.identity)?;
                Some(Arranged { place, identity: Arc::clone(&column.identity), name: column.display_name.to_string() })
            })
            .collect();
        let sorted_by = doc
            .and_then(|doc| doc.data_sets.sort_of(set.id()))
            .filter(|sort| set.columns().iter().any(|c| c.identity == sort.column))
            .map(|sort| Arc::clone(&sort.column));
        Facts {
            select_all: !set.rows().is_empty(),
            data_graphic_fields: self.command_enabled("window.pane").is_ok(),
            data_graphic_fields_shown: self.ui.panes.is_open(Pane::DataGraphicFields),
            link_selected: focus.is_some() && self.link_row_enabled().is_ok(),
            unlink: any_linked,
            linked_shapes: !linked.is_empty(),
            link_data: page_has_shape && self.link_data_enabled().is_ok(),
            refresh: self.registered_and_live("window.refreshData"),
            configure_refresh: self.registered_and_live("window.configureRefresh"),
            column_settings: self.command_enabled("window.columnSettings").is_ok(),
            arrange_by: self.command_enabled("window.externalDataArrange").is_ok(),
            more: total > linked.len(),
            linked,
            columns,
            sorted_by,
        }
    }

    /// One entry of a menu, drawn and named. → its response.
    fn external_data_menu_item(&mut self, ui: &mut Ui, t: &Tokens, row: Row<'_>) -> Response {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), if row.enabled { Sense::click() } else { Sense::hover() });
        match row.ticked {
            Some(on) => widgets::name_toggle(&resp, row.enabled, on, row.label),
            None => widgets::name_button(&resp, row.enabled, row.label),
        }
        paint_button_bg(ui, rect, &resp, row.enabled, false, t, 3);
        let ink = label_colour(t, row.enabled);
        if row.ticked == Some(true) {
            let c = pos2(rect.left() + 12.0, rect.center().y);
            let stroke = Stroke::new(1.5, ink);
            ui.painter().line_segment([c + vec2(-4.0, 0.0), c + vec2(-1.0, 3.0)], stroke);
            ui.painter().line_segment([c + vec2(-1.0, 3.0), c + vec2(5.0, -4.0)], stroke);
        }
        let text_right = match row.trail {
            Trail::None => rect.right() - 8.0,
            Trail::Opens => {
                let c = pos2(rect.right() - 12.0, rect.center().y);
                let stroke = Stroke::new(1.2, ink);
                ui.painter().line_segment([c + vec2(-1.5, -3.0), c + vec2(1.5, 0.0)], stroke);
                ui.painter().line_segment([c + vec2(1.5, 0.0), c + vec2(-1.5, 3.0)], stroke);
                rect.right() - 24.0
            }
        };
        // A name too long for the entry is cut at the edge of its room.
        let left = rect.left() + 24.0;
        let room = Rect::from_min_max(pos2(left, rect.top()), pos2(text_right.max(left), rect.bottom()));
        ui.painter_at(room).text(pos2(left, rect.center().y), Align2::LEFT_CENTER, row.label, theme::font(size::LABEL), ink);
        self.note(row.name, rect, row.enabled);
        match row.why {
            Some(why) if !row.enabled => resp.on_hover_text(why),
            _ => resp,
        }
    }

    /// A plain entry: a name and its words, live or not. → whether it was chosen.
    fn external_data_plain_row(&mut self, ui: &mut Ui, t: &Tokens, slug: &str, label: &str, enabled: bool, why: Option<&str>) -> bool {
        let row = Row { label, name: format!("externaldata.rowmenu.{slug}"), trail: Trail::None, ticked: None, enabled, why };
        self.external_data_menu_item(ui, t, row).clicked()
    }

    /// The twelve entries of the row menu. → what was chosen.
    fn external_data_row_menu_rows(&mut self, ui: &mut Ui, t: &Tokens, facts: &Facts) -> Option<Choice> {
        let mut chosen = None;
        if self.external_data_plain_row(ui, t, "select_all", "Select All", facts.select_all, None) {
            chosen = Some(Choice::SelectAll);
        }
        menu_separator(ui, t);
        // Data Graphic Fields is a check item, ticked while its pane shows (census, 2026-12-13).
        let data_graphic_fields = Row {
            label: "Data Graphic Fields",
            name: "externaldata.rowmenu.data_graphic_fields".to_owned(),
            trail: Trail::None,
            ticked: Some(facts.data_graphic_fields_shown),
            enabled: facts.data_graphic_fields,
            why: None,
        };
        if self.external_data_menu_item(ui, t, data_graphic_fields).clicked() {
            chosen = Some(Choice::DataGraphicFields(!facts.data_graphic_fields_shown));
        }
        for (slug, label, enabled, choice) in [
            ("link_selected", "Link to Selected Shapes", facts.link_selected, Choice::LinkSelected),
            ("unlink", "Unlink", facts.unlink, Choice::Unlink),
        ] {
            if self.external_data_plain_row(ui, t, slug, label, enabled, None) {
                chosen = Some(choice);
            }
        }
        let list = Row {
            label: "Linked Shapes",
            name: "externaldata.rowmenu.linked_shapes".to_owned(),
            trail: Trail::Opens,
            ticked: None,
            enabled: facts.linked_shapes,
            why: None,
        };
        let list = self.external_data_menu_item(ui, t, list);
        if facts.linked_shapes {
            SubMenu::new().config(list_config()).show(ui, &list, |ui| {
                widgets::menu_scroll::tall_menu(ui, t, MENU_WIDTH, |ui| chosen = self.external_data_linked_rows(ui, t, facts).or(chosen.take()));
            });
        }
        let why = (!facts.link_data).then_some("Link Data needs a data set and a shape on the page.");
        if self.external_data_plain_row(ui, t, "link_data", "Link Data...", facts.link_data, why) {
            chosen = Some(Choice::LinkData);
        }
        menu_separator(ui, t);
        for (slug, label, verdict, choice) in [
            ("refresh", "Refresh Data...", &facts.refresh, Choice::RefreshData),
            ("configure_refresh", "Configure Refresh...", &facts.configure_refresh, Choice::ConfigureRefresh),
        ] {
            if self.external_data_plain_row(ui, t, slug, label, verdict.is_ok(), verdict.as_ref().err().map(String::as_str)) {
                chosen = Some(choice);
            }
        }
        menu_separator(ui, t);
        if self.external_data_plain_row(ui, t, "column_settings", "Column Settings...", facts.column_settings, None) {
            chosen = Some(Choice::ColumnSettings);
        }
        let arrange = Row {
            label: "Arrange by",
            name: "externaldata.rowmenu.arrange_by".to_owned(),
            trail: Trail::Opens,
            ticked: None,
            enabled: facts.arrange_by,
            why: None,
        };
        let arrange = self.external_data_menu_item(ui, t, arrange);
        if facts.arrange_by {
            SubMenu::new().config(list_config()).show(ui, &arrange, |ui| {
                widgets::menu_scroll::tall_menu(ui, t, MENU_WIDTH, |ui| chosen = self.external_data_arrange_rows(ui, t, facts).or(chosen.take()));
            });
        }
        let source = Row {
            label: "Data Source",
            name: "externaldata.rowmenu.data_source".to_owned(),
            trail: Trail::Opens,
            ticked: None,
            enabled: true,
            why: None,
        };
        let source = self.external_data_menu_item(ui, t, source);
        SubMenu::new().config(list_config()).show(ui, &source, |ui| {
            widgets::menu_scroll::tall_menu(ui, t, MENU_WIDTH, |ui| chosen = self.external_data_source_rows(ui, t).or(chosen.take()));
        });
        menu_separator(ui, t);
        if self.external_data_plain_row(ui, t, "help", "Help", true, None) {
            chosen = Some(Choice::Help);
        }
        chosen
    }

    /// Linked Shapes' list: an entry for each shape, and More... when the list was cut. → what was chosen.
    fn external_data_linked_rows(&mut self, ui: &mut Ui, t: &Tokens, facts: &Facts) -> Option<Choice> {
        let mut chosen = None;
        for (n, entry) in facts.linked.iter().enumerate() {
            let row = Row {
                label: &entry.label,
                name: format!("externaldata.rowmenu.linked.{n}"),
                trail: Trail::None,
                ticked: None,
                enabled: true,
                why: None,
            };
            if self.external_data_menu_item(ui, t, row).clicked() {
                chosen = Some(Choice::Shape(Some((entry.page, entry.shape))));
            }
        }
        if facts.more {
            let row = Row {
                label: "More...",
                name: "externaldata.rowmenu.linked.more".to_owned(),
                trail: Trail::None,
                ticked: None,
                enabled: true,
                why: None,
            };
            if self.external_data_menu_item(ui, t, row).clicked() {
                chosen = Some(Choice::Shape(None));
            }
        }
        chosen
    }

    /// Arrange by's list: Original Order, and a column each, the one the rows are arranged by ticked. → what was chosen.
    fn external_data_arrange_rows(&mut self, ui: &mut Ui, t: &Tokens, facts: &Facts) -> Option<Choice> {
        let mut chosen = None;
        let original = Row {
            label: "Original Order",
            name: "externaldata.rowmenu.arrange.original".to_owned(),
            trail: Trail::None,
            ticked: Some(facts.sorted_by.is_none()),
            enabled: true,
            why: None,
        };
        if self.external_data_menu_item(ui, t, original).clicked() {
            chosen = Some(Choice::Arrange(None));
        }
        for column in &facts.columns {
            let ticked = facts.sorted_by.as_deref() == Some(&*column.identity);
            let row = Row {
                label: &column.name,
                name: format!("externaldata.rowmenu.arrange.{}", column.place),
                trail: Trail::None,
                ticked: Some(ticked),
                enabled: true,
                why: None,
            };
            if self.external_data_menu_item(ui, t, row).clicked() {
                chosen = Some(Choice::Arrange(Some(Arc::clone(&column.identity))));
            }
        }
        chosen
    }

    /// Data Source's list: Add..., Rename, Remove and Properties.... → what was chosen.
    fn external_data_source_rows(&mut self, ui: &mut Ui, t: &Tokens) -> Option<Choice> {
        let mut chosen = None;
        for (slug, label, choice) in [
            ("add", "Add...", Choice::AddSource),
            ("rename", "Rename", Choice::RenameSource),
            ("remove", "Remove", Choice::RemoveSource),
            ("properties", "Properties...", Choice::SourceProperties),
        ] {
            let row = Row { label, name: format!("externaldata.rowmenu.source.{slug}"), trail: Trail::None, ticked: None, enabled: true, why: None };
            if self.external_data_menu_item(ui, t, row).clicked() {
                chosen = Some(choice);
            }
        }
        chosen
    }

    /// Draws the menu that is open, if there is one for the tab `set`, and does what an entry asks. A choice, a click outside the menu and Escape close it.
    pub(super) fn external_data_menu(&mut self, ui: &mut Ui, t: &Tokens, set: &DataSet) {
        let Some(mut menu) = self.ui.external_data.menu.take() else { return };
        if menu.set != set.id() {
            return;
        }
        let opens = std::mem::take(&mut menu.fresh).then_some(SetOpenCommand::Bool(true));
        let (rows, focus) = self.ui.external_data.grid.selection_of(set.id());
        let facts = self.external_data_menu_facts(set, &rows, focus);
        let (id, mut chosen) = (Id::unique(("external_data_menu", menu.serial)), None);
        // The popup is egui's, kept in its memory of the popups that are open: the window's keys stand aside while it is (`menu_open`), and Escape closes it.
        Popup::new(id, ui.ctx().clone(), menu.at, ui.layer_id())
            .kind(PopupKind::Menu)
            .layout(Layout::top_down_justified(Align::Min))
            .gap(0.0)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .open_memory(opens)
            .show(|ui| {
                widgets::menu_scroll::tall_menu(ui, t, MENU_WIDTH, |ui| chosen = self.external_data_row_menu_rows(ui, t, &facts));
            });
        if let Some(choice) = chosen {
            Popup::close_id(ui.ctx(), id);
            self.external_data_choose(set.id(), choice, &rows, focus);
        } else if Popup::is_id_open(ui.ctx(), id) {
            self.ui.external_data.menu = Some(menu);
        }
    }

    /// Sends what an entry asks. A refusal is said in the status bar.
    fn external_data_choose(&mut self, set: u32, choice: Choice, rows: &[u32], focus: Option<u32>) {
        let sent = match choice {
            Choice::Unlink => self.external_data_unlink(set, rows).map(drop),
            Choice::RemoveSource => self.external_data_remove(set),
            other => match command_of(&other, set, focus) {
                Some((command, params)) => self.execute(command, &params).map(drop),
                None => Ok(()),
            },
        };
        if let Err(e) = sent {
            self.set_notice(&e.to_string());
        }
    }

    /// Unlink: `data.unlink` for the rows selected that are linked, in one step of Undo however many there are.
    fn external_data_unlink(&mut self, set: u32, rows: &[u32]) -> Result<Value> {
        let linked: Vec<u32> = self
            .session
            .document()
            .and_then(|doc| doc.data_sets.get(set))
            .map(|data| {
                let by_row = data.shapes_by_row();
                rows.iter().copied().filter(|row| by_row.contains_key(row)).collect()
            })
            .unwrap_or_default();
        let calls: Vec<Value> = linked.chunks(UNLINK_AT_A_TIME).map(|chunk| json!({"set": set, "rows": chunk})).collect();
        match calls.as_slice() {
            [] => Ok(Value::Null),
            [one] => self.execute("data.unlink", one),
            many => {
                let steps: Vec<Value> = many.iter().map(|params| json!({"command": "data.unlink", "params": params})).collect();
                self.execute("command.batch", &json!({"commands": steps, "label": "Unlink"}))
            }
        }
    }

    /// `window.externalDataSelect {set?, rows?, all?}`: selects rows of the tab of data set `set` (the one in front with none). It is no step of Undo, and the focus row stays when
    /// it is among the rows, else the first of them is.
    pub(crate) fn external_data_select(&mut self, set: Option<u32>, rows: Option<Vec<u32>>, all: Option<bool>) -> Result<()> {
        const ID: &str = "window.externalDataSelect";
        let bad = |msg: String| EngineError::BadParams { cmd: ID.to_owned(), msg };
        let id = set.or_else(|| self.external_data_front()).ok_or_else(|| bad("the drawing holds no data set".to_owned()))?;
        let doc = self.session.document().ok_or_else(|| bad("no document open".to_owned()))?;
        let data = doc.data_sets.get(id).ok_or_else(|| bad(format!("no data set has id {id}")))?;
        let picked: Vec<u32> = match (rows, all) {
            (Some(_), Some(true)) => return Err(bad("give `rows` or `all`, not both".to_owned())),
            (Some(rows), _) => {
                if let Some(missing) = rows.iter().find(|row| data.row(**row).is_none()) {
                    return Err(bad(format!("no row has id {missing}")));
                }
                rows
            }
            (None, Some(true)) => data.rows().iter().map(|row| row.id).collect(),
            (None, _) => return Err(bad("give `rows`, a list of row ids, or `all`: true".to_owned())),
        };
        self.ui.external_data.grid.select_rows(id, &picked);
        Ok(())
    }

    /// `window.showLinkedShapes {set?, row?, shape?, page?}`: goes to the page of a shape the row is linked to and selects the shape alone. With no `shape` it selects every shape
    /// the row is linked to on the page on view (`page`, or the one showing): More... of Linked Shapes.
    pub(crate) fn show_linked_shapes(&mut self, set: Option<u32>, row: Option<u32>, shape: Option<u32>, page: Option<u32>) -> Result<()> {
        const ID: &str = "window.showLinkedShapes";
        let bad = |msg: String| EngineError::BadParams { cmd: ID.to_owned(), msg };
        let on_view = self.current_page();
        let id = set.or_else(|| self.external_data_front()).ok_or_else(|| bad("the drawing holds no data set".to_owned()))?;
        let focus = self.ui.external_data.grid.selection_of(id).1;
        let doc = self.session.document().ok_or_else(|| bad("no document open".to_owned()))?;
        let data = doc.data_sets.get(id).ok_or_else(|| bad(format!("no data set has id {id}")))?;
        let row = row.or(focus).ok_or_else(|| bad("no row is given, and none is in focus".to_owned()))?;
        if data.row(row).is_none() {
            return Err(bad(format!("no row has id {row}")));
        }
        let linked = data.shapes_of_row(row);
        let (to_page, mut ids) = match shape {
            Some(shape) => {
                let found = linked.iter().copied().find(|&(p, s)| s == shape && page.is_none_or(|page| page == p));
                let (p, s) = found.ok_or_else(|| bad(format!("shape {shape} is not linked to row {row}")))?;
                (p, vec![s])
            }
            None => {
                let here = page.or(on_view).ok_or_else(|| bad("no page is on view".to_owned()))?;
                let ids: Vec<u32> = linked.iter().filter(|&&(p, _)| p == here).map(|&(_, s)| s).collect();
                if ids.is_empty() {
                    return Err(bad(format!("row {row} is linked to no shape on page {here}")));
                }
                (here, ids)
            }
        };
        ids.sort_unstable();
        if on_view != Some(to_page) {
            self.execute("page.select", &json!({"id": to_page}))?;
        }
        self.select(&ids);
        Ok(())
    }
}

/// The command an entry sends and its parameters, for the data set `set` and the focus row `focus`. `None` for an entry that needs a row when none is in focus, and for the entries
/// that are not one command (Unlink, Remove).
fn command_of(choice: &Choice, set: u32, focus: Option<u32>) -> Option<(&'static str, Value)> {
    let on_set = json!({"set": set});
    Some(match choice {
        Choice::SelectAll => ("window.externalDataSelect", json!({"set": set, "all": true})),
        Choice::DataGraphicFields(shown) => ("window.pane", json!({"pane": "data_graphic_fields", "shown": shown})),
        Choice::LinkSelected => ("window.linkRow", json!({"set": set, "row": focus?})),
        Choice::Shape(target) => {
            let mut params = json!({"set": set, "row": focus?});
            if let Some((page, shape)) = target {
                params["page"] = json!(page);
                params["shape"] = json!(shape);
            }
            ("window.showLinkedShapes", params)
        }
        Choice::LinkData => ("window.linkData", on_set),
        Choice::RefreshData => ("window.refreshData", on_set),
        Choice::ConfigureRefresh => ("window.configureRefresh", on_set),
        Choice::ColumnSettings => ("window.columnSettings", on_set),
        Choice::Arrange(column) => ("window.externalDataArrange", json!({"set": set, "column": column.as_deref()})),
        Choice::AddSource => ("window.dataSelector", json!({})),
        Choice::RenameSource => ("window.renameDataSet", on_set),
        Choice::SourceProperties => ("window.sourceProperties", on_set),
        Choice::Help => ("window.help", json!({"topic": HELP_TOPIC, "anchor": HELP_ANCHOR})),
        Choice::Unlink | Choice::RemoveSource => return None,
    })
}

/// A separator: a line across the menu in a gap of [`SEPARATOR_H`] points, between two groups of entries (census). It is not a control, so it has no name and no element.
fn menu_separator(ui: &mut Ui, t: &Tokens) {
    let (_, room) = ui.allocate_space(vec2(ui.available_width(), SEPARATOR_H));
    ui.painter().hline(room.x_range(), room.center().y, Stroke::new(1.0, t.separator));
}

/// How a list that opens from the menu closes: a click outside it, or a choice, which closes the whole menu.
fn list_config() -> MenuConfig {
    MenuConfig::new().close_behavior(PopupCloseBehavior::CloseOnClickOutside)
}
