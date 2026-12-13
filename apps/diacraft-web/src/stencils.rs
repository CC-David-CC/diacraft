//! The stencil files the web build fetches (of the stencils-on-demand design): what is decided without a browser.
//!
//! A built-in stencil outside the basic set is one file, `stencils/<id>.<16 hex digits of its SHA-256>.diacraft-stencil`, beside the app. The engine's index says its name, size and SHA-256
//! (`diacraft_engine::stencil::store::Want`); the page fetches it, bounded and checked, and hands it to the window (`web_stencils`, `wasm32` only). **The address names no domain**: it is
//! relative to the page's folder, so the page's content security policy keeps `connect-src 'self'`. What the index says is the program's own, and the name is judged all the same.
//!
//! * [`address`] is the file's address, or none when its name is not a plain file name of the folder.
//! * [`Queue`] keeps at most [`MOST_AT_ONCE`] fetches running and the others waiting, in the order they were asked for.
//! * [`verdict`] holds a download to the index's size and SHA-256: any difference is the same failure, "from another version of DiaCraft, or damaged" ([`Why::OtherVersion`]), and the bytes are
//!   dropped.

use std::collections::VecDeque;

use diacraft_engine::stencil::store::{Want, Why};

pub use diacraft_ui_egui::MOST_AT_ONCE;

/// The folder of the site, beside the app, that holds the stencil files.
pub const STENCIL_DIR: &str = "stencils/";

/// The extension of a stencil file.
const EXTENSION: &str = ".diacraft-stencil";

/// Whether `name` is a plain stencil file name: letters, digits, `.`, `-` and `_` and the extension, no folder, no name that starts with a dot, nothing that could leave the folder or name
/// another site.
pub fn is_stencil_file(name: &str) -> bool {
    name.len() <= 128
        && name.len() > EXTENSION.len()
        && name.ends_with(EXTENSION)
        && !name.starts_with('.')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        && !name.contains("..")
}

/// The address of the file `want` names, from the page's folder: `stencils/<name>`. `None` when the name is not [`is_stencil_file`].
pub fn address(want: &Want) -> Option<String> {
    is_stencil_file(want.name).then(|| format!("{STENCIL_DIR}{}", want.name))
}

/// Whether what was fetched is the file the index holds: `got` bytes whose SHA-256 is `digest` (`None` where the browser has no `crypto.subtle`, and the size alone is checked). Any
/// difference is [`Why::OtherVersion`].
pub fn verdict(want: &Want, got: usize, digest: Option<[u8; 32]>) -> Result<(), Why> {
    if u64::try_from(got).ok() != Some(want.bytes) {
        return Err(Why::OtherVersion);
    }
    match (digest, crate::assets::hex32(want.sha256)) {
        (Some(digest), Some(expected)) if digest != expected => Err(Why::OtherVersion),
        (Some(_), None) => Err(Why::OtherVersion),
        _ => Ok(()),
    }
}

/// The fetches of the stencil files: at most [`MOST_AT_ONCE`] run, and the others wait in order.
#[derive(Debug, Default)]
pub struct Queue {
    running: Vec<&'static str>,
    waiting: VecDeque<Want>,
}

impl Queue {
    /// Asks for `want`. → whether it was taken: a file that is running or waiting already is not asked for twice.
    pub fn want(&mut self, want: Want) -> bool {
        if self.running.contains(&want.id) || self.waiting.iter().any(|waiting| waiting.id == want.id) {
            return false;
        }
        self.waiting.push_back(want);
        true
    }

    /// The next fetch to start, if there is room for one: it counts as running from now.
    pub fn start(&mut self) -> Option<Want> {
        if self.running.len() >= MOST_AT_ONCE {
            return None;
        }
        let next = self.waiting.pop_front()?;
        self.running.push(next.id);
        Some(next)
    }

    /// The fetch of `id` has ended, well or not: its place is free.
    pub fn done(&mut self, id: &str) {
        self.running.retain(|running| *running != id);
    }

    /// How many fetches run now.
    pub fn running(&self) -> usize {
        self.running.len()
    }

    /// How many wait for a place.
    pub fn waiting(&self) -> usize {
        self.waiting.len()
    }
}
