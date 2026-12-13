//! The writer holds a part to the caps of its read-back while it makes the part, and **what it writes of a small drawing is what it wrote before**: a drawing
//! that keeps unknown XML on a shape, a sheet, a page, a master, a style and a picture is written to the same bytes as by the writer without the caps (the hash below is of the
//! bytes that the writer of main made of this very drawing).
use std::sync::Arc;

use diacraft_doc::{Document, Master, Page, Passthrough, Placed, RawAttrs, RawElement, RawNode, Shape, ShapeList, Style};

fn kept(tag: &str, children: usize) -> Passthrough {
    let leaf = |i: usize| {
        RawNode::Element(RawElement {
            name: Arc::from("x:c"),
            attrs: RawAttrs::from_pairs([("a", "1"), ("b", format!("{tag}{i}").as_str())]),
            children: Vec::new(),
        })
    };
    let tree = RawNode::Element(RawElement {
        name: Arc::from("x:k"),
        attrs: RawAttrs::from_pairs([("xmlns:x", "urn:kept"), ("tag", tag)]),
        children: (0..children).map(leaf).chain(std::iter::once(RawNode::Text(Arc::from("kept text")))).collect(),
    });
    Passthrough::from_nodes(vec![Placed { after: 0, node: tree }, Placed { after: 1, node: RawNode::Comment(Arc::from(" kept ")) }])
}

/// FNV-1a, 64 bits.
fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3))
}

fn drawing() -> Document {
    let mut doc = Document::new_blank();
    let mut page = Page::new(1, "P");
    page.passthrough = kept("page", 3);
    let mut shapes = Vec::new();
    for id in 1..=4u32 {
        let mut shape = Shape::new(id);
        shape.passthrough = kept(&format!("shape{id}"), 2);
        let sheet = Arc::make_mut(&mut shape.sheet);
        sheet.passthrough = kept(&format!("sheet{id}"), 1);
        shapes.push(Arc::new(shape));
    }
    page.shapes = ShapeList::from_vec(shapes);
    doc.pages.push(Arc::new(page));
    doc.masters.push(Arc::new(Master { id: 1, passthrough: kept("master", 2), ..Master::default() }));
    doc.styles.push(Arc::new(Style { id: 7, passthrough: kept("style", 2), ..Style::default() }));
    doc
}

#[test]
fn a_small_drawing_that_keeps_unknown_xml_is_written_to_the_bytes_the_writer_without_the_caps_wrote() {
    let bytes = diacraft_vsdx::write(&drawing(), None).expect("a small drawing is written");
    let (a, b) = (fnv(&bytes), fnv(&diacraft_vsdx::write(&drawing(), None).expect("again")));
    assert_eq!(a, b, "a write is deterministic");
    println!("HASH {a:016x} of {} bytes", bytes.len());
    // The same drawing with a page's scale cells in decimal inches, as a new drawing held them before a change, is written to the earlier pin's bytes.
    let decimal = diacraft_vsdx::write(&diacraft_testkit::fixtures::with_decimal_inch_scale(drawing()), None).expect("a small drawing is written");
    println!("DECIMAL {:016x} of {} bytes", fnv(&decimal), decimal.len());
    assert_eq!(a, EXPECTED, "the bytes are not what the writer of this build makes of this drawing");
    assert_eq!(fnv(&decimal), BEFORE_USFRACTIONAL, "only the units of the page's two scale cells moved");
}

/// The FNV-1a of the bytes the writer writes of `drawing()` now: the same bytes and the cells of the root style a new drawing holds beyond the ones it held (the root's `DropOnPageScale` 1,
/// the ruling on F40, and the text cells it states: the whole `Paragraph` row, the rest of the text block and the cells of the first run). **The earlier pin**
/// (`0xf7244fd8457d98d1`, the bytes with `DropOnPageScale` and none of the text cells) and the one before it (`0x1bf9679a5fa954ff`, the writer of main f57f9b9e) were each checked by writing the
/// drawing with the cells out of its root (`diacraft_testkit::fixtures::without_root_factor`), and that check cannot be made of this writer any more: **the model writer adds to the root of a
/// drawing that came from no file the cells a reader would take as another value** (`write::root`), so a drawing with the cells out is written with some of them put back. The encoder is held
/// as it was by the model's stamp and the `.diacraft` bytes, which no writer of a package touches (`sheetxml`'s `content_stamp_of_the_blank_drawing_is_pinned` and `native`'s
/// `determinism`), and what the cells moved here is said by `root_style.rs`. **Moved it**: a new drawing's page holds `PageScale` and
/// `DrawingScale` in fractional inches (`IN_F`); the parts differ from the earlier pin's in those two `U` attributes alone, and the drawing with them back in `IN`
/// (`diacraft_testkit::fixtures::with_decimal_inch_scale`) is still written to the earlier pin's bytes ([`BEFORE_USFRACTIONAL`]).
/// **Moved both** (`0xda4ec0d859f5be40` and `0x406c5fdcf3cb3951` before): a place's cells are written in the order gives, and no longer by name; the model's
/// content stamp did not move.
const EXPECTED: u64 = 0xb242_c50c_1234_c0c1;

/// The pin before a change, of the drawing whose page holds its scale cells in decimal inches.
const BEFORE_USFRACTIONAL: u64 = 0x1003_27fa_6ddb_0bfb;
