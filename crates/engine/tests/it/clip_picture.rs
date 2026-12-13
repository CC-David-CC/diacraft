//! The pictures of a copy: `edit.copy` with nothing selected, and the PNG, SVG and PDF that a copy offers other programs.
//! The pictures are read back by parsers that know nothing of the writers: the `png` crate, the strict XML parser of `diacraft-opc`
//! and the PDF interpreter of `craft-pdf`.

use std::sync::Arc;
use std::time::{Duration, Instant};

use diacraft_doc::{Master, Owner, Shape, ShapeList, ShapeType};
use diacraft_engine::draw::{ClipboardPicture, MAX_PICTURE_PIXELS, PICTURE_PPI, PictureBudget, PictureError};
use diacraft_engine::external::{self, Kind, Read};
use diacraft_engine::{ClipboardOffer, EngineError, Session};
use diacraft_opc::xml::{El, parse};
use serde_json::{Value as Json, json};

use crate::across::png as grey_png;
use crate::clip_shapes::{fragment_of, paste_from};
use crate::edit::{doc, drop_shape, id_of};
use crate::edit_foreign::Dir;
use crate::{blank_session, run, snapshot};

#[path = "../../../pdf/tests/it/readback.rs"]
#[allow(dead_code)]
pub(crate) mod readback;

fn bundled() {
    diacraft_engine::measure::use_bundled_fonts();
}

fn budget() -> PictureBudget {
    PictureBudget { deadline: Instant::now() + Duration::from_secs(120), max_bytes: 64 * 1024 * 1024 }
}

/// The picture of the session's copy.
fn picture(s: &Session) -> ClipboardPicture {
    s.clipboard_picture().expect("the copy has pictures")
}

/// A decoded PNG: width, height and straight RGBA bytes.
struct Image {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl Image {
    fn of(bytes: &[u8]) -> Image {
        let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
        let mut reader = decoder.read_info().expect("a PNG");
        let mut rgba = vec![0; reader.output_buffer_size().expect("a size")];
        let info = reader.next_frame(&mut rgba).expect("a frame");
        assert_eq!(info.color_type, png::ColorType::Rgba);
        rgba.truncate(info.buffer_size());
        Image { width: info.width, height: info.height, rgba }
    }

    fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let at = usize::try_from((y * self.width + x) * 4).unwrap();
        [self.rgba[at], self.rgba[at + 1], self.rgba[at + 2], self.rgba[at + 3]]
    }

    /// Whether any pixel with ink is near the colour `c`.
    fn has(&self, c: [u8; 3]) -> bool {
        self.rgba.as_chunks::<4>().0.iter().any(|p| p[3] > 200 && p.iter().zip(c).all(|(a, b)| a.abs_diff(b) < 30))
    }

    /// Whether no pixel of the column has ink.
    fn column_empty(&self, x: u32) -> bool {
        (0..self.height).all(|y| self.pixel(x, y)[3] == 0)
    }
}

/// The pixel of the picture where the paper point `(x, y)` (inches, from the page's lower-left corner) is drawn, `area` the picture's paper rectangle.
fn at(area: (f64, f64, f64, f64), x: f64, y: f64) -> (u32, u32) {
    let (left, _, _, top) = area;
    (((x - left) * PICTURE_PPI) as u32, ((top - y) * PICTURE_PPI) as u32)
}

fn svg_root(bytes: &[u8]) -> El {
    parse(bytes).expect("a well-formed SVG file")
}

fn svg_size(root: &El) -> (f64, f64) {
    (root.attr("width").unwrap().parse().unwrap(), root.attr("height").unwrap().parse().unwrap())
}

/// Every text of the element and of the elements inside it, in document order.
fn words_of(el: &El) -> String {
    let mut out = el.text();
    for child in el.elements() {
        out.push_str(&words_of(child));
    }
    out
}

fn pdf_text(bytes: &[u8]) -> String {
    readback::read(bytes).glyphs.iter().map(|g| g.text.as_str()).collect()
}

/// Puts shape `id` of page 1 with its lower-left corner at `(x, y)`, `w` by `h` inches, saying `text`.
fn place(s: &mut Session, id: u32, x: f64, y: f64, w: f64, h: f64, text: &str) {
    run(s, "shape.resize", json!({"id": id, "x": x, "y": y, "width": w, "height": h}));
    if !text.is_empty() {
        run(s, "shape.set_text", json!({"id": id, "text": text}));
    }
}

fn rectangle(s: &mut Session, x: f64, y: f64, w: f64, h: f64, text: &str) -> u32 {
    let id = drop_shape(s, "rectangle", x + w / 2.0, y + h / 2.0);
    place(s, id, x, y, w, h, text);
    id
}

fn copy_answer(s: &mut Session, params: Json) -> Json {
    run(s, "edit.copy", params)
}

#[test]
fn copy_with_nothing_selected_takes_every_shape_of_the_page_and_they_paste_in_a_new_drawing() {
    bundled();
    let mut s = blank_session();
    let one = rectangle(&mut s, 1.0, 5.0, 1.0, 1.0, "Alpha");
    let two = rectangle(&mut s, 3.0, 5.0, 1.0, 1.0, "Beta");
    rectangle(&mut s, 5.0, 5.0, 1.0, 1.0, "Gamma");
    run(&mut s, "connector.add", json!({"from": {"id": one}, "to": {"id": two}}));
    let answer = copy_answer(&mut s, json!({"page": 1}));
    assert_eq!(answer["copied"], 4, "three shapes and the connector between two of them");
    let bytes = s.clipboard_fragment().unwrap().unwrap().fragment;
    let mut other = blank_session();
    other.receive_clipboard(ClipboardOffer::Shapes(&bytes)).unwrap();
    let pasted = run(&mut other, "edit.paste", json!({}));
    assert_eq!(pasted["ids"].as_array().unwrap().len(), 4);
    assert_eq!(doc(&other).page(1).unwrap().shapes.len(), 4);
    assert_eq!(doc(&other).page(1).unwrap().connects.len(), 2, "the glue goes with them");
    // No page named: the first page that is not a background.
    assert_eq!(copy_answer(&mut s, json!({}))["page"], 1);
    // An empty list is nothing selected.
    assert_eq!(copy_answer(&mut s, json!({"ids": []}))["copied"], 4);
}

#[test]
fn copy_of_an_empty_page_is_refused_and_both_clipboards_stay() {
    bundled();
    let mut s = blank_session();
    let one = rectangle(&mut s, 1.0, 5.0, 1.0, 1.0, "Alpha");
    run(&mut s, "edit.copy", json!({"ids": [one]}));
    let held = s.clipboard_fragment().unwrap().unwrap().fragment;
    let page = id_of(&run(&mut s, "page.add", json!({})));
    let serial = s.copy_serial();
    let refused = s.execute("edit.copy", &json!({"page": page}));
    assert!(matches!(&refused, Err(EngineError::Failed { msg, .. }) if msg.contains("no shapes")), "{refused:?}");
    assert_eq!(s.copy_serial(), serial, "no new copy");
    assert_eq!(s.clipboard_fragment().unwrap().unwrap().fragment, held);
    assert!(s.execute("edit.copy", &json!({"page": 999})).is_err(), "a page that is not there");
}

#[test]
fn a_cut_and_a_duplicate_with_nothing_selected_stay_refused() {
    bundled();
    let mut s = blank_session();
    rectangle(&mut s, 1.0, 5.0, 1.0, 1.0, "Alpha");
    let before = snapshot(&s);
    for params in [json!({}), json!({"ids": []}), json!({"page": 1})] {
        assert!(s.execute("edit.cut", &params).is_err(), "{params}");
        assert!(s.execute("shape.duplicate", &params).is_err(), "{params}");
    }
    let now = snapshot(&s);
    assert_eq!(now.document, before.document);
    assert_eq!(now.undo_steps, before.undo_steps);
}

/// Two selected rectangles with, between and over them, shapes that are not selected.
struct Neighbours {
    s: Session,
    a: u32,
    b: u32,
}

fn neighbours() -> Neighbours {
    let mut s = blank_session();
    let a = rectangle(&mut s, 1.0, 5.0, 2.0, 1.0, "Alpha");
    let b = rectangle(&mut s, 6.0, 5.0, 2.0, 1.0, "Ünïcødé");
    // Between the two, inside the box that holds them: it stays behind.
    let between = rectangle(&mut s, 4.0, 5.0, 1.0, 1.0, "SECRET");
    // Over A's right end and reaching past the box: it stays behind too.
    let over = rectangle(&mut s, 2.5, 4.5, 0.75, 2.0, "HIDDEN");
    run(&mut s, "shape.format", json!({"ids": [between], "fill": "#FF00FF"}));
    run(&mut s, "shape.format", json!({"ids": [over], "fill": "#00FF00"}));
    run(&mut s, "shape.format", json!({"ids": [a], "fill": "#FF0000"}));
    run(&mut s, "shape.format", json!({"ids": [b], "fill": "#0000FF"}));
    Neighbours { s, a, b }
}

#[test]
fn a_selection_picture_holds_the_selection_and_nothing_of_the_shapes_between_it() {
    bundled();
    let mut n = neighbours();
    run(&mut n.s, "edit.copy", json!({"ids": [n.a, n.b]}));
    let picture = picture(&n.s);
    assert!(!picture.is_whole_page());
    let area = picture.area(&budget()).unwrap();
    // The two rectangles and half a stroke around them, one pixel of margin.
    assert!((area.0 - 1.0).abs() < 0.05 && (area.2 - 8.0).abs() < 0.05, "{area:?}");
    assert!((area.1 - 5.0).abs() < 0.05 && (area.3 - 6.0).abs() < 0.05, "{area:?}");
    let image = Image::of(&picture.png(&budget()).unwrap());
    assert_eq!((image.width, image.height), (((area.2 - area.0) * PICTURE_PPI).round() as u32, ((area.3 - area.1) * PICTURE_PPI).round() as u32));
    assert!(image.has([255, 0, 0]) && image.has([0, 0, 255]));
    assert!(!image.has([255, 0, 255]), "the shape between them is not there");
    assert!(!image.has([0, 255, 0]), "the shape over one is not there");
    let (x, y) = at(area, 4.5, 5.5);
    assert_eq!(image.pixel(x, y)[3], 0, "between the two is transparent");
    let (x, y) = at(area, 2.8, 5.2);
    assert_eq!(image.pixel(x, y), [255, 0, 0, 255], "inside A, where the unselected shape lies over it");

    let svg = picture.svg(&budget()).unwrap();
    assert!(svg.starts_with(b"<?xml"));
    let root = svg_root(&svg);
    let (w, h) = svg_size(&root);
    assert!((w - f64::from(image.width)).abs() < 1e-6 && (h - f64::from(image.height)).abs() < 1e-6, "{w} {h}");
    let words = words_of(&root);
    assert!(words.contains("Alpha") && words.contains("Ünïcødé"), "{words}");
    assert!(!words.contains("SECRET") && !words.contains("HIDDEN"), "{words}");
    let raw = String::from_utf8(svg).unwrap().to_lowercase();
    assert!(!raw.contains("#ff00ff") && !raw.contains("#00ff00"), "no paint of an unselected shape");

    let pdf = picture.pdf(&budget()).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    let seen = readback::read(&pdf);
    assert_eq!(seen.pages, 1);
    assert!(
        (seen.size.0 - f64::from(image.width) * 0.75).abs() < 0.01 && (seen.size.1 - f64::from(image.height) * 0.75).abs() < 0.01,
        "{:?}",
        seen.size
    );
    let words = pdf_text(&pdf);
    assert!(words.contains("Alpha") && words.contains("Ünïcødé"), "{words}");
    assert!(!words.contains("SECRET") && !words.contains("HIDDEN"), "{words}");
}

#[test]
fn a_selection_of_a_host_takes_its_colored_data_graphic_and_leaves_out_a_shape_between_them() {
    bundled();
    let mut s = blank_session();
    let host = rectangle(&mut s, 3.0, 6.0, 2.0, 1.0, "Host");
    run(&mut s, "shape.format", json!({"ids": [host], "fill": "#FFFFFF"}));
    let applied = run(&mut s, "data_graphic.apply", json!({"design": "reef-beads", "ids": [host]}));
    assert_eq!(applied["graphics"][0]["shape"], json!(host), "the graphic is attached to the host");
    assert!(applied["graphics"][0]["graphic"].as_u64().is_some(), "the graphic is a shape of the page");
    // Between the host and its graphic, inside the box the copy takes, and not selected.
    let between = rectangle(&mut s, 4.7, 5.7, 0.25, 0.15, "UNRELATED");
    run(&mut s, "shape.format", json!({"ids": [between], "fill": "#FF00FF"}));

    let answer = copy_answer(&mut s, json!({"ids": [host]}));
    assert_eq!(answer["copied"], 2, "the host and the graphic attached to it");
    let selection = picture(&s);
    assert!(!selection.is_whole_page());
    let area = selection.area(&budget()).unwrap();
    // The host's box and the graphic below it, with a pixel of margin: the unselected shape lies inside.
    assert!(area.0 <= 3.0 && area.2 >= 5.0, "{area:?}");
    assert!(area.1 >= 5.6 && area.1 <= 5.75 && area.3 >= 7.0, "{area:?}");
    let image = Image::of(&selection.png(&budget()).unwrap());
    assert!(image.has([0, 122, 140]), "the graphic's teal is drawn");
    assert!(!image.has([255, 0, 255]), "the unselected shape between them is not drawn");

    let svg = selection.svg(&budget()).unwrap();
    let words = words_of(&svg_root(&svg));
    assert!(words.contains("Host") && !words.contains("UNRELATED"), "{words}");
    let paint = String::from_utf8(svg).unwrap().to_lowercase();
    assert!(paint.contains("#007a8c"), "the graphic is composed in the SVG");
    assert!(!paint.contains("#ff00ff"), "no paint of the unselected shape");

    // The shapes format carries the same two shapes, and the copied graphic stays attached to the copied host.
    let mut dest = blank_session();
    let pasted = paste_from(&mut dest, &fragment_of(&s));
    let ids = pasted["ids"].as_array().unwrap();
    assert_eq!(ids.len(), 2, "the host and its graphic: {ids:?}");
    assert_eq!(doc(&dest).page(1).unwrap().shapes.len(), 2, "the unrelated shape is not in the fragment");
    let listed = run(&mut dest, "data_graphic.list", json!({}));
    let links = listed["graphics"].as_array().unwrap();
    assert_eq!(links.len(), 1);
    assert_eq!(links[0]["shape"].as_u64(), Some(ids[0].as_u64().unwrap()), "the copied host");
    assert_eq!(links[0]["graphic"].as_u64(), Some(ids[1].as_u64().unwrap()), "the copied graphic");

    // A copy of the whole page still holds the shape between them.
    assert_eq!(copy_answer(&mut s, json!({"page": 1}))["copied"], 3);
    let page = picture(&s);
    assert!(page.is_whole_page());
    let page_image = Image::of(&page.png(&budget()).unwrap());
    assert!(page_image.has([255, 0, 255]), "the page copy holds every shape");
    assert!(page_image.has([0, 122, 140]), "and the graphic");
    assert!(words_of(&svg_root(&page.svg(&budget()).unwrap())).contains("UNRELATED"));
}

#[test]
fn the_picture_is_the_copy_as_it_was_taken_whatever_happens_to_the_drawing_after() {
    bundled();
    let mut n = neighbours();
    run(&mut n.s, "edit.copy", json!({"ids": [n.a, n.b]}));
    let early = picture(&n.s);
    let wanted = (early.png(&budget()).unwrap(), early.svg(&budget()).unwrap(), early.pdf(&budget()).unwrap());
    // A second picture of the same copy, rendered only after the shapes are changed and gone.
    let late = picture(&n.s);
    run(&mut n.s, "shape.set_text", json!({"id": n.a, "text": "CHANGED"}));
    run(&mut n.s, "shape.format", json!({"ids": [n.b], "fill": "#FFFF00"}));
    run(&mut n.s, "shape.resize", json!({"id": n.a, "x": 0.5, "y": 0.5, "width": 4.0, "height": 4.0}));
    run(&mut n.s, "shape.delete", json!({"ids": [n.a, n.b]}));
    let got = (late.png(&budget()).unwrap(), late.svg(&budget()).unwrap(), late.pdf(&budget()).unwrap());
    assert_eq!(got.0, wanted.0);
    assert_eq!(got.1, wanted.1);
    assert_eq!(pdf_text(&got.2), pdf_text(&wanted.2));
    // A cut takes the picture before the shapes go.
    let mut n = neighbours();
    run(&mut n.s, "edit.cut", json!({"ids": [n.a, n.b]}));
    assert_eq!(picture(&n.s).png(&budget()).unwrap(), wanted.0);
}

#[test]
fn the_outline_of_a_thick_line_is_inside_the_picture_with_one_pixel_to_spare() {
    bundled();
    let mut s = blank_session();
    let a = rectangle(&mut s, 2.0, 5.0, 2.0, 1.0, "");
    run(&mut s, "shape.format", json!({"ids": [a], "weight": 20.0, "line": "#000000", "fill": "#FFFFFF"}));
    run(&mut s, "edit.copy", json!({"ids": [a]}));
    let image = Image::of(&picture(&s).png(&budget()).unwrap());
    // 2 in and the line's 20 pt, at 96 pixels to the inch, and a pixel of margin on each side.
    let expect = ((2.0 + 20.0 / 72.0) * PICTURE_PPI).ceil() as u32 + 2;
    assert!(image.width.abs_diff(expect) <= 1, "{} for {expect}", image.width);
    assert!(image.column_empty(0) && image.column_empty(image.width - 1), "the margin is clear");
    assert!(!image.column_empty(2) && !image.column_empty(image.width - 3), "the stroke reaches the margin");
}

/// A group made a master named `Labelled pair`, with an instance on page 1 whose members take their text from it.
fn grouped_master(s: &mut Session) -> u32 {
    let left = rectangle(s, 1.0, 2.0, 1.0, 0.5, "Left part");
    let right = rectangle(s, 2.5, 2.0, 1.0, 0.5, "Right part");
    let group = id_of(&run(s, "shape.group", json!({"ids": [left, right]})));
    s.edit("Make a master", |d| {
        let place = d.find_shape(Owner::Page(1), group).unwrap();
        let held: Shape = (**d.shape(&place).unwrap()).clone();
        let mut master = Master { id: 90, name_u: Some(Arc::from("Labelled pair")), ..Master::default() };
        master.shapes = ShapeList::from_vec(vec![Arc::new(held.clone())]);
        d.add_master(master).unwrap();
        let mut instance = held;
        instance.kind = ShapeType::Group;
        instance.master = Some(90);
        instance.name = Some(Arc::from("Pair of boxes"));
        instance.children = ShapeList::from_vec(
            instance
                .children
                .iter()
                .map(|m| {
                    let mut member = (**m).clone();
                    member.master_shape = Some(member.id);
                    member.text = None;
                    Arc::new(member)
                })
                .collect(),
        );
        let mut page = (**d.pages.get(0).unwrap()).clone();
        let slot = page.shapes.iter().position(|sh| sh.id == group).unwrap();
        page.shapes.set(slot, Arc::new(instance)).unwrap();
        d.pages.set(0, Arc::new(page)).unwrap();
        Ok(())
    })
    .unwrap();
    group
}

#[test]
fn a_named_grouped_master_a_connector_with_its_end_a_rotated_shape_and_a_picture_are_drawn() {
    bundled();
    let dir = Dir::new();
    let mut s = blank_session();
    let group = grouped_master(&mut s);
    let a = rectangle(&mut s, 1.0, 6.0, 1.0, 1.0, "From");
    let b = rectangle(&mut s, 4.0, 6.0, 1.0, 1.0, "To");
    let connector = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    run(&mut s, "shape.format", json!({"ids": [connector], "end_arrow": 4, "line": "#008000", "weight": 3.0}));
    let turned = rectangle(&mut s, 6.0, 3.0, 1.0, 1.0, "");
    run(&mut s, "shape.format", json!({"ids": [turned], "fill": "#FF0000"}));
    run(&mut s, "shape.rotate", json!({"ids": [turned], "angle": 45}));
    let file = dir.path("shade.png");
    std::fs::write(&file, grey_png(0x40)).unwrap();
    let pictured = id_of(&run(&mut s, "insert.picture", json!({"path": file, "x": 7.0, "y": 6.5, "width": 1.0, "height": 1.0})));
    let ids = [group, a, b, connector, turned, pictured];
    run(&mut s, "edit.copy", json!({"ids": ids}));
    let picture = picture(&s);
    let area = picture.area(&budget()).unwrap();
    // From the group's left edge to the picture's right edge, and from the group's bottom to the top of the picture.
    assert!((area.0 - 1.0).abs() < 0.05 && (area.2 - 7.5).abs() < 0.05, "{area:?}");
    assert!((area.1 - 2.0).abs() < 0.05 && (area.3 - 7.0).abs() < 0.05, "{area:?}");
    let image = Image::of(&picture.png(&budget()).unwrap());
    // The rotated square reaches half its diagonal from its pin: the corner above is drawn.
    let (x, y) = at(area, 6.5, 3.5 + 0.65);
    assert_eq!(image.pixel(x, y), [255, 0, 0, 255], "the tip of the turned square");
    let (x, y) = at(area, 6.1, 3.9);
    assert_eq!(image.pixel(x, y)[3], 0, "where the corner of the square was before it was turned");
    let (x, y) = at(area, 7.0, 6.5);
    assert_eq!(image.pixel(x, y), [0x40, 0x40, 0x40, 0x40], "the picture's own pixels, its own transparency kept");
    assert!(image.has([0, 128, 0]), "the connector and its arrow");
    let svg = picture.svg(&budget()).unwrap();
    let root = svg_root(&svg);
    let words = words_of(&root);
    for want in ["Left part", "Right part", "From", "To", "Pair of boxes"] {
        assert!(words.contains(want), "{want} in {words}");
    }
    assert!(String::from_utf8(svg).unwrap().contains("data:image/png;base64,"), "the picture rides in the file");
    let pdf = readback::read(&picture.pdf(&budget()).unwrap());
    assert_eq!(pdf.images.len(), 1);
}

#[test]
fn a_copy_of_the_page_is_the_page_with_its_background_and_white_paper() {
    bundled();
    let mut s = blank_session();
    let one = rectangle(&mut s, 1.0, 5.0, 1.0, 1.0, "Alpha");
    run(&mut s, "shape.format", json!({"ids": [one], "fill": "#FF0000"}));
    let background = id_of(&run(&mut s, "page.add", json!({"background": true})));
    let behind = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": background, "x": 4.0, "y": 2.0})));
    run(&mut s, "shape.format", json!({"ids": [behind], "page": background, "fill": "#0000FF"}));
    run(&mut s, "shape.set_text", json!({"id": behind, "page": background, "text": "Behind"}));
    run(&mut s, "page.background", json!({"page": 1, "background": background}));
    run(&mut s, "edit.copy", json!({"page": 1}));
    let picture = picture(&s);
    assert!(picture.is_whole_page());
    // A new drawing's page is 11 by 8.5 inches.
    assert_eq!(picture.area(&budget()).unwrap(), (0.0, 0.0, 11.0, 8.5));
    let image = Image::of(&picture.png(&budget()).unwrap());
    assert_eq!((image.width, image.height), (1056, 816));
    assert_eq!(image.pixel(0, 0), [255, 255, 255, 255], "white paper");
    assert!(image.has([255, 0, 0]) && image.has([0, 0, 255]), "the page and its background");
    let root = svg_root(&picture.svg(&budget()).unwrap());
    assert_eq!(svg_size(&root), (1056.0, 816.0));
    assert!(words_of(&root).contains("Alpha") && words_of(&root).contains("Behind"));
    let pdf = readback::read(&picture.pdf(&budget()).unwrap());
    assert_eq!(pdf.size, (792.0, 612.0));
}

#[test]
fn a_member_of_a_group_copied_alone_is_drawn_where_it_is_on_the_page() {
    bundled();
    let mut s = blank_session();
    let one = rectangle(&mut s, 3.0, 4.0, 1.0, 1.0, "");
    let two = rectangle(&mut s, 5.0, 4.0, 1.0, 1.0, "");
    run(&mut s, "shape.format", json!({"ids": [two], "fill": "#FF0000"}));
    run(&mut s, "shape.group", json!({"ids": [one, two]}));
    run(&mut s, "edit.copy", json!({"ids": [two]}));
    let picture = picture(&s);
    let area = picture.area(&budget()).unwrap();
    assert!((area.0 - 5.0).abs() < 0.05 && (area.2 - 6.0).abs() < 0.05 && (area.1 - 4.0).abs() < 0.05, "{area:?}");
    assert!(Image::of(&picture.png(&budget()).unwrap()).has([255, 0, 0]));
}

#[test]
fn pictures_past_the_bounds_are_refused_before_they_are_made() {
    bundled();
    let mut s = blank_session();
    let wide = rectangle(&mut s, 1.0, 5.0, 400.0, 1.0, "");
    run(&mut s, "edit.copy", json!({"ids": [wide]}));
    let picture = picture(&s);
    let refused = picture.check_raster();
    assert!(matches!(&refused, Err(PictureError::TooLarge(why)) if why.contains("pixels")), "{refused:?}");
    assert!(matches!(picture.raster(&budget()), Err(PictureError::TooLarge(_))));
    assert!(matches!(picture.png(&budget()), Err(PictureError::TooLarge(_))));
    assert!(matches!(picture.pdf(&budget()), Err(PictureError::TooLarge(_))), "past a PDF page");
    let emf = picture.emf(&budget());
    assert!(matches!(&emf, Err(PictureError::TooLarge(why)) if why.contains("past the 200 of an EMF picture")), "{emf:?}");
    assert!(picture.svg(&budget()).is_ok(), "a vector file holds it");
    // Many pixels, though no side is long.
    let side = (MAX_PICTURE_PIXELS as f64).sqrt() / PICTURE_PPI + 1.0;
    let big = rectangle(&mut s, 1.0, 5.0, side, side, "");
    run(&mut s, "edit.copy", json!({"ids": [big]}));
    assert!(matches!(self::picture(&s).png(&budget()), Err(PictureError::TooLarge(_))));
    // A shape 900,000 inches away is past the coordinates a picture takes.
    let far = rectangle(&mut s, 9.0e5, 5.0, 1.0, 1.0, "");
    let near = rectangle(&mut s, 1.0, 5.0, 1.0, 1.0, "");
    run(&mut s, "edit.copy", json!({"ids": [far, near]}));
    let p = self::picture(&s);
    for refused in [p.png(&budget()).map(|_| ()), p.svg(&budget()).map(|_| ()), p.pdf(&budget()).map(|_| ()), p.emf(&budget()).map(|_| ())] {
        assert!(matches!(refused, Err(PictureError::TooLarge(_))), "{refused:?}");
    }
}

#[test]
fn the_budget_s_bytes_and_deadline_hold() {
    bundled();
    let mut s = blank_session();
    let a = rectangle(&mut s, 1.0, 5.0, 2.0, 1.0, "Alpha");
    run(&mut s, "edit.copy", json!({"ids": [a]}));
    let small = PictureBudget { max_bytes: 40, ..budget() };
    for refused in [
        picture(&s).png(&small).map(|_| ()),
        picture(&s).svg(&small).map(|_| ()),
        picture(&s).pdf(&small).map(|_| ()),
        picture(&s).emf(&small).map(|_| ()),
    ] {
        assert!(matches!(refused, Err(PictureError::TooLarge(_))), "{refused:?}");
    }
    assert!(matches!(picture(&s).raster(&small), Err(PictureError::TooLarge(_))), "the RGBA bytes are past the bytes the clipboard takes");
    let late = PictureBudget { deadline: Instant::now(), max_bytes: 64 * 1024 * 1024 };
    for refused in [
        picture(&s).png(&late).map(|_| ()),
        picture(&s).svg(&late).map(|_| ()),
        picture(&s).pdf(&late).map(|_| ()),
        picture(&s).emf(&late).map(|_| ()),
    ] {
        assert!(matches!(refused, Err(PictureError::TooSlow(_))), "{refused:?}");
    }
    // A picture refused for its budget is made when asked again with room.
    let p = picture(&s);
    assert!(p.png(&late).is_err());
    assert!(p.png(&budget()).is_ok());
}

/// The clipboard is given a PNG's bytes, not those of the bitmap it is encoded from: the budget holds the first.
#[test]
fn a_png_is_held_to_its_own_bytes_and_not_to_those_of_its_bitmap() {
    bundled();
    let mut s = blank_session();
    let a = rectangle(&mut s, 1.0, 5.0, 2.0, 1.0, "");
    run(&mut s, "edit.copy", json!({"ids": [a]}));
    // The bitmap is about 194 by 98 pixels, 76,000 bytes of RGBA; its PNG is far smaller.
    let narrow = PictureBudget { max_bytes: 20_000, ..budget() };
    let png = picture(&s).png(&narrow).unwrap();
    let image = Image::of(&png);
    assert!(image.rgba.len() > narrow.max_bytes && png.len() <= narrow.max_bytes, "{} and {}", image.rgba.len(), png.len());
    // The same when the bitmap was made for an earlier format.
    let p = picture(&s);
    p.raster(&budget()).unwrap();
    assert!(p.png(&narrow).is_ok());
    assert!(matches!(p.raster(&narrow), Err(PictureError::TooLarge(_))), "the bitmap itself is held to the bytes");
}

#[test]
fn a_flat_line_has_a_picture_as_thick_as_its_stroke() {
    bundled();
    let mut s = blank_session();
    let line = id_of(&run(&mut s, "connector.add", json!({"from": {"x": 1.0, "y": 5.0}, "to": {"x": 3.0, "y": 5.0}})));
    run(&mut s, "shape.format", json!({"ids": [line], "weight": 6.0, "line": "#000000", "begin_arrow": 0, "end_arrow": 0}));
    run(&mut s, "edit.copy", json!({"ids": [line]}));
    let image = Image::of(&picture(&s).png(&budget()).unwrap());
    // 6 pt is 8 pixels; the round caps reach 4 pixels past each end.
    assert!(image.height.abs_diff(10) <= 1, "{}", image.height);
    assert!(image.width.abs_diff(202) <= 2, "{}", image.width);
}

#[test]
fn shapes_that_draw_nothing_have_no_picture() {
    bundled();
    let mut s = blank_session();
    let bare = rectangle(&mut s, 1.0, 5.0, 2.0, 1.0, "");
    run(&mut s, "shape.format", json!({"ids": [bare], "fill": "none", "line": "none"}));
    run(&mut s, "edit.copy", json!({"ids": [bare]}));
    let p = picture(&s);
    for refused in [p.png(&budget()).map(|_| ()), p.svg(&budget()).map(|_| ()), p.pdf(&budget()).map(|_| ()), p.emf(&budget()).map(|_| ())] {
        assert_eq!(refused, Err(PictureError::Nothing));
    }
}

/// A copy read from another drawing is a paste's: it offers no picture.
#[test]
fn a_copy_read_from_the_system_clipboard_has_no_picture() {
    bundled();
    let mut s = blank_session();
    let a = rectangle(&mut s, 1.0, 5.0, 2.0, 1.0, "Alpha");
    run(&mut s, "edit.copy", json!({"ids": [a]}));
    let bytes = s.clipboard_fragment().unwrap().unwrap().fragment;
    let mut other = blank_session();
    other.receive_clipboard(ClipboardOffer::Shapes(&bytes)).unwrap();
    assert!(other.clipboard_picture().is_none());
    assert!(blank_session().clipboard_picture().is_none());
}

/// The first letter of the SVG's `<text>` of `word`: where its transform puts its first x and its y, in CSS pixels.
fn svg_text_origin(root: &El, word: &str) -> Option<(f64, f64)> {
    if root.local() == "text" && root.text().starts_with(word) {
        let nums = |v: &str| -> Vec<f64> { v.split([' ', ',', '(', ')']).filter_map(|t| t.parse().ok()).collect() };
        let m = nums(root.attr("transform")?);
        let x = *nums(root.attr("x")?).first()?;
        let y = *nums(root.attr("y")?).first()?;
        return Some((m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]));
    }
    root.elements().find_map(|e| svg_text_origin(e, word))
}

/// CLIP.EMF: the EMF of a copy of a 2 in by 1 in rectangle is the PNG's size, its frame that size at 96 to the inch, and it reads back with the
/// reader: the rectangle 192 by 96 pixels, red, its 1 pt line, and its label as text where the SVG puts it.
#[test]
fn v11_the_emf_of_a_copy_is_its_true_size_and_reads_back() {
    bundled();
    let mut s = blank_session();
    let a = rectangle(&mut s, 1.0, 5.0, 2.0, 1.0, "Alpha");
    run(&mut s, "shape.format", json!({"ids": [a], "fill": "#FF0000", "line": "#000000", "weight": 1.0}));
    run(&mut s, "edit.copy", json!({"ids": [a]}));
    let picture = picture(&s);
    let image = Image::of(&picture.png(&budget()).unwrap());
    let emf = picture.emf(&budget()).unwrap();
    let word = |at: usize| i32::from_le_bytes(emf[at..at + 4].try_into().unwrap());
    let (w, h) = (i32::try_from(image.width).unwrap(), i32::try_from(image.height).unwrap());
    assert_eq!([word(8), word(12), word(16), word(20)], [0, 0, w - 1, h - 1], "Bounds: the PNG's pixels");
    let frame = |px: i32| (f64::from(px) * 2540.0 / 96.0).round() as i32;
    assert_eq!([word(24), word(28), word(32), word(36)], [0, 0, frame(w), frame(h)], "Frame");
    // DiaCraft's own paste of another program's EMF takes it at the frame's size: the PNG's pixels at 96 to the inch.
    let diacraft_engine::external::Content::Picture(pasted) = crate::external_paste::content(diacraft_engine::external::Kind::Emf, &emf) else {
        panic!("a picture")
    };
    let (iw, ih) = (f64::from(w) / 96.0, f64::from(h) / 96.0);
    assert!((pasted.info.width - iw).abs() < 1.0e-3 && (pasted.info.height - ih).abs() < 1.0e-3, "{:?}", pasted.info);

    let pic = diacraft_metafile::parse(&emf).unwrap();
    assert!(pic.report.is_empty(), "{:?}", pic.report.entries());
    assert!((pic.width - f64::from(w)).abs() < 0.03 && (pic.height - f64::from(h)).abs() < 0.03, "{} {}", pic.width, pic.height);
    // The rectangle: a fill of red and a line of 1 pt (1.333 pixels), on a path whose corners are 192 by 96 pixels apart.
    let paths: Vec<&diacraft_metafile::PathItem> =
        pic.items.iter().filter_map(|i| if let diacraft_metafile::Drawn::Path(p) = &i.drawn { Some(&**p) } else { None }).collect();
    let red =
        paths.iter().find(|p| p.fill.as_ref().is_some_and(|f| f.paint == diacraft_metafile::Paint::Solid([255, 0, 0, 255]))).expect("a red fill");
    let (mut x0, mut y0, mut x1, mut y1) = (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
    for seg in &red.path.segs {
        if let diacraft_metafile::Seg::Move(p) | diacraft_metafile::Seg::Line(p) = seg {
            (x0, y0, x1, y1) = (x0.min(p[0]), y0.min(p[1]), x1.max(p[0]), y1.max(p[1]));
        }
    }
    assert!((x1 - x0 - 192.0).abs() < 0.1 && (y1 - y0 - 96.0).abs() < 0.1, "{x0} {y0} {x1} {y1}");
    let line = paths.iter().find_map(|p| p.stroke.as_ref()).expect("a line");
    assert!((line.width - 4.0 / 3.0).abs() < 1.0e-3, "{}", line.width);
    assert_eq!(line.paint, diacraft_metafile::Paint::Solid([0, 0, 0, 255]));
    // The label is text, its first letter where the SVG's is, within half a twip.
    let texts: Vec<&diacraft_metafile::TextItem> =
        pic.items.iter().filter_map(|i| if let diacraft_metafile::Drawn::Text(t) = &i.drawn { Some(&**t) } else { None }).collect();
    assert_eq!(texts.len(), 1, "{texts:?}");
    assert_eq!(texts[0].text, "Alpha");
    let diacraft_metafile::Placement::Origins(origins) = &texts[0].placement else { panic!("origins") };
    let (sx, sy) = svg_text_origin(&svg_root(&picture.svg(&budget()).unwrap()), "Alpha").expect("the SVG's text");
    assert!(
        (origins[0][0] - sx).abs() <= 1.0 / 30.0 + 1.0e-9 && (origins[0][1] - sy).abs() <= 1.0 / 30.0 + 1.0e-9,
        "{:?} against {sx} {sy}",
        origins[0]
    );

    // (owner ruling Q44 (b)): the EMF records the display's dots to the inch the window sets, and keeps its size.
    let dpi = |e: &[u8]| (u32::from_le_bytes(e[144..148].try_into().unwrap()), u32::from_le_bytes(e[148..152].try_into().unwrap()));
    assert_eq!(dpi(&emf), (96, 96));
    picture.set_logical_dpi(120);
    let at120 = picture.emf(&budget()).unwrap();
    assert_eq!(dpi(&at120), (120, 120));
    assert_eq!(at120.len(), emf.len());
    assert_eq!(at120[8..40], emf[8..40], "the same bounds and frame");
    assert_eq!(diacraft_metafile::parse(&at120).unwrap().items, pic.items, "the same items");

    // A copy with nothing selected: the page's size in whole pixels, on white paper.
    run(&mut s, "edit.copy", json!({}));
    let page = self::picture(&s);
    assert!(page.is_whole_page());
    let emf = page.emf(&budget()).unwrap();
    let word = |at: usize| i32::from_le_bytes(emf[at..at + 4].try_into().unwrap());
    assert_eq!([word(16), word(20)], [1055, 815]);
    assert_eq!([word(32), word(36)], [27940, 21590]);
    let pic = diacraft_metafile::parse(&emf).unwrap();
    assert!(pic.report.is_empty(), "{:?}", pic.report.entries());
    assert!(pic.items.iter().any(|i| matches!(&i.drawn, diacraft_metafile::Drawn::Text(t) if t.text == "Alpha")));
}

/// The EMF of a copy of a shape with an 18 pt label holds it in units of two twips between two maps, so that a diagramming
/// program's Ungroup reads its size, and its text record's `Bounds` is the label's own cell in device pixels, not the whole picture in twips,
/// so that the Ungroup keeps it in place. Read back: one text item whose em is 24 pixels, its first letter within two twips of the SVG's.
#[test]
fn the_emf_of_an_18_pt_label_is_in_units_of_two_twips_and_bounds_its_cell() {
    bundled();
    let mut s = blank_session();
    let a = rectangle(&mut s, 1.0, 5.0, 2.0, 1.0, "Alpha");
    run(&mut s, "text.format", json!({"ids": [a], "size": 18}));
    run(&mut s, "edit.copy", json!({"ids": [a]}));
    let picture = picture(&s);
    let emf = picture.emf(&budget()).unwrap();
    let records = emf_records(&emf);
    // The font is 180 units high, with a viewport extent of two twips to a unit round it and the picture's own after it.
    let fonts: Vec<i32> = records.iter().filter(|r| r.0 == 82).map(|r| i32::from_le_bytes(r.1[4..8].try_into().unwrap())).collect();
    assert_eq!(fonts, [-180]);
    let pixels = |at: usize| u32::from_le_bytes(records[0].1[at..at + 4].try_into().unwrap()) + 1;
    let (w, h) = (pixels(8), pixels(12));
    let extents: Vec<[u32; 2]> =
        records.iter().filter(|r| r.0 == 11).map(|r| [0, 4].map(|at| u32::from_le_bytes(r.1[at..at + 4].try_into().unwrap()))).collect();
    assert!(extents.contains(&[2 * w, 2 * h]) && extents.last() == Some(&[w, h]), "{extents:?} on {w} by {h}");
    // `exScale` and `eyScale` are the hundredths of a millimetre in a unit of two twips.
    let scales: Vec<[f32; 2]> =
        records.iter().filter(|r| r.0 == 84).map(|r| [20, 24].map(|at| f32::from_le_bytes(r.1[at..at + 4].try_into().unwrap()))).collect();
    assert_eq!(scales, [[2.0 * 2540.0 / 1440.0; 2]]);
    // The cell, computed again from the record, the map and the face, and not the whole picture.
    let bounds = text_bounds_again(&emf);
    assert_eq!(bounds.len(), 1);
    assert_eq!(bounds[0].0, bounds[0].1, "Bounds against the cell");
    assert_ne!(bounds[0].0, [0, 0, 15 * w as i32 - 1, 15 * h as i32 - 1], "the whole picture in twips");

    let pic = diacraft_metafile::parse(&emf).unwrap();
    assert!(pic.report.is_empty(), "{:?}", pic.report.entries());
    let texts: Vec<&diacraft_metafile::TextItem> =
        pic.items.iter().filter_map(|i| if let diacraft_metafile::Drawn::Text(t) = &i.drawn { Some(&**t) } else { None }).collect();
    assert_eq!(texts.len(), 1, "{texts:?}");
    assert_eq!((texts[0].text.as_str(), texts[0].size), ("Alpha", 180.0));
    let unit = texts[0].basis[0].hypot(texts[0].basis[1]);
    assert!((unit - 2.0 / 15.0).abs() < 1.0e-9 && (texts[0].size * unit - 24.0).abs() < 1.0e-9, "an em of 24 pixels: {unit}");
    let diacraft_metafile::Placement::Origins(origins) = &texts[0].placement else { panic!("origins") };
    let (sx, sy) = svg_text_origin(&svg_root(&picture.svg(&budget()).unwrap()), "Alpha").expect("the SVG's text");
    assert!(
        (origins[0][0] - sx).abs() <= 2.0 / 15.0 + 1.0e-9 && (origins[0][1] - sy).abs() <= 2.0 / 15.0 + 1.0e-9,
        "{:?} against {sx} {sy}",
        origins[0]
    );
    // The cell holds the first letter's origin: the baseline lies between its top and its bottom.
    let [x0, y0, x1, y1] = bounds[0].0.map(f64::from);
    assert!(x0 <= origins[0][0] && origins[0][0] <= x1 && y0 < origins[0][1] && origins[0][1] < y1, "{:?} in {:?}", origins[0], bounds[0].0);
}

/// For every text record of a copy's EMF: the label of the rectangle, the same label on a shape turned 30 degrees, and labels
/// of 18 pt and 36 pt (two and three twips to a unit). Each record's `Bounds` is computed again from the record, the map it is drawn under,
/// the font selected for it and that font's face, as a check on a box written from stale data.
#[test]
fn every_text_record_of_a_copy_s_emf_bounds_its_own_cell() {
    bundled();
    let copies: [(f64, Option<f64>); 4] = [(0.0, None), (0.0, Some(30.0)), (18.0, None), (36.0, Some(30.0))];
    for (size, turn) in copies {
        let mut s = blank_session();
        let a = rectangle(&mut s, 1.0, 5.0, 2.0, 1.0, "Alpha");
        if size > 0.0 {
            run(&mut s, "text.format", json!({"ids": [a], "size": size}));
        }
        if let Some(angle) = turn {
            run(&mut s, "shape.rotate", json!({"ids": [a], "angle": angle}));
        }
        run(&mut s, "edit.copy", json!({"ids": [a]}));
        let emf = picture(&s).emf(&budget()).unwrap();
        let bounds = text_bounds_again(&emf);
        assert!(!bounds.is_empty(), "{size} pt, turned {turn:?}: a text record");
        for (written, cell) in bounds {
            assert_eq!(written, cell, "{size} pt, turned {turn:?}");
        }
    }
}

/// Each `EMR_EXTTEXTOUTW` of an EMF: its `Bounds`, and the box computed again from what the file holds. P is the reference point
/// times d, the twips to a unit (the last viewport extent over the picture's pixels, in step with the saves); the cell runs along the baseline
/// over d times the sum of the advances, and across it from the face's ascent above to its descent below, h × d twips being the em, h the
/// selected font's height; the baseline turns by the font's angle. The box's edges are the floor and the ceiling of the corners in pixels.
fn text_bounds_again(emf: &[u8]) -> Vec<([i32; 4], [i32; 4])> {
    let db = diacraft_engine::measure::use_bundled_fonts();
    let records = emf_records(emf);
    let word = |b: &[u8], at: usize| u32::from_le_bytes(b[at..at + 4].try_into().unwrap());
    let int = |b: &[u8], at: usize| i32::from_le_bytes(b[at..at + 4].try_into().unwrap());
    let pixels = word(records[0].1, 8) + 1;
    let (mut viewport, mut saved) = (pixels, Vec::new());
    // Each live font's slot: its height, its angle in tenths of a degree, and its face's ascent and descent as shares of the em.
    let mut fonts: std::collections::HashMap<u32, (i32, i32, f64, f64)> = std::collections::HashMap::new();
    let mut selected = None;
    let mut out = Vec::new();
    for (ty, b) in &records {
        match ty {
            11 => viewport = word(b, 0),
            33 => saved.push(viewport),
            34 => viewport = saved.pop().expect("a save to restore"),
            82 => {
                let name: Vec<u16> = b[32..96].as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|u| *u != 0).collect();
                let face = db.resolve(&String::from_utf16(&name).unwrap(), diacraft_fonts::FontStyle::default()).face;
                fonts.insert(word(b, 0), (int(b, 4), int(b, 12), face.ascent_share(), face.descent_share()));
            }
            37 if fonts.contains_key(&word(b, 0)) => selected = Some(word(b, 0)),
            37 if word(b, 0) == 0x8000_000E => selected = None,
            40 => {
                fonts.remove(&word(b, 0));
            }
            84 => {
                let (height, escapement, ascent, descent) = fonts[&selected.expect("a font selected")];
                assert_eq!(viewport % pixels, 0, "a viewport extent of {viewport} on {pixels} pixels");
                let d = f64::from(viewport / pixels);
                let em = f64::from(height.unsigned_abs()) * d;
                let at = [f64::from(int(b, 28)) * d, f64::from(int(b, 32)) * d];
                let (n, dx) = (word(b, 36) as usize, word(b, 64) as usize - 8);
                let along = d * (0..n).map(|k| f64::from(int(b, dx + 4 * k))).sum::<f64>();
                let turn = f64::from(escapement).to_radians() / 10.0;
                let (along_x, along_y, up_x, up_y) = (turn.cos(), -turn.sin(), -turn.sin(), -turn.cos());
                let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
                for s in [0.0, along] {
                    for t in [ascent * em, -descent * em] {
                        let (x, y) = ((at[0] + s * along_x + t * up_x) / 15.0, (at[1] + s * along_y + t * up_y) / 15.0);
                        (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
                    }
                }
                let on = |v: f64| if (v - v.round()).abs() <= 1.0e-9 { v.round() } else { v };
                let cell = [on(x0).floor() as i32, on(y0).floor() as i32, on(x1).ceil() as i32, on(y1).ceil() as i32];
                out.push(([int(b, 0), int(b, 4), int(b, 8), int(b, 12)], cell));
            }
            _ => {}
        }
    }
    out
}

/// The numbers of the first `stroke-dasharray` of the SVG: DiaCraft's own dash pattern of a line, in CSS pixels.
fn svg_dasharray(root: &El) -> Option<Vec<f64>> {
    if let Some(v) = root.attr("stroke-dasharray") {
        return Some(v.split([' ', ',']).filter_map(|t| t.parse().ok()).collect());
    }
    root.elements().find_map(svg_dasharray)
}

/// The type and the bytes after the type and size of each record of an EMF.
fn emf_records(emf: &[u8]) -> Vec<(u32, &[u8])> {
    let mut out = Vec::new();
    let mut at = 0;
    while at + 8 <= emf.len() {
        let ty = u32::from_le_bytes(emf[at..at + 4].try_into().unwrap());
        let size = u32::from_le_bytes(emf[at + 4..at + 8].try_into().unwrap()) as usize;
        assert!(size >= 8 && at + size <= emf.len(), "record {ty} of {size} bytes at {at}");
        out.push((ty, &emf[at + 8..at + size]));
        at += size;
    }
    out
}

/// The GDI half of an EMF+ Dual EMF: its bytes with every comment that carries EMF+ records dropped and the header's counts mended, which a
/// reader without EMF+ draws.
fn gdi_half(emf: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(emf.len());
    let mut kept = 0u32;
    for (ty, body) in emf_records(emf) {
        if ty == 70 && body.len() >= 8 && body[4..8] == 0x2B46_4D45u32.to_le_bytes() {
            continue;
        }
        out.extend_from_slice(&ty.to_le_bytes());
        out.extend_from_slice(&(body.len() as u32 + 8).to_le_bytes());
        out.extend_from_slice(body);
        kept += 1;
    }
    let len = out.len() as u32;
    out[48..52].copy_from_slice(&len.to_le_bytes());
    out[52..56].copy_from_slice(&kept.to_le_bytes());
    out
}

/// As amends it (owner ruling Q47 (a)): a shape with a 2 pt dashed border copied as
/// an EMF keeps its dashes in every program. The EMF holds no pen of the user's style (`PS_USERSTYLE`, which LibreOffice Draw drew solid) and
/// no pen at all in its GDI half: the dashes are one filled outline, each dash as long as DiaCraft's pattern makes it, around the rectangle's
/// corners. DiaCraft's pattern is the one its SVG of the same copy says.
#[test]
fn the_emf_of_a_dashed_border_is_its_dashes() {
    bundled();
    let mut s = blank_session();
    // 2.1 in by 1.2 in: no corner falls where a dash starts or ends.
    let a = rectangle(&mut s, 1.0, 5.0, 2.1, 1.2, "");
    run(&mut s, "shape.format", json!({"ids": [a], "fill": "none", "line": "#000000", "weight": 2.0, "pattern": 2, "line_cap": "round"}));
    run(&mut s, "edit.copy", json!({"ids": [a]}));
    let picture = picture(&s);
    let pattern = svg_dasharray(&svg_root(&picture.svg(&budget()).unwrap())).expect("the SVG's line is dashed");
    // Pattern 2 under a round cap: 7 weights on and 5 off, the weight 2 pt (8/3 pixels).
    assert_eq!(pattern.len(), 2, "{pattern:?}");
    assert!((pattern[0] - 7.0 * 8.0 / 3.0).abs() < 1.0e-3 && (pattern[1] - 5.0 * 8.0 / 3.0).abs() < 1.0e-3, "{pattern:?}");
    let (mark, period) = (pattern[0], pattern[0] + pattern[1]);

    let dual = picture.emf(&budget()).unwrap();
    // As amends it: the EMF+ half draws the rectangle's own path with a pen of DiaCraft's dashes; under
    // round caps a player draws the dash's round ends inside its entry, so each mark gains a width and each gap loses one: 8 and 4 widths.
    let plus = diacraft_metafile::parse(&dual).unwrap();
    assert_eq!(plus.kind, diacraft_metafile::Kind::EmfPlus);
    assert!(plus.report.is_empty(), "{:?}", plus.report.entries());
    let lines: Vec<&diacraft_metafile::Stroke> =
        plus.items.iter().filter_map(|i| if let diacraft_metafile::Drawn::Path(p) = &i.drawn { p.stroke.as_ref() } else { None }).collect();
    assert_eq!(lines.len(), 1, "one line");
    assert_eq!(lines[0].cap, diacraft_metafile::Cap::Round);
    let w = 8.0 / 3.0;
    assert!(
        lines[0].dashes.len() == 2 && (lines[0].dashes[0] - (mark + w)).abs() < 1.0e-3 && (lines[0].dashes[1] - (period - mark - w)).abs() < 1.0e-3,
        "{:?}",
        lines[0].dashes
    );
    // The GDI half (owner ruling Q47 (a)): the dashes are one filled outline, one `EMR_POLYPOLYGON16` with `NULL_PEN` and no pen at
    // all, each dash a figure with its round ends, as the reference app writes its own dashed line: the reference app's Ungroup, which reads
    // only the GDI half, dropped every line drawn by a geometric pen.
    let emf = gdi_half(&dual);
    let types: Vec<u32> = emf_records(&emf).iter().map(|r| r.0).collect();
    assert!(!types.iter().any(|t| matches!(t, 38 | 95 | 58 | 85 | 86 | 87)), "no pen and no record of a dash of its own: {types:?}");
    assert_eq!(types.iter().filter(|t| **t == 91).count(), 1, "one outline of the dashes: {types:?}");
    let pic = diacraft_metafile::parse(&emf).unwrap();
    assert!(pic.report.is_empty(), "{:?}", pic.report.entries());
    let outlines: Vec<&diacraft_metafile::PathItem> = pic
        .items
        .iter()
        .filter_map(|i| if let diacraft_metafile::Drawn::Path(p) = &i.drawn { Some(&**p) } else { None })
        .filter(|p| p.stroke.is_none() && p.fill.as_ref().is_some_and(|f| f.paint == diacraft_metafile::Paint::Solid([0, 0, 0, 255])))
        .collect();
    assert_eq!(outlines.len(), 1, "one filled outline");
    let mut figures: Vec<Vec<[f64; 2]>> = Vec::new();
    for seg in &outlines[0].path.segs {
        match seg {
            diacraft_metafile::Seg::Move(q) => figures.push(vec![[f64::from(q[0]), f64::from(q[1])]]),
            diacraft_metafile::Seg::Line(q) => figures.last_mut().expect("a figure").push([f64::from(q[0]), f64::from(q[1])]),
            diacraft_metafile::Seg::Close => {}
            other => panic!("an outline is straight segments: {other:?}"),
        }
    }
    // 6.6 inches of outline (633.6 pixels) at 32 pixels a period: 20 dashes, the last ending in the gap before the outline's end.
    assert_eq!(figures.len(), 20);
    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in figures.iter().flatten() {
        (x0, y0, x1, y1) = (x0.min(p[0]), y0.min(p[1]), x1.max(p[0]), y1.max(p[1]));
    }
    // The rectangle, half the line's width (4/3 pixels) out on each side.
    assert!((x1 - x0 - 201.6 - w).abs() < 0.2 && (y1 - y0 - 115.2 - w).abs() < 0.2, "{x0} {y0} {x1} {y1}");
    // Each dash a mark long and the width wide, with half a disc at each end: its area within 3 % (a dash that turns a corner has a round
    // join, a little less than its two straight parts).
    for (i, f) in figures.iter().enumerate() {
        let area = (0..f.len()).map(|k| f[k][0] * f[(k + 1) % f.len()][1] - f[(k + 1) % f.len()][0] * f[k][1]).sum::<f64>().abs() / 2.0;
        let want = mark * w + std::f64::consts::PI * (w / 2.0) * (w / 2.0);
        assert!((area - want).abs() < 0.03 * want, "dash {i}: {area}, not {want}");
    }
}

/// Owner ruling: a half see-through shape over an opaque one, copied as an EMF, is opaque pieces of its
/// colour mixed over what lies under each, one over the orange shape and one over the paper, with no clip and no blend (the reference app and a
/// presentation program drew nothing of a clipped `EMR_ALPHABLEND`). The two colours are the one see-through colour over orange and over white.
#[test]
fn the_emf_of_a_see_through_shape_over_another_is_pieces_mixed_over_each() {
    bundled();
    let mut s = blank_session();
    let a = rectangle(&mut s, 1.0, 5.0, 2.0, 1.0, "");
    run(&mut s, "shape.format", json!({"ids": [a], "fill": "#FF9100", "line": "none"}));
    let c = rectangle(&mut s, 2.0, 5.25, 2.0, 0.5, "");
    run(&mut s, "shape.format", json!({"ids": [c], "fill": "#00C000", "line": "none", "fill_transparency": 50}));
    run(&mut s, "edit.copy", json!({"ids": [a, c]}));
    let dual = picture(&s).emf(&budget()).unwrap();
    // The EMF+ half fills the see-through shape once in its own colour, which a reader of EMF+ blends.
    let plus = diacraft_metafile::parse(&dual).unwrap();
    assert_eq!(plus.kind, diacraft_metafile::Kind::EmfPlus);
    let plus_fills: Vec<[u8; 4]> = plus
        .items
        .iter()
        .filter_map(|i| match &i.drawn {
            diacraft_metafile::Drawn::Path(p) => p.fill.as_ref().and_then(|f| match f.paint {
                diacraft_metafile::Paint::Solid(c) => Some(c),
                _ => None,
            }),
            _ => None,
        })
        .collect();
    assert_eq!(plus_fills.len(), 2, "{plus_fills:?}");
    assert_eq!(plus_fills[0], [255, 145, 0, 255]);
    assert!(plus_fills[1][..3] == [0, 192, 0] && (127..=128).contains(&plus_fills[1][3]), "{plus_fills:?}");
    // The GDI half: opaque pieces.
    let emf = gdi_half(&dual);
    let types: Vec<u32> = emf_records(&emf).iter().map(|r| r.0).collect();
    assert!(!types.contains(&114) && !types.contains(&67), "no blend and no clip: {types:?}");
    let pic = diacraft_metafile::parse(&emf).unwrap();
    assert!(pic.report.is_empty(), "{:?}", pic.report.entries());
    let fills: Vec<[u8; 4]> = pic
        .items
        .iter()
        .filter_map(|i| match &i.drawn {
            diacraft_metafile::Drawn::Path(p) => p.fill.as_ref().map(|f| match f.paint {
                diacraft_metafile::Paint::Solid(c) => c,
                _ => panic!("a solid fill"),
            }),
            _ => None,
        })
        .collect();
    assert_eq!(fills.len(), 3, "{fills:?}");
    assert_eq!(fills[0], [255, 145, 0, 255]);
    // Source over destination, each channel rounded to the nearest.
    let over = |a: u32, c: u8, d: u8| ((2 * (a * u32::from(c) + (255 - a) * u32::from(d)) + 255) / 510) as u8;
    let alpha = (1..255u32).find(|&a| {
        [over(a, 0, 255), over(a, 192, 255), over(a, 0, 255), 255] == fills[1] && [over(a, 0, 255), over(a, 192, 145), over(a, 0, 0), 255] == fills[2]
    });
    assert!(alpha.is_some_and(|a| (127..=128).contains(&a)), "over white, then over orange: {fills:?}");
}

// ---- Copy Page as Picture: the pictures of a page, made with no copy -------------------------------------------------

/// The fixture: a Letter landscape page (11 by 8.5 in) holding a red rectangle (2,2)-(4,3) in, shown over a background page that holds a blue
/// 1 in square at its lower left. Gives the session, the rectangle and the background page.
fn page_fixture() -> (Session, u32, u32) {
    let mut s = blank_session();
    let rect = rectangle(&mut s, 2.0, 2.0, 2.0, 1.0, "");
    run(&mut s, "shape.format", json!({"ids": [rect], "fill": "#FF0000"}));
    let background = id_of(&run(&mut s, "page.add", json!({"background": true})));
    let square = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": background, "x": 0.5, "y": 0.5})));
    run(&mut s, "shape.resize", json!({"id": square, "page": background, "x": 0.0, "y": 0.0, "width": 1.0, "height": 1.0}));
    run(&mut s, "shape.format", json!({"ids": [square], "page": background, "fill": "#0000FF"}));
    run(&mut s, "page.background", json!({"page": 1, "background": background}));
    (s, rect, background)
}

fn is_white(pixel: [u8; 4]) -> bool {
    pixel == [255, 255, 255, 255]
}

/// The vectors for the picture itself: the whole page on white paper at 96 to the inch, the rectangle and the background's square drawn, the EMF's frame 11 by
/// 8.5 in. The session's copy, its copy count, the drawing and the undo steps are as they were: the picture is made with no copy.
#[test]
fn a_page_picture_is_the_whole_page_on_white_paper_with_its_background_and_makes_no_copy() {
    bundled();
    let (mut s, rect, _) = page_fixture();
    run(&mut s, "edit.copy", json!({"ids": [rect]}));
    let before = snapshot(&s);
    let serial = s.copy_serial();
    let picture = s.page_picture(1).expect("page 1 has a picture");
    assert!(picture.is_whole_page());
    assert_eq!(picture.area(&budget()).unwrap(), (0.0, 0.0, 11.0, 8.5));
    let image = Image::of(&picture.png(&budget()).unwrap());
    assert_eq!((image.width, image.height), (1056, 816));
    assert!(is_white(image.pixel(0, 0)), "the corner is opaque white paper: {:?}", image.pixel(0, 0));
    let area = picture.area(&budget()).unwrap();
    let (rx, ry) = at(area, 3.0, 2.5);
    assert_eq!(image.pixel(rx, ry), [255, 0, 0, 255], "the rectangle is drawn");
    let (sx, sy) = at(area, 0.5, 0.5);
    assert_eq!(image.pixel(sx, sy), [0, 0, 255, 255], "the background's square is drawn");
    let (ex, ey) = at(area, 8.0, 6.0);
    assert!(is_white(image.pixel(ex, ey)), "paper elsewhere");
    // The EMF's frame is the page's 11 by 8.5 in, in hundredths of a millimetre.
    let emf = picture.emf(&budget()).unwrap();
    let word = |at: usize| i32::from_le_bytes(emf[at..at + 4].try_into().unwrap());
    assert_eq!([word(32), word(36)], [27940, 21590], "the EMF's frame");
    let svg = svg_root(&picture.svg(&budget()).unwrap());
    assert_eq!(svg_size(&svg), (1056.0, 816.0));
    // Nothing changed: the clipboard still holds the rectangle, no copy was counted, the drawing and its undo steps are as they were.
    assert_eq!(s.copy_serial(), serial);
    assert!(s.clipboard().is_some_and(|c| c.len() == 1));
    assert_eq!(snapshot(&s), before);
}

/// An empty page gives a white page, a background page its own square, a page with no shape of its own the background it shows, and a page that is not the first: any
/// page can be copied ((3) and (4)).
#[test]
fn a_page_picture_is_made_of_an_empty_page_a_background_page_and_a_page_that_shows_only_a_background() {
    bundled();
    let (mut s, rect, background) = page_fixture();
    // An empty page: a 1056 by 816 white PNG. It is added with no page to copy, so it has no background page of its own.
    let empty = id_of(&run(&mut s, "page.add", json!({})));
    let picture = s.page_picture(empty).unwrap();
    let image = Image::of(&picture.png(&budget()).unwrap());
    assert_eq!((image.width, image.height), (1056, 816));
    assert!(image.rgba.as_chunks::<4>().0.iter().all(|p| is_white(*p)), "all paper");
    assert!(picture.emf(&budget()).is_ok(), "an empty page still has an EMF");
    assert!(picture.svg(&budget()).is_ok());
    // The same page, showing the background: no shape of its own, the background's square drawn.
    run(&mut s, "page.background", json!({"page": empty, "background": background}));
    let picture = s.page_picture(empty).unwrap();
    let area = picture.area(&budget()).unwrap();
    let image = Image::of(&picture.png(&budget()).unwrap());
    let (x, y) = at(area, 0.5, 0.5);
    assert_eq!(image.pixel(x, y), [0, 0, 255, 255]);
    assert!(!image.has([255, 0, 0]), "none of page 1's shapes");
    // The background page itself.
    let picture = s.page_picture(background).unwrap();
    let area = picture.area(&budget()).unwrap();
    let image = Image::of(&picture.png(&budget()).unwrap());
    let (x, y) = at(area, 0.5, 0.5);
    assert_eq!(image.pixel(x, y), [0, 0, 255, 255]);
    assert!(is_white(image.pixel(0, 0)), "on white paper");
    // The pictures are of the page as it was taken: a change after is not in them.
    let first = s.page_picture(1).unwrap();
    let before = first.png(&budget()).unwrap();
    run(&mut s, "shape.delete", json!({"ids": [rect]}));
    assert_eq!(first.png(&budget()).unwrap().as_ref(), before.as_ref());
    assert!(!Image::of(&s.page_picture(1).unwrap().png(&budget()).unwrap()).has([255, 0, 0]), "a picture made now has no rectangle");
}

/// No page with the id, and no drawing, are refused in words; nothing is made.
#[test]
fn a_page_picture_of_no_page_or_no_drawing_is_refused() {
    let (s, _, _) = page_fixture();
    let refused = s.page_picture(999).unwrap_err().to_string();
    assert!(refused.contains("999"), "{refused}");
    let none = Session::new().page_picture(1).unwrap_err().to_string();
    assert!(none.contains("no document"), "{none}");
}

/// The vector for a page of 200 by 100 in: no bitmap (19,200 by 9,600 pixels is past 16,384 a side), and the SVG and the EMF are still made.
#[test]
fn a_page_picture_of_a_page_of_200_by_100_inches_has_no_bitmap_but_the_svg_and_the_emf() {
    bundled();
    let (mut s, _, _) = page_fixture();
    let big = id_of(&run(&mut s, "page.add", json!({"like": 1})));
    run(&mut s, "page.size", json!({"page": big, "width": 200.0, "height": 100.0}));
    let picture = s.page_picture(big).unwrap();
    let refused = picture.check_raster();
    assert!(matches!(&refused, Err(PictureError::TooLarge(why)) if why.contains("pixels")), "{refused:?}");
    assert!(matches!(picture.png(&budget()), Err(PictureError::TooLarge(_))));
    assert!(matches!(picture.raster(&budget()), Err(PictureError::TooLarge(_))));
    let svg = svg_root(&picture.svg(&budget()).unwrap());
    assert_eq!(svg_size(&svg), (19200.0, 9600.0));
    let emf = picture.emf(&budget()).unwrap();
    let word = |at: usize| i32::from_le_bytes(emf[at..at + 4].try_into().unwrap());
    assert_eq!([word(32), word(36)], [508_000, 254_000], "the EMF's frame is 200 by 100 in");
}

/// The picture is what `file.export` draws of the page: the same pixels, with a guide on the page, a layer that does not print holding a shape, and the
/// page's grid, none of which the picture adds.
#[test]
fn a_page_picture_is_what_file_export_draws_of_the_page() {
    bundled();
    let (mut s, rect, _) = page_fixture();
    run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 6.0}));
    run(&mut s, "layer.add", json!({"name": "Notes"}));
    let notes = rectangle(&mut s, 6.0, 4.0, 1.0, 1.0, "");
    run(&mut s, "shape.format", json!({"ids": [notes], "fill": "#00FF00"}));
    run(&mut s, "layer.assign", json!({"ids": [notes], "layers": ["Notes"]}));
    run(&mut s, "layer.set", json!({"layer": "Notes", "visible": false, "print": false}));
    let dir = Dir::new();
    let file = dir.path("page.png");
    run(&mut s, "file.export", json!({"path": file, "page": 1}));
    let exported = Image::of(&std::fs::read(&file).unwrap());
    let picture = s.page_picture(1).unwrap();
    let made = Image::of(&picture.png(&budget()).unwrap());
    assert_eq!((made.width, made.height), (exported.width, exported.height));
    assert_eq!(made.has([0, 255, 0]), exported.has([0, 255, 0]), "a shape on a layer that does not print is left out as the export leaves it out");
    assert!(made.has([255, 0, 0]) && made.has([0, 0, 255]), "the shapes are drawn");
    // The same renderer and the same map from the page to the pixels: no more than a stray edge pixel may differ.
    let differing = made.rgba.as_chunks::<4>().0.iter().zip(exported.rgba.as_chunks::<4>().0).filter(|(a, b)| a != b).count();
    assert!(differing * 1000 <= made.rgba.len() / 4, "{differing} pixels differ from the export's");
    let _ = rect;
}

/// The SVG of Copy Page as Picture carries a mark on its root element, and DiaCraft's own paste passes an SVG with the mark over (the next format, the
/// metafile or the bitmap, is pasted: one picture shape), where an SVG without it is read as shapes as before. The mark is looked for in the
/// root's start tag alone, within the first 4 KiB, so that no input makes the scan long.
#[test]
fn an_svg_marked_as_a_picture_of_a_page_is_passed_over_by_a_paste() {
    bundled();
    let (s, _, _) = page_fixture();
    let svg = s.page_picture(1).unwrap().svg(&budget()).unwrap();
    assert!(!external::is_page_picture(&svg));
    let marked = external::mark_page_picture(&svg).expect("the root element is found");
    assert!(external::is_page_picture(&marked));
    assert_eq!(marked.len(), svg.len() + external::PAGE_PICTURE_ATTRIBUTE.len() + 1);
    assert_eq!(svg_root(&marked).attr("data-diacraft-picture"), Some("page"), "still a well-formed SVG");
    assert!(external::mark_page_picture(&marked).is_none(), "marked once");
    assert!(matches!(external::read(Kind::Svg, &marked), Ok(Read::Skipped(words)) if words.contains("picture of a page")));
    assert!(
        !matches!(external::read(Kind::Svg, &svg), Ok(Read::Skipped(words)) if words.contains("picture of a page")),
        "an SVG with no mark is read as before"
    );
    // Nothing that is not a root element's own attribute counts, and nothing is long to look through.
    let elsewhere = br#"<svg xmlns="http://www.w3.org/2000/svg"><g data-diacraft-picture="page"/></svg>"#;
    let long = [vec![b' '; 5000], b"<svg data-diacraft-picture=\"page\">".to_vec()].concat();
    let none: [&[u8]; 6] = [b"", b"<svg", b"<svgx data-diacraft-picture=\"page\">", b"<?xml version=\"1.0\"?><!-- no root -->", elsewhere, &long];
    for junk in none {
        assert!(!external::is_page_picture(junk), "{:?}", String::from_utf8_lossy(&junk[..junk.len().min(60)]));
    }
    assert!(
        external::mark_page_picture(b"<svg").is_none() && external::mark_page_picture(&long).is_none() && external::mark_page_picture(b"").is_none()
    );
    assert!(external::mark_page_picture(elsewhere).is_some_and(|out| out.starts_with(b"<svg data-diacraft-picture")));
}
