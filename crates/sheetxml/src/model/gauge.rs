//! **What a save is held to besides the pool of its model, as cheap figures of a drawing**. The save and the open of its file refuse a drawing past the pictures
//! it may hold, the bytes one XML part may be, the package, the items a part, a child and the drawing may have, and the caps of the model. The engine's guard of an edit compares these
//! figures with those caps and makes the save's own check ([`save_check_within`](super::save_check_within)) only when one of them comes near.
//!
//! **A figure is never under what the save makes of the drawing**, as far as the model holds what a file says: a shape, a text, a string and a row are counted in every place the file
//! says them, a sheet and a section once in a part (the file says them once, by a name). The figures are more than the save's, and are not the open's prices: they say only **when**
//! the save is asked.
//!
//! [`save_figures`] walks a drawing whole. [`save_growth`] walks what an edit made of a drawing, as [`grown`](super::grown) does, and gives what the edit adds at the most, so that
//! the figures of an edited drawing are the ones before it and the growth, with no walk of the drawing ([`SaveFigures::after`]): they come out larger than a walk would give, as
//! nothing an edit takes away is taken from them.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Document, MAX_CELLS_PER_CONTAINER, MAX_COLOR_ENTRIES, MAX_DEFINITIONS, MAX_MASTERS, MAX_NAME_BYTES, MAX_PAGES, MAX_PARTS, MAX_ROWS_PER_SECTION,
    MAX_SECTIONS_PER_SHEET, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, MAX_STYLES, Shape, ShapeList, VsdxHeld,
};

use super::encode::Encoder;
use super::save::written_len;
use super::weigh::Weigh;
use super::{BlobId, BlobSink, CodecError};

/// A cap of the model a drawing is past: what, in the words the save uses of it, and the most there may be.
pub type Broken = (&'static str, u64);

/// The figures of a drawing that its save is held to ([the module](self)). Each is at the least what the save makes, and saturating.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SaveFigures {
    /// Bytes the open of the file is charged, at the least as far as the price of each element goes: [`held_bytes_of`](super::held_bytes_of)'s prices for each place a file says an
    /// object, the characters of the strings, and a formula's parsed nodes. An open is charged some times this, which the guard's factor covers.
    pub charge: u64,
    /// Bytes of the largest XML part.
    pub part_bytes: u64,
    /// Bytes of every XML part.
    pub package_bytes: u64,
    /// XML items of every part.
    pub items: u64,
    /// XML items of the largest page or master part.
    pub part_items: u64,
    /// XML items of the largest top-level shape, with what it holds.
    pub child_items: u64,
    /// XML items of the document part.
    pub document_items: u64,
    /// Bytes of the blobs: the pictures, the themes, the parts of another format and the fill images, each allocation once.
    pub blob_bytes: u64,
    /// How many blobs.
    pub blobs: u64,
    /// The parts of the package besides the blobs: the document part, the pages and the masters.
    pub parts: u64,
    /// A cap of the model the drawing is past, the first the walk met.
    pub broken: Option<Broken>,
}

impl SaveFigures {
    /// The figures of the drawing an edit of this one made, which added `growth`: these, and the growth, with nothing taken away.
    #[must_use]
    pub fn after(&self, growth: &SaveGrowth) -> SaveFigures {
        let add = u64::saturating_add;
        SaveFigures {
            charge: add(self.charge, growth.charge),
            part_bytes: add(self.part_bytes, growth.bytes),
            package_bytes: add(self.package_bytes, growth.bytes),
            items: add(self.items, growth.items),
            part_items: add(self.part_items, growth.items),
            child_items: add(self.child_items, growth.items),
            document_items: add(self.document_items, growth.items),
            blob_bytes: add(self.blob_bytes, growth.blob_bytes),
            blobs: add(self.blobs, growth.blobs),
            parts: growth.parts,
            broken: self.broken.or(growth.broken),
        }
    }
}

/// What an edit added to a drawing, at the most ([`save_growth`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SaveGrowth {
    pub charge: u64,
    pub bytes: u64,
    pub items: u64,
    pub blob_bytes: u64,
    pub blobs: u64,
    /// The parts of the edited drawing besides its blobs, which are counted and not added.
    pub parts: u64,
    /// A cap of the model that what the edit made is past, or the drawing's counts of its lists.
    pub broken: Option<Broken>,
}

/// What a walk of the model counts besides its price ([`Weigh`]).
#[derive(Debug, Default)]
pub(super) struct Gauge {
    /// Nodes of the formulas' parse.
    pub nodes: u64,
    /// Bytes of the charge that the count of memory has no price for: a string a walk meets again, a text's markers, a shape's names.
    pub extra: u64,
    /// Bytes of XML.
    pub xml: u64,
    /// XML items.
    pub items: u64,
    /// XML items of the largest child of a page's or a master's root that is no shape.
    pub head_child: u64,
    pub blob_bytes: u64,
    pub blobs: u64,
    blob_seen: HashSet<usize>,
    /// What the walk counted of each long list or text it walked, by address: its price, XML, items and the price held apart.
    pub kept: HashMap<usize, [u64; 4]>,
    /// What the long strings the walk met are as written, by address and length.
    measured: HashMap<(usize, usize), u64>,
    /// The nodes of the long formulas the walk met, by address and length of their source.
    parsed: HashMap<(usize, usize), u64>,
    /// The sheets and sections the walk of the part in hand has met (a walk of a drawing whole): the file says each once in a part.
    pub part_seen: HashSet<usize>,
    pub broken: Option<Broken>,
}

/// What the overhead of the XML of an element is at the most, besides its attributes and its text: the name, with the prefix, opened and closed.
pub(super) const ELEMENT_XML: u64 = 48;
/// What an attribute's name, its quotes and its blank are at the most.
pub(super) const ATTR_XML: u64 = 16;
/// What the record of a blob in the document part's list is, in bytes of XML and in items, at the most.
const BLOB_XML: u64 = 256;
const BLOB_ITEMS: u64 = 8;

fn long(s: &str) -> u64 {
    u64::try_from(s.len()).unwrap_or(u64::MAX)
}

fn count(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

thread_local! {
    static SCANNED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// How many bytes of text the calling thread's gauges have read to measure its XML: the tests hold the work of a walk to the bytes the drawing holds, and not the places that share them.
#[must_use]
pub fn gauge_bytes_read() -> u64 {
    SCANNED.with(std::cell::Cell::get)
}

/// A string of this many bytes or more is measured once for the places that share it: a walk reads what the drawing holds, and not each place that says it.
const LONG: usize = 1 << 10;

/// The bytes `text` is as the XML writes it, at the most: its escapes (the longest spelling of a character is six bytes), or base64 when it has a character XML forbids.
pub(super) fn written(text: &str) -> u64 {
    SCANNED.with(|c| c.set(c.get().saturating_add(long(text))));
    let (mut escaped, mut forbidden) = (0u64, false);
    for c in text.chars() {
        let n = match c {
            '"' => 6,
            '&' | '\n' | '\r' => 5,
            '<' | '>' | '\t' => 4,
            '\u{0}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}' => {
                forbidden = true;
                1
            }
            other => other.len_utf8() as u64,
        };
        escaped = escaped.saturating_add(n);
    }
    if forbidden { escaped.max(long(text).saturating_mul(4) / 3 + 4) } else { escaped }
}

impl Gauge {
    /// An element with `attrs` attributes, and its text apart.
    pub(super) fn element(&mut self, attrs: u64) {
        self.elements(1, attrs);
    }

    /// `n` elements of `attrs` attributes each.
    pub(super) fn elements(&mut self, n: u64, attrs: u64) {
        self.items = self.items.saturating_add(n.saturating_mul(attrs.saturating_add(1)));
        self.xml = self.xml.saturating_add(n.saturating_mul(ELEMENT_XML.saturating_add(attrs.saturating_mul(ATTR_XML))));
    }

    /// The text of an attribute or an element.
    pub(super) fn text(&mut self, text: &str) {
        let written = if text.len() < LONG {
            written(text)
        } else {
            // The documents the walk is of are alive while it runs, so that an address is one string's.
            *self.measured.entry((text.as_ptr().addr(), text.len())).or_insert_with(|| written(text))
        };
        self.xml = self.xml.saturating_add(written);
    }

    /// The nodes of the parse of a formula, which a walk of the tree counts: once for the places that share a long one.
    pub(super) fn formula(&mut self, formula: &diacraft_formula::Formula) {
        let count = || u64::try_from(formula.node_count()).unwrap_or(u64::MAX);
        let nodes = if formula.source.len() < LONG {
            count()
        } else {
            *self.parsed.entry((formula.source.as_ptr().addr(), formula.source.len())).or_insert_with(count)
        };
        self.nodes = self.nodes.saturating_add(nodes);
    }

    /// A string the count of memory has no price for: its text, and its bytes in the charge.
    pub(super) fn unpriced(&mut self, text: &str) {
        self.text(text);
        self.extra = self.extra.saturating_add(long(text));
    }

    pub(super) fn broke(&mut self, what: &'static str, most: usize) {
        self.broken.get_or_insert((what, count(most)));
    }

    /// A list of `n` items that may have `most`.
    pub(super) fn within(&mut self, n: usize, most: usize, what: &'static str) {
        if n > most {
            self.broke(what, most);
        }
    }

    /// A name of a cell, a section or a row, which a file holds from one byte to [`MAX_NAME_BYTES`].
    pub(super) fn name(&mut self, name: &str) {
        if name.is_empty() || name.len() > MAX_NAME_BYTES {
            self.broke("bytes in a cell, section or row name (and at least one)", MAX_NAME_BYTES);
        }
    }

    /// A blob: a byte string the file keeps beside its XML, once for each allocation.
    pub(super) fn blob(&mut self, bytes: &Arc<[u8]>) {
        if self.blob_seen.insert(Arc::as_ptr(bytes).cast::<u8>().addr()) {
            self.blob_bytes = self.blob_bytes.saturating_add(count(bytes.len()));
            self.blobs = self.blobs.saturating_add(1);
        }
    }

    /// The caps of the lists of the drawing itself: counts, which cost nothing to ask.
    fn counts(&mut self, doc: &Document) {
        self.within(doc.pages.len(), MAX_PAGES, "pages");
        self.within(doc.styles.len(), MAX_STYLES, "styles");
        self.within(doc.masters.len(), MAX_MASTERS, "masters");
        self.within(doc.colors.len(), MAX_COLOR_ENTRIES, "colour table entries");
        self.within(doc.parts.len(), MAX_PARTS, "parts");
    }

    /// The definitions of each family against their cap (a pass over them, to the first past it).
    fn definitions(&mut self, doc: &Document) {
        let Some(data) = doc.ext.get() else { return };
        let mut seen: [usize; 6] = [0; 6];
        for definition in &data.odf.definitions {
            let at = definition.family as usize;
            if let Some(n) = seen.get_mut(at) {
                *n = n.saturating_add(1);
                if *n > MAX_DEFINITIONS {
                    self.broke("definitions of a family", MAX_DEFINITIONS);
                    return;
                }
            }
        }
    }
}

/// A sink that numbers each byte string by its allocation, and keeps and reads none of it.
#[derive(Default)]
struct Numbered(HashMap<(usize, usize), u32>);

impl BlobSink for Numbered {
    fn put(&mut self, bytes: &Arc<[u8]>, _media_type: &str) -> Result<BlobId, CodecError> {
        let next = u32::try_from(self.0.len()).unwrap_or(u32::MAX);
        Ok(BlobId(*self.0.entry((Arc::as_ptr(bytes).cast::<u8>().addr(), bytes.len())).or_insert(next)))
    }
}

/// The bytes and the items of the document part of `doc`, as the save makes it ([`Encoder::document_part`]), but for the list of its blobs, which is counted with the blobs. It
/// costs the document part and not the drawing. A part the encoder refuses (a style past a cap) is none: the caps are read off the model besides.
fn document_part(doc: &Document) -> (u64, u64) {
    let mut sink = Numbered::default();
    let mut encoder = Encoder::new(&mut sink).without_stamps();
    encoder.set_cap(u64::MAX, "XML items in one part", u64::MAX);
    encoder.set_byte_cap(u64::MAX, "bytes in one part as written", u64::MAX);
    encoder.document_part(doc).map_or((0, 0), |(tree, items)| (written_len(&tree), items))
}

/// Whether anything the document part says is another in `next` than in `before`: what an edit of the shapes of a page leaves as it was.
fn document_part_changed(before: &Document, next: &Document) -> bool {
    let same_list = |a: Option<&Arc<VsdxHeld>>, b: Option<&Arc<VsdxHeld>>| match (a, b) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    };
    let same_solution = match (&before.diacraft, &next.diacraft) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    };
    let same_ext = match (before.ext.get(), next.ext.get()) {
        (Some(a), Some(b)) => std::ptr::eq(a, b),
        (None, None) => true,
        _ => false,
    };
    let ids = |doc: &Document| doc.pages.iter().map(|p| p.id).collect::<Vec<u32>>();
    !(before.version == next.version
        && Arc::ptr_eq(&before.title, &next.title)
        && Arc::ptr_eq(&before.props, &next.props)
        && Arc::ptr_eq(&before.colors, &next.colors)
        && Arc::ptr_eq(&before.fonts, &next.fonts)
        && Arc::ptr_eq(&before.sheet, &next.sheet)
        && before.styles.is_same_list_as(&next.styles)
        && before.themes.is_same_list_as(&next.themes)
        && before.parts.is_same_list_as(&next.parts)
        && same_list(before.vsdx.as_ref(), next.vsdx.as_ref())
        && same_solution
        && same_ext
        && before.passthrough == next.passthrough
        && before.comments == next.comments
        && before.validation == next.validation
        && before.shape_data_sets == next.shape_data_sets
        && Arc::ptr_eq(&before.data_sets, &next.data_sets)
        && before.masters.len() == next.masters.len()
        && (before.pages.is_same_list_as(&next.pages) || ids(before) == ids(next)))
}

/// The blobs of the document part's lists: the themes, the parts and the fill images.
fn document_blobs(gauge: &mut Gauge, doc: &Document, before: Option<&Document>) {
    let mut had: HashSet<usize> = HashSet::new();
    if let Some(before) = before {
        // Only what the edit's lists hold that the lists before it did not.
        let same_themes = doc.themes.is_same_list_as(&before.themes);
        let same_parts = doc.parts.is_same_list_as(&before.parts);
        let same_definitions = match (doc.ext.get(), before.ext.get()) {
            (Some(a), Some(b)) => std::ptr::eq(a, b),
            (None, None) => true,
            _ => false,
        };
        if same_themes && same_parts && same_definitions {
            return;
        }
        let address = |bytes: &Arc<[u8]>| Arc::as_ptr(bytes).cast::<u8>().addr();
        had.extend(before.themes.iter().map(|t| address(&t.bytes)));
        had.extend(before.parts.iter().map(|p| address(&p.bytes)));
        had.extend(before.ext.get().into_iter().flat_map(|d| d.odf.definitions.iter()).filter_map(|d| d.bytes.as_ref()).map(address));
    }
    let new = |bytes: &Arc<[u8]>| !had.contains(&Arc::as_ptr(bytes).cast::<u8>().addr());
    for theme in doc.themes.iter().filter(|t| new(&t.bytes)) {
        gauge.blob(&theme.bytes);
    }
    for part in doc.parts.iter().filter(|p| new(&p.bytes)) {
        gauge.blob(&part.bytes);
    }
    let definitions = doc.ext.get().into_iter().flat_map(|d| d.odf.definitions.iter());
    for bytes in definitions.filter_map(|d| d.bytes.as_ref()).filter(|b| new(b)) {
        gauge.blob(bytes);
    }
}

/// What the gauge of a walk and its price hold at a moment, so that what a part or a child adds is the difference.
#[derive(Clone, Copy)]
struct Mark {
    bytes: u64,
    items: u64,
}

fn mark(w: &Weigh) -> Mark {
    let (bytes, items) = w.gauge().map_or((0, 0), |g| (g.xml, g.items));
    Mark { bytes, items }
}

/// Walks the shapes of one page or master, nested ones too: counts them against their cap and their depth, and gives the items of the largest of the top ones with what it holds.
fn walk_part(w: &mut Weigh, shapes: &ShapeList) -> u64 {
    let (mut counted, mut largest) = (0usize, 0u64);
    let mut stack: Vec<(&Shape, usize)> = Vec::new();
    for top in shapes {
        let start = mark(w).items;
        stack.push((top, 1));
        while let Some((shape, depth)) = stack.pop() {
            counted = counted.saturating_add(1);
            w.shape_body(shape, None);
            if !shape.children.is_empty() {
                if depth >= MAX_SHAPE_DEPTH {
                    if let Some(g) = w.gauge_mut() {
                        g.broke("levels of nested shapes", MAX_SHAPE_DEPTH);
                    }
                    continue;
                }
                stack.extend(shape.children.iter().map(|child| (&**child, depth + 1)));
            }
        }
        largest = largest.max(mark(w).items.saturating_sub(start));
    }
    if let Some(g) = w.gauge_mut() {
        g.within(counted, MAX_SHAPES_PER_PAGE, "shapes in a part");
    }
    largest
}

/// The figures of `doc`, made by walking it whole.
#[must_use]
pub fn save_figures(doc: &Document) -> SaveFigures {
    let mut w = Weigh::saved();
    let (document_bytes, document_items) = document_part(doc);
    // The charge of the document's own sheet and styles. Their XML is in the document part's, which the encoder has measured.
    w.part_begins();
    w.document_head(doc);
    let head = mark(&w);
    let mut out = SaveFigures::default();
    // A page or a master part: its head and its shapes.
    let mut part = |w: &mut Weigh, head: &dyn Fn(&mut Weigh), shapes: &ShapeList| {
        w.part_begins();
        let start = mark(w);
        head(w);
        out.child_items = out.child_items.max(walk_part(w, shapes));
        let end = mark(w);
        out.part_items = out.part_items.max(end.items.saturating_sub(start.items));
        out.part_bytes = out.part_bytes.max(end.bytes.saturating_sub(start.bytes));
    };
    for page in doc.pages.iter() {
        part(&mut w, &|w: &mut Weigh| w.page_head(page, None), &page.shapes);
    }
    for master in doc.masters.iter() {
        part(&mut w, &|w: &mut Weigh| w.master_head(master, None), &master.shapes);
    }
    let (total, mut gauge) = w.finish();
    out.child_items = out.child_items.max(gauge.head_child);
    document_blobs(&mut gauge, doc, None);
    gauge.counts(doc);
    gauge.definitions(doc);
    // The list of blobs is in the document part, an element for each.
    let (blob_bytes, blob_items) = (gauge.blobs.saturating_mul(BLOB_XML), gauge.blobs.saturating_mul(BLOB_ITEMS));
    let document_bytes = document_bytes.saturating_add(blob_bytes);
    out.document_items = document_items.saturating_add(blob_items);
    out.part_bytes = out.part_bytes.max(document_bytes);
    // What the lists of the document part say in the model is not weighed: its bytes as written stand for it.
    out.charge = charge(total, &gauge).saturating_add(document_bytes);
    out.package_bytes = gauge.xml.saturating_sub(head.bytes).saturating_add(document_bytes);
    out.items = gauge.items.saturating_sub(head.items).saturating_add(out.document_items);
    out.blob_bytes = gauge.blob_bytes;
    out.blobs = gauge.blobs;
    out.parts = parts_of(doc);
    out.broken = gauge.broken;
    out
}

fn parts_of(doc: &Document) -> u64 {
    count(doc.pages.len().saturating_add(doc.masters.len()).saturating_add(1))
}

fn charge(total: u64, gauge: &Gauge) -> u64 {
    total.saturating_add(gauge.extra).saturating_add(gauge.nodes.saturating_mul(super::FORMULA_NODE_BYTES))
}

/// What the edit that made `next` of `before` added to what the save is held to, at the most: a walk of what the edit copied, as [`grown`](super::grown) walks it.
#[must_use]
pub fn save_growth(before: &Document, next: &Document) -> SaveGrowth {
    let mut w = Weigh::growth();
    w.document(next, Some(before));
    let (total, mut gauge) = w.finish();
    document_blobs(&mut gauge, next, Some(before));
    gauge.counts(next);
    if !matches!((next.ext.get(), before.ext.get()), (Some(a), Some(b)) if std::ptr::eq(a, b)) {
        gauge.definitions(next);
    }
    // The document part is measured again when the edit changed what it says, and what it grew by is the growth.
    let (mut bytes, mut items) = (gauge.blobs.saturating_mul(BLOB_XML), gauge.blobs.saturating_mul(BLOB_ITEMS));
    if document_part_changed(before, next) {
        let ((now, now_items), (was, was_items)) = (document_part(next), document_part(before));
        bytes = bytes.saturating_add(now.saturating_sub(was));
        items = items.saturating_add(now_items.saturating_sub(was_items));
    }
    SaveGrowth {
        charge: charge(total, &gauge).saturating_add(bytes),
        bytes: gauge.xml.saturating_add(bytes),
        items: gauge.items.saturating_add(items),
        blob_bytes: gauge.blob_bytes,
        blobs: gauge.blobs,
        parts: parts_of(next),
        broken: gauge.broken,
    }
}

/// The names a cap of a list of cells is said by.
pub(super) const CELLS_MOST: (usize, &str) = (MAX_CELLS_PER_CONTAINER, "cells in one place");
/// The most sections a sheet holds.
pub(super) const SECTIONS_MOST: (usize, &str) = (MAX_SECTIONS_PER_SHEET, "sections in a sheet");
/// The most rows a section holds.
pub(super) const ROWS_MOST: (usize, &str) = (MAX_ROWS_PER_SECTION, "rows in a section");
