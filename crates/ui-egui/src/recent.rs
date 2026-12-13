//! The list of recent drawings in the window: what the person opens and saves goes to the top of the list, Home's Recent and
//! Favorites tabs and the Open page's Drawings and Favorites tabs show it (`backstage.rs`, `open_page.rs`), a click or Enter on a row opens its drawing, and `window.recent`
//! is how a program reads it.
//!
//! **The store** is `diacraft_engine::prefs::RecentStore` (`crates/prefs/src/recent.rs`): `recent.toml` in the platform's folder for state, the owner's ruling of
//! 2026-11-29. The desktop app opens it from the environment (`RecentStore::open_from_env`); the browser version and a window a test makes without one keep no list
//! ([`RecentStore::off`]), and the browser version says so on Home.
//!
//! **What is recorded** (DiaCraft until RQ2 answers): what the person does in the window, a drawing opened from the Open dialog, from Browse, from a row
//! or given at the start, and a save or a Save As, of a drawing that has a file (a template made into a new drawing, an import that has no file and a stencil are not). An
//! open or a save through the control channel, or the window's input that a program hands it, is never recorded, so that a script or a test never fills a person's list.
//!
//! **A row** (DiaCraft until RQ1 answers): the file's name with its extension, its folder (`~` for the home folder on Linux and macOS), and the time it was last opened
//! (`14:05` today, `Yesterday`, else the date), in the machine's time zone (the owner's ruling of 2026-11-29; the one place is [`DiacraftApp::time_zone`]). Showing the list reads no
//! drawing's file: a row is what was recorded. A click or Enter opens it through the question about unsaved changes (`ask_then`) and the window's open
//! (`open_path`), and the row of the drawing on view only closes the File view. Up and Down move between rows (egui's own focus), Home and End go to the first
//! and the last. Every row calls `recent_row_menu` (`recent_menu.rs`), where attaches the row's menu.
//!
//! **Private**: no path of the list is written to a log line, a notice about another file, a drawing or an export. `window.state` carries the number of entries
//! (`recentCount`) and no path; `window.recent list` answers paths, and through the control channel only those inside the automation read roots.

use std::path::Path;

use diacraft_engine::file_access::Access;
use diacraft_engine::prefs::RecentStore;
use diacraft_engine::prefs::recent::{RecentEntry, folder_text, name_text, same_path, when_text};
use diacraft_engine::{EngineError, Result, shown};
use egui::text::{LayoutJob, TextWrapping};
use egui::{Color32, CornerRadius, FontId, Key, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::icons::{self, Base, Icon};
use crate::recent_menu::RowList;
use crate::theme::{self, Tokens, size};
use crate::widgets;

/// How many rows Home shows before its More drawings link (DiaCraft until RQ6 answers).
pub const HOME_ROWS: usize = 10;

/// A row's height and its widest.
const ROW_H: f32 = 48.0;
const ROW_MAX_W: f32 = 720.0;

/// The words of an empty Recent tab (today's words).
pub const NO_RECENT: &str = "No recent drawings yet.";

/// The words of an empty Favorites tab.
pub const NO_FAVORITES: &str = "No favourites yet. Right-click a recent drawing to add it.";

/// What the browser version's Home says in place of the list (the owner's ruling of 2026-11-29).
pub const BROWSER_WORDS: &str = "The browser version keeps no list of recent drawings.";

/// The most characters of a name or a folder a message holds.
const WORDS_CHARS: usize = 120;

/// The most characters of a row's full path its tooltip holds (a path is at most 4,096 bytes).
const TOOLTIP_CHARS: usize = 4_096;

/// One row as it is drawn: what the store keeps, and its three texts.
pub(crate) struct Row {
    pub path: String,
    pub name: String,
    pub folder: String,
    pub when: String,
}

impl Row {
    /// The row's accessible name: its three parts in that order.
    fn label(&self) -> String {
        format!("{}, {}, {}", self.name, self.folder, self.when)
    }
}

/// Which tab of a list is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum ListTab {
    #[default]
    Recent,
    Favorites,
}

/// `text` on one line cut to `room` points with an ellipsis.
fn one_line(ui: &Ui, text: &str, font: FontId, colour: Color32, room: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), font, colour);
    job.wrap = TextWrapping::truncate_at_width(room.max(1.0));
    ui.fonts_mut(|f| f.layout_job(job))
}

impl DiacraftApp {
    /// Gives the window its list of recent drawings: the desktop app opens it from the environment; without one the window keeps no list.
    #[must_use]
    pub fn with_recent(mut self, recent: RecentStore) -> DiacraftApp {
        self.recent = recent;
        self
    }

    /// The window's list of recent drawings.
    pub fn recent(&self) -> &RecentStore {
        &self.recent
    }

    /// The window's list of recent drawings, to change.
    pub fn recent_mut(&mut self) -> &mut RecentStore {
        &mut self.recent
    }

    /// The time zone a row's time is told in: **the one place it is decided** (the owner's ruling of 2026-11-29: local time, stored times stay UTC). The machine's,
    /// unless the store was given one (a test pins one, `RecentStore::with_zone`).
    pub(crate) fn time_zone(&self) -> diacraft_engine::prefs::recent::TimeZone {
        self.recent.zone()
    }

    /// Whether the window is the browser version's, whose files come through the page (its file host) and which keeps no list and has no Open page: in a page
    /// of a browser, or with the browser's file host.
    pub(crate) fn browser_files(&self) -> bool {
        self.in_browser() || self.has_file_host()
    }

    /// Whether `window.openView` can run: not in the browser version, which has no Open page; there Ctrl+O is the page's own chooser, which a program's call
    /// does not open.
    pub(crate) fn open_view_enabled(&self) -> std::result::Result<(), String> {
        if self.browser_files() { Err("the browser version has no Open page: Open is the browser's own file chooser".to_owned()) } else { Ok(()) }
    }

    /// Whether what the window does now is the person's: not a request of the control channel, nor input a program handed it.
    pub(crate) fn person_acts(&self) -> bool {
        !self.in_control_request && !self.synthetic_frame
    }

    /// Puts the drawing at `path` at the top of the list, if the person did this and the drawing has a file that is not a stencil. A path the list cannot
    /// keep (not text, too long) is left out in silence: the file stays openable from the dialog, and no log line names it.
    pub(crate) fn record_recent(&mut self, path: &Path) {
        if !self.person_acts() || self.session.path().is_none() || self.session.source().is_some_and(|f| f.is_stencil()) {
            return;
        }
        // `Off` (no list in this run) and a path the list cannot keep are no faults: nothing to tell anyone.
        let _ = self.recent.add(path);
    }

    /// The rows of `tab`, newest first, at most `most`: what the store holds, never a file looked at.
    pub(crate) fn recent_rows(&self, tab: ListTab, most: usize) -> Vec<Row> {
        let now = self.recent.now();
        let zone = self.time_zone();
        let home = self.recent.home();
        let row = |e: &RecentEntry| Row {
            path: e.path.clone(),
            name: shown(&name_text(&e.path), WORDS_CHARS),
            folder: shown(&folder_text(&e.path, home), WORDS_CHARS * 4),
            when: when_text(e.at, now, &zone),
        };
        match tab {
            // The Options number caps the recent rows of both views, and never the favourites.
            ListTab::Recent => self.recent.recent().take(most.min(usize::try_from(self.recent_count()).unwrap_or(0))).map(row).collect(),
            ListTab::Favorites => self.recent.favorites().take(most).map(row).collect(),
        }
    }

    /// The words of a recent drawing whose file is not there: its name and its folder.
    pub(crate) fn gone_words(&self, path: &Path) -> String {
        let text = path.to_string_lossy();
        let name = shown(&name_text(&text), WORDS_CHARS);
        let folder = shown(&folder_text(&text, self.recent.home()), WORDS_CHARS * 4);
        format!("{name} could not be opened: it is no longer in {folder}. It may have been moved, renamed or deleted.")
    }

    /// A click or Enter on a row: the drawing on view only closes the File view; any other is opened after the question about unsaved changes.
    pub(crate) fn open_recent(&mut self, ctx: &egui::Context, path: &str) {
        let on_view = self.session.path().and_then(Path::to_str).is_some_and(|own| same_path(own, path, diacraft_engine::prefs::recent::FOLD_CASE));
        if on_view {
            self.ui.backstage = None;
            return;
        }
        self.ask_then(ctx, crate::save::Then::OpenRecent(std::path::PathBuf::from(path)));
    }

    /// Opens the File view on its Open page with Recent chosen and the first row focused (`window.openView`, Ctrl+O).
    pub(crate) fn show_open_page(&mut self) {
        self.ui.new_page.close_detail();
        self.ui.backstage = Some(crate::state::BackstagePage::Open);
        self.ui.open_place = crate::state::OpenPlace::Recent;
        self.ui.recent_focus_first = true;
    }

    /// Reads the list again the first time the File view draws after it opened, so that what another window added shows.
    pub(crate) fn read_recent_for_file_view(&mut self) {
        if !self.ui.recent_read {
            self.ui.recent_read = true;
            self.recent.reload();
        }
    }

    /// A tab strip of a list: `tabs` and their words (Home's Recent and Favorites, the Open page's Drawings); `prefix` names the elements. Gives the tab chosen.
    pub(crate) fn list_tabs(&mut self, ui: &mut Ui, t: &Tokens, prefix: &str, tabs: &[(ListTab, &str)], chosen: ListTab) -> ListTab {
        let mut now = chosen;
        ui.horizontal(|ui| {
            for &(tab, name) in tabs {
                let galley = one_line(ui, name, theme::font(size::TAB + 0.5), t.text, 200.0);
                let (r, resp) = ui.allocate_exact_size(vec2(galley.size().x + 20.0, 30.0), Sense::click());
                widgets::name_toggle(&resp, true, tab == chosen, name);
                if resp.hovered() || resp.has_focus() {
                    ui.painter().rect_filled(r, CornerRadius::same(4), t.hover);
                }
                let colour = if tab == chosen { t.text } else { t.text_dim };
                let galley = one_line(ui, name, theme::font(size::TAB + 0.5), colour, 200.0);
                ui.painter().galley(pos2(r.left() + 10.0, r.center().y - galley.size().y / 2.0), galley, colour);
                if tab == chosen {
                    ui.painter().hline(r.x_range().shrink(6.0), r.bottom() - 1.5, Stroke::new(3.0, t.accent));
                }
                let element = format!("{prefix}.tab.{name}");
                self.keytips_row(&element, resp.id, true);
                self.note(element, r, true);
                if resp.menu_tip(name).clicked() {
                    now = tab;
                }
            }
        });
        now
    }

    /// Draws `rows` one under another, each a drawing that opens on a click or Enter, with the row menu's hook. `prefix` names the elements (`{prefix}.row.{n}`); with `focus_first`
    /// the first row takes the keyboard focus. Home and End move the focus to the first and the last row.
    pub(crate) fn recent_list(&mut self, ui: &mut Ui, t: &Tokens, rows: &[Row], prefix: &str, list: RowList, focus_first: bool) {
        let width = ui.available_width().clamp(0.0, ROW_MAX_W);
        let mut ids = Vec::with_capacity(rows.len());
        let mut opened: Option<String> = None;
        for (n, row) in rows.iter().enumerate() {
            let (r, _) = ui.allocate_exact_size(vec2(width, ROW_H), Sense::hover());
            let id = ui.scope_id().with((prefix, n));
            let resp = ui.interact(r, id, Sense::click());
            ids.push(id);
            let label = row.label();
            widgets::name_button(&resp, true, &label);
            if n == 0 && focus_first {
                resp.request_focus();
            }
            if resp.gained_focus() {
                resp.scroll_to_me(None);
            }
            self.paint_row(ui, t, r, row, &resp);
            let element = format!("{prefix}.row.{n}");
            self.keytips_row(&element, id, true);
            self.note(element, r, true);
            let resp = resp.menu_tip(shown(&row.path, TOOLTIP_CHARS));
            if resp.clicked() {
                opened = Some(row.path.clone());
            }
            self.recent_row_menu(&resp, &row.path, list);
        }
        // Home and End: the first and the last row, from any row that has the focus.
        let focused = ui.memory(|m| m.focused());
        if let (Some(first), Some(last)) = (ids.first().copied(), ids.last().copied())
            && focused.is_some_and(|f| ids.contains(&f))
        {
            let (home, end) = ui.input_mut(|i| (i.consume_key(egui::Modifiers::NONE, Key::Home), i.consume_key(egui::Modifiers::NONE, Key::End)));
            if home {
                ui.memory_mut(|m| m.request_focus(first));
            } else if end {
                ui.memory_mut(|m| m.request_focus(last));
            }
        }
        if let Some(path) = opened {
            let ctx = ui.ctx().clone();
            self.open_recent(&ctx, &path);
        }
    }

    fn paint_row(&self, ui: &Ui, t: &Tokens, r: Rect, row: &Row, resp: &egui::Response) {
        let painter = ui.painter_at(r);
        if resp.hovered() || resp.has_focus() {
            painter.rect_filled(r, CornerRadius::same(4), t.hover);
        }
        if resp.has_focus() {
            painter.rect_stroke(r.shrink(1.0), CornerRadius::same(4), Stroke::new(1.5, t.accent), StrokeKind::Inside);
        }
        icons::paint(&painter, Rect::from_center_size(pos2(r.left() + 22.0, r.center().y), vec2(24.0, 24.0)), Icon::of(Base::Page), t, true);
        let when = one_line(ui, &row.when, theme::font(size::LABEL), t.text_dim, 120.0);
        let when_w = when.size().x;
        let text_left = r.left() + 44.0;
        let room = (r.right() - 16.0 - when_w - 16.0 - text_left).max(40.0);
        let name = one_line(ui, &row.name, theme::font(size::LABEL + 1.5), t.text, room);
        let folder = one_line(ui, &row.folder, theme::font(size::LABEL), t.text_dim, room);
        painter.galley(pos2(text_left, r.top() + 6.0), name, t.text);
        painter.galley(pos2(text_left, r.top() + 26.0), folder, t.text_dim);
        painter.galley(pos2(r.right() - 12.0 - when_w, r.center().y - when.size().y / 2.0), when, t.text_dim);
    }

    /// Words in place of an empty list.
    pub(crate) fn list_words(&mut self, ui: &mut Ui, t: &Tokens, words: &str, name: &str) {
        let resp = ui.add(egui::Label::new(egui::RichText::new(words).font(theme::font(size::LABEL + 1.0)).color(t.text_disabled)).wrap());
        self.note(name.to_owned(), resp.rect, false);
    }

    /// Home's Open section: its Recent and Favorites tabs, at most [`HOME_ROWS`] rows, and More drawings, which leads to the Open page. In the browser version, the
    /// words that it keeps no list, and no tab but Recent.
    pub(crate) fn home_recent(&mut self, ui: &mut Ui, t: &Tokens) {
        ui.label(egui::RichText::new("Open").font(theme::font(size::TAB + 1.0)).color(t.text_dim));
        ui.add_space(4.0);
        if self.browser_files() {
            let label = ui.add(egui::Label::new(egui::RichText::new("Recent").font(theme::font(size::TAB + 0.5)).color(t.text)));
            self.note("home.recent.tab.Recent", label.rect, false);
            ui.add_space(6.0);
            self.list_words(ui, t, BROWSER_WORDS, "home.recent.browser");
            return;
        }
        self.read_recent_for_file_view();
        let tab = self.list_tabs(ui, t, "home.recent", &[(ListTab::Recent, "Recent"), (ListTab::Favorites, "Favorites")], self.ui.home_tab);
        self.ui.home_tab = tab;
        ui.add_space(6.0);
        let rows = self.recent_rows(tab, HOME_ROWS);
        let (list, prefix) = match tab {
            ListTab::Recent => (RowList::HomeRecent, "home.recent"),
            ListTab::Favorites => (RowList::HomeFavorites, "home.favorites"),
        };
        if rows.is_empty() {
            // With the Options number at 0 the Recent tab says the list is turned off.
            let words = match tab {
                ListTab::Recent if self.recent_count() == 0 => crate::recent_menu::RECENT_OFF,
                ListTab::Recent => NO_RECENT,
                ListTab::Favorites => NO_FAVORITES,
            };
            self.list_words(ui, t, words, &format!("{prefix}.empty"));
            if words == NO_RECENT {
                // An empty list of recent drawings has the empty-start illustration under its words (0.2.5's Home).
                self.illustration(ui, crate::Asset::EmptyStart, 96.0, t);
            }
        } else {
            self.recent_list(ui, t, &rows, prefix, list, false);
        }
        ui.add_space(8.0);
        let more = ui.add(egui::Button::new(egui::RichText::new("More drawings").font(theme::font(size::LABEL + 1.0)).color(t.accent)).frame(false));
        widgets::name_button(&more, true, "More drawings");
        self.note("home.recent.more", more.rect, true);
        if more.menu_tip("All the recent drawings, on the Open page").clicked() {
            self.ui.new_page.close_detail();
            self.ui.backstage = Some(crate::state::BackstagePage::Open);
            self.ui.open_place = crate::state::OpenPlace::Recent;
        }
    }

    /// `window.recent`: `list`, `open` and `remove`.
    pub(crate) fn recent_command(&mut self, p: &Map<String, Value>) -> Result<Value> {
        const ID: &str = "window.recent";
        let bad = |msg: String| EngineError::BadParams { cmd: ID.to_owned(), msg };
        let action = match p.get("action") {
            Some(Value::String(a)) => a.as_str(),
            Some(_) => return Err(bad("`action` must be text: list, open or remove".to_owned())),
            None => return Err(bad("missing `action`: list, open or remove".to_owned())),
        };
        let path = match p.get("path") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) => Some(s.clone()),
            Some(_) => return Err(bad("`path` must be text".to_owned())),
        };
        let need_path = || path.clone().ok_or_else(|| bad(format!("`{action}` needs `path`, the drawing's path as the list keeps it")));
        // Through the control channel with read roots, a program reaches only the entries inside them, for every action: it neither reads, nor opens, nor
        // removes, nor counts one outside them. A file that is gone is judged by its name.
        let roots = diacraft_engine::file_access::current();
        let inside = |path: &str| {
            roots
                .as_ref()
                .is_none_or(|r| matches!(r.check(Path::new(path), Access::Read), Ok(_) | Err(diacraft_engine::file_access::Refusal::Unresolved(_))))
        };
        let outside = || EngineError::Disabled {
            cmd: ID.to_owned(),
            reason: "the path is outside the folders this control channel may read (--automation-read-root)".to_owned(),
        };
        match action {
            "list" => {
                let drawings: Vec<Value> = self
                    .recent
                    .recent()
                    .filter(|e| inside(&e.path))
                    .map(|e| json!({"path": e.path, "name": name_text(&e.path), "at": e.at.to_string(), "favorite": e.favorite}))
                    .collect();
                Ok(json!({"count": drawings.len(), "drawings": drawings, "kept": self.recent.is_on()}))
            }
            "open" => {
                let path = need_path()?;
                if let Some(roots) = &roots {
                    roots
                        .check(Path::new(&path), Access::Read)
                        .map_err(|why| EngineError::Disabled { cmd: ID.to_owned(), reason: why.words().to_owned() })?;
                }
                self.opening.queued = Some((std::path::PathBuf::from(path), diacraft_engine::file_access::ScopeHandle::capture()));
                Ok(self.window_state())
            }
            "remove" => {
                let path = need_path()?;
                if !inside(&path) {
                    return Err(outside());
                }
                let removed = self.recent.remove(&path).map_err(|e| EngineError::Disabled { cmd: ID.to_owned(), reason: e.to_string() })?;
                // The message of a drawing that is gone goes with its row.
                if self.opening.banner_recent.as_ref().is_some_and(|(_, p)| same_path(p, &path, diacraft_engine::prefs::recent::FOLD_CASE)) {
                    self.opening.banner = None;
                    self.opening.banner_recent = None;
                }
                let count = self.recent.recent().filter(|e| inside(&e.path)).count();
                Ok(json!({"removed": removed, "count": count}))
            }
            other => Err(bad(format!("`action` must be list, open or remove, not `{}`", shown(other, 32)))),
        }
    }

    /// The Open page's This PC place (ours until the place is observed): the words and Browse.
    pub(crate) fn this_pc(&mut self, ui: &mut Ui, t: &Tokens) {
        ui.label(egui::RichText::new("This PC").font(theme::font(size::TAB + 1.0)).color(t.text));
        ui.add_space(6.0);
        self.list_words(ui, t, "Open a drawing from a folder on this computer with the Open dialog.", "open.thisPc.words");
        ui.add_space(10.0);
        self.browse_button(ui, t);
    }

    /// The Browse button: the system's Open dialog, as `file.open` has it (Ctrl+F12).
    pub(crate) fn browse_button(&mut self, ui: &mut Ui, t: &Tokens) {
        let enabled = self.can_pick_file();
        let button = egui::Button::new(egui::RichText::new("Browse").font(theme::font(size::LABEL + 1.0)))
            .fill(t.accent_soft)
            .stroke(Stroke::new(1.0, t.accent));
        let resp = ui.add_enabled(enabled, button.min_size(vec2(110.0, 30.0)));
        widgets::name_button(&resp, enabled, "Browse");
        self.note("open.browse", resp.rect, enabled);
        if resp.menu_tip(widgets::tip("Browse for a drawing with the Open dialog (Ctrl+F12)", enabled)).clicked() {
            let ctx = ui.ctx().clone();
            self.pick_and_open(&ctx);
        }
    }
}
