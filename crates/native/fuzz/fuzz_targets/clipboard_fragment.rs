//! `cargo fuzz run clipboard_fragment`: the shapes format of the clipboard, which is pasted data and another program's. The first byte picks what
//! the rest is: the whole input as it is; the meta block of a good fragment (which names the drawing it came from); its package. In all but the
//! first the lengths and the checksum are made right, so that the reader past the header is explored. The properties: the part the header delimits is a part of the input; a read ends in an error in words or in a fragment that holds the format's
//! caps, that writes (or is refused for a limit) and reads back equal, source and all; the source alone (`source_of`) is what the whole read names; the copy a
//! web page takes (`without_source`) names none and reads as the same shapes. Nothing panics, and nothing is read that the header does not name.
//!
//! The recipe of a run by hand is in `docs/development.md` ("How a target is run by hand"); no corpus is committed.
#![no_main]

use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Master, Media, Page, RawAttrs, Shape, ShapeList, ShapeType};
use diacraft_native::Limits;
use diacraft_native::fragment::{self, Entry, Fragment, HEADER_BYTES, Lifted, MasterIdentity};
use libfuzzer_sys::fuzz_target;

/// The path the seed names.
const SOURCE: &str = "/home/a/plan.diacraft";

/// A fragment of a master, two shapes that show one picture, and a lifted entry, naming [`SOURCE`].
fn seed() -> Vec<u8> {
    let bytes: Arc<[u8]> = Arc::from(vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3]);
    let media = Arc::new(Media { part: Arc::from("media/image1.png"), content_type: Arc::from("image/png"), bytes });
    let picture = |id| {
        let foreign =
            ForeignData { attrs: RawAttrs::from_pairs([("ForeignType", "Bitmap")]), picture: Some(Arc::clone(&media)), ..ForeignData::default() };
        Arc::new(Shape { id, kind: ShapeType::Foreign, foreign: Some(Arc::new(foreign)), ..Shape::default() })
    };
    let master = Master { id: 3, shapes: ShapeList::from_vec(vec![Arc::new(Shape::new(5))]), ..Master::default() };
    let mut document = Document::empty();
    document.masters.push(Arc::new(master));
    let mut page = Page::new(1, "Clipboard");
    let mut instance = Shape::new(1);
    instance.master = Some(3);
    page.shapes = ShapeList::from_vec(vec![Arc::new(instance), picture(2), picture(4)]);
    document.pages.push(Arc::new(page));
    let lift = Lifted { angle: 1.0, flip_x: true, flip_y: false, dx: 0.5, dy: 2.0 };
    let made = Fragment {
        document,
        bounds: [0.0, 0.0, 4.0, 4.0],
        entries: vec![Entry::default(), Entry { lift: Some(lift), leaves: vec![9] }, Entry::default()],
        masters: vec![MasterIdentity { id: 3, unique_is_unique: true, base_is_unique: false }],
        source: Some(SOURCE.to_owned()),
    };
    fragment::encode(&made).expect("the seed is written")
}

/// A fragment of `version` holding `meta` and `package`, the lengths and the checksum right.
fn build(version: u16, meta: &[u8], package: &[u8]) -> Vec<u8> {
    let mut body = meta.to_vec();
    body.extend_from_slice(package);
    let mut out = fragment::MAGIC.to_vec();
    out.extend_from_slice(&version.to_le_bytes());
    out.extend_from_slice(&0_u16.to_le_bytes());
    out.extend_from_slice(&(meta.len() as u32).to_le_bytes());
    out.extend_from_slice(&(package.len() as u32).to_le_bytes());
    out.extend_from_slice(&crc32fast::hash(&body).to_le_bytes());
    out.extend_from_slice(&body);
    out
}

/// The seed with `meta` or `package` in place of its own, the lengths and the checksum right.
fn with(meta: Option<&[u8]>, package: Option<&[u8]>) -> Vec<u8> {
    let seed = seed();
    let meta_length = u32::from_le_bytes([seed[12], seed[13], seed[14], seed[15]]) as usize;
    let own_meta = &seed[HEADER_BYTES..HEADER_BYTES + meta_length];
    let own_package = &seed[HEADER_BYTES + meta_length..];
    build(fragment::VERSION, meta.unwrap_or(own_meta), package.unwrap_or(own_package))
}

fn small() -> Limits {
    let mut limits = fragment::limits();
    limits.max_file_bytes = 4 << 20;
    limits.max_memory = 256 << 20;
    limits.container.max_package_bytes = 2 << 20;
    limits.container.xml.max_nodes = 200_000;
    limits
}

fuzz_target!(|data: &[u8]| {
    let Some((first, rest)) = data.split_first() else { return };
    let bytes = match first % 3 {
        0 => rest.to_vec(),
        1 => with(Some(rest), None),
        _ => with(None, Some(rest)),
    };
    if let Ok(held) = fragment::delimited(&bytes) {
        assert!(held.len() <= bytes.len() && bytes.starts_with(held));
    }
    let source = fragment::source_of(&bytes);
    if let Err(e) = &source {
        assert!(!e.to_string().is_empty());
    }
    let anonymous = fragment::without_source(&bytes);
    if let Ok(anonymous) = &anonymous {
        assert!(!matches!(fragment::source_of(anonymous), Ok(Some(_))), "the web page's copy names no file");
    }
    match fragment::decode(&bytes, &small()) {
        Ok(read) => {
            assert!(matches!(&source, Ok(named) if *named == read.source), "the source alone is what the whole read names");
            if let Ok(anonymous) = &anonymous {
                let back = fragment::decode(anonymous, &small()).expect("the web page's copy of a fragment that reads, reads");
                assert!(back.source.is_none() && back.entries == read.entries && back.document.pages == read.document.pages);
            }
            let again = fragment::encode(&read).unwrap_or_else(|e| panic!("a fragment that reads must write: {e}"));
            let back = fragment::decode(&again, &fragment::limits()).unwrap_or_else(|e| panic!("a fragment DiaCraft wrote must read back: {e}"));
            assert!(back.entries == read.entries && back.masters == read.masters && back.document.pages == read.document.pages);
            assert_eq!(back.source, read.source);
        }
        Err(e) => assert!(!e.to_string().is_empty()),
    }
});
