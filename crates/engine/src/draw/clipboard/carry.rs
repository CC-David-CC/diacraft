//! The copy in the shapes format of the clipboard (`diacraft_native::fragment`): what `draw/clipboard.rs` took, as a fragment that holds the shapes
//! and what they use, and nothing else of their drawing; and the copy a fragment read from another drawing is.
//!
//! Our rule. *What goes*: the shapes copied with everything inside them, the `Connect` rows between two of them (an end glued to a shape left behind
//! is a plain point, as a paste makes it), the masters they use, the masters their formulas name by `USE()` (a line, fill or arrow pattern, say), the data graphic definitions they name, the styles those reach,
//! the colour table entries and faces their cells name, the page's scale and size cells, the rows of the layers they are on, and their pictures. *What stays*:
//! every other shape, master, style, layer and picture of the drawing, its comments, themes, document settings and package parts, and every relationship and
//! package name the shapes held (`clean.rs`).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{CellAddr, ColorEntry, Connect, Document, FaceName, Master, Page, SectionKey, Shape, ShapeList, SharedVec, Sheet};
use diacraft_native::fragment::{self, Fragment, Lifted, MasterIdentity};
use diacraft_vsdx::{MasterNames, sheet_use_names};

use super::{Contents, Entry, Foreign, MAX_COPY_SHAPES, clean, each_shape, end_of, unglued};
use crate::draw::arrange::Rect;
use crate::draw::lift::Affine;
use crate::draw::{Problem, data_graphic, layers, pictures};
use crate::stencil::{Identity, guid_key, used_by};

/// The cells of a page's sheet that say how its drawing units and its paper relate.
const PAGE_CELLS: [&str; 6] = ["PageWidth", "PageHeight", "PageScale", "DrawingScale", "DrawingScaleType", "DrawingSizeType"];
/// The most pattern masters named by `USE()` that are followed, one by way of another.
const MAX_PATTERNS: usize = 1_024;

/// The identity each master of a drawing has among its own, counted in one pass over them (`Identity::within` for all at once).
struct Identities {
    unique: HashMap<String, usize>,
    base: HashMap<String, usize>,
}

impl Identities {
    fn of(masters: &SharedVec<Arc<Master>>) -> Identities {
        let (mut unique, mut base) = (HashMap::new(), HashMap::new());
        for master in masters.iter() {
            if let Some(id) = &master.unique_id {
                *unique.entry(guid_key(id)).or_insert(0) += 1;
            }
            if let Some(id) = master.raw.get("BaseID") {
                *base.entry(guid_key(id)).or_insert(0) += 1;
            }
        }
        Identities { unique, base }
    }

    fn within(&self, master: &Master) -> Identity {
        let once = |held: &HashMap<String, usize>, id: Option<&str>| id.is_some_and(|id| held.get(&guid_key(id)) == Some(&1));
        Identity { unique_is_unique: once(&self.unique, master.unique_id.as_deref()), base_is_unique: once(&self.base, master.raw.get("BaseID")) }
    }
}

/// The masters a fragment carries: the ones the shapes are instances of, the masters their formulas (and those masters') name by `USE()`, by name or by `UniqueID` and in any letter case
/// And the data graphic definitions the shapes name, in the order the drawing lists them.
fn masters_of(from: &Document, shapes: &[Arc<Shape>]) -> Result<Vec<Arc<Master>>, Problem> {
    let mut wanted: HashSet<u32> = HashSet::new();
    let mut names: BTreeSet<String> = BTreeSet::new();
    for shape in shapes {
        each_shape(shape, |s| {
            wanted.extend(s.master);
            sheet_use_names(&s.sheet, &mut names);
            Ok(())
        })?;
    }
    let mut by_id: HashMap<u32, &Arc<Master>> = HashMap::new();
    for master in from.masters.iter() {
        by_id.entry(master.id).or_insert(master);
    }
    let called = MasterNames::of(from.masters.iter());
    // Each master is looked at once for the names it uses itself.
    let mut pending: Vec<u32> = wanted.iter().copied().collect();
    let mut looked: HashSet<u32> = HashSet::new();
    let mut named: Vec<String> = names.into_iter().collect();
    while !pending.is_empty() || !named.is_empty() {
        for name in std::mem::take(&mut named) {
            if let Some(master) = called.find(&name)
                && wanted.insert(master.id)
            {
                pending.push(master.id);
            }
        }
        for id in std::mem::take(&mut pending) {
            let Some(master) = by_id.get(&id) else { continue };
            if !looked.insert(id) {
                continue;
            }
            if looked.len() > MAX_PATTERNS.saturating_add(shapes.len().min(MAX_COPY_SHAPES)) {
                return Err(Problem::failed("the shapes use more masters through their patterns than a copy follows"));
            }
            let mut inside: BTreeSet<String> = BTreeSet::new();
            sheet_use_names(&master.sheet, &mut inside);
            for shape in master.shapes.iter() {
                each_shape(shape, |s| {
                    sheet_use_names(&s.sheet, &mut inside);
                    Ok(())
                })?;
            }
            named.extend(inside);
        }
    }
    wanted.extend(data_graphic::definition_masters(from, shapes));
    let mut taken: HashSet<u32> = HashSet::new();
    Ok(from.masters.iter().filter(|m| wanted.contains(&m.id) && taken.insert(m.id)).cloned().collect())
}

/// `shape` and its members with the ends in `unglue` made plain points.
fn without_glue(shape: &Arc<Shape>, unglue: &HashMap<u32, (bool, bool)>, depth: usize) -> Arc<Shape> {
    if unglue.is_empty() || depth >= diacraft_doc::MAX_SHAPE_DEPTH {
        return Arc::clone(shape);
    }
    let mut changed: Option<Shape> = None;
    if let Some(ends) = unglue.get(&shape.id) {
        changed.get_or_insert_with(|| (**shape).clone()).sheet = unglued(&shape.sheet, *ends);
    }
    let members: Vec<Arc<Shape>> = shape.children.iter().map(|m| without_glue(m, unglue, depth + 1)).collect();
    if shape.children.iter().zip(&members).any(|(was, now)| !Arc::ptr_eq(was, now)) {
        changed.get_or_insert_with(|| (**shape).clone()).children = ShapeList::from_vec(members);
    }
    changed.map_or_else(|| Arc::clone(shape), Arc::new)
}

/// The page's sheet cut to what the copy needs of it: the cells of its scale and size, and the rows of the layers the shapes are on.
fn page_sheet(sheet: &Sheet, used: &BTreeSet<u32>) -> Result<Arc<Sheet>, Problem> {
    let mut out = Sheet::default();
    for name in PAGE_CELLS {
        if let Some(cell) = sheet.cell(name) {
            out.set_cell(&CellAddr::direct(name), cell.clone())?;
        }
    }
    if !used.is_empty()
        && let Some(section) = sheet.section(&SectionKey::new("Layer", None))
    {
        let mut rows = diacraft_doc::Section::clone(section);
        rows.retain_rows(|row| row.ix.is_some_and(|ix| used.contains(&ix)));
        out.push_section(Arc::new(rows));
    }
    clean::sheet(&Arc::new(out))
}

/// The layers the shapes are on, by the saved text of their lists.
fn layers_used(shapes: &[Arc<Shape>]) -> Result<BTreeSet<u32>, Problem> {
    let mut used = BTreeSet::new();
    let mut budget = layers::MemberBudget::default();
    for shape in shapes {
        each_shape(shape, |s| {
            used.extend(layers::shape_layers_charged(s, &mut budget)?);
            Ok(())
        })?;
    }
    Ok(used)
}

/// The fragment of a copy.
pub(super) fn write(c: &Contents, source: Option<&str>) -> Result<Vec<u8>, Problem> {
    let mut copied: HashSet<u32> = HashSet::new();
    for entry in &c.entries {
        each_shape(&entry.shape, |s| {
            copied.insert(s.id);
            Ok(())
        })?;
    }
    let mut unglue: HashMap<u32, (bool, bool)> = HashMap::new();
    let mut connects: Vec<Connect> = Vec::new();
    for connect in &c.connects {
        if !copied.contains(&connect.from_sheet) {
            continue;
        }
        if copied.contains(&connect.to_sheet) {
            let mut kept = connect.clone();
            kept.ext = Default::default();
            connects.push(kept);
        } else if let Some(end) = end_of(connect.from_cell.as_deref()) {
            let ends = unglue.entry(connect.from_sheet).or_default();
            if end {
                ends.1 = true;
            } else {
                ends.0 = true;
            }
        }
    }
    let originals: Vec<Arc<Shape>> = c.entries.iter().map(|e| Arc::clone(&e.shape)).collect();
    let masters = masters_of(&c.from, &originals)?;
    let identities = Identities::of(&c.from.masters);
    let said: Vec<MasterIdentity> = masters
        .iter()
        .map(|m| {
            let known = c.foreign.as_ref().and_then(|f| f.identity(m.id)).unwrap_or_else(|| identities.within(m));
            MasterIdentity { id: m.id, unique_is_unique: known.unique_is_unique, base_is_unique: known.base_is_unique }
        })
        .collect();
    let shapes = c.entries.iter().map(|e| clean::page_shape(&without_glue(&e.shape, &unglue, 0), 0)).collect::<Result<Vec<_>, _>>()?;
    let masters = masters.iter().map(|m| clean::master(m).map(Arc::new)).collect::<Result<Vec<_>, _>>()?;
    let list = ShapeList::from_vec(shapes);
    let used = used_by(&c.from, &list, &masters).map_err(|why| Problem::failed(format!("the shapes cannot be copied to another drawing: {why}")))?;
    let layers = layers_used(&originals)?;

    let mut document = Document::empty();
    for style in used.styles {
        document.styles.push(style);
    }
    let colours: Vec<ColorEntry> = c.from.colors.iter().filter(|e| used.colours.contains(&e.ix)).cloned().collect();
    document.colors = Arc::new(colours);
    let faces: Vec<FaceName> = c.from.fonts.iter().filter(|f| used.faces.contains(&*f.name_u)).cloned().collect();
    document.fonts = Arc::new(faces);
    document.masters = masters.into_iter().collect();
    let mut page = Page::new(c.page, "Clipboard");
    if let Some(held) = c.from.page(c.page) {
        page.sheet = page_sheet(&held.sheet, &layers)?;
    }
    page.shapes = list;
    page.connects = connects.into_iter().collect();
    document.pages.push(Arc::new(page));
    let bounds = c.bounds;
    let entries = c
        .entries
        .iter()
        .map(|e| {
            let lift = e.lifted_by.map(|map| {
                let (angle, flip_x, flip_y, (dx, dy)) = map.parts();
                Lifted { angle, flip_x, flip_y, dx, dy }
            });
            fragment::Entry { lift, leaves: e.leaves.clone() }
        })
        .collect();
    let made = Fragment { document, bounds: [bounds.x0, bounds.y0, bounds.x1, bounds.y1], entries, masters: said, source: source.map(str::to_owned) };
    fragment::encode(&made).map_err(|why| Problem::failed(why.to_string()))
}

/// The copy a fragment read from another drawing is, from the bytes of the shapes format, within `limits`, and the source it names.
pub(super) fn read(bytes: &[u8], limits: &diacraft_native::Limits) -> Result<(Contents, Option<String>), Problem> {
    let made = fragment::decode(bytes, limits).map_err(|why| Problem::failed(why.to_string()))?;
    let document = made.document;
    let Some(page) = document.pages.iter().next().cloned() else { return Err(Problem::failed("the shapes are damaged: they hold no page")) };
    let mut copied: HashSet<u32> = HashSet::new();
    let (mut count, mut has_pictures) = (0_usize, false);
    let mut entries = Vec::with_capacity(page.shapes.len());
    for (shape, said) in page.shapes.iter().zip(&made.entries) {
        let shape = clean::page_shape(shape, 0)?;
        each_shape(&shape, |s| {
            count = count.saturating_add(1);
            copied.insert(s.id);
            if let Some(media) = s.foreign.as_ref().and_then(|f| f.picture.as_ref()) {
                pictures::refuse_oversize(&media.bytes)?;
                has_pictures = true;
            }
            Ok(())
        })?;
        let lifted_by = said.lift.map(|l| Affine::from_parts(l.angle, l.flip_x, l.flip_y, (l.dx, l.dy)));
        entries.push(Entry { shape, lifted_by, leaves: said.leaves.clone() });
    }
    let mut masters = Vec::with_capacity(document.masters.len());
    for master in document.masters.iter() {
        for shape in master.shapes.iter() {
            each_shape(shape, |s| match s.foreign.as_ref().and_then(|f| f.picture.as_ref()) {
                Some(media) => pictures::refuse_oversize(&media.bytes),
                None => Ok(()),
            })?;
        }
        masters.push(Arc::new(clean::master(master)?));
    }
    let connects = page.connects.iter().filter(|c| copied.contains(&c.from_sheet) && copied.contains(&c.to_sheet)).cloned().collect();
    let [x0, y0, x1, y1] = made.bounds;
    let page_id = page.id;
    let foreign = Foreign::new(&document, made.masters);
    let source = made.source;
    let contents = Contents {
        entries,
        connects,
        masters,
        page: page_id,
        bounds: Rect { x0, y0, x1, y1 },
        shapes: count,
        pictures: has_pictures,
        named: Vec::new(),
        from: Arc::new(document),
        foreign: Some(Arc::new(foreign)),
        taken: None,
        links: Vec::new(),
    };
    Ok((contents, source))
}
