//! Opening a web or mail address (vectors).
//!
//! **One place.** `DiacraftApp::open_address` is the only place of the window that hands an address to the system: the link a click follows (`insert_links.rs`), `window.followLink` of a
//! program started with `--automation-open-links`, the licence names of the splash and About panel, and About's GitHub link (`splash.rs`). Every address passes the engine's last check first
//! (`diacraft_engine::draw::links::check_opening`: an address of the one list, written as a follow writes it, with no backslash and no longer than the limit), whatever wrote it. The licence
//! addresses and the repository's are constants of ours and pass it too.
//!
//! **Only a person's click opens one** (Q72 (a), Q73 (a)). A click the control channel sends (`ui.click` and the rest: the frame is handed synthetic input) opens nothing and says so in the
//! status bar. `window.followLink` answers the address and opens nothing, unless the program was started with `--automation-open-links` (`DiacraftApp::with_automation_open_links`, which
//! nothing but that start option calls: no command, no channel and no settings file sets it).
//!
//! **Who opens.** The desktop app gives the window an opener (`DiacraftApp::with_url_opener`, `apps/diacraft/src/open_link.rs`). It runs on a thread of its own, one address at a time, and its
//! answer is told in the status bar: a click while one runs is answered in words and starts no second, and nothing waits for the thread when the program closes. A browser that could not be
//! started is said with the address, and a person's click on those words copies it. With no opener (the browser version), egui's `OpenUrl` opens a new tab.
//!
//! **The activation token** (Linux). A Wayland compositor lets another program take the front only with a token of the window that was clicked (the xdg-activation
//! protocol; on X11 it is a start-up notification id). So on a Linux window the address first waits: the window lets go of any token that came late, asks for a fresh one, and hands
//! the address to the opener with it, or without one after [`TOKEN_WAIT`] (a compositor with no such protocol answers nothing). The opener puts it where the browser reads it. Elsewhere,
//! and in a window with no window system behind it, the address is handed over at once and no word differs.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use diacraft_engine::draw::links::check_opening;
use diacraft_engine::guard;
use egui::{Context, OpenUrl};

use crate::app::DiacraftApp;

/// How an opener failed to open an address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenError {
    /// The opener would not hand the address to the system, and why.
    Refused(String),
    /// The system could not start a browser for it, and why.
    NotStarted(String),
}

/// What hands an address to the system (the desktop app's is `webbrowser`, after `url` has read the address). It may block: the window calls it on a thread of its own.
/// The second argument is the window system's activation token for the click (Linux), or `None`.
pub type UrlOpener = Arc<dyn Fn(&str, Option<&str>) -> Result<(), OpenError> + Send + Sync>;

/// Where an activation token comes from: the window's own (`eframe::Frame`), or a test's.
pub trait ActivationTokens {
    /// Asks for a token. `false`: none can come, so do not wait for one.
    fn request(&mut self) -> bool;
    /// The token that has come, at most once.
    fn take(&mut self) -> Option<String>;
}

/// The window's own. On Linux eframe asks winit for the token and keeps the answer on the frame; elsewhere, and with no window (a test), none can come.
impl ActivationTokens for eframe::Frame {
    fn request(&mut self) -> bool {
        #[cfg(target_os = "linux")]
        if self.winit_window().is_some() {
            self.request_activation_token();
            return true;
        }
        false
    }

    fn take(&mut self) -> Option<String> {
        #[cfg(target_os = "linux")]
        return self.take_activation_token();
        #[cfg(not(target_os = "linux"))]
        None
    }
}

/// How long an address waits for its activation token before it is opened without one. The token comes in one round trip to the compositor.
const TOKEN_WAIT: Duration = Duration::from_millis(500);

/// How often the window looks again at the opener's thread if the thread has not woken it.
const POLL: Duration = Duration::from_millis(250);

/// What the window keeps for opening an address.
#[derive(Default)]
pub(crate) struct LinkOpening {
    /// The desktop's way to open (`with_url_opener`). `None`: egui's `OpenUrl` (the browser version).
    opener: Option<UrlOpener>,
    /// An address that passed the last check and is not yet with the opener: it waits for its activation token.
    waiting: Option<Waiting>,
    /// The address being opened on its thread, until it answers.
    running: Option<Running>,
    /// The words in the status bar that say a browser could not be started, and the address a click on them copies.
    failed: Option<(String, String)>,
    /// A test's source of activation tokens, used instead of the window's.
    tokens: Option<Box<dyn ActivationTokens>>,
}

impl LinkOpening {
    /// Whether an address is on its way to the system: one at a time.
    fn busy(&self) -> bool {
        self.waiting.is_some() || self.running.is_some()
    }
}

struct Waiting {
    url: String,
    /// When the wait for the token ends, on the window's clock; `None` until the token has been asked for.
    until: Option<Duration>,
}

struct Running {
    url: String,
    answer: Receiver<Result<(), OpenError>>,
}

impl DiacraftApp {
    /// Gives the window the way to open a web or mail address. Without one, egui's `OpenUrl` is sent (the browser version opens a new tab).
    #[must_use]
    pub fn with_url_opener(mut self, opener: UrlOpener) -> DiacraftApp {
        self.ui.insert.links_out.opener = Some(opener);
        self
    }

    /// Gives the window another source of activation tokens than its own (a test's stand-in).
    #[must_use]
    pub fn with_activation_tokens(mut self, tokens: Box<dyn ActivationTokens>) -> DiacraftApp {
        self.ui.insert.links_out.tokens = Some(tokens);
        self
    }

    /// Lets `window.followLink` open an address (`--automation-open-links`, Q73 (a)). Only the start of the program calls it.
    #[must_use]
    pub fn with_automation_open_links(mut self) -> DiacraftApp {
        self.automation_open_links = true;
        self
    }

    /// Whether an address is waiting to be handed over, or being opened on its thread. **A caller that waits for an address to open waits on this.**
    pub fn opening_address(&self) -> bool {
        self.ui.insert.links_out.busy() || (self.ui.insert.links_out.opener.is_some() && self.ui.insert.open_url.is_some())
    }

    /// Whether `url` can be handed to the system now: it passes the last check, and none is being opened. → why not, in words.
    pub(crate) fn can_open_address(&self, url: &str) -> Result<(), String> {
        check_opening(url)?;
        if self.ui.insert.links_out.busy() {
            return Err("another address is still being opened: try again when it has opened".to_owned());
        }
        Ok(())
    }

    /// A click on something that opens an address: the person's click opens it, and a click a program sent is refused in words.
    pub(crate) fn click_opens(&mut self, ctx: &Context, url: &str) {
        if self.automated() {
            self.refuse_programs_click(url);
        } else {
            self.open_address(ctx, url);
        }
    }

    /// Says that an address could not be opened. A person in Presentation Mode sees no status bar, so the mode ends first, as it does for a link it refuses (`presentation.rs`).
    fn say_not_opened(&mut self, words: &str) {
        if self.presenting() {
            self.end_presentation();
        }
        self.set_notice(words);
    }

    /// Says that a click a program sent opens no address.
    pub(crate) fn refuse_programs_click(&mut self, url: &str) {
        self.set_notice(&format!("Only a person's click opens an address, so this was not opened: {url}"));
    }

    /// Hands `url` to the system, after the last check (see the module). What refuses it is said in the status bar.
    pub(crate) fn open_address(&mut self, ctx: &Context, url: &str) {
        // Asked while another is being opened: said in words, and a person presenting stays in the mode (a double click on a link is two clicks).
        if self.ui.insert.links_out.busy() {
            self.set_notice("Another address is still being opened: click again when it has opened.");
            return;
        }
        if let Err(why) = self.can_open_address(url) {
            self.say_not_opened(&format!("The address was not opened: {why}."));
            return;
        }
        if self.ui.insert.links_out.opener.is_none() {
            ctx.open_url(OpenUrl::new_tab(url));
            self.ui.insert.last_url = Some(url.to_owned());
            return;
        }
        // `advance_activation` hands it to the opener, in this frame or the next.
        self.ui.insert.links_out.waiting = Some(Waiting { url: url.to_owned(), until: None });
        ctx.request_repaint();
    }

    /// Takes a waiting address a step on: asks the window system for its activation token, and hands it to the opener once the token has come, or the wait is over, or none can come.
    /// Runs before every frame, after what a click asked. `window` gives the tokens, unless a test gave the app another source.
    pub(crate) fn advance_activation(&mut self, ctx: &Context, window: &mut dyn ActivationTokens) {
        let Some(waiting) = &self.ui.insert.links_out.waiting else { return };
        let until = waiting.until;
        let mut own = self.ui.insert.links_out.tokens.take();
        let source: &mut dyn ActivationTokens = match &mut own {
            Some(own) => own.as_mut(),
            None => window,
        };
        let now = self.clock.now();
        // `None`: keep waiting. `Some(token)`: hand it over now, with the token if there is one.
        let ready = match until {
            None => {
                // One that came after its own address had stopped waiting is not this one's.
                drop(source.take());
                if source.request() {
                    if let Some(waiting) = &mut self.ui.insert.links_out.waiting {
                        waiting.until = Some(now.saturating_add(TOKEN_WAIT));
                    }
                    ctx.request_repaint_after(TOKEN_WAIT);
                    None
                } else {
                    Some(None)
                }
            }
            Some(until) => match source.take() {
                Some(token) => Some(Some(token).filter(|token| !token.is_empty())),
                None if now >= until => Some(None),
                None => {
                    ctx.request_repaint_after(until.saturating_sub(now));
                    None
                }
            },
        };
        self.ui.insert.links_out.tokens = own;
        let Some(token) = ready else { return };
        // Said only where a token was asked for, and never with the address or the token.
        if until.is_some() {
            let came = if token.is_some() { "with an activation token" } else { "without an activation token: none came" };
            log::info!("an address is handed to the system {came}");
        }
        if let Some(Waiting { url, .. }) = self.ui.insert.links_out.waiting.take() {
            self.hand_to_opener(ctx, url, token);
        }
    }

    /// Calls the opener on a thread of its own; `advance_open_address` takes its answer.
    fn hand_to_opener(&mut self, ctx: &Context, url: String, token: Option<String>) {
        let Some(opener) = self.ui.insert.links_out.opener.clone() else { return };
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let address = url.clone();
        let spawned = std::thread::Builder::new().name("diacraft-open-address".into()).spawn(move || {
            // An opener that panics could not open it.
            let result = guard::catch_panic(|| opener(&address, token.as_deref())).unwrap_or_else(|why| Err(OpenError::NotStarted(why)));
            // A window that was closed meanwhile has nobody to tell: the send fails and nothing is lost.
            let _ = tx.send(result);
            wake.request_repaint();
        });
        match spawned {
            Ok(_) => self.ui.insert.links_out.running = Some(Running { url, answer: rx }),
            Err(e) => self.say_no_browser(&url, &e.to_string()),
        }
    }

    /// Takes the answer of the opener's thread when it has come. Runs before every frame.
    pub(crate) fn advance_open_address(&mut self, ctx: &Context) {
        let Some(running) = &self.ui.insert.links_out.running else { return };
        let result = match running.answer.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(POLL);
                return;
            }
            Err(TryRecvError::Disconnected) => Err(OpenError::NotStarted("the opener stopped".to_owned())),
        };
        let Some(Running { url, .. }) = self.ui.insert.links_out.running.take() else { return };
        match result {
            Ok(()) => self.ui.insert.last_url = Some(url),
            Err(OpenError::Refused(why)) => self.say_not_opened(&format!("The address was not opened: {why}.")),
            Err(OpenError::NotStarted(why)) => self.say_no_browser(&url, &why),
        }
        ctx.request_repaint();
    }

    /// Says that no browser could be started, with the address, which a click on the words copies. The reason goes to the log.
    fn say_no_browser(&mut self, url: &str, why: &str) {
        log::warn!("no web browser could be started: {why}");
        self.say_not_opened(&format!("No web browser could be started. Click here to copy the address: {url}"));
        self.ui.insert.links_out.failed = self.notice().map(|words| (words.to_owned(), url.to_owned()));
    }

    /// The address a click on the notice `words` copies: when the words say that no browser could be started.
    pub(crate) fn address_to_copy(&self, words: &str) -> Option<&str> {
        self.ui.insert.links_out.failed.as_ref().filter(|(said, _)| said == words).map(|(_, url)| url.as_str())
    }
}
