//! The system clipboard a host gives the window (CLIP.LIB): the desktop app's, which holds one item in several formats where egui carries a text or an
//! image, and says what it holds.
//!
//! A copy hands it one [`Item`] (`offer.rs`): the shapes in DiaCraft's format, the browser's custom format of them with its map, the pictures of the copy
//! (`picture.rs`), and the labels' text when the copy is text alone. A copy that holds shapes or a picture offers no plain text (the item 6,
//! the owner's ruling of 2026-11-29). A paste asks it
//! what it holds. **Neither blocks the window**: a put that cannot end at once goes on and is polled ([`Put::Running`]), and a read is always polled. With no host
//! (the browser, a test), or when the host cannot take the item, the labels go through egui as they did. A text field's own Copy and Paste are egui's, never the
//! host's, with one exception: Copy and Cut of selected characters in a shape's text box hand the host their rich form beside the plain text (`label_text.rs`,
//! `edit/text_copy.rs`). The window's side is `window.rs`.

use std::sync::Arc;

use diacraft_clipboard::{Item, Written};
use diacraft_engine::external::External;

use crate::app::DiacraftApp;

mod external;
mod label_text;
mod offer;
mod paste_offer;
mod picture;
mod read_time;
mod special;
mod window;

pub use picture::{cf_html, dib_v5, html_document, picture_cap, tiff_rgba};

pub use label_text::text_item;
pub use offer::{
    MAX_MAP_BYTES, MAX_WEB_COPY, OfferRead, Platform, Want, read_offer, read_offer_on, shapes_format, shapes_item, web_data_format, web_map,
    web_map_find, web_map_format,
};
pub use offer::{copy_item, page_picture_item};
pub use special::{Listed, OneRead, PasteFormat, Snapshot, list_formats, list_formats_on, paste_format_words, read_format, read_format_on};
pub(crate) use window::{Ask, Board, Cut, PageCopy, SystemCopy};

/// Wakes the window once an answer can be had. Called once, from any thread.
pub type Wake = Box<dyn FnOnce() + Send>;

/// What the system clipboard holds, as a host found it (`Session::receive_clipboard` says what a paste does with it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShapesOffer {
    /// What this program wrote last is there still, by the clipboard's own word: nothing was read.
    Own,
    /// The bytes of the shapes format.
    Shapes(Vec<u8>),
    /// Something that is not DiaCraft shapes.
    Other,
    /// Nothing.
    Empty,
    /// It holds something and did not give it, in words.
    Unreadable(String),
    /// There is no system clipboard to ask.
    Unavailable,
    /// What another program put there, read and checked.
    External(Arc<External>),
    /// What another program put there, refused or holding nothing DiaCraft pastes, in words.
    Refused(String),
}

/// How a put began.
pub enum Put {
    /// The item is there.
    Done(Written),
    /// It is not, and nothing of it will be claimed later; in words, why.
    Failed(String),
    /// It is on its way: how it ends is not known yet.
    Running(Box<dyn PendingPut>),
}

/// A put on its way.
pub trait PendingPut {
    /// How it ended, once; `None` until then. An `Err` is final: nothing of the item is claimed after it.
    fn poll(&mut self) -> Option<Result<Written, String>>;
    /// Gives it up: a put that has not begun never reaches the system clipboard. One under way goes on.
    fn cancel(&mut self);
}

/// An answer on its way (Paste Special's list of formats, and its read of one).
pub trait PendingAnswer<T> {
    /// The answer, once; `None` until then.
    fn poll(&mut self) -> Option<T>;
}

/// A read on its way.
pub trait PendingOffer {
    /// What the clipboard holds, once; `None` until then.
    fn poll(&mut self) -> Option<ShapesOffer>;
}

/// A system clipboard that takes one item in several formats and says what it holds. Both calls come on the window's thread and return within a short, bounded
/// time.
pub trait SystemClipboard {
    /// Puts `item` on the system clipboard, replacing what it holds; `wake` is called when a put still running has ended.
    fn put(&mut self, item: Item, wake: Wake) -> Put;

    /// Starts a read of the shapes the clipboard holds; `trust_own`: the window holds the very copy it last put there, so that the clipboard's word that it holds
    /// it still ([`ShapesOffer::Own`]) is enough. `None` when this host cannot read: the window pastes its session's copy.
    fn read_shapes(&mut self, trust_own: bool, wake: Wake) -> Option<Box<dyn PendingOffer>>;

    /// Whether this host lists the formats the clipboard holds and reads one of them alone, for Paste Special: not a host that cannot (the browser's).
    fn lists_formats(&self) -> bool {
        false
    }

    /// Starts a listing of the formats the clipboard holds that a paste reads (`special.rs`, [`list_formats`]); `wake` is called when it has ended. `None`
    /// when this host cannot list.
    fn list_formats(&mut self, _wake: Wake) -> Option<Box<dyn PendingAnswer<Result<Listed, String>>>> {
        None
    }

    /// Starts a read of `format` alone ([`read_format`]). With `snapshot`, the clipboard as it was listed, a clipboard that changed since gives
    /// [`OneRead::Changed`]. `None` when this host cannot read one format.
    fn read_format(&mut self, _format: PasteFormat, _snapshot: Option<Snapshot>, _wake: Wake) -> Option<Box<dyn PendingAnswer<OneRead>>> {
        None
    }

    /// Whether the page raised a paste since the last frame that the window, and not a text field, takes (the browser's paste event, which eframe
    /// turns into a paste only when it holds text). Asked once at the start of each frame; what the host read of that paste is what the next
    /// [`SystemClipboard::read_shapes`] of the same frame reads. A desktop's paste comes as a key or as egui's event: none.
    fn take_page_paste(&mut self) -> bool {
        false
    }

    /// Whether the drawing takes the clipboard's keys, as the frame that just ended left the window (no text field, box, sheet, question or File view has
    /// them). Told at the end of each frame: a page decides with it whose a paste that comes before the next frame is. A desktop has nothing to do with it.
    fn drawing_takes_clipboard(&mut self, takes: bool) {
        let _ = takes;
    }
}

impl DiacraftApp {
    /// A window whose Copy and Cut put their item on `clipboard`, and whose Paste asks it.
    pub fn with_system_clipboard(mut self, clipboard: Box<dyn SystemClipboard>) -> DiacraftApp {
        self.system_clipboard = Some(clipboard);
        self
    }

    /// A window whose window system gives the clipboard's keys as keys (a desktop host that asks its toolkit for that), which it takes itself (`window.rs`).
    pub fn with_raw_clipboard_keys(mut self) -> DiacraftApp {
        self.board.raw_keys = true;
        self
    }

    /// A window whose copies offer the formats of `platform`'s clipboard, in its order, and not this system's: a test of another system's item through a
    /// host of its own.
    pub fn with_copy_platform(mut self, platform: Platform) -> DiacraftApp {
        self.board.copy_platform = Some(platform);
        self
    }
}
