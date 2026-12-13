//! The shapes format of the clipboard: the fragment is a small package behind a header that says how long it is. These tests build every fragment
//! with this code, and every refusal is checked to be an error in words and never a panic.

use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, Connect, Document, ForeignData, Master, Media, Page, Part, PartRole, RawAttrs, Shape, ShapeList, ShapeType, Theme, Value,
};
use diacraft_native::fragment::{
    self, Entry, Fragment, FragmentError, HEADER_BYTES, Lifted, MAC_NAME, MAGIC, MAX_BYTES, MAX_SHAPES, MAX_SOURCE_CHARS, MIME_NAME, MasterIdentity,
    VERSION, WINDOWS_NAME,
};
use proptest::prelude::*;

/// A PNG the tests tell apart by `tag`: only its first bytes matter, nothing here decodes it.
fn picture(tag: u8) -> Arc<[u8]> {
    Arc::from([&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A][..], &[tag; 40][..]].concat())
}

fn media(part: &str, bytes: &Arc<[u8]>) -> Arc<Media> {
    Arc::new(Media { part: Arc::from(part), content_type: Arc::from("image/png"), bytes: Arc::clone(bytes) })
}

fn shape(id: u32) -> Shape {
    let mut s = Shape::new(id);
    let mut sheet = (*s.sheet).clone();
    sheet.set_cell(&CellAddr::direct("PinX"), Cell::constant(Value::from_text("2"))).unwrap();
    s.sheet = Arc::new(sheet);
    s
}

fn pictured(id: u32, media: &Arc<Media>) -> Shape {
    let foreign =
        ForeignData { attrs: RawAttrs::from_pairs([("ForeignType", "Bitmap")]), picture: Some(Arc::clone(media)), ..ForeignData::default() };
    Shape { kind: ShapeType::Foreign, foreign: Some(Arc::new(foreign)), ..shape(id) }
}

/// A fragment of four shapes (one with an instance of the master 7 and two that show the same picture), a connect row between the first two, and a lifted entry.
fn sample() -> Fragment {
    let bytes = picture(3);
    let shared = media("media/image1.png", &bytes);
    let mut master_shape = shape(5);
    master_shape.name_u = Some(Arc::from("Inside"));
    let master = Master { id: 7, name_u: Some(Arc::from("Boxy")), shapes: ShapeList::from_vec(vec![Arc::new(master_shape)]), ..Master::default() };
    let mut instance = shape(1);
    instance.master = Some(7);
    let mut doc = Document::empty();
    doc.masters.push(Arc::new(master));
    let mut page = Page::new(4, "Clipboard");
    page.shapes = ShapeList::from_vec(vec![Arc::new(instance), Arc::new(shape(2)), Arc::new(pictured(3, &shared)), Arc::new(pictured(9, &shared))]);
    page.connects.push(Connect { from_sheet: 1, from_cell: Some(Arc::from("BeginX")), to_sheet: 2, ..Connect::default() });
    doc.pages.push(Arc::new(page));
    Fragment {
        document: doc,
        bounds: [1.0, 2.0, 9.5, 6.25],
        entries: vec![
            Entry::default(),
            Entry::default(),
            Entry::default(),
            Entry { lift: Some(Lifted { angle: 0.5, flip_x: true, flip_y: false, dx: 0.5, dy: -0.25 }), leaves: vec![20, 21] },
        ],
        masters: vec![MasterIdentity { id: 7, unique_is_unique: true, base_is_unique: false }],
        source: None,
    }
}

fn limits() -> diacraft_native::Limits {
    fragment::limits()
}

fn encoded() -> Vec<u8> {
    fragment::encode(&sample()).unwrap()
}

fn decode(bytes: &[u8]) -> Result<Fragment, FragmentError> {
    fragment::decode(bytes, &limits())
}

fn words(bytes: &[u8]) -> String {
    let e = decode(bytes).expect_err("the fragment is refused");
    let text = e.to_string();
    assert!(!text.is_empty() && !text.contains('\n'), "a refusal is a sentence: {text:?}");
    text
}

/// A copy of `bytes` with the header's field at `at` replaced.
fn with(bytes: &[u8], at: usize, value: &[u8]) -> Vec<u8> {
    let mut out = bytes.to_vec();
    out[at..at + value.len()].copy_from_slice(value);
    out
}

fn crc_of(payload: &[u8]) -> u32 {
    crc32fast::hash(payload)
}

/// `bytes` with the checksum of what follows the header made right again.
fn resum(mut bytes: Vec<u8>) -> Vec<u8> {
    let crc = crc_of(&bytes[HEADER_BYTES..]);
    bytes[20..24].copy_from_slice(&crc.to_le_bytes());
    bytes
}

#[test]
fn the_format_has_its_own_names_on_every_system_and_a_version() {
    assert_eq!((WINDOWS_NAME, MAC_NAME, MIME_NAME), ("DiaCraft Shapes", "app.diacraft.shapes", "application/x-diacraft-shapes"));
    assert_eq!(VERSION, 2, "version 2 names the drawing the shapes came from");
    assert_eq!(&MAGIC, b"DCSHAPES");
}

#[test]
fn a_fragment_reads_back_as_it_was_written_and_writes_the_same_bytes_each_time() {
    let bytes = encoded();
    assert_eq!(&bytes[..8], b"DCSHAPES");
    assert_eq!(u16::from_le_bytes([bytes[8], bytes[9]]), 2, "a copy always writes version 2");
    assert_eq!(bytes, encoded(), "the same fragment is the same bytes");
    let back = decode(&bytes).unwrap();
    let want = sample();
    assert_eq!(back.document.pages, want.document.pages);
    assert_eq!(back.document.masters, want.document.masters);
    assert_eq!(back.bounds, want.bounds);
    assert_eq!(back.entries, want.entries);
    assert_eq!(back.masters, want.masters);
    // Two shapes show one picture, and it is held once.
    let held: Vec<_> = back.document.pages.iter().flat_map(|p| p.shapes.iter()).filter_map(|s| s.foreign.as_ref()?.picture.clone()).collect();
    assert_eq!(held.len(), 2);
    assert!(Arc::ptr_eq(&held[0].bytes, &held[1].bytes), "the shared picture is one blob");
}

/// Windows may give back more bytes than were put on the clipboard: the header says where the fragment ends.
#[test]
fn bytes_after_the_fragment_are_not_part_of_it() {
    let bytes = encoded();
    for padding in [1_usize, 7, 4_096] {
        let mut padded = bytes.clone();
        padded.extend(std::iter::repeat_n(0_u8, padding));
        assert_eq!(fragment::delimited(&padded).unwrap(), bytes.as_slice(), "{padding} bytes of padding");
        assert_eq!(decode(&padded).unwrap().entries.len(), 4);
        let mut garbage = bytes.clone();
        garbage.extend(std::iter::repeat_n(0xAB_u8, padding));
        assert_eq!(fragment::delimited(&garbage).unwrap(), bytes.as_slice());
    }
}

/// A copy that cannot leave the program that made it says so by a fragment that holds nothing but which copy it is.
#[test]
fn a_marker_says_its_copy_stayed_where_it_was_made() {
    let marker = fragment::marker(7);
    assert_eq!(fragment::delimited(&marker).unwrap(), marker.as_slice());
    assert!(matches!(decode(&marker), Err(FragmentError::NotCarried)));
    assert!(words(&marker).contains("did not leave"), "{}", words(&marker));
    assert_ne!(marker, fragment::marker(8), "two copies are told apart");
    let mut padded = marker.clone();
    padded.extend([0; 5]);
    assert_eq!(fragment::delimited(&padded).unwrap(), marker.as_slice());
    // A marker holds no package, and a package comes with no marker's flag.
    let flagged = resum(with(&encoded(), 10, &1_u16.to_le_bytes()));
    assert!(matches!(decode(&flagged), Err(FragmentError::Damaged(_) | FragmentError::Unknown(_))));
}

#[test]
fn what_is_not_a_fragment_is_said_not_to_be_one() {
    for bytes in [&b""[..], b"D", b"DCSHAPE", b"PK\x03\x04", b"<mxGraphModel/>", &[0_u8; 4_096]] {
        assert!(matches!(decode(bytes), Err(FragmentError::NotShapes | FragmentError::Truncated)), "{:?}", &bytes[..bytes.len().min(8)]);
        assert!(fragment::delimited(bytes).is_err());
    }
    assert!(words(&with(&encoded(), 0, b"XXXXXXXX")).contains("not DiaCraft shapes"));
}

#[test]
fn a_newer_version_and_an_unknown_flag_are_refused_by_name() {
    let bytes = encoded();
    let newer = with(&bytes, 8, &3_u16.to_le_bytes());
    assert!(matches!(decode(&newer), Err(FragmentError::Newer(3))));
    assert!(words(&newer).contains("newer"), "{}", words(&newer));
    assert!(matches!(decode(&with(&bytes, 8, &0_u16.to_le_bytes())), Err(FragmentError::Unknown(_))));
    let flagged = with(&bytes, 10, &2_u16.to_le_bytes());
    assert!(matches!(decode(&flagged), Err(FragmentError::Unknown(_))), "{}", words(&flagged));
}

#[test]
fn a_fragment_cut_short_anywhere_is_refused() {
    let bytes = encoded();
    let step = (bytes.len() / 200).max(1);
    for end in (0..bytes.len()).step_by(step).chain([HEADER_BYTES - 1, HEADER_BYTES, bytes.len() - 1]) {
        assert!(decode(&bytes[..end]).is_err(), "cut at {end} of {}", bytes.len());
    }
}

/// A length that says more than there is, or more than a fragment may be, is refused before anything of that size is made.
#[test]
fn a_length_that_lies_is_refused() {
    let bytes = encoded();
    for at in [12_usize, 16] {
        for lie in [u32::MAX, u32::try_from(MAX_BYTES).unwrap(), u32::try_from(bytes.len()).unwrap()] {
            let lying = with(&bytes, at, &lie.to_le_bytes());
            assert!(matches!(decode(&lying), Err(FragmentError::Truncated | FragmentError::TooLarge(_))), "field {at} = {lie}");
        }
    }
}

#[test]
fn a_damaged_byte_is_told_by_the_checksum() {
    let bytes = encoded();
    for at in [HEADER_BYTES, HEADER_BYTES + 40, bytes.len() / 2, bytes.len() - 1] {
        let mut damaged = bytes.clone();
        damaged[at] ^= 0x40;
        assert!(matches!(decode(&damaged), Err(FragmentError::Damaged(_))), "byte {at}");
    }
}

/// The first byte of the meta after the header, as written: the bounds, then the number of entries.
const ENTRY_COUNT_AT: usize = HEADER_BYTES + 32;

#[test]
fn a_count_of_entries_that_lies_is_refused_before_room_is_made_for_it() {
    let bytes = encoded();
    for lie in [u32::MAX, u32::try_from(MAX_SHAPES + 1).unwrap(), 3, 5, 0] {
        let lying = resum(with(&bytes, ENTRY_COUNT_AT, &lie.to_le_bytes()));
        assert!(decode(&lying).is_err(), "{lie} entries");
    }
}

#[test]
fn bounds_that_are_not_a_box_are_refused() {
    let bytes = encoded();
    for bad in [f64::NAN, f64::INFINITY, -f64::INFINITY, 1.0e300] {
        for field in 0..4_usize {
            let lying = resum(with(&bytes, HEADER_BYTES + field * 8, &bad.to_le_bytes()));
            assert!(decode(&lying).is_err(), "bounds field {field} = {bad}");
        }
    }
    // Left after right.
    let swapped = resum(with(&bytes, HEADER_BYTES, &100.0_f64.to_le_bytes()));
    assert!(decode(&swapped).is_err());
}

/// A fragment that holds more than the writer puts in one is refused, whoever made it.
#[test]
fn a_package_that_holds_more_than_a_selection_is_refused() {
    let refused = |change: &dyn Fn(&mut Fragment), what: &str| {
        let mut f = sample();
        change(&mut f);
        // The writer refuses it, or the reader does: either way nothing of it is pasted.
        match fragment::encode(&f) {
            Err(e) => assert!(!e.to_string().is_empty(), "{what}"),
            Ok(bytes) => assert!(decode(&bytes).is_err(), "{what}"),
        }
    };
    refused(&|f| f.document.pages.push(Arc::new(Page::new(5, "Another"))), "a second page");
    refused(&|f| f.document.themes.push(Arc::new(Theme { part: Arc::from("t"), ..Theme::default() })), "a theme");
    refused(
        &|f| {
            f.document.parts.push(Arc::new(Part {
                format: diacraft_doc::Format::Native,
                name: Arc::from("notes/extra.txt"),
                media_type: Arc::from("text/plain"),
                role: PartRole::Other,
                manifest: RawAttrs::from_pairs([("role", "annotation")]),
                rels: Arc::new(Vec::new()),
                bytes: Arc::from(b"unselected".to_vec()),
            }))
        },
        "a part of an unknown role",
    );
    refused(&|f| f.entries.truncate(3), "fewer entries than shapes");
    refused(&|f| f.entries.push(Entry::default()), "more entries than shapes");
    refused(&|f| f.masters.clear(), "a master with no identity");
    refused(&|f| f.masters.push(MasterIdentity { id: 99, unique_is_unique: false, base_is_unique: false }), "an identity of no master");
    refused(&|f| f.entries[3].lift = Some(Lifted { angle: f64::NAN, ..Lifted::default() }), "a map that is not finite");
    refused(&|f| f.entries[3].leaves = vec![1; 10_000], "more groups than the model nests");
    refused(&|f| f.bounds = [0.0, 0.0, -1.0, 1.0], "a box inside out");
    refused(
        &|f| {
            let mut page = (**f.document.pages.get(0).unwrap()).clone();
            page.shapes = ShapeList::new();
            f.document.pages.set(0, Arc::new(page)).unwrap();
            f.entries.clear();
        },
        "no shape at all",
    );
}

/// A selection uses few masters: a fragment with more than that is refused before a paste would bring each of them.
#[test]
fn more_masters_than_a_selection_uses_are_refused() {
    let mut f = sample();
    for id in 0..u32::try_from(fragment::MAX_MASTERS).unwrap() {
        f.document.masters.push(Arc::new(Master { id: 100 + id, ..Master::default() }));
        f.masters.push(MasterIdentity { id: 100 + id, unique_is_unique: false, base_is_unique: false });
    }
    match fragment::encode(&f) {
        Err(e) => assert!(matches!(e, FragmentError::TooLarge(_)), "{e}"),
        Ok(bytes) => assert!(matches!(decode(&bytes), Err(FragmentError::TooLarge(_)))),
    }
}

/// A group of members that together pass the most shapes a copy holds: counted before anything is made of them.
#[test]
fn more_shapes_than_a_copy_holds_are_refused() {
    let mut group = shape(1);
    group.kind = ShapeType::Group;
    group.children = ShapeList::from_vec((0..u32::try_from(MAX_SHAPES).unwrap()).map(|i| Arc::new(Shape::new(i + 2))).collect());
    let mut doc = Document::empty();
    let mut page = Page::new(1, "Clipboard");
    page.shapes = ShapeList::from_vec(vec![Arc::new(group)]);
    doc.pages.push(Arc::new(page));
    let f = Fragment { document: doc, bounds: [0.0, 0.0, 1.0, 1.0], entries: vec![Entry::default()], masters: vec![], source: None };
    match fragment::encode(&f) {
        Err(e) => assert!(matches!(e, FragmentError::TooLarge(_)), "{e}"),
        Ok(bytes) => assert!(matches!(decode(&bytes), Err(FragmentError::TooLarge(_)))),
    }
}

#[test]
fn the_budget_of_a_read_is_the_one_given_and_a_fragment_past_it_is_refused() {
    let mut tight = limits();
    tight.max_memory = 1;
    assert!(matches!(fragment::decode(&encoded(), &tight), Err(FragmentError::Package(_))));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(192))]

    /// Any change of any bytes gives a fragment or a refusal in words, and never a panic. The checksum is put right again so that what is under it is read too.
    #[test]
    fn a_changed_fragment_never_panics(edits in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..24), sum in any::<bool>()) {
        let mut bytes = encoded();
        for (at, value) in edits {
            let at = at.index(bytes.len());
            bytes[at] = value;
        }
        if sum && bytes.len() >= HEADER_BYTES {
            bytes = resum(bytes);
        }
        if let Err(e) = fragment::decode(&bytes, &limits()) {
            prop_assert!(!e.to_string().is_empty());
        }
    }

    #[test]
    fn any_bytes_are_refused_or_read(bytes in prop::collection::vec(any::<u8>(), 0..512)) {
        let mut with_magic = MAGIC.to_vec();
        with_magic.extend_from_slice(&bytes);
        for input in [bytes.clone(), with_magic] {
            let _ = fragment::delimited(&input);
            if let Err(e) = fragment::decode(&input, &limits()) {
                prop_assert!(!e.to_string().is_empty());
            }
        }
    }
}

// ----------------------------------------------------------------------------------------------------, fragment version 2

/// The meta block and the package of the fragment `bytes`.
fn split(bytes: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let meta = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    (bytes[HEADER_BYTES..HEADER_BYTES + meta].to_vec(), bytes[HEADER_BYTES + meta..].to_vec())
}

/// A fragment of `version` holding `meta` and `package`, its lengths and checksum right.
fn build(version: u16, meta: &[u8], package: &[u8]) -> Vec<u8> {
    let mut body = meta.to_vec();
    body.extend_from_slice(package);
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&version.to_le_bytes());
    out.extend_from_slice(&0_u16.to_le_bytes());
    out.extend_from_slice(&u32::try_from(meta.len()).unwrap().to_le_bytes());
    out.extend_from_slice(&u32::try_from(package.len()).unwrap().to_le_bytes());
    out.extend_from_slice(&crc_of(&body).to_le_bytes());
    out.extend_from_slice(&body);
    out
}

/// The sample, which names no file, with the source field of its meta block (the last four bytes, a length of 0) replaced by `field`.
fn with_source_field(field: &[u8]) -> Vec<u8> {
    let (meta, package) = split(&encoded());
    assert_eq!(&meta[meta.len() - 4..], &[0, 0, 0, 0], "a fragment that names no file ends its meta block with a length of 0");
    let mut meta = meta[..meta.len() - 4].to_vec();
    meta.extend_from_slice(field);
    build(2, &meta, &package)
}

/// A source field of `length` and `bytes`.
fn field(length: u32, bytes: &[u8]) -> Vec<u8> {
    [&length.to_le_bytes()[..], bytes].concat()
}

fn named(path: &str) -> Fragment {
    Fragment { source: Some(path.to_owned()), ..sample() }
}

/// Two shapes copied from a drawing saved as `/home/a/plan.diacraft` hold that path in the fragment, read back whole and alone.
#[test]
fn a_copy_from_a_saved_drawing_names_its_file_and_reads_it_back() {
    let bytes = fragment::encode(&named("/home/a/plan.diacraft")).unwrap();
    assert_eq!(decode(&bytes).unwrap().source.as_deref(), Some("/home/a/plan.diacraft"));
    assert_eq!(fragment::source_of(&bytes).unwrap().as_deref(), Some("/home/a/plan.diacraft"), "the path alone, the package unread");
    assert!(bytes.windows(b"/home/a/plan.diacraft".len()).any(|w| w == b"/home/a/plan.diacraft"));
    let unicode = "/home/ä/Plän ✓/drawing.diacraft";
    assert_eq!(fragment::source_of(&fragment::encode(&named(unicode)).unwrap()).unwrap().as_deref(), Some(unicode));
    assert_eq!(decode(&encoded()).unwrap().source, None, "a drawing never saved names none");
    assert_eq!(fragment::source_of(&encoded()).unwrap(), None);
}

/// The copy a web page reads holds no part of the path, and is the same shapes.
#[test]
fn the_web_page_s_copy_names_no_file_and_is_the_same_shapes() {
    let path = "/home/a/plan.diacraft";
    let bytes = fragment::encode(&named(path)).unwrap();
    let web = fragment::without_source(&bytes).unwrap();
    for part in [path, "/home/a", "plan.diacraft"] {
        assert!(!web.windows(part.len()).any(|w| w == part.as_bytes()), "{part} is in the web page's copy");
    }
    let back = decode(&web).unwrap();
    assert_eq!(back.source, None);
    assert_eq!(back.document.pages, decode(&bytes).unwrap().document.pages);
    assert_eq!(web, encoded(), "the same bytes as the same shapes that named no file");
    assert_eq!(fragment::without_source(&encoded()).unwrap(), encoded(), "one that names none is given as it is");
    let marker = fragment::marker(3);
    assert_eq!(fragment::without_source(&marker).unwrap(), marker);
    let mut padded = bytes.clone();
    padded.extend_from_slice(b"what the clipboard added");
    assert_eq!(fragment::without_source(&padded).unwrap(), web, "only the fragment, not what follows it");
}

/// The owner's ruling of 2026-12-05: a version-1 fragment, which only builds of 0.2.6 before its release wrote, is refused as one this build does not
/// know, by a paste, by the read of the source and by the web page's copy alike. A source of length 0 is no source.
#[test]
fn version_one_is_refused() {
    let (meta, package) = split(&encoded());
    // As those builds wrote it: the meta block ends with the masters, with no source field.
    let one = build(1, &meta[..meta.len() - 4], &package);
    assert!(matches!(decode(&one), Err(FragmentError::Unknown("its version"))));
    assert!(matches!(fragment::source_of(&one), Err(FragmentError::Unknown("its version"))));
    assert!(matches!(fragment::without_source(&one), Err(FragmentError::Unknown("its version"))));
    let zero = with_source_field(&field(0, b""));
    assert_eq!(zero, encoded());
    assert_eq!(decode(&zero).unwrap().source, None);
}

/// A fragment whose header says version 3 is refused in words that a newer DiaCraft copied it.
#[test]
fn version_three_is_refused_as_a_newer_diacraft_s() {
    let (meta, package) = split(&encoded());
    let three = build(3, &meta, &package);
    let said = words(&three);
    assert!(said.contains("newer DiaCraft") && said.contains('3'), "{said}");
    assert!(matches!(fragment::source_of(&three), Err(FragmentError::Newer(3))));
    assert!(fragment::without_source(&three).is_err());
}

/// The reader: a path length that passes the bytes of the meta block, a path that is not text, one with a NUL, and one past 4,096
/// characters are refused, in words, by a paste and by the source's read alike.
#[test]
fn a_hostile_source_is_refused_in_words() {
    let long = "a".repeat(MAX_SOURCE_CHARS + 1);
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("a length past the block", field(1_000, b"/home/a")),
        ("a length past every cap", field(u32::MAX, b"/home/a")),
        ("a length one past", field(8, b"/home/a")),
        ("bytes that are no text", field(3, &[0xff, 0xfe, 0x2f])),
        ("a NUL", field(10, b"/home\0/a.x")),
        ("too long", field(u32::try_from(long.len()).unwrap(), long.as_bytes())),
        ("bytes after it", field(2, b"/a/b")),
    ];
    for (what, f) in cases {
        let bytes = with_source_field(&f);
        let said = words(&bytes);
        assert!(!said.is_empty(), "{what}");
        assert!(fragment::source_of(&bytes).is_err(), "{what}");
    }
    // At the cap it is read: 4,096 characters of three bytes each.
    let most = "✓".repeat(MAX_SOURCE_CHARS);
    let bytes = with_source_field(&field(u32::try_from(most.len()).unwrap(), most.as_bytes()));
    assert_eq!(decode(&bytes).unwrap().source.as_deref(), Some(most.as_str()));
}

/// A path that cannot be recorded (past 4,096 characters, holding a NUL, or empty) is written as none.
#[test]
fn a_path_that_cannot_be_recorded_is_written_as_none() {
    for path in ["a".repeat(MAX_SOURCE_CHARS + 1), "/home/a\0b".to_owned(), String::new()] {
        assert!(!fragment::is_recordable(&path));
        let bytes = fragment::encode(&named(&path)).unwrap();
        assert_eq!(bytes, encoded(), "{} characters", path.chars().count());
    }
    assert!(fragment::is_recordable(&"a".repeat(MAX_SOURCE_CHARS)));
}
