//! Copy in one window and paste in another through the system clipboard: windows that share nothing but a clipboard of the tests' own in the
//! place of the system's, driven by the events and keys a desktop sends. What is checked is the drawing, what the clipboard was given, and what egui was asked.

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use diacraft_clipboard::{Backend, Capabilities, ClipboardError, Format, Item, Persistence, Written};
use diacraft_engine::Session;
use diacraft_engine::doc::{ForeignData, Owner, RawAttrs, Resolver, ShapeType, TextPart};
use diacraft_engine::draw::shown_parts_with;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::system_clipboard::{
    Listed, OneRead, PasteFormat, PendingAnswer, PendingOffer, PendingPut, Put, ShapesOffer, Snapshot, Wake, list_formats, read_format, read_offer,
    shapes_format,
};
use diacraft_ui_egui::{DiacraftApp, SystemClipboard};
use egui::os::OperatingSystem;
use egui::{Event, Key, Modifiers, ViewportCommand};
use serde_json::{Value, json};

use crate::editing::shape_ids;
use crate::support::{Rest, Window, call, commands, controlled_with, fast_window, press, run_command};

const CTRL: Modifiers = Modifiers::COMMAND;
const SHAPES: &str = "application/x-diacraft-shapes";
const TEXT: &str = "text/plain;charset=utf-8";

/// How a put is answered.
#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) enum Puts {
    #[default]
    Taken,
    Refused,
    Held,
    /// Taken, without the shapes' format.
    TextOnly,
    /// Taken without the shapes' format, with a picture left out too.
    TextOnlyWithPictureOut,
}

pub(crate) type PutSlot = Arc<Mutex<Option<Result<Written, String>>>>;
pub(crate) type ReadSlot = Arc<Mutex<Option<ShapesOffer>>>;

/// The system clipboard the windows of a test share.
#[derive(Default)]
pub(crate) struct Desk {
    pub(crate) held: BTreeMap<String, Vec<u8>>,
    /// The window whose copy it holds, if any.
    pub(crate) owner: Option<u32>,
    pub(crate) puts: Puts,
    pub(crate) hold_reads: bool,
    pub(crate) unavailable: bool,
    /// The formats of each item a window handed over.
    handed: Vec<(u32, Vec<Format>)>,
    /// How often a window asked to read.
    pub(crate) reads: usize,
    /// How often a window asked for the list of the formats it holds (Paste Special).
    pub(crate) lists: usize,
    /// The formats a window read alone (Paste Special), in order.
    pub(crate) formats_read: Vec<PasteFormat>,
    waiting_puts: VecDeque<(u32, Item, PutSlot, Arc<Mutex<bool>>)>,
    waiting_reads: VecDeque<(u32, bool, ReadSlot)>,
}

pub(crate) type Shared = Arc<Mutex<Desk>>;

/// What the desk holds, as a backend for the portable read: whose it is, and the window that reads.
struct Seen<'a> {
    held: &'a BTreeMap<String, Vec<u8>>,
    owner: Option<u32>,
    window: u32,
}

impl Backend for Seen<'_> {
    fn capabilities(&self) -> Capabilities {
        Capabilities { name: "desk", late_render: false, persistence: Persistence::WhileRunning }
    }

    fn write(&mut self, _item: Item, _deadline: Instant) -> Result<Written, ClipboardError> {
        Err(ClipboardError::Closed)
    }

    fn formats(&mut self, _deadline: Instant) -> Result<Vec<String>, ClipboardError> {
        Ok(self.held.keys().cloned().collect())
    }

    fn read(&mut self, format: &Format, cap: usize, _deadline: Instant) -> Result<Option<Vec<u8>>, ClipboardError> {
        match self.held.get(format.mime_names()[0]) {
            Some(bytes) if bytes.len() > cap => Err(ClipboardError::TooLarge { limit: cap }),
            found => Ok(found.cloned()),
        }
    }

    fn owns(&mut self, _deadline: Instant) -> Result<bool, ClipboardError> {
        Ok(self.owner == Some(self.window))
    }
}

impl Desk {
    fn take(&mut self, window: u32, mut item: Item) -> Written {
        let offered = item.formats();
        // A format with no MIME name (Windows' bitmap) has no place in this desk's table.
        self.held = offered
            .iter()
            .filter_map(|f| {
                Some((f.mime_names().first()?.to_string(), item.fetch(f, Instant::now() + Duration::from_secs(5)).unwrap().unwrap().to_vec()))
            })
            .collect();
        self.owner = Some(window);
        Written { offered, left_out: Vec::new() }
    }

    fn offer(&self, window: u32, trust_own: bool) -> ShapesOffer {
        if self.unavailable {
            return ShapesOffer::Unavailable;
        }
        read_offer(&mut Seen { held: &self.held, owner: self.owner, window }, trust_own, Instant::now() + Duration::from_secs(5))
    }

    /// Answers the puts held, oldest first, taken or refused; a put the window gave up before it began is not made.
    pub(crate) fn release_puts(&mut self, answers: &[bool]) {
        for taken in answers {
            let Some((window, item, slot, cancelled)) = self.waiting_puts.pop_front() else { panic!("no put waits") };
            let answer = if *cancelled.lock().unwrap() {
                Err("given up".to_owned())
            } else if *taken {
                Ok(self.take(window, item))
            } else {
                Err("refused".to_owned())
            };
            *slot.lock().unwrap() = Some(answer);
        }
    }

    pub(crate) fn release_reads(&mut self) {
        while let Some((window, trust, slot)) = self.waiting_reads.pop_front() {
            let offer = self.offer(window, trust);
            *slot.lock().unwrap() = Some(offer);
        }
    }

    /// The formats of each item a window handed over, oldest first.
    pub(crate) fn formats_handed(&self) -> Vec<Vec<Format>> {
        self.handed.iter().map(|(_, formats)| formats.clone()).collect()
    }

    /// Another program puts `text` there.
    pub(crate) fn other_program_puts_text(&mut self, text: &str) {
        self.other_program_puts(&[(TEXT, text.as_bytes())]);
    }

    /// Another program puts these formats there, each under its name.
    pub(crate) fn other_program_puts(&mut self, offered: &[(&str, &[u8])]) {
        self.held = offered.iter().map(|(name, bytes)| ((*name).to_owned(), bytes.to_vec())).collect();
        self.owner = None;
    }
}

pub(crate) struct Host(pub(crate) u32, pub(crate) Shared);

struct HeldPut(PutSlot, Arc<Mutex<bool>>);

impl PendingPut for HeldPut {
    fn poll(&mut self) -> Option<Result<Written, String>> {
        self.0.lock().unwrap().take()
    }

    fn cancel(&mut self) {
        *self.1.lock().unwrap() = true;
    }
}

/// An answer the desk gave at once.
struct Now<T>(Option<T>);

impl<T> PendingAnswer<T> for Now<T> {
    fn poll(&mut self) -> Option<T> {
        self.0.take()
    }
}

struct Answer(ReadSlot);

impl PendingOffer for Answer {
    fn poll(&mut self) -> Option<ShapesOffer> {
        self.0.lock().unwrap().take()
    }
}

impl SystemClipboard for Host {
    fn put(&mut self, item: Item, _wake: Wake) -> Put {
        let mut desk = self.1.lock().unwrap();
        desk.handed.push((self.0, item.formats()));
        match desk.puts {
            Puts::Taken => Put::Done(desk.take(self.0, item)),
            Puts::TextOnly => Put::Done(Written {
                offered: vec![Format::Text],
                left_out: vec![(shapes_format().unwrap(), ClipboardError::Failed("no room".to_owned()))],
            }),
            Puts::TextOnlyWithPictureOut => Put::Done(Written {
                offered: vec![Format::Text],
                left_out: vec![
                    (shapes_format().unwrap(), ClipboardError::Failed("no room".to_owned())),
                    (Format::Png, ClipboardError::Render("no room for it".to_owned())),
                ],
            }),
            Puts::Refused => Put::Failed("refused".to_owned()),
            Puts::Held => {
                let slot = PutSlot::default();
                let cancelled = Arc::new(Mutex::new(false));
                desk.waiting_puts.push_back((self.0, item, Arc::clone(&slot), Arc::clone(&cancelled)));
                Put::Running(Box::new(HeldPut(slot, cancelled)))
            }
        }
    }

    fn read_shapes(&mut self, trust_own: bool, _wake: Wake) -> Option<Box<dyn PendingOffer>> {
        let mut desk = self.1.lock().unwrap();
        desk.reads += 1;
        let slot = ReadSlot::default();
        if desk.hold_reads {
            desk.waiting_reads.push_back((self.0, trust_own, Arc::clone(&slot)));
        } else {
            *slot.lock().unwrap() = Some(desk.offer(self.0, trust_own));
        }
        Some(Box::new(Answer(slot)))
    }

    fn lists_formats(&self) -> bool {
        true
    }

    fn list_formats(&mut self, _wake: Wake) -> Option<Box<dyn PendingAnswer<Result<Listed, String>>>> {
        let mut desk = self.1.lock().unwrap();
        desk.lists += 1;
        let answer = if desk.unavailable {
            Err("there is no clipboard".to_owned())
        } else {
            list_formats(&mut Seen { held: &desk.held, owner: desk.owner, window: self.0 }, Instant::now() + Duration::from_secs(5))
        };
        Some(Box::new(Now(Some(answer))))
    }

    fn read_format(&mut self, format: PasteFormat, snapshot: Option<Snapshot>, _wake: Wake) -> Option<Box<dyn PendingAnswer<OneRead>>> {
        let mut desk = self.1.lock().unwrap();
        desk.formats_read.push(format);
        let answer = if desk.unavailable {
            OneRead::Read(ShapesOffer::Unavailable)
        } else {
            let mut seen = Seen { held: &desk.held, owner: desk.owner, window: self.0 };
            read_format(&mut seen, format, snapshot.as_ref(), Instant::now() + Duration::from_secs(5))
        };
        Some(Box::new(Now(Some(answer))))
    }
}

/// A drawing of two rectangles labelled `Alpha` and `Ünïcødé ✓`, a connector between them (3), or with `bare` no labels at all.
pub(crate) fn drawing(bare: bool) -> Session {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    for x in [2.0, 6.0] {
        s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 6.0})).unwrap();
    }
    if !bare {
        s.execute("shape.set_text", &json!({"id": 1, "text": "Alpha"})).unwrap();
        s.execute("shape.set_text", &json!({"id": 2, "text": "Ünïcødé ✓"})).unwrap();
    }
    s.execute("connector.add", &json!({"from": {"id": 1}, "to": {"id": 2}})).unwrap();
    s
}

pub(crate) fn blank() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s
}

pub(crate) fn window(session: Session, id: u32, desk: &Shared, raw_keys: bool) -> Window {
    let mut app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_system_clipboard(Box::new(Host(id, Arc::clone(desk))));
    if raw_keys {
        app = app.with_raw_clipboard_keys();
    }
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    w
}

/// Frames until what the window waits for has come.
pub(crate) fn settle(w: &mut Window) {
    for _ in 0..4 {
        w.step();
    }
    w.rest();
}

/// One frame with `event`: what egui was asked to put on the system clipboard in it, and the commands it sent the window system.
pub(crate) fn send(w: &mut Window, event: Event) -> (Vec<String>, Vec<ViewportCommand>) {
    w.input_mut().events.push(event);
    w.step();
    let copies = w
        .output()
        .platform_output
        .commands
        .iter()
        .filter_map(|c| if let egui::OutputCommand::CopyText(text) = c { Some(text.clone()) } else { None })
        .collect();
    let sent = commands(w);
    (copies, sent)
}

pub(crate) fn key_event(key: Key, modifiers: Modifiers, repeat: bool) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat, modifiers }
}

pub(crate) fn released(key: Key, modifiers: Modifiers) -> Event {
    Event::Key { key, physical_key: None, pressed: false, repeat: false, modifiers }
}

pub(crate) fn select(w: &mut Window, ids: &[u32]) {
    run_command(w, "edit.select", json!({"ids": ids}));
}

pub(crate) fn copy_all(w: &mut Window) -> Vec<String> {
    select(w, &[1, 2, 3]);
    let (copies, _) = send(w, Event::Copy);
    settle(w);
    copies
}

fn labels(w: &Window, ids: &[u32]) -> Vec<String> {
    let doc = w.state().session().document().unwrap();
    let res = Resolver::new(doc);
    ids.iter()
        .map(|id| {
            let at = doc.find_shape(Owner::Page(1), *id).unwrap();
            shown_parts_with(&res, &at)
                .iter()
                .filter_map(|p| if let TextPart::Chars(t) = p { Some(t.to_string()) } else { None })
                .collect::<String>()
                .trim()
                .to_owned()
        })
        .collect()
}

pub(crate) fn shapes(w: &Window) -> usize {
    w.state().session().document().map_or(0, |d| d.page(1).unwrap().shapes.len())
}

pub(crate) fn paste(w: &mut Window) {
    send(w, Event::Paste("anything".to_owned()));
    settle(w);
}

#[test]
fn a_copy_in_one_window_pastes_as_shapes_in_another() {
    let desk = Shared::default();
    let mut a = window(drawing(false), 1, &desk, false);
    let mut b = window(blank(), 2, &desk, false);
    assert!(copy_all(&mut a).is_empty(), "the host takes the copy, egui none");
    let handed = desk.lock().unwrap().handed.clone();
    assert_eq!(handed.len(), 1);
    // The shapes, the browser's copy of them and its map first, the pictures between (`clipboard_picture.rs`), and no plain text (the item 6).
    assert_eq!(handed[0].1.first(), shapes_format().as_ref(), "{:?}", handed[0].1);
    assert!(handed[0].1.contains(&Format::Png) && !handed[0].1.contains(&Format::Text), "{:?}", handed[0].1);
    let held = desk.lock().unwrap();
    assert!(!held.held.contains_key(TEXT), "a copy that holds shapes offers no plain text");
    let html = held.held.get("text/html").expect("the labels travel in the HTML");
    let html = String::from_utf8_lossy(html);
    assert!(html.contains("Alpha") && html.contains("Ünïcødé ✓"), "the labels travel in the HTML: {html}");
    assert!(held.held.contains_key(SHAPES));
    drop(held);
    let source = a.state().session().document().unwrap().clone();
    assert!(b.state().command_enabled("clipboard.paste").is_ok(), "the system clipboard may hold shapes, so Paste can run");
    paste(&mut b);
    assert_eq!(shapes(&b), 3);
    let ids = shape_ids(&b);
    assert_eq!(b.state().selection(), ids, "the shapes pasted are selected");
    assert_eq!(labels(&b, &ids[..2]), ["Alpha", "Ünïcødé ✓"]);
    assert_eq!(b.state().session().document().unwrap().page(1).unwrap().connects.len(), 2, "glued to the copies");
    assert_eq!(a.state().session().document(), Some(&source), "the source is untouched");
    run_command(&mut b, "edit.undo", Value::Null);
    assert_eq!(shapes(&b), 0, "one undo");
    // A second paste of the same copy steps on, and Cut puts shapes there too.
    paste(&mut b);
    paste(&mut b);
    assert_eq!(shapes(&b), 6);
    select(&mut a, &[1]);
    send(&mut a, Event::Cut);
    settle(&mut a);
    paste(&mut b);
    assert_eq!(shapes(&b), 7);
}

/// A copy that holds shapes offers no plain text (item 6, the owner's ruling of 2026-11-29): its labels travel in the HTML and in DiaCraft's
/// own format, so a program that prefers text does not take them in place of the picture.
#[test]
fn a_copy_that_holds_shapes_offers_no_plain_text_q34_2() {
    let desk = Shared::default();
    let mut a = window(drawing(false), 1, &desk, false);
    assert!(copy_all(&mut a).is_empty(), "the host takes the copy, egui none");
    let held = desk.lock().unwrap();
    let formats = held.handed[0].1.clone();
    assert_eq!(formats.first(), shapes_format().as_ref(), "{formats:?}");
    assert!(!formats.contains(&Format::Text), "a copy that holds shapes offers no plain text: {formats:?}");
    let names: Vec<&str> = formats.iter().filter_map(|f| f.mime_names().first().copied()).collect();
    for name in
        [SHAPES, "application/web;type=\"custom/formatmap\"", "application/web;type=\"custom/format0\"", "image/svg+xml", "image/png", "text/html"]
    {
        assert!(names.contains(&name), "{name} is offered: {names:?}");
    }
    assert!(!held.held.contains_key(TEXT), "no plain text is on the clipboard: {:?}", held.held.keys());
    let html = held.held.get("text/html").expect("the HTML is offered");
    let html = String::from_utf8_lossy(html);
    assert!(html.contains("Alpha") && html.contains("Ünïcødé ✓"), "the labels travel in the HTML: {html}");
}

/// Shapes with no label put no text there, so a desktop's own Ctrl+V would never come: the window takes the keys itself and sends the rest to egui.
#[test]
fn shapes_with_no_label_paste_by_the_window_s_own_keys() {
    let desk = Shared::default();
    let mut a = window(drawing(true), 1, &desk, true);
    let mut b = window(blank(), 2, &desk, true);
    select(&mut a, &[1, 2, 3]);
    let (_, sent) = send(&mut a, key_event(Key::C, CTRL, false));
    assert!(sent.contains(&ViewportCommand::RequestCopy), "{sent:?}");
    assert!(desk.lock().unwrap().handed.is_empty(), "the copy comes as egui's own event, once");
    send(&mut a, Event::Copy);
    settle(&mut a);
    assert_eq!(desk.lock().unwrap().handed.len(), 1);
    assert!(!desk.lock().unwrap().held.contains_key(TEXT), "no text is made up");
    let (_, sent) = send(&mut b, key_event(Key::V, CTRL, false));
    assert!(!sent.contains(&ViewportCommand::RequestPaste), "a paste of shapes needs no text: {sent:?}");
    settle(&mut b);
    assert_eq!(shapes(&b), 3);
    assert_eq!(desk.lock().unwrap().reads, 1);
    // The repeat of the key and its release paste nothing more.
    send(&mut b, key_event(Key::V, CTRL, true));
    send(&mut b, released(Key::V, CTRL));
    settle(&mut b);
    assert_eq!(shapes(&b), 3);
}

#[test]
fn in_a_text_box_the_keys_are_egui_s_own_events_and_no_shape_moves() {
    let desk = Shared::default();
    let mut w = window(drawing(false), 1, &desk, true);
    select(&mut w, &[1]);
    send(&mut w, key_event(Key::F2, Modifiers::NONE, false));
    w.rest();
    assert!(w.state().edited_text().is_some());
    for (key, command) in [(Key::C, ViewportCommand::RequestCopy), (Key::X, ViewportCommand::RequestCut), (Key::V, ViewportCommand::RequestPaste)] {
        let (_, sent) = send(&mut w, key_event(key, CTRL, false));
        assert!(sent.contains(&command), "{key:?}: {sent:?}");
        // The key still down: this press is its repeat.
        let (_, again) = send(&mut w, key_event(key, CTRL, true));
        assert!(!again.contains(&command), "the repeat asks nothing: {again:?}");
        send(&mut w, released(key, CTRL));
    }
    send(&mut w, Event::Paste("typed".to_owned()));
    w.rest();
    assert!(w.state().edited_text().is_some_and(|t| t.contains("typed")));
    assert_eq!(shapes(&w), 3);
    let (reads, handed) = {
        let desk = desk.lock().unwrap();
        (desk.reads, desk.handed.len())
    };
    assert_eq!((reads, handed), (0, 0), "a text box has its own clipboard");
    // The keys Windows has besides, and the keys some keyboards have of their own.
    w.ctx.set_os(OperatingSystem::Windows);
    let ctrl = Modifiers { ctrl: true, command: true, ..Modifiers::NONE };
    for (key, modifiers, command) in [
        (Key::Insert, Modifiers::SHIFT, ViewportCommand::RequestPaste),
        (Key::Insert, ctrl, ViewportCommand::RequestCopy),
        (Key::Delete, Modifiers::SHIFT, ViewportCommand::RequestCut),
        (Key::Paste, Modifiers::NONE, ViewportCommand::RequestPaste),
        (Key::Copy, Modifiers::NONE, ViewportCommand::RequestCopy),
        (Key::Cut, Modifiers::NONE, ViewportCommand::RequestCut),
    ] {
        let (_, sent) = send(&mut w, key_event(key, modifiers, false));
        assert!(sent.contains(&command), "{key:?}: {sent:?}");
        send(&mut w, released(key, modifiers));
    }
    assert_eq!(shapes(&w), 3, "Shift+Delete cuts and deletes no shape");
}

#[test]
fn a_put_still_running_makes_no_second_claim_and_a_paste_takes_the_session_s_copy() {
    let desk = Shared::default();
    desk.lock().unwrap().puts = Puts::Held;
    let mut a = window(drawing(false), 1, &desk, false);
    assert!(copy_all(&mut a).is_empty(), "no fallback while the put runs");
    paste(&mut a);
    assert_eq!(shapes(&a), 6, "the paste is of the copy just made");
    assert_eq!(desk.lock().unwrap().reads, 0);
    desk.lock().unwrap().release_puts(&[true]);
    settle(&mut a);
    paste(&mut a);
    assert_eq!(shapes(&a), 9);
    assert_eq!(desk.lock().unwrap().reads, 1, "once taken, the system clipboard says it holds it");
}

#[test]
fn a_put_that_failed_leaves_the_labels_to_egui_unless_a_newer_copy_was_made() {
    let desk = Shared::default();
    desk.lock().unwrap().puts = Puts::Refused;
    let mut a = window(drawing(false), 1, &desk, false);
    assert_eq!(copy_all(&mut a), ["Alpha\nÜnïcødé ✓"]);
    assert!(a.state().notice().is_some_and(|n| n.contains("refused")), "{:?}", a.state().notice());
    // Another program then holds the very same text: it proves nothing, and the copy is not pasted for it. It is that program's text, pasted as a text box.
    desk.lock().unwrap().other_program_puts_text("Alpha\nÜnïcødé ✓");
    paste(&mut a);
    assert_eq!(shapes(&a), 4, "one text box, not the shapes copied before");
    assert_eq!(labels(&a, &[4]), ["Alpha\nÜnïcødé ✓"]);
    // A slow put that fails after a newer copy was made gives egui nothing.
    desk.lock().unwrap().puts = Puts::Held;
    select(&mut a, &[1]);
    assert!(send(&mut a, Event::Copy).0.is_empty());
    select(&mut a, &[2]);
    assert!(send(&mut a, Event::Copy).0.is_empty());
    desk.lock().unwrap().release_puts(&[false]);
    w_steps_with_no_egui_copy(&mut a);
    desk.lock().unwrap().release_puts(&[true]);
    settle(&mut a);
    let held = desk.lock().unwrap();
    assert!(held.held.contains_key(SHAPES) && !held.held.contains_key(TEXT), "the newer copy's shapes are there, with no plain text");
    let fragment = a.state().session().clipboard_fragment().unwrap().unwrap().fragment;
    assert_eq!(held.held.get(SHAPES), Some(&fragment), "the newer copy is what is there");
}

fn w_steps_with_no_egui_copy(w: &mut Window) {
    for _ in 0..4 {
        w.step();
        assert!(!w.output().platform_output.commands.iter().any(|c| matches!(c, egui::OutputCommand::CopyText(_))), "no stale fallback");
    }
}

#[test]
fn a_paste_waiting_for_the_clipboard_is_dropped_by_a_newer_copy_or_another_drawing() {
    let desk = Shared::default();
    let mut a = window(drawing(false), 1, &desk, false);
    let mut b = window(drawing(false), 2, &desk, false);
    copy_all(&mut a);
    desk.lock().unwrap().hold_reads = true;
    send(&mut b, Event::Paste("t".to_owned()));
    b.step();
    assert_eq!(shapes(&b), 3, "the paste waits");
    select(&mut b, &[1]);
    send(&mut b, Event::Cut);
    desk.lock().unwrap().release_reads();
    settle(&mut b);
    assert_eq!(shapes(&b), 2, "the cut happened, and the older paste did not come after it");
    assert!(b.state().session().clipboard().is_some_and(|c| c.len() == 1), "the cut's shape is the copy still");
    // A paste waiting when another drawing is made goes with the drawing it was for.
    send(&mut b, Event::Paste("t".to_owned()));
    b.step();
    run_command(&mut b, "file.new", Value::Null);
    desk.lock().unwrap().release_reads();
    settle(&mut b);
    assert_eq!(shapes(&b), 0);
    // Two presses while one read waits paste twice, with one read.
    desk.lock().unwrap().hold_reads = true;
    let reads = desk.lock().unwrap().reads;
    send(&mut b, Event::Paste("t".to_owned()));
    send(&mut b, Event::Paste("t".to_owned()));
    assert_eq!(desk.lock().unwrap().reads, reads + 1);
    desk.lock().unwrap().release_reads();
    settle(&mut b);
    assert_eq!(shapes(&b), 2, "the cut's shape, once for each press");
}

#[test]
fn a_clipboard_that_is_slow_to_answer_is_said_by_the_window_s_own_clock() {
    let desk = Shared::default();
    desk.lock().unwrap().puts = Puts::Held;
    let mut a = window(drawing(false), 1, &desk, false);
    copy_all(&mut a);
    let says = |w: &Window, words: &str| w.state().notice().is_some_and(|n| n.contains(words));
    assert!(!says(&a, "has not taken the copy yet"), "{:?}", a.state().notice());
    a.advance(Duration::from_secs(4));
    a.run_steps(2);
    assert!(says(&a, "has not taken the copy yet"), "{:?}", a.state().notice());
    desk.lock().unwrap().release_puts(&[true]);
    settle(&mut a);
    desk.lock().unwrap().hold_reads = true;
    send(&mut a, Event::Paste("t".to_owned()));
    a.advance(Duration::from_secs(4));
    a.run_steps(2);
    assert!(says(&a, "Waiting for the system clipboard"), "{:?}", a.state().notice());
    desk.lock().unwrap().release_reads();
    settle(&mut a);
    assert_eq!(shapes(&a), 6);
}

// ---- a cut takes shapes off the page only once the system clipboard has them -----------------------------------------------------------------

fn says(w: &Window, words: &str) -> bool {
    w.state().notice().is_some_and(|n| n.contains(words))
}

/// A window whose rectangle 1 of [`drawing`] is cut by a desktop's event while the system clipboard answers as `puts`.
fn cutting(puts: Puts) -> (Window, Shared, diacraft_engine::doc::Document) {
    let desk = Shared::default();
    desk.lock().unwrap().puts = puts;
    let mut a = window(drawing(false), 1, &desk, false);
    let before = a.state().session().document().unwrap().clone();
    select(&mut a, &[1]);
    send(&mut a, Event::Cut);
    settle(&mut a);
    (a, desk, before)
}

fn unchanged(w: &Window, before: &diacraft_engine::doc::Document) {
    assert!(w.state().session().document() == Some(before), "nothing was changed, so there is nothing to undo");
}

/// A rectangle A and a rectangle B in a container with Lock Container on, and a free rectangle Z beside it. → the session, A, the container and Z.
fn locked_container_session() -> (Session, u32, u32, u32) {
    let mut s = blank();
    let mut dropped = |x: f64, y: f64| {
        let made = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": y})).unwrap();
        u32::try_from(made["id"].as_u64().unwrap()).unwrap()
    };
    let (a, b, z) = (dropped(3.0, 6.0), dropped(6.0, 6.0), dropped(2.0, 2.0));
    let made = s.execute("container.add", &json!({"ids": [a, b]})).unwrap();
    let c = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    s.execute("container.lock", &json!({"ids": [c], "locked": true})).unwrap();
    (s, a, c, z)
}

/// A way a person cuts what is selected.
type CutBy = fn(&mut Window);

/// In the window: with a member of a container that has Lock Container on selected, Ctrl+X by the system clipboard route and Home > Cut leave the drawing, the
/// selection and the system clipboard as they were, make no undo step, and the status bar says why. So does Home > Cut in a window with no system clipboard.
#[test]
fn a_cut_of_a_member_of_a_locked_container_is_refused_and_the_system_clipboard_is_left_alone() {
    let ctrl_x: CutBy = |w| {
        send(w, Event::Cut);
    };
    let home_cut: CutBy = |w| press(w, "ribbon.Home.Cut");
    for (route, cut, hosted) in [("Ctrl+X", ctrl_x, true), ("Home > Cut", home_cut, true), ("Home > Cut, no system clipboard", home_cut, false)] {
        let (session, a, c, z) = locked_container_session();
        let desk = Shared::default();
        let mut w = if hosted {
            window(session, 1, &desk, false)
        } else {
            let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
            w.rest();
            w
        };
        // The system clipboard holds something first: a copy of the free rectangle.
        select(&mut w, &[z]);
        send(&mut w, Event::Copy);
        settle(&mut w);
        let held = desk.lock().unwrap().held.clone();
        assert_eq!(hosted, !held.is_empty(), "{route}: the fixture");
        select(&mut w, &[a]);
        let before = w.state().session().document().unwrap().clone();
        let steps = w.state().session().history().map_or(0, |h| h.undo_len());
        cut(&mut w);
        settle(&mut w);
        let words = format!("shape {a} is a member of the locked container {c}, so it cannot be cut: unlock the container first");
        assert!(says(&w, &words), "{route}: the status bar: {:?}", w.state().notice());
        unchanged(&w, &before);
        assert_eq!(w.state().selection(), [a], "{route}: it stays selected");
        assert_eq!(w.state().session().history().map_or(0, |h| h.undo_len()), steps, "{route}: no undo step");
        assert_eq!(desk.lock().unwrap().held, held, "{route}: the system clipboard is as it was");
        assert_eq!(w.state().ui_panics(), 0, "{route}");
    }
}

/// In the window (project rule; owner ruling, 2026-12-06, Q-LOCKEDGE (a)): a rectangle X that two containers hold, the second with Lock Container
/// on: Ctrl+X of the first is refused in the words of X and of the locked container that stays, and nothing changes, the system clipboard included.
#[test]
fn a_cut_that_would_take_a_shape_out_of_another_locked_container_is_refused_in_the_window() {
    let mut s = blank();
    let mut dropped = |x: f64| {
        let made = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 6.0})).unwrap();
        u32::try_from(made["id"].as_u64().unwrap()).unwrap()
    };
    let (x, y) = (dropped(3.0), dropped(7.0));
    let mut container = |id: u32| u32::try_from(s.execute("container.add", &json!({"ids": [id]})).unwrap()["id"].as_u64().unwrap()).unwrap();
    let (c1, c2) = (container(x), container(y));
    // A file may tie a shape to two containers: a drop does not.
    for (id, formula) in [
        (c2, format!("SUM(DEPENDSON(1,Sheet.{y}!SheetRef(),Sheet.{x}!SheetRef()))")),
        (x, format!("SUM(DEPENDSON(4,Sheet.{c1}!SheetRef(),Sheet.{c2}!SheetRef()))")),
    ] {
        s.execute("sheet.set_cell", &json!({"id": id, "page": 1, "cell": "Relationships", "formula": formula})).unwrap();
    }
    s.execute("container.lock", &json!({"ids": [c2], "locked": true})).unwrap();
    let held_by_two = s.execute("container.info", &json!({"ids": [c2]})).unwrap();
    assert_eq!(held_by_two["containers"][0]["members"], json!([y, x]), "the fixture: {held_by_two}");

    let desk = Shared::default();
    let mut w = window(s, 1, &desk, false);
    select(&mut w, &[c1]);
    let before = w.state().session().document().unwrap().clone();
    let steps = w.state().session().history().map_or(0, |h| h.undo_len());
    send(&mut w, Event::Cut);
    settle(&mut w);
    let words = format!("shape {x} is a member of the locked container {c2}, so it cannot be cut: unlock the container first");
    assert!(says(&w, &words), "the status bar: {:?}", w.state().notice());
    unchanged(&w, &before);
    assert_eq!(w.state().selection(), [c1], "it stays selected");
    assert_eq!(w.state().session().history().map_or(0, |h| h.undo_len()), steps, "no undo step");
    assert!(desk.lock().unwrap().held.is_empty(), "nothing went to the system clipboard");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_cut_the_system_clipboard_refuses_leaves_the_shapes_and_the_selection() {
    let (a, _, before) = cutting(Puts::Refused);
    unchanged(&a, &before);
    assert_eq!(a.state().selection(), [1]);
    assert!(says(&a, "not cut") && says(&a, "refused"), "{:?}", a.state().notice());
}

#[test]
fn a_cut_taken_as_text_only_leaves_the_shapes_and_says_so() {
    let (a, _, before) = cutting(Puts::TextOnly);
    unchanged(&a, &before);
    assert_eq!(a.state().selection(), [1]);
    assert!(says(&a, "not cut"), "{:?}", a.state().notice());
}

#[test]
fn a_cut_refusal_stands_before_a_picture_left_off_the_same_write() {
    let (a, _, before) = cutting(Puts::TextOnlyWithPictureOut);
    unchanged(&a, &before);
    assert_eq!(a.state().selection(), [1]);
    assert!(says(&a, "not cut") && says(&a, "no room"), "{:?}", a.state().notice());
    assert!(!says(&a, "PNG"), "the cut's refusal is what a person is told: {:?}", a.state().notice());
}

#[test]
fn a_cut_on_its_way_keeps_the_shapes_and_a_failure_leaves_them() {
    let (mut a, desk, before) = cutting(Puts::Held);
    unchanged(&a, &before);
    assert_eq!(a.state().selection(), [1]);
    desk.lock().unwrap().release_puts(&[false]);
    settle(&mut a);
    unchanged(&a, &before);
    assert_eq!(a.state().selection(), [1]);
    assert!(says(&a, "not cut"), "{:?}", a.state().notice());
}

#[test]
fn a_cut_taken_later_removes_the_shapes_in_one_undo_step_and_pastes_them_back() {
    let (mut a, desk, before) = cutting(Puts::Held);
    desk.lock().unwrap().release_puts(&[true]);
    settle(&mut a);
    assert_eq!(shapes(&a), 2);
    assert!(a.state().selection().is_empty());
    desk.lock().unwrap().puts = Puts::Taken;
    paste(&mut a);
    assert_eq!(shapes(&a), 3);
    run_command(&mut a, "edit.undo", Value::Null);
    assert_eq!(shapes(&a), 2, "the paste");
    run_command(&mut a, "edit.undo", Value::Null);
    unchanged(&a, &before);
}

#[test]
fn a_cut_taken_at_once_is_one_undo_step() {
    let (mut a, _, before) = cutting(Puts::Taken);
    assert_eq!(shapes(&a), 2);
    run_command(&mut a, "edit.undo", Value::Null);
    unchanged(&a, &before);
}

#[test]
fn a_cut_a_newer_copy_overtakes_removes_nothing() {
    let (mut a, desk, before) = cutting(Puts::Held);
    select(&mut a, &[2]);
    send(&mut a, Event::Copy);
    desk.lock().unwrap().release_puts(&[true, true]);
    settle(&mut a);
    unchanged(&a, &before);
    desk.lock().unwrap().puts = Puts::Taken;
    paste(&mut a);
    assert_eq!(shapes(&a), 4, "the newer copy is what is pasted");
}

#[test]
fn a_cut_of_a_shape_changed_while_it_waited_removes_nothing_and_says_so() {
    let (mut a, desk, _) = cutting(Puts::Held);
    run_command(&mut a, "shape.set_text", json!({"id": 1, "text": "Changed"}));
    let changed = a.state().session().document().unwrap().clone();
    desk.lock().unwrap().release_puts(&[true]);
    settle(&mut a);
    unchanged(&a, &changed);
    assert!(says(&a, "not cut"), "{:?}", a.state().notice());
}

#[test]
fn an_edit_elsewhere_while_a_cut_waits_leaves_the_cut_to_happen() {
    let (mut a, desk, _) = cutting(Puts::Held);
    run_command(&mut a, "shape.set_text", json!({"id": 2, "text": "Else"}));
    desk.lock().unwrap().release_puts(&[true]);
    settle(&mut a);
    assert_eq!(shapes(&a), 2);
    assert_eq!(labels(&a, &[2]), ["Else"]);
}

#[test]
fn a_cut_waiting_when_another_drawing_is_made_removes_nothing_there() {
    let (mut a, desk, _) = cutting(Puts::Held);
    run_command(&mut a, "file.new", Value::Null);
    run_command(&mut a, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 6}));
    let made = a.state().session().document().unwrap().clone();
    desk.lock().unwrap().release_puts(&[true]);
    settle(&mut a);
    unchanged(&a, &made);
}

#[test]
fn a_cut_the_system_clipboard_is_slow_to_take_becomes_a_copy_and_says_so() {
    let (mut a, desk, before) = cutting(Puts::Held);
    a.advance(Duration::from_secs(4));
    a.run_steps(2);
    assert!(says(&a, "not cut"), "{:?}", a.state().notice());
    desk.lock().unwrap().release_puts(&[true]);
    settle(&mut a);
    unchanged(&a, &before);
}

/// The time to decide is the window's: an answer the first frame after it sees is too late for the cut, though the copy arrived.
#[test]
fn a_cut_answered_after_its_time_removes_nothing() {
    let (mut a, desk, before) = cutting(Puts::Held);
    desk.lock().unwrap().release_puts(&[true]);
    a.advance(Duration::from_secs(4));
    settle(&mut a);
    unchanged(&a, &before);
    assert!(says(&a, "not cut"), "{:?}", a.state().notice());
}

#[test]
fn a_cut_of_shapes_that_cannot_leave_the_program_removes_nothing_and_says_so() {
    let mut session = drawing(false);
    session
        .edit("Open", |d| {
            let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
            let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
            shape.kind = ShapeType::Foreign;
            let object =
                ForeignData { attrs: RawAttrs::from_pairs([("ForeignType", "Object")]), rel_id: Some(Arc::from("rId7")), ..ForeignData::default() };
            shape.foreign = Some(Arc::new(object));
            Ok(())
        })
        .unwrap();
    let desk = Shared::default();
    let mut a = window(session, 1, &desk, false);
    let before = a.state().session().document().unwrap().clone();
    select(&mut a, &[1]);
    send(&mut a, Event::Cut);
    settle(&mut a);
    unchanged(&a, &before);
    assert!(says(&a, "not cut") && says(&a, "embedded object"), "{:?}", a.state().notice());
}

#[test]
fn something_else_or_nothing_pastes_nothing_and_no_system_clipboard_pastes_the_session_s_copy() {
    let desk = Shared::default();
    let mut a = window(drawing(false), 1, &desk, false);
    copy_all(&mut a);
    desk.lock().unwrap().other_program_puts(&[("application/x-other", b"?")]);
    paste(&mut a);
    assert_eq!(shapes(&a), 3);
    assert!(a.state().notice().is_some(), "it is said");
    desk.lock().unwrap().held.clear();
    paste(&mut a);
    assert_eq!(shapes(&a), 3);
    desk.lock().unwrap().unavailable = true;
    paste(&mut a);
    assert_eq!(shapes(&a), 6);
}

#[test]
fn a_copy_comes_back_into_a_new_drawing_of_the_same_window() {
    let desk = Shared::default();
    let mut a = window(drawing(false), 1, &desk, false);
    copy_all(&mut a);
    run_command(&mut a, "file.new", Value::Null);
    paste(&mut a);
    assert_eq!(shapes(&a), 3);
}

#[test]
fn the_control_channel_copies_no_shapes_to_the_system_and_pastes_the_session_s_copy() {
    let desk = Shared::default();
    let host = Host(1, Arc::clone(&desk));
    let (mut w, tx) = controlled_with(|app| app.with_system_clipboard(Box::new(host)));
    for (command, params) in
        [("file.new", json!({})), ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})), ("edit.select", json!({"ids": [1]}))]
    {
        call(&mut w, &tx, "engine.execute", json!({"command": command, "params": params})).unwrap();
    }
    desk.lock().unwrap().other_program_puts_text("theirs");
    call(&mut w, &tx, "engine.execute", json!({"command": "clipboard.copy"})).unwrap();
    settle(&mut w);
    assert!(!desk.lock().unwrap().held.contains_key(SHAPES));
    call(&mut w, &tx, "engine.execute", json!({"command": "clipboard.paste"})).unwrap();
    assert_eq!(desk.lock().unwrap().reads, 0);
    assert_eq!(w.state().session().document().unwrap().page(1).unwrap().shapes.len(), 2, "pasted at once, from the session's copy");
    // A program's cut keeps to the session too, and takes the shapes at once whatever the system clipboard would say.
    desk.lock().unwrap().puts = Puts::Refused;
    call(&mut w, &tx, "engine.execute", json!({"command": "clipboard.cut"})).unwrap();
    assert_eq!(w.state().session().document().unwrap().page(1).unwrap().shapes.len(), 1);
}

// ---- a paste after a click on empty paper, through the system clipboard -------------------------------------------------

/// The middle of the shape `id`'s box on page 1, in inches.
fn pin(w: &Window, id: u32) -> (f64, f64) {
    let f = diacraft_engine::draw::shape_frame(w.state().session().document().unwrap(), 1, id).unwrap();
    (f.x + f.width / 2.0, f.y + f.height / 2.0)
}

fn last_pin(w: &Window) -> (f64, f64) {
    pin(w, *shape_ids(w).last().unwrap())
}

fn at_click(got: (f64, f64), click: (f64, f64)) -> bool {
    (got.0 - click.0).abs() < 0.02 && (got.1 - click.1).abs() < 0.02
}

/// Shape 1 (the rectangle at (2, 6)) selected and copied by the desktop's copy event, and the empty paper clicked at (3, 2).
fn one_copied_and_clicked(desk: &Shared) -> Window {
    let mut w = window(drawing(false), 1, desk, false);
    select(&mut w, &[1]);
    send(&mut w, Event::Copy);
    settle(&mut w);
    crate::editing::click_at(&mut w, 3.0, 2.0);
    assert!(w.state().selection().is_empty(), "the click dropped the selection");
    w
}

#[test]
fn a_system_paste_after_a_click_on_empty_paper_lands_at_the_click_and_the_press_behind_it_steps() {
    let desk = Shared::default();
    let mut w = one_copied_and_clicked(&desk);
    desk.lock().unwrap().hold_reads = true;
    send(&mut w, Event::Paste("anything".to_owned()));
    send(&mut w, Event::Paste("anything".to_owned()));
    desk.lock().unwrap().release_reads();
    settle(&mut w);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 5, "both presses pasted");
    assert!(at_click(pin(&w, ids[3]), (3.0, 2.0)), "the first press: {:?}", pin(&w, ids[3]));
    assert!(!at_click(pin(&w, ids[4]), (3.0, 2.0)), "the second steps from the originals: {:?}", pin(&w, ids[4]));
}

#[test]
fn another_programs_content_pasted_after_a_click_goes_to_the_click() {
    let desk = Shared::default();
    let mut w = one_copied_and_clicked(&desk);
    desk.lock().unwrap().other_program_puts(&[(TEXT, b"Words")]);
    paste(&mut w);
    assert_eq!(shapes(&w), 4, "{:?}", w.state().notice());
    assert!(at_click(last_pin(&w), (3.0, 2.0)), "{:?}", last_pin(&w));
}

/// A paste that pasted nothing keeps the click for the next one.
#[test]
fn a_system_paste_that_pastes_nothing_keeps_the_click() {
    let desk = Shared::default();
    let mut w = one_copied_and_clicked(&desk);
    desk.lock().unwrap().other_program_puts(&[("application/x-other", b"?")]);
    paste(&mut w);
    assert_eq!(shapes(&w), 3, "nothing it can paste");
    desk.lock().unwrap().other_program_puts(&[(TEXT, b"Words")]);
    paste(&mut w);
    assert!(at_click(last_pin(&w), (3.0, 2.0)), "{:?}", last_pin(&w));
}
