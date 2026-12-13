//! A drawing written inside an image (W-R14; the writer's side): the SVG's `content` and the PNG's `tEXt` chunk, the caps held
//! small in the test, and every written image read back by this crate's reader.

use diacraft_mxfile::embed::Image;
use diacraft_mxfile::write_file::{File, FileLimits, FileWriteError, Page, write_file, write_image_file};
use diacraft_mxfile::{Form, Limits, read};

const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

const SVG: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><rect width="10" height="10"/></svg>"#;

fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut crc = flate2::Crc::new();
    crc.update(kind);
    crc.update(data);
    let mut out = u32::try_from(data.len()).unwrap().to_be_bytes().to_vec();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    out.extend_from_slice(&crc.sum().to_be_bytes());
    out
}

fn png() -> Vec<u8> {
    let mut out = SIGNATURE.to_vec();
    out.extend(chunk(b"IHDR", &[0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0]));
    out.extend(chunk(b"IDAT", &diacraft_testkit::mxfile::deflate_zlib(&[0, 0, 0, 0, 0], 9)));
    out.extend(chunk(b"IEND", b""));
    out
}

/// Two pages, the second named with what XML has to escape.
fn file(compressed: bool) -> File {
    let page = |id: &str, name: &str| Page { id: id.into(), name: name.into(), width: 850.0, height: 1100.0, scale: 1.0, ..Page::default() };
    File {
        agent: "DiaCraft 0.0".into(),
        modified: None,
        compressed,
        vars: Vec::new(),
        pages: vec![page("p0", "Plan"), page("p1", "a \"<&>\" b\u{e9}")],
    }
}

fn names(bytes: &[u8]) -> (Vec<String>, Form) {
    let read = read(bytes, &Limits::default()).unwrap_or_else(|e| panic!("{} {}", e.class, e.words));
    (read.doc.pages.iter().map(|p| p.name.to_string()).collect(), read.report.form)
}

fn written_names() -> Vec<String> {
    vec!["Plan".to_owned(), "a \"<&>\" b\u{e9}".to_owned()]
}

#[test]
fn the_svg_holds_the_whole_file_in_the_roots_content() {
    for compressed in [false, true] {
        let limits = FileLimits::default();
        let bytes = write_image_file(&file(compressed), Image::Svg(SVG), &limits).unwrap();
        let text = std::str::from_utf8(&bytes).unwrap();
        let start = "<svg content=\"&lt;mxfile host=&quot;DiaCraft&quot;";
        assert!(text.contains(start), "{text}");
        // The picture is as it was but for the one attribute.
        let from = text.find(" content=\"").unwrap();
        let end = from + 10 + text[from + 10..].find('"').unwrap() + 1;
        assert_eq!(format!("{}{}", &text[..from], &text[end..]).as_bytes(), SVG);
        assert_eq!(names(&bytes), (written_names(), Form::Svg));
        assert_eq!(write_image_file(&file(compressed), Image::Svg(SVG), &limits).unwrap(), bytes, "the same drawing, the same bytes");
    }
}

#[test]
fn the_png_holds_the_whole_file_in_a_text_chunk_right_after_ihdr() {
    for compressed in [false, true] {
        let picture = png();
        let limits = FileLimits::default();
        let bytes = write_image_file(&file(compressed), Image::Png(&picture), &limits).unwrap();
        assert_eq!(&bytes[..8 + 25], &picture[..8 + 25]);
        let length = u32::from_be_bytes(bytes[33..37].try_into().unwrap()) as usize;
        assert_eq!(&bytes[37..41], b"tEXt");
        let data = &bytes[41..41 + length];
        let text = data.strip_prefix(b"mxfile\0").expect("the keyword");
        assert!(text.starts_with(b"%3Cmxfile%20host%3D%22DiaCraft%22"), "{}", String::from_utf8_lossy(&text[..40]));
        assert_eq!(chunk(b"tEXt", data), bytes[33..45 + length], "length, type, data and CRC-32");
        assert_eq!(&bytes[45 + length..], &picture[33..], "the rest of the picture is as it was");
        assert_eq!(names(&bytes), (written_names(), Form::Png));
        assert_eq!(write_image_file(&file(compressed), Image::Png(&picture), &limits).unwrap(), bytes);
    }
}

#[test]
fn v39_the_writer_refuses_past_the_caps_of_content_and_of_the_image() {
    let plain = write_file(&file(false), &FileLimits::default()).unwrap();
    let exact = FileLimits { max_svg_content: plain.len(), ..FileLimits::default() };
    write_image_file(&file(false), Image::Svg(SVG), &exact).expect("exactly the cap of content");
    let short = FileLimits { max_svg_content: plain.len() - 1, ..exact };
    let refused = write_image_file(&file(false), Image::Svg(SVG), &short).unwrap_err();
    assert_eq!(refused, FileWriteError::ContentTooLarge { cap: plain.len() - 1 });
    assert!(refused.to_string().contains(&format!("{} bytes", plain.len() - 1)), "{refused}");
    // The cap of the content is the SVG's: a PNG holds its file in a chunk.
    write_image_file(&file(false), Image::Png(&png()), &short).expect("a PNG has no content");
    for picture in [Image::Svg(SVG), Image::Png(&png())] {
        let whole = write_image_file(&file(false), picture, &FileLimits::default()).unwrap();
        let exact = FileLimits { max_file_bytes: whole.len(), ..FileLimits::default() };
        assert_eq!(write_image_file(&file(false), picture, &exact).unwrap(), whole, "exactly the cap of the image");
        let short = FileLimits { max_file_bytes: whole.len() - 1, ..exact };
        assert_eq!(write_image_file(&file(false), picture, &short).unwrap_err(), FileWriteError::FileTooLarge { cap: whole.len() - 1 });
    }
}

#[test]
fn a_picture_that_cannot_hold_a_diagram_is_refused_and_nothing_is_made() {
    for picture in [Image::Svg(b"<html/>"), Image::Svg(b""), Image::Png(b"not a PNG"), Image::Png(&SIGNATURE), Image::Png(b"")] {
        assert_eq!(write_image_file(&file(false), picture, &FileLimits::default()).unwrap_err(), FileWriteError::PictureUnreadable);
    }
}

#[test]
fn the_read_back_of_an_image_is_held_to_the_readers_budgets() {
    let budget = FileLimits { max_read_work: 100, ..FileLimits::default() };
    for picture in [Image::Svg(SVG), Image::Png(&png())] {
        match write_image_file(&file(false), picture, &budget) {
            Err(FileWriteError::ReadBackRefused { class, .. }) => assert_eq!(class, "drawio_too_complex"),
            other => panic!("{other:?}"),
        }
    }
}
