//! `cargo fuzz run native_lazy`: the reader that reads a master part only when one is asked for (`LazyPackage`). A valid `.diacraft-stencil` package is written from a
//! seed of three masters, two of which show one picture, and the entry that the first byte picks is replaced by the rest of the input; a first byte of 255 reads the
//! rest as a whole file. Each input is read three ways: whole, opened with each master then asked for, and opened with everything checked.
//! The properties: no panic; a refusal has words and a class; where the whole read takes the file, both opens take it too, and every master they give is the whole
//! read's master. An open that reads no master may take a file that the whole read refuses.
#![no_main]

use std::sync::Arc;

use diacraft_container::zip::{Archive, ArchiveWriter, Method};
use diacraft_container::{Limits as ContainerLimits, Work};
use diacraft_doc::{Document, ForeignData, Master, Media, RawAttrs, Shape, ShapeList, ShapeType, SharedVec};
use diacraft_native::{Kind, LazyPackage, Limits, NativeError, State, WriteOptions, read, write};
use libfuzzer_sys::fuzz_target;

/// The seed: a stencil of three masters.
fn seed() -> Vec<u8> {
    let picture: Arc<[u8]> = Arc::from([&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A][..], &[5; 24][..]].concat());
    let shows = |id: u32| {
        let media = Media { part: Arc::from("media/a.png"), content_type: Arc::from("image/png"), bytes: Arc::clone(&picture) };
        let foreign =
            ForeignData { attrs: RawAttrs::from_pairs([("ForeignType", "Bitmap")]), picture: Some(Arc::new(media)), ..ForeignData::default() };
        Arc::new(Shape { id, kind: ShapeType::Foreign, foreign: Some(Arc::new(foreign)), ..Shape::default() })
    };
    let master = |id: u32, shapes: Vec<Arc<Shape>>| Arc::new(Master { id, shapes: ShapeList::from_vec(shapes), ..Master::default() });
    let mut doc = Document::new_blank();
    doc.masters = SharedVec::from_vec(vec![
        master(1, vec![shows(1)]),
        master(2, vec![Arc::new(Shape::new(1)), Arc::new(Shape::new(2))]),
        master(3, vec![shows(4)]),
    ]);
    let options = WriteOptions { kind: Kind::Stencil, ..WriteOptions::default() };
    write(&doc, &State::default(), None, &options).expect("the seed is written").bytes
}

fn small() -> Limits {
    let mut limits = Limits { max_file_bytes: 4 << 20, max_memory: 256 << 20, ..Limits::default() };
    limits.container.max_package_bytes = 2 << 20;
    limits.container.xml.max_nodes = 200_000;
    limits
}

/// The seed with the entry `pick` names replaced by `content`.
fn replaced(pick: u8, content: &[u8]) -> Vec<u8> {
    let seed = seed();
    let mut archive = Archive::read(&seed, &ContainerLimits::default()).expect("the seed is a package");
    let count = archive.entries().len();
    let target = usize::from(pick) % count;
    let mut work = Work::default();
    let mut out = ArchiveWriter::new();
    for index in 0..count {
        let (name, method) = {
            let entry = &archive.entries()[index];
            (entry.name.clone(), entry.compression().unwrap_or(Method::Deflated))
        };
        let own = archive.inflate(index, &mut work).expect("an entry of the seed inflates");
        let bytes: &[u8] = if index == target { content } else { &own };
        out.add(&name, bytes, method).expect("an entry is added");
    }
    out.finish().expect("the package is finished")
}

fn in_words(error: &NativeError) {
    assert!(!error.to_string().is_empty() && !error.class().is_empty(), "a refusal has words and a class");
}

fuzz_target!(|data: &[u8]| {
    let Some((first, rest)) = data.split_first() else { return };
    let bytes = if *first == u8::MAX { rest.to_vec() } else { replaced(*first, rest) };
    let limits = small();
    let whole = read(&bytes, &limits);
    if let Err(error) = &whole {
        in_words(error);
    }
    let whole = whole.ok().map(|(doc, _)| doc);

    match LazyPackage::open(bytes.clone(), &limits) {
        Ok(package) => {
            // Each master in order, then the first again: from the cache or read once more.
            for position in (0..package.master_count().min(64)).chain([0, package.master_count()]) {
                match package.master(position) {
                    Ok(master) => {
                        if let Some(doc) = &whole {
                            assert!(doc.masters.get(position) == Some(&master), "a master read alone is the whole read's");
                        }
                    }
                    Err(error) => {
                        in_words(&error);
                        assert!(
                            whole.as_ref().is_none_or(|doc| doc.masters.get(position).is_none()),
                            "a master of a file that reads whole is read alone: {error}"
                        );
                    }
                }
            }
        }
        Err(error) => {
            in_words(&error);
            assert!(whole.is_none(), "a file that reads whole opens: {error}");
        }
    }

    let mut seen = Vec::new();
    match LazyPackage::open_checked(bytes, &limits, &mut |_, position, master| seen.push((position, Arc::clone(master)))) {
        Ok(_) => {
            if let Some(doc) = &whole {
                assert_eq!(seen.len(), doc.masters.len(), "every master is given once");
                assert!(seen.iter().all(|(position, master)| doc.masters.get(*position) == Some(master)), "as the whole read makes it");
            }
        }
        Err(error) => {
            in_words(&error);
            assert!(whole.is_none(), "a file that reads whole passes the check: {error}");
        }
    }
});
