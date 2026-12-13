//! Overlapping shapes: which top-level shapes of a page cover an area together, for the DiaCraft Rule Set's `OverlappingShapes`.
//!
//! **What is paired.** Two shapes overlap when both are top-level, two-dimensional, on the same foreground page, and the areas their filled outlines cover share more than
//! [`MIN_SHARED_AREA`] square inches. A shape's outline is read as the shape operations read it ([`super::shapeops`]: its shown `Geometry` sections through its pose, so a turned or flipped
//! shape is measured where it lies on the page), and the area two outlines share is the path library's (`craft-pathops`). An open path covers no area and so takes no part; a shape's fill being none
//! does not matter. **Never paired:** a one-dimensional shape (a connector, a line), a guide, a deleted-member marker, a shape on layers that are all hidden, a container or list with a shape it
//! contains or has as a member (`CONTAINERMEMBERS`, nested ones too), and a callout with its target. A shape on a locked layer is measured.
//!
//! **What it costs.** The boxes are sorted by their left sides and swept, so two shapes whose boxes share no more than [`MIN_SHARED_AREA`] are never measured; at most [`MAX_PAIRS`] pairs are
//! measured by the path library for a page, and a page that needs more is cut and says so. A pair is not measured again when both its shapes are found already.

use std::collections::HashSet;

use diacraft_calc::{Budget, Evaluation, Expression, Value as Calc};
use diacraft_doc::{Document, Owner, ShapeRef, ShapeType, SheetRef};
use kurbo::{BezPath, Rect, Shape as _};

use super::obstacle::HiddenLayers;
use super::read::Reader;
use super::shapeops;

/// The least area two shapes share to overlap, in square inches (0.01).
pub const MIN_SHARED_AREA: f64 = 0.01;

/// The most pairs of shapes the path library measures for one page.
pub const MAX_PAIRS: usize = 200_000;

/// The shapes of a page that overlap another, and whether the page needed more than the check measures.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// The `ID`s of the shapes that overlap another shape, in the page's drawing order.
    pub shapes: Vec<u32>,
    /// The page held more pairs of shapes than [`MAX_PAIRS`], and the pairs after the last measured were not looked at.
    pub cut: bool,
}

/// One shape that takes part: its `ID`, its path and the box of it.
struct Item {
    id: u32,
    fill: BezPath,
    bounds: Rect,
}

/// A pair of ids in one order, for the set of pairs that are never measured.
fn pair(a: u32, b: u32) -> (u32, u32) {
    (a.min(b), a.max(b))
}

/// What the page check works on: the shapes that take part, and the pairs that are never measured.
struct Prepared {
    items: Vec<Item>,
    never: HashSet<(u32, u32)>,
}

/// Finds the shapes of the page that take part, with their areas (see the module documentation).
fn prepare(doc: &Document, page: u32) -> Option<Prepared> {
    let p = doc.page(page)?;
    let owner = Owner::Page(page);
    let reader = Reader::new(doc);
    let hidden = HiddenLayers::of(doc, owner);
    let mut candidates: Vec<(u32, ShapeRef)> = Vec::new();
    for (i, shape) in p.shapes.iter().enumerate() {
        let Ok(index) = u32::try_from(i) else { break };
        if shape.del || shape.kind == ShapeType::Guide {
            continue;
        }
        let at = ShapeRef::top(owner, index);
        let sheet = SheetRef::Shape(at.clone());
        if reader.is_one_d(&sheet) || hidden.hides(&reader, &sheet, shape) {
            continue;
        }
        candidates.push((shape.id, at));
    }
    let fills = shapeops::fill_areas(doc, &candidates);
    let items: Vec<Item> = candidates
        .iter()
        .zip(fills)
        .filter_map(|((id, _), fill)| {
            let fill = fill?;
            let bounds = fill.bounding_box();
            (bounds.x0.is_finite() && bounds.x1.is_finite() && bounds.y0.is_finite() && bounds.y1.is_finite()).then_some(Item {
                id: *id,
                fill,
                bounds,
            })
        })
        .collect();
    let never = never_paired(doc, &candidates);
    Some(Prepared { items, never })
}

/// Whether the boxes of two shapes share more than [`MIN_SHARED_AREA`]: the least a pair needs to be measured at all.
fn boxes_share(a: &Item, b: &Item) -> bool {
    let (w, h) = (a.bounds.x1.min(b.bounds.x1) - a.bounds.x0.max(b.bounds.x0), a.bounds.y1.min(b.bounds.y1) - a.bounds.y0.max(b.bounds.y0));
    w > 0.0 && h > 0.0 && w * h > MIN_SHARED_AREA
}

/// The shapes of the page `page` that overlap another shape.
pub fn overlapping(doc: &Document, page: u32) -> Found {
    let Some(Prepared { items, never }) = prepare(doc, page) else { return Found::default() };
    if items.len() < 2 {
        return Found::default();
    }
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|a, b| {
        let (x, y) = (items.get(*a).map_or(0.0, |i| i.bounds.x0), items.get(*b).map_or(0.0, |i| i.bounds.x0));
        x.total_cmp(&y)
    });
    let mut flagged: HashSet<u32> = HashSet::new();
    let (mut pairs, mut cut) = (0_usize, false);
    'sweep: for (place, a) in order.iter().enumerate() {
        let Some(first) = items.get(*a) else { continue };
        for b in order.iter().skip(place + 1) {
            let Some(second) = items.get(*b) else { continue };
            // Sorted by the left side: every shape after this one starts at or past the right side of the first, so none shares an area with it.
            if second.bounds.x0 >= first.bounds.x1 {
                break;
            }
            if (flagged.contains(&first.id) && flagged.contains(&second.id))
                || !boxes_share(first, second)
                || never.contains(&pair(first.id, second.id))
            {
                continue;
            }
            if pairs >= MAX_PAIRS {
                cut = true;
                break 'sweep;
            }
            pairs += 1;
            if shapeops::shared_area(&first.fill, &second.fill).is_some_and(|area| area > MIN_SHARED_AREA) {
                flagged.insert(first.id);
                flagged.insert(second.id);
            }
        }
    }
    let shapes = items.iter().map(|i| i.id).filter(|id| flagged.contains(id)).collect();
    Found { shapes, cut }
}

/// The shapes of the page `page` that overlap the shape `id`, in the page's drawing order: what Select Both selects with it.
pub fn overlapping_with(doc: &Document, page: u32, id: u32) -> Vec<u32> {
    let Some(Prepared { items, never }) = prepare(doc, page) else { return Vec::new() };
    let Some(mine) = items.iter().find(|i| i.id == id) else { return Vec::new() };
    items
        .iter()
        .filter(|other| other.id != id && boxes_share(mine, other) && !never.contains(&pair(mine.id, other.id)))
        .filter(|other| shapeops::shared_area(&mine.fill, &other.fill).is_some_and(|area| area > MIN_SHARED_AREA))
        .map(|other| other.id)
        .collect()
}

/// The pairs that are never measured: each container or list with the shapes it holds (nested ones too), and each shape with its callouts.
fn never_paired(doc: &Document, candidates: &[(u32, ShapeRef)]) -> HashSet<(u32, u32)> {
    let mut never = HashSet::new();
    let mut ev = Evaluation::new(doc, Budget::default());
    let (members, callouts) = (Expression::parse("CONTAINERMEMBERS()"), Expression::parse("CALLOUTS()"));
    for (id, at) in candidates {
        let sheet = SheetRef::Shape(at.clone());
        for expression in [&members, &callouts] {
            if let Calc::Set(set) = ev.evaluate(&sheet, expression) {
                for other in set.iter() {
                    if let SheetRef::Shape(o) = other
                        && let Some(shape) = doc.shape(o)
                    {
                        never.insert(pair(*id, shape.id));
                    }
                }
            }
        }
        if ev.exhausted() {
            break;
        }
    }
    never
}
