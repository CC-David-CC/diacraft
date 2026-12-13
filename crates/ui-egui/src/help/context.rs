//! Contextual help (design §6.3 to §6.5): the registry of the window's dialogs ([`DIALOGS`]), what
//! **F1** takes for the place the person is on, the help button each dialog draws (`widgets::dialog_help`) and the window command `window.contextHelp`.
//!
//! **F1's order**, first match wins: the dialog on view, with the page or tab on view; the control the keyboard or the pointer is on, when
//! its place has a topic; the pane, window area or page of the File view that has the keyboard or the pointer; else the help home. A place whose map row is
//! `none`, or that has no row, has no topic, and the next one is tried. A row of the search list belongs between the first two: the title bar's search
//! takes F1 itself while its list is open, with [`DiacraftApp::help_open_places`].

use std::collections::{BTreeMap, BTreeSet};

use diacraft_engine::{EngineError, Result, command_specs, shown};
use diacraft_help::tables::{MapTarget, Place};
use egui::{Context, Id, Pos2, Rect};
use serde_json::{Map, Value};

use super::{HOME, Place as HelpPlace, generated, links};
use crate::app::DiacraftApp;
use crate::commands::UI_COMMANDS;
use crate::panes::Pane;
use crate::ribbon::spec;
use crate::state::BackstagePage;

/// A dialog as the help map names it, `dialog:<id>` and `dialog:<id>/<tab>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dialog {
    /// The egui id of the dialog's card, without `_dialog`.
    pub id: &'static str,
    /// Its tabs or pages, as their labels in lowercase words joined by dashes.
    pub tabs: &'static [&'static str],
}

const fn plain(id: &'static str) -> Dialog {
    Dialog { id, tabs: &[] }
}

const fn tabbed(id: &'static str, tabs: &'static [&'static str]) -> Dialog {
    Dialog { id, tabs }
}

/// Every dialog of the window. Each draws a help button with its id (`widgets::dialog_help`), and the help map has a row for each and for each tab
/// (`tests/it/help_map.rs` holds the list to the real dialogs).
pub const DIALOGS: &[Dialog] = &[
    plain("add_shape_data_set"),
    plain("ask_shape_data"),
    plain("assign_layer"),
    plain("callout_fields"),
    // New Data Graphic's question, asked by OK with shapes selected.
    plain("card_apply_new_graphic"),
    plain("card_bin"),
    plain("card_bin_copy"),
    plain("card_bin_permanent"),
    plain("card_break_master"),
    plain("card_changed"),
    plain("card_clear_recent"),
    plain("card_data_set_name"),
    plain("card_delete_data_graphic"),
    plain("rename_data_graphic"),
    plain("card_delete_data_set"),
    // The message Delete and Apply of shape data sets show when a shape has LockCustProp on.
    plain("card_shape_data_protected"),
    plain("card_loading_stencils"),
    plain("card_macros"),
    plain("card_name"),
    plain("card_opening"),
    plain("card_paste_drawing"),
    plain("card_replace"),
    // The question before a link takes another's place.
    plain("card_replace_link"),
    // The cards of refreshing: the question before a file is read, the warning before Change Data Source, and the box of a data set that could not be read.
    plain("card_refresh_trust"),
    plain("card_change_source"),
    plain("card_refresh_error"),
    plain("card_unsaved"),
    tabbed("colors", &["standard", "custom"]),
    // Column Settings of the External Data window, and Types and Units, which its Data Type... opens.
    plain("column_settings"),
    // Compare Drawings, and the same dialog titled Compare Organization Data.
    plain("compare"),
    // Configure Refresh of a data set, which the Refresh Data box and the External Data window's row menu open.
    plain("configure_refresh"),
    // The custom properties of the drawing, opened from File > Info.
    plain("custom_properties"),
    // Edit Data Graphic, and the same dialog titled New Data Graphic.
    plain("data_graphic_edit"),
    // The Field dialog that More Fields... of a data graphic item opens.
    plain("data_graphic_field"),
    plain("data_graphic_item"),
    // Custom Import's Data Selector; its boxes (Select Columns, Select Rows, Select Custom Range) are drawn in it.
    plain("data_selector"),
    plain("define_shape_data"),
    plain("field"),
    plain("find"),
    plain("fit_curve"),
    // Sub-address's Browse... of the Hyperlinks dialog: a page, a shape and a zoom.
    plain("hyperlink_target"),
    plain("hyperlinks"),
    plain("layer_properties"),
    plain("licenses_window"),
    // The Automatic Link wizard of Link Data.
    plain("link_data"),
    // New... of Layer Properties and of Assign to Layer.
    plain("new_layer"),
    plain("offset"),
    tabbed("options", &["general", "save", "advanced", "customize-ribbon"]),
    plain("org_arrange"),
    plain("page"),
    tabbed("page_setup", &["print-setup", "page-size", "drawing-scale", "page-properties", "layout-and-routing", "alt-text"]),
    plain("paste_special"),
    // Edit Header & Footer of the Print view.
    plain("print_header_footer"),
    plain("protection"),
    // Quick Import's box, progress and failure.
    plain("quick_import"),
    // Recover drawings: the recovery copies a start found, which File, Recover Drawings lists again (the desktop's alone).
    #[cfg(not(target_arch = "wasm32"))]
    plain("recovery"),
    // The Refresh Data box that Refresh All's menu opens.
    plain("refresh_data"),
    plain("relayout"),
    plain("reorder_pages"),
    plain("repeat_plants"),
    // The Reports dialog, and its Run Report step, which F1 and the step's help button name as its tab `run`.
    tabbed("reports", &["run"]),
    plain("routing_spacing"),
    plain("ruler_grid"),
    plain("schedule"),
    // Insert, Text, ScreenTip: the box that edits one shape's tip.
    plain("screen_tip"),
    plain("select_by_type"),
    // The box of the Refresh Conflicts pane that lists the rows a shape's row could be.
    plain("select_matching_row"),
    plain("sheet_formula_card"),
    plain("sheet_insert_section"),
    tabbed("snap_glue", &["general", "advanced"]),
    // Source Properties of a data set, from Data Source of the External Data window.
    plain("source_properties"),
    plain("spacing"),
    plain("splash"),
    plain("symbol"),
    plain("template_setup"),
    tabbed("text", &["font", "character", "paragraph", "text-block", "tabs", "bullets"]),
    plain("theme_colours"),
    plain("types_and_units"),
    // The Save as Web Page card of Export.
    plain("web_page"),
    plain("zoom"),
];

/// A dialog a frame drew, with its help button.
#[derive(Clone, Debug)]
pub(crate) struct DrawnDialog {
    pub(crate) dialog: &'static str,
    /// The page or tab on view, as the help map names it.
    pub(crate) tab: Option<String>,
    /// Where its help button is.
    pub(crate) button: Rect,
    /// The button was pressed in this frame.
    pub(crate) clicked: bool,
    /// For a dialog that is not a modal (Find), where it is: it takes F1 only with the pointer or the keyboard on it.
    pub(crate) window: Option<Rect>,
}

impl DrawnDialog {
    /// The places of the dialog, the tab on view first.
    fn places(&self) -> Vec<Place> {
        let whole = Place::Dialog { id: self.dialog.to_owned(), tab: None };
        match &self.tab {
            Some(tab) => vec![Place::Dialog { id: self.dialog.to_owned(), tab: Some(tab.clone()) }, whole],
            None => vec![whole],
        }
    }
}

/// Where a frame records the dialogs it draws.
fn drawn_id() -> Id {
    Id::unique("help.dialogs_drawn")
}

/// A dialog drew its help button.
pub(crate) fn record(ctx: &Context, drawn: DrawnDialog) {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Vec<DrawnDialog>>(drawn_id()).push(drawn));
}

/// A place as the help map writes it.
pub(crate) fn place_text(place: &Place) -> String {
    match place {
        Place::Ribbon(name) => format!("ribbon:{name}"),
        Place::Group(name) => format!("group:{name}"),
        Place::Tab(name) => format!("tab:{name}"),
        Place::Dialog { id, tab: Some(tab) } => format!("dialog:{id}/{tab}"),
        Place::Dialog { id, tab: None } => format!("dialog:{id}"),
        Place::Pane(name) => format!("pane:{name}"),
        Place::Backstage(name) => format!("backstage:{name}"),
        Place::Window(name) => format!("window:{name}"),
        Place::Command(name) => format!("cmd:{name}"),
    }
}

/// The topic and anchor the help map gives `place`.
fn topic_of(place: &Place) -> Option<(String, Option<String>)> {
    match diacraft_help::embedded().map().get(place) {
        Some(MapTarget::Topic { id, anchor }) => Some((id.clone(), anchor.clone())),
        _ => None,
    }
}

/// The places a place given to `window.contextHelp` is tried as: itself, then what covers it (a tab's dialog, a control's group).
fn with_what_covers(place: Place) -> Vec<Place> {
    let cover = match &place {
        Place::Dialog { id, tab: Some(_) } => Some(Place::Dialog { id: id.clone(), tab: None }),
        Place::Ribbon(id) => links::control(id).map(|found| Place::Group(found.group.id.to_owned())),
        _ => None,
    };
    std::iter::once(place).chain(cover).collect()
}

/// The places of the ribbon control `ctl` of the group `group`, or none for a control that does nothing yet (it needs no row).
fn control_places(group: &spec::Group, ctl: &spec::Ctl) -> Vec<Place> {
    if ctl.command.is_none() && ctl.items.is_empty() {
        return Vec::new();
    }
    vec![Place::Ribbon(ctl.id.to_owned()), Place::Group(group.id.to_owned())]
}

/// The control named `id` of the tab labelled `tab`, or the first of any tab when `tab` is `None`.
fn control_of(tab: Option<&str>, id: &str) -> Vec<Place> {
    for found_tab in spec::all_tabs() {
        if tab.is_some_and(|label| found_tab.label != label) {
            continue;
        }
        for group in found_tab.groups {
            if let Some((_, ctl)) = links::controls_of(group).into_iter().find(|(_, c)| c.id == id) {
                return control_places(group, ctl);
            }
        }
    }
    Vec::new()
}

/// The places of the row `id` of an open menu: the control of the ribbon it is, else, for a row of a right-click menu, which is on no tab, its own row of the help map where
/// it has one. A row with neither has no place of its own, and F1 goes on to what the menu lies over.
fn menu_row_places(id: &str) -> Vec<Place> {
    let places = control_of(None, id);
    if !places.is_empty() {
        return places;
    }
    let own = Place::Ribbon(id.to_owned());
    if topic_of(&own).is_some() { vec![own] } else { Vec::new() }
}

/// The first ribbon control that runs `command`, as places.
fn control_running(command: &str) -> Vec<Place> {
    for tab in spec::all_tabs() {
        for group in tab.groups {
            if let Some((_, ctl)) = links::controls_of(group).into_iter().find(|(_, c)| c.command == Some(command)) {
                return control_places(group, ctl);
            }
        }
    }
    Vec::new()
}

impl DiacraftApp {
    /// The dialogs this frame drew, taken once every dialog has drawn: their help buttons are noted, and a pressed one opens the help of its page or tab.
    pub(crate) fn help_take_dialogs(&mut self, ctx: &Context) {
        let drawn: Vec<DrawnDialog> = ctx.data_mut(|d| d.remove_temp(drawn_id())).unwrap_or_default();
        for dialog in &drawn {
            self.note(format!("dialog.help.{}", dialog.dialog), dialog.button, true);
        }
        let pressed = drawn.iter().find(|d| d.clicked).map(DrawnDialog::places);
        self.ui.help.dialogs = drawn;
        // Where the pointer and the keyboard are, for F1 and `window.contextHelp` before the next frame.
        self.ui.help.pointer = ctx.pointer_hover_pos();
        self.ui.help.focused = ctx.memory(|m| m.focused()).and_then(|id| ctx.read_response(id)).map(|r| r.rect.center());
        if let Some(places) = pressed {
            self.help_open_places(&places);
            ctx.request_repaint();
        }
    }

    /// F1: before every other key, so that it works in a dialog, a ShapeSheet, a text box and the File view, and ends none of them.
    pub(crate) fn run_context_help_key(&mut self, ctx: &Context) {
        let pressed = ctx.input_mut(|i| crate::shortcuts::consume_exact(i, egui::Modifiers::NONE, egui::Key::F1));
        if pressed {
            if let Err(e) = self.execute("window.contextHelp", &serde_json::json!({})) {
                self.set_notice(&e.to_string());
            }
            ctx.request_repaint();
        }
    }

    /// `window.contextHelp`: what F1 would open, or the help of a `place` of the help map.
    pub(crate) fn context_help_command(&mut self, p: &Map<String, Value>) -> Result<Value> {
        let bad = |msg: String| EngineError::BadParams { cmd: "window.contextHelp".to_owned(), msg };
        let places = match p.get("place") {
            None | Some(Value::Null) => self.context_places(),
            Some(Value::String(text)) => {
                let place = Place::parse(text).ok_or_else(|| bad(format!("`{}` is no place of the help map", shown(text, 96))))?;
                with_what_covers(place)
            }
            Some(_) => return Err(bad("`place` must be text".to_owned())),
        };
        self.help_open_places(&places);
        Ok(self.help_answer())
    }

    /// Opens the Help pane on the topic of the first of `places` that has one, and on the help home when none has. A step of the history is added only
    /// when the pane is not on the place already. While a dialog is up the dialog and the File view stay as they are.
    pub(crate) fn help_open_places(&mut self, places: &[Place]) {
        let found = places.iter().find_map(|place| topic_of(place).map(|topic| (place, topic)));
        self.ui.help.context = found.as_ref().map(|(place, _)| *place).or_else(|| places.first()).map(place_text);
        let (id, anchor) = found.map_or_else(|| (HOME.to_owned(), None), |(_, topic)| topic);
        self.help_bring_up();
        self.help_go(HelpPlace::Topic { id, anchor });
    }

    /// The places F1 would try now, the most particular first.
    pub(crate) fn context_places(&self) -> Vec<Place> {
        let pointer = self.ui.help.pointer;
        let focused = self.ui.help.focused;
        let inside = |window: Rect| pointer.is_some_and(|p| window.contains(p)) || focused.is_some_and(|p| window.contains(p));
        // A dialog: the one over the others, unless it is a window the person is not on.
        if let Some(dialog) = self.ui.help.dialogs.iter().rev().find(|d| d.window.is_none_or(inside))
            && (self.help_dialog_up() || dialog.window.is_some())
        {
            return dialog.places();
        }
        // The control with the keyboard, then the one under the pointer.
        let mut places: Vec<Place> = [focused, pointer].into_iter().flatten().flat_map(|p| self.control_at(p)).collect();
        // The pane, area or page that has the keyboard, then the one under the pointer.
        if let Some(page) = self.ui.backstage {
            places.push(Place::Backstage(page.name().to_owned()));
            return places;
        }
        if self.help_keys_held() {
            places.push(Place::Pane("help".to_owned()));
        }
        if self.sheet_keys_held() {
            places.push(Place::Window("sheet".to_owned()));
        }
        if self.shape_filter_keys_held() {
            places.push(Place::Window("shapes".to_owned()));
        }
        places.extend([focused, pointer].into_iter().flatten().filter_map(|p| self.area_at(p)));
        places
    }

    /// The places of the control drawn at `at` in the last frame: a row of a menu, a control of the ribbon, a tab, or a button of the Quick Access Toolbar.
    fn control_at(&self, at: Pos2) -> Vec<Place> {
        let under = |prefix: &str| {
            self.elements()
                .iter()
                .filter(|e| e.name.starts_with(prefix) && e.rect.contains(at))
                .min_by(|a, b| a.rect.area().total_cmp(&b.rect.area()))
                .map(|e| e.name.as_str())
        };
        if let Some(name) = under("menu.") {
            return name.strip_prefix("menu.").map_or_else(Vec::new, menu_row_places);
        }
        if let Some(name) = under("ribbon.") {
            let mut parts = name.split('.').skip(1);
            let (Some(tab), Some(id)) = (parts.next(), parts.next()) else { return Vec::new() };
            // The parts of the ribbon that are not controls.
            if matches!(id, "group" | "caption" | "fold" | "changeShape" | "expand" | "collapse") {
                return Vec::new();
            }
            return control_of(Some(tab), id);
        }
        if let Some(name) = under("tab.") {
            let label = name.strip_prefix("tab.").map(|n| n.strip_prefix("overflow.").unwrap_or(n));
            let tab = label.and_then(|label| spec::all_tabs().into_iter().find(|t| t.label == label));
            return tab.map_or_else(Vec::new, |t| vec![Place::Tab(t.id.to_owned())]);
        }
        let command = under("qat.")
            .and_then(|name| name.strip_prefix("qat."))
            .and_then(|label| crate::title_bar::QAT.iter().find(|(l, _, _)| *l == label).and_then(|(_, _, command)| *command));
        command.map_or_else(Vec::new, |command| {
            let mut places = control_running(command);
            places.push(Place::Command(command.to_owned()));
            places
        })
    }

    /// The pane or window area drawn at `at` in the last frame.
    fn area_at(&self, at: Pos2) -> Option<Place> {
        let elements = self.elements();
        let holds = |name: &str| elements.iter().any(|e| e.name == name && e.rect.contains(at));
        let starting = |prefix: &'static str| elements.iter().filter(move |e| e.name.starts_with(prefix)).map(|e| e.rect);
        let window = |area: &str| Some(Place::Window(area.to_owned()));
        if let Some(pane) = Pane::ALL.into_iter().find(|p| holds(&format!("pane.{}", p.word()))) {
            return Some(Place::Pane(pane.word().to_owned()));
        }
        // The External Data window below the drawing is the same window as its pane at the right, and has its help.
        if holds("externaldata") {
            return Some(Place::Pane(Pane::ExternalData.word().to_owned()));
        }
        if holds("titlebar.search") {
            return window("search");
        }
        // The title bar and the status bar run the width of the window: whatever is at their height is theirs.
        if starting("titlebar.").chain(starting("qat.")).any(|r| at.y <= r.bottom()) {
            return window("title_bar");
        }
        if starting("status.").any(|r| at.y >= r.top() - 3.0) {
            return window("status_bar");
        }
        if holds("shapes.pane") {
            return window("shapes");
        }
        if starting("sheet.").any(|r| r.contains(at)) {
            return window("sheet");
        }
        if starting("page-tab").any(|r| at.y >= r.top() && at.y <= r.bottom()) {
            return window("page_tabs");
        }
        holds("canvas").then(|| Place::Window("canvas".to_owned()))
    }
}

/// A place of the window that needs a row of the help map: any of `any_of` will do (a control's own row or its group's), and the first names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Need {
    pub any_of: Vec<String>,
}

impl Need {
    pub fn name(&self) -> &str {
        self.any_of.first().map_or("", String::as_str)
    }

    fn one(place: &Place) -> Need {
        Need { any_of: vec![place_text(place)] }
    }
}

fn dialog_places() -> impl Iterator<Item = Place> {
    DIALOGS.iter().flat_map(|dialog| {
        let whole = Place::Dialog { id: dialog.id.to_owned(), tab: None };
        let tabs = dialog.tabs.iter().map(|tab| Place::Dialog { id: dialog.id.to_owned(), tab: Some((*tab).to_owned()) });
        std::iter::once(whole).chain(tabs)
    })
}

/// The panes, the pages of the File view and the window's areas.
fn other_places() -> impl Iterator<Item = Place> {
    let panes = Pane::ALL.into_iter().map(|pane| Place::Pane(pane.word().to_owned()));
    let pages = BACKSTAGE_PAGES.into_iter().map(|page| Place::Backstage(page.name().to_owned()));
    let areas = diacraft_help::host::WINDOW_AREAS.iter().map(|area| Place::Window((*area).to_owned()));
    panes.chain(pages).chain(areas)
}

/// What the help map must cover (design §6.3): every ribbon control that runs a command, every dialog and tab, pane, page of the File view and window area,
/// and every command no control reaches that a person can run.
pub fn places_to_cover() -> Vec<Need> {
    let mut controls: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for tab in spec::all_tabs() {
        for group in tab.groups {
            for (_, ctl) in links::controls_of(group) {
                if ctl.command.is_some() && ctl.kind != spec::Kind::Heading {
                    let places = controls.entry(ctl.id).or_insert_with(|| vec![place_text(&Place::Ribbon(ctl.id.to_owned()))]);
                    let covered_by = place_text(&Place::Group(group.id.to_owned()));
                    if !places.contains(&covered_by) {
                        places.push(covered_by);
                    }
                }
            }
        }
    }
    let controls = controls.into_values().map(|any_of| Need { any_of });
    let rest = dialog_places().chain(other_places()).map(|place| Need::one(&place));
    let commands = generated::unreached().into_iter().map(|(id, _, _)| Need::one(&Place::Command(id.to_owned())));
    controls.chain(rest).chain(commands).collect()
}

/// Every place of the window that is there to be mapped: a row for any other is a row for a place that is gone.
pub fn places_there() -> BTreeSet<String> {
    let mut places = Vec::new();
    for tab in spec::all_tabs() {
        places.push(Place::Tab(tab.id.to_owned()));
        for group in tab.groups {
            places.push(Place::Group(group.id.to_owned()));
            places.extend(links::controls_of(group).into_iter().map(|(_, ctl)| Place::Ribbon(ctl.id.to_owned())));
        }
    }
    // The Margins menu of the Container Format tab draws its rows from these lists, by the page's units, and not from its control.
    let margins = spec::CONTAINER_MARGIN_ITEMS_METRIC.iter().chain(spec::CONTAINER_MARGIN_ITEMS_US);
    places.extend(margins.map(|ctl| Place::Ribbon(ctl.id.to_owned())));
    // The menu of a click on no shape draws its rows from its own table and not from a tab: its Grid submenu has rows in the map.
    for ctl in spec::EMPTY_CANVAS_MENU {
        ctl.walk(&mut |ctl| places.push(Place::Ribbon(ctl.id.to_owned())));
    }
    places.extend(dialog_places().chain(other_places()));
    places.extend(command_specs().iter().map(|c| c.id).chain(UI_COMMANDS.iter().map(|c| c.id)).map(|id| Place::Command(id.to_owned())));
    places.iter().map(place_text).collect()
}

/// The most characters of a master's help entry the pane repeats.
const MASTER_HELP_CHARS: usize = 120;

impl DiacraftApp {
    /// `window.masterHelp`, the Help of a master's menu: the topic on stencils and masters, with a line above it for a master that names a help
    /// file of its own, which DiaCraft keeps and does not open.
    pub(crate) fn master_help_command(&mut self, p: &Map<String, Value>) -> Result<Value> {
        let bad = |msg: String| EngineError::BadParams { cmd: "window.masterHelp".to_owned(), msg };
        let text_of = |key: &str| match p.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(s)) => Ok(Some(s.as_str())),
            Some(_) => Err(bad(format!("`{key}` must be text"))),
        };
        let master = text_of("master")?.ok_or_else(|| bad("missing `master`".to_owned()))?;
        let missing = || bad(format!("no master `{}`", shown(master, 64)));
        // A search result of a bundled stencil that is closed: the master is in its file, which is read for the question and not opened.
        if let Some(id) = text_of("stencil")? {
            self.session.load_bundled(id)?;
        }
        let named = match text_of("stencil")?.and_then(|id| self.session().stencils().get(id)) {
            Some(opened) => {
                let entry = opened.find(master).ok_or_else(missing)?;
                opened.help_topic(entry, MASTER_HELP_CHARS).map_err(bad)?
            }
            None => {
                diacraft_engine::stencil::find_master(master).ok_or_else(missing)?;
                None
            }
        };
        self.help_open_places(&[Place::Window("shapes".to_owned())]);
        self.ui.help.master_help = named.map(|text| shown(&text, MASTER_HELP_CHARS));
        Ok(self.help_answer())
    }
}

/// Every page of the File view.
const BACKSTAGE_PAGES: [BackstagePage; 5] = [BackstagePage::Home, BackstagePage::New, BackstagePage::Open, BackstagePage::Info, BackstagePage::Print];
