//! The pictures a Copy puts on the system clipboard: the item of each system in its order, the bytes of each format, and the window's Copy
//! with a selection or with nothing selected, through a clipboard of the tests' own in the place of the system's.

use std::io::Cursor;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use base64::Engine as _;
use diacraft_clipboard::{ClipboardError, Format, Item, Written};
use diacraft_engine::Session;
use diacraft_engine::draw::{ClipboardPicture, Raster};
use diacraft_opc::xml::{El, parse};
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::system_clipboard::{
    PendingOffer, Platform, Put, ShapesOffer, Wake, cf_html, copy_item, dib_v5, html_document, picture_cap, shapes_format, tiff_rgba,
};
use diacraft_ui_egui::{DiacraftApp, SystemClipboard};
use egui::{Event, Key};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::editing::{key, shape_ids};
use crate::support::{Rest, Window, call, controlled_with, fast_window, fast_window_at, move_to, press, run_command};

fn bundled() {
    diacraft_engine::measure::use_bundled_fonts();
}

fn custom(windows: &str, mac: &str, mime: &str) -> Format {
    Format::Custom(diacraft_clipboard::CustomFormat::new(windows, mac, mime).unwrap())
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

fn web_map() -> Format {
    custom("Web Custom Format Map", "org.w3.web-custom-format.map", "application/web;type=\"custom/formatmap\"")
}

fn web_data() -> Format {
    custom("Web Custom Format0", "org.w3.web-custom-format.type-0", "application/web;type=\"custom/format0\"")
}

/// A format the fake host leaves out, and why.
fn left_out(format: Format, why: &str) -> (Format, ClipboardError) {
    (format, ClipboardError::Render(why.to_owned()))
}

/// Every text of the element and of the elements inside it, in document order.
fn words_of(el: &El) -> String {
    let mut out = el.text();
    for child in el.elements() {
        out.push_str(&words_of(child));
    }
    out
}

fn soon() -> Instant {
    Instant::now() + Duration::from_secs(60)
}

fn fetch(item: &mut Item, format: &Format) -> Vec<u8> {
    item.fetch(format, soon()).unwrap_or_else(|e| panic!("{format:?}: {e}")).unwrap_or_else(|| panic!("{format:?} is not offered")).to_vec()
}

/// A drawing of two rectangles `Alpha` (filled red) and `<Ünïcødé ✓ & "two">` with a third `SECRET` between them, and the copy of the two.
fn copied() -> (Session, Vec<u8>, String, ClipboardPicture) {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    for x in [1.5, 3.5, 5.5] {
        s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 6.0})).unwrap();
    }
    s.execute("shape.set_text", &json!({"id": 1, "text": "Alpha"})).unwrap();
    s.execute("shape.set_text", &json!({"id": 2, "text": "SECRET"})).unwrap();
    s.execute("shape.set_text", &json!({"id": 3, "text": "<Ünïcødé ✓ & \"two\">"})).unwrap();
    s.execute("shape.format", &json!({"ids": [1], "fill": "#FF0000"})).unwrap();
    s.execute("edit.copy", &json!({"ids": [1, 3], "page": 1})).unwrap();
    let fragment = s.clipboard_fragment().unwrap().unwrap().fragment;
    let labels = "Alpha\n<Ünïcødé ✓ & \"two\">".to_owned();
    let picture = s.clipboard_picture().unwrap();
    (s, fragment, labels, picture)
}

fn item_for(platform: Platform) -> (Item, Vec<String>) {
    let (_, fragment, labels, picture) = copied();
    copy_item(Some(&fragment), &labels, Some(&picture), platform)
}

#[test]
fn a_copy_offers_the_shapes_the_vector_pictures_the_bitmaps_and_html_in_each_system_s_order_and_no_plain_text() {
    bundled();
    let shapes = shapes_format().unwrap();
    let wanted = [
        // The EMF after the SVG and before the bitmaps, on Windows alone.
        (Platform::Windows, vec![shapes.clone(), web_map(), web_data(), svg_format(), Format::Emf, Format::Png, Format::DibV5, html_format()]),
        (Platform::Mac, vec![shapes.clone(), web_map(), web_data(), pdf_format(), svg_format(), Format::Png, tiff_format(), html_format()]),
        (Platform::Unix, vec![shapes.clone(), web_map(), web_data(), svg_format(), Format::Png, html_format()]),
    ];
    for (platform, formats) in wanted {
        let (item, notes) = item_for(platform);
        assert_eq!(item.formats(), formats, "{platform:?}");
        assert!(!item.formats().contains(&Format::Text), "a copy that holds shapes offers no plain text: {platform:?}");
        assert!(notes.is_empty(), "{notes:?}");
    }
    // Shapes with no labels put no text and no made-up space there; HTML holds the picture alone.
    let (_, fragment, _, picture) = copied();
    let (mut item, _) = copy_item(Some(&fragment), "", Some(&picture), Platform::Unix);
    assert!(!item.formats().contains(&Format::Text));
    let html = String::from_utf8(fetch(&mut item, &html_format())).unwrap();
    assert!(html.contains("<img ") && !html.contains("<p>"), "{html}");
    // With no picture the item is the shapes' item as it was.
    let (item, _) = copy_item(Some(&fragment), "Alpha", None, Platform::Windows);
    assert_eq!(item.formats(), [shapes, web_map(), web_data()]);
}

/// The width and height in pixels of a PNG, and its straight RGBA.
fn read_png(bytes: &[u8]) -> (u32, u32, Vec<u8>, Option<(u32, u32)>) {
    let mut reader = png::Decoder::new(Cursor::new(bytes)).read_info().unwrap();
    let ppm = reader.info().pixel_dims.map(|d| (d.xppu, d.yppu));
    let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut rgba).unwrap();
    rgba.truncate(info.buffer_size());
    (info.width, info.height, rgba, ppm)
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

#[test]
fn each_format_s_bytes_are_the_selection_in_that_format() {
    bundled();
    let (mut item, _) = item_for(Platform::Windows);
    let png = fetch(&mut item, &Format::Png);
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    let (w, h, rgba, ppm) = read_png(&png);
    assert_eq!(ppm, Some((3780, 3780)), "96 pixels to the inch");
    assert!(w > 400 && h > 90, "two 1 in rectangles 3 in apart: {w} by {h}");
    let svg = fetch(&mut item, &svg_format());
    let root = parse(&svg).unwrap();
    assert_eq!(root.attr("width").unwrap().parse::<u32>().unwrap(), w);
    assert!(words_of(&root).contains("Alpha") && !words_of(&root).contains("SECRET"));
    // CF_DIBV5: a 124-byte BITMAPV5HEADER of 32-bit BGRA with its masks, bottom-up, then the pixels and nothing else.
    let dib = fetch(&mut item, &Format::DibV5);
    assert_eq!(u32_at(&dib, 0), 124);
    assert_eq!((u32_at(&dib, 4), u32_at(&dib, 8)), (w, h), "a positive height: bottom-up");
    assert_eq!((u16::from_le_bytes([dib[12], dib[13]]), u16::from_le_bytes([dib[14], dib[15]])), (1, 32));
    assert_eq!(u32_at(&dib, 16), 3, "BI_BITFIELDS");
    assert_eq!(u32_at(&dib, 20), w * h * 4);
    assert_eq!((u32_at(&dib, 24), u32_at(&dib, 28)), (3780, 3780));
    assert_eq!([u32_at(&dib, 40), u32_at(&dib, 44), u32_at(&dib, 48), u32_at(&dib, 52)], [0x00FF_0000, 0x0000_FF00, 0x0000_00FF, 0xFF00_0000]);
    assert_eq!(u32_at(&dib, 56), 0x7352_4742, "sRGB");
    assert_eq!(u32_at(&dib, 108), 4, "LCS_GM_IMAGES");
    assert_eq!(dib.len(), 124 + (w * h * 4) as usize);
    // Pixel by pixel, bottom row first: the colour is the PNG's, and a clear pixel is clear white, so that a reader that drops alpha sees paper.
    for y in 0..h {
        for x in 0..w {
            let p = ((y * w + x) * 4) as usize;
            let d = 124 + (((h - 1 - y) * w + x) * 4) as usize;
            let (png, dib) = (&rgba[p..p + 4], &dib[d..d + 4]);
            let want = if png[3] == 0 { [255, 255, 255, 0] } else { [png[2], png[1], png[0], png[3]] };
            assert_eq!(dib, want, "at {x} {y}");
        }
    }
}

#[test]
fn the_mac_offers_a_pdf_and_a_tiff_of_the_same_picture() {
    bundled();
    let (mut item, _) = item_for(Platform::Mac);
    let png = fetch(&mut item, &Format::Png);
    let (w, h, rgba, _) = read_png(&png);
    let pdf = fetch(&mut item, &pdf_format());
    assert!(pdf.starts_with(b"%PDF-"));
    let tiff = fetch(&mut item, &tiff_format());
    assert!(tiff.starts_with(b"II*\0"), "little-endian TIFF");
    let mut reader = tiff::decoder::Decoder::new(Cursor::new(&tiff)).unwrap();
    assert_eq!(reader.dimensions().unwrap(), (w, h));
    assert_eq!(reader.colortype().unwrap(), tiff::ColorType::RGBA(8));
    assert_eq!(reader.get_tag_u32(tiff::tags::Tag::ExtraSamples).unwrap(), 2, "alpha not premultiplied");
    assert_eq!(reader.get_tag_u32(tiff::tags::Tag::ResolutionUnit).unwrap(), 2, "inches");
    let tiff::decoder::DecodingResult::U8(pixels) = reader.read_image().unwrap() else { panic!("8 bits") };
    assert_eq!(pixels, rgba, "the same pixels as the PNG");
}

/// The header's offsets of a CF_HTML block, as the block's own text says them.
fn offset(block: &str, name: &str) -> usize {
    let line = block.lines().find(|l| l.starts_with(name)).unwrap_or_else(|| panic!("no {name}"));
    line[name.len() + 1..].trim().parse().unwrap()
}

#[test]
fn the_windows_html_counts_its_offsets_in_bytes_v1() {
    // V1 of the clipboard spec: a fragment of 24 bytes, its four accented letters two bytes each.
    let block = cf_html("<b>Alpha</b> Ünïcødé");
    assert_eq!(block.len(), 197);
    let text = std::str::from_utf8(&block).unwrap();
    assert!(text.starts_with("Version:0.9\r\nStartHTML:0000000105\r\n"), "{text}");
    assert_eq!(
        (offset(text, "StartHTML"), offset(text, "StartFragment"), offset(text, "EndFragment"), offset(text, "EndHTML")),
        (105, 139, 163, 197)
    );
    assert_eq!(&block[139..163], "<b>Alpha</b> Ünïcødé".as_bytes());
    assert_eq!(&block[105..139], b"<html><body>\r\n<!--StartFragment-->");
    assert!(text.ends_with("<!--EndFragment-->\r\n</body></html>"));
}

#[test]
fn the_html_holds_the_picture_and_the_labels_with_each_system_s_offsets() {
    bundled();
    for platform in [Platform::Windows, Platform::Mac, Platform::Unix] {
        let (mut item, _) = item_for(platform);
        let png = fetch(&mut item, &Format::Png);
        let (w, h, ..) = read_png(&png);
        let html = fetch(&mut item, &html_format());
        let text = std::str::from_utf8(&html).unwrap();
        let fragment = if platform == Platform::Windows {
            let (start, end) = (offset(text, "StartFragment"), offset(text, "EndFragment"));
            assert_eq!(offset(text, "EndHTML"), html.len(), "the offsets are in bytes");
            assert!(html[..offset(text, "StartHTML")].ends_with(b"\r\n") && html[offset(text, "StartHTML")..].starts_with(b"<html>"));
            std::str::from_utf8(&html[start..end]).unwrap().to_owned()
        } else {
            assert!(text.starts_with("<html>") && text.contains("charset=utf-8"), "{platform:?}: {text}");
            let (_, rest) = text.split_once("<!--StartFragment-->").unwrap();
            rest.split_once("<!--EndFragment-->").unwrap().0.to_owned()
        };
        assert!(fragment.contains("<p>Alpha<br>&lt;Ünïcødé ✓ &amp; &quot;two&quot;&gt;</p>"), "{platform:?}: {fragment}");
        assert!(fragment.contains(&format!("width=\"{w}\" height=\"{h}\"")), "{platform:?}: {fragment}");
        assert!(!fragment.contains("SECRET"));
        let (_, data) = fragment.split_once("data:image/png;base64,").unwrap();
        let data = data.split_once('"').unwrap().0;
        assert_eq!(base64::engine::general_purpose::STANDARD.decode(data).unwrap(), png, "{platform:?}: the same PNG");
    }
}

#[test]
fn the_html_stays_within_its_bytes_before_it_is_built() {
    let png = vec![7u8; 3_000];
    // 4,000 bytes of base64 and the rest do not fit 4,000.
    let refused = html_document(Some((&png, 10, 10)), "", false, 4_000);
    assert!(refused.as_ref().is_err_and(|why| why.contains("4000")), "{refused:?}");
    assert!(html_document(Some((&png, 10, 10)), "", false, 8_000).is_ok());
    // The labels alone, and neither of the two.
    let alone = html_document(None, "Alpha\nBeta", false, 4_000).unwrap();
    assert!(String::from_utf8(alone).unwrap().contains("<p>Alpha<br>Beta</p>"));
    assert!(html_document(None, "", false, 4_000).is_err());
    assert!(html_document(None, &"&".repeat(2_000), false, 4_000).is_err(), "escaping grows the labels");
}

fn raster(width: u32, height: u32) -> Raster {
    Raster { width, height, rgba: vec![0; (width as usize) * (height as usize) * 4] }
}

#[test]
fn a_bitmap_is_refused_past_its_bytes_before_it_is_made() {
    assert_eq!(dib_v5(&raster(2, 2), 124 + 16).unwrap().len(), 140);
    assert!(dib_v5(&raster(2, 2), 139).is_err());
    assert!(tiff_rgba(&raster(2, 2), 40).is_err());
    // A raster that says more pixels than it holds is refused, not read past.
    let short = Raster { width: 1_000_000, height: 1_000_000, rgba: vec![0; 16] };
    assert!(dib_v5(&short, usize::MAX).is_err());
    assert!(tiff_rgba(&short, usize::MAX).is_err());
    assert!(dib_v5(&Raster { width: 0, height: 0, rgba: Vec::new() }, 1_000).is_err());
}

#[test]
fn each_system_gives_a_picture_the_bytes_a_paste_is_given() {
    assert_eq!(picture_cap(Platform::Windows), 64 * 1024 * 1024);
    assert_eq!(picture_cap(Platform::Mac), 16 * 1024 * 1024);
    assert_eq!(picture_cap(Platform::Unix), 16 * 1024 * 1024);
}

#[test]
fn a_picture_too_large_for_a_bitmap_is_left_out_and_said_and_the_vector_pictures_stay() {
    bundled();
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0})).unwrap();
    s.execute("shape.resize", &json!({"id": 1, "x": 0.0, "y": 0.0, "width": 400.0, "height": 400.0})).unwrap();
    s.execute("edit.copy", &json!({"ids": [1]})).unwrap();
    let picture = s.clipboard_picture().unwrap();
    let (item, notes) = copy_item(None, "Alpha", Some(&picture), Platform::Windows);
    assert_eq!(item.formats(), [svg_format(), Format::Emf, html_format()], "a copy that holds a picture offers no plain text either");
    assert!(notes.iter().any(|n| n.contains("bitmap") && n.contains("too large")), "{notes:?}");
}

/// The EMF of a copy is an enhanced metafile of the selection: its header record, its signature, and as many bytes as the header says.
#[test]
fn the_windows_emf_is_an_enhanced_metafile_of_the_selection() {
    bundled();
    let (mut item, _) = item_for(Platform::Windows);
    let emf = fetch(&mut item, &Format::Emf);
    assert_eq!(u32_at(&emf, 0), 1, "EMR_HEADER");
    assert_eq!(u32_at(&emf, 40), 0x464D_4520, "\" EMF\"");
    assert_eq!(u32_at(&emf, 48) as usize, emf.len());
    let png = fetch(&mut item, &Format::Png);
    let (w, h, ..) = read_png(&png);
    // The frame is in hundredths of a millimetre: the PNG's pixels at 96 to the inch, within a pixel.
    let frame = |at: usize| f64::from(u32_at(&emf, at) as i32);
    let (fw, fh) = ((frame(32) - frame(24)) * 96.0 / 2540.0, (frame(36) - frame(28)) * 96.0 / 2540.0);
    assert!((fw - f64::from(w)).abs() <= 1.5 && (fh - f64::from(h)).abs() <= 1.5, "frame {fw} by {fh}, PNG {w} by {h}");
}

/// A copy the EMF writer refuses still offers the shapes and the other pictures; the EMF alone is refused, in the writer's words.
#[test]
fn an_emf_the_writer_refuses_is_left_out_in_its_words_and_the_other_formats_stay_v6() {
    bundled();
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0})).unwrap();
    s.execute("shape.resize", &json!({"id": 1, "x": 0.0, "y": 0.0, "width": 201.0, "height": 1.0})).unwrap();
    s.execute("edit.copy", &json!({"ids": [1]})).unwrap();
    let fragment = s.clipboard_fragment().unwrap().unwrap().fragment;
    let picture = s.clipboard_picture().unwrap();
    let (mut item, _) = copy_item(Some(&fragment), "Alpha", Some(&picture), Platform::Windows);
    assert!(item.formats().contains(&Format::Emf));
    match item.fetch(&Format::Emf, soon()) {
        // The area the writer measures holds the line's width too.
        Err(ClipboardError::Render(why)) => assert!(why.starts_with("201.") && why.ends_with(" inches are past the 200 of an EMF picture"), "{why}"),
        other => panic!("the EMF is refused: {other:?}"),
    }
    assert!(fetch(&mut item, &svg_format()).starts_with(b"<"), "the SVG is still made");
    assert!(!fetch(&mut item, &shapes_format().unwrap()).is_empty());
    assert!(!item.formats().contains(&Format::Text), "a copy that holds shapes offers no plain text");
    let html = String::from_utf8(fetch(&mut item, &html_format())).unwrap();
    assert!(html.contains("Alpha"), "the labels travel in the HTML: {html}");
}

// ---- the window --------------------------------------------------------------------------------------------------------------------

/// A host that keeps what it was handed, so that a test reads its formats whenever it likes, and answers a read with the shapes of the latest.
#[derive(Default)]
struct Held {
    items: Vec<Item>,
    /// What each item left out, and why.
    leave_out: Vec<(Format, ClipboardError)>,
    /// Formats the host claims both to offer and to have left out: a notice never names one of these as left out.
    contradicting: Vec<Format>,
    /// Whether the host makes every format when it is handed the item and leaves out what cannot be made, as the Windows client does.
    make: bool,
}

type Shared = Arc<Mutex<Held>>;

struct Recorder(Shared);

struct Offer(Option<ShapesOffer>);

impl PendingOffer for Offer {
    fn poll(&mut self) -> Option<ShapesOffer> {
        self.0.take()
    }
}

impl SystemClipboard for Recorder {
    fn put(&mut self, mut item: Item, _wake: Wake) -> Put {
        let mut held = self.0.lock().unwrap();
        let mut offered = item.formats();
        let mut left_out: Vec<(Format, ClipboardError)> = held.leave_out.iter().filter(|(format, _)| offered.contains(format)).cloned().collect();
        if held.make {
            for format in item.formats() {
                if let Err(why) = item.fetch(&format, soon()) {
                    left_out.push((format, why));
                }
            }
        }
        offered.retain(|f| !left_out.iter().any(|(l, _)| l == f));
        // A host that contradicts itself is a test of the window's care, not a clipboard any system makes.
        for format in &held.contradicting {
            if offered.contains(format) && !left_out.iter().any(|(l, _)| l == format) {
                left_out.push((format.clone(), ClipboardError::Render("no room for it".to_owned())));
            }
        }
        held.items.push(item);
        Put::Done(Written { offered, left_out })
    }

    fn read_shapes(&mut self, _trust_own: bool, _wake: Wake) -> Option<Box<dyn PendingOffer>> {
        let mut held = self.0.lock().unwrap();
        let answer = match held.items.last_mut() {
            Some(item) => match shapes_format().and_then(|f| item.fetch(&f, soon()).ok().flatten()) {
                Some(bytes) => ShapesOffer::Shapes(bytes.to_vec()),
                None => ShapesOffer::Other,
            },
            None => ShapesOffer::Empty,
        };
        Some(Box::new(Offer(Some(answer))))
    }
}

fn window(session: Session, held: &Shared) -> Window {
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_system_clipboard(Box::new(Recorder(Arc::clone(held))));
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    w
}

/// A window whose copies offer the formats of `platform`'s clipboard.
fn window_on(session: Session, held: &Shared, platform: Platform) -> Window {
    let app = DiacraftApp::new(session, None)
        .with_inline_pictures(bundled_drawer())
        .with_system_clipboard(Box::new(Recorder(Arc::clone(held))))
        .with_copy_platform(platform);
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    w
}

/// As [`window_on`] on a display of `ppp` pixels to a point (1.25 is Windows' 125% scaling); `size` is in points.
fn window_on_at(session: Session, held: &Shared, platform: Platform, ppp: f32) -> Window {
    let app = DiacraftApp::new(session, None)
        .with_inline_pictures(bundled_drawer())
        .with_system_clipboard(Box::new(Recorder(Arc::clone(held))))
        .with_copy_platform(platform);
    let mut w = fast_window_at(app, [1280.0, 900.0], ppp);
    w.rest();
    w
}

fn drawing() -> Session {
    let mut s = Session::new();
    // US units, so the page is the same on every system: a blank drawing takes the system's measurement region.
    s.execute("file.new", &json!({"units": "us"})).unwrap();
    for x in [1.5, 3.5, 5.5] {
        s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 6.0})).unwrap();
    }
    for (id, text) in [(1, "Alpha"), (2, "Beta"), (3, "Ünïcødé ✓")] {
        s.execute("shape.set_text", &json!({"id": id, "text": text})).unwrap();
    }
    s
}

fn send(w: &mut Window, event: Event) {
    w.input_mut().events.push(event);
    w.step();
    for _ in 0..4 {
        w.step();
    }
    w.rest();
}

fn count(held: &Shared) -> usize {
    held.lock().unwrap().items.len()
}

fn latest(held: &Shared, format: &Format) -> Vec<u8> {
    let mut held = held.lock().unwrap();
    fetch(held.items.last_mut().expect("an item was handed over"), format)
}

#[test]
fn a_window_copy_offers_the_pictures_of_the_selection_as_it_was() {
    bundled();
    let held = Shared::default();
    let mut w = window(drawing(), &held);
    run_command(&mut w, "edit.select", json!({"ids": [1, 3]}));
    send(&mut w, Event::Copy);
    assert_eq!(count(&held), 1);
    let formats = held.lock().unwrap().items[0].formats();
    assert!(formats.contains(&svg_format()) && formats.contains(&Format::Png) && formats.contains(&html_format()), "{formats:?}");
    assert!(!formats.contains(&Format::Text), "a copy that holds shapes offers no plain text: {formats:?}");
    // The drawing is edited and the shapes deleted before a program asks for a picture.
    run_command(&mut w, "shape.set_text", json!({"id": 1, "text": "Changed"}));
    run_command(&mut w, "shape.delete", json!({"ids": [1, 3]}));
    // The shapes' names are their titles; a run a face has no letter for (the tick) is drawn as outlines.
    let svg = words_of(&parse(&latest(&held, &svg_format())).unwrap());
    assert!(svg.contains("Alpha") && svg.contains("Rectangle.3") && !svg.contains("Changed") && !svg.contains("Beta"), "{svg}");
    let html = String::from_utf8(latest(&held, &html_format())).unwrap();
    assert!(html.contains("Alpha") && html.contains("Ünïcødé ✓"), "the labels travel in the HTML: {html}");
    assert!(w.state().notice().is_none(), "{:?}", w.state().notice());
}

#[test]
fn a_copy_with_nothing_selected_takes_the_page_in_view_and_its_shapes_paste_into_a_new_drawing_v7() {
    bundled();
    let held = Shared::default();
    let mut w = window(drawing(), &held);
    assert!(w.state().selection().is_empty());
    assert!(w.state().command_enabled("clipboard.copy").is_ok());
    assert!(w.state().command_enabled("clipboard.cut").is_err(), "a cut takes only what is selected");
    send(&mut w, Event::Copy);
    assert_eq!(count(&held), 1);
    let html = String::from_utf8(latest(&held, &html_format())).unwrap();
    assert!(html.contains("Alpha") && html.contains("Beta") && html.contains("Ünïcødé ✓"), "the labels travel in the HTML: {html}");
    assert!(!held.lock().unwrap().items[0].formats().contains(&Format::Text), "a copy that holds shapes offers no plain text");
    let (width, height, ..) = read_png(&latest(&held, &Format::Png));
    assert_eq!((width, height), (816, 1056), "the page, 8.5 by 11 inches (a blank drawing is portrait)");
    assert!(shape_ids(&w).len() == 3 && w.state().selection().is_empty(), "nothing moved and nothing selected");
    run_command(&mut w, "file.new", json!({}));
    send(&mut w, Event::Paste("anything".to_owned()));
    assert_eq!(shape_ids(&w).len(), 3);
}

#[test]
fn a_copy_with_nothing_selected_leaves_the_clipboard_alone_on_an_empty_page() {
    bundled();
    let held = Shared::default();
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    let mut w = window(s, &held);
    assert!(w.state().command_enabled("clipboard.copy").is_err());
    send(&mut w, Event::Copy);
    assert_eq!(count(&held), 0);
    assert!(w.state().session().clipboard().is_none());
}

#[test]
fn a_page_copy_s_labels_leave_out_the_shapes_on_a_hidden_layer() {
    bundled();
    let held = Shared::default();
    let mut s = drawing();
    s.execute("layer.add", &json!({"name": "Hidden"})).unwrap();
    s.execute("layer.assign", &json!({"ids": [2], "layers": ["Hidden"]})).unwrap();
    s.execute("layer.set", &json!({"layer": "Hidden", "visible": false})).unwrap();
    let mut w = window(s, &held);
    send(&mut w, Event::Copy);
    let html = String::from_utf8(latest(&held, &html_format())).unwrap();
    assert!(html.contains("Alpha") && html.contains("Ünïcødé ✓") && !html.contains("Beta"), "the labels that show travel in the HTML: {html}");
    assert!(!held.lock().unwrap().items[0].formats().contains(&Format::Text), "a copy that holds shapes offers no plain text");
    let svg = words_of(&parse(&latest(&held, &svg_format())).unwrap());
    assert!(!svg.contains("Beta"), "{svg}");
}

#[test]
fn a_cut_with_nothing_selected_cuts_nothing_and_a_cut_with_a_selection_takes_the_shapes_in_one_step() {
    bundled();
    let held = Shared::default();
    let mut w = window(drawing(), &held);
    send(&mut w, Event::Cut);
    assert_eq!((count(&held), shape_ids(&w).len()), (0, 3));
    run_command(&mut w, "edit.select", json!({"ids": [2]}));
    send(&mut w, Event::Cut);
    assert_eq!((count(&held), shape_ids(&w).len()), (1, 2));
    assert!(words_of(&parse(&latest(&held, &svg_format())).unwrap()).contains("Beta"), "the picture is of the shape cut");
    run_command(&mut w, "edit.undo", serde_json::Value::Null);
    assert_eq!(shape_ids(&w).len(), 3, "one undo");
}

#[test]
fn a_picture_left_off_the_clipboard_is_said_and_the_shapes_are_still_cut() {
    bundled();
    let held = Shared::default();
    held.lock().unwrap().leave_out = vec![left_out(Format::Png, "no room for it")];
    let mut w = window(drawing(), &held);
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    send(&mut w, Event::Cut);
    assert_eq!(shape_ids(&w).len(), 2, "the shapes are there, so the cut goes on");
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.contains("picture") && notice.contains("PNG") && notice.contains("no room for it"), "{notice}");
}

#[test]
fn a_copy_names_each_picture_format_the_system_clipboard_left_out() {
    bundled();
    let held = Shared::default();
    held.lock().unwrap().leave_out = vec![left_out(svg_format(), "no room for it"), left_out(Format::Png, "no room for it")];
    let mut w = window(drawing(), &held);
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    send(&mut w, Event::Copy);
    {
        let held = held.lock().unwrap();
        assert_eq!(held.items.len(), 1);
        assert!(held.items[0].formats().contains(&shapes_format().unwrap()), "the shapes are still offered");
    }
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.contains("SVG, PNG"), "{notice}");
    assert!(notice.contains("no room for it"), "{notice}");
    assert!(!notice.contains("HTML"), "HTML was offered, not left off: {notice}");
    assert!(!notice.contains("shapes"), "the shapes' format was offered, not left off: {notice}");
}

#[test]
fn a_long_first_reason_does_not_hide_a_later_left_out_format_s_name() {
    bundled();
    let held = Shared::default();
    let first = "the picture was too large to be made in the time this program allows ".repeat(6);
    held.lock().unwrap().leave_out = vec![left_out(svg_format(), &first), left_out(Format::Png, "no room for it")];
    let mut w = window(drawing(), &held);
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    send(&mut w, Event::Copy);
    let notice = w.state().notice().unwrap_or_default().to_owned();
    let svg = notice.find("SVG").unwrap_or_else(|| panic!("SVG is named: {notice}"));
    let png = notice.find("PNG").unwrap_or_else(|| panic!("PNG is named even when the first reason fills the notice: {notice}"));
    assert!(svg < png, "the formats keep the order they were left off in: {notice}");
    assert!(notice.chars().count() <= 400, "the notice stays within its display bound: {notice}");
}

#[test]
fn a_picture_notice_gives_each_left_out_format_its_own_reason() {
    bundled();
    let held = Shared::default();
    held.lock().unwrap().leave_out = vec![left_out(svg_format(), "the picture was too large"), left_out(Format::Png, "no room for it")];
    let mut w = window(drawing(), &held);
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    send(&mut w, Event::Copy);
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.contains("SVG") && notice.contains("the picture was too large"), "{notice}");
    assert!(notice.contains("PNG") && notice.contains("no room for it"), "{notice}");
    assert!(notice.find("SVG") < notice.find("PNG"), "the formats keep the order they were left off in: {notice}");
}

#[test]
fn a_single_picture_format_left_out_is_named_with_its_reason() {
    bundled();
    let held = Shared::default();
    held.lock().unwrap().leave_out = vec![left_out(Format::Png, "no room for it")];
    let mut w = window(drawing(), &held);
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    send(&mut w, Event::Copy);
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.contains("PNG") && notice.contains("no room for it"), "{notice}");
    assert!(!notice.contains("SVG") && !notice.contains("HTML"), "only PNG was left off: {notice}");
}

#[test]
fn a_copy_that_left_no_picture_out_says_nothing_of_one() {
    bundled();
    let held = Shared::default();
    let mut w = window(drawing(), &held);
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    send(&mut w, Event::Copy);
    assert!(w.state().notice().is_none(), "{:?}", w.state().notice());
}

#[test]
fn a_picture_the_host_both_offered_and_left_out_is_not_named_as_left_off() {
    bundled();
    let held = Shared::default();
    {
        let mut host = held.lock().unwrap();
        host.leave_out = vec![left_out(svg_format(), "no room for it")];
        host.contradicting = vec![Format::Png];
    }
    let mut w = window(drawing(), &held);
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    send(&mut w, Event::Copy);
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.contains("SVG"), "{notice}");
    assert!(!notice.contains("PNG"), "PNG was offered, so it is not left off: {notice}");
}

/// On Windows a copy whose EMF the writer refuses still puts the shapes, the other pictures and the text, and the status bar says the EMF was left out, in the
/// writer's words.
#[test]
fn a_windows_copy_whose_emf_is_refused_says_so_in_the_writer_s_words_v6() {
    bundled();
    let held = Shared::default();
    held.lock().unwrap().make = true;
    let mut s = drawing();
    s.execute("shape.resize", &json!({"id": 1, "x": 0.0, "y": 0.0, "width": 201.0, "height": 1.0})).unwrap();
    let mut w = window_on(s, &held, Platform::Windows);
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    send(&mut w, Event::Copy);
    {
        let held = held.lock().unwrap();
        assert_eq!(held.items.len(), 1);
        let formats = held.items[0].formats();
        assert!(formats.contains(&Format::Emf), "the EMF was offered, and refused when made: {formats:?}");
        assert!(formats.contains(&shapes_format().unwrap()) && formats.contains(&svg_format()), "{formats:?}");
        assert!(!formats.contains(&Format::Text), "a copy that holds shapes offers no plain text: {formats:?}");
    }
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.starts_with("The EMF picture was left out: 201.") && notice.contains(" inches are past the 200 of an EMF picture"), "{notice}");
    assert_eq!(shape_ids(&w).len(), 3, "a copy takes nothing off the page");
}

/// The EMF left out has a sentence of its own in the status bar, in the writer's words, and comes before the other pictures left off.
#[test]
fn an_emf_left_out_has_a_sentence_of_its_own_r31() {
    bundled();
    let held = Shared::default();
    held.lock().unwrap().leave_out = vec![left_out(Format::Emf, "the EMF picture would pass 500 bytes")];
    let mut w = window_on(drawing(), &held, Platform::Windows);
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    send(&mut w, Event::Copy);
    assert_eq!(w.state().notice(), Some("The EMF picture was left out: the EMF picture would pass 500 bytes"));
    held.lock().unwrap().leave_out = vec![left_out(Format::Png, "no room for it"), left_out(Format::Emf, "the EMF picture would pass 500 bytes")];
    send(&mut w, Event::Copy);
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.starts_with("The EMF picture was left out: the EMF picture would pass 500 bytes. "), "{notice}");
    assert!(notice.contains("left off the system clipboard: PNG (") && notice.ends_with("no room for it)"), "{notice}");
    assert!(!notice.contains("EMF,") && !notice.contains(", EMF"), "the EMF is not named again among the others: {notice}");
}

/// A copy the control channel makes puts no picture, and so no EMF, on the system clipboard.
#[test]
fn the_control_channel_s_copy_puts_no_emf_v12() {
    bundled();
    let held = Shared::default();
    let (mut w, tx) = controlled_with(|app| app.with_system_clipboard(Box::new(Recorder(Arc::clone(&held)))).with_copy_platform(Platform::Windows));
    for (command, params) in [
        ("file.new", json!({})),
        ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})),
        ("shape.set_text", json!({"id": 1, "text": "Alpha"})),
        ("edit.select", json!({"ids": [1]})),
        ("clipboard.copy", json!({})),
    ] {
        call(&mut w, &tx, "engine.execute", json!({"command": command, "params": params})).unwrap();
    }
    for _ in 0..4 {
        w.step();
    }
    w.rest();
    let held = held.lock().unwrap();
    assert!(held.items.iter().all(|item| !item.formats().contains(&Format::Emf)), "no EMF in a program's copy");
}

/// Ctrl+C in a shape's text box copies the box's characters, as rich and plain text: never the page or the shape, whose copy holds shapes and
/// pictures.
#[test]
fn a_text_box_keeps_the_copy_for_its_own_characters() {
    bundled();
    let held = Shared::default();
    let mut w = window(drawing(), &held);
    key(&mut w, Key::F2, egui::Modifiers::NONE);
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    key(&mut w, Key::F2, egui::Modifiers::NONE);
    assert!(w.state().command_enabled("clipboard.copy").is_ok(), "the box's characters are all selected");
    send(&mut w, Event::Copy);
    assert_eq!(count(&held), 1, "the box's own copy");
    assert_eq!(latest(&held, &Format::Text), b"Alpha");
    let formats = held.lock().unwrap().items[0].formats();
    assert!(formats.len() == 2 && formats[1] == Format::Text, "rich and plain text alone, no shapes and no picture: {formats:?}");
}

/// With nothing selected, text of a label selected in a pane is copied as that text: no page is copied over it.
#[test]
fn a_label_selected_in_a_pane_keeps_its_own_copy_when_nothing_is_selected() {
    bundled();
    let held = Shared::default();
    let mut w = window(drawing(), &held);
    run_command(&mut w, "window.pane", json!({"pane": "format_shape", "shown": true}));
    w.step();
    let rect = w.get_by_label("Select a shape to format it.").rect();
    let from = egui::pos2(rect.left() + 1.0, rect.top() + 4.0);
    let to = egui::pos2(rect.right() - 1.0, rect.bottom() - 4.0);
    let button = |pos, pressed| Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    for event in [Event::PointerMoved(from), button(from, true), Event::PointerMoved(to), button(to, false)] {
        w.input_mut().events.push(event);
        w.step();
    }
    w.input_mut().events.push(Event::Copy);
    w.step();
    let copied: Vec<String> = w
        .output()
        .platform_output
        .commands
        .iter()
        .filter_map(|c| if let egui::OutputCommand::CopyText(text) = c { Some(text.clone()) } else { None })
        .collect();
    assert!(copied.iter().any(|t| t.contains("shape to format")), "the label's text: {copied:?}");
    w.rest();
    assert_eq!(count(&held), 0, "no page was copied");
}

// ---- every route a person takes ----------------------------------------------------------------------------------------------

/// How a person asks for a Copy or a Cut: the event a desktop sends for the key, the key itself, Home › Copy or Cut on the ribbon, and the row of the right-click
/// menu.
#[derive(Clone, Copy, Debug)]
enum Asked {
    Event,
    Key,
    Ribbon,
    Menu,
}

const ASKED: [Asked; 4] = [Asked::Event, Asked::Key, Asked::Ribbon, Asked::Menu];

/// A right click at `pos`: the pointer comes, the button goes down and up.
fn right_click(w: &mut Window, pos: egui::Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: egui::Modifiers::NONE });
        w.step();
    }
    w.rest();
}

/// A click on the control called `name`, and the frames the copy needs to reach the host.
fn tap(w: &mut Window, name: &str) {
    assert!(w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled, "{name} can run");
    press(w, name);
    for _ in 0..4 {
        w.step();
    }
    w.rest();
}

/// What a person's Copy (a Cut with `cut`) asked by `asked` hands the host's clipboard of a Windows window on [`drawing`], with `ids` selected or, with none,
/// on the page: the formats of the one item, its HTML, and the shapes left on the page.
fn handed_by(asked: Asked, ids: &[u32], cut: bool) -> (Vec<Format>, String, usize) {
    bundled();
    let held = Shared::default();
    let mut w = window_on(drawing(), &held, Platform::Windows);
    run_command(&mut w, "edit.select", json!({ "ids": ids }));
    match asked {
        Asked::Event => send(&mut w, if cut { Event::Cut } else { Event::Copy }),
        Asked::Key => {
            key(&mut w, if cut { Key::X } else { Key::C }, egui::Modifiers::COMMAND);
            settle(&mut w);
        }
        Asked::Ribbon => tap(&mut w, if cut { "ribbon.Home.Cut" } else { "ribbon.Home.Copy" }),
        Asked::Menu => {
            // On the first shape selected, which keeps the selection, or on bare page with nothing selected.
            let (x, y) = if ids.is_empty() { (7.5, 2.0) } else { (1.5, 6.0) };
            let at = crate::editing::at(&w, x, y);
            right_click(&mut w, at);
            assert_eq!(w.state().selection(), ids, "{asked:?}: the right click keeps the selection");
            tap(&mut w, if cut { "menu.CanvasCut" } else { "menu.CanvasCopy" });
        }
    }
    assert_eq!(count(&held), 1, "{asked:?}: one item");
    let formats = held.lock().unwrap().items[0].formats();
    let html = String::from_utf8(latest(&held, &html_format())).unwrap();
    (formats, html, shape_ids(&w).len())
}

fn settle(w: &mut Window) {
    frames(w);
    w.rest();
}

/// Frames enough for a copy to reach the host, with no wait for the window to rest: a window with a control channel keeps drawing.
fn frames(w: &mut Window) {
    for _ in 0..4 {
        w.step();
    }
}

/// The offer a Windows copy of shapes makes: DiaCraft's shapes and their web form first, then SVG, EMF, PNG, `CF_DIBV5`
/// and HTML, and no plain text.
fn is_the_full_offer(formats: &[Format]) -> bool {
    formats.starts_with(&[shapes_format().unwrap(), web_map(), web_data()])
        && [svg_format(), Format::Emf, Format::Png, Format::DibV5, html_format()].iter().all(|f| formats.contains(f))
        && !formats.contains(&Format::Text)
}

/// Home › Copy and the right-click menu's Copy, clicked by a person, hand the host's clipboard the same offer as Ctrl+C: the shapes, the pictures and the
/// HTML, and no plain text. They are the `clipboard.copy` the control channel runs too, which keeps to the labels' text (the test below).
#[test]
fn a_person_s_copy_from_the_ribbon_or_the_menu_offers_what_ctrl_c_offers() {
    let (keys, ..) = handed_by(Asked::Event, &[1, 3], false);
    assert!(is_the_full_offer(&keys), "{keys:?}");
    for asked in ASKED {
        let (formats, html, left) = handed_by(asked, &[1, 3], false);
        assert_eq!(formats, keys, "{asked:?}");
        assert!(html.contains("Alpha") && html.contains("Ünïcødé ✓") && !html.contains("Beta"), "{asked:?}: the labels of the selection: {html}");
        assert_eq!(left, 3, "{asked:?}: a copy takes nothing off");
    }
}

/// Home › Cut and the right-click menu's Cut hand the host's clipboard the same offer as Ctrl+X, and take the shapes off once it has them.
#[test]
fn a_person_s_cut_from_the_ribbon_or_the_menu_offers_what_ctrl_x_offers() {
    let (keys, ..) = handed_by(Asked::Event, &[1, 3], true);
    assert!(is_the_full_offer(&keys), "{keys:?}");
    for asked in ASKED {
        let (formats, html, left) = handed_by(asked, &[1, 3], true);
        assert_eq!(formats, keys, "{asked:?}");
        assert!(html.contains("Alpha") && !html.contains("Beta"), "{asked:?}: {html}");
        assert_eq!(left, 1, "{asked:?}: the two shapes cut are gone");
    }
}

/// With nothing selected, Home › Copy and the right-click menu's Copy on bare page copy the page on view as Ctrl+C does: the same offer,
/// every label in the HTML, the page's picture, and no plain text.
#[test]
fn a_person_s_page_copy_from_the_ribbon_or_the_menu_offers_what_ctrl_c_offers() {
    let (keys, ..) = handed_by(Asked::Event, &[], false);
    assert!(is_the_full_offer(&keys), "{keys:?}");
    for asked in ASKED {
        let (formats, html, left) = handed_by(asked, &[], false);
        assert_eq!(formats, keys, "{asked:?}");
        assert!(html.contains("Alpha") && html.contains("Beta") && html.contains("Ünïcødé ✓"), "{asked:?}: every label of the page: {html}");
        assert_eq!(left, 3, "{asked:?}");
    }
}

/// **The control channel's copy and cut put the labels' text alone on the system clipboard** ("The control channel's copies put no picture";  it "puts no shapes there"):
/// by its own request, by a click on Home › Copy it hands the window, with nothing selected, and for a cut, which
/// takes the shapes off at once. A check of the system offer a person gets needs a real key press or click (the tests above).
#[test]
fn the_control_channel_s_copy_and_cut_put_the_labels_text_alone_clip_io_37_and_39() {
    bundled();
    let held = Shared::default();
    let (mut w, tx) = controlled_with(|app| app.with_system_clipboard(Box::new(Recorder(Arc::clone(&held)))).with_copy_platform(Platform::Windows));
    let execute = |w: &mut Window, command: &str, params: serde_json::Value| {
        call(w, &tx, "engine.execute", json!({"command": command, "params": params})).unwrap();
        frames(w);
    };
    execute(&mut w, "file.new", json!({"units": "us"}));
    for x in [1.5, 3.5, 5.5] {
        execute(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 4.0}));
    }
    for (id, text) in [(1, "Alpha"), (2, "Ünïcødé ✓"), (3, "Rotated E")] {
        execute(&mut w, "shape.set_text", json!({"id": id, "text": text}));
    }
    execute(&mut w, "edit.select", json!({"ids": [1, 2, 3]}));
    // The text of the last item handed over, and that it was text alone.
    let text_alone = |held: &Shared| -> Vec<String> {
        let formats = held.lock().unwrap().items.last().expect("an item was handed over").formats();
        assert_eq!(formats, [Format::Text], "text alone: no shapes, no picture, no HTML");
        String::from_utf8(latest(held, &Format::Text)).unwrap().lines().map(str::to_owned).collect()
    };
    execute(&mut w, "clipboard.copy", json!({}));
    assert_eq!(count(&held), 1);
    assert_eq!(text_alone(&held), ["Alpha", "Ünïcødé ✓", "Rotated E"], "the request's copy");
    let ribbon = call(&mut w, &tx, "ui.click", json!({"element": "ribbon.Home.Copy"}));
    assert!(ribbon.is_ok(), "{ribbon:?}");
    // The input the channel queued is handed to egui frame by frame, as the desktop's `raw_input_hook` hands it.
    for _ in 0..40 {
        let events = w.state_mut().next_input_frame();
        let idle = events.is_empty();
        w.input_mut().events.extend(events);
        w.step();
        if idle && w.state().pending_input() == 0 {
            break;
        }
    }
    frames(&mut w);
    assert_eq!(count(&held), 2, "a click the channel hands the window copies too");
    assert_eq!(text_alone(&held), ["Alpha", "Ünïcødé ✓", "Rotated E"], "the click's copy");
    execute(&mut w, "edit.select", json!({"ids": []}));
    execute(&mut w, "clipboard.copy", json!({}));
    assert_eq!(count(&held), 3);
    assert_eq!(text_alone(&held), ["Alpha", "Ünïcødé ✓", "Rotated E"], "the page's copy");
    execute(&mut w, "edit.select", json!({"ids": [2]}));
    execute(&mut w, "clipboard.cut", json!({}));
    assert_eq!(count(&held), 4);
    assert_eq!(text_alone(&held), ["Ünïcødé ✓"], "the cut");
    assert_eq!(w.state().session().document().unwrap().page(1).unwrap().shapes.len(), 2, "the shape is cut at once");
}

/// The EMF+ header's two dots to the inch are always 96 (owner ruling 2026-11-30, Q46 (a), revising Q44 (b) D1): a copy made while the
/// window's native scale is 1.25 has 96 both ways, so the picture pastes at its true size at every display scale.
#[test]
fn a_copy_at_125_percent_scale_writes_96_dots_to_the_inch_in_the_emf_plus_header() {
    bundled();
    let held = Shared::default();
    let mut w = window_on_at(drawing(), &held, Platform::Windows, 1.25);
    run_command(&mut w, "edit.select", json!({"ids": [1, 3]}));
    send(&mut w, Event::Copy);
    let emf = latest(&held, &Format::Emf);
    // The EMF header (108 bytes), then the EMF+ header's logical DPI both ways at words 36 and 37.
    assert_eq!(u32_at(&emf, 144), 96, "LogicalDpiX");
    assert_eq!(u32_at(&emf, 148), 96, "LogicalDpiY");
}

/// CodeRabbit s5-15 #5: a PNG that fits the room of a format while its base64 does not leaves the HTML with the labels alone.
#[test]
fn html_that_cannot_hold_the_picture_keeps_the_labels() {
    bundled();
    let (_, _, labels, picture) = copied();
    let (mut probe, _) = copy_item(None, &labels, Some(&picture), Platform::Unix);
    let png = fetch(&mut probe, &Format::Png);
    let (mut item, _) = copy_item(None, &labels, Some(&picture), Platform::Unix);
    // The item is filled so that the room left takes the PNG, and the labels, but not the PNG's base64 (four bytes for three).
    let room = png.len() + png.len() / 8;
    assert!(png.len().div_ceil(3) * 4 > room && room > png.len() && png.len() > 2_000, "{} bytes", png.len());
    for (n, size) in
        [diacraft_clipboard::MAX_OFFER_BYTES, diacraft_clipboard::MAX_ITEM_BYTES - diacraft_clipboard::MAX_OFFER_BYTES - room].into_iter().enumerate()
    {
        let filler = custom(&format!("Filler{n}"), &format!("app.diacraft.filler{n}"), &format!("application/x-filler{n}"));
        item.add(filler, vec![0; size]).unwrap();
    }
    let html = String::from_utf8(fetch(&mut item, &html_format())).unwrap();
    assert!(html.contains("Alpha") && !html.contains("<img "), "{html}");
}

/// A drawing whose copy's bitmap is past 4,194,304 pixels (2,048 by 2,048): as RGBA it is past the 16 MiB a format may be on macOS, X11 and Wayland, and
/// what is encoded from it is not. Two small shapes far apart: many pixels, little in them.
fn copied_wide() -> (Session, Vec<u8>) {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    for at in [1.5, 23.0] {
        s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": at, "y": at})).unwrap();
    }
    s.execute("edit.copy", &json!({"ids": [1, 2], "page": 1})).unwrap();
    let fragment = s.clipboard_fragment().unwrap().unwrap().fragment;
    (s, fragment)
}

/// The width and height of the PNG of `item`, checked to be past 4,194,304 pixels and within what a bitmap of a copy may be.
fn wide_png_size(item: &mut Item) -> (u32, u32) {
    let (width, height, ..) = read_png(&fetch(item, &Format::Png));
    let pixels = u64::from(width) * u64::from(height);
    assert!(pixels > 4_194_304 && pixels <= 16_000_000, "{pixels} pixels");
    (width, height)
}

#[test]
fn a_copy_past_4194304_pixels_still_offers_its_png_and_its_html_picture() {
    bundled();
    let (s, fragment) = copied_wide();
    for platform in [Platform::Unix, Platform::Mac] {
        let picture = s.clipboard_picture().unwrap();
        let (mut item, notes) = copy_item(Some(&fragment), "", Some(&picture), platform);
        assert!(notes.is_empty(), "{notes:?}");
        let (width, height) = wide_png_size(&mut item);
        let html = String::from_utf8(fetch(&mut item, &html_format())).unwrap();
        assert!(html.contains("<img ") && html.contains(&format!("width=\"{width}\" height=\"{height}\"")), "{platform:?}");
    }
}

#[test]
fn a_copy_past_4194304_pixels_still_offers_its_tiff_on_macos() {
    bundled();
    let (s, fragment) = copied_wide();
    let picture = s.clipboard_picture().unwrap();
    // The TIFF first, so that it is the format that has the bitmap made.
    let (mut item, _) = copy_item(Some(&fragment), "", Some(&picture), Platform::Mac);
    let tiff = fetch(&mut item, &tiff_format());
    assert!(tiff.starts_with(b"II*\0") && tiff.len() <= picture_cap(Platform::Mac), "{} bytes", tiff.len());
}

#[test]
fn a_tiff_past_the_macs_cap_is_refused() {
    // 2,100 by 2,100 pixels of noise, which LZW does not shorten: the file would be past 16 MiB.
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    let rgba = (0..2_100_usize * 2_100 * 4)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state.to_le_bytes()[4]
        })
        .collect();
    let refused = tiff_rgba(&Raster { width: 2_100, height: 2_100, rgba }, picture_cap(Platform::Mac));
    assert!(matches!(&refused, Err(why) if why.contains("TIFF")), "{:?}", refused.map(|t| t.len()));
}
