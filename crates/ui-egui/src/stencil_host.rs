//! The stencil files the browser fetches (of the stencils-on-demand design).
//!
//! A built-in stencil outside the basic set is a `.diacraft-stencil` file beside the app. The desktop reads it from disk, synchronously, when a master of it is needed, and never waits. **The
//! browser cannot wait in a command**, so the engine's store (`diacraft_engine::stencil::store`, [`Provider::Fetched`]) answers `not_loaded` to a command that needs a master of a stencil whose
//! file has not come, changes nothing, and notes the request. This module is the window's side of that:
//!
//! * [`StencilHost`] is the page's side, as [`crate::AssetHost`] is for the artwork: one slot for each stencil (waiting, ready or failed in words), and every call returns at once. At most four
//!   fetches run at once in the page; the others wait in order ([`MOST_AT_ONCE`]).
//! * **Each frame** the window ([`DiacraftApp::poll_stencil_files`]) tells the host what the store noted, hands the engine what the host has fetched ([`diacraft_engine::stencil::store::supply`]:
//!   the size and the SHA-256 are the index's before a byte is parsed) or the words of what went wrong ([`diacraft_engine::stencil::store::fail`]), and runs again the command that waited.
//! * **A command that answers `not_loaded` waits** ([`Waiting`]): the window keeps its id and parameters, says "Loading Arrow Shapes…" in the status bar, and runs it again when the stencil is
//!   ready. If the stencil fails, the status bar gives the failure and nothing changes. A drawing that changed meanwhile, or another one, drops the command.
//! * **The Shapes window** shows the stencil's title at once, with "Loading…" where its tiles will be, and a failure as one sentence with **Try Again** and **Close** (`shapes_window.rs`).
//!   A bundled stencil (the crops, the electrical clip art) has no masters in the index, so the engine **awaits** it (`stencils().awaited()`): a drawing that lists one, or a person
//!   who opens one, has it listed at once, and it is opened in its place when its file is here.
//! * **A drop a person made that waits** ([`PersonDrop`]) is followed when it is made, as a drop that did not wait: its preview outline, its selection and its dialog.
//! * **A new drawing from a template, and a file whose reading needs a stencil, wait for every file they need** with a card and Cancel (`stencil_wait.rs`), in place of running
//!   the command again for one stencil at a time.
//! * **The drawing's prefetch**: after a drawing opens, the files of its stencils (its list, or the stencils its masters came from) are asked for **one at a time, and only while
//!   fewer than [`MOST_AT_ONCE`] files are on their way**, so a tile, a search result or a command that needs a file never waits behind them ([`DiacraftApp::prefetch_stencils_of_drawing`]).
//!
//! A window with no host (the desktop, a test) has nothing to wait for: its engine reads the files itself, and the store never notes a request.

use std::collections::VecDeque;
use std::sync::Arc;

use diacraft_engine::EngineError;
use diacraft_engine::stencil::store::{self, LoadState, Want, Why};
use egui::Context;
use serde_json::Value;

use crate::app::DiacraftApp;

/// The most fetches the page runs at once; the others wait in order.
pub const MOST_AT_ONCE: usize = 4;

/// The most times a command is run again after it waited for a file: a command needs only a few, and a template or a file waits for all of its stencils at once.
pub(crate) const MOST_RERUNS: u8 = 8;

/// Where one stencil's file stands in the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StencilFetch {
    /// Not here yet: the host is getting it and wakes the window (`Context::request_repaint`) when it has.
    Waiting,
    /// Here: the file's bytes, which the engine checks against the index.
    Ready(Arc<[u8]>),
    /// It could not be had, in the words the engine tells it in.
    Failed(Why),
}

/// The page's side of the stencil files. Every call returns at once; the answer that needs the network comes later, and the host wakes the window when it has it.
pub trait StencilHost: Send + Sync {
    /// Asks for the file `file` names: the first call starts getting it (or puts it in the queue, at most [`MOST_AT_ONCE`] run), and later calls change nothing while it is on its way.
    /// The host keeps `ctx` to wake the window.
    fn want(&self, ctx: &Context, file: &Want);

    /// Where the file of the stencil `id` stands. A stencil nobody asked for is [`StencilFetch::Waiting`].
    fn state(&self, id: &str) -> StencilFetch;

    /// The window has taken what it needs from `id` (the bytes are handed to the engine, or the failure is shown): the host lets them go. A later [`StencilHost::want`] gets the file again.
    fn release(&self, id: &str);
}

/// A command that answered `not_loaded`, kept to run again when its stencil is ready.
#[derive(Clone, Debug)]
pub(crate) struct Waiting {
    /// The command and its parameters, as the window ran them.
    pub id: String,
    pub params: Value,
    /// The stencil it waits for.
    pub stencil: String,
    /// The drawing it was run on and its revision then: a command is not run on another drawing, or on this one after it changed.
    drawing: u32,
    revision: u64,
    /// How many times it has been run again.
    reruns: u8,
    /// The drop a person made that this command is, if it is one: followed when it is made. A program's command opens nothing.
    person: Option<PersonDrop>,
}

/// A drop a person made, as the window follows it once the shape is there: on which page, and what kind of drop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PersonDrop {
    /// One master dragged from the Shapes window, or inserted by Ctrl+Enter (`shape.drop`).
    One { page: u32 },
    /// Several masters inserted at once (`command.batch`).
    Many { page: u32 },
    /// A master put on an AutoConnect arrow (`connector.autoconnect`).
    Arrow { page: u32 },
}

impl PersonDrop {
    fn page(self) -> u32 {
        match self {
            PersonDrop::One { page } | PersonDrop::Many { page } | PersonDrop::Arrow { page } => page,
        }
    }
}

/// What the window keeps of the stencil files it waits for.
#[derive(Default)]
pub struct Fetching {
    /// The stencils the host was told to fetch and has not given back yet.
    in_flight: Vec<&'static str>,
    /// The command that waits for a file (`None`: none).
    pub(crate) waiting: Option<Waiting>,
    /// The number of times the command now running has been run again (0 outside a re-run).
    pub(crate) rerun: u8,
    /// While the command that runs is a drop a person made: that drop, so that a wait keeps it.
    pub(crate) person_drop: Option<PersonDrop>,
    /// How many files have come, or failed, in this window's life: a preview worked out before one came is worked out again.
    pub(crate) arrivals: u64,
    /// A new drawing or a file that waits for several stencils' files, with the card (`stencil_wait.rs`).
    pub(crate) gathering: Option<crate::stencil_wait::Gathering>,
    /// The number of times the file now being read has been read again after it waited (0 otherwise).
    pub(crate) open_reruns: u8,
    /// The stencils whose files the drawing that opened is to have fetched, in order, and the one on its way.
    prefetch: VecDeque<&'static str>,
    prefetching: Option<&'static str>,
}

impl Fetching {
    /// Whether a command, a new drawing or a file waits for a file.
    pub fn is_waiting(&self) -> bool {
        self.waiting.is_some() || self.gathering.is_some()
    }
}

/// What the status bar says while a command waits for the stencil `title`.
pub fn loading_words(title: &str) -> String {
    format!("Loading {title}…")
}

impl DiacraftApp {
    /// Gives the window the page's side of the stencil files ([`StencilHost`]). With one, a command that needs a file that has not come waits for it, the Shapes window shows a stencil that
    /// is on its way, and the files the engine notes are fetched. Without one (the desktop, a test) the engine reads the files itself.
    pub fn with_stencil_host(mut self, host: Arc<dyn StencilHost>) -> DiacraftApp {
        self.stencil_host = Some(host);
        self
    }

    /// Whether the window has a host for the stencil files.
    pub fn has_stencil_host(&self) -> bool {
        self.stencil_host.is_some()
    }

    /// Whether a command waits for a stencil's file that has not come (for a test and `ui.inspect`).
    pub fn is_waiting_for_a_stencil(&self) -> bool {
        self.ui.stencil_files.is_waiting()
    }

    /// What a frame does for the stencil files: tells the host what the engine noted, takes what the host fetched into the engine, and runs again the command that waited.
    pub(crate) fn poll_stencil_files(&mut self, ctx: &Context) {
        let Some(host) = self.stencil_host.clone() else { return };
        let mut taken = false;
        for want in store::take_wanted() {
            host.want(ctx, &want);
            self.ui.stencil_files.in_flight.push(want.id);
        }
        let mut still = Vec::new();
        for id in std::mem::take(&mut self.ui.stencil_files.in_flight) {
            match host.state(id) {
                StencilFetch::Waiting => still.push(id),
                StencilFetch::Ready(bytes) => {
                    // A failure is the stencil's, kept by the store with its words: the Shapes window and the status bar read it from there.
                    if let Err(failure) = store::supply(id, bytes.to_vec()) {
                        log::warn!("diacraft: {failure}");
                    }
                    host.release(id);
                    self.ui.stencil_files.arrivals = self.ui.stencil_files.arrivals.wrapping_add(1);
                    taken = true;
                }
                StencilFetch::Failed(why) => {
                    store::fail(id, why);
                    host.release(id);
                    self.ui.stencil_files.arrivals = self.ui.stencil_files.arrivals.wrapping_add(1);
                    taken = true;
                }
            }
        }
        self.ui.stencil_files.in_flight = still;
        if taken {
            // The tiles of the stencil that came are drawn now, and a search result gets its picture.
            ctx.request_repaint();
        }
        self.open_arrived_stencils(ctx);
        self.run_waiting_command(ctx);
        self.advance_gathering(ctx);
        self.feed_prefetch(ctx, host.as_ref());
    }

    /// The bundled stencils that waited for their files and have them are opened, each in its place, and what the open of the drawing said of them is taken back.
    fn open_arrived_stencils(&mut self, ctx: &Context) {
        if self.session.stencils().awaited().is_empty() {
            return;
        }
        let arrived = self.session.open_arrived_stencils();
        if arrived.is_empty() {
            return;
        }
        for one in &arrived {
            match (&one.refused, &one.note) {
                (Some(why), _) => self.set_notice(why),
                (None, Some(note)) => self.opening.forget_note(note),
                (None, None) => {}
            }
        }
        self.ui.stencils.forget_opened();
        ctx.request_repaint();
    }

    /// The drawing that opened has the files of its stencils fetched: its list, or the stencils its masters came from, in that order ([`diacraft_engine::template::stencils_to_prefetch`]).
    /// Opening it read none: its shapes draw from its own masters. Only with a host.
    pub(crate) fn prefetch_stencils_of_drawing(&mut self) {
        let files = &mut self.ui.stencil_files;
        files.prefetch.clear();
        if self.stencil_host.is_none() {
            return;
        }
        if let Some(doc) = self.session.document() {
            files.prefetch.extend(diacraft_engine::template::stencils_to_prefetch(doc));
        }
    }

    /// The drawing's prefetch is dropped: another drawing replaced it.
    pub(crate) fn forget_prefetch(&mut self) {
        self.ui.stencil_files.prefetch.clear();
    }

    /// The next file of the prefetch is asked for, **at the lowest priority**: one at a time, only when the one before has come, and only while fewer than [`MOST_AT_ONCE`] files are on
    /// their way, so that what a person asks for meanwhile is fetched at once. A stencil already asked for, here or failed is passed over.
    fn feed_prefetch(&mut self, ctx: &Context, host: &dyn StencilHost) {
        let files = &mut self.ui.stencil_files;
        if files.prefetching.is_some_and(|id| files.in_flight.contains(&id)) {
            return;
        }
        files.prefetching = None;
        if files.in_flight.len() >= MOST_AT_ONCE {
            return;
        }
        while let Some(id) = files.prefetch.pop_front() {
            if store::load_state(id) != LoadState::Idle {
                continue;
            }
            store::request(id);
            for want in store::take_wanted() {
                host.want(ctx, &want);
                files.in_flight.push(want.id);
            }
            files.prefetching = Some(id);
            break;
        }
    }

    /// The command that waits runs again when its stencil is ready; when the stencil failed the status bar says why, and the command is dropped.
    fn run_waiting_command(&mut self, ctx: &Context) {
        let Some(waiting) = self.ui.stencil_files.waiting.clone() else { return };
        let changed = self.drawing_number != waiting.drawing || self.session.revision() != waiting.revision;
        match store::load_state(&waiting.stencil) {
            LoadState::Ready if changed => {
                self.ui.stencil_files.waiting = None;
                self.clear_loading_notice();
            }
            LoadState::Ready => {
                self.ui.stencil_files.waiting = None;
                self.ui.stencil_files.rerun = waiting.reruns.saturating_add(1);
                let done = self.execute(&waiting.id, &waiting.params);
                self.ui.stencil_files.rerun = 0;
                if let Ok(answer) = &done {
                    self.clear_loading_notice();
                    match waiting.person {
                        Some(drop) => self.follow_drop(ctx, drop, &waiting.params, answer),
                        // A program's drop selects the shape it made, as one that did not have to wait does.
                        None => {
                            if waiting.id == "shape.drop"
                                && let Some(made) = answer.get("id").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok())
                            {
                                self.select(&[made]);
                            }
                        }
                    }
                }
                ctx.request_repaint();
            }
            LoadState::Failed(failure) => {
                self.ui.stencil_files.waiting = None;
                self.set_notice(&failure.to_string());
            }
            LoadState::Idle | LoadState::Loading => {
                if changed {
                    self.ui.stencil_files.waiting = None;
                    self.clear_loading_notice();
                }
            }
        }
    }

    /// The drop a person made, which waited and has now been made: followed as one that did not wait. A person who has gone to another page since is left on it.
    fn follow_drop(&mut self, ctx: &Context, drop: PersonDrop, params: &Value, answer: &Value) {
        if self.current_page() != Some(drop.page()) {
            return;
        }
        match drop {
            PersonDrop::One { page } => {
                if self.finish_drop(page, answer) {
                    self.give_keyboard_to_drawing(ctx);
                }
            }
            PersonDrop::Many { page } => self.finish_insert(page, answer),
            PersonDrop::Arrow { page } => self.finish_arrow_drop(page, params, answer),
        }
    }

    /// The `stencil.open` that waits for the stencil `id` is not wanted any more: the person closed the stencil.
    pub(crate) fn forget_waiting_open(&mut self, id: &str) {
        if self.ui.stencil_files.waiting.as_ref().is_some_and(|w| w.id == "stencil.open" && w.stencil == id) {
            self.ui.stencil_files.waiting = None;
            self.clear_loading_notice();
        }
    }

    /// The command `id` with `params` answered `not_loaded` for `stencil`: it waits for the file, and the status bar says so. Only with a host, which fetches it.
    pub(crate) fn wait_for_stencil(&mut self, id: &str, params: &Value, error: &EngineError) {
        let EngineError::NotLoaded { stencil, .. } = error else { return };
        if self.stencil_host.is_none() {
            return;
        }
        let reruns = self.ui.stencil_files.rerun;
        if reruns >= MOST_RERUNS {
            self.set_notice(&format!("`{id}` could not be run: it needed more stencils than a command may wait for."));
            return;
        }
        // A new drawing and a file opened wait for every stencil they need, with the card (`stencil_wait.rs`).
        if matches!(id, "file.new" | "file.open") {
            self.gather_for_command(id, params, stencil, reruns);
            return;
        }
        // A bundled stencil a person opens is listed at once, by the title the index has for it, with "Loading…".
        if id == "stencil.open" && params.get("id").and_then(Value::as_str).is_some() && self.session.await_stencil(stencil) {
            self.ui.stencils.current = Some(stencil.clone());
            self.ui.stencils.forget_list();
        }
        self.ui.stencil_files.waiting = Some(Waiting {
            id: id.to_owned(),
            params: params.clone(),
            stencil: stencil.clone(),
            drawing: self.drawing_number,
            revision: self.session.revision(),
            reruns,
            person: self.ui.stencil_files.person_drop.take(),
        });
        self.set_loading_notice(&loading_words(&store::title_of(stencil)));
    }

    /// What the status bar says while a command waits for its stencil, if one does.
    pub(crate) fn loading_words_of_waiting(&self) -> Option<String> {
        self.ui.stencil_files.waiting.as_ref().map(|waiting| loading_words(&store::title_of(&waiting.stencil))).or_else(|| self.gathering_words())
    }

    /// `shapes.retryStencil` (Try Again): the file of the built-in stencil `id` that could not be loaded is asked for once more. Refused in words for a stencil that has not failed.
    pub(crate) fn command_retry_stencil(&mut self, id: &str) -> diacraft_engine::Result<()> {
        if !matches!(store::load_state(id), LoadState::Failed(_)) {
            return Err(diacraft_engine::EngineError::BadParams {
                cmd: "shapes.retryStencil".to_owned(),
                msg: format!("the stencil `{}` has not failed to load", diacraft_engine::shown(id, 64)),
            });
        }
        store::retry(id);
        Ok(())
    }

    /// The status bar's "Loading …" goes away, if it is what the status bar says.
    fn clear_loading_notice(&mut self) {
        if self.notice().is_some_and(|text| text.starts_with("Loading ")) {
            self.notice = None;
        }
    }

    /// Where the file of the built-in stencil `id` stands, as the Shapes window shows it: a stencil nobody has asked for is asked for now. Every provider that reads its files itself,
    /// and a stencil of no file, is ready.
    pub(crate) fn stencil_file_state(&self, id: &str) -> LoadState {
        match store::load_state(id) {
            LoadState::Idle => {
                store::request(id);
                LoadState::Loading
            }
            other => other,
        }
    }
}
