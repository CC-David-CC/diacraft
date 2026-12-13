//! The page's clipboard: the window's system clipboard in the browser. It exists on `wasm32` only; what it decides without a browser is in
//! `clipboard.rs` (there), where the tests run on the desktop.
//!
//! **Copy and Cut.** eframe's web runner runs the window's frame inside the browser's `copy` and `cut` events (Safari lets a page write only then); a
//! listener of ours on the window, in the capture phase, notes the event first. The frame's put (`SystemClipboard::put`) sets the event's marked HTML (and its
//! plain text, only when the copy is text), which the browser writes when the event ends, and in the same user action writes one item through the asynchronous
//! Clipboard API with every type the browser says it supports (`ClipboardItem.supports`, or the three sure types where a browser cannot say): the shapes as
//! `web application/x-diacraft-shapes`, SVG, PNG and HTML. **A copy that holds shapes offers no plain text** (owner ruling): its labels
//! travel in the HTML and in DiaCraft's own format, and plain text is offered only when the copy is text, as from a text box being edited (selected characters of a shape's text go with the HTML of their runs). That item takes
//! the event's place when the browser lets it. A Copy from the ribbon or a menu has no event: the item alone is written, within the click's user activation.
//! Neither can be called back: a newer copy goes on top.
//!
//! **Paste.** The browser's `paste` event holds the clipboard's plain text, HTML and pictures (as files) for as long as the event lasts, and nothing of a
//! custom format; eframe makes a paste of it only when it holds text. So while the drawing takes the clipboard's keys (the window says so after each frame),
//! a listener of ours on the window, in the capture phase, takes the event's data (the text as the browser's own strings, the files as handles, nothing
//! copied yet), stops the event, and raises a paste the next frame takes; eframe never sees it, so one paste is never two. When a text field has the
//! keys, the event goes on to eframe and the field. The frame's read (`SystemClipboard::read_shapes`) takes what the clipboard holds by `clipboard::resolve`,
//! reading the asynchronous API only where that rule says. A Paste from the ribbon or a menu has no event: the asynchronous API is read, and a browser
//! that has none (an old one, or a page that is not secure) pastes the window's own copy, as the web build always did.
//!
//! **Nothing leaves the page** but what the person copies, to the browser's clipboard. WebAssembly aborts on a panic, so nothing here may panic: every
//! browser call that can fail is matched, and its failure is words for the person or a line in the console.

use std::cell::RefCell;
use std::rc::Rc;

use diacraft_clipboard::{ClipboardError, Item, WRITE_BUDGET, Written};
use diacraft_ui_egui::SystemClipboard;
use diacraft_ui_egui::system_clipboard::{PendingOffer, PendingPut, Put, ShapesOffer, Wake};
use js_sys::{Array, Function, JsString, Object, Promise, Reflect, Uint8Array};
use wasm_bindgen::{JsCast as _, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Blob, BlobPropertyBag, ClipboardEvent, DataTransfer, Event, File};
use web_time::Instant;

use crate::clipboard::{self, AsyncClipboard, MARK_SCAN, MAX_TYPES, Part, Source, WritePlan};
use crate::web_files::{call, call_async, describe};
use crate::web_page::{listen, property};

/// The most files of a paste event that are looked at.
const MAX_FILES: u32 = 16;

/// What the page holds of its clipboard.
#[derive(Default)]
struct State {
    /// The window's context, to ask for a frame when a paste is raised.
    ctx: Option<egui::Context>,
    /// The last `copy` or `cut` event: the frame eframe runs inside it writes to it while it is being dispatched.
    event: Option<ClipboardEvent>,
    /// Whether the drawing takes the clipboard's keys, as the last frame left the window.
    drawing: bool,
    /// A paste event's data, raised and not yet taken by a frame.
    raised: Option<Snapshot>,
    /// The paste event's data the frame took, for its read; dropped at the frame's end.
    taken: Option<Snapshot>,
    /// The mark of the last copy this page wrote.
    own: Option<u64>,
    /// How many marks the page has made: a part of the next.
    marks: u64,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

/// Runs `f` on the page's clipboard state. `f` never calls anything that reaches the state again.
fn with<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    // A state that is in use (a call inside a call) is left alone and the work is dropped: the page has one thread, so this is a bug that must not abort.
    STATE.with(|state| state.try_borrow_mut().ok().map(|mut state| f(&mut state)))
}

fn window() -> Option<web_sys::Window> {
    web_sys::window()
}

/// The browser's asynchronous clipboard (`navigator.clipboard`), in a secure page only.
fn async_clipboard() -> Option<JsValue> {
    let window = window()?;
    if !window.is_secure_context() {
        return None;
    }
    property(&JsValue::from(window.navigator()), "clipboard")
}

/// Whether `target` has the method `name`.
fn has_function(target: &JsValue, name: &str) -> bool {
    property(target, name).is_some_and(|f| f.is_function())
}

/// The browser's `ClipboardItem`, where it has one.
fn clipboard_item_class() -> Option<Function> {
    property(&js_sys::global().into(), "ClipboardItem")?.dyn_into::<Function>().ok()
}

/// Whether the page can write an item through the asynchronous API.
fn can_write() -> bool {
    async_clipboard().is_some_and(|c| has_function(&c, "write")) && clipboard_item_class().is_some()
}

/// Whether the browser says an item may hold `kind`; a browser that cannot say takes the sure types.
fn supports(kind: &str) -> bool {
    let Some(class) = clipboard_item_class() else { return false };
    let class = JsValue::from(class);
    if !has_function(&class, "supports") {
        return clipboard::SURE_TYPES.contains(&kind);
    }
    call(&class, "supports", &[JsValue::from_str(kind)]).ok().and_then(|answer| answer.as_bool()).unwrap_or(false)
}

/// A mark no other copy of this page has, and one another page is unlikely to have.
fn fresh_mark() -> u64 {
    let made = with(|s| {
        s.marks = s.marks.wrapping_add(1);
        s.marks
    })
    .unwrap_or_default();
    // `as` saturates and makes a NaN 0: a random number in [0, 1) becomes 32 bits.
    let half = || (js_sys::Math::random() * 4_294_967_296.0) as u64;
    (half() << 32 | half()) ^ made
}

fn wake() {
    if let Some(Some(ctx)) = with(|s| s.ctx.clone()) {
        ctx.request_repaint();
    }
}

/// The bytes of `text`, refused past `cap` before they are copied out of the browser: a character is never fewer bytes in UTF-8 than in UTF-16.
fn string_bytes(text: &JsString, cap: usize) -> Result<Vec<u8>, ClipboardError> {
    if usize::try_from(text.length()).map_or(true, |units| units > cap) {
        return Err(ClipboardError::TooLarge { limit: cap });
    }
    let text = text.as_string().ok_or_else(|| ClipboardError::Failed("the browser gave no text".to_owned()))?;
    if text.len() > cap {
        return Err(ClipboardError::TooLarge { limit: cap });
    }
    Ok(text.into_bytes())
}

/// The bytes of `blob`, refused past `cap` before they are read.
async fn blob_bytes(blob: &Blob, cap: usize) -> Result<Vec<u8>, ClipboardError> {
    // A size that is not a number is refused too.
    if blob.size().partial_cmp(&(cap as f64)).is_none_or(|order| order.is_gt()) {
        return Err(ClipboardError::TooLarge { limit: cap });
    }
    let buffer = call_async(blob, "arrayBuffer", &[]).await.map_err(|e| ClipboardError::Failed(describe(&e)))?;
    let bytes = Uint8Array::new(&buffer);
    if usize::try_from(bytes.length()).map_or(true, |length| length > cap) {
        return Err(ClipboardError::TooLarge { limit: cap });
    }
    Ok(bytes.to_vec())
}

/// What a paste event held, taken while it lasted: its strings as the browser's own and its files as handles, so that nothing is copied into the program
/// before a read asks for it within its cap.
#[derive(Clone, Default)]
struct Snapshot {
    types: Vec<String>,
    strings: Vec<(String, JsString)>,
    files: Vec<(String, File)>,
    mark: Option<u64>,
}

/// Takes the data of a paste event.
fn snapshot(data: &DataTransfer) -> Snapshot {
    let mut taken = Snapshot::default();
    let listed = data.types();
    for kind in listed.iter().take(MAX_TYPES).filter_map(|kind| kind.as_string()) {
        // Files are listed below by their own types; a type the read would not look at is not taken, nor DiaCraft's shapes, which are bytes that only
        // the asynchronous API gives as they are (an event gives a string).
        if kind == clipboard::SHAPES_TYPE || clipboard::listed(std::slice::from_ref(&kind)).is_empty() {
            continue;
        }
        let Ok(text) = call(data, "getData", &[JsValue::from_str(&kind)]).and_then(|v| v.dyn_into::<JsString>()) else { continue };
        if text.length() == 0 {
            continue;
        }
        if kind == "text/html" {
            let head = text.substring(0, u32::try_from(MARK_SCAN).unwrap_or(u32::MAX));
            taken.mark = head.as_string().and_then(|head| clipboard::mark_of(&head));
        }
        taken.types.push(kind.clone());
        taken.strings.push((kind, text));
    }
    if let Some(files) = data.files() {
        for n in 0..files.length().min(MAX_FILES) {
            let Some(file) = files.get(n) else { continue };
            let kind = file.type_();
            if !kind.is_empty() && !taken.types.contains(&kind) {
                taken.types.push(kind.clone());
                taken.files.push((kind, file));
            }
        }
    }
    taken
}

impl Source for Snapshot {
    fn types(&self) -> Vec<String> {
        self.types.clone()
    }

    async fn load(&self, kind: &str, cap: usize) -> Result<Option<Vec<u8>>, ClipboardError> {
        if let Some((_, text)) = self.strings.iter().find(|(held, _)| held == kind) {
            return string_bytes(text, cap).map(Some);
        }
        match self.files.iter().find(|(held, _)| held == kind) {
            Some((_, file)) => blob_bytes(file, cap).await.map(Some),
            None => Ok(None),
        }
    }

    async fn mark(&self) -> Option<u64> {
        self.mark
    }
}

/// The first item of the asynchronous clipboard.
struct BrowserItem {
    item: JsValue,
    types: Vec<String>,
}

impl BrowserItem {
    /// The blob of `kind`, when the item lists it.
    async fn blob(&self, kind: &str) -> Result<Option<Blob>, ClipboardError> {
        if !self.types.iter().any(|held| held == kind) {
            return Ok(None);
        }
        let blob = call_async(&self.item, "getType", &[JsValue::from_str(kind)]).await.map_err(|e| ClipboardError::Failed(describe(&e)))?;
        blob.dyn_into::<Blob>().map(Some).map_err(|_| ClipboardError::Failed("the browser gave no data".to_owned()))
    }
}

impl Source for BrowserItem {
    fn types(&self) -> Vec<String> {
        self.types.clone()
    }

    async fn load(&self, kind: &str, cap: usize) -> Result<Option<Vec<u8>>, ClipboardError> {
        match self.blob(kind).await? {
            Some(blob) => blob_bytes(&blob, cap).await.map(Some),
            None => Ok(None),
        }
    }

    async fn mark(&self) -> Option<u64> {
        let blob = self.blob("text/html").await.ok().flatten()?;
        let head = blob.slice_with_f64_and_f64(0.0, MARK_SCAN as f64).ok()?;
        let bytes = blob_bytes(&head, MARK_SCAN).await.ok()?;
        clipboard::mark_of(&String::from_utf8_lossy(&bytes))
    }
}

/// The browser's asynchronous clipboard.
struct Browser;

impl AsyncClipboard for Browser {
    type Item = BrowserItem;

    fn can_read(&self) -> bool {
        async_clipboard().is_some_and(|c| has_function(&c, "read"))
    }

    async fn read_granted(&self) -> bool {
        let Some(permissions) = window().and_then(|w| property(&JsValue::from(w.navigator()), "permissions")) else { return false };
        let query = Object::new();
        // `Err` only for an object that cannot be written to; this one was made here.
        let _ = Reflect::set(&query, &JsValue::from_str("name"), &JsValue::from_str("clipboard-read"));
        // A browser that has no such permission (Firefox, Safari) refuses the query: the page then asks no more than the rule says.
        match call_async(&permissions, "query", &[query.into()]).await {
            Ok(status) => property(&status, "state").and_then(|state| state.as_string()).is_some_and(|state| state == "granted"),
            Err(_) => false,
        }
    }

    async fn read(&self) -> Result<Option<BrowserItem>, String> {
        let clipboard = async_clipboard().ok_or_else(|| "this page has no clipboard to read".to_owned())?;
        let items = call_async(&clipboard, "read", &[]).await.map_err(|e| describe(&e))?;
        let Ok(items) = items.dyn_into::<Array>() else { return Err("the browser gave no list of items".to_owned()) };
        let item = items.get(0);
        if item.is_undefined() || item.is_null() {
            return Ok(None);
        }
        let types = property(&item, "types")
            .and_then(|types| types.dyn_into::<Array>().ok())
            .map(|types| types.iter().take(MAX_TYPES).filter_map(|kind| kind.as_string()).collect())
            .unwrap_or_default();
        Ok(Some(BrowserItem { item, types }))
    }
}

/// Sets the event's plain text and HTML; whether one of them was set. The event is cancelled, which is what makes the browser write them.
fn set_event_data(event: &ClipboardEvent, plan: &WritePlan) -> bool {
    let Some(data) = event.clipboard_data() else { return false };
    let mut set = false;
    for (kind, value) in [("text/plain", &plan.text), ("text/html", &plan.html)] {
        if let Some(value) = value {
            match data.set_data(kind, value) {
                Ok(()) => set = true,
                Err(e) => log::warn!("diacraft-web: the copy's {kind} was not set: {}", describe(&e)),
            }
        }
    }
    if set {
        event.prevent_default();
    }
    set
}

/// A blob of `bytes` of type `kind`.
fn blob(bytes: &[u8], kind: &str) -> Result<Blob, String> {
    let parts = Array::new();
    parts.push(&Uint8Array::from(bytes));
    let options = BlobPropertyBag::new();
    options.set_type(kind);
    Blob::new_with_u8_array_sequence_and_options(&parts, &options).map_err(|e| describe(&e))
}

/// Starts the write of an item of `parts` through the asynchronous API: the promise of its end.
fn write_item(parts: &[Part]) -> Result<Promise, String> {
    let class = clipboard_item_class().ok_or_else(|| "this browser has no clipboard items".to_owned())?;
    let clipboard = async_clipboard().ok_or_else(|| "this page has no clipboard to write".to_owned())?;
    let entries = Object::new();
    for part in parts {
        let made = blob(&part.bytes, &part.blob_type)?;
        Reflect::set(&entries, &JsValue::from_str(&part.key), &made).map_err(|e| describe(&e))?;
    }
    let item = Reflect::construct(&class, &Array::of1(&entries)).map_err(|e| describe(&e))?;
    call(&clipboard, "write", &[Array::of1(&item).into()])
        .map_err(|e| describe(&e))?
        .dyn_into::<Promise>()
        .map_err(|_| "the browser did not answer with a promise".to_owned())
}

/// A put whose end is known at once.
fn answered(answer: Result<Written, String>) -> Put {
    match answer {
        Ok(written) => Put::Done(written),
        Err(why) => Put::Failed(why),
    }
}

type Slot<T> = Rc<RefCell<Option<T>>>;

/// A write through the asynchronous API on its way.
struct Writing(Slot<Result<Written, String>>);

impl PendingPut for Writing {
    fn poll(&mut self) -> Option<Result<Written, String>> {
        self.0.try_borrow_mut().ok().and_then(|mut slot| slot.take())
    }

    /// A write the browser has begun cannot be called back: a newer copy goes on top of it.
    fn cancel(&mut self) {}
}

/// A read on its way.
struct Reading(Slot<ShapesOffer>);

impl PendingOffer for Reading {
    fn poll(&mut self) -> Option<ShapesOffer> {
        self.0.try_borrow_mut().ok().and_then(|mut slot| slot.take())
    }
}

/// The page's clipboard, as the window's host.
pub struct WebClipboard;

/// Starts the page's clipboard: the listeners for the browser's `copy`, `cut` and `paste` events, before eframe's (which are on the document).
pub fn install(ctx: &egui::Context) -> WebClipboard {
    let _ = with(|s| s.ctx = Some(ctx.clone()));
    if let Some(window) = window().map(JsValue::from) {
        for name in ["copy", "cut"] {
            listen(&window, name, true, |event| {
                if let Ok(event) = event.dyn_into::<ClipboardEvent>() {
                    let _ = with(|s| s.event = Some(event));
                }
            });
        }
        listen(&window, "paste", true, |event| {
            let Ok(event) = event.dyn_into::<ClipboardEvent>() else { return };
            // A text field has the keys: its paste is eframe's, which gives it the text.
            if !with(|s| s.drawing).unwrap_or(false) {
                return;
            }
            let Some(data) = event.clipboard_data() else { return };
            let taken = snapshot(&data);
            event.prevent_default();
            event.stop_immediate_propagation();
            let _ = with(|s| s.raised = Some(taken));
            wake();
        });
    }
    WebClipboard
}

impl SystemClipboard for WebClipboard {
    fn put(&mut self, mut item: Item, wake: Wake) -> Put {
        let mark = fresh_mark();
        // The copy or cut event being dispatched now, if this frame runs inside one: a Copy from the ribbon has none.
        let event = with(|s| s.event.clone()).flatten().filter(|event| event.event_phase() != Event::NONE);
        let writes = can_write();
        let now = Instant::now();
        let deadline = now.checked_add(WRITE_BUDGET).unwrap_or(now);
        let plan = clipboard::plan(&mut item, mark, &|kind| writes && supports(kind), deadline);
        let event_set = event.as_ref().is_some_and(|event| set_event_data(event, &plan));
        if event_set || (writes && !plan.parts.is_empty()) {
            let _ = with(|s| s.own = Some(mark));
        }
        if !writes || plan.parts.is_empty() {
            return answered(plan.outcome(event_set, None));
        }
        match write_item(&plan.parts) {
            Err(why) => answered(plan.outcome(event_set, Some(&Err(why)))),
            Ok(promise) => {
                let slot: Slot<Result<Written, String>> = Rc::default();
                let filled = Rc::clone(&slot);
                wasm_bindgen_futures::spawn_local(async move {
                    let ended = JsFuture::from(promise).await.map(|_| ()).map_err(|e| describe(&e));
                    if let Err(why) = &ended {
                        log::warn!("diacraft-web: the browser did not take the copy's item: {why}");
                    }
                    if let Ok(mut slot) = filled.try_borrow_mut() {
                        *slot = Some(plan.outcome(event_set, Some(&ended)));
                    }
                    wake();
                });
                Put::Running(Box::new(Writing(slot)))
            }
        }
    }

    fn read_shapes(&mut self, trust_own: bool, wake: Wake) -> Option<Box<dyn PendingOffer>> {
        let (event, own) = with(|s| (s.taken.take(), s.own)).unwrap_or((None, None));
        // No event and no asynchronous clipboard (an old browser, a page that is not secure): the window pastes its own copy.
        if event.is_none() && !Browser.can_read() {
            return None;
        }
        let slot: Slot<ShapesOffer> = Rc::default();
        let filled = Rc::clone(&slot);
        wasm_bindgen_futures::spawn_local(async move {
            let offer = clipboard::resolve(&Browser, event.as_ref(), trust_own, own).await;
            if let Ok(mut slot) = filled.try_borrow_mut() {
                *slot = Some(offer);
            }
            wake();
        });
        Some(Box::new(Reading(slot)))
    }

    fn take_page_paste(&mut self) -> bool {
        with(|s| {
            s.taken = s.raised.take();
            s.taken.is_some()
        })
        .unwrap_or(false)
    }

    fn drawing_takes_clipboard(&mut self, takes: bool) {
        let _ = with(|s| {
            s.drawing = takes;
            s.taken = None;
        });
    }
}
