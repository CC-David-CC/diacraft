//! **A save as VSDX keeps the picture on a master**, whatever the drawing came from. A drawing that came from no VSDX file (a new one, an `.odg`, a `.diacraft` drawing) was
//! written with each master's part holding the shapes and no picture, so the picture was gone and the instances that show it showed nothing. What the writer writes is read in
//! `diacraft-vsdx`'s tests; here the person's routes are walked, and the page is drawn before the save and after the file opens again.
//!
//! The master with a picture comes into a new drawing the way a person brings one: a paste of an instance copied from another drawing. Every file is built in code.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Document, Master, Media, Owner, Shape, ShapeList, ShapeType};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, OD, PageSpec, Pkg, VsdxBuilder, shape};

/// The size of the source pages (an export needs one).
const PAGE: &str = r#"<Cell N="PageWidth" V="8"/><Cell N="PageHeight" V="6"/>"#;
use diacraft_testkit::picture::{SVG_RED, webp_2x2};
use serde_json::{Value as Json, json};

use crate::clip_shapes::{fragment_of, paste_from};
use crate::edit::{doc, id_of};
use crate::native_common::Dir;
use crate::{blank_session, run};

/// The colours of the pictures: the page is drawn with them wherever a master's picture shows.
const RED: [u8; 3] = [200, 30, 30];
const BLUE: [u8; 3] = [30, 60, 200];

/// A part of the source stencil's picture, built from pieces.
const KEPT: &str = concat!("/vis", "io/media/kept.png");

/// A PNG of 2 by 2 opaque pixels of one colour.
fn coloured([r, g, b]: [u8; 3]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, 2, 2);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&[r, g, b, 255].repeat(4)).unwrap();
    out
}

/// Whether the drawn page has a pixel near `colour`.
fn shows(page: &[u8], colour: [u8; 3]) -> bool {
    let mut reader = png::Decoder::new(std::io::Cursor::new(page)).read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    let wide = if info.color_type == png::ColorType::Rgba { 4 } else { 3 };
    pixels[..info.buffer_size()].chunks_exact(wide).any(|p| p.iter().zip(colour).all(|(&got, want)| got.abs_diff(want) <= 8))
}

/// A drawing whose master `Photo` shows a picture, and an instance of it (shape 2) on its page.
fn source() -> Vec<u8> {
    let picture = r#"<Shape ID="5" Type="Foreign"><Cell N="PinX" V="0.5"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5"/><Cell N="LocPinY" V="0.5"/><Cell N="ImgOffsetX" V="0"/><Cell N="ImgOffsetY" V="0"/><Cell N="ImgWidth" V="1" F="Width*1"/><Cell N="ImgHeight" V="1" F="Height*1"/><ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="rId1"/></ForeignData></Shape>"#;
    let instance = r#"<Shape ID="2" Type="Foreign" Master="1"><Cell N="PinX" V="3"/><Cell N="PinY" V="3"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5"/><Cell N="LocPinY" V="0.5"/></Shape>"#;
    VsdxBuilder::new()
        .master(MasterSpec::new(1, "Photo").shapes(picture).rel("rId1", &format!("{OD}image"), "../media/kept.png"))
        .page(PageSpec::new(1, "P").sheet(PAGE).shapes(instance))
        .with(Pkg::new().part(KEPT, "image/png", coloured(RED)))
        .build()
}

/// A new drawing into which an instance of the source's picture master is pasted.
fn new_drawing_with_a_picture_master(dir: &Dir) -> Session {
    let path = dir.write("source.vsdx", &source());
    let mut from = Session::isolated();
    run(&mut from, "file.open", json!({ "path": path }));
    run(&mut from, "edit.copy", json!({ "ids": [2] }));
    let fragment = fragment_of(&from);
    let mut s = blank_session();
    paste_from(&mut s, &fragment);
    assert_eq!(master_pictures(doc(&s)), [("image/png".to_owned(), coloured(RED))], "the paste brings the master with its picture");
    s
}

/// The pictures on the shapes of the masters, in the order of the masters and their shapes, as `(content type, bytes)`.
fn master_pictures(d: &Document) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    for master in d.masters.iter() {
        let mut stack: Vec<&Arc<Shape>> = master.shapes.iter().collect::<Vec<_>>().into_iter().rev().collect();
        while let Some(shape) = stack.pop() {
            if let Some(media) = shape.foreign.as_ref().and_then(|f| f.picture.as_ref()) {
                out.push((media.content_type.to_string(), media.bytes.to_vec()));
            }
            stack.extend(shape.children.iter().collect::<Vec<_>>().into_iter().rev());
        }
    }
    out
}

/// The page drawn as a PNG, with nothing left out.
fn drawn(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    let made = run(s, "file.export", json!({ "path": dir.path(name) }));
    assert_eq!(made["skipped"], json!([]), "{name}: everything is drawn: {made}");
    dir.read(name)
}

/// The classes the check after a save says differ.
fn differs(saved: &Json) -> Vec<(String, u64)> {
    saved["checked"]["classes"]
        .as_array()
        .map(|all| all.iter().map(|d| (d["class"].as_str().unwrap_or("").to_owned(), d["count"].as_u64().unwrap_or(0))).collect())
        .unwrap_or_default()
}

fn parts(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    package.parts().map(|name| (name.to_owned(), package.part(name).unwrap().to_vec())).collect()
}

/// The bytes each `Rel` of each master part leads to (`None`: it leads nowhere), with the master parts that name one.
fn master_rels(bytes: &[u8]) -> Vec<Option<Vec<u8>>> {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    let mut out = Vec::new();
    for name in package.parts().filter(|n| n.contains("/masters/master") && n.ends_with(".xml") && !n.ends_with("masters.xml")) {
        let text = String::from_utf8_lossy(package.part(name).unwrap()).into_owned();
        let rels = package.rels(name).unwrap();
        for piece in text.split("<Rel ").skip(1) {
            let id = piece.split("r:id=\"").nth(1).and_then(|p| p.split('"').next()).unwrap_or("");
            out.push(rels.get(id).and_then(|r| r.target.clone()).and_then(|t| package.part(&t).map(<[u8]>::to_vec)));
        }
    }
    out
}

/// Saves the drawing as `file` and checks the file: it opens again with the master's picture, and the page is drawn as it was, in the picture's `colour`.
fn saved_and_opened(s: &mut Session, dir: &Dir, file: &str, expected: &[(String, Vec<u8>)], colour: [u8; 3]) -> Json {
    let before = drawn(s, dir, "before.png");
    assert!(shows(&before, colour), "{file}: the instance shows the picture before the save");
    let saved = run(s, "file.save_as", json!({ "path": dir.path(file) }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": dir.path(file) }));
    assert_eq!(master_pictures(doc(&back)), expected, "{file}: the master's picture is there with the same bytes; the save said {saved}");
    let after = drawn(&mut back, dir, "after.png");
    assert!(shows(&after, colour), "{file}: the instance shows the picture after the file opens again");
    assert_eq!(after, before, "{file}: the page is drawn as before");
    crate::check_session(&back).unwrap();
    saved
}

#[test]
fn a_new_drawing_keeps_the_picture_of_a_pasted_master() {
    let dir = Dir::new();
    let mut s = new_drawing_with_a_picture_master(&dir);
    let expected = master_pictures(doc(&s));
    let saved = saved_and_opened(&mut s, &dir, "new.vsdx", &expected, RED);
    assert_eq!(saved["checked"]["done"], json!(true), "{saved}");
    assert!(differs(&saved).iter().all(|(class, _)| class != "pictures"), "the check says no picture is missing: {}", saved["checked"]);
    assert_eq!(master_rels(&dir.read("new.vsdx")), [Some(coloured(RED))], "the master part's Rel leads to the picture");
}

#[test]
fn a_drawing_from_a_diacraft_file_and_one_from_an_odg_keep_the_picture_of_a_master() {
    for middle in ["middle.diacraft", "middle.odg"] {
        let dir = Dir::new();
        let mut first = new_drawing_with_a_picture_master(&dir);
        let expected = master_pictures(doc(&first));
        run(&mut first, "file.save_as", json!({ "path": dir.path(middle) }));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({ "path": dir.path(middle) }));
        assert_eq!(master_pictures(doc(&s)), expected, "{middle}: the drawing the file holds");
        saved_and_opened(&mut s, &dir, "out.vsdx", &expected, RED);
        assert_eq!(master_rels(&dir.read("out.vsdx")), [Some(coloured(RED))], "{middle}");
    }
}

#[test]
fn a_master_pasted_into_a_drawing_read_from_a_vsdx_file_keeps_its_picture_on_a_save_into_that_file() {
    let dir = Dir::new();
    let plain = VsdxBuilder::new().page(PageSpec::new(1, "P").sheet(PAGE).shapes(&shape(1, ""))).build();
    let target = dir.write("target.vsdx", &plain);
    let from = dir.write("from.vsdx", &source());
    let mut a = Session::isolated();
    run(&mut a, "file.open", json!({ "path": from }));
    run(&mut a, "edit.copy", json!({ "ids": [2] }));
    let fragment = fragment_of(&a);
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": target }));
    paste_from(&mut s, &fragment);
    let expected = master_pictures(doc(&s));
    assert_eq!(expected, [("image/png".to_owned(), coloured(RED))]);
    let before = drawn(&mut s, &dir, "before.png");
    assert!(shows(&before, RED), "the instance shows the picture before the save");
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["checked"]["done"], json!(true), "a save into the file is checked: {saved}");
    assert_eq!(saved["checked"]["classes"], json!([]), "and names nothing: {saved}");
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": dir.path("target.vsdx") }));
    assert_eq!(master_pictures(doc(&back)), expected, "the master's picture is there");
    assert_eq!(drawn(&mut back, &dir, "after.png"), before);
    assert_eq!(master_rels(&dir.read("target.vsdx")), [Some(coloured(RED))]);
}

/// The loss fixed on this route (the master's picture gone from the file, silently) is what the check after the save into the file names: the loss is planted in the file read back.
#[test]
fn a_master_picture_lost_by_a_save_into_the_file_is_named() {
    let dir = Dir::new();
    let plain = VsdxBuilder::new().page(PageSpec::new(1, "P").sheet(PAGE).shapes(&shape(1, ""))).build();
    let target = dir.write("target.vsdx", &plain);
    let from = dir.write("from.vsdx", &source());
    let mut a = Session::isolated();
    run(&mut a, "file.open", json!({ "path": from }));
    run(&mut a, "edit.copy", json!({ "ids": [2] }));
    let fragment = fragment_of(&a);
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": target }));
    paste_from(&mut s, &fragment);
    let saved = diacraft_engine::check::with_tamper(
        |doc| {
            for at in 0..doc.masters.len() {
                let Some(slot) = doc.masters.get_mut(at) else { continue };
                let master = Arc::make_mut(slot);
                for k in 0..master.shapes.len() {
                    if let Some(foreign) = master.shapes.get_mut(k).and_then(|shape| Arc::make_mut(shape).foreign.as_mut()) {
                        Arc::make_mut(foreign).picture = None;
                    }
                }
            }
        },
        || run(&mut s, "file.save", json!({})),
    );
    assert_eq!(differs(&saved), [("pictures".to_owned(), 1)], "{saved}");
    assert!(
        diacraft_engine::check::words(&diacraft_engine::check::Outcome::from_json(&saved["checked"]).unwrap())
            .iter()
            .any(|part| part == "pictures: 1 picture is missing or differs"),
        "{saved}"
    );
}

#[test]
fn a_vsdx_drawing_that_went_through_a_diacraft_file_or_an_odg_keeps_the_picture_of_its_master() {
    for middle in ["middle.diacraft", "middle.odg"] {
        let dir = Dir::new();
        let path = dir.write("source.vsdx", &source());
        let mut first = Session::isolated();
        run(&mut first, "file.open", json!({ "path": path }));
        let expected = master_pictures(doc(&first));
        run(&mut first, "file.save_as", json!({ "path": dir.path(middle) }));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({ "path": dir.path(middle) }));
        saved_and_opened(&mut s, &dir, "out.vsdx", &expected, RED);
        assert_eq!(master_rels(&dir.read("out.vsdx")), [Some(coloured(RED))], "{middle}");
    }
}

#[test]
fn a_second_save_of_the_drawing_writes_the_same_bytes() {
    let dir = Dir::new();
    let mut s = new_drawing_with_a_picture_master(&dir);
    let expected = master_pictures(doc(&s));
    // The save records its time, so both saves read one pinned clock.
    s.pin_clock(Some(1_800_000_000));
    run(&mut s, "file.save_as", json!({ "path": dir.path("one.vsdx") }));
    let first = dir.read("one.vsdx");
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": dir.path("one.vsdx") }));
    assert_eq!(master_pictures(doc(&back)), expected, "the first save holds the picture");
    // The save records its time, so both saves read one pinned clock.
    back.pin_clock(Some(1_800_000_000));
    run(&mut back, "file.save_as", json!({ "path": dir.path("two.vsdx") }));
    let (a, b) = (parts(&first), parts(&dir.read("two.vsdx")));
    assert_eq!(a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>());
    for (name, one) in &a {
        let two = &b[name];
        if one != two {
            let at = one.iter().zip(two).position(|(x, y)| x != y).unwrap_or_else(|| one.len().min(two.len()));
            let near = |v: &[u8]| String::from_utf8_lossy(&v[at.saturating_sub(60)..v.len().min(at + 60)]).into_owned();
            panic!("{name} differs first at byte {at}: {:?} against {:?}", near(one), near(two));
        }
    }
}

/// A group whose first member is the picture at `path`, made a master (`id` 90) with an instance on the page, as `clip_picture`'s grouped master is made.
fn grouped_picture_master(s: &mut Session, path: &str) {
    let picture = id_of(&run(s, "insert.picture", json!({ "path": path, "x": 3.0, "y": 4.0, "width": 1.5, "height": 1.0 })));
    let other = id_of(&run(s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 6.0, "y": 4.0 })));
    let group = id_of(&run(s, "shape.group", json!({ "ids": [picture, other] })));
    s.edit("Make a master", |d| {
        let place = d.find_shape(Owner::Page(1), group).unwrap();
        let held: Shape = (**d.shape(&place).unwrap()).clone();
        let mut master = Master { id: 90, name_u: Some(Arc::from("Framed picture")), ..Master::default() };
        master.shapes = ShapeList::from_vec(vec![Arc::new(held.clone())]);
        d.add_master(master).unwrap();
        let mut instance = held;
        instance.kind = ShapeType::Group;
        instance.master = Some(90);
        instance.children = ShapeList::from_vec(
            instance
                .children
                .iter()
                .map(|m| {
                    let mut member = (**m).clone();
                    member.master_shape = Some(member.id);
                    member.foreign = None;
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
}

#[test]
fn a_picture_inside_a_group_made_a_master_is_kept() {
    let dir = Dir::new();
    let path = dir.write("p.png", &coloured(BLUE));
    let mut s = blank_session();
    grouped_picture_master(&mut s, &path);
    assert_eq!(master_pictures(doc(&s)), [("image/png".to_owned(), coloured(BLUE))]);
    let expected = master_pictures(doc(&s));
    saved_and_opened(&mut s, &dir, "grouped.vsdx", &expected, BLUE);
    assert_eq!(master_rels(&dir.read("grouped.vsdx")), [Some(coloured(BLUE))]);
    // The same drawing through an `.odg`, whose reader gives the masters back from the file's own data.
    let mut s = blank_session();
    grouped_picture_master(&mut s, &path);
    run(&mut s, "file.save_as", json!({ "path": dir.path("grouped.odg") }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": dir.path("grouped.odg") }));
    assert_eq!(master_pictures(doc(&back)), expected);
    saved_and_opened(&mut back, &dir, "from-odg.vsdx", &expected, BLUE);
}

#[test]
fn an_svg_and_a_webp_picture_on_masters_are_written_as_their_png_and_open_as_they_were() {
    let dir = Dir::new();
    let mut s = blank_session();
    let svg = Arc::new(Media { part: Arc::from("Pictures/a.svg"), content_type: Arc::from("image/svg+xml"), bytes: Arc::from(SVG_RED) });
    let webp = Arc::new(Media { part: Arc::from("Pictures/b.webp"), content_type: Arc::from("image/webp"), bytes: Arc::from(webp_2x2()) });
    for (id, media) in [(90, &svg), (91, &webp)] {
        s.edit("Make a master", |d| {
            let mut shape = Shape::new(1);
            shape.kind = ShapeType::Foreign;
            shape.foreign = Some(Arc::new(diacraft_doc::ForeignData { picture: Some(Arc::clone(media)), ..diacraft_doc::ForeignData::default() }));
            let mut master = Master { id, name_u: Some(Arc::from(if id == 90 { "Drawn" } else { "Photo" })), ..Master::default() };
            master.shapes = ShapeList::from_vec(vec![Arc::new(shape)]);
            d.add_master(master).unwrap();
            let mut instance = Shape::new(10 + id);
            instance.kind = ShapeType::Foreign;
            instance.master = Some(id);
            let mut page = (**d.pages.get(0).unwrap()).clone();
            page.shapes.push(Arc::new(instance));
            d.pages.set(0, Arc::new(page)).unwrap();
            Ok(())
        })
        .unwrap();
    }
    let expected = master_pictures(doc(&s));
    assert_eq!(expected, [("image/svg+xml".to_owned(), SVG_RED.to_vec()), ("image/webp".to_owned(), webp_2x2())]);
    run(&mut s, "file.save_as", json!({ "path": dir.path("drawn.vsdx") }));
    let written = dir.read("drawn.vsdx");
    let named = master_rels(&written);
    assert_eq!(named.len(), 2, "each master part names its picture");
    assert!(named.iter().all(|b| b.as_deref().is_some_and(|b| b.starts_with(&[0x89, b'P', b'N', b'G']))), "the parts the shapes name are PNG");
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": dir.path("drawn.vsdx") }));
    assert_eq!(master_pictures(doc(&back)), expected, "the originals are back");
}
