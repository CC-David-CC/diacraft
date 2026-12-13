//! The browser version's clipboard without a browser (`src/clipboard.rs`; clipboard-interop
//!): the browser's types of a copy, its mark, what the event and the item of a copy hold, and which clipboard a paste
//! reads, against a browser of the tests' own. The futures of the fake browser are ready at once, so a loop of polls runs them.

use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use diacraft_browser::clipboard::{
    AsyncClipboard, MARK_SCAN, MAX_TYPES, SHAPES_TYPE, Source, browser_type, listed, mark_html, mark_of, marked_empty_html, plan, resolve,
};
use diacraft_clipboard::{ClipboardError, CustomFormat, Format};
use diacraft_engine::external::Content;
use diacraft_engine::formatting::TextOffers;
use diacraft_ui_egui::system_clipboard::{
    Platform, ShapesOffer, copy_item, html_document, page_picture_item, shapes_format, text_item, web_data_format, web_map_format,
};
use web_time::{Duration, Instant};

/// A 2 by 2 PNG, one colour.
const PNG: [u8; 74] = [
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 2, 0, 0, 0, 2, 8, 6, 0, 0, 0, 114, 182, 13, 36, 0, 0, 0, 17, 73, 68, 65,
    84, 120, 156, 99, 56, 33, 39, 247, 31, 132, 25, 96, 12, 0, 71, 52, 8, 13, 102, 200, 14, 169, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

/// The mark of the window's own copy in these tests, and another page's.
const OWN: u64 = 0x0123_4567_89ab_cdef;
const OTHER: u64 = 0xfedc_ba98_7654_3210;

fn run<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    for _ in 0..10_000 {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
    panic!("the fake browser's futures never ended");
}

/// What a fake clipboard holds: each type with its bytes, and the mark of its HTML.
#[derive(Clone, Default)]
struct Held {
    held: Vec<(String, Vec<u8>)>,
    loads: RefCell<Vec<String>>,
}

impl Held {
    fn of(held: &[(&str, &[u8])]) -> Held {
        Held { held: held.iter().map(|(kind, bytes)| ((*kind).to_owned(), bytes.to_vec())).collect(), loads: RefCell::default() }
    }
}

impl Source for Held {
    fn types(&self) -> Vec<String> {
        self.held.iter().map(|(kind, _)| kind.clone()).collect()
    }

    async fn load(&self, kind: &str, cap: usize) -> Result<Option<Vec<u8>>, ClipboardError> {
        self.loads.borrow_mut().push(kind.to_owned());
        match self.held.iter().find(|(held, _)| held == kind) {
            Some((_, bytes)) if bytes.len() > cap => Err(ClipboardError::TooLarge { limit: cap }),
            found => Ok(found.map(|(_, bytes)| bytes.clone())),
        }
    }

    async fn mark(&self) -> Option<u64> {
        let html = self.held.iter().find(|(kind, _)| kind == "text/html")?;
        mark_of(&String::from_utf8_lossy(&html.1))
    }
}

/// A browser's asynchronous clipboard: whether the page may read it, whether it lets the page read without asking, and what a read gives.
struct Fake {
    can: bool,
    granted: bool,
    answer: Result<Option<Held>, String>,
    reads: Cell<usize>,
}

impl Fake {
    fn holding(item: Held) -> Fake {
        Fake { can: true, granted: false, answer: Ok(Some(item)), reads: Cell::new(0) }
    }

    fn refusing() -> Fake {
        Fake { can: true, granted: false, answer: Err("NotAllowedError: Read permission denied.".to_owned()), reads: Cell::new(0) }
    }

    fn none() -> Fake {
        Fake { can: false, granted: false, answer: Err("no clipboard".to_owned()), reads: Cell::new(0) }
    }
}

impl AsyncClipboard for Fake {
    type Item = Held;

    fn can_read(&self) -> bool {
        self.can
    }

    async fn read_granted(&self) -> bool {
        self.granted
    }

    async fn read(&self) -> Result<Option<Held>, String> {
        self.reads.set(self.reads.get() + 1);
        self.answer.clone()
    }
}

/// The window's HTML of a copy of a label alone (as on X11 and Wayland), marked.
fn html(mark: u64) -> Vec<u8> {
    mark_html(&String::from_utf8(html_document(None, "Alpha", false, 1 << 20).unwrap()).unwrap(), mark).into_bytes()
}

fn picture(offer: &ShapesOffer) -> bool {
    matches!(offer, ShapesOffer::External(content) if matches!(content.content, Content::Picture(_)))
}

fn deadline() -> Instant {
    Instant::now() + Duration::from_secs(5)
}

#[test]
fn a_copys_formats_go_by_the_browsers_types_and_the_desktops_map_is_left_to_the_browser() {
    let shapes = shapes_format().unwrap();
    assert_eq!(browser_type(&shapes).as_deref(), Some(SHAPES_TYPE));
    assert_eq!(SHAPES_TYPE, "web application/x-diacraft-shapes");
    assert_eq!(browser_type(&web_map_format().unwrap()), None);
    assert_eq!(browser_type(&web_data_format(0).unwrap()), None);
    assert_eq!(browser_type(&Format::Png).as_deref(), Some("image/png"));
    assert_eq!(browser_type(&Format::Text).as_deref(), Some("text/plain"));
    for nameless in [Format::DibV5, Format::Dib, Format::FileList] {
        assert_eq!(browser_type(&nameless), None, "{nameless:?}");
    }
}

#[test]
fn another_pages_custom_formats_and_files_by_path_are_not_listed() {
    let types: Vec<String> =
        [SHAPES_TYPE, "web text/x-other", "Files", "text/uri-list", "application/x-moz-file", "text/plain", "text/plain", "image/png"]
            .map(str::to_owned)
            .to_vec();
    assert_eq!(listed(&types), ["application/x-diacraft-shapes", "text/plain", "image/png"]);
    let many: Vec<String> = (0..1000).map(|n| format!("text/x-{n}")).collect();
    assert_eq!(listed(&many).len(), MAX_TYPES, "at most {MAX_TYPES} types are looked at");
}

#[test]
fn the_mark_goes_on_the_fragment_and_is_read_back_only_in_its_own_form() {
    let marked = String::from_utf8(html(OWN)).unwrap();
    assert!(marked.contains("<!--StartFragment--><div data-diacraft-copy=\"0123456789abcdef\">"), "{marked}");
    assert_eq!(mark_of(&marked), Some(OWN));
    assert_eq!(mark_of(&marked_empty_html(OTHER)), Some(OTHER));
    for broken in [
        "<div data-diacraft-copy=\"0123456789abcde\">",
        "<div data-diacraft-copy=\"0123456789abcdeg\">",
        "<div data-diacraft-copy=\"0123456789abcdef0\">",
        "<div data-diacraft-copy=0123456789abcdef>",
        "<div>",
    ] {
        assert_eq!(mark_of(broken), None, "{broken}");
    }
    // Past the scan, as a mark hidden after a long picture would be.
    let late = format!("{}{}", "é".repeat(MARK_SCAN), String::from_utf8(html(OWN)).unwrap());
    assert_eq!(mark_of(&late), None);
    assert_eq!(mark_html("no fragment here", OWN), "no fragment here");
}

/// One item with the shapes' bytes as a web custom format and no plain text, as the owner ruled.
#[test]
fn a_shapes_copy_writes_the_shapes_and_the_marked_html_and_no_plain_text() {
    // Bytes of the shapes format: the web page's copy is the fragment without the path of its drawing, which a marker never has.
    let fragment = diacraft_engine::native_fragment::marker(7);
    let (mut item, notes) = copy_item(Some(&fragment), "Alpha", None, Platform::Unix);
    assert!(notes.is_empty(), "{notes:?}");
    let all = |_: &str| true;
    let written = plan(&mut item, OWN, &all, deadline());
    let keys: Vec<&str> = written.parts.iter().map(|part| part.key.as_str()).collect();
    assert_eq!(keys, [SHAPES_TYPE, "text/html"], "the shapes first, the desktop's map left out, the marked HTML added, and no text");
    let shapes = &written.parts[0];
    assert_eq!((shapes.blob_type.as_str(), &*shapes.bytes), ("application/x-diacraft-shapes", &fragment[..]));
    assert_eq!(written.text, None, "a shapes copy offers no plain text");
    assert_eq!(written.html.as_deref().and_then(mark_of), Some(OWN), "the event's HTML carries the mark");
    let offered = written.outcome(true, Some(&Ok(()))).unwrap().offered;
    assert_eq!(offered.first(), shapes_format().as_ref(), "{offered:?}");
    assert!(!offered.contains(&Format::Text), "{offered:?}");
}

/// Copy Page as Picture writes the pictures alone in the browser's types: `image/svg+xml` where the browser takes it, `image/png` and the
/// marked HTML. No shapes, no plain text, and the SVG keeps the mark of a picture of a page, so that a paste in DiaCraft takes the PNG.
#[test]
fn copy_page_as_picture_writes_the_pictures_alone_in_the_browsers_types() {
    diacraft_engine::measure::use_bundled_fonts();
    let session = diacraft_testkit::fixtures::landscape_session();
    let picture = session.page_picture(1).unwrap();
    let (mut item, notes) = page_picture_item(&picture, Platform::Unix);
    assert!(notes.is_empty(), "{notes:?}");
    let written = plan(&mut item, OWN, &|_| true, deadline());
    let keys: Vec<&str> = written.parts.iter().map(|part| part.key.as_str()).collect();
    assert_eq!(keys, ["image/svg+xml", "image/png", "text/html"], "the pictures alone");
    assert_eq!(written.text, None, "no plain text");
    assert!(diacraft_engine::external::is_page_picture(&written.parts[0].bytes), "the SVG is marked as a picture of a page");
    let html = String::from_utf8(written.parts[2].bytes.to_vec()).unwrap();
    assert!(html.contains("<img src=\"data:image/png;base64,") && !html.contains("<p>"), "the HTML holds the PNG alone: {html}");
    // A browser that takes only the types every browser takes leaves the SVG out and writes the PNG and the HTML.
    let sure = |kind: &str| ["text/plain", "text/html", "image/png"].contains(&kind);
    let (mut item, _) = page_picture_item(&picture, Platform::Unix);
    let written = plan(&mut item, OWN, &sure, deadline());
    let keys: Vec<&str> = written.parts.iter().map(|part| part.key.as_str()).collect();
    assert_eq!(keys, ["image/png", "text/html"]);
    let offered = written.outcome(false, Some(&Ok(()))).unwrap().offered;
    assert!(!offered.contains(&shapes_format().unwrap()) && !offered.contains(&Format::Text), "{offered:?}");
}

/// A copy that is text, as one from a text box being edited, still offers plain text (item 6).
#[test]
fn a_text_boxs_copy_still_offers_plain_text() {
    let (mut item, notes) = copy_item(None, "Beta", None, Platform::Unix);
    assert!(notes.is_empty(), "{notes:?}");
    let written = plan(&mut item, OWN, &|_| true, deadline());
    let keys: Vec<&str> = written.parts.iter().map(|part| part.key.as_str()).collect();
    assert_eq!(keys, ["text/plain"], "the copy is text: the text is what it offers");
    assert_eq!(written.text.as_deref(), Some("Beta"), "the event's plain text");
    assert_eq!(written.html, None);
    let offered = written.outcome(true, Some(&Ok(()))).unwrap().offered;
    assert_eq!(offered, [Format::Text]);
}

/// A copy of selected words of a label in the page: HTML and plain text, the two a browser carries, and no Rich Text Format.
#[test]
fn a_label_copy_in_the_page_offers_html_and_plain_text_and_no_rich_text_format() {
    let offers = TextOffers {
        text: "Beta".to_owned(),
        rtf: Some(r"{\rtf1 Beta}".to_owned()),
        html: Some(r#"<p><span style="font-weight:bold">Beta</span></p>"#.to_owned()),
        notes: Vec::new(),
    };
    let (mut item, notes) = text_item(&offers, Platform::Windows, true);
    assert!(notes.is_empty(), "{notes:?}");
    let written = plan(&mut item, OWN, &|_| true, deadline());
    let keys: Vec<&str> = written.parts.iter().map(|part| part.key.as_str()).collect();
    assert_eq!(keys, ["text/html", "text/plain"], "the rich form first, in a type the browser has");
    assert_eq!(written.text.as_deref(), Some("Beta"), "the event's plain text");
    assert_eq!(written.html.as_deref(), offers.html.as_deref(), "the fragment as the engine wrote it, with no Windows header and no NUL");
}

/// The other formats of a shapes copy are as they were: the HTML still holds the labels, and the pictures' bytes are untouched.
#[test]
fn a_shapes_copys_html_and_picture_formats_are_unchanged() {
    let svg = Format::Custom(CustomFormat::new("image/svg+xml", "public.svg-image", "image/svg+xml").unwrap());
    let emf = Format::Custom(CustomFormat::new("Enhanced Metafile", "com.microsoft.emf", "image/emf").unwrap());
    let html_format = Format::Custom(CustomFormat::new("HTML Format", "public.html", "text/html").unwrap());
    let svg_bytes = b"<svg xmlns=\"http://www.w3.org/2000/svg\">Alpha</svg>".to_vec();
    let emf_bytes = b"EMF picture bytes".to_vec();
    let html = html_document(Some((&PNG, 2, 2)), "Alpha", false, 1 << 20).unwrap();
    let (mut item, notes) = copy_item(Some(&diacraft_engine::native_fragment::marker(7)), "", None, Platform::Unix);
    assert!(notes.is_empty(), "{notes:?}");
    item.add(svg, svg_bytes.clone()).unwrap();
    item.add(Format::Png, PNG.to_vec()).unwrap();
    item.add(html_format, html.clone()).unwrap();
    item.add(emf, emf_bytes.clone()).unwrap();
    item.add(Format::Text, b"Alpha".to_vec()).unwrap();
    let written = plan(&mut item, OWN, &|_| true, deadline());
    assert_eq!(written.text, None);
    let part = |key: &str| written.parts.iter().find(|part| part.key == key).map(|part| part.bytes.to_vec());
    assert_eq!(part("image/svg+xml").as_deref(), Some(&svg_bytes[..]), "the SVG is as it was");
    assert_eq!(part("image/png").as_deref(), Some(&PNG[..]), "the PNG is as it was");
    assert_eq!(part("image/emf").as_deref(), Some(&emf_bytes[..]), "the EMF is as it was");
    assert!(part("text/plain").is_none(), "a shapes copy offers no plain text");
    let marked = String::from_utf8(part("text/html").unwrap()).unwrap();
    assert_eq!(marked, mark_html(&String::from_utf8(html).unwrap(), OWN), "the HTML is the copy's, with the mark added");
    assert!(marked.contains("<p>Alpha</p>") && marked.contains("data:image/png;base64,"), "the labels still travel in the HTML: {marked}");
}

/// DiaCraft's own paste of a shapes copy still gives the shapes.
#[test]
fn diacrafts_own_paste_of_a_shapes_copy_still_gives_the_shapes() {
    let (mut item, _) = copy_item(Some(b"0123456789"), "Alpha", None, Platform::Unix);
    let offered = plan(&mut item, OWN, &|_| true, deadline()).outcome(true, Some(&Ok(()))).unwrap().offered;
    assert_eq!(offered.first(), shapes_format().as_ref(), "{offered:?}");
    let browser = Fake::holding(Held::of(&[(SHAPES_TYPE, b"0123456789")]));
    assert_eq!(run(resolve(&browser, None::<&Held>, false, None)), ShapesOffer::Shapes(b"0123456789".to_vec()));
}

#[test]
fn a_browser_without_custom_formats_still_carries_the_shapes_by_their_mark() {
    let (mut item, _) = copy_item(Some(b"0123456789"), "Alpha", None, Platform::Unix);
    let sure = |kind: &str| ["text/plain", "text/html", "image/png"].contains(&kind);
    let written = plan(&mut item, OWN, &sure, deadline());
    assert!(written.parts.iter().all(|part| part.key != SHAPES_TYPE), "Safari takes no custom format");
    // The item took the event's place: its HTML carries the mark, so the shapes paste in this page.
    let both = written.outcome(true, Some(&Ok(()))).unwrap();
    assert!(both.offered.contains(&shapes_format().unwrap()), "{:?}", both.offered);
    // Over plain HTTP: no item, the event's data alone.
    let mut plain_item = copy_item(Some(b"0123456789"), "Alpha", None, Platform::Unix).0;
    let plain = plan(&mut plain_item, OWN, &|_| false, deadline());
    assert!(plain.parts.is_empty());
    let event_only = plain.outcome(true, None).unwrap();
    assert_eq!(event_only.offered.first(), shapes_format().as_ref(), "the shapes by the mark of the event's HTML");
    assert_eq!(plain.outcome(false, None).unwrap_err(), "the browser gave the page no clipboard to write to");
}

#[test]
fn a_refused_write_leaves_the_items_parts_out_and_the_events_data_stands() {
    let (mut item, _) = copy_item(Some(b"0123456789"), "Alpha", None, Platform::Unix);
    let written = plan(&mut item, OWN, &|_| true, deadline());
    let refused = Err("NotAllowedError: Write permission denied.".to_owned());
    let with_event = written.outcome(true, Some(&refused)).unwrap();
    assert!(with_event.offered.contains(&shapes_format().unwrap()), "the event's marked HTML still carries them");
    // Every part of this item (shapes and HTML) is on the clipboard through the event's data: nothing is said to be left out.
    assert!(with_event.left_out.is_empty(), "{:?}", with_event.left_out);
    // A part the event does not carry, a picture, is said to be left out when the item's write is refused.
    let mut pictured = copy_item(Some(b"0123456789"), "Alpha", None, Platform::Unix).0;
    pictured.add(Format::Png, PNG.to_vec()).unwrap();
    let pictured = plan(&mut pictured, OWN, &|_| true, deadline()).outcome(true, Some(&refused)).unwrap();
    assert_eq!(pictured.left_out.iter().map(|(format, _)| format).collect::<Vec<_>>(), [&Format::Png]);
    assert!(!pictured.offered.contains(&Format::Png));
    // A Copy from the ribbon has no event: a refused write is a failed put, which keeps a cut's shapes on the page.
    assert_eq!(written.outcome(false, Some(&refused)).unwrap_err(), "NotAllowedError: Write permission denied.");
}

#[test]
fn shapes_with_no_label_and_no_picture_still_carry_a_mark() {
    let (mut item, _) = copy_item(Some(b"0123456789"), "", None, Platform::Unix);
    let written = plan(&mut item, OWN, &|_| true, deadline());
    assert_eq!(written.text, None);
    assert_eq!(written.html.as_deref().and_then(mark_of), Some(OWN));
}

/// Shapes copied in DiaCraft, then a PNG copied in another program, then Ctrl+V: a picture, and no question to the
/// person (the asynchronous clipboard is not read).
#[test]
fn a_png_pasted_after_a_stale_copy_is_a_picture_and_asks_nothing() {
    let event = Held::of(&[("image/png", &PNG)]);
    let browser = Fake::holding(Held::of(&[(SHAPES_TYPE, b"0123456789")]));
    let offer = run(resolve(&browser, Some(&event), true, Some(OWN)));
    assert!(picture(&offer), "{offer:?}");
    assert_eq!(browser.reads.get(), 0);
}

#[test]
fn the_pages_own_copy_is_known_by_its_mark_and_read_no_further() {
    let event = Held::of(&[("text/plain", b"Alpha"), ("text/html", &html(OWN)), ("image/png", &PNG)]);
    let browser = Fake::holding(Held::default());
    assert_eq!(run(resolve(&browser, Some(&event), true, Some(OWN))), ShapesOffer::Own);
    assert_eq!(browser.reads.get(), 0);
    assert!(event.loads.borrow().is_empty(), "nothing of the event is read");
    // The window no longer holds that copy (another drawing): the shapes are read from the custom format.
    let browser = Fake::holding(Held::of(&[(SHAPES_TYPE, b"0123456789"), ("text/html", &html(OWN))]));
    assert_eq!(run(resolve(&browser, Some(&event), false, Some(OWN))), ShapesOffer::Shapes(b"0123456789".to_vec()));
}

#[test]
fn another_pages_diacraft_copy_is_read_through_the_asynchronous_clipboard_once() {
    let event = Held::of(&[("text/plain", b"Alpha"), ("text/html", &html(OTHER)), ("image/png", &PNG)]);
    let browser = Fake::holding(Held::of(&[(SHAPES_TYPE, b"0123456789"), ("text/plain", b"Alpha"), ("image/png", &PNG)]));
    assert_eq!(run(resolve(&browser, Some(&event), true, Some(OWN))), ShapesOffer::Shapes(b"0123456789".to_vec()));
    assert_eq!(browser.reads.get(), 1);
    assert!(event.loads.borrow().is_empty(), "the event's data is not read beside the item's");
}

#[test]
fn a_refused_read_takes_the_events_data_and_never_both() {
    let event = Held::of(&[("text/plain", b"Alpha"), ("text/html", &html(OTHER)), ("image/png", &PNG)]);
    let browser = Fake::refusing();
    let offer = run(resolve(&browser, Some(&event), false, Some(OWN)));
    assert!(picture(&offer), "the picture of the event's data: {offer:?}");
    assert_eq!(browser.reads.get(), 1);
    // The same, where the clipboard holds another page's copy without shapes (Safari's): the event's data.
    let browser = Fake::holding(Held::of(&[("text/plain", b"Alpha"), ("image/png", &PNG)]));
    assert!(picture(&run(resolve(&browser, Some(&event), false, Some(OWN)))));
}

#[test]
fn an_event_with_nothing_readable_asks_the_asynchronous_clipboard_and_says_a_refusal() {
    let event = Held::default();
    let browser = Fake::holding(Held::of(&[(SHAPES_TYPE, b"0123456789")]));
    assert_eq!(run(resolve(&browser, Some(&event), false, None)), ShapesOffer::Shapes(b"0123456789".to_vec()));
    let offer = run(resolve(&Fake::refusing(), Some(&event), false, None));
    let ShapesOffer::Unreadable(words) = offer else { panic!("{offer:?}") };
    assert!(words.contains("did not let DiaCraft read it") && words.contains("Read permission denied") && words.contains("Ctrl+V"), "{words}");
    // No asynchronous clipboard at all (a page that is not secure): the event held nothing, so nothing.
    assert_eq!(run(resolve(&Fake::none(), Some(&event), false, None)), ShapesOffer::Empty);
}

#[test]
fn a_custom_format_of_another_page_falls_through_to_the_other_formats() {
    let event = Held::default();
    let browser = Fake::holding(Held::of(&[("web text/x-other", b"{}"), ("text/plain", b"Beta")]));
    let offer = run(resolve(&browser, Some(&event), false, None));
    assert!(matches!(&offer, ShapesOffer::External(content) if matches!(&content.content, Content::Text(text) if &**text == "Beta")), "{offer:?}");
}

#[test]
fn a_browser_that_lets_the_page_read_is_read_first_for_shapes() {
    // A desktop DiaCraft's copy: no mark in its HTML, the shapes in the custom format through the map.
    let event = Held::of(&[("text/plain", b"Alpha"), ("image/png", &PNG)]);
    let mut browser = Fake::holding(Held::of(&[(SHAPES_TYPE, b"0123456789"), ("image/png", &PNG)]));
    browser.granted = true;
    assert_eq!(run(resolve(&browser, Some(&event), false, None)), ShapesOffer::Shapes(b"0123456789".to_vec()));
    // Not granted: the event's data, and no question.
    browser.granted = false;
    browser.reads.set(0);
    assert!(picture(&run(resolve(&browser, Some(&event), false, None))));
    assert_eq!(browser.reads.get(), 0);
}

#[test]
fn a_paste_from_the_ribbon_reads_the_asynchronous_clipboard_alone() {
    let browser = Fake::holding(Held::of(&[(SHAPES_TYPE, b"0123456789"), ("text/plain", b"Alpha")]));
    assert_eq!(run(resolve::<_, Held>(&browser, None, false, None)), ShapesOffer::Shapes(b"0123456789".to_vec()));
    let ShapesOffer::Unreadable(words) = run(resolve::<_, Held>(&Fake::refusing(), None, false, None)) else { panic!() };
    assert!(words.contains("did not let DiaCraft read it"), "{words}");
    assert_eq!(run(resolve::<_, Held>(&Fake::none(), None, false, None)), ShapesOffer::Unavailable, "the window's own copy is pasted");
    let empty = Fake { answer: Ok(None), ..Fake::holding(Held::default()) };
    assert_eq!(run(resolve::<_, Held>(&empty, None, false, None)), ShapesOffer::Empty);
}

/// V9, in the browser: a PNG that claims 100,000 by 100,000 pixels is refused in words before it is decoded.
#[test]
fn pasted_data_is_hostile_a_lying_png_is_refused_and_a_large_format_is_not_copied() {
    let mut lying = PNG.to_vec();
    lying[16..20].copy_from_slice(&100_000u32.to_be_bytes());
    lying[20..24].copy_from_slice(&100_000u32.to_be_bytes());
    let event = Held::of(&[("image/png", &lying), ("text/plain", b"words")]);
    let offer = run(resolve(&Fake::none(), Some(&event), false, None));
    let ShapesOffer::Refused(words) = offer else { panic!("{offer:?}") };
    assert!(words.contains("100000 by 100000 pixels"), "{words}");
    // Text past the cap of a text read (16 MiB which reads a diagram's text): the fake, like the page, refuses it before it copies it.
    let long = vec![b'a'; diacraft_engine::external::Kind::Text.cap() + 1];
    let event = Held::of(&[("text/plain", &long)]);
    let offer = run(resolve(&Fake::none(), Some(&event), false, None));
    assert!(matches!(&offer, ShapesOffer::Unreadable(why) if why.contains("larger than")), "{offer:?}");
}
