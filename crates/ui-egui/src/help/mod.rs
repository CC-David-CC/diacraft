//! The in-app help: the Help pane
//! of the right dock, the places it has been, its keys, the window command `window.help` and where its topics come from.
//!
//! **Where the topics come from.** A desktop window reads the help tree the program was built with (`diacraft_help::embedded`): help works with no network. A
//! window with an [`crate::asset_host::AssetHost`] (the browser version, whose module carries no topic) asks the host for [`Asset::Help`] the first time the
//! pane draws, reads the packed file it gets, and keeps it. Until it comes the pane says it is loading; a file that does not come, comes late, is damaged or is
//! the wrong size is said in words with **Try again**, and the window works on.
//!
//! **What is in the modules.** `pane.rs` draws the pane's bar, the topic and the search results, `blocks.rs` the blocks and the inlines of a topic, `links.rs`
//! what a link to a control or a command says and where the control is, `generated.rs` the topics the program makes (the keys, all commands), `context.rs`
//! what F1 and the dialogs' help buttons open, `over_dialog.rs` the pane above a dialog, `feedback.rs` the window command `app.feedback`, and `update.rs` the
//! notice after an update. The title bar's search box is `search.rs`, and `candidates.rs` is what it can list.

mod blocks;
mod candidates;
mod context;
mod feedback;
mod generated;
mod links;
mod over_dialog;
mod pane;
mod search;
pub(crate) mod tips;
pub(crate) mod update;

pub use search::SearchState;

pub use context::{DIALOGS, Dialog, Need, places_there, places_to_cover};
pub(crate) use context::{DrawnDialog, record as record_dialog};

use std::sync::Arc;
use std::time::Duration;

use diacraft_engine::{EngineError, Result, shown};
use diacraft_help::fold::{Casing, cut_query};
use diacraft_help::index::{IndexTopic, TopicIndex};
use diacraft_help::nav::History;
use diacraft_help::{Bundle, Code, MAX_BUNDLE_BYTES, MAX_QUERY_CHARS, Parts, Topic, catalog, from_parts};
use egui::os::OperatingSystem;
use egui::{Id, Pos2, Rect};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::asset_host::{Asset, Fetch};
use crate::panes::Pane;

pub use tips::ScreenTipStyle;
pub(crate) use tips::ScreenTips;

/// The id of the help home.
pub(crate) const HOME: &str = "home";

/// The longest topic id and anchor `window.help` takes, in characters: what is longer is no id of ours, and is not kept.
const MAX_ID_CHARS: usize = 64;

/// How long the browser version waits for the help file before the pane says it is late.
const LATE: Duration = Duration::from_secs(30);

/// How long a control that a link of a topic points at stays outlined.
const OUTLINE: Duration = Duration::from_secs(2);

/// A place of the help: a topic (and a heading of it), or a search of the topics.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    Topic { id: String, anchor: Option<String> },
    Search(String),
}

impl Place {
    fn home() -> Place {
        Place::Topic { id: HOME.to_owned(), anchor: None }
    }
}

/// Where the next frame scrolls the pane to.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Scroll {
    Top,
    Anchor(String),
    /// Down by this many lines (up when negative).
    Lines(f32),
    /// Down by this many pages (up when negative).
    Pages(f32),
}

/// The control a link pointed at, outlined until `until` on the window's clock.
struct Outline {
    element: String,
    /// The button of the folded group the control is in, for a window too narrow for the control.
    fold: String,
    until: Duration,
}

/// What the topics are read from.
#[derive(Clone)]
pub(crate) enum Topics {
    /// The help tree the program was built with.
    Program,
    /// The file the browser fetched.
    Fetched(Arc<Bundle>),
}

impl Topics {
    pub(crate) fn bundle(&self) -> &Bundle {
        match self {
            Topics::Program => diacraft_help::embedded(),
            Topics::Fetched(bundle) => bundle,
        }
    }

    /// What the topic `id` is among these (the ones the program makes are not here).
    pub(crate) fn read(&self, id: &str) -> Read<'_> {
        let bundle = self.bundle();
        if let Some(topic) = bundle.topic(id) {
            return Read::Topic(topic);
        }
        let too_large = bundle.problems().iter().any(|(file, p)| {
            file.strip_suffix(".md").unwrap_or(file) == id && matches!(p.code, Code::TopicTooLarge | Code::LineTooLong | Code::HeaderTooLarge)
        });
        if too_large { Read::Unreadable } else { Read::Missing }
    }
}

/// Where the topics stand.
pub(crate) enum Standing {
    Ready(Topics),
    Loading,
    /// They could not be had: why, in words.
    Failed(String),
}

/// What the help home says of the program that is running, and where its two links go.
#[derive(Clone)]
pub(crate) struct About {
    /// `DiaCraft <version> (<git release>)`, the values the About panel shows.
    pub(crate) line: String,
    /// The public repository.
    pub(crate) repository: String,
    /// The address `app.feedback` opens, a new issue of the public repository: the link to a report runs that command, and the pointer over it
    /// shows the address.
    pub(crate) report: String,
}

/// What a topic a person asked for is.
pub(crate) enum Read<'a> {
    Topic(&'a Topic),
    /// The file is too large or too long a line to be read.
    Unreadable,
    /// No such topic.
    Missing,
}

/// What the window keeps for the Help pane.
#[derive(Default)]
pub struct HelpState {
    history: History<Place>,
    /// What the pane's search box holds.
    query: String,
    /// The pane has the keyboard.
    keys: bool,
    /// The widgets the pane drew in the last frame: a keyboard focus on one of them is the pane's.
    focus_ids: Vec<Id>,
    /// Where the pane was drawn in the last frame, header included.
    area: Option<Rect>,
    scroll: Option<Scroll>,
    /// The browser version's topics, once fetched and read.
    fetched: Option<Arc<Bundle>>,
    /// Why the fetched file could not be read.
    broken: Option<String>,
    /// When the window began to wait for the file.
    waiting_since: Option<Duration>,
    /// The search index, and the ids it was built from, in its order.
    index: Option<(Arc<TopicIndex>, Arc<Vec<String>>)>,
    /// The results of the last search: the words and the ids found.
    results: Option<(String, Arc<Vec<String>>)>,
    /// The topics the program makes, made once.
    generated: Vec<Arc<Topic>>,
    outline: Option<Outline>,
    /// The dialogs the last frame drew, bottom first, and where the pointer and the keyboard were: what F1 reads (`context.rs`).
    dialogs: Vec<DrawnDialog>,
    pointer: Option<Pos2>,
    focused: Option<Pos2>,
    /// The help file the master whose Help was chosen names of its own, until the pane goes elsewhere.
    master_help: Option<String>,
    /// The place of the help map the last F1, help button or `window.contextHelp` was resolved to.
    context: Option<String>,
    /// Where the dock leaves the pane for the area above a dialog, in this frame (`over_dialog.rs`).
    over: Option<Rect>,
    /// The system the window was last drawn for, which a report names.
    os: Option<OperatingSystem>,
    /// What `app.feedback` has to say when it opened nothing, said once the command has ended (a command takes away the notice it follows).
    pub(crate) said: Option<String>,
    /// The words of the notice after an update, while it may be up: a click on them opens What's New (`update.rs`).
    update_words: Option<String>,
}

fn bad(msg: impl Into<String>) -> EngineError {
    EngineError::BadParams { cmd: "window.help".to_owned(), msg: msg.into() }
}

/// A text parameter that may be left out.
fn text_of<'a>(p: &'a Map<String, Value>, key: &str) -> Result<Option<&'a str>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s)),
        Some(_) => Err(bad(format!("`{key}` must be text"))),
    }
}

fn flag_of(p: &Map<String, Value>, key: &str) -> Result<bool> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(bad(format!("`{key}` must be true or false"))),
    }
}

impl DiacraftApp {
    /// `window.help` (design §10): the Help pane at the home, a topic, a heading of it or a search, back or forward, or closed. A search of nothing is the home.
    pub(crate) fn help_command(&mut self, p: &Map<String, Value>) -> Result<Value> {
        let (topic, anchor, search) = (text_of(p, "topic")?, text_of(p, "anchor")?, text_of(p, "search")?);
        let (back, forward, close) = (flag_of(p, "back")?, flag_of(p, "forward")?, flag_of(p, "close")?);
        let asked = [topic.is_some(), search.is_some(), back, forward, close].into_iter().filter(|b| *b).count();
        if asked > 1 {
            return Err(bad("give one of `topic`, `search`, `back`, `forward` and `close`"));
        }
        if anchor.is_some() && topic.is_none() {
            return Err(bad("`anchor` is a heading of the `topic` it is given with"));
        }
        if close {
            self.ui.panes.close(Pane::Help);
            self.ui.help.keys = false;
            return Ok(self.help_answer());
        }
        self.help_bring_up();
        if back {
            self.help_back();
        } else if forward {
            self.help_forward();
        } else if let Some(words) = search.filter(|words| !words.trim().is_empty()) {
            self.help_go(Place::Search(cut_query(words, MAX_QUERY_CHARS).to_owned()));
        } else {
            let id = topic.map_or_else(|| HOME.to_owned(), |id| cut_query(id, MAX_ID_CHARS).to_owned());
            let anchor = anchor.filter(|a| !a.is_empty()).map(|a| cut_query(a, MAX_ID_CHARS).to_owned());
            self.help_go(Place::Topic { id, anchor });
        }
        Ok(self.help_answer())
    }

    /// Goes to a place: a new step of the history, unless it is the place shown.
    pub(crate) fn help_go(&mut self, place: Place) {
        // The home is where the history starts, so that Back and Home both reach it.
        if self.ui.help.history.is_empty() && place != Place::home() {
            self.ui.help.history.push(Place::home());
        }
        let scroll = match &place {
            Place::Topic { anchor: Some(anchor), .. } => Scroll::Anchor(anchor.clone()),
            _ => Scroll::Top,
        };
        self.ui.help.history.push(place);
        self.ui.help.scroll = Some(scroll);
        self.ui.help.master_help = None;
        self.help_follow_place();
    }

    pub(crate) fn help_back(&mut self) {
        self.ui.help.master_help = None;
        if self.ui.help.history.back().is_some() {
            self.ui.help.scroll = Some(Scroll::Top);
            self.help_follow_place();
        }
    }

    pub(crate) fn help_forward(&mut self) {
        self.ui.help.master_help = None;
        if self.ui.help.history.forward().is_some() {
            self.ui.help.scroll = Some(Scroll::Top);
            self.help_follow_place();
        }
    }

    /// The search box says what the place shown searched for, and nothing on a topic.
    fn help_follow_place(&mut self) {
        self.ui.help.query = match self.ui.help.history.current() {
            Some(Place::Search(words)) => words.clone(),
            _ => String::new(),
        };
    }

    /// The pane's search box was typed in: the results replace the topic, as one step of the history however many keys were typed; an empty box goes back to
    /// what was shown before the search.
    pub(crate) fn help_typed(&mut self, words: String) {
        self.ui.help.master_help = None;
        let words = cut_query(&words, MAX_QUERY_CHARS).to_owned();
        let searching = matches!(self.ui.help.history.current(), Some(Place::Search(_)));
        if words.trim().is_empty() {
            if searching && self.ui.help.history.back().is_some() {
                self.ui.help.scroll = Some(Scroll::Top);
            }
            self.ui.help.query = words;
            return;
        }
        if searching && self.ui.help.history.can_back() {
            // The step of this search is replaced.
            self.ui.help.history.back();
        } else if self.ui.help.history.is_empty() {
            self.ui.help.history.push(Place::home());
        }
        self.ui.help.history.push(Place::Search(words.clone()));
        self.ui.help.query = words;
        self.ui.help.scroll = Some(Scroll::Top);
    }

    /// The place shown, the home when the pane has been nowhere.
    pub(crate) fn help_place(&mut self) -> Place {
        if self.ui.help.history.is_empty() {
            self.ui.help.history.push(Place::home());
        }
        self.ui.help.history.current().cloned().unwrap_or_else(Place::home)
    }

    /// What the help home says of this program.
    pub(crate) fn help_about(&self) -> About {
        let line = format!("DiaCraft {} ({})", env!("CARGO_PKG_VERSION"), self.build_info().git);
        let repository = diacraft_help::host::WEB_PREFIXES.last().map_or_else(String::new, |prefix| format!("{prefix}/"));
        About { line, repository, report: self.feedback_address() }
    }

    /// Where the topics stand without asking for them: a window command answers with what it knows.
    fn help_known_topics(&self) -> Option<Topics> {
        if let Some(bundle) = &self.ui.help.fetched {
            return Some(Topics::Fetched(bundle.clone()));
        }
        (!self.has_asset_host() && !cfg!(target_arch = "wasm32")).then_some(Topics::Program)
    }

    /// Where the topics stand, asking the host for them where there is one.
    pub(crate) fn help_standing(&mut self, ctx: &egui::Context) -> Standing {
        if let Some(topics) = self.help_known_topics() {
            return Standing::Ready(topics);
        }
        if let Some(why) = &self.ui.help.broken {
            return Standing::Failed(why.clone());
        }
        let source = self.asset_source();
        match source.get(ctx, Asset::Help) {
            Fetch::Waiting => {
                let now = self.clock.now();
                let since = *self.ui.help.waiting_since.get_or_insert(now);
                let waited = now.saturating_sub(since);
                if waited >= LATE {
                    Standing::Failed("the help is taking too long to arrive".to_owned())
                } else {
                    ctx.request_repaint_after(LATE.saturating_sub(waited));
                    Standing::Loading
                }
            }
            Fetch::Failed(why) => Standing::Failed(why),
            Fetch::Ready(bytes) => match read_packed(bytes.as_slice()) {
                Ok(bundle) => {
                    let bundle = Arc::new(bundle);
                    self.ui.help.fetched = Some(bundle.clone());
                    self.ui.help.waiting_since = None;
                    self.ui.help.index = None;
                    self.ui.help.results = None;
                    source.taken(Asset::Help);
                    Standing::Ready(Topics::Fetched(bundle))
                }
                Err(why) => {
                    source.taken(Asset::Help);
                    self.ui.help.broken = Some(why.clone());
                    Standing::Failed(why)
                }
            },
        }
    }

    /// Try again: the host lets the file go, and the next frame asks for it again.
    pub(crate) fn help_retry(&mut self) {
        self.ui.help.broken = None;
        self.ui.help.waiting_since = None;
        self.asset_source().taken(Asset::Help);
    }

    /// The topic the program makes for `id`, made the first time.
    pub(crate) fn help_generated(&mut self, ctx: &egui::Context, id: &str) -> Option<Arc<Topic>> {
        if !diacraft_help::host::GENERATED_TOPICS.contains(&id) {
            return None;
        }
        if let Some(topic) = self.ui.help.generated.iter().find(|t| t.header.id == id) {
            return Some(topic.clone());
        }
        let write = |key: &str| links::key_text(ctx, key);
        let topic = Arc::new(generated::topic(id, ctx.os(), self.in_browser(), &write)?);
        self.ui.help.generated.push(topic.clone());
        Some(topic)
    }

    /// The words found by a search of the topics, best first, as ids: the index is built on the first search and kept.
    pub(crate) fn help_search(&mut self, ctx: &egui::Context, topics: &Topics, words: &str) -> Arc<Vec<String>> {
        if let Some((searched, found)) = &self.ui.help.results
            && searched == words
        {
            return found.clone();
        }
        let (index, ids) = match &self.ui.help.index {
            Some((index, ids)) => (index.clone(), ids.clone()),
            None => {
                let built = self.help_index(ctx, topics);
                self.ui.help.index = Some((built.0.clone(), built.1.clone()));
                built
            }
        };
        let found: Arc<Vec<String>> = Arc::new(index.search(words).into_iter().filter_map(|hit| ids.get(hit.index).cloned()).collect());
        self.ui.help.results = Some((words.to_owned(), found.clone()));
        found
    }

    fn help_index(&mut self, ctx: &egui::Context, topics: &Topics) -> (Arc<TopicIndex>, Arc<Vec<String>>) {
        let made: Vec<Arc<Topic>> = diacraft_help::host::GENERATED_TOPICS.iter().filter_map(|id| self.help_generated(ctx, id)).collect();
        let order = section_order();
        let place = |id: &str| order.iter().position(|o| o == id).map_or(u32::MAX, |n| u32::try_from(n).unwrap_or(u32::MAX));
        let bundle = topics.bundle();
        let mut entries: Vec<IndexTopic<'_>> = Vec::new();
        let mut ids: Vec<String> = Vec::new();
        for id in bundle.ids() {
            if let Some(topic) = bundle.topic(id) {
                entries.push(IndexTopic { topic, english: None, order: place(id) });
                ids.push(id.to_owned());
            }
        }
        for topic in &made {
            entries.push(IndexTopic { topic, english: None, order: place(&topic.header.id) });
            ids.push(topic.header.id.clone());
        }
        let index = TopicIndex::build(&entries, Casing::Standard);
        if index.truncated {
            log::warn!("help: the search index is full; words past it are not found");
        }
        (Arc::new(index), Arc::new(ids))
    }

    /// Where the dock draws the pane in this frame, or nowhere.
    pub(crate) fn help_area(&mut self, area: Option<Rect>) {
        self.ui.help.area = area;
    }

    /// Whether the pane is the one on top of its space.
    fn help_on_top(&self) -> bool {
        self.ui.panes.spaces.iter().any(|s| s.panes.get(s.active) == Some(&Pane::Help))
    }

    /// Whether the pane has the keyboard: its keys are its own, and the keys that act on the drawing stand aside.
    pub(crate) fn help_keys_held(&self) -> bool {
        self.ui.help.keys && self.help_on_top() && (self.ui.backstage.is_none() || self.help_dialog_up())
    }

    /// The keys of the pane while it has the keyboard: Alt+Left goes to the help home, Up and Down scroll a line, Page Up and Page Down a
    /// page, and Escape gives the keyboard back to the drawing, or to the dialog the pane is over. Called before the window's shortcuts and the drawing's keys,
    /// and before the dialogs read theirs.
    pub(crate) fn run_help_keys(&mut self, ctx: &egui::Context) {
        self.ui.help.os = Some(ctx.os());
        let over_dialog = self.help_dialog_up();
        if !self.help_keys_held() || (self.is_modal_open() && !over_dialog) || self.menu_open(ctx) {
            return;
        }
        let typing = ctx.memory(|m| m.focused()) == Some(Id::unique(pane::SEARCH_ID));
        let (home, scroll, escape) = ctx.input_mut(|i| {
            use egui::{Key, Modifiers};
            let mut consume = |modifiers, key| crate::shortcuts::consume_exact(i, modifiers, key);
            let home = consume(Modifiers::ALT, Key::ArrowLeft);
            let mut scroll = None;
            if !typing {
                for (key, to) in [
                    (Key::ArrowUp, Scroll::Lines(-1.0)),
                    (Key::ArrowDown, Scroll::Lines(1.0)),
                    (Key::PageUp, Scroll::Pages(-1.0)),
                    (Key::PageDown, Scroll::Pages(1.0)),
                ] {
                    if consume(Modifiers::NONE, key) {
                        scroll = Some(to);
                    }
                }
            }
            let escape = !typing && consume(Modifiers::NONE, Key::Escape);
            (home, scroll, escape)
        });
        if home {
            self.help_go(Place::home());
        }
        if let Some(scroll) = scroll {
            self.ui.help.scroll = Some(scroll);
        }
        if escape {
            self.ui.help.keys = false;
            if let Some(focused) = ctx.memory(|m| m.focused()) {
                ctx.memory_mut(|m| m.surrender_focus(focused));
            }
        }
        if home || escape {
            ctx.request_repaint();
        }
    }

    /// Who has the keyboard: a press in the pane gives it to the pane, a press elsewhere takes it away, and the keyboard focus on a widget of the pane (Tab)
    /// gives it too. Called when the pane has been drawn.
    pub(crate) fn help_focus_update(&mut self, ctx: &egui::Context) {
        if !self.help_on_top() {
            self.ui.help.keys = false;
            return;
        }
        let (pressed, at) = ctx.input(|i| (i.pointer.any_pressed(), i.pointer.interact_pos()));
        if pressed && let Some(at) = at {
            let layer = ctx.layer_id_at(at);
            if self.help_dialog_up() {
                // Over a dialog the pane has a layer of its own. A menu of the pane keeps what there is; a press anywhere else is the dialog's.
                let own_menu = layer.is_some_and(|l| ctx.memory(|m| m.areas().parent_layer(l)) == Some(over_dialog::layer()));
                if !own_menu {
                    self.ui.help.keys = layer == Some(over_dialog::layer());
                }
            } else if !layer.is_some_and(|layer| layer.order == egui::Order::Foreground) {
                // A press on a popup (a menu over the pane) is the popup's, whatever lies under it.
                self.ui.help.keys = self.ui.help.area.is_some_and(|area| area.contains(at));
            }
        } else if let Some(focused) = ctx.memory(|m| m.focused()) {
            self.ui.help.keys = self.ui.help.focus_ids.contains(&focused);
        }
    }

    /// What `window.help` and the window state say of the pane.
    pub(crate) fn help_answer(&self) -> Value {
        let help = &self.ui.help;
        let place = help.history.current().cloned().unwrap_or_else(Place::home);
        let topics = self.help_known_topics();
        let title_of = |id: &str| match generated::title(id) {
            Some(title) => Some(title.to_owned()),
            None => match topics.as_ref().map(|t| t.read(id)) {
                Some(Read::Topic(topic)) => Some(topic.header.title.clone()),
                _ => None,
            },
        };
        let (topic, anchor, search, not_found, title) = match &place {
            Place::Search(words) => (Value::Null, Value::Null, json!(words), Value::Null, Value::Null),
            Place::Topic { id, anchor } => {
                let missing = generated::title(id).is_none() && matches!(topics.as_ref().map(|t| t.read(id)), Some(Read::Missing));
                let shown_id = if missing { HOME } else { id.as_str() };
                let anchor = if missing { Value::Null } else { json!(anchor) };
                let not_found = if missing { json!(shown(id, MAX_ID_CHARS)) } else { Value::Null };
                (json!(shown_id), anchor, Value::Null, not_found, json!(title_of(shown_id)))
            }
        };
        let results =
            help.results.as_ref().filter(|(words, _)| matches!(&place, Place::Search(w) if w == words)).map(|(_, found)| found.as_ref().clone());
        json!({
            "open": self.ui.panes.is_open(Pane::Help),
            "topic": topic,
            "anchor": anchor,
            "title": title,
            "search": search,
            "results": results,
            "notFound": not_found,
            "loading": topics.is_none(),
            "back": help.history.can_back(),
            "forward": help.history.can_forward(),
            "history": help.history.len(),
            "keys": self.help_keys_held(),
            "context": help.context,
            "masterHelp": help.master_help,
        })
    }
}

/// The ids of the topics in the order the help home lists them.
pub(crate) fn section_order() -> Vec<String> {
    diacraft_help::embedded().sections().sections().iter().flat_map(|s| s.topics.iter().cloned()).collect()
}

/// Reads the file the browser fetched (`catalog::pack`): its topics, with the tables the program carries.
fn read_packed(bytes: &[u8]) -> std::result::Result<Bundle, String> {
    if bytes.len() > MAX_BUNDLE_BYTES {
        return Err("the help file is larger than a help file may be".to_owned());
    }
    let damaged = || "the help file is damaged".to_owned();
    let text = std::str::from_utf8(bytes).map_err(|_| damaged())?;
    let topics = catalog::unpack(text).map_err(|_| damaged())?;
    let named: Vec<(&str, &str)> = topics.iter().map(|(id, text)| (id.as_str(), text.as_str())).collect();
    let bundle = from_parts(&Parts { topics: &named, ..Parts::default() });
    for (file, problem) in bundle.problems().iter().take(20) {
        log::warn!("help: {}: {problem}", shown(file, 80));
    }
    Ok(bundle)
}
