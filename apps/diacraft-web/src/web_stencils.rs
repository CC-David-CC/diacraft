//! The browser's side of the stencil files: fetching a stencil's file from `stencils/` beside the app when the window asks for it. It exists on `wasm32` only, and is, with `web_assets.rs`,
//! a place that touches the browser. `stencils.rs` holds what does not need a browser (the address, the queue of at most four fetches, the check against the engine's index).
//!
//! **Same origin, and nothing else.** The address is relative to the page's folder (`stencils::address`), so the page's content security policy keeps `connect-src 'self'`, and the request sends
//! nothing. **What is read is bounded and checked.** The size the index gives is what is read: the room for it is asked for with `try_reserve_exact` before the first byte, the body is read in the
//! pieces the browser gives it and stops at that size (one more byte is a failure, and the rest is cancelled), and the whole is held to its SHA-256 where the browser has `crypto.subtle`. The
//! engine checks the size and the SHA-256 again when the window hands it the bytes, whatever this module did: a file that is not the index's is dropped, in words.
//!
//! A failure of any kind is the stencil's: it is [`StencilFetch::Failed`] with the engine's [`Why`], and the window says it in words where the stencil's shapes would be. Nothing here
//! may panic (WebAssembly aborts on a panic): every browser call that can fail is matched.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use diacraft_engine::stencil::store::{Want, Why};
use diacraft_ui_egui::{StencilFetch, StencilHost};
use js_sys::{Reflect, Uint8Array};
use wasm_bindgen::{JsCast as _, JsValue};
use wasm_bindgen_futures::JsFuture;

use crate::stencils::{self, Queue};
use crate::web_files::{call, call_async, describe};

/// Where one stencil's file stands in the page.
enum Slot {
    /// Asked for: in the queue, or on its way.
    Waiting,
    /// Here, until the window has taken it.
    Ready(Arc<[u8]>),
    /// It could not be had.
    Failed(Why),
}

#[derive(Default)]
struct State {
    slots: HashMap<&'static str, Slot>,
    queue: Queue,
    /// The window's context, to wake it when a file has come.
    ctx: Option<egui::Context>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

/// Runs `f` on the page's state. `f` never calls anything that reaches the state again.
fn with<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    // A state that is in use (a call inside a call) is left alone and the work is dropped: the page has one thread, so this is a bug that must not abort.
    STATE.with(|state| state.try_borrow_mut().ok().map(|mut state| f(&mut state)))
}

/// The host the window is given in the browser.
pub struct WebStencils;

impl StencilHost for WebStencils {
    fn want(&self, ctx: &egui::Context, file: &Want) {
        let asked = with(|s| {
            if s.ctx.is_none() {
                s.ctx = Some(ctx.clone());
            }
            if s.slots.contains_key(file.id) {
                return false;
            }
            s.slots.insert(file.id, Slot::Waiting);
            s.queue.want(*file)
        })
        .unwrap_or(false);
        if asked {
            start_what_may();
        }
    }

    fn state(&self, id: &str) -> StencilFetch {
        with(|s| match s.slots.get(id) {
            None | Some(Slot::Waiting) => StencilFetch::Waiting,
            Some(Slot::Ready(bytes)) => StencilFetch::Ready(bytes.clone()),
            Some(Slot::Failed(why)) => StencilFetch::Failed(why.clone()),
        })
        .unwrap_or(StencilFetch::Waiting)
    }

    fn release(&self, id: &str) {
        // The window has what it needs (the engine holds the file, or the failure is shown): the bytes go. A later `want` fetches the file again, from the browser's cache when it has it.
        let _ = with(|s| s.slots.remove(id));
    }
}

/// Starts the fetches the queue has room for.
fn start_what_may() {
    while let Some(Some(want)) = with(|s| s.queue.start()) {
        wasm_bindgen_futures::spawn_local(async move {
            let slot = match fetch(&want).await {
                Ok(bytes) => Slot::Ready(bytes),
                Err(why) => {
                    log::warn!("diacraft-web: the stencil `{}` could not be fetched: {}", want.id, describe_why(&why));
                    Slot::Failed(why)
                }
            };
            let ctx = with(|s| {
                s.slots.insert(want.id, slot);
                s.queue.done(want.id);
                s.ctx.clone()
            })
            .flatten();
            // The window draws what it was waiting for; a place in the queue is free for the next.
            if let Some(ctx) = ctx {
                ctx.request_repaint();
            }
            start_what_may();
        });
    }
}

/// A failure as the console tells it (the window tells it in the engine's words).
fn describe_why(why: &Why) -> String {
    match why {
        Why::Server(status) => format!("the server answered {status}"),
        Why::Network => "the network is not reachable".to_owned(),
        Why::OtherVersion => "the file is not the one this build was made with".to_owned(),
        Why::Memory => "there is no room in the page for it".to_owned(),
        Why::Unreadable(words) => words.clone(),
        other => format!("{other:?}"),
    }
}

/// Fetches the file `want` names, bounded and checked.
async fn fetch(want: &Want) -> Result<Arc<[u8]>, Why> {
    let window = web_sys::window().ok_or_else(|| Why::Unreadable("the page has no window".to_owned()))?;
    let address = stencils::address(want).ok_or(Why::OtherVersion)?;
    let expected = usize::try_from(want.bytes).map_err(|_| Why::OtherVersion)?;
    // Relative to the page: the app's own folder.
    let response: web_sys::Response =
        JsFuture::from(window.fetch_with_str(&format!("./{address}"))).await.map_err(|_| Why::Network)?.dyn_into().map_err(|_| Why::Network)?;
    if !response.ok() {
        return Err(Why::Server(response.status()));
    }
    let body = response.body().ok_or(Why::Network)?;
    let reader = call(body.as_ref(), "getReader", &[]).map_err(|_| Why::Network)?;
    let mut bytes: Vec<u8> = Vec::new();
    bytes.try_reserve_exact(expected).map_err(|_| Why::Memory)?;
    loop {
        let step = call_async(&reader, "read", &[]).await.map_err(|e| {
            log::warn!("diacraft-web: a stencil could not be read ({})", describe(&e));
            Why::Network
        })?;
        let done = Reflect::get(&step, &JsValue::from_str("done")).ok().and_then(|d| d.as_bool()).unwrap_or(true);
        if done {
            break;
        }
        let piece: Uint8Array = Reflect::get(&step, &JsValue::from_str("value")).ok().and_then(|v| v.dyn_into().ok()).ok_or(Why::Network)?;
        let length = usize::try_from(piece.length()).map_err(|_| Why::Network)?;
        let at = bytes.len();
        let to = at.checked_add(length).filter(|to| *to <= expected);
        let Some(to) = to else {
            // More than the index says: the rest is not wanted. `Err` only when the stream is closed already.
            let _ = call_async(&reader, "cancel", &[]).await;
            return Err(Why::OtherVersion);
        };
        // Within what was reserved: no allocation.
        bytes.resize(to, 0);
        let Some(room) = bytes.get_mut(at..to) else { return Err(Why::OtherVersion) };
        piece.copy_to(room);
    }
    let digest = match crate::web_assets::digest(&window, &bytes).await {
        Ok(found) => found,
        // The browser has the means and they failed: the download is not vouched for.
        Err(words) => return Err(Why::Unreadable(format!("its file could not be checked ({words})"))),
    };
    if digest.is_none() {
        log::warn!(
            "diacraft-web: the browser has no crypto.subtle (the page is not served over https): the stencil `{}` was checked by its length and by the engine",
            want.id
        );
    }
    stencils::verdict(want, bytes.len(), digest)?;
    Ok(Arc::from(bytes))
}
