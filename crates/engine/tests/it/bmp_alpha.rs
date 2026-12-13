//! A 32-bit BMP's alpha through the engine (vectors): what each output keeps of a picture
//! whose fourth byte is alpha, and what an open, an insertion and a paste say of a picture with no visible pixels. The files are the spec's
//! vectors, byte by byte.

use base64::Engine as _;
use diacraft_engine::Session;
use diacraft_engine::draw::PictureBudget;
use diacraft_engine::draw::pictures::{NO_VISIBLE_PIXELS_NOTE, no_visible_pixels_count, no_visible_pixels_words};
use diacraft_engine::external::{self, Content, Kind, Read};
use serde_json::{Value, json};

use crate::clip_picture::readback;
use crate::edit::doc;
use crate::edit_foreign::Dir;
use crate::external_paste::pixels;
use crate::{blank_session, run};

/// 70 bytes.
const BMP_V1: [u8; 70] = [
    0x42, 0x4D, 0x46, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x36, 0x00, 0x00, 0x00, 0x28, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x02, 0x00,
    0x00, 0x00, 0x01, 0x00, 0x20, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x13, 0x0B, 0x00, 0x00, 0x13, 0x0B, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x40, 0xFF, 0x80, 0x00, 0x00, 0xFF, 0xFF, 0x00, 0xFF, 0x00, 0xFF,
];

/// 70 bytes.
const BMP_V3: [u8; 70] = [
    0x42, 0x4D, 0x46, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x36, 0x00, 0x00, 0x00, 0x28, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x02, 0x00,
    0x00, 0x00, 0x01, 0x00, 0x20, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x13, 0x0B, 0x00, 0x00, 0x13, 0x0B, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00,
];

/// The record types of an EMF that a copy's picture is drawn with.
const EMR_STRETCHDIBITS: u32 = 81;
const EMR_ALPHABLEND: u32 = 114;

/// A session with the picture `bytes` (written as `name` in `dir`) inserted 2 inches square, its middle at (2, 2) inches: its box runs from (1, 1)
/// to (3, 3). → the session, the shape's id and the answer of the insertion.
fn with_picture(dir: &Dir, name: &str, bytes: &[u8]) -> (Session, u32, Value) {
    let path = dir.path(name);
    std::fs::write(&path, bytes).unwrap();
    let mut s = blank_session();
    let answer = run(&mut s, "insert.picture", json!({"path": path, "x": 2.0, "y": 2.0, "width": 2.0, "height": 2.0}));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    (s, id, answer)
}

/// The pixel of a PNG export at 96 to the inch where the paper point (`x`, `y`) inches is drawn, from the page's lower-left corner.
fn exported_pixel(png: &[u8], x: f64, y: f64) -> [u8; 4] {
    let (w, h, px) = pixels(png);
    let (col, row) = ((x * 96.0) as u32, h - 1 - (y * 96.0) as u32);
    assert!(col < w && row < h);
    px[(row * w + col) as usize]
}

/// Whether the bytes of every entry of a ZIP package, one of them, are `want` unchanged.
fn zip_holds(package: &[u8], want: &[u8]) -> bool {
    let mut archive = diacraft_container::zip::Archive::read(package, &diacraft_container::Limits::default()).unwrap();
    let n = archive.entries().len();
    (0..n).any(|i| archive.inflate(i, &mut diacraft_container::Work::default()).is_ok_and(|bytes| bytes == want))
}

/// The record types of an EMF, in order.
fn emf_types(emf: &[u8]) -> Vec<u32> {
    let mut out = Vec::new();
    let mut at = 0;
    while at + 8 <= emf.len() {
        let size = u32::from_le_bytes(emf[at + 4..at + 8].try_into().unwrap()) as usize;
        assert!(size >= 8 && at + size <= emf.len(), "record at {at}");
        out.push(u32::from_le_bytes(emf[at..at + 4].try_into().unwrap()));
        at += size;
    }
    out
}

#[test]
fn bmp_v9_a_png_export_holds_the_half_clear_orange_and_a_clear_picture_shows_the_page() {
    let dir = Dir::new();
    let (mut s, _, answer) = with_picture(&dir, "v1.bmp", &BMP_V1);
    assert!(answer.get("note").is_none(), "{answer}");
    let out = dir.path("v1.png");
    run(&mut s, "file.export", json!({"path": out, "transparent": true, "dpi": 96}));
    // The centre of the picture's bottom-right quarter: (2.5, 1.5) inches.
    let got = exported_pixel(&std::fs::read(&out).unwrap(), 2.5, 1.5);
    for (c, want) in got.iter().zip([255u8, 64, 0, 128]) {
        assert!(c.abs_diff(want) <= 2, "straight (255, 64, 0, 128) within 2: {got:?}");
    }
    let (mut clear, _, _) = with_picture(&dir, "v3.bmp", &BMP_V3);
    let out = dir.path("v3.png");
    run(&mut clear, "file.export", json!({"path": out, "transparent": true, "dpi": 96}));
    let png = std::fs::read(&out).unwrap();
    for (x, y) in [(1.5, 1.5), (2.5, 1.5), (1.5, 2.5), (2.5, 2.5)] {
        assert_eq!(exported_pixel(&png, x, y)[3], 0, "nothing of the picture at ({x}, {y})");
    }
    run(&mut clear, "file.export", json!({"path": out, "dpi": 96}));
    assert_eq!(exported_pixel(&std::fs::read(&out).unwrap(), 2.5, 2.5), [255, 255, 255, 255], "the page's white");
}

#[test]
fn bmp_v9_an_svg_export_holds_a_png_with_the_alpha_and_a_pdf_a_soft_mask() {
    let dir = Dir::new();
    let (mut s, _, _) = with_picture(&dir, "v1.bmp", &BMP_V1);
    let out = dir.path("v1.svg");
    run(&mut s, "file.export", json!({"path": out}));
    let svg = std::fs::read_to_string(&out).unwrap();
    let at = svg.find("data:image/png;base64,").expect("an image of PNG") + "data:image/png;base64,".len();
    let encoded: String = svg[at..].chars().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '=')).collect();
    let (w, h, px) = pixels(&base64::engine::general_purpose::STANDARD.decode(encoded).unwrap());
    let corner = px[(w * h - 1) as usize];
    assert!(corner[3].abs_diff(128) <= 2, "the bottom-right pixel is half clear: {corner:?}");
    let out = dir.path("v1.pdf");
    run(&mut s, "file.export", json!({"path": out}));
    let seen = readback::read(&std::fs::read(&out).unwrap());
    assert!(seen.every_picture().iter().any(|p| p.alpha.is_some()), "the picture carries a soft mask");
}

#[test]
fn bmp_v9_an_emf_copy_draws_the_picture_with_alpha_blending() {
    let dir = Dir::new();
    let (mut s, id, _) = with_picture(&dir, "v1.bmp", &BMP_V1);
    run(&mut s, "edit.copy", json!({"ids": [id]}));
    let budget = PictureBudget { deadline: std::time::Instant::now() + std::time::Duration::from_secs(120), max_bytes: 64 * 1024 * 1024 };
    let emf = s.clipboard_picture().expect("the copy has pictures").emf(&budget).unwrap();
    let types = emf_types(&emf);
    assert!(types.contains(&EMR_ALPHABLEND) && !types.contains(&EMR_STRETCHDIBITS), "{types:?}");
}

#[test]
fn bmp_v9_every_save_keeps_the_70_bytes() {
    let dir = Dir::new();
    let (mut s, _, _) = with_picture(&dir, "v1.bmp", &BMP_V1);
    for name in ["a.vsdx", "a.diacraft", "a.odg"] {
        let out = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": out}));
        assert!(zip_holds(&std::fs::read(&out).unwrap(), &BMP_V1), "{name} holds the BMP's bytes unchanged");
    }
    let out = dir.path("a.drawio");
    run(&mut s, "file.export", json!({"path": out}));
    let text = std::fs::read_to_string(&out).unwrap();
    let encoded = base64::engine::general_purpose::STANDARD.encode(BMP_V1);
    assert!(text.contains(&encoded), "the .drawio file holds the bytes in base64");
}

/// A VSDX package whose page shows the bytes, one part, in shapes 1 and 2 and the in shape 3, and with `instance`, shape 4, an instance
/// of a master whose one shape shows the part.
fn three_pictures(instance: bool) -> Vec<u8> {
    use diacraft_testkit::package::{DIR, MasterSpec, OD, PageSpec, Pkg, VsdxBuilder};
    let picture = |id: u32, rel: &str, x: f64| {
        format!(
            r#"<Shape ID="{id}" Type="Foreign"><Cell N="PinX" V="{x}"/><Cell N="PinY" V="2"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/><ForeignData ForeignType="Bitmap" CompressionType="BMP"><Rel r:id="{rel}"/></ForeignData></Shape>"#
        )
    };
    let mut shapes = format!("{}{}{}", picture(1, "rId1", 1.0), picture(2, "rId1", 2.5), picture(3, "rId2", 4.0));
    if instance {
        shapes.push_str(r#"<Shape ID="4" Master="1" Type="Foreign"><Cell N="PinX" V="5.5"/><Cell N="PinY" V="2"/></Shape>"#);
    }
    let image = format!("{OD}image");
    VsdxBuilder::new()
        .master(MasterSpec::new(1, "Picture").shapes(&picture(5, "rId1", 0.5)).rel("rId1", &image, "../media/image1.bmp"))
        .page(PageSpec::new(1, "P").shapes(&shapes).rel("rId1", &image, "../media/image1.bmp").rel("rId2", &image, "../media/image2.bmp"))
        .with(Pkg::new().part(&format!("{DIR}/media/image1.bmp"), "image/bmp", BMP_V3).part(&format!("{DIR}/media/image2.bmp"), "image/bmp", BMP_V1))
        .build()
}

/// The `file` of an open's answer: its warnings, and its warning count.
fn notes_of(answer: &Value) -> (Vec<String>, u64) {
    let file = &answer["file"];
    let warnings = file["warnings"].as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_owned()).collect();
    (warnings, file["warning_count"].as_u64().unwrap())
}

#[test]
fn bmp_v10_an_open_counts_the_shapes_that_show_a_picture_with_no_visible_pixels() {
    let dir = Dir::new();
    let path = dir.path("three.vsdx");
    std::fs::write(&path, three_pictures(false)).unwrap();
    let mut s = Session::isolated();
    let (warnings, count) = notes_of(&run(&mut s, "file.open", json!({"path": path})));
    let said = no_visible_pixels_words(2);
    assert_eq!(said, "2 pictures have no visible pixels and show nothing: every pixel is see-through");
    assert_eq!(warnings.iter().filter(|w| **w == said).count(), 1, "{warnings:?}");
    assert!(count >= 1);
    assert_eq!(no_visible_pixels_count(doc(&s)), 2, "the third shows, which is seen");
    // A shape that shows its master's picture counts too, once.
    std::fs::write(&path, three_pictures(true)).unwrap();
    let mut s = Session::isolated();
    let (warnings, _) = notes_of(&run(&mut s, "file.open", json!({"path": path})));
    assert!(warnings.contains(&no_visible_pixels_words(3)), "{warnings:?}");
}

#[test]
fn bmp_v10_a_drawing_with_no_such_picture_says_nothing_of_it() {
    let dir = Dir::new();
    let (mut s, _, _) = with_picture(&dir, "v1.bmp", &BMP_V1);
    let out = dir.path("seen.vsdx");
    run(&mut s, "file.save_as", json!({"path": out}));
    let mut r = Session::isolated();
    let (warnings, _) = notes_of(&run(&mut r, "file.open", json!({"path": out})));
    assert!(!warnings.iter().any(|w| w.contains("visible")), "{warnings:?}");
}

#[test]
fn bmp_v10_insert_pictures_says_the_picture_has_no_visible_pixels_and_keeps_it() {
    let dir = Dir::new();
    let (s, id, answer) = with_picture(&dir, "v3.bmp", &BMP_V3);
    assert_eq!(answer["note"], json!(NO_VISIBLE_PIXELS_NOTE), "{answer}");
    assert_eq!(answer["drawn"], json!(true), "the picture decodes: it is drawn, and shows nothing");
    assert_eq!(answer["format"], json!("bmp"));
    let page = doc(&s).pages.get(0).unwrap();
    let shape = page.shapes.iter().find(|shape| shape.id == id).unwrap();
    assert_eq!(shape.foreign.as_ref().unwrap().picture.as_ref().unwrap().bytes.as_ref(), BMP_V3, "kept as its bytes are");
}

#[test]
fn bmp_v10_a_saved_drawing_opened_again_counts_its_picture_in_each_format() {
    let dir = Dir::new();
    let (mut s, _, _) = with_picture(&dir, "v3.bmp", &BMP_V3);
    for name in ["clear.vsdx", "clear.diacraft", "clear.odg"] {
        let out = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": out}));
        let mut r = Session::isolated();
        let (warnings, _) = notes_of(&run(&mut r, "file.open", json!({"path": out})));
        assert!(warnings.contains(&no_visible_pixels_words(1)), "{name}: {warnings:?}");
    }
    assert_eq!(no_visible_pixels_words(1), "1 picture has no visible pixels and shows nothing: every pixel is see-through");
}

#[test]
fn bmp_v10_a_drawio_file_with_such_a_picture_counts_it_in_its_notes() {
    let dir = Dir::new();
    let address = format!("data:image/bmp,{}", base64::engine::general_purpose::STANDARD.encode(BMP_V3));
    let file = format!(
        r#"<mxfile><diagram id="a" name="Page-1"><mxGraphModel pageWidth="850" pageHeight="1100"><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="p" value="" style="shape=image;image={address};" vertex="1" parent="1"><mxGeometry x="100" y="100" width="80" height="80" as="geometry"/></mxCell></root></mxGraphModel></diagram></mxfile>"#
    );
    let path = dir.path("clear.drawio");
    std::fs::write(&path, file).unwrap();
    let mut s = Session::isolated();
    let answer = run(&mut s, "file.open", json!({"path": path}));
    let notes = answer["imported"]["notes"].as_array().unwrap();
    assert!(notes.iter().any(|n| n["class"] == "picture_no_visible_pixels" && n["count"] == 1), "{notes:?}");
    let (warnings, _) = notes_of(&answer);
    assert!(warnings.contains(&format!("{}.", no_visible_pixels_words(1))), "{warnings:?}");
}

#[test]
fn bmp_v10_a_pasted_bmp_file_says_so_and_a_packed_bitmap_of_its_pixels_is_opaque() {
    let notes_of_paste = |kind: Kind, bytes: &[u8]| match external::read(kind, bytes) {
        Ok(Read::Content(external)) => (external.content, external.notes),
        other => panic!("{kind:?}: {other:?}"),
    };
    let (content, notes) = notes_of_paste(Kind::Bmp, &BMP_V3);
    assert!(matches!(content, Content::Picture(ref p) if p.bytes.as_ref() == BMP_V3), "the file is kept as its bytes are");
    assert_eq!(notes, [NO_VISIBLE_PIXELS_NOTE]);
    assert!(notes_of_paste(Kind::Bmp, &BMP_V1).1.is_empty());
    // Its 40-byte header and rows with no file header: a packed bitmap keeps its rule, four opaque pixels and no note.
    let (content, notes) = notes_of_paste(Kind::Dib, &BMP_V3[14..]);
    let Content::Picture(picture) = content else { panic!("a picture") };
    assert_eq!(pixels(&picture.bytes).2, [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255], [255, 255, 255, 255]]);
    assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn a_pasted_list_of_files_says_which_picture_has_no_visible_pixels() {
    let dir = Dir::new();
    let path = dir.path("clear.bmp");
    std::fs::write(&path, BMP_V3).unwrap();
    let list = format!("file://{path}\r\n");
    match external::read(Kind::UriList, list.as_bytes()) {
        Ok(Read::Content(external)) => assert_eq!(external.notes, [format!("clear.bmp: {NO_VISIBLE_PIXELS_NOTE}")]),
        other => panic!("{other:?}"),
    }
}
