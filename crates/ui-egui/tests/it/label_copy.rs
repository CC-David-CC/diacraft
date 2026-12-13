//! Copy and Cut of selected label text: the window's text box hands the host's system
//! clipboard the rich form of the selection beside its plain text, Rich Text Format on a desktop and HTML in a browser, where egui's own copy gave plain
//! text alone. The events are those a desktop sends for Ctrl+C and Ctrl+X, the clipboard is the tests' own in the place of the system's
//! (`clipboard_shapes.rs`), and what is checked is what it was handed, the box and the drawing. Home > Copy and Cut do the same while characters are selected
//! in the box, from the ribbon's buttons, their KeyTips, a row of the Search box and a program's call.

use std::sync::Arc;

use diacraft_clipboard::{CustomFormat, Format};
use diacraft_engine::Session;
use diacraft_engine::draw::text_view;
use diacraft_engine::external::{self, Content, Kind, Read};
use diacraft_engine::formatting::{TextOffers, copy_offers};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::system_clipboard::Platform;
use diacraft_ui_egui::{Browser, DiacraftApp, PageHost};
use egui::os::OperatingSystem;
use egui::{Event, Key, Modifiers, OutputCommand};
use serde_json::{Value, json};

use crate::clipboard_shapes::{Host, Puts, Shared, send, settle, shapes};
use crate::editing::{click_at, key, type_text};
use crate::fixture;
use crate::keytips::{alt_tap, boxes, typed};
use crate::page_host::Page;
use crate::support::{Rest, TempDir, Window, button, click, fast_window, move_to, run_command};

const TEXT: &str = "text/plain;charset=utf-8";
const RTF: &str = "text/rtf";
const HTML: &str = "text/html";

/// A rectangle (shape 1) holding `Alpha beta`: `Alpha` bold, `beta` red.
fn drawing() -> Session {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0})).unwrap();
    s.execute("shape.set_text", &json!({"id": 1, "text": "Alpha beta"})).unwrap();
    s.execute("text.format", &json!({"ids": [1], "start": 0, "end": 5, "bold": true})).unwrap();
    s.execute("text.format", &json!({"ids": [1], "start": 6, "end": 10, "color": "#FF0000"})).unwrap();
    s
}

/// A window on `session` whose system clipboard is `desk`, offering the formats of `platform`.
fn window_on(session: Session, desk: &Shared, platform: Platform) -> Window {
    let app = DiacraftApp::new(session, None)
        .with_inline_pictures(bundled_drawer())
        .with_system_clipboard(Box::new(Host(1, Arc::clone(desk))))
        .with_copy_platform(platform);
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    w
}

/// A Linux window on [`drawing`] with the box of shape 1 open, and its clipboard.
fn opened() -> (Window, Shared) {
    let desk = Shared::default();
    let mut w = window_on(drawing(), &desk, Platform::Unix);
    open_box(&mut w, 1);
    (w, desk)
}

/// Opens the text box of shape `id`: all of its characters are selected.
fn open_box(w: &mut Window, id: u32) {
    run_command(w, "window.editText", json!({"id": id}));
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "the text box is open");
}

/// Selects the characters `from..to` of the box, as a person does with the keys: to the start, right `from` times, then right with Shift.
fn select_chars(w: &mut Window, from: usize, to: usize) {
    key(w, Key::Home, Modifiers::NONE);
    for _ in 0..from {
        key(w, Key::ArrowRight, Modifiers::NONE);
    }
    for _ in from..to {
        key(w, Key::ArrowRight, Modifiers::SHIFT);
    }
    assert_eq!(w.state().edited_text_selection(), Some((from, to)));
}

/// One frame with `event`, and what the window waits for: what egui was asked to put on the system clipboard in that frame.
fn press(w: &mut Window, event: Event) -> Vec<String> {
    let (copies, _) = send(w, event);
    settle(w);
    copies
}

fn held(desk: &Shared, name: &str) -> Option<Vec<u8>> {
    desk.lock().unwrap().held.get(name).cloned()
}

fn held_text(desk: &Shared, name: &str) -> Option<String> {
    held(desk, name).map(|bytes| String::from_utf8(bytes).unwrap())
}

fn names(desk: &Shared) -> Vec<String> {
    desk.lock().unwrap().held.keys().cloned().collect()
}

/// What the engine offers for the characters `start..end` of shape 1 of the window's drawing as it is stored.
fn offers(w: &Window, start: usize, end: usize) -> TextOffers {
    copy_offers(w.state().session().document().unwrap(), 1, 1, None, start, end).unwrap_or_else(|p| panic!("{}", p.message))
}

fn stored(w: &Window, id: u32) -> String {
    text_view(w.state().session().document().unwrap(), 1, id).unwrap().chars
}

/// The characters DiaCraft's own paste reads from Rich Text Format.
fn rtf_characters(bytes: &[u8]) -> String {
    match external::read(Kind::Rtf, bytes).unwrap() {
        Read::Content(read) => match read.content {
            Content::Text(text) => text.to_string(),
            other => panic!("not text: {other:?}"),
        },
        other => panic!("nothing to paste: {other:?}"),
    }
}

// ---- Copy --------------------------------------------------------------------------------------------------------------------------------

/// Part of a label with a bold run and a red run: the host's clipboard gets the Rich Text Format of those runs and the plain text, and egui none.
/// Nothing is sent to the drawing and the box stays as it was.
#[test]
fn a_copy_of_selected_label_text_hands_the_host_rich_text_beside_plain_text() {
    let (mut w, desk) = opened();
    select_chars(&mut w, 2, 8);
    let before = w.state().session().revision();
    assert!(press(&mut w, Event::Copy).is_empty(), "egui's plain copy would take the clipboard from the item");
    assert_eq!(names(&desk), [TEXT, RTF]);
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("pha be"));
    let rtf = held_text(&desk, RTF).unwrap();
    assert_eq!(Some(rtf.as_str()), offers(&w, 2, 8).rtf.as_deref(), "the engine's rich text of that range");
    assert!(rtf.contains(r"\b pha}"), "the bold run: {rtf}");
    assert!(rtf.contains(r"\red255\green0\blue0;") && rtf.contains(" be}"), "the red run: {rtf}");
    let rich = Format::Custom(CustomFormat::new("Rich Text Format", "public.rtf", "text/rtf").unwrap());
    assert_eq!(desk.lock().unwrap().formats_handed(), [vec![rich, Format::Text]], "the rich form first");
    assert_eq!(w.state().session().revision(), before, "a copy sends nothing");
    assert_eq!((w.state().edited_text(), w.state().edited_text_selection()), (Some("Alpha beta"), Some((2, 8))));
}

/// Windows' readers of Rich Text Format expect the string to end with a NUL; no other system's do. DiaCraft's own paste reads it with the NUL.
#[test]
fn only_windows_rich_text_ends_with_a_nul() {
    for (platform, nul) in [(Platform::Windows, true), (Platform::Mac, false), (Platform::Unix, false)] {
        let desk = Shared::default();
        let mut w = window_on(drawing(), &desk, platform);
        open_box(&mut w, 1);
        select_chars(&mut w, 0, 5);
        press(&mut w, Event::Copy);
        let mut expected = offers(&w, 0, 5).rtf.unwrap().into_bytes();
        if nul {
            expected.push(0);
        }
        let got = held(&desk, RTF).unwrap();
        assert_eq!(got, expected, "{platform:?}");
        assert_eq!(rtf_characters(&got), "Alpha", "{platform:?}");
        assert_eq!(held_text(&desk, TEXT).as_deref(), Some("Alpha"), "{platform:?}: the plain text holds no NUL");
    }
}

/// What is typed and not yet sent is what is copied, in the formatting it will have; nothing is sent.
#[test]
fn what_was_typed_and_not_sent_is_copied_without_sending_it() {
    let (mut w, desk) = opened();
    select_chars(&mut w, 0, 5);
    type_text(&mut w, "Omega");
    select_chars(&mut w, 0, 10);
    let before = w.state().session().revision();
    press(&mut w, Event::Copy);
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("Omega beta"));
    assert_eq!(rtf_characters(&held(&desk, RTF).unwrap()), "Omega beta");
    assert_eq!((w.state().session().revision(), stored(&w, 1).as_str()), (before, "Alpha beta"));
}

/// A field in the selection is copied as the value it shows, which the box's own string does not hold.
#[test]
fn a_selection_over_a_field_copies_the_value_it_shows() {
    let dir = TempDir::new("label-copy-field");
    let path = fixture::write(dir.path(), "labelled.vsdx", &fixture::labelled_vsdx());
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let desk = Shared::default();
    let mut w = window_on(session, &desk, Platform::Unix);
    open_box(&mut w, 1);
    assert_eq!(w.state().edited_text(), Some("abcd"), "the field is not among the box's characters");
    press(&mut w, Event::Copy);
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("abcd3"), "all selected: the label as it shows");
    assert_eq!(rtf_characters(&held(&desk, RTF).unwrap()), "abcd3");
    select_chars(&mut w, 1, 3);
    press(&mut w, Event::Copy);
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("bc"), "a selection short of the field's place");
}

/// A character the drawing cannot store (pasted into the box) does not move what is copied: the ends are counted in the characters that are stored.
#[test]
fn a_character_the_drawing_drops_does_not_move_the_selection() {
    let (mut w, desk) = opened();
    key(&mut w, Key::Home, Modifiers::NONE);
    w.input_mut().events.push(Event::Paste("\u{1b}".to_owned()));
    w.step();
    w.rest();
    assert_eq!(w.state().edited_text(), Some("\u{1b}Alpha beta"));
    select_chars(&mut w, 2, 4);
    press(&mut w, Event::Copy);
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("lp"));
}

/// A caret with nothing selected, and a selection of characters the drawing drops, write nothing: what was on the clipboard stays.
#[test]
fn nothing_to_copy_writes_nothing() {
    let (mut w, desk) = opened();
    desk.lock().unwrap().other_program_puts_text("kept");
    key(&mut w, Key::Home, Modifiers::NONE);
    assert!(press(&mut w, Event::Copy).is_empty());
    assert!(press(&mut w, Event::Cut).is_empty());
    w.input_mut().events.push(Event::Paste("\u{1b}".to_owned()));
    w.step();
    w.rest();
    select_chars(&mut w, 0, 1);
    assert!(press(&mut w, Event::Copy).is_empty());
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("kept"));
    assert!(desk.lock().unwrap().formats_handed().is_empty(), "the window handed over nothing");
}

// ---- Cut ---------------------------------------------------------------------------------------------------------------------------------

/// A cut writes the offers and takes the selection out of the box; the edit sends the change as one step, which one undo takes back with its formatting.
#[test]
fn a_cut_writes_the_offers_and_takes_the_selection_out_in_one_undo_step() {
    let (mut w, desk) = opened();
    let whole = offers(&w, 0, 10);
    let cut = offers(&w, 0, 6);
    select_chars(&mut w, 0, 6);
    let before = w.state().session().revision();
    assert!(press(&mut w, Event::Cut).is_empty());
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("Alpha "));
    assert_eq!(held_text(&desk, RTF), cut.rtf, "the runs as they were before the cut");
    assert_eq!((w.state().edited_text(), w.state().edited_text_selection()), (Some("beta"), Some((0, 0))));
    assert_eq!(w.state().session().revision(), before, "the box holds the change until the edit ends");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!((w.state().session().revision(), stored(&w, 1).as_str()), (before + 1, "beta"));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(stored(&w, 1), "Alpha beta");
    assert_eq!(offers(&w, 0, 10), whole, "and the runs are back");
}

/// A cut in the middle of the label, where the characters around it repeat, copies the run the selection was on.
#[test]
fn a_cut_copies_the_run_the_selection_was_on() {
    let desk = Shared::default();
    let mut session = drawing();
    session.execute("shape.set_text", &json!({"id": 1, "text": "aaaaaa"})).unwrap();
    session.execute("text.format", &json!({"ids": [1], "start": 3, "end": 6, "italic": true})).unwrap();
    let mut w = window_on(session, &desk, Platform::Unix);
    open_box(&mut w, 1);
    let expected = offers(&w, 3, 5);
    select_chars(&mut w, 3, 5);
    press(&mut w, Event::Cut);
    assert_eq!(held_text(&desk, RTF), expected.rtf);
    assert_eq!(w.state().edited_text(), Some("aaaa"));
}

// ---- what stays egui's ---------------------------------------------------------------------------------------------------------------------

/// A new text box has no shape yet, so there are no runs to read: egui copies its characters as plain text and the host is handed nothing.
#[test]
fn a_new_text_box_copies_plain_text_through_egui() {
    let desk = Shared::default();
    let mut w = window_on(drawing(), &desk, Platform::Unix);
    run_command(&mut w, "tool.text", json!({}));
    click_at(&mut w, 7.0, 3.0);
    type_text(&mut w, "Fresh");
    select_chars(&mut w, 0, 5);
    assert_eq!(press(&mut w, Event::Copy), ["Fresh"]);
    assert_eq!(press(&mut w, Event::Cut), ["Fresh"]);
    assert!(desk.lock().unwrap().formats_handed().is_empty());
    assert_eq!(w.state().edited_text(), Some(""));
}

// ---- the browser, no host, and a host that refuses -----------------------------------------------------------------------------------------

/// A browser has no type for Rich Text Format: a window in a page offers the HTML of the same runs beside the plain text.
#[test]
fn in_a_browser_the_rich_form_is_html() {
    let desk = Shared::default();
    let page: Arc<dyn PageHost> = Page::new(Browser::Chromium);
    let app = DiacraftApp::new(drawing(), None)
        .with_inline_pictures(bundled_drawer())
        .with_page_host(page)
        .with_system_clipboard(Box::new(Host(1, Arc::clone(&desk))));
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    open_box(&mut w, 1);
    select_chars(&mut w, 2, 8);
    press(&mut w, Event::Copy);
    assert_eq!(names(&desk), [HTML, TEXT], "HTML and plain text, and no Rich Text Format");
    assert_eq!(held_text(&desk, HTML), offers(&w, 2, 8).html);
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("pha be"));
}

/// With no system clipboard of its own (or one that refuses the item) the window still copies what the label shows, as plain text through egui.
#[test]
fn without_a_host_that_takes_the_item_the_plain_offer_goes_through_egui() {
    let dir = TempDir::new("label-copy-nohost");
    let path = fixture::write(dir.path(), "labelled.vsdx", &fixture::labelled_vsdx());
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    open_box(&mut w, 1);
    let (copies, _) = send(&mut w, Event::Copy);
    assert_eq!(copies, ["abcd3"], "the field's value, which egui's own copy of the box lacks");
    let (mut w, desk) = opened();
    desk.lock().unwrap().puts = Puts::Refused;
    select_chars(&mut w, 2, 8);
    let (copies, _) = send(&mut w, Event::Copy);
    assert_eq!(copies, ["pha be"]);
}

// ---- the paste after ----------------------------------------------------------------------------------------------------------------------

/// A shape is copied, then words of a label. The system clipboard holds the words now, though DiaCraft wrote it last too: a paste on the drawing
/// pastes the words and not the shape.
#[test]
fn a_paste_after_a_label_copy_takes_the_words_and_not_the_shapes_copied_before() {
    let desk = Shared::default();
    let mut w = window_on(drawing(), &desk, Platform::Unix);
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    press(&mut w, Event::Copy);
    assert!(held(&desk, "application/x-diacraft-shapes").is_some(), "the shape is on the system clipboard");
    open_box(&mut w, 1);
    select_chars(&mut w, 6, 10);
    press(&mut w, Event::Copy);
    key(&mut w, Key::Escape, Modifiers::NONE);
    press(&mut w, Event::Paste("beta".to_owned()));
    assert_eq!(shapes(&w), 2, "one new shape");
    let made = *w.state().selection().first().unwrap();
    assert_eq!(stored(&w, made), "beta", "a box of the words copied, not a second rectangle");
}

/// The same while the label's copy is still on its way: the paste asks the system clipboard, which has the copy by the time it answers.
#[test]
fn a_paste_while_the_label_copy_is_on_its_way_asks_the_system_clipboard() {
    let desk = Shared::default();
    let mut w = window_on(drawing(), &desk, Platform::Unix);
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    press(&mut w, Event::Copy);
    open_box(&mut w, 1);
    select_chars(&mut w, 6, 10);
    {
        let mut desk = desk.lock().unwrap();
        desk.puts = Puts::Held;
        desk.hold_reads = true;
    }
    press(&mut w, Event::Copy);
    key(&mut w, Key::Escape, Modifiers::NONE);
    let (reads, before) = (desk.lock().unwrap().reads, shapes(&w));
    press(&mut w, Event::Paste("beta".to_owned()));
    assert_eq!((desk.lock().unwrap().reads, shapes(&w)), (reads + 1, before), "it asks, and pastes nothing yet");
    {
        let mut desk = desk.lock().unwrap();
        desk.release_puts(&[true]);
        desk.release_reads();
    }
    settle(&mut w);
    let made = *w.state().selection().first().unwrap();
    assert_eq!((shapes(&w), stored(&w, made).as_str()), (before + 1, "beta"));
}

// ---- what is left out is said --------------------------------------------------------------------------------------------------------------

/// A drawing of one shape (1) with `count` characters `a`, each in a `Character` row of its own.
fn many_formats(count: usize) -> Session {
    let rows: String = (0..count).map(|n| format!(r#"<Row IX="{n}"><Cell N="Size" V="0.1"/></Row>"#)).collect();
    let text: String = (0..count).map(|n| format!(r#"<cp IX="{n}"/>a"#)).collect();
    let many = shape(
        1,
        &[
            fixture::placed(1.0, 1.0, 6.0, 6.0),
            fixture::rectangle(6.0, 6.0),
            format!(r#"<Section N="Character">{rows}</Section><Text>{text}</Text>"#),
        ]
        .concat(),
    );
    let dir = TempDir::new("label-copy-budget");
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "Many").shapes(&many)).build();
    let path = fixture::write(dir.path(), "many.vsdx", &bytes);
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    session
}

/// A label of more formats than a rich copy reads: the plain text is copied alone and the status bar says why.
#[test]
fn a_selection_past_the_budget_copies_plain_text_alone_and_says_why() {
    let desk = Shared::default();
    let mut w = window_on(many_formats(4_097), &desk, Platform::Unix);
    open_box(&mut w, 1);
    press(&mut w, Event::Copy);
    assert_eq!(names(&desk), [TEXT]);
    assert_eq!(held_text(&desk, TEXT), Some("a".repeat(4_097)));
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.contains("Only plain text is copied") && notice.contains("4096"), "{notice}");
}

// ---- Home > Copy and Cut while the text is edited --------------------------------------------------------------------------------------------

/// A rectangle (shape 1) holding `A B`, `A` bold.
fn a_b() -> Session {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0})).unwrap();
    s.execute("shape.set_text", &json!({"id": 1, "text": "A B"})).unwrap();
    s.execute("text.format", &json!({"ids": [1], "start": 0, "end": 1, "bold": true})).unwrap();
    s
}

/// A Linux window on [`a_b`] with the box of shape 1 open and `A` selected, and its clipboard.
fn first_selected() -> (Window, Shared) {
    let desk = Shared::default();
    let mut w = window_on(a_b(), &desk, Platform::Unix);
    open_box(&mut w, 1);
    select_chars(&mut w, 0, 1);
    (w, desk)
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// A pointer's click on the control called `name`, and what the window waits for.
fn click_control(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    settle(w);
}

fn open_with_selection(w: &Window) -> (Option<&str>, Option<(usize, usize)>) {
    (w.state().edited_text(), w.state().edited_text_selection())
}

/// Home > Copy and Cut are live while characters of the label are selected and greyed with a caret. Paste stays greyed, and so does Copy for draw.io,
/// which leaves the box alone.
#[test]
fn the_ribbons_copy_and_cut_follow_the_selection_in_the_box() {
    let (mut w, _) = first_selected();
    for name in ["ribbon.Home.Copy", "ribbon.Home.Cut"] {
        assert!(enabled(&w, name), "{name} with `A` selected");
    }
    assert!(!enabled(&w, "ribbon.Home.PasteMenu.main"), "Paste is the key's");
    assert!(w.state().command_enabled("clipboard.copyDrawio").is_err());
    key(&mut w, Key::End, Modifiers::NONE);
    for name in ["ribbon.Home.Copy", "ribbon.Home.Cut"] {
        assert!(!enabled(&w, name), "{name} with a caret");
    }
    for id in ["clipboard.copy", "clipboard.cut"] {
        assert_eq!(w.state().command_enabled(id), Err("no text is selected in the open text box".to_owned()), "{id}");
    }
    select_chars(&mut w, 0, 1);
    assert!(enabled(&w, "ribbon.Home.Copy") && enabled(&w, "ribbon.Home.Cut"), "selected again");
}

/// A click on Home > Copy copies what Ctrl+C copies: Rich Text Format beside the plain text. The box stays open, the selection stays, nothing is sent to the
/// drawing, and the keyboard is the box's again.
#[test]
fn a_click_on_the_ribbons_copy_copies_the_selected_label_text_and_keeps_the_selection() {
    let (mut w, desk) = first_selected();
    let before = w.state().session().revision();
    click_control(&mut w, "ribbon.Home.Copy");
    assert_eq!(names(&desk), [TEXT, RTF]);
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("A"));
    assert_eq!(held_text(&desk, RTF), offers(&w, 0, 1).rtf);
    assert_eq!(open_with_selection(&w), (Some("A B"), Some((0, 1))));
    assert_eq!(w.state().session().revision(), before);
    let (mut keys, by_key) = first_selected();
    press(&mut keys, Event::Copy);
    assert_eq!(names(&by_key), names(&desk), "the formats the key's copy writes");
    assert_eq!(held(&by_key, RTF), held(&desk, RTF));
    type_text(&mut w, "Z");
    assert_eq!(w.state().edited_text(), Some("Z B"), "typing replaces what is still selected");
}

/// A click on Home > Cut takes the selected character out of the box, which stays open. The edit sends it as one step of Undo, with the name the step of the
/// key's cut has.
#[test]
fn a_click_on_the_ribbons_cut_takes_the_selected_label_text_out_in_the_keys_own_undo_step() {
    let ended = |cut: &dyn Fn(&mut Window)| {
        let (mut w, desk) = first_selected();
        let (before, rich) = (w.state().session().revision(), offers(&w, 0, 1).rtf);
        cut(&mut w);
        assert_eq!(held_text(&desk, TEXT).as_deref(), Some("A"));
        assert_eq!(held_text(&desk, RTF), rich);
        assert_eq!(open_with_selection(&w), (Some(" B"), Some((0, 0))), "the box is open, with a caret");
        assert_eq!(w.state().session().revision(), before, "the box holds the change until the edit ends");
        assert!(!enabled(&w, "ribbon.Home.Cut"), "a caret: nothing to cut");
        key(&mut w, Key::Escape, Modifiers::NONE);
        assert_eq!((w.state().session().revision(), stored(&w, 1).as_str()), (before + 1, " B"));
        let step = w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned);
        run_command(&mut w, "edit.undo", json!({}));
        assert_eq!(stored(&w, 1), "A B");
        step
    };
    let by_ribbon = ended(&|w| click_control(w, "ribbon.Home.Cut"));
    let by_key = ended(&|w| {
        press(w, Event::Cut);
    });
    assert!(by_ribbon.is_some());
    assert_eq!(by_ribbon, by_key);
}

/// With a caret both are greyed, and a click on them leaves the box, its text and the clipboard as they were.
#[test]
fn with_a_caret_a_click_on_the_ribbons_copy_or_cut_does_nothing() {
    let (mut w, desk) = first_selected();
    desk.lock().unwrap().other_program_puts_text("kept");
    key(&mut w, Key::End, Modifiers::NONE);
    for name in ["ribbon.Home.Copy", "ribbon.Home.Cut"] {
        assert!(!enabled(&w, name));
        click_control(&mut w, name);
    }
    assert_eq!(w.state().edited_text(), Some("A B"), "the box is open");
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("kept"));
    assert!(desk.lock().unwrap().formats_handed().is_empty());
}

/// A box of the ribbon has had the keyboard meanwhile (the Font list's), so that egui gathered the text box's selection into a caret: Copy still copies
/// the characters that were selected, and they are selected again.
#[test]
fn a_copy_after_the_font_list_had_the_keyboard_takes_the_characters_selected_before() {
    let desk = Shared::default();
    let scan: diacraft_ui_egui::font_list::Scan = Arc::new(|| vec!["Test Sans".to_owned()]);
    let app = DiacraftApp::new(a_b(), None)
        .with_inline_pictures(bundled_drawer())
        .with_system_clipboard(Box::new(Host(1, Arc::clone(&desk))))
        .with_copy_platform(Platform::Unix)
        .with_font_scan(scan);
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    open_box(&mut w, 1);
    select_chars(&mut w, 0, 1);
    click_control(&mut w, "ribbon.Home.Font");
    assert!(w.state().element("font.filter").is_some(), "the Font list is open");
    click_control(&mut w, "ribbon.Home.Copy");
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("A"));
    assert_eq!(open_with_selection(&w), (Some("A B"), Some((0, 1))));
}

/// The KeyTips of the two buttons (Alt, H, C and Alt, H, X) do what the buttons do, and are greyed with a caret.
#[test]
fn the_keytips_copy_and_cut_the_selected_label_text() {
    for (letter, code, left) in [("c", Key::C, "A B"), ("x", Key::X, " B")] {
        let (mut w, desk) = first_selected();
        w.ctx.set_os(OperatingSystem::Nix);
        w.rest();
        alt_tap(&mut w);
        typed(&mut w, Key::H, "h");
        let shown = boxes(&w);
        assert!(shown.contains(&("C".to_owned(), true)) && shown.contains(&("X".to_owned(), true)), "{shown:?}");
        typed(&mut w, code, letter);
        settle(&mut w);
        assert_eq!(held_text(&desk, TEXT).as_deref(), Some("A"), "Alt, H, {letter}");
        assert_eq!(w.state().edited_text(), Some(left), "Alt, H, {letter}");
    }
    let (mut w, desk) = first_selected();
    w.ctx.set_os(OperatingSystem::Nix);
    key(&mut w, Key::End, Modifiers::NONE);
    alt_tap(&mut w);
    typed(&mut w, Key::H, "h");
    let shown = boxes(&w);
    assert!(shown.contains(&("C".to_owned(), false)) && shown.contains(&("X".to_owned(), false)), "{shown:?}");
    assert!(desk.lock().unwrap().formats_handed().is_empty());
}

/// A row of the Search box runs the same Copy.
#[test]
fn a_copy_run_from_the_search_box_copies_the_selected_label_text() {
    let (mut w, desk) = first_selected();
    let answer = w.state_mut().execute("window.search", &json!({"query": "copy"})).unwrap();
    w.rest();
    let rows = answer["rows"].as_array().unwrap();
    let at = rows.iter().position(|row: &Value| row["id"] == "Copy").unwrap_or_else(|| panic!("no Copy row: {rows:?}"));
    assert_eq!(rows[at]["enabled"], true);
    run_command(&mut w, "window.search", json!({"run": at}));
    settle(&mut w);
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("A"));
    assert_eq!(open_with_selection(&w), (Some("A B"), Some((0, 1))));
}

/// A program's `clipboard.copy` and `clipboard.cut` act on the selected text as the buttons do, and leave the box open.
#[test]
fn a_programs_copy_and_cut_act_on_the_selected_label_text() {
    let (mut w, desk) = first_selected();
    run_command(&mut w, "clipboard.copy", json!({}));
    settle(&mut w);
    assert_eq!(names(&desk), [TEXT, RTF]);
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("A"));
    assert_eq!(open_with_selection(&w), (Some("A B"), Some((0, 1))));
    run_command(&mut w, "clipboard.cut", json!({}));
    settle(&mut w);
    assert_eq!(w.state().edited_text(), Some(" B"));
}

/// A text box that is no shape yet copies and cuts from the ribbon as its keys do: plain text, through egui.
#[test]
fn the_ribbons_copy_of_a_new_text_box_is_the_plain_text_its_key_copies() {
    let desk = Shared::default();
    let mut w = window_on(a_b(), &desk, Platform::Unix);
    run_command(&mut w, "tool.text", json!({}));
    click_at(&mut w, 7.0, 3.0);
    type_text(&mut w, "Fresh");
    select_chars(&mut w, 0, 5);
    let at = w.state().element("ribbon.Home.Copy").unwrap().rect.center();
    for _ in 0..3 {
        move_to(&mut w, at);
    }
    button(&mut w, at, true);
    button(&mut w, at, false);
    let copies: Vec<&String> =
        w.output().platform_output.commands.iter().filter_map(|c| if let OutputCommand::CopyText(text) = c { Some(text) } else { None }).collect();
    assert_eq!(copies, ["Fresh"]);
    assert!(desk.lock().unwrap().formats_handed().is_empty());
    assert_eq!(w.state().edited_text(), Some("Fresh"));
}

// ---- pictures ------------------------------------------------------------------------------------------------------------------------------

/// Pictures of the box with words selected, after a copy, after a cut, and of the status bar when only plain text is copied, written to the folder
/// `LABEL_COPY_SHOTS` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the text box to LABEL_COPY_SHOTS, for a person to look at"]
fn a_look_at_the_box_after_a_copy_and_a_cut() {
    let dir = std::path::PathBuf::from(std::env::var_os("LABEL_COPY_SHOTS").expect("LABEL_COPY_SHOTS names the folder to write to"));
    for (session, name, from, to) in [(drawing(), "words", 2, 8), (many_formats(4_097), "formats", 0, 4_097)] {
        let textures = crate::stencils::Textures::default();
        let desk = Shared::default();
        let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_system_clipboard(Box::new(Host(1, desk)));
        let mut w = crate::support::fast_window_with(app, [1280.0, 900.0], textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 200}));
        let shot = |w: &Window, what: &str| crate::stencils::save_png(&dir.join(format!("{name}-{what}.png")), crate::stencils::paint(w, &textures));
        open_box(&mut w, 1);
        if to < 100 {
            select_chars(&mut w, from, to);
        }
        shot(&w, "1-selected");
        press(&mut w, Event::Copy);
        shot(&w, "2-after-copy");
        press(&mut w, Event::Cut);
        shot(&w, "3-after-cut");
    }
}

/// Pictures of the ribbon's Copy and Cut while label text is edited: with `A` selected, after a click on Copy, after a click on Cut, which leaves a caret.
#[test]
#[ignore = "writes pictures of the ribbon over the text box to LABEL_COPY_SHOTS, for a person to look at"]
fn a_look_at_the_ribbon_over_the_text_box() {
    let dir = std::path::PathBuf::from(std::env::var_os("LABEL_COPY_SHOTS").expect("LABEL_COPY_SHOTS names the folder to write to"));
    for (size, name) in [([1280.0, 900.0], "wide"), ([760.0, 700.0], "narrow")] {
        let textures = crate::stencils::Textures::default();
        let desk = Shared::default();
        let app = DiacraftApp::new(a_b(), None).with_inline_pictures(bundled_drawer()).with_system_clipboard(Box::new(Host(1, desk)));
        let mut w = crate::support::fast_window_with(app, size, textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 200}));
        let shot =
            |w: &Window, what: &str| crate::stencils::save_png(&dir.join(format!("ribbon-{name}-{what}.png")), crate::stencils::paint(w, &textures));
        open_box(&mut w, 1);
        select_chars(&mut w, 0, 1);
        shot(&w, "1-selected");
        if name == "wide" {
            click_control(&mut w, "ribbon.Home.Copy");
            shot(&w, "2-after-copy");
            click_control(&mut w, "ribbon.Home.Cut");
            shot(&w, "3-after-cut");
        }
    }
}
