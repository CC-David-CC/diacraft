//! Refresh in the window: **Refresh All** and its menu, the question before a file is read, the **Refresh
//! Data** box, the refresh by the clock and the refresh in the browser. The Configure Refresh box is `configure_refresh.rs` and the pane that
//! lists the conflicts of a refresh is `refresh_conflicts.rs`. Every read and every change is an engine command (`data.refresh`, `data.refresh_status`, `data.view`): the window asks,
//! shows what they answer, and keeps nothing of the data.
//!
//! **Refresh All** (`window.refreshAll`) refreshes every data set the Refresh Data list holds, in the order of the tabs. **Refresh Data...** (`window.refreshData`) opens the box: a list of the
//! data sets with the time each was last refreshed and how its last refresh went (**Completed**, **Unable to connect**), **Refresh** for the ones selected (greyed until one is; Ctrl and a
//! press select several), **Refresh All**, **Stop** (greyed: a refresh is done when the press returns), **Configure...** (greyed until a data set is selected), **Show this dialog box on file
//! open**, **Close** and **Help**. A press on the heading Data Source sets the order of a refresh: the order of the tabs, then by name, then by name backwards.
//!
//! **The question**: a file the person did not pick in this session is read only with their yes, which the engine remembers by the file's path. Before a refresh the window asks `data.refresh_status`
//! which files are not yet trusted, and asks about each in turn, "Refresh reads <path>. Read it?", **Read** or **Cancel** (the owner's words). A **Cancel** reads nothing of that data set and the box
//! says Canceled. No question comes for a file the person picked. The refresh by the clock never asks: a data set whose file is not yet trusted waits for a refresh the person makes.
//!
//! **A data set that cannot be read** (its file is gone, or the key column is no longer in it) gets a box of its own after a refresh the person made: **Skip Refresh** goes on, **Stop All** and **More
//! Info** are greyed. The data set changes nothing and the refresh adds no undo step for it.
//!
//! **By the clock** the window asks `data.refresh_status` every [`CHECK_EVERY`] seconds of its own clock while some data set has an interval, when no box is open and no text is
//! being edited, and refreshes each data set that is due and trusted, one undo step each. **In the browser** a path cannot be read: Refresh opens the browser's file chooser for each
//! data set in turn and reads the file chosen (`data.refresh {bytes}`); the refresh by the clock and Show this dialog box on file open are off there.
//!
//! **Autolink After Refresh** is a check item on the menu (`window.autolinkAfterRefresh`) that the window keeps for the drawing on view: ticked, each refresh asks the engine to link the rows it
//! adds, by the rules of the data set's last Link Data run, and when the data set has none the Automatic Link wizard opens once.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Duration;

use base64::Engine as _;
use diacraft_engine::{EngineError, Result, shown};
use egui::{Align2, Context, Id, Key, Modifiers, Rect, RichText, Sense, Ui, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::ask::Card;
use crate::data_file::{FileKind, Seen, Wanted};
use crate::file_host::FileHost;
use crate::shape_data::words;
use crate::theme::{self, Tokens, size};
use crate::widgets::{self, label_colour, paint_button_bg};

/// How often the window asks which data sets are due, by its own clock.
const CHECK_EVERY: Duration = Duration::from_secs(15);

/// The height of a row of the list, in points.
const ROW_H: f32 = 24.0;

/// The most characters of a name or a path the box repeats.
const NAME_CHARS: usize = 40;
const REASON_CHARS: usize = 300;
/// The most characters of a file's path the question shows whole. A longer path is cut in the middle, so that its beginning and the file's name both show.
const PATH_SHOWN: usize = 600;

/// The most boxes of unreadable data sets one refresh makes.
const MOST_FAILURES: usize = 64;

// What the Progress column says.
const COMPLETED: &str = "Completed";
const UNABLE: &str = "Unable to connect";
const CANCELED: &str = "Canceled";
const SKIPPED: &str = "Skipped";
const NEEDS_FILE: &str = "Needs the file";

/// The most data sets the window lists.
const MOST_SETS: usize = 64;

pub(crate) fn bad(cmd: &str, msg: impl Into<String>) -> EngineError {
    EngineError::BadParams { cmd: cmd.to_owned(), msg: msg.into() }
}

/// A whole number of `p` that may be left out.
pub(crate) fn whole(p: &Map<String, Value>, key: &str, cmd: &str) -> Result<Option<u32>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_u64().and_then(|n| u32::try_from(n).ok()).map(Some).ok_or_else(|| bad(cmd, format!("`{key}` must be a whole number"))),
    }
}

/// A true or false of `p` that may be left out.
pub(crate) fn truth(p: &Map<String, Value>, key: &str, cmd: &str) -> Result<Option<bool>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(bad(cmd, format!("`{key}` must be true or false"))),
    }
}

/// A file's path as the question before it is read shows it: all of it up to [`PATH_SHOWN`] characters, and past them its beginning and its end with a cut between, so that the file's name
/// is always there to be read. A control character or a mark that reorders text shows as an escape (`shown`), so the text on the screen is the path that is read.
fn path_shown(path: &str) -> String {
    // An escape is up to ten characters long.
    let room = PATH_SHOWN.saturating_mul(10);
    let count = path.chars().count();
    if count <= PATH_SHOWN {
        return shown(path, room);
    }
    let half = PATH_SHOWN / 2;
    let head: String = path.chars().take(half).collect();
    let tail: String = path.chars().skip(count.saturating_sub(half)).collect();
    format!("{} ... {}", shown(&head, room), shown(&tail, room))
}

fn flag(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

pub(crate) fn id_of(v: &Value, key: &str) -> Option<u32> {
    v.get(key).and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok())
}

/// What `data.refresh_status` says of one data set.
#[derive(Clone, Debug)]
struct Status {
    set: u32,
    name: String,
    path: Option<String>,
    listed: bool,
    refreshes: bool,
    needs_file: bool,
    trusted: bool,
    due: bool,
    time: Option<String>,
}

fn status_of(entry: &Value) -> Option<Status> {
    Some(Status {
        set: id_of(entry, "set")?,
        name: entry.get("name").and_then(Value::as_str).unwrap_or_default().to_owned(),
        path: entry.get("path").and_then(Value::as_str).map(str::to_owned),
        listed: flag(entry, "listed"),
        refreshes: flag(entry, "refreshes"),
        needs_file: flag(entry, "needs_file"),
        trusted: flag(entry, "trusted"),
        due: flag(entry, "due"),
        time: entry.get("time_refreshed").and_then(Value::as_str).map(str::to_owned),
    })
}

/// A time as a data set keeps it, `YYYY-MM-DDThh:mm:ss` in UTC, as the box shows it: the minute, in words that say the zone. A data set never read says Never.
fn when_shown(time: Option<&str>) -> String {
    match time {
        Some(text) if !text.is_empty() => match text.get(..16) {
            Some(minute) => format!("{} UTC", minute.replace('T', " ")),
            None => shown(text, NAME_CHARS),
        },
        _ => "Never".to_owned(),
    }
}

/// How the list is ordered: by the data sets' tabs, or by name (the heading Data Source).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Order {
    #[default]
    Tabs,
    Name,
    NameBackwards,
}

impl Order {
    fn next(self) -> Order {
        match self {
            Order::Tabs => Order::Name,
            Order::Name => Order::NameBackwards,
            Order::NameBackwards => Order::Tabs,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Order::Tabs => "tabs",
            Order::Name => "name",
            Order::NameBackwards => "name_backwards",
        }
    }
}

/// The Refresh Data box while it is open.
#[derive(Default)]
struct Dialog {
    selected: BTreeSet<u32>,
    order: Order,
    /// The rows of the list and the Show this dialog box on file open box as the last frame read them, for the window state.
    lines: Vec<Line>,
    on_open: bool,
}

/// One row of the list.
#[derive(Clone, Debug)]
struct Line {
    set: u32,
    name: String,
    last: String,
    progress: String,
}

/// A refresh the person asked for that waits for their yes to some files.
struct Run {
    /// Every data set of it, in the order to refresh them.
    sets: Vec<u32>,
    /// The data sets whose files are not trusted yet, with the file; the first is the one asked about.
    asking: Vec<(u32, String)>,
    /// The data sets the person said yes to, each with the file it was asked about.
    yes: Vec<(u32, String)>,
    declined: Vec<u32>,
}

/// A data set that could not be refreshed, for its box.
#[derive(Clone, Debug)]
struct Failure {
    name: String,
    reason: String,
}

/// The browser's chooser, open for one data set.
struct Pick {
    set: u32,
    rx: Receiver<Option<PathBuf>>,
}

/// The data sets a refresh in the browser still has to ask a file for, and the chooser that is open.
struct Web {
    queue: Vec<u32>,
    current: Option<Pick>,
}

/// What the window keeps of refreshing, while a box is open and for the drawing on view.
#[derive(Default)]
pub struct RefreshState {
    dialog: Option<Dialog>,
    run: Option<Run>,
    failures: Vec<Failure>,
    /// What the Progress column says of each data set refreshed in this window.
    progress: BTreeMap<u32, &'static str>,
    /// Autolink After Refresh.
    pub(crate) autolink: bool,
    /// When, by the window's clock, the window last asked which data sets are due.
    asked_at: Option<Duration>,
    web: Option<Web>,
    pub(crate) configure: crate::configure_refresh::ConfigureState,
    pub(crate) conflicts: crate::refresh_conflicts::ConflictsState,
}

impl RefreshState {
    /// Whether a box or a question of refreshing is on the screen, or the browser's chooser is open.
    pub(crate) fn is_open(&self) -> bool {
        self.dialog.is_some()
            || self.run.as_ref().is_some_and(|run| !run.asking.is_empty())
            || !self.failures.is_empty()
            || self.web.is_some()
            || self.configure.is_open()
            || self.conflicts.is_open()
    }

    /// Whether a question or a box of an unreadable data set, which stand over the Refresh Data box, is up.
    fn card_up(&self) -> bool {
        self.run.as_ref().is_some_and(|run| !run.asking.is_empty()) || !self.failures.is_empty()
    }
}

/// What a press in the Refresh Data box asks for.
enum Press {
    Refresh,
    RefreshAll,
    Configure,
    Close,
    ShowOnOpen(bool),
    Order,
}

impl DiacraftApp {
    // ---------------------------------------------------------------------------------------------------------- what the engine says

    /// The data sets `data.refresh_status` lists, in the order of their tabs, and whether the drawing shows Refresh Data when it opens.
    fn refresh_status(&mut self) -> (Vec<Status>, bool) {
        let Ok(answer) = self.session.execute("data.refresh_status", &json!({})) else { return (Vec::new(), false) };
        let sets =
            answer.get("sets").and_then(Value::as_array).map(|list| list.iter().filter_map(status_of).take(MOST_SETS).collect()).unwrap_or_default();
        (sets, flag(&answer, "refresh_on_open"))
    }

    /// The rows of the list, in the order the box has chosen, and whether the drawing shows the box when it opens.
    fn refresh_lines(&mut self, order: Order) -> (Vec<Line>, bool) {
        let (status, on_open) = self.refresh_status();
        let mut lines: Vec<Line> = status
            .into_iter()
            .filter(|s| s.listed)
            .map(|s| Line {
                set: s.set,
                last: when_shown(s.time.as_deref()),
                progress: self.ui.refresh.progress.get(&s.set).copied().unwrap_or_default().to_owned(),
                name: s.name,
            })
            .collect();
        match order {
            Order::Tabs => {}
            Order::Name => lines.sort_by_key(|l| l.name.to_lowercase()),
            Order::NameBackwards => {
                lines.sort_by_key(|l| l.name.to_lowercase());
                lines.reverse();
            }
        }
        (lines, on_open)
    }

    // ---------------------------------------------------------------------------------------------------------- the commands

    /// `window.refreshAll`: refreshes every data set the list holds, asking first about the files not yet trusted.
    pub(crate) fn refresh_all_command(&mut self) -> Result<Value> {
        const ID: &str = "window.refreshAll";
        let sets: Vec<u32> = self.refresh_status().0.into_iter().filter(|s| s.listed).map(|s| s.set).collect();
        if sets.is_empty() {
            return Err(bad(ID, "no data set is listed in Refresh Data"));
        }
        self.begin_refresh(sets)
    }

    /// `window.refreshData {set?, close?}`: opens the Refresh Data box, with the data set `set` selected. An open box stays as it is.
    pub(crate) fn refresh_data_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        const ID: &str = "window.refreshData";
        if truth(p, "close", ID)?.unwrap_or(false) {
            self.ui.refresh.dialog = None;
            return Ok(());
        }
        let set = whole(p, "set", ID)?;
        if let Some(set) = set
            && !self.refresh_status().0.iter().any(|s| s.set == set && s.listed)
        {
            return Err(bad(ID, format!("no data set listed in Refresh Data has id {set}")));
        }
        match self.ui.refresh.dialog.as_mut() {
            Some(open) => open.selected.extend(set),
            None => {
                let (lines, on_open) = self.refresh_lines(Order::Tabs);
                self.ui.refresh.dialog = Some(Dialog { selected: set.into_iter().collect(), order: Order::Tabs, lines, on_open });
            }
        }
        Ok(())
    }

    /// `window.autolinkAfterRefresh {on?}`: sets Autolink After Refresh, or turns it the other way.
    pub(crate) fn autolink_after_refresh_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        const ID: &str = "window.autolinkAfterRefresh";
        let on = truth(p, "on", ID)?.unwrap_or(!self.ui.refresh.autolink);
        self.ui.refresh.autolink = on;
        Ok(())
    }

    /// Whether Autolink After Refresh can be ticked: there is a drawing.
    pub(crate) fn autolink_after_refresh_enabled(&self) -> std::result::Result<(), String> {
        if self.session.document().is_some() { Ok(()) } else { Err("no drawing is open".to_owned()) }
    }

    /// Whether Refresh All and Refresh Data can run: the drawing holds a data set.
    pub(crate) fn refresh_enabled(&self) -> std::result::Result<(), String> {
        self.command_enabled("data.refresh")
    }

    // ---------------------------------------------------------------------------------------------------------- a refresh the person asked for

    /// Starts the refresh of `sets`, in this order: in the browser by asking for each file; else by asking about the files not yet trusted, and then reading them. Answers `{asked: true}`
    /// while a question or the browser's chooser waits for the person, else what `data.refresh` answered.
    pub(crate) fn begin_refresh(&mut self, sets: Vec<u32>) -> Result<Value> {
        if self.ui.refresh.run.is_some() || self.ui.refresh.web.is_some() {
            return Ok(json!({"asked": true}));
        }
        let status = self.refresh_status().0;
        let wanted: Vec<&Status> = sets.iter().filter_map(|id| status.iter().find(|s| s.set == *id)).collect();
        if self.hosting.host.is_some() {
            let mut queue = Vec::new();
            for s in wanted {
                if s.refreshes {
                    queue.push(s.set);
                } else {
                    self.ui.refresh.progress.insert(s.set, SKIPPED);
                }
            }
            if queue.is_empty() {
                return Ok(json!({"changed": false, "results": []}));
            }
            self.ui.refresh.web = Some(Web { queue, current: None });
            return Ok(json!({"asked": true}));
        }
        let asking: Vec<(u32, String)> =
            wanted.iter().filter(|s| s.refreshes && !s.needs_file && !s.trusted).filter_map(|s| s.path.clone().map(|path| (s.set, path))).collect();
        let sets: Vec<u32> = wanted.iter().map(|s| s.set).collect();
        self.ui.refresh.run = Some(Run { sets, asking, yes: Vec::new(), declined: Vec::new() });
        if self.ui.refresh.run.as_ref().is_some_and(|run| run.asking.is_empty()) {
            return self.finish_refresh();
        }
        Ok(json!({"asked": true}))
    }

    /// The refresh itself, once every question is answered: one `data.refresh` for the data sets the person did not decline, one undo step.
    fn finish_refresh(&mut self) -> Result<Value> {
        let Some(run) = self.ui.refresh.run.take() else { return Ok(json!({"changed": false, "results": []})) };
        for set in &run.declined {
            self.ui.refresh.progress.insert(*set, CANCELED);
        }
        let ids: Vec<u32> = run.sets.iter().copied().filter(|id| !run.declined.contains(id)).collect();
        if ids.is_empty() {
            return Ok(json!({"changed": false, "results": []}));
        }
        let mut params = json!({"sets": ids});
        // A yes holds for the file it was asked about: a data set whose file is not that one now is not trusted.
        let current = self.refresh_status().0;
        let trusted: Vec<u32> = run
            .yes
            .iter()
            .filter(|(set, path)| current.iter().any(|s| s.set == *set && s.path.as_deref() == Some(path.as_str())))
            .map(|(set, _)| *set)
            .collect();
        if !trusted.is_empty() {
            params["trust"] = json!(trusted);
        }
        self.add_autolink(&mut params);
        let answer = self.execute("data.refresh", &params)?;
        self.refreshed(&answer, true);
        Ok(answer)
    }

    /// Autolink After Refresh: the refresh also links the rows it adds, on the page on view.
    fn add_autolink(&mut self, params: &mut Value) {
        if !self.ui.refresh.autolink {
            return;
        }
        if let Some(page) = self.current_page() {
            params["autolink"] = json!(true);
            params["page"] = json!(page);
        }
    }

    /// What a refresh did, as the box and the window say it: each data set's progress, a box for each that could not be read (when `manual`), the Refresh Conflicts pane when a refresh left
    /// conflicts, and the Automatic Link wizard when Autolink After Refresh found no rules.
    fn refreshed(&mut self, answer: &Value, manual: bool) {
        let results = answer.get("results").and_then(Value::as_array).cloned().unwrap_or_default();
        let (mut done, mut rules_for) = (0_usize, None);
        for result in &results {
            let Some(set) = id_of(result, "set") else { continue };
            let name = result.get("name").and_then(Value::as_str).unwrap_or_default();
            let reason = result.get("reason").and_then(Value::as_str).unwrap_or_default();
            let word = match result.get("status").and_then(Value::as_str) {
                Some("completed") => {
                    done += 1;
                    COMPLETED
                }
                Some("failed") => {
                    if manual && self.ui.refresh.failures.len() < MOST_FAILURES {
                        self.ui.refresh.failures.push(Failure { name: name.to_owned(), reason: reason.to_owned() });
                    }
                    UNABLE
                }
                Some("needs_file") => NEEDS_FILE,
                Some(_) => SKIPPED,
                None => continue,
            };
            self.ui.refresh.progress.insert(set, word);
            if flag(result, "needs_rules") && rules_for.is_none() {
                rules_for = Some(set);
            }
        }
        if done > 0 {
            let sets = if done == 1 { "data set" } else { "data sets" };
            self.set_drawing_notice(&format!("Refreshed {done} {sets}."));
        }
        self.show_conflicts_after_refresh();
        if let Some(set) = rules_for {
            // The wizard is for the person to finish the rules: a refusal (one is open already) leaves the refresh as it is, which is right.
            let _ = self.execute("window.linkData", &json!({"set": set}));
        }
    }

    // ---------------------------------------------------------------------------------------------------------- the boxes

    /// The boxes of refreshing over the window, below the Data Selector, which Change Data Source opens over Configure Refresh.
    pub(crate) fn refresh_dialogs(&mut self, ctx: &Context, t: Tokens) {
        if self.ui.refresh.dialog.is_some() {
            self.refresh_data_dialog(ctx, t);
        }
        self.configure_refresh_dialogs(ctx, t);
        self.matching_row_dialog(ctx, t);
        self.refresh_cards(ctx, t);
        self.web_refresh_step(ctx);
    }

    /// The question about a file, and the box of a data set that could not be read.
    fn refresh_cards(&mut self, ctx: &Context, t: Tokens) {
        self.skip_known_yes();
        if let Some((set, path)) = self.ui.refresh.run.as_ref().and_then(|run| run.asking.first().cloned()) {
            let heading = format!("Refresh reads {}. Read it?", path_shown(&path));
            let card = Card {
                id: "card_refresh_trust",
                heading: &heading,
                detail: "",
                buttons: &[("Read", "refresh_trust.read", true), ("Cancel", "refresh_trust.cancel", true)],
                cancel: 1,
            };
            match self.show_card(ctx, t, &card) {
                Some(0) => self.answer_trust(set, &path, true),
                Some(_) => self.answer_trust(set, &path, false),
                None => {}
            }
            return;
        }
        if let Some(failure) = self.ui.refresh.failures.first().cloned() {
            let heading = format!("{} could not be refreshed.", shown(&failure.name, NAME_CHARS));
            let detail = shown(&failure.reason, REASON_CHARS);
            let card = Card {
                id: "card_refresh_error",
                heading: &heading,
                detail: &detail,
                buttons: &[
                    ("Skip Refresh", "refresh_error.skip", true),
                    ("Stop All", "refresh_error.stop", false),
                    ("More Info", "refresh_error.more", false),
                ],
                cancel: 0,
            };
            if self.show_card(ctx, t, &card).is_some() {
                self.ui.refresh.failures.remove(0);
            }
        }
    }

    /// Two data sets of one file are asked about once: the engine trusts a file by its path.
    fn skip_known_yes(&mut self) {
        let Some(run) = self.ui.refresh.run.as_mut() else { return };
        let known: Vec<String> = run.yes.iter().map(|(_, path)| path.clone()).collect();
        let (known_now, still): (Vec<_>, Vec<_>) = std::mem::take(&mut run.asking).into_iter().partition(|(_, path)| known.contains(path));
        run.yes.extend(known_now);
        run.asking = still;
        if run.asking.is_empty() {
            self.finish_refresh_with_notice();
        }
    }

    /// The person answered the question about the file of data set `set`.
    fn answer_trust(&mut self, set: u32, path: &str, yes: bool) {
        let Some(run) = self.ui.refresh.run.as_mut() else { return };
        run.asking.retain(|(asked, _)| *asked != set);
        if yes {
            run.yes.push((set, path.to_owned()));
        } else {
            run.declined.push(set);
        }
        // The data sets that read the file just said yes to are covered by it, and when nothing is left to ask the refresh runs.
        self.skip_known_yes();
    }

    /// Finishes the refresh the questions waited for, and says a refusal.
    fn finish_refresh_with_notice(&mut self) {
        if let Err(e) = self.finish_refresh() {
            self.set_notice(&words(&e));
        }
    }

    /// The Refresh Data box.
    fn refresh_data_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut d) = self.ui.refresh.dialog.take() else { return };
        let (lines, on_open) = self.refresh_lines(d.order);
        d.lines.clone_from(&lines);
        d.on_open = on_open;
        d.selected.retain(|set| lines.iter().any(|l| l.set == *set));
        let web = self.hosting.host.is_some();
        // A question, the box of a data set that could not be read, Configure Refresh and the wizards are drawn over this box and take the keys first.
        let covered = self.ui.refresh.card_up()
            || self.ui.refresh.configure.is_open()
            || self.ui.data.is_open()
            || self.ui.link_data.is_open()
            || self.ui.refresh.conflicts.is_open();
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(340.0, 580.0);
        let mut press = None;
        let mut seen = Seen::new();
        let mut show_on_open = on_open;
        let modal = egui::Modal::new(Id::unique("refresh_data_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.add(egui::Label::new(RichText::new("Refresh Data").font(theme::font(size::TAB + 1.0)).color(t.text)).wrap());
            ui.add_space(8.0);
            draw_list(ui, &t, &mut d, &lines, screen.height(), &mut press, &mut seen);
            ui.add_space(8.0);
            buttons(ui, &d, !lines.is_empty(), web, &mut show_on_open, &mut press, &mut seen);
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !covered && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            press = Some(Press::Close);
        }
        let ordered: Vec<u32> = lines.iter().map(|l| l.set).collect();
        let picked: Vec<u32> = ordered.iter().copied().filter(|set| d.selected.contains(set)).collect();
        if show_on_open != on_open && !web {
            press = Some(Press::ShowOnOpen(show_on_open));
        }
        match press {
            Some(Press::Close) => {}
            Some(Press::Order) => {
                d.order = d.order.next();
                self.ui.refresh.dialog = Some(d);
            }
            other => {
                self.ui.refresh.dialog = Some(d);
                if let Some(press) = other {
                    self.after_refresh_press(press, ordered, picked);
                }
            }
        }
    }

    /// Does what a press in the Refresh Data box asks for; the box is open again already.
    fn after_refresh_press(&mut self, press: Press, all: Vec<u32>, picked: Vec<u32>) {
        let outcome = match press {
            Press::Refresh => self.begin_refresh(picked).map(|_| ()),
            Press::RefreshAll => self.begin_refresh(all).map(|_| ()),
            Press::Configure => match picked.first() {
                Some(set) => self.execute("window.configureRefresh", &json!({"set": set})).map(|_| ()),
                None => Ok(()),
            },
            Press::ShowOnOpen(on) => self.execute("data.view", &json!({"refresh_on_open": on})).map(|_| ()),
            Press::Close | Press::Order => Ok(()),
        };
        if let Err(e) = outcome {
            self.set_notice(&words(&e));
        }
    }

    // ---------------------------------------------------------------------------------------------------------- by the clock

    /// The refresh by the clock: every [`CHECK_EVERY`] it refreshes the data sets that are due and whose files are trusted, one undo step each. Never while a box or a
    /// question is up, a text is being edited, or in the browser (which cannot read a path).
    pub(crate) fn run_automatic_refresh(&mut self, ctx: &Context) {
        if self.hosting.host.is_some() {
            return;
        }
        let Some(counting) = self.session.document().map(|doc| doc.data_sets.iter().any(|set| set.settings().interval > 0)) else { return };
        if !counting {
            return;
        }
        let now = self.clock.now();
        if let Some(at) = self.ui.refresh.asked_at {
            let waited = now.saturating_sub(at);
            if waited < CHECK_EVERY {
                ctx.request_repaint_after(CHECK_EVERY.saturating_sub(waited));
                return;
            }
        }
        if self.is_modal_open() || self.ui.edit.editing_text() {
            // Asked again in the next frame that is free.
            ctx.request_repaint_after(Duration::from_secs(1));
            return;
        }
        self.ui.refresh.asked_at = Some(now);
        ctx.request_repaint_after(CHECK_EVERY);
        let due: Vec<u32> = self.refresh_status().0.into_iter().filter(|s| s.due && s.trusted && !s.needs_file).map(|s| s.set).collect();
        for set in due {
            let mut params = json!({"sets": [set]});
            self.add_autolink(&mut params);
            match self.execute("data.refresh", &params) {
                Ok(answer) => self.refreshed(&answer, false),
                Err(e) => self.set_notice(&words(&e)),
            }
        }
    }

    // ---------------------------------------------------------------------------------------------------------- when a drawing opens

    /// Show this dialog box on file open: a drawing that opens with the box ticked shows Refresh Data; nothing is read until the person presses Refresh.
    pub(crate) fn show_refresh_on_open(&mut self) {
        if self.hosting.host.is_some() {
            return;
        }
        let (lines, on_open) = self.refresh_lines(Order::Tabs);
        if on_open && !lines.is_empty() {
            self.ui.refresh.dialog = Some(Dialog { lines, on_open, ..Dialog::default() });
        }
    }

    // ---------------------------------------------------------------------------------------------------------- in the browser

    /// Asks the browser for the file of each data set in turn, and refreshes it with the file chosen.
    fn web_refresh_step(&mut self, ctx: &Context) {
        let Some(mut web) = self.ui.refresh.web.take() else { return };
        let Some(host) = self.hosting.host.clone() else { return };
        if let Some(pick) = web.current.take() {
            match pick.rx.try_recv() {
                Err(TryRecvError::Empty) => {
                    web.current = Some(pick);
                    ctx.request_repaint_after(Duration::from_millis(200));
                    self.ui.refresh.web = Some(web);
                    return;
                }
                Err(TryRecvError::Disconnected) | Ok(None) => {
                    self.ui.refresh.progress.insert(pick.set, CANCELED);
                }
                Ok(Some(path)) => self.refresh_from_chosen(pick.set, &path, &host),
            }
        }
        if !web.queue.is_empty() {
            let set = web.queue.remove(0);
            let kind = self
                .refresh_status()
                .0
                .into_iter()
                .find(|s| s.set == set)
                .and_then(|s| s.path)
                .map_or(FileKind::Text, |path| FileKind::of_path(&path));
            let wanted = if kind == FileKind::Workbook { Wanted::Workbook } else { Wanted::Text };
            web.current = Some(Pick { set, rx: host.choose(ctx, wanted.want()) });
        }
        if web.current.is_some() || !web.queue.is_empty() {
            self.ui.refresh.web = Some(web);
        }
    }

    /// Refreshes the data set `set` with the file the browser put at `path` in the engine's memory, which is let go of afterwards.
    fn refresh_from_chosen(&mut self, set: u32, path: &Path, host: &Arc<dyn FileHost>) {
        let bytes = diacraft_engine::memfs::take(path);
        host.release(path);
        let Some(bytes) = bytes else {
            self.ui.refresh.progress.insert(set, UNABLE);
            self.set_notice("The file the browser chose could not be read.");
            return;
        };
        let text = base64::engine::general_purpose::STANDARD.encode(bytes);
        let mut params = json!({"sets": [set], "bytes": text});
        self.add_autolink(&mut params);
        match self.execute("data.refresh", &params) {
            Ok(answer) => self.refreshed(&answer, true),
            Err(e) => {
                self.ui.refresh.progress.insert(set, UNABLE);
                self.set_notice(&words(&e));
            }
        }
    }

    // ---------------------------------------------------------------------------------------------------------- the window state

    /// What the window says of refreshing for the tests and the control channel: `null` for a box that is closed.
    pub(crate) fn refresh_state(&self) -> Value {
        let dialog = self.ui.refresh.dialog.as_ref().map_or(Value::Null, |d| {
            json!({
                "sets": d.lines.iter().map(|l| json!({"set": l.set, "name": l.name, "lastRefreshed": l.last, "progress": l.progress})).collect::<Vec<_>>(),
                "selected": d.selected.iter().copied().collect::<Vec<u32>>(),
                "order": d.order.word(),
                "showOnOpen": d.on_open,
            })
        });
        let asking = self
            .ui
            .refresh
            .run
            .as_ref()
            .and_then(|run| run.asking.first())
            .map(|(set, path)| json!({"set": set, "path": path, "words": format!("Refresh reads {}. Read it?", path_shown(path))}));
        let failures: Vec<Value> = self.ui.refresh.failures.iter().map(|f| json!({"name": f.name, "reason": f.reason})).collect();
        json!({
            "dialog": dialog,
            "asking": asking,
            "failures": failures,
            "autolink": self.ui.refresh.autolink,
            "web": self.ui.refresh.web.as_ref().map(|w| json!({"queue": w.queue, "choosing": w.current.as_ref().map(|c| c.set)})),
            "configure": self.configure_refresh_state(),
            "conflicts": self.refresh_conflicts_state(),
        })
    }
}

/// The heading and the rows of the list.
fn draw_list(ui: &mut Ui, t: &Tokens, d: &mut Dialog, lines: &[Line], screen_height: f32, press: &mut Option<Press>, seen: &mut Seen) {
    let width = ui.available_width();
    let (source_w, last_w) = (width * 0.40, width * 0.35);
    let columns = |rect: Rect| {
        let source = Rect::from_min_size(rect.min, vec2(source_w, rect.height()));
        let last = Rect::from_min_size(source.right_top(), vec2(last_w, rect.height()));
        let progress = Rect::from_min_max(last.right_top(), rect.right_bottom());
        [source, last, progress]
    };
    let (head, _) = ui.allocate_exact_size(vec2(width, ROW_H), Sense::hover());
    for ((cell, label), name) in columns(head).into_iter().zip(["Data Source", "Last Refreshed", "Progress"]).zip(["source", "last", "progress"]) {
        let response = ui.interact(cell, ui.scope_id().with(("refresh_heading", name)), Sense::click());
        widgets::name_button(&response, true, label);
        paint_button_bg(ui, cell, &response, true, false, t, 3);
        let clip = ui.painter().with_clip_rect(cell.shrink2(vec2(4.0, 0.0)).intersect(ui.clip_rect()));
        clip.text(egui::pos2(cell.left() + 6.0, cell.center().y), Align2::LEFT_CENTER, label, theme::font_strong(size::LABEL), t.text);
        seen.push((format!("refreshdata.heading.{name}"), cell, true));
        if response.clicked() && name == "source" {
            *press = Some(Press::Order);
        }
    }
    let height = (lines.len() as f32 * ROW_H).min((screen_height - 330.0).max(2.0 * ROW_H)).max(ROW_H);
    egui::ScrollArea::vertical().id_salt("refresh_data_rows").max_height(height).min_scrolled_height(height).show(ui, |ui| {
        for line in lines {
            let (rect, _) = ui.allocate_exact_size(vec2(width, ROW_H), Sense::hover());
            let response = ui.interact(rect, ui.scope_id().with(("refresh_row", line.set)), Sense::click());
            let on = d.selected.contains(&line.set);
            widgets::name_toggle(&response, true, on, &line.name);
            paint_button_bg(ui, rect, &response, true, on, t, 3);
            for (cell, text) in columns(rect).into_iter().zip([line.name.as_str(), line.last.as_str(), line.progress.as_str()]) {
                let clip = ui.painter().with_clip_rect(cell.shrink2(vec2(4.0, 0.0)).intersect(ui.clip_rect()));
                clip.text(egui::pos2(cell.left() + 6.0, cell.center().y), Align2::LEFT_CENTER, text, theme::font(size::LABEL), label_colour(t, true));
            }
            seen.push((format!("refreshdata.row.{}", line.set), rect, true));
            if response.clicked() {
                if ui.input(|i| i.modifiers.command) {
                    if !d.selected.remove(&line.set) {
                        d.selected.insert(line.set);
                    }
                } else {
                    d.selected.clear();
                    d.selected.insert(line.set);
                }
            }
        }
    });
}

/// One button of the box, noted as `name`. → whether it was pressed.
fn button(ui: &mut Ui, seen: &mut Seen, label: &str, name: &str, enabled: bool) -> bool {
    let b = ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(96.0, 26.0)));
    seen.push((name.to_owned(), b.rect, enabled));
    b.clicked()
}

/// The buttons, the box that shows the dialog when a file opens, and Help and Close.
fn buttons(ui: &mut Ui, d: &Dialog, any: bool, web: bool, show_on_open: &mut bool, press: &mut Option<Press>, seen: &mut Seen) {
    ui.horizontal_wrapped(|ui| {
        if button(ui, seen, "Refresh", "refreshdata.refresh", !d.selected.is_empty()) {
            *press = Some(Press::Refresh);
        }
        if button(ui, seen, "Refresh All", "refreshdata.refresh_all", any) {
            *press = Some(Press::RefreshAll);
        }
        // A refresh is done when its press returns, so there is never one to stop.
        button(ui, seen, "Stop", "refreshdata.stop", false);
        if button(ui, seen, "Configure...", "refreshdata.configure", !d.selected.is_empty()) {
            *press = Some(Press::Configure);
        }
    });
    ui.add_space(6.0);
    let tick =
        ui.add_enabled(!web, egui::Checkbox::new(show_on_open, RichText::new("Show this dialog box on file open").font(theme::font(size::LABEL))));
    seen.push(("refreshdata.show_on_open".to_owned(), tick.rect, !web));
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        widgets::dialog_help(ui, "refresh_data", None);
        if button(ui, seen, "Close", "refreshdata.close", true) {
            *press = Some(Press::Close);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_path_shows_whole() {
        assert_eq!(path_shown("/home/ann/costs.csv"), "/home/ann/costs.csv");
    }

    #[test]
    fn a_long_path_keeps_its_beginning_and_the_files_name() {
        let path = format!("/home/{}/costs.csv", "a".repeat(2_000));
        let said = path_shown(&path);
        assert!(said.starts_with("/home/aaa"), "{said}");
        assert!(said.ends_with("aaa/costs.csv"), "{said}");
        assert!(said.contains(" ... "), "{said}");
        assert!(said.chars().count() <= PATH_SHOWN + 8, "{}", said.chars().count());
    }

    #[test]
    fn a_mark_that_reorders_text_and_a_control_show_as_escapes() {
        let said = path_shown("/home/ann/\u{202e}vsc.exe\u{1b}[2J");
        assert!(!said.contains('\u{202e}') && !said.contains('\u{1b}'), "{said}");
        assert!(said.contains("\\u{202e}"), "{said}");
    }

    #[test]
    fn a_time_is_shown_to_the_minute_in_utc() {
        assert_eq!(when_shown(Some("2026-12-11T20:15:42")), "2026-12-11 20:15 UTC");
        assert_eq!(when_shown(None), "Never");
    }
}
