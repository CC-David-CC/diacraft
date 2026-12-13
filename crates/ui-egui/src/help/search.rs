//! The title bar's search box (design §5): one box that finds the commands a person can run and leads into help.
//!
//! **The rows.** Before anything is typed, the five commands last run from search, newest first, then up to five recent drawings. With words typed, at most five
//! commands ([`diacraft_help::rank`] over [`super::candidates`]: every word the start of a word of the label, the place or a keyword), then **Search help for "words"**, then
//! the recent drawings whose names hold every word. A command that cannot run now is listed greyed with the engine's reason. Nothing of the drawing is listed.
//!
//! **Keys**. Alt+Q (Option+Command+F on a Mac) puts the keyboard in the box; Down and Up move through the rows; Enter runs the row reached, or with
//! none reached the first enabled command, or the help row; Escape closes the list and keeps the words, a second Escape empties the box and gives the keyboard back;
//! Tab moves the keyboard on to the next control in the window's order; F1 on a reached row opens its help topic. A menu row opens a list of its items at its side
//! (Right or Enter), a split button's row runs its own command unless the arrows reached it (owner ruling (a), 2026-12-08), and a gallery opens its tab
//! and drops there.
//!
//! **What it acts on**. Opening the box keeps the selection and a text edit that is open, with its characters selected: a text command run from the
//! box applies to them and the edit goes on.

use egui::{Context, EventFilter, Id, Key, Modifiers, Pos2, Rect};
use serde_json::{Map, Value, json};

use diacraft_engine::file_access::{Access, Refusal, ScopeHandle};
use diacraft_engine::prefs::recent::{folder_text, name_text};
use diacraft_engine::{EngineError, Result, shown};
use diacraft_help::fold::{Casing, cut_query};
use diacraft_help::nav::next_row;
use diacraft_help::rank::{Candidate as Ranked, rank};
use diacraft_help::tables::{MapTarget, Place};
use diacraft_help::{MAX_COMMAND_ROWS, MAX_DRAWING_ROWS, MAX_QUERY_CHARS};

mod view;

use super::candidates::{self, What};
use crate::app::DiacraftApp;
use crate::icons::{Base, Icon};
use crate::ribbon::controls::{ctl_enabled, reason_of};
use crate::ribbon::keytips::Target as KeyTarget;
use crate::ribbon::spec::{Body, Ctl, Kind};

/// The most commands the empty box lists, and the most the person's settings keep.
pub(crate) const MAX_RECENT_COMMANDS: usize = 5;
/// The longest id of a recent command that is read from the settings, in bytes.
const MAX_ID_BYTES: usize = 64;
/// The most characters of a drawing's folder a row holds.
const FOLDER_CHARS: usize = 160;
/// The line of an empty list with nothing recent (owner ruling (a), 2026-12-08).
pub(crate) const NOTHING_RECENT: &str = "Type to find a command or help";

/// How many frames a row waits to be drawn in its tab before the drop is given up.
const DROP_FRAMES: u32 = 3;

/// The text field's id, which the keys and the keyboard's returns ask for.
fn box_id() -> Id {
    Id::unique("title_search_box")
}

fn filter() -> EventFilter {
    // Tab is egui's: it moves the keyboard to the next control in the window's order.
    EventFilter { tab: false, horizontal_arrows: true, vertical_arrows: true, escape: true }
}

/// The kind of a row, as a program and a screen reader are told it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RowKind {
    Command,
    Menu,
    Help,
    Drawing,
}

impl RowKind {
    fn word(self) -> &'static str {
        match self {
            RowKind::Command => "command",
            RowKind::Menu => "menu",
            RowKind::Help => "help",
            RowKind::Drawing => "drawing",
        }
    }
}

/// What choosing a row does.
#[derive(Clone)]
enum RowTarget {
    /// A candidate, by its place in [`candidates::all`].
    Candidate(usize),
    /// Help's own search for these words.
    Help(String),
    Drawing(String),
}

#[derive(Clone)]
struct Row {
    kind: RowKind,
    label: String,
    place: String,
    id: String,
    enabled: bool,
    reason: Option<String>,
    about: Option<&'static str>,
    key: Option<String>,
    icon: Option<Icon>,
    target: RowTarget,
}

/// A menu's list open at the side: the control whose items it shows, and the item reached.
#[derive(Clone, Copy)]
struct Level {
    ctl: &'static Ctl,
    reached: Option<usize>,
}

/// How a row is chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum How {
    /// Enter with no row reached: the first enabled command, as the row's own button would.
    Default,
    /// Enter or Right on a row the arrows reached: a split button opens its list.
    Reached,
    /// A click on the row.
    Click,
    /// A click on the chevron of a menu row.
    Chevron,
    /// `window.search {run}`: as Enter on the row would, and with no native dialog.
    Program,
}

/// A gallery that waits to be dropped in its tab.
#[derive(Clone, Copy)]
struct DropWait {
    tab: &'static str,
    group: &'static str,
    ctl: &'static str,
    frames: u32,
}

/// What the window keeps of the box.
#[derive(Default)]
pub struct SearchState {
    text: String,
    /// The list is open.
    open: bool,
    /// The box had the keyboard when it was last drawn.
    focused: bool,
    /// The box takes the keyboard when it is next drawn.
    want_focus: bool,
    /// Collapsed or in a narrow window, the whole box shows over the title bar.
    expanded: bool,
    reached: Option<usize>,
    /// The row under the pointer when the list was last drawn: F1 opens its topic when the keys reached none.
    hovered: Option<usize>,
    side: Vec<Level>,
    /// What had the keyboard when the box took it.
    returns_to: Option<Id>,
    /// The window's context, for `window.search {run}`.
    ctx: Option<Context>,
    /// The commands run from search, in a window with no settings to keep them in.
    recent: Vec<String>,
    /// Where the box or its magnifier was last drawn: a press on it does not end a text edit.
    covers: Option<Rect>,
    /// Where the lists were last drawn.
    lists: Vec<Rect>,
    /// The candidates found for the words typed and the commands run last, so that they are ranked once, not once a frame.
    ranked: Option<(String, Vec<String>, Vec<usize>)>,
    drop: Option<DropWait>,
    /// Collapsed or narrow when last drawn.
    compact: bool,
}

fn bad(msg: impl Into<String>) -> EngineError {
    EngineError::BadParams { cmd: "window.search".to_owned(), msg: msg.into() }
}

/// The id moves to the front, and the oldest past the five goes. Copied from PhotoCraft's `push_recent` (see `docs/provenance.md`).
pub(crate) fn push_recent(list: &mut Vec<String>, id: &str, cap: usize) {
    list.retain(|x| x != id);
    list.insert(0, id.to_owned());
    list.truncate(cap);
}

/// A reason or a tip with its first letter a capital.
fn capital(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// A menu that opens a list at the side: not a gallery, a palette, a box or a list the window makes, which are dropped in their tab.
fn side_menu(ctl: &Ctl) -> bool {
    !drops(ctl) && matches!(ctl.kind, Kind::Menu | Kind::Split) && !ctl.items.is_empty()
}

/// A control whose rows only the ribbon can show: a gallery, a palette, a box with a list, a menu whose rows the window makes.
fn drops(ctl: &Ctl) -> bool {
    matches!(ctl.kind, Kind::Gallery | Kind::Combo) || ctl.palette.is_some() || ctl.body != Body::None
}

/// The rows of a menu, without its headings.
fn items(ctl: &'static Ctl) -> impl Iterator<Item = &'static Ctl> {
    ctl.items.iter().filter(|item| item.kind != Kind::Heading)
}

/// The commands a program cannot run from a row, since they ask a person for a file.
const ASKS_FOR_A_FILE: [&str; 4] = ["file.export", "orgchart.import", "window.insertPicture", "shapes.openStencil"];

impl DiacraftApp {
    /// The commands run from search, newest first, at most [`MAX_RECENT_COMMANDS`] and only ids the window knows.
    pub(crate) fn search_recent(&self) -> Vec<String> {
        let kept: &[String] = match self.prefs() {
            Some(profile) => &profile.get().interface.recent_search,
            None => &self.ui.search.recent,
        };
        let mut out: Vec<String> = Vec::new();
        for id in kept.iter().take(64) {
            if id.len() <= MAX_ID_BYTES && !out.contains(id) && candidates::find(id).is_some() {
                out.push(id.clone());
                if out.len() >= MAX_RECENT_COMMANDS {
                    break;
                }
            }
        }
        out
    }

    fn note_search_run(&mut self, id: &str) {
        let mut list = self.search_recent();
        push_recent(&mut list, id, MAX_RECENT_COMMANDS);
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.recent_search = list);
            }
            None => self.ui.search.recent = list,
        }
    }

    fn search_words(&self) -> &str {
        self.ui.search.text.trim()
    }

    /// The row of a candidate, as the window stands now.
    fn candidate_row(&mut self, ctx: Option<&Context>, index: usize) -> Option<Row> {
        let candidate = candidates::all().get(index)?;
        let os_key = |command: &str, args: &str| {
            let ctx = ctx?;
            crate::shortcuts::key_for(ctx.os(), self.in_browser(), command, args).map(|key| super::links::key_text(ctx, key))
        };
        let (kind, enabled, reason, key, icon, label) = match candidate.what {
            What::Control { ctl, .. } => {
                let kind = if drops(ctl) || side_menu(ctl) { RowKind::Menu } else { RowKind::Command };
                let enabled = ctl_enabled(self, ctl);
                let reason = if enabled { None } else { reason_of(self, ctl).map(|r| capital(&r)) };
                let key = ctl.command.and_then(|command| os_key(command, ctl.args));
                let label = if ctl.command == Some("format.paper") { self.paper_caption() } else { candidate.label };
                (kind, enabled, reason, key, Some(ctl.icon), label.to_owned())
            }
            What::Command(id) => {
                let verdict = self
                    .command_enabled(id)
                    .and_then(|()| if id == "file.save" && !self.can_save() { Err("there is nothing to save to".to_owned()) } else { Ok(()) });
                let reason = verdict.as_ref().err().map(|r| capital(r));
                (RowKind::Command, verdict.is_ok(), reason, os_key(id, ""), None, candidate.label.to_owned())
            }
        };
        Some(Row {
            kind,
            label,
            place: candidate.place.join(" \u{203a} "),
            id: candidate.id.to_owned(),
            enabled,
            reason,
            about: candidate.description,
            key,
            icon,
            target: RowTarget::Candidate(index),
        })
    }

    fn drawing_rows(&self, words: &str) -> Vec<Row> {
        let most = MAX_DRAWING_ROWS.min(usize::try_from(self.recent_count()).unwrap_or(0));
        let home = self.recent.home();
        crate::recent_menu::search_rows(&self.recent, words)
            .into_iter()
            .take(most)
            .map(|entry| Row {
                kind: RowKind::Drawing,
                label: shown(&name_text(&entry.path), FOLDER_CHARS),
                place: shown(&folder_text(&entry.path, home), FOLDER_CHARS),
                id: entry.path.clone(),
                enabled: true,
                reason: None,
                about: None,
                key: None,
                icon: Some(Icon::of(Base::Page)),
                target: RowTarget::Drawing(entry.path.clone()),
            })
            .collect()
    }

    /// The rows the box shows for what it holds.
    fn search_rows(&mut self, ctx: Option<&Context>) -> Vec<Row> {
        let words = self.search_words().to_owned();
        let recent = self.search_recent();
        let mut rows = Vec::new();
        if words.is_empty() {
            for id in &recent {
                if let Some((index, _)) = candidates::find(id)
                    && let Some(row) = self.candidate_row(ctx, index)
                {
                    rows.push(row);
                }
            }
        } else {
            let found = match &self.ui.search.ranked {
                Some((of, run, found)) if *of == words && *run == recent => found.clone(),
                _ => {
                    let found = ranked(&words, &recent);
                    self.ui.search.ranked = Some((words.clone(), recent.clone(), found.clone()));
                    found
                }
            };
            for index in found {
                if let Some(row) = self.candidate_row(ctx, index) {
                    rows.push(row);
                }
            }
            let words = cut_query(&words, MAX_QUERY_CHARS).to_owned();
            rows.push(Row {
                kind: RowKind::Help,
                label: format!("Search help for \"{words}\""),
                place: String::new(),
                id: "help".to_owned(),
                enabled: true,
                reason: None,
                about: None,
                key: None,
                icon: Some(Icon::of(Base::Help)),
                target: RowTarget::Help(words),
            });
        }
        rows.extend(self.drawing_rows(&words));
        rows
    }

    /// Whether a press at `at` is on the search box or its magnifier, which does not end a text edit.
    pub(crate) fn search_covers(&self, at: Pos2) -> bool {
        self.ui.search.covers.is_some_and(|r| r.contains(at)) || self.ui.search.lists.iter().any(|r| r.contains(at))
    }

    /// Whether the box can be used: the title bar is not reachable behind a dialog or in Presentation Mode.
    pub(crate) fn search_verdict(&self) -> std::result::Result<(), String> {
        if self.presenting() {
            Err("the drawing is being presented".to_owned())
        } else if self.is_modal_open() {
            Err("a dialog is open".to_owned())
        } else {
            Ok(())
        }
    }

    /// Puts the keyboard in the box and opens the list; what has it now gets it back when the box lets go.
    pub(crate) fn search_open(&mut self) {
        if !self.ui.search.focused {
            self.ui.search.returns_to = self.ui.search.ctx.as_ref().and_then(|ctx| ctx.memory(|m| m.focused())).filter(|id| *id != box_id());
        }
        self.ui.search.open = true;
        self.ui.search.want_focus = true;
        self.ui.search.expanded = true;
        self.ui.search.reached = None;
        self.ui.search.side.clear();
        self.ui.help.keys = false;
        if let Some(ctx) = &self.ui.search.ctx {
            ctx.request_repaint();
        }
    }

    /// Closes the list and empties the box, and gives the keyboard back to what had it.
    pub(crate) fn search_leave(&mut self) {
        // egui gathers the selection of a text field that has lost the keyboard into a caret: the characters selected in the text edit that is open are
        // selected again, for the edit to go on with them.
        if let (Some(ctx), Some(field), Some((from, to))) =
            (self.ui.search.ctx.clone(), self.text_box_field(), self.open_text_selection().and_then(|open| open.range))
        {
            let mut state = egui::text_edit::TextEditState::load(&ctx, field).unwrap_or_default();
            state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(from), egui::text::CCursor::new(to))));
            state.store(&ctx, field);
        }
        let search = &mut self.ui.search;
        search.open = false;
        search.text.clear();
        search.reached = None;
        search.hovered = None;
        search.side.clear();
        search.want_focus = false;
        search.expanded = false;
        search.focused = false;
        let back = search.returns_to.take();
        if let Some(ctx) = search.ctx.clone() {
            ctx.memory_mut(|m| {
                if m.focused() == Some(box_id()) {
                    m.surrender_focus(box_id());
                }
                if let Some(back) = back {
                    m.request_focus(back);
                }
            });
            ctx.request_repaint();
        }
    }

    fn has_box_focus(&self, ctx: &Context) -> bool {
        ctx.memory(|m| m.focused()) == Some(box_id())
    }

    /// The box's keys while it has the keyboard, before the shortcuts and the drawing's keys.
    pub(crate) fn run_search_keys(&mut self, ctx: &Context) {
        self.ui.search.ctx = Some(ctx.clone());
        if !self.has_box_focus(ctx) {
            return;
        }
        if self.is_modal_open() || self.keytips_showing() {
            self.ui.search.open = false;
            self.ui.search.side.clear();
            return;
        }
        let rows = if self.ui.search.open { self.search_rows(Some(ctx)) } else { Vec::new() };
        let take = |key: Key| ctx.input_mut(|i| crate::shortcuts::consume_exact(i, Modifiers::NONE, key));
        if take(Key::Escape) {
            if !self.ui.search.side.is_empty() {
                self.ui.search.side.pop();
            } else if self.ui.search.open {
                self.ui.search.open = false;
                self.ui.search.reached = None;
            } else {
                self.search_leave();
            }
            ctx.request_repaint();
            return;
        }
        if !self.ui.search.open {
            return;
        }
        if take(Key::ArrowDown) {
            self.search_move(&rows, true);
        }
        if take(Key::ArrowUp) {
            self.search_move(&rows, false);
        }
        if self.ui.search.reached.is_some() && take(Key::ArrowRight) {
            self.search_right(ctx, &rows);
        }
        if !self.ui.search.side.is_empty() && take(Key::ArrowLeft) {
            self.ui.search.side.pop();
        }
        let highlighted = self.ui.search.side.is_empty() && (self.ui.search.reached.is_some() || self.ui.search.hovered.is_some());
        if (highlighted || !self.ui.search.side.is_empty()) && take(Key::F1) {
            self.search_help_for(&rows);
        }
        if take(Key::Enter) {
            self.search_enter(ctx, &rows);
        }
    }

    /// Down or Up, in the side list that is open or in the rows.
    fn search_move(&mut self, rows: &[Row], down: bool) {
        if let Some(level) = self.ui.search.side.last_mut() {
            level.reached = next_row(level.reached, items(level.ctl).count(), down);
        } else {
            self.ui.search.reached = next_row(self.ui.search.reached, rows.len(), down);
        }
    }

    /// Right: the side list of the menu row reached, or of the item reached that is a menu itself.
    fn search_right(&mut self, ctx: &Context, rows: &[Row]) {
        if let Some(level) = self.ui.search.side.last().copied() {
            if let Some(item) = level.reached.and_then(|n| items(level.ctl).nth(n))
                && side_menu(item)
                && ctl_enabled(self, item)
            {
                self.ui.search.side.push(Level { ctl: item, reached: Some(0) });
            }
            return;
        }
        let Some(row) = self.ui.search.reached.and_then(|n| rows.get(n)) else { return };
        if row.enabled && row.kind == RowKind::Menu {
            self.activate(ctx, row.clone(), How::Reached);
        }
    }

    fn search_enter(&mut self, ctx: &Context, rows: &[Row]) {
        if let Some(level) = self.ui.search.side.last().copied() {
            if let Some(item) = level.reached.and_then(|n| items(level.ctl).nth(n)) {
                self.activate_item(ctx, item, How::Reached);
            }
            return;
        }
        let (row, how) = match self.ui.search.reached {
            Some(n) => (rows.get(n), How::Reached),
            None => {
                let first = rows.iter().find(|r| r.enabled && matches!(r.kind, RowKind::Command | RowKind::Menu));
                (first.or_else(|| rows.iter().find(|r| r.kind == RowKind::Help)), How::Default)
            }
        };
        if let Some(row) = row {
            self.activate(ctx, row.clone(), how);
        }
    }

    /// The candidate of the row, or of the item of a side list, that is highlighted.
    fn highlighted(&self, rows: &[Row]) -> Option<&'static candidates::Candidate> {
        if let Some(level) = self.ui.search.side.last() {
            let item = level.reached.and_then(|n| items(level.ctl).nth(n))?;
            return candidates::all().iter().find(|c| matches!(c.what, What::Control { ctl, .. } if std::ptr::eq(ctl, item)));
        }
        let row = self.ui.search.reached.or(self.ui.search.hovered).and_then(|n| rows.get(n))?;
        match row.target {
            RowTarget::Candidate(index) => candidates::all().get(index),
            _ => None,
        }
    }

    /// F1 on a highlighted row opens the topic of its place and leaves the list as it is; a row with no topic opens the help home.
    fn search_help_for(&mut self, rows: &[Row]) {
        let target = self.highlighted(rows).and_then(|c| {
            let map = diacraft_help::embedded().map();
            match c.what {
                What::Control { group, ctl, .. } => {
                    map.get(&Place::Ribbon(ctl.id.to_owned())).or_else(|| map.get(&Place::Group(group.id.to_owned())))
                }
                What::Command(id) => map.get(&Place::Command(id.to_owned())),
            }
        });
        let params = match target {
            Some(MapTarget::Topic { id, anchor }) => json!({"topic": id, "anchor": anchor}),
            _ => json!({}),
        };
        if let Err(e) = self.execute("window.help", &params) {
            self.set_notice(&e.to_string());
        }
    }

    fn activate(&mut self, ctx: &Context, row: Row, how: How) {
        if !row.enabled {
            return;
        }
        match row.target {
            RowTarget::Candidate(index) => {
                let Some(candidate) = candidates::all().get(index) else { return };
                match candidate.what {
                    What::Control { tab, group, ctl } => {
                        if drops(ctl) {
                            self.note_search_run(candidate.id);
                            self.search_leave();
                            self.search_drop(tab, group.id, ctl);
                        } else if side_menu(ctl) && (ctl.kind == Kind::Menu || matches!(how, How::Reached | How::Chevron)) {
                            self.open_side(ctl);
                        } else {
                            self.run_search_control(ctx, ctl, candidate.id, how);
                        }
                    }
                    What::Command(id) => self.run_search_command(ctx, id, how),
                }
            }
            RowTarget::Help(words) => {
                self.search_leave();
                if let Err(e) = self.execute("window.help", &json!({"search": words})) {
                    self.set_notice(&e.to_string());
                }
            }
            RowTarget::Drawing(path) => {
                self.search_leave();
                if how == How::Program {
                    self.opening.queued = Some((std::path::PathBuf::from(path), ScopeHandle::capture()));
                } else {
                    self.open_recent(ctx, &path);
                }
            }
        }
        ctx.request_repaint();
    }

    /// A menu row's items open at its side, the first reached.
    fn open_side(&mut self, ctl: &'static Ctl) {
        self.ui.search.side = vec![Level { ctl, reached: Some(0) }];
    }

    /// A row of a side list was chosen.
    fn activate_item(&mut self, ctx: &Context, item: &'static Ctl, how: How) {
        if !ctl_enabled(self, item) {
            return;
        }
        let found = candidates::all().iter().find(|c| matches!(c.what, What::Control { ctl, .. } if std::ptr::eq(ctl, item)));
        let id = found.map_or(item.id, |c| c.id);
        if drops(item) {
            let Some(What::Control { tab, group, ctl }) = found.map(|c| c.what) else { return };
            self.note_search_run(id);
            self.search_leave();
            self.search_drop(tab, group.id, ctl);
        } else if side_menu(item) && (item.kind == Kind::Menu || matches!(how, How::Reached | How::Chevron)) {
            self.ui.search.side.push(Level { ctl: item, reached: Some(0) });
        } else {
            self.run_search_control(ctx, item, id, how);
        }
        ctx.request_repaint();
    }

    /// Leaves the box, closes the File view for a command that changes what it hides, and presses the control as the ribbon does.
    fn run_search_control(&mut self, ctx: &Context, ctl: &'static Ctl, id: &str, how: How) {
        if how == How::Program && ctl.command.is_some_and(|c| ASKS_FOR_A_FILE.contains(&c)) {
            self.set_notice("That row asks for a file: run its command with a path.");
            return;
        }
        self.note_search_run(id);
        self.search_leave();
        if ctl.command.is_some_and(|c| !c.starts_with("file.")) {
            self.ui.backstage = None;
        }
        self.run_ribbon_command(ctx, ctl);
    }

    fn run_search_command(&mut self, ctx: &Context, id: &'static str, how: How) {
        let program = how == How::Program;
        if program && ASKS_FOR_A_FILE.contains(&id) {
            return;
        }
        self.note_search_run(id);
        self.search_leave();
        if !id.starts_with("file.") && id != "window.openView" {
            self.ui.backstage = None;
        }
        match id {
            "file.new" => self.ask_then(ctx, crate::save::Then::New),
            // A program's run asks no dialog: the engine says what it needs.
            "file.save" | "file.save_as" if program => {
                if let Err(e) = self.execute(id, &json!({})) {
                    self.set_notice(&e.to_string());
                }
            }
            "file.save" => self.save(ctx),
            "file.save_as" => self.save_as(ctx),
            "file.print" => self.open_print_view(),
            "window.openView" if self.browser_files() => self.pick_and_open(ctx),
            _ => {
                if let Err(e) = self.execute(id, &json!({})) {
                    self.set_notice(&e.to_string());
                }
            }
        }
    }

    /// A gallery, or a menu the window makes, opens its tab and drops there: the ribbon's own KeyTips press it, once it is drawn.
    fn search_drop(&mut self, tab: &'static crate::ribbon::spec::Tab, group: &'static str, ctl: &'static Ctl) {
        if !crate::ribbon::spec::visible_tabs(self.tab_context()).iter().any(|t| t.id == tab.id) {
            self.set_notice(&format!("{} is on the {} tab, which is not showing now.", ctl.label, tab.label));
            return;
        }
        if let Err(e) = self.execute("window.tab", &json!({"tab": tab.label})) {
            self.set_notice(&e.to_string());
            return;
        }
        self.ui.search.drop = Some(DropWait { tab: tab.label, group, ctl: ctl.id, frames: 0 });
    }

    /// Presses the control that waits to be dropped, once its tab has been drawn (a folded group's card first). Called before the ribbon is drawn.
    pub(crate) fn search_advance_drop(&mut self, ctx: &Context) {
        let Some(mut wait) = self.ui.search.drop else { return };
        wait.frames += 1;
        ctx.request_repaint();
        // One frame for the tab to be drawn, so that the folded groups are known.
        if wait.frames == 1 {
            self.ui.search.drop = Some(wait);
            return;
        }
        let folded = self.keytips_folded(wait.group);
        if folded && self.open_fold_card(ctx).is_none() {
            self.keytips_ask(KeyTarget::Fold { tab: wait.tab, group: wait.group });
        } else {
            self.keytips_ask(KeyTarget::Control { tab: wait.tab, id: wait.ctl });
            self.ui.search.drop = None;
            return;
        }
        self.ui.search.drop = (wait.frames < DROP_FRAMES + 1).then_some(wait);
    }

    /// `window.search` (design §5.7): fills the box and opens the list, runs a row as Enter would, or closes it. Its answer lists the rows as the box shows them,
    /// the recent drawings outside the folders a control channel may read left out.
    pub(crate) fn search_command(&mut self, p: &Map<String, Value>) -> Result<Value> {
        let query = match p.get("query") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) => Some(cut_query(s, MAX_QUERY_CHARS).to_owned()),
            Some(_) => return Err(bad("`query` must be text")),
        };
        let run = match p.get("run") {
            None | Some(Value::Null) => None,
            Some(v) => Some(v.as_u64().and_then(|n| usize::try_from(n).ok()).ok_or_else(|| bad("`run` must be the number of a row, from 0"))?),
        };
        let close = match p.get("close") {
            None | Some(Value::Null) => false,
            Some(Value::Bool(b)) => *b,
            Some(_) => return Err(bad("`close` must be true or false")),
        };
        if close {
            self.search_leave();
            return Ok(json!({"open": false, "query": "", "reached": Value::Null, "rows": []}));
        }
        if let Some(query) = query {
            self.ui.search.text = query;
        }
        if run.is_none() || !self.ui.search.open {
            let reached = self.ui.search.reached;
            self.search_open();
            self.ui.search.reached = reached;
        }
        let ctx = self.ui.search.ctx.clone();
        let all = self.search_rows(ctx.as_ref());
        let rows = self.readable(all);
        let Some(n) = run else { return Ok(self.search_answer(&rows)) };
        let Some(row) = rows.get(n).cloned() else { return Err(bad(format!("there is no row {n}: the list has {}", rows.len()))) };
        if !row.enabled {
            let reason = row.reason.unwrap_or_else(|| "it cannot run now".to_owned());
            return Err(EngineError::Disabled { cmd: "window.search".to_owned(), reason });
        }
        let Some(ctx) = ctx else { return Err(bad("the window has drawn no frame yet")) };
        let answer = self.search_answer(&rows);
        self.activate(&ctx, row, How::Program);
        Ok(answer)
    }

    /// The rows without the drawings a control channel with read roots may not see: a file that is gone is judged by its name.
    fn readable(&self, rows: Vec<Row>) -> Vec<Row> {
        let Some(roots) = diacraft_engine::file_access::current() else { return rows };
        rows.into_iter()
            .filter(|row| match &row.target {
                RowTarget::Drawing(path) => {
                    matches!(roots.check(std::path::Path::new(path), Access::Read), Ok(_) | Err(Refusal::Unresolved(_)))
                }
                _ => true,
            })
            .collect()
    }

    fn search_answer(&self, rows: &[Row]) -> Value {
        let rows: Vec<Value> = rows
            .iter()
            .map(|r| {
                json!({
                    "kind": r.kind.word(),
                    "label": r.label,
                    "place": r.place,
                    "id": r.id,
                    "enabled": r.enabled,
                    "reason": r.reason,
                    "key": r.key,
                })
            })
            .collect();
        json!({"open": self.ui.search.open, "query": self.ui.search.text, "reached": self.ui.search.reached, "rows": rows})
    }

    /// What the window state says of the box: no row, since a row may name a person's file.
    pub(crate) fn search_state(&self) -> Value {
        let search = &self.ui.search;
        json!({
            "open": search.open,
            "query": search.text,
            "focused": search.focused,
            "reached": search.reached,
            "side": search.side.len(),
            "compact": search.compact,
        })
    }
}

/// The candidates that match `words`, best first: at most the rows of the list.
fn ranked(words: &str, recent: &[String]) -> Vec<usize> {
    let all = candidates::all();
    let ranked: Vec<Ranked<'_>> = all
        .iter()
        .enumerate()
        .map(|(n, c)| Ranked {
            label: c.label,
            place: &c.place,
            keywords: &c.keywords,
            english: None,
            order: u32::try_from(n).unwrap_or(u32::MAX),
            recent: recent.iter().position(|id| id == c.id).and_then(|p| u32::try_from(p).ok()),
        })
        .collect();
    rank(words, &ranked, Casing::Standard, MAX_COMMAND_ROWS).into_iter().map(|hit| hit.index).collect()
}

#[cfg(kani)]
mod kani_proofs {
    //! The list of recent searches.
    //!
    //! **Not proved here:** a list of symbolic ids (picked by symbolic numbers, kept apart by `contains` on bytes) ran out of 20 GB even at a cap of two; one
    //! concrete list per harness instead, with the id searched for symbolic.
    use super::*;

    /// The ids searched for.
    const IDS: [&str; 4] = ["a", "b", "c", "d"];

    /// `push_recent` of **every** one of four ids on the list `$kept` (newest first), at the cap `$cap`: the id is first, the list holds no id twice and no more
    /// than the cap, and the others keep their order.
    macro_rules! recent {
        ($name:ident, [$($kept:literal),*], $cap:literal) => {
            #[kani::proof]
            #[kani::unwind(6)]
            fn $name() {
                let kept: &[&str] = &[$($kept),*];
                let mut list: Vec<String> = kept.iter().map(|id| (*id).to_owned()).collect();
                let at: usize = kani::any();
                kani::assume(at < IDS.len());
                let id = IDS[at];
                push_recent(&mut list, id, $cap);
                let others = || kept.iter().filter(|other| **other != id);
                assert!(list.len() == (others().count() + 1).min($cap));
                assert!(list[0] == id);
                assert!(list.iter().enumerate().all(|(i, x)| !list[..i].contains(x)));
                assert!(list[1..].iter().zip(others()).all(|(listed, other)| listed == other));
                kani::cover!(kept.contains(&id), "an id searched for again");
                kani::cover!(!kept.contains(&id), "a new id");
            }
        };
    }

    recent!(a_recent_search_on_a_full_list_of_three_comes_first_once_and_the_oldest_goes, ["c", "b", "a"], 3);
    recent!(a_recent_search_on_a_full_list_of_two_comes_first_once_and_the_oldest_goes, ["b", "a"], 2);
    recent!(a_recent_search_on_a_list_of_one_comes_first_once, ["a"], 3);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_recent_list_moves_an_id_to_the_front_and_keeps_five() {
        let mut list = Vec::new();
        for id in ["a", "b", "c", "d", "e", "f"] {
            push_recent(&mut list, id, MAX_RECENT_COMMANDS);
        }
        assert_eq!(list, ["f", "e", "d", "c", "b"]);
        push_recent(&mut list, "d", MAX_RECENT_COMMANDS);
        assert_eq!(list, ["d", "f", "e", "c", "b"], "no duplicate, the new one first");
    }

    #[test]
    fn a_reason_starts_with_a_capital() {
        assert_eq!(capital("nothing is selected"), "Nothing is selected");
        assert_eq!(capital(""), "");
    }
}
