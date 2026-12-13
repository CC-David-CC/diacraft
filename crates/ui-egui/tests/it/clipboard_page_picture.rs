//! Copy Page as Picture in the window (`docs/editing-commands.md`): the page tab's
//! menu row and the window command `window.copyPagePicture`, the picture-only item of each system, and what a paste of it makes. The system clipboard is a host of the
//! tests' own; no test reaches a real one.

use std::io::Cursor;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use diacraft_clipboard::{CustomFormat, Format, Item, Written};
use diacraft_engine::doc::ShapeType;
use diacraft_engine::{ClipboardOffer, Received, Session};
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::system_clipboard::{PendingOffer, Platform, Put, ShapesOffer, Wake, page_picture_item, shapes_format};
use diacraft_ui_egui::{DiacraftApp, SystemClipboard};
use egui::{Event, Modifiers, PointerButton, Pos2};
use serde_json::json;

use crate::clipboard_external_read::{Clip, read};
use crate::support::{Rest, Window, click, elements_named, fast_window, input, move_to, run_command};

fn bundled() {
    diacraft_engine::measure::use_bundled_fonts();
}

fn custom(windows: &str, mac: &str, mime: &str) -> Format {
    Format::Custom(CustomFormat::new(windows, mac, mime).unwrap())
}

fn svg_format() -> Format {
    custom("image/svg+xml", "public.svg-image", "image/svg+xml")
}

fn pdf_format() -> Format {
    custom("Portable Document Format", "com.adobe.pdf", "application/pdf")
}

fn tiff_format() -> Format {
    custom("TIFF", "public.tiff", "image/tiff")
}

fn html_format() -> Format {
    custom("HTML Format", "public.html", "text/html")
}

fn soon() -> Instant {
    Instant::now() + Duration::from_secs(60)
}

fn fetch(item: &mut Item, format: &Format) -> Vec<u8> {
    item.fetch(format, soon()).unwrap_or_else(|e| panic!("{format:?}: {e}")).unwrap_or_else(|| panic!("{format:?} is not offered")).to_vec()
}

/// A PNG's width, height and straight RGBA.
fn read_png(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut reader = png::Decoder::new(Cursor::new(bytes)).read_info().unwrap();
    let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut rgba).unwrap();
    rgba.truncate(info.buffer_size());
    (info.width, info.height, rgba)
}

fn pixel(rgba: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
    let at = usize::try_from((y * width + x) * 4).unwrap();
    [rgba[at], rgba[at + 1], rgba[at + 2], rgba[at + 3]]
}

/// The fixture: a Letter landscape page (11 by 8.5 in) with a red rectangle (2,2)-(4,3) in, shown over a background page that holds a blue 1 in square at
/// its lower left. Gives the session and the background page's id.
fn fixture() -> (Session, u32) {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 2.5})).unwrap();
    s.execute("shape.resize", &json!({"id": 1, "x": 2.0, "y": 2.0, "width": 2.0, "height": 1.0})).unwrap();
    s.execute("shape.format", &json!({"ids": [1], "fill": "#FF0000"})).unwrap();
    let background = s.execute("page.add", &json!({"background": true})).unwrap()["id"].as_u64().and_then(|n| u32::try_from(n).ok()).unwrap();
    let square = s.execute("shape.drop", &json!({"master": "rectangle", "page": background, "x": 0.5, "y": 0.5})).unwrap()["id"].as_u64().unwrap();
    s.execute("shape.resize", &json!({"id": square, "page": background, "x": 0.0, "y": 0.0, "width": 1.0, "height": 1.0})).unwrap();
    s.execute("shape.format", &json!({"ids": [square], "page": background, "fill": "#0000FF"})).unwrap();
    s.execute("page.background", &json!({"page": 1, "background": background})).unwrap();
    (s, background)
}

/// A host that keeps every item it is handed, so that a test reads the formats whenever it likes.
#[derive(Default)]
struct Held {
    items: Vec<Item>,
}

type Shared = Arc<Mutex<Held>>;

struct Recorder(Shared);

impl SystemClipboard for Recorder {
    fn put(&mut self, item: Item, _wake: Wake) -> Put {
        let offered = item.formats();
        self.0.lock().unwrap().items.push(item);
        Put::Done(Written { offered, left_out: Vec::new() })
    }

    fn read_shapes(&mut self, _trust_own: bool, _wake: Wake) -> Option<Box<dyn PendingOffer>> {
        None
    }
}

/// A window on `session` whose copies offer the formats of `platform`'s clipboard, and the host it puts them on.
fn host_window(session: Session, platform: Platform) -> (Window, Shared) {
    let held = Shared::default();
    let app = DiacraftApp::new(session, None)
        .with_inline_pictures(bundled_drawer())
        .with_system_clipboard(Box::new(Recorder(Arc::clone(&held))))
        .with_copy_platform(platform);
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    (w, held)
}

fn count(held: &Shared) -> usize {
    held.lock().unwrap().items.len()
}

fn formats(held: &Shared) -> Vec<Format> {
    held.lock().unwrap().items.last().expect("an item was handed over").formats()
}

fn latest(held: &Shared, format: &Format) -> Vec<u8> {
    fetch(held.lock().unwrap().items.last_mut().expect("an item was handed over"), format)
}

/// The id of the page a command made.
fn made(w: &mut Window, command: &str, params: serde_json::Value) -> u32 {
    let answer = w.state_mut().execute(command, &params).unwrap_or_else(|e| panic!("{command}: {e}"));
    w.rest();
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

// ---- the window command ------------------------------------------------------------------------------------------------------------------

/// The fixture on Windows: the pictures alone, in the Windows order, with no shapes format; the PNG is 1056 by 816 with an opaque white corner and both
/// shapes drawn, the EMF's frame is 11 by 8.5 in, the HTML holds the PNG and no label, and nothing in the drawing or the selection moved.
#[test]
fn copy_page_picture_offers_the_pictures_alone_in_the_windows_order_and_changes_nothing() {
    bundled();
    let (session, _) = fixture();
    let (mut w, held) = host_window(session, Platform::Windows);
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    let revision = w.state().session().revision();
    run_command(&mut w, "window.copyPagePicture", json!({}));
    assert_eq!(count(&held), 1);
    let offered = formats(&held);
    assert_eq!(offered, [svg_format(), Format::Emf, Format::Png, Format::DibV5, html_format()]);
    assert!(!offered.contains(&shapes_format().unwrap()) && !offered.contains(&Format::Text), "no shapes and no text: {offered:?}");
    assert_eq!(w.state().selection(), [1], "the selection is as it was");
    assert_eq!(w.state().session().revision(), revision, "the drawing is not changed");
    assert!(w.state().session().clipboard().is_none(), "the session's own copy is not made");
    let (width, height, rgba) = read_png(&latest(&held, &Format::Png));
    assert_eq!((width, height), (1056, 816));
    assert_eq!(pixel(&rgba, width, 0, 0), [255, 255, 255, 255], "the corner is opaque white paper");
    assert_eq!(pixel(&rgba, width, 288, 576), [255, 0, 0, 255], "the rectangle (2,2)-(4,3) in");
    assert_eq!(pixel(&rgba, width, 48, 768), [0, 0, 255, 255], "the background page's square");
    let emf = latest(&held, &Format::Emf);
    let word = |at: usize| i32::from_le_bytes(emf[at..at + 4].try_into().unwrap());
    assert_eq!([word(32), word(36)], [27940, 21590], "the EMF's frame is 11 by 8.5 in");
    let html = String::from_utf8(latest(&held, &html_format())).unwrap();
    assert!(html.contains("<img src=\"data:image/png;base64,") && !html.contains("<p>"), "the HTML holds the PNG alone: {html}");
    assert_eq!(w.state().notice(), Some("Copied page Page-1 as a picture"));
}

/// The picture-only item of each system: its pictures in its order, and no shapes, no web form of them, no text and no labels.
#[test]
fn the_picture_only_item_of_each_system_has_its_pictures_and_nothing_else() {
    bundled();
    let (session, _) = fixture();
    let picture = session.page_picture(1).unwrap();
    let wanted = [
        (Platform::Windows, vec![svg_format(), Format::Emf, Format::Png, Format::DibV5, html_format()]),
        (Platform::Mac, vec![pdf_format(), svg_format(), Format::Png, tiff_format(), html_format()]),
        (Platform::Unix, vec![svg_format(), Format::Png, html_format()]),
    ];
    for (platform, list) in wanted {
        let (mut item, notes) = page_picture_item(&picture, platform);
        assert_eq!(item.formats(), list, "{platform:?}");
        assert!(notes.is_empty(), "{notes:?}");
        let html = String::from_utf8(fetch(&mut item, &html_format())).unwrap();
        assert!(
            html.contains("<img src=\"data:image/png;base64,") && html.contains("width=\"1056\" height=\"816\"") && !html.contains("<p>"),
            "{platform:?}: {html}"
        );
    }
}

/// An empty page gives a 1056 by 816 white picture, a background page its own, and the command with no `page` takes the page on view: Copy Page as Picture runs
/// on any page.
#[test]
fn copy_page_picture_runs_on_an_empty_page_a_background_page_and_the_page_on_view() {
    bundled();
    let (session, background) = fixture();
    let (mut w, held) = host_window(session, Platform::Unix);
    // Added with no page to copy, so it has no background page of its own.
    let empty = made(&mut w, "page.add", json!({}));
    for page in [1, background, empty] {
        assert!(w.state().command_enabled("window.copyPagePicture").is_ok(), "page {page}");
    }
    run_command(&mut w, "window.copyPagePicture", json!({"page": empty}));
    let (width, height, rgba) = read_png(&latest(&held, &Format::Png));
    assert_eq!((width, height), (1056, 816));
    assert!(rgba.as_chunks::<4>().0.iter().all(|p| *p == [255, 255, 255, 255]), "an empty page is all paper");
    run_command(&mut w, "window.copyPagePicture", json!({"page": background}));
    let (width, height, rgba) = read_png(&latest(&held, &Format::Png));
    assert_eq!(pixel(&rgba, width, 48, height - 48), [0, 0, 255, 255], "the background page's own square");
    // With no `page` it is the page on view.
    run_command(&mut w, "page.select", json!({"id": empty}));
    run_command(&mut w, "window.copyPagePicture", json!({}));
    let (width, _, rgba) = read_png(&latest(&held, &Format::Png));
    assert_eq!(pixel(&rgba, width, 288, 576), [255, 255, 255, 255], "the empty page on view, not page 1");
    assert_eq!(count(&held), 3);
    // A page that is not there is refused, and nothing is handed over.
    let refused = w.state_mut().execute("window.copyPagePicture", &json!({"page": 999})).unwrap_err().to_string();
    assert!(refused.contains("999"), "{refused}");
    assert_eq!(count(&held), 3);
}

/// The vector for a page of 200 by 100 in: no PNG, no `CF_DIBV5` and no HTML, the status bar says so, and the SVG and the EMF are still offered.
#[test]
fn copy_page_picture_of_a_page_past_the_bitmap_bounds_offers_no_bitmap_and_says_so() {
    bundled();
    let (session, _) = fixture();
    let (mut w, held) = host_window(session, Platform::Windows);
    let big = made(&mut w, "page.add", json!({"like": 1}));
    run_command(&mut w, "page.size", json!({"page": big, "width": 200.0, "height": 100.0}));
    run_command(&mut w, "window.copyPagePicture", json!({"page": big}));
    assert_eq!(formats(&held), [svg_format(), Format::Emf]);
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.starts_with("Copied page ") && notice.contains("not offered as a bitmap"), "{notice}");
    assert!(latest(&held, &svg_format()).starts_with(b"<"), "the SVG is still made");
}

/// A window with no host clipboard refuses the call in words, and an unknown parameter is refused as for every window command.
#[test]
fn copy_page_picture_needs_a_system_clipboard_and_takes_only_a_page() {
    bundled();
    let (session, _) = fixture();
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    let refused = w.state_mut().execute("window.copyPagePicture", &json!({})).unwrap_err().to_string();
    assert!(refused.contains("no system clipboard"), "{refused}");
    let params = w.state_mut().execute("window.copyPagePicture", &json!({"colour": "red"})).unwrap_err().to_string();
    assert!(params.contains("colour"), "{params}");
}

// ---- the page tab menu --------------------------------------------------------------------------------------------------------------

fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        input(w, Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
    }
    w.step();
    w.step();
}

fn rect_of(w: &Window, name: &str) -> egui::Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn right_click_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    right_click(w, at);
}

fn click_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    click(w, at);
    w.rest();
}

fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// The row is on the page tab's menu after Duplicate, enabled on a page, a background page and an empty page, and a click on it copies that tab's page (a
/// right click on a tab shows its page first, as it always has).
#[test]
fn the_page_tab_menu_has_copy_page_as_picture_after_duplicate_and_it_copies_the_page_of_the_tab() {
    bundled();
    let (session, background) = fixture();
    let (mut w, held) = host_window(session, Platform::Unix);
    // Added with no page to copy, so it has no background page of its own.
    let empty = made(&mut w, "page.add", json!({}));
    right_click_on(&mut w, "page-tab.1");
    let mut rows = elements_named(&w, "page-menu.");
    rows.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y));
    let names: Vec<&str> = rows.iter().map(|(n, ..)| n.strip_prefix("page-menu.").unwrap()).collect();
    let after = names.iter().position(|n| *n == "Duplicate").map(|at| names.get(at + 1).copied());
    assert_eq!(after, Some(Some("Copy Page as Picture")), "{names:?}");
    assert!(is_enabled(&w, "page-menu.Copy Page as Picture"));
    crate::editing::key(&mut w, egui::Key::Escape, Modifiers::NONE);
    for tab in [background, empty] {
        right_click_on(&mut w, &format!("page-tab.{tab}"));
        assert!(is_enabled(&w, "page-menu.Copy Page as Picture"), "the row is enabled on page {tab}");
        crate::editing::key(&mut w, egui::Key::Escape, Modifiers::NONE);
    }
    // A click copies the page of the tab: the background page.
    right_click_on(&mut w, &format!("page-tab.{background}"));
    click_on(&mut w, "page-menu.Copy Page as Picture");
    assert_eq!(count(&held), 1);
    let (width, height, rgba) = read_png(&latest(&held, &Format::Png));
    assert_eq!(pixel(&rgba, width, 48, height - 48), [0, 0, 255, 255]);
    let name = w.state().session().document().unwrap().page(background).unwrap().name.to_string();
    assert_eq!(w.state().notice(), Some(format!("Copied page {name} as a picture").as_str()));
}

// ---- a paste of the picture ----------------------------------------------------------------------------------------------------------

/// What a Windows or an X11 and Wayland clipboard lists for each format of `item`, with its bytes.
fn listed(item: &mut Item, platform: Platform) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    for format in item.formats() {
        let name = match (&format, platform) {
            (Format::Emf, _) => "CF_ENHMETAFILE".to_owned(),
            (Format::DibV5, _) => "CF_DIBV5".to_owned(),
            (Format::Png, Platform::Windows) => "PNG".to_owned(),
            (Format::Png, _) => "image/png".to_owned(),
            (Format::Custom(custom), Platform::Windows) => custom.windows().to_owned(),
            (Format::Custom(custom), _) => custom.mime().to_owned(),
            _ => continue,
        };
        out.push((name, fetch(item, &format)));
    }
    out
}

/// And the vector: a paste of Copy Page as Picture into a DiaCraft drawing is **one picture shape**, 11 by 8.5 in, in one undo step: not the
/// shapes of the SVG beside it, which the item marks as a picture.
#[test]
fn a_paste_of_the_page_picture_into_a_drawing_is_one_picture_shape_of_the_pages_size() {
    bundled();
    for platform in [Platform::Windows, Platform::Unix] {
        let (session, _) = fixture();
        let picture = session.page_picture(1).unwrap();
        let (mut item, _) = page_picture_item(&picture, platform);
        let held = listed(&mut item, platform);
        let held: Vec<(&str, &[u8])> = held.iter().map(|(name, bytes)| (name.as_str(), bytes.as_slice())).collect();
        let mut clip = Clip::new(platform, &held);
        let ShapesOffer::External(content) = read(&mut clip) else { panic!("{platform:?}: {:?}", clip.asked) };
        // A page big enough that a picture of 11 by 8.5 in is not made smaller to fit within 80 percent of it.
        let mut target = Session::new();
        target.execute("file.new", &json!({})).unwrap();
        target.execute("page.size", &json!({"width": 20.0, "height": 20.0})).unwrap();
        let before = target.document().unwrap().clone();
        assert_eq!(target.receive_clipboard(ClipboardOffer::External(&content)).unwrap(), Received::External);
        let answer = target.execute("edit.paste_external", &json!({"x": 4.0, "y": 4.0})).unwrap();
        let ids: Vec<u64> = answer["ids"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
        assert_eq!(ids.len(), 1, "{platform:?}: {answer}");
        let doc = target.document().unwrap();
        let shape = doc.page(1).unwrap().shapes.iter().find(|shape| u64::from(shape.id) == ids[0]).unwrap();
        assert_eq!(shape.kind, ShapeType::Foreign, "{platform:?}: a picture shape");
        let cell = |name: &str| shape.sheet.cells.get(name).unwrap().value.as_ref().unwrap().number().unwrap();
        assert!(
            (cell("Width") - 11.0).abs() < 1.0e-3 && (cell("Height") - 8.5).abs() < 1.0e-3,
            "{platform:?}: {} by {}",
            cell("Width"),
            cell("Height")
        );
        target.execute("edit.undo", &json!({})).unwrap();
        assert_eq!(target.document().unwrap(), &before, "{platform:?}: one undo step");
    }
}

// ---- a look ---------------------------------------------------------------------------------------------------------------------------

/// Pictures of the page tab's menu with Copy Page as Picture, and of the status bar after it, written to the folder `COPYPAGEPIC_SHOTS` names, for a person to look at, in
/// a wide and a narrow window. Not a test of anything.
#[test]
#[ignore = "writes pictures of Copy Page as Picture to COPYPAGEPIC_SHOTS, for a person to look at"]
fn a_look_at_copy_page_as_picture() {
    bundled();
    let dir = std::path::PathBuf::from(std::env::var_os("COPYPAGEPIC_SHOTS").expect("COPYPAGEPIC_SHOTS names the folder to write to"));
    for (size, name) in [([1280.0_f32, 900.0_f32], "wide"), ([820.0, 640.0], "narrow")] {
        let textures = crate::stencils::Textures::default();
        let (session, background) = fixture();
        let held = Shared::default();
        let app = DiacraftApp::new(session, None)
            .with_inline_pictures(bundled_drawer())
            .with_system_clipboard(Box::new(Recorder(Arc::clone(&held))))
            .with_copy_platform(Platform::Windows);
        let mut w = crate::support::fast_window_with(app, size, textures.clone());
        w.rest();
        let shot = |w: &Window, what: &str| crate::stencils::save_png(&dir.join(format!("{name}-{what}.png")), crate::stencils::paint(w, &textures));
        right_click_on(&mut w, &format!("page-tab.{background}"));
        shot(&w, "1-menu");
        click_on(&mut w, "page-menu.Copy Page as Picture");
        shot(&w, "2-copied");
        // What the host was handed, written beside the window's own pictures: the page's PNG as the clipboard holds it.
        std::fs::write(dir.join(format!("{name}-3-clipboard.png")), latest(&held, &Format::Png)).unwrap();
    }
}
