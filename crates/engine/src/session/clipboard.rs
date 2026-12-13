//! The session's side of the system clipboard. The window moves bytes; what a system paste gives is decided here.
//!
//! Our rule. **A system paste takes what the system clipboard holds.** The session's own copy stands in for it only when it is that very copy:
//! the shapes the window put there and the clipboard took ([`Session::clipboard_offered`], [`Session::clipboard_published`]) or the shapes it last read from
//! it, with no copy or other drawing since. The same shapes found there again are then pasted from the session's copy, a step on; other shapes, or the same
//! after a copy of the session's, replace the session's copy and are pasted. Something else there, or nothing, is no shapes: nothing is pasted. A clipboard
//! that holds something and did not give it is said, and nothing is pasted. Only where there is no system clipboard to ask does a system paste take the
//! session's copy. **A read that is refused changes nothing**: neither the drawing nor the session's copy.

use std::hash::{BuildHasher, RandomState};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

use diacraft_doc::Shape;
use serde_json::json;

use super::Session;
use crate::cmd;
use crate::draw::{self, Clipboard};
use crate::error::{Result, failed, internal, shown_panic};
use crate::external::External;
use crate::guard;

/// What the system clipboard holds, as a window found it.
#[derive(Clone, Copy, Debug)]
pub enum ClipboardOffer<'a> {
    /// What this program wrote there last is there still, by the clipboard's own word: nothing was read. Only for a session whose copy is that one
    /// ([`Session::holds_published_copy`]).
    Own,
    /// The bytes of the shapes format, which may be followed by bytes that are not part of it.
    Shapes(&'a [u8]),
    /// Something that is not DiaCraft shapes.
    Other,
    /// Nothing.
    Empty,
    /// It holds something and did not give it (another program holds it, it did not answer in time, it is too large), in words.
    Unreadable(&'a str),
    /// There is no system clipboard to ask.
    Unavailable,
    /// What another program put there, read and checked: `edit.paste_external` puts it on the page.
    External(&'a Arc<External>),
    /// What another program put there, refused, in words: nothing is pasted.
    Refused(&'a str),
}

/// The session's copy, for a window to put on the system clipboard.
#[derive(Clone, Debug)]
pub struct CopiedShapes {
    /// The shapes in their format, or the marker of a copy that stays with the session.
    pub fragment: Vec<u8>,
    /// Why the shapes did not go into the format, when they did not, in words.
    pub not_carried: Option<String>,
}

/// What the session did with an offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Received {
    /// The session's copy is what a paste takes.
    Local,
    /// The offer's shapes are the session's copy now: paste them.
    Replaced,
    /// The system clipboard holds nothing DiaCraft pastes: paste nothing.
    Stale,
    /// The offer's content waits for `edit.paste_external`.
    External,
}

/// The middle of what the last paste of another program's content made, in paper inches: `None` before the first.
pub(crate) type LastPaste = Option<(f64, f64)>;

/// What a window read from another program, and where its last paste put it.
#[derive(Clone)]
pub(super) struct Incoming {
    content: Arc<External>,
    last: LastPaste,
}

/// What Paste as Hyperlink last made a link to, and how often in a row.
#[derive(Clone)]
pub(super) struct Linked {
    address: Arc<str>,
    pastes: u32,
}

/// The shapes the session last put on the system clipboard or read from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Mark {
    /// Their length and a hash of them under a key of this process: other shapes have another.
    digest: (usize, u64),
    /// Whether the session's copy is these shapes still: no copy and no other drawing since.
    current: bool,
    /// Whether the system clipboard holds them as far as the session was told: it took them, or gave them.
    published: bool,
}

/// A key of this process, which nothing outside it knows.
fn key() -> &'static RandomState {
    static KEY: OnceLock<RandomState> = OnceLock::new();
    KEY.get_or_init(RandomState::new)
}

/// The length and the hash of the fragment at the head of `bytes`.
fn digest(fragment: &[u8]) -> (usize, u64) {
    (fragment.len(), key().hash_one(fragment))
}

/// A number no other marker of this process or of another is likely to have.
fn fresh() -> u64 {
    static MADE: AtomicU64 = AtomicU64::new(0);
    key().hash_one(MADE.fetch_add(1, Ordering::Relaxed))
}

/// The fragment of `bytes` without what follows it, or why they are not shapes.
fn fragment_of(bytes: &[u8]) -> Result<&[u8]> {
    diacraft_native::fragment::delimited(bytes).map_err(|why| failed("edit.paste", why.to_string()))
}

impl Session {
    /// The session's copy in the shapes format, for a window to put on the system clipboard: `None` with nothing copied. A copy that cannot be written in it (it
    /// holds an embedded object only its drawing's file keeps, or it is too large) is given as the marker of that copy, with why, so that the system clipboard
    /// still says which copy it was given and the session pastes it as before.
    pub fn clipboard_fragment(&self) -> Result<Option<CopiedShapes>> {
        let Some(clipboard) = self.clipboard().filter(|c| !c.is_empty()) else { return Ok(None) };
        match guard::catch_panic(|| clipboard.to_fragment()) {
            Ok(Ok(fragment)) => Ok(Some(CopiedShapes { fragment, not_carried: None })),
            Ok(Err(problem)) => Ok(Some(CopiedShapes { fragment: diacraft_native::fragment::marker(fresh()), not_carried: Some(problem.message) })),
            Err(panic) => {
                self.note_panic();
                Err(internal("edit.copy", shown_panic(&panic)))
            }
        }
    }

    /// The pictures of the session's copy, for a window to put on the system clipboard with it: `None` with nothing copied, or a copy read from another drawing.
    pub fn clipboard_picture(&self) -> Option<draw::ClipboardPicture> {
        self.clipboard().filter(|c| !c.is_empty()).and_then(Clipboard::picture)
    }

    /// The pictures of the whole page `page`, as they are now, for Copy Page as Picture (`window.copyPagePicture`): the page on its paper with its
    /// backgrounds behind it, whatever the page holds and whatever is selected, a background page and an empty page included. **No copy is made**: the session's clipboard, the
    /// drawing, the undo steps and the copy count are as they were, and the system clipboard is the window's to write. Refused in words when no drawing is open or no page has the id.
    pub fn page_picture(&self, page: u32) -> Result<draw::ClipboardPicture> {
        const ID: &str = "window.copyPagePicture";
        let doc = self.document().ok_or_else(|| failed(ID, "no document open"))?;
        draw::ClipboardPicture::of_page(doc, page).ok_or_else(|| failed(ID, format!("no page has id {page}")))
    }

    /// The window is putting `fragment`, the session's copy, on the system clipboard. Bytes that are not the shapes format, or its marker, are refused in words.
    pub fn clipboard_offered(&mut self, fragment: &[u8]) -> Result<()> {
        let fragment = fragment_of(fragment)?;
        self.mark = Some(Mark { digest: digest(fragment), current: true, published: false });
        Ok(())
    }

    /// The system clipboard took `fragment`, which the window was putting there. Bytes that are not the shapes format, or its marker, are refused in words.
    pub fn clipboard_published(&mut self, fragment: &[u8]) -> Result<()> {
        let fragment = fragment_of(fragment)?;
        let digest = digest(fragment);
        if let Some(mark) = self.mark.as_mut()
            && mark.digest == digest
        {
            mark.published = true;
        }
        Ok(())
    }

    /// Whether the session's copy is the very one the system clipboard took or gave, so that a window that finds there what it wrote last need not read it.
    /// The shapes a cut of `ids` on `page` would take off, each with all inside it, as they are now; refused as the cut would be. The drawing is not changed:
    /// a window that copies first asks this before and after the system clipboard takes the copy.
    pub fn cut_takes(&mut self, page: u32, ids: &[u32]) -> Result<Vec<Arc<Shape>>> {
        const ID: &str = "edit.cut";
        // The registry refuses a shape on a locked layer before the command runs, so it is asked here too.
        if let Some(spec) = cmd::find_command(ID) {
            cmd::locked::refuse(self, spec, &json!({"ids": ids, "page": page}))?;
        }
        let Some(doc) = self.document() else { return Err(failed(ID, "no document open")) };
        match guard::catch_panic(|| draw::cut_takes(doc, page, ids)) {
            Ok(takes) => takes.map_err(|problem| problem.into_engine(ID)),
            Err(panic) => {
                self.note_panic();
                Err(internal(ID, shown_panic(&panic)))
            }
        }
    }

    pub fn holds_published_copy(&self) -> bool {
        self.clipboard().is_some() && self.mark.is_some_and(|mark| mark.current && mark.published)
    }

    /// How many copies and cuts the session has made: a window that waits on the system clipboard drops what it waits for when this moves.
    pub fn copy_serial(&self) -> u64 {
        self.copies
    }

    /// How many drawings the session has had (a new or an opened one counts): a window drops a paste that waits for another drawing.
    pub fn document_serial(&self) -> u64 {
        self.documents
    }

    /// Takes what the system clipboard holds before a paste: the session's copy stands in for it, or the offer's shapes become it, or it
    /// holds no shapes. The drawing is not changed.
    pub fn receive_clipboard(&mut self, offer: ClipboardOffer<'_>) -> Result<Received> {
        // What a read of the offer holds is on the session's budget (a foreign drawing's hold is made on the current one).
        let _budget = self.budget.enter();
        let before = (self.state.clone(), self.mark);
        match guard::catch_panic(|| self.take_offer(offer)) {
            Ok(result) => result,
            Err(panic) => {
                (self.state, self.mark) = before;
                self.note_panic();
                Err(internal("edit.paste", shown_panic(&panic)))
            }
        }
    }

    fn take_offer(&mut self, offer: ClipboardOffer<'_>) -> Result<Received> {
        let Some(state) = self.state.as_ref() else { return Err(failed("edit.paste", "no document open")) };
        let current = state.clipboard.is_some() && self.mark.is_some_and(|mark| mark.current);
        match offer {
            ClipboardOffer::Own if current => {
                self.done_with_incoming();
                Ok(Received::Local)
            }
            ClipboardOffer::Own => Err(failed("edit.paste", "the session holds no copy that stands in for what the system clipboard holds")),
            ClipboardOffer::Unavailable => {
                self.done_with_incoming();
                Ok(Received::Local)
            }
            ClipboardOffer::Other | ClipboardOffer::Empty => {
                self.done_with_incoming();
                // Something else there, or nothing, is not the copy this session put there.
                if let Some(mark) = self.mark.as_mut() {
                    mark.published = false;
                }
                Ok(Received::Stale)
            }
            ClipboardOffer::External(content) => {
                let before = self.state.as_mut().and_then(|state| state.incoming.take());
                Ok(self.take_external(content, before))
            }
            // A read that is refused changes nothing, what waited for another program included.
            ClipboardOffer::Refused(why) => Err(failed("edit.paste", format!("nothing was pasted: {}", crate::text::shown(why, 300)))),
            ClipboardOffer::Unreadable(why) => {
                Err(failed("edit.paste", format!("the system clipboard could not be read: {}", crate::text::shown(why, 200))))
            }
            ClipboardOffer::Shapes(bytes) => {
                let fragment = fragment_of(bytes)?;
                let digest = digest(fragment);
                if current && self.mark.is_some_and(|mark| mark.digest == digest) {
                    self.done_with_incoming();
                    return Ok(Received::Local);
                }
                let reservation = self.budget.reserve_read_brief();
                let limits = diacraft_native::Limits {
                    max_memory: reservation.bytes().min(crate::nativefile::open::READ_BUDGET),
                    ..diacraft_native::fragment::limits()
                };
                let clipboard = Clipboard::from_fragment(fragment, &limits).map_err(|problem| problem.into_engine("edit.paste"))?;
                if let Some(state) = self.state.as_mut() {
                    state.incoming = None;
                    state.clipboard = Some(clipboard);
                    self.mark = Some(Mark { digest, current: true, published: true });
                }
                Ok(Received::Replaced)
            }
        }
    }

    /// What was received before is done with: only this answer's content waits to be pasted.
    fn done_with_incoming(&mut self) {
        if let Some(state) = self.state.as_mut() {
            state.incoming = None;
        }
    }

    /// What waits for `edit.paste_external`: what a window received from another program, and where its last paste put it.
    pub(crate) fn incoming(&self) -> Option<(Arc<External>, LastPaste)> {
        self.state.as_ref().and_then(|s| s.incoming.as_ref()).map(|held| (Arc::clone(&held.content), held.last))
    }

    /// How often a link to `address` was pasted in a row, the last thing Paste as Hyperlink made: the steps the next one goes.
    pub(crate) fn link_pastes(&self, address: &str) -> u32 {
        self.state.as_ref().and_then(|s| s.linked.as_ref()).filter(|held| &*held.address == address).map_or(0, |held| held.pastes)
    }

    /// A link to `address` was pasted once more.
    pub(crate) fn pasted_link(&mut self, address: &str) {
        let pastes = self.link_pastes(address).saturating_add(1);
        if let Some(state) = self.state.as_mut() {
            state.linked = Some(Linked { address: Arc::from(address), pastes });
        }
    }

    /// What was received is pasted once more, its middle at `centre` (paper inches).
    pub(crate) fn pasted_incoming(&mut self, centre: (f64, f64)) {
        if let Some(held) = self.state.as_mut().and_then(|s| s.incoming.as_mut()) {
            held.last = Some(centre);
        }
    }

    /// Keeps what another program put on the system clipboard for `edit.paste_external`; `before` is what waited until now.
    fn take_external(&mut self, content: &Arc<External>, before: Option<Incoming>) -> Received {
        // The same content again is a further paste of it.
        let last = before.filter(|held| held.content == *content).and_then(|held| held.last);
        if let Some(state) = self.state.as_mut() {
            state.incoming = Some(Incoming { content: Arc::clone(content), last });
        }
        // The system clipboard holds another program's data: what this session put there is gone from it.
        if let Some(mark) = self.mark.as_mut() {
            mark.published = false;
        }
        Received::External
    }

    /// Puts `clipboard`, what a copy or a cut took, aside (or empties it). Not an undo step: the document is not changed.
    pub(crate) fn set_clipboard(&mut self, clipboard: Option<Clipboard>) {
        if let Some(state) = self.state.as_mut() {
            state.clipboard = clipboard;
            self.copies = self.copies.wrapping_add(1);
            if let Some(mark) = self.mark.as_mut() {
                mark.current = false;
            }
        }
    }

    /// A copy that is not the session's is on its way to the system clipboard (`edit.copy_drawio`, or a window's copy of selected label text): what the session
    /// put there is no longer what it holds, and a copy still on its way is overtaken. The session's own copy is kept.
    pub fn clipboard_handed_over(&mut self) {
        if self.state.is_some() {
            self.copies = self.copies.wrapping_add(1);
        }
        if let Some(mark) = self.mark.as_mut() {
            mark.published = false;
        }
    }

    /// Puts back the session's copy as a paste leaves it, pasted once more: the same copy.
    pub(crate) fn set_pasted_clipboard(&mut self, clipboard: Clipboard) {
        if let Some(state) = self.state.as_mut() {
            state.clipboard = Some(clipboard);
        }
    }

    /// Another drawing took the session's: its copy went with the drawing, and nothing stands in for the system clipboard.
    pub(super) fn clipboard_goes_with_the_drawing(&mut self) {
        self.documents = self.documents.wrapping_add(1);
        if let Some(mark) = self.mark.as_mut() {
            mark.current = false;
        }
    }
}
