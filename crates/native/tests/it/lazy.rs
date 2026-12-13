//! The reader that reads a master part only when one is asked for: what an open reads, what a cache of parsed masters holds, that a master read
//! alone is the master a whole read makes, and that an open that checks everything refuses what a whole read refuses.

use std::sync::Arc;

use diacraft_doc::{Document, Master, Shape, ShapeList, SharedVec};
use diacraft_native::{CACHED_BYTES, CACHED_MASTERS, Kind, LazyPackage, State, WriteOptions, write};

use crate::util::{Rng, first_difference, limits, master, open_ok, package, page_showing, picture_shape_of, png, rebuilt, refused};

/// A stencil of the masters given, written as a `.diacraft-stencil` file: one blank page beside them.
fn stencil(masters: Vec<Master>) -> Vec<u8> {
    stencil_with(masters, Vec::new())
}

/// [`stencil`], with these pages beside the blank one.
fn stencil_with(masters: Vec<Master>, pages: Vec<diacraft_doc::Page>) -> Vec<u8> {
    let mut doc = Document::new_blank();
    for page in pages {
        doc.pages.push(Arc::new(page));
    }
    doc.masters = SharedVec::from_vec(masters.into_iter().map(Arc::new).collect());
    let options = WriteOptions { kind: Kind::Stencil, ..WriteOptions::default() };
    write(&doc, &State::default(), None, &options).unwrap_or_else(|e| panic!("the stencil is written: {e}")).bytes
}

/// A master of `id` that holds one shape of the same `id`.
fn plain(id: u32) -> Master {
    let mut one = master(id, &format!("Master {id}"));
    one.shapes = ShapeList::from_vec(vec![Arc::new(Shape::new(1))]);
    one
}

/// A master of `id` that shows these bytes.
fn showing(id: u32, bytes: &Arc<[u8]>) -> Master {
    let mut one = master(id, &format!("Picture {id}"));
    one.shapes = ShapeList::from_vec(vec![Arc::new(picture_shape_of(1, "media/image1.png", bytes))]);
    one
}

/// Bytes that deflate makes no smaller, so that a large picture passes the ratio of an entry.
fn noise(seed: u64, len: usize) -> Arc<[u8]> {
    let mut rng = Rng(seed);
    let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    while bytes.len() < len {
        bytes.extend_from_slice(&rng.next().to_le_bytes());
    }
    bytes.truncate(len);
    Arc::from(bytes)
}

fn lazy(bytes: &[u8]) -> LazyPackage {
    LazyPackage::open(bytes.to_vec(), &limits()).unwrap_or_else(|e| panic!("the package opens: {e}"))
}

/// `bytes` with the content of every entry whose name `which` takes replaced by text that is no XML.
fn broken(bytes: &[u8], which: impl Fn(&str) -> bool) -> Vec<u8> {
    package(&rebuilt(bytes, |name, content| Some(if which(name) { b"<not xml".to_vec() } else { content })))
}

#[test]
fn an_open_reads_no_master_part_and_a_master_asked_for_reads_one() {
    let bytes = stencil((1..=5).map(plain).collect());
    // Every master part is made unreadable: an open that read one of them would be refused.
    let unreadable = lazy(&broken(&bytes, |name| name.starts_with("masters/")));
    assert_eq!((unreadable.master_count(), unreadable.masters_inflated()), (5, 0));
    assert!(unreadable.master(0).is_err(), "and the part is found damaged when it is asked for");

    let opened = lazy(&bytes);
    assert_eq!(opened.masters_inflated(), 0);
    assert_eq!(opened.kind(), Kind::Stencil);
    assert_eq!(opened.master_ids().collect::<Vec<_>>(), [1, 2, 3, 4, 5]);
    let (eager, _) = open_ok(&bytes);
    assert_eq!(opened.master(2).unwrap(), eager.masters.get(2).cloned().unwrap());
    assert_eq!(opened.masters_inflated(), 1, "one master asked for, one part read");
    opened.master(2).unwrap();
    assert_eq!(opened.masters_inflated(), 1, "and kept");
    assert!(opened.master(5).is_err(), "a position past the list is refused");
}

#[test]
fn every_master_read_alone_is_the_master_a_whole_read_makes() {
    let shared = png(7, 300);
    let mut group = master(4, "Group");
    let mut outer = Shape::new(1);
    outer.children = ShapeList::from_vec((2..=9).map(|i| Arc::new(Shape::new(i))).collect());
    group.shapes = ShapeList::from_vec(vec![Arc::new(outer)]);
    // Two pictures of the same bytes are one blob of the package, and two masters of equal shapes are said once for each part.
    let bytes = stencil(vec![showing(1, &shared), plain(2), showing(3, &shared), group, plain(5), showing(6, &noise(1, 70_000))]);
    let (mut eager, _) = open_ok(&bytes);
    let masters = std::mem::take(&mut eager.masters);
    eager.pages = SharedVec::default();

    let opened = lazy(&bytes);
    assert_eq!(first_difference(opened.skeleton(), &eager), None, "the document part is the document without its pages and masters");
    assert_eq!(masters.len(), 6);
    for (at, whole) in masters.iter().enumerate() {
        assert_eq!(&opened.master(at).unwrap(), whole, "master at {at}");
    }
}

#[test]
fn the_cache_keeps_the_masters_last_used_and_no_more_than_32() {
    assert_eq!(CACHED_MASTERS, 32);
    let bytes = stencil((1..=40).map(plain).collect());
    let opened = lazy(&bytes);
    for at in 0..32 {
        opened.master(at).unwrap();
    }
    assert_eq!(opened.cached().masters, 32);
    // Used again, the first is the newest.
    opened.master(0).unwrap();
    assert_eq!(opened.masters_inflated(), 32);
    // The 33rd: the one used longest ago, at 1, goes.
    opened.master(32).unwrap();
    assert_eq!((opened.cached().masters, opened.masters_inflated()), (32, 33));
    opened.master(0).unwrap();
    assert_eq!(opened.masters_inflated(), 33, "the one used again stayed");
    opened.master(1).unwrap();
    assert_eq!(opened.masters_inflated(), 34, "the one that went is read again");
}

#[test]
fn the_cache_holds_no_more_than_16_mib_and_a_master_larger_than_that_is_given_and_not_kept() {
    assert_eq!(CACHED_BYTES, 16 * 1024 * 1024);
    let mib = 1024 * 1024;
    let mut masters: Vec<Master> = (1..=6).map(|id| showing(id, &noise(u64::from(id), 3 * mib))).collect();
    masters.push(showing(7, &noise(7, 17 * mib)));
    let opened = lazy(&stencil(masters));
    for at in 0..5 {
        opened.master(at).unwrap();
    }
    assert_eq!(opened.cached().masters, 5, "five masters of 3 MiB are within the 16 MiB");
    assert!(opened.cached().bytes >= 15 * mib as u64 && opened.cached().bytes <= CACHED_BYTES, "{:?}", opened.cached());
    opened.master(5).unwrap();
    assert_eq!(opened.cached().masters, 5, "the sixth puts the first out");
    assert!(opened.cached().bytes <= CACHED_BYTES, "{:?}", opened.cached());
    opened.master(0).unwrap();
    assert_eq!(opened.masters_inflated(), 7);
    let before = opened.cached();
    let large = opened.master(6).unwrap();
    assert_eq!(large.id, 7);
    assert_eq!(opened.cached(), before, "a master that alone is past the 16 MiB is not kept, and puts nothing out");
}

#[test]
fn a_checked_open_gives_each_master_once_in_order_and_keeps_none() {
    // Two masters and a page show one picture: the whole read inflates its blob once, and so does this.
    let shared = noise(9, 100_000);
    let mut masters: Vec<Master> = (1..=5).map(plain).collect();
    masters[1] = showing(2, &shared);
    masters[3] = showing(4, &shared);
    let bytes = stencil_with(masters, vec![page_showing(2, &[&shared])]);
    let mut seen = Vec::new();
    let opened = LazyPackage::open_checked(bytes.clone(), &limits(), &mut |skeleton, at, master| {
        assert!(skeleton.masters.is_empty() && skeleton.pages.is_empty());
        seen.push((at, master.id));
    })
    .unwrap();
    assert_eq!(seen, [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5)]);
    assert_eq!((opened.masters_inflated(), opened.cached().masters), (5, 0));
    // The size of each is known, for a caller that must make room for a large one: the two that show the picture are the larger.
    assert!((0..5).all(|at| opened.master_bytes(at) > 0));
    assert!(opened.master_bytes(1) > opened.master_bytes(0) + 90_000, "{} and {}", opened.master_bytes(1), opened.master_bytes(0));
    assert_eq!((opened.master_bytes(5), lazy(&bytes).master_bytes(0)), (0, 0));
    // What the read cost counts every part, as a whole read's does.
    let (_, eager) = open_ok(&bytes);
    assert_eq!((opened.work().inflated, opened.work().xml_events), (eager.work.inflated, eager.work.xml_events));
}

#[test]
fn a_checked_open_refuses_what_a_whole_read_refuses_and_notes_what_it_notes() {
    let picture = png(3, 200);
    let bytes = stencil_with(vec![plain(1), showing(2, &picture)], vec![page_showing(2, &[&picture])]);
    for part in ["masters/master2.xml", "pages/page2.xml", "state.xml"] {
        let damaged = broken(&bytes, |name| name == part);
        let eager = refused(&damaged);
        let found = LazyPackage::open_checked(damaged, &limits(), &mut |_, _, _| {}).map(drop).expect_err(part);
        assert_eq!((found.class(), found.to_string()), (eager.class(), eager.to_string()), "{part}");
    }
    // A picture whose bytes are lost is a note and no refusal.
    let lost = package(&rebuilt(&bytes, |name, content| (!name.starts_with("blobs/")).then_some(content)));
    let (_, eager) = open_ok(&lost);
    assert!(!eager.notes.is_empty());
    let found = LazyPackage::open_checked(lost, &limits(), &mut |_, _, _| {}).unwrap();
    assert_eq!(found.notes(), eager.notes);
}

#[test]
fn bytes_that_are_no_package_are_refused_in_words() {
    for bytes in [Vec::new(), b"PK\x03\x04 and nothing else".to_vec(), vec![0xFF; 4096]] {
        let error = LazyPackage::open(bytes, &limits()).map(drop).expect_err("no package");
        assert!(!error.to_string().is_empty() && !error.class().is_empty());
    }
    let bytes = stencil(vec![plain(1)]);
    for cut in [1, bytes.len() / 2, bytes.len() - 1] {
        assert!(LazyPackage::open(bytes[..cut].to_vec(), &limits()).is_err(), "{cut}");
    }
}
