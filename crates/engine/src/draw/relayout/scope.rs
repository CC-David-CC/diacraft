//! The shapes a layout, an auto-space or a move off the page breaks works on, read from a page with every count checked before anything is made of it.
//!
//! **What is in the scope** (ours: only "the selected part of the diagram, or the whole page when nothing is selected"):
//!
//! * **a shape** is a shape at the top of the page's list that is not a guide and not one-dimensional. A group is one shape. A shape named that is inside a group is
//!   not (the group is the shape that moves), and is counted in [`Scope::inside_groups`] so that the answer can say it;
//! * **a connector** is a one-dimensional shape at the top of the page that a `Connect` row glues an end of. One whose ends are both glued to shapes of the scope
//!   (or to a shape inside one) joins them in the graph. On a page, every connector of the page is routed again; on a selection, the connectors glued to the shapes
//!   selected are;
//! * **left where they are**: a shape on a locked layer (the rule, applied to the shapes a layout does not name: the layers' Lock "stops shapes on the
//!   layer from being selected, moved or edited"), and a shape that **moves with another** of the scope (a member of a container and a callout tied to a shape: the
//!   shape they follow is the one laid out, and they go along, `callouts::followers`; a data graphic follows the shape it shows by its own place formulas).
//!   None of these is in the graph, and the locked ones are listed in the answer;
//! * **Auto Space** ([`read_autospace`]): with nothing selected it keeps only the shapes that a connector joins to another shape (the owner's ruling of 2026-11-29 on Q10), so a
//!   page of loose shapes has none. A selection that holds a joined shape is read as **the chains of its joined shapes**: those shapes and every shape joined to them through
//!   connectors, directly or through other shapes, selected or not, and the loose shapes selected with them are left out ((ii), the owner's ruling of 2026-11-29 on Q30). A
//!   selection that holds no joined shape is read as it is named (iii). Auto Space measures each shape **together with its data graphic** (the owner's
//!   ruling of 2026-11-29 on Q14, [`Piece::extent`]), and says how the gaps close ([`Closing`]). Re-Layout Page and Move off Page Breaks read the whole page and each shape's own box as before;
//! * **Rotate Diagram** ([`read_diagram`]) reads the shapes of the page that a connector joins to another shape, selected or not, and the links between them from the begin of each
//!   connector to its end (`turn.rs`).
//!
//! **What it costs.** One pass over the page's top list (at most [`MAX_PAGE_SHAPES`] shapes) and one over its `Connect` rows (at most [`MAX_GLUE_ROWS`]), one walk of the
//! page for the shapes it must find by `ID` (a selection, the connectors of a selection, the shapes inside groups that a connector is glued to), and the callouts'
//! and containers' one walk. Auto Space on a selection reads the page's top list once more, for the connectors that join the chains, and walks the chains once (each joined pair
//! once). Rotate Diagram reads it twice more at most: for the links, and, where a selection turns, for the shapes that stay ([`staying_boxes`]). A page over a count is **refused in
//! words** before any list of it is made.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, Shape, ShapeRef, ShapeType, SheetRef};

use super::super::callouts;
use super::super::data_graphic;
use super::super::layers;
use super::super::read::Reader;
use super::super::route::P;
use super::super::scan;
use super::super::{MAX_ROUTED_PER_EDIT, Problem};

/// The most shapes a layout lays out at once.
pub const MAX_NODES: usize = 20_000;

/// The most connectors a layout routes again: what one edit routes (`MAX_ROUTED_PER_EDIT`).
pub const MAX_CONNECTORS: usize = MAX_ROUTED_PER_EDIT;

/// The most shapes at the top of a page that are read to find the shapes, the connectors and the rest of it.
pub const MAX_PAGE_SHAPES: usize = 60_000;

/// The most `Connect` rows of a page that are read for the ends of its connectors.
pub const MAX_GLUE_ROWS: usize = 100_000;

/// The most shapes named in the answer as left where they are.
pub const MAX_LISTED: usize = 64;

/// A shape of the scope: where it is and how large, on the page, in drawing units.
#[derive(Clone, Debug)]
pub(super) struct Piece {
    pub id: u32,
    pub at: ShapeRef,
    /// The middle of the box that holds the shape's four corners, and the size of that box.
    pub centre: P,
    pub size: P,
    /// The box of the shape joined with the box of its data graphic, as `(x0, y0, x1, y1)`, where Auto Space reads it and the shape has one; `None` otherwise.
    pub with_graphic: Option<(f64, f64, f64, f64)>,
}

impl Piece {
    /// The box as `(x0, y0, x1, y1)`.
    pub(super) fn bounds(&self) -> (f64, f64, f64, f64) {
        (self.centre.0 - self.size.0 / 2.0, self.centre.1 - self.size.1 / 2.0, self.centre.0 + self.size.0 / 2.0, self.centre.1 + self.size.1 / 2.0)
    }

    /// The box Auto Space keeps its gaps from: the shape's own box joined with its data graphic's, or its own box when it has none.
    pub(super) fn extent(&self) -> (f64, f64, f64, f64) {
        self.with_graphic.unwrap_or_else(|| self.bounds())
    }
}

/// A connector, and the shapes of the scope its two ends are glued to (the begin, then the end).
#[derive(Clone, Debug)]
pub(super) struct Wire {
    pub id: u32,
    pub ends: [Option<usize>; 2],
    /// The `ID`s of the shapes the two ends are glued to, as the `Connect` rows name them (a shape inside a group is not its group).
    pub raw: [Option<u32>; 2],
}

/// What a layout works on.
#[derive(Debug, Default)]
pub(super) struct Scope {
    /// The shapes laid out, in document order.
    pub nodes: Vec<Piece>,
    /// The connectors that join shapes of the scope or are glued to one: routed again after the shapes move.
    pub wires: Vec<Wire>,
    /// The shapes on a locked layer that are left where they are (the first [`MAX_LISTED`]).
    pub locked: Vec<u32>,
    /// How many shapes named are inside a group and so are left to it.
    pub inside_groups: usize,
    /// How many shapes move along with another of the scope and so are not laid out themselves.
    pub followers: usize,
}

/// How Auto Space closes the gaps between the groups of its scope (the owner's ruling of 2026-11-29 on Q30). The first group stays in every case.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Closing {
    /// (i) Nothing selected: a gap of at most [`LINE`](super::spacing::LINE) times the spacing closes, the boundary included, and a wider gap is kept.
    UpToLine,
    /// (ii) A selection that holds a joined shape: a group that holds one of these shapes (the shapes selected) closes, however wide its gap, and any other keeps its gap.
    Around(HashSet<u32>),
    /// (iii) A selection that holds no joined shape: every gap closes.
    Every,
}

/// The shapes a scope is read from: those at the top of the page that were named (or the whole top list), how many named are inside a group, and whether they are the whole page.
struct Tops {
    list: Vec<(u32, ShapeRef)>,
    inside_groups: usize,
    whole_page: bool,
}

/// Which of the shapes read a scope keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Keep {
    /// Every one.
    All,
    /// Only the shapes a connector joins to another shape ([`joined`]).
    Joined,
}

/// Reads the scope: the shapes `ids` of page `page`, or every shape of the page when `ids` is `None`.
pub(super) fn read(doc: &Document, page: u32, ids: Option<&[u32]>) -> Result<Scope, Problem> {
    check_glue_rows(doc, page)?;
    let (list, inside_groups) = match ids {
        None => (top_of_page(doc, page)?, 0),
        Some(ids) => named_tops(doc, page, ids)?,
    };
    let ends = glue_ends(doc, page);
    read_with(doc, page, &ends, Tops { list, inside_groups, whole_page: ids.is_none() }, Keep::All, false)
}

/// Reads the scope of Auto Space and how its gaps close (the owner's ruling of 2026-11-29 on Q30):
///
/// * `ids` `None`: only the shapes of the page that a connector **joins to another shape** ([`joined`]), so a page of loose shapes gives an empty scope, which moves
///   nothing; the gaps close up to the line ([`Closing::UpToLine`], (i));
/// * a selection that holds a shape joined to another: **the chains** of its joined shapes ([`chains`]), every shape joined to them through connectors, directly or through other
///   shapes, selected or not; the loose shapes selected with them are left where they are; a group that holds a selected shape closes ([`Closing::Around`], (ii));
/// * a selection that holds no joined shape: the shapes as they are named, connected or not; every gap closes ([`Closing::Every`], (iii)).
///
/// Each shape that has a data graphic is measured **together with it** ([`join_graphics`]). A shape named that is inside a group is left to it and counted, in every case.
pub(super) fn read_autospace(doc: &Document, page: u32, ids: Option<&[u32]>) -> Result<(Scope, Closing), Problem> {
    check_glue_rows(doc, page)?;
    let ends = glue_ends(doc, page);
    let Some(ids) = ids else {
        let tops = Tops { list: top_of_page(doc, page)?, inside_groups: 0, whole_page: true };
        let scope = read_with(doc, page, &ends, tops, Keep::Joined, true)?;
        return Ok((scope, Closing::UpToLine));
    };
    let (tops, inside_groups) = named_tops(doc, page, ids)?;
    let (page_tops, page_wires) = tops_and_wires(doc, page, &ends)?;
    let pairs = join_pairs(doc, page, &page_wires, &ends)?;
    let named: HashSet<u32> = tops.iter().map(|(id, _)| *id).collect();
    let chained = chains(&pairs, &named);
    if chained.is_empty() {
        let scope = read_with(doc, page, &ends, Tops { list: tops, inside_groups, whole_page: false }, Keep::All, true)?;
        return Ok((scope, Closing::Every));
    }
    let list: Vec<(u32, ShapeRef)> = page_tops.into_iter().filter(|(id, _)| chained.contains(id)).collect();
    let scope = read_with(doc, page, &ends, Tops { list, inside_groups, whole_page: false }, Keep::All, true)?;
    Ok((scope, Closing::Around(named)))
}

/// What Rotate Diagram reads of a page ([`read_diagram`]).
#[derive(Debug)]
pub(super) struct Diagram {
    /// The shapes of the page that a connector joins to another shape, as a layout reads them.
    pub scope: Scope,
    /// `(from, to)`, places in `scope.nodes`: one for each connector that joins two of them, from the shape its begin is glued to, to the one at its end.
    pub links: Vec<(usize, usize)>,
    /// The shapes named that are at the top of the page; `None` when none was named, and every joined set turns.
    pub selected: Option<HashSet<u32>>,
}

/// Reads what Rotate Diagram turns on page `page`: the joined shapes of the whole page, whether shapes are named or not, since a shape named turns
/// about one that may not be, and the shapes below it go along. A shape named that is inside a group is left to it and counted.
pub(super) fn read_diagram(doc: &Document, page: u32, ids: Option<&[u32]>) -> Result<Diagram, Problem> {
    check_glue_rows(doc, page)?;
    let ends = glue_ends(doc, page);
    let (selected, inside_groups) = match ids {
        None => (None, 0),
        Some(ids) => {
            let (tops, inside) = named_tops(doc, page, ids)?;
            (Some(tops.into_iter().map(|(id, _)| id).collect()), inside)
        }
    };
    let (page_tops, page_wires) = tops_and_wires(doc, page, &ends)?;
    let pairs = join_pairs(doc, page, &page_wires, &ends)?;
    let tops = Tops { list: page_tops, inside_groups, whole_page: true };
    let scope = read_with(doc, page, &ends, tops, Keep::Joined, false)?;
    let index: HashMap<u32, usize> = scope.nodes.iter().enumerate().map(|(i, n)| (n.id, i)).collect();
    let links = pairs.iter().filter_map(|(from, to)| Some((*index.get(from)?, *index.get(to)?))).collect();
    Ok(Diagram { scope, links, selected })
}

/// The boxes of the shapes at the top of the page that stay where they are while the shapes `going` move: every shape a layout could place (no connector, line, guide or data
/// graphic), but those of `going` and those that go along with one of them (a callout, a container's member).
pub(super) fn staying_boxes(doc: &Document, page: u32, going: &HashSet<u32>) -> Result<Vec<(f64, f64, f64, f64)>, Problem> {
    let ends = glue_ends(doc, page);
    let (candidates, _) = classify(doc, top_of_page(doc, page)?, &ends, &|_| false)?;
    let mut gone = going.clone();
    for piece in candidates.iter().filter(|c| going.contains(&c.id)) {
        if let Some(shape) = doc.shape(&piece.at) {
            gone.extend(callouts::follow_of(doc, page, shape)?);
        }
    }
    Ok(candidates.iter().filter(|c| !gone.contains(&c.id)).map(Piece::bounds).collect())
}

/// Refuses in words a page with more `Connect` rows than a layout reads, before any list of it is made.
fn check_glue_rows(doc: &Document, page: u32) -> Result<(), Problem> {
    let p = doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if p.connects.len() > MAX_GLUE_ROWS {
        return Err(Problem::failed(format!(
            "the page has {} glued ends, more than the {MAX_GLUE_ROWS} a layout reads: lay out part of the diagram",
            p.connects.len()
        )));
    }
    Ok(())
}

/// The scope of the shapes `tops`, keeping those `keep` says, and joining each shape's data graphic to its box when `with_graphics` is set. A locked shape is listed only when it is
/// kept, and a shape that follows another (a container's member, a callout) goes with it and is not spaced on its own, kept or not. The connectors routed again are every one of the
/// page when the tops are the whole page, else those with an end at a shape of the scope.
fn read_with(
    doc: &Document,
    page: u32,
    ends: &HashMap<u32, [Option<u32>; 2]>,
    tops: Tops,
    keep: Keep,
    with_graphics: bool,
) -> Result<Scope, Problem> {
    let mut scope = Scope { inside_groups: tops.inside_groups, ..Scope::default() };
    // The shapes kept are known before the others are told apart, so that only they count against the most a layout places.
    let joined = if keep == Keep::Joined { Some(joined(doc, page, &wires_among(doc, &tops.list, ends), ends)?) } else { None };
    let kept = |id: u32| joined.as_ref().is_none_or(|j| j.contains(&id));
    let (candidates, wires) = classify(doc, tops.list, ends, &kept)?;
    let standing = layers::page_standing(doc, page)?;
    let (unlocked, locked): (Vec<Piece>, Vec<Piece>) = candidates.into_iter().partition(|c| !standing.get(&c.id).is_some_and(|s| s.locked));
    scope.locked = locked.iter().filter(|c| kept(c.id)).take(MAX_LISTED).map(|c| c.id).collect();
    scope.nodes = without_followers(doc, page, unlocked, &mut scope.followers)?.into_iter().filter(|n| kept(n.id)).collect();
    if with_graphics {
        join_graphics(doc, page, &mut scope.nodes)?;
    }
    scope.wires = wires_of(doc, page, tops.whole_page, &scope.nodes, ends, wires)?;
    if scope.wires.len() > MAX_CONNECTORS {
        return Err(too_many_connectors());
    }
    Ok(scope)
}

/// What [`classify`] found: the shapes to lay out, with their boxes, and the connectors with their places.
type Classified = (Vec<Piece>, Vec<(u32, ShapeRef)>);

/// What [`tops_and_wires`] found: every shape at the top of the page, and the connectors among them.
type TopsAndWires = (Vec<(u32, ShapeRef)>, Vec<(u32, ShapeRef)>);

/// The shapes of `tops` told apart: those that can be laid out, with their boxes, and the connectors (one-dimensional shapes with a glued end). A guide is neither, and
/// neither is a data graphic (it follows its shape by its formulas). **The counts are checked as each is found**: of the shapes that can be laid out, only those `kept` says count
/// against [`MAX_NODES`], so a page of too many is refused as soon as the kept ones pass it; the list holds at most the shapes of the page ([`MAX_PAGE_SHAPES`]).
fn classify(
    doc: &Document,
    tops: Vec<(u32, ShapeRef)>,
    ends: &HashMap<u32, [Option<u32>; 2]>,
    kept: &dyn Fn(u32) -> bool,
) -> Result<Classified, Problem> {
    let reader = Reader::new(doc);
    let mut candidates: Vec<Piece> = Vec::new();
    let mut counted = 0_usize;
    let mut wires: Vec<(u32, ShapeRef)> = Vec::new();
    for (id, at) in tops {
        let Some(shape) = doc.shape(&at) else { continue };
        if shape.kind == ShapeType::Guide {
            continue;
        }
        // A data graphic is no shape of the scope: it follows the shape it shows by its own place formulas, and those are left untouched.
        if data_graphic::is_graphic(shape) {
            continue;
        }
        if reader.is_one_d(&SheetRef::Shape(at.clone())) {
            if ends.contains_key(&id) {
                wires.push((id, at));
                if wires.len() > MAX_CONNECTORS {
                    return Err(too_many_connectors());
                }
            }
            continue;
        }
        if let Some(piece) = piece_of(&reader, id, at) {
            candidates.push(piece);
            if kept(id) {
                counted += 1;
                if counted > MAX_NODES {
                    return Err(too_many_shapes());
                }
            }
        }
    }
    Ok((candidates, wires))
}

/// The refusal of a page with more shapes to lay out than a layout places.
fn too_many_shapes() -> Problem {
    Problem::failed(format!("the page has more than {MAX_NODES} shapes to lay out, the most a layout places at once: select part of the diagram"))
}

/// The refusal of a page with more connectors to route again than one step routes.
fn too_many_connectors() -> Problem {
    Problem::failed(format!(
        "the page has more than {MAX_CONNECTORS} connectors to route again, the most one step routes: select part of the diagram"
    ))
}

/// Every shape at the top of the page, with its place: refused in words past [`MAX_PAGE_SHAPES`].
fn top_of_page(doc: &Document, page: u32) -> Result<Vec<(u32, ShapeRef)>, Problem> {
    let p = doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if p.shapes.len() > MAX_PAGE_SHAPES {
        return Err(Problem::failed(format!(
            "the page has {} shapes at its top, more than the {MAX_PAGE_SHAPES} a layout reads: select part of the diagram",
            p.shapes.len()
        )));
    }
    Ok(p.shapes
        .iter()
        .enumerate()
        .map(|(i, s)| (s.id, ShapeRef { owner: Owner::Page(page), path: vec![u32::try_from(i).unwrap_or(u32::MAX)] }))
        .collect())
}

/// The shapes named that are at the top of the page, and how many named are inside a group.
fn named_tops(doc: &Document, page: u32, ids: &[u32]) -> Result<(Vec<(u32, ShapeRef)>, usize), Problem> {
    let (_, found) = scan::named(doc, page, ids)?;
    let inside = found.iter().filter(|(_, at)| at.path.len() != 1).count();
    Ok((found.into_iter().filter(|(_, at)| at.path.len() == 1).collect(), inside))
}

/// The shapes each connector is glued to, by the connector's `ID`: one pass over the `Connect` rows. A row names the end's x cell (`BeginX`, `EndX`).
pub(super) fn glue_ends(doc: &Document, page: u32) -> HashMap<u32, [Option<u32>; 2]> {
    let mut ends: HashMap<u32, [Option<u32>; 2]> = HashMap::new();
    let Some(p) = doc.page(page) else { return ends };
    for c in p.connects.iter() {
        let which = match c.from_cell.as_deref() {
            Some("BeginX") => 0,
            Some("EndX") => 1,
            _ => continue,
        };
        let entry = ends.entry(c.from_sheet).or_insert([None, None]);
        if let Some(slot) = entry.get_mut(which) {
            *slot = Some(c.to_sheet);
        }
    }
    ends
}

/// The shapes at the top of the page that a connector **joins to another shape** (the scope with nothing selected): those of [`join_pairs`].
fn joined(doc: &Document, page: u32, wires: &[(u32, ShapeRef)], ends: &HashMap<u32, [Option<u32>; 2]>) -> Result<HashSet<u32>, Problem> {
    Ok(join_pairs(doc, page, wires, ends)?.into_iter().flat_map(|(a, b)| [a, b]).collect())
}

/// The pairs of shapes at the top of the page that a connector joins, each pair once per connector. For each connector of `wires` (one-dimensional, at the top of the page, with an end
/// glued: [`classify`]'s or [`tops_and_wires`]'), `ends` names what its two ends are glued to, and each is taken as the top shape that holds it (the shape itself, or the group it is
/// inside). A connector whose two ends are glued to two different top shapes joins them. One with an end free, or with both ends on one shape or inside one group, joins none. The
/// ends inside groups are found with one walk of the page, which stops at the last of them; there is at most one pair a connector, and the connectors come from the page's capped lists.
fn join_pairs(doc: &Document, page: u32, wires: &[(u32, ShapeRef)], ends: &HashMap<u32, [Option<u32>; 2]>) -> Result<Vec<(u32, u32)>, Problem> {
    let Some(p) = doc.page(page) else { return Ok(Vec::new()) };
    let top_ids: Vec<u32> = p.shapes.iter().map(|s| s.id).collect();
    let tops: HashSet<u32> = top_ids.iter().copied().collect();
    let pairs: Vec<(u32, u32)> = wires
        .iter()
        .filter_map(|(id, _)| match ends.get(id) {
            Some([Some(a), Some(b)]) => Some((*a, *b)),
            _ => None,
        })
        .collect();
    let inside: HashSet<u32> = pairs.iter().flat_map(|(a, b)| [*a, *b]).filter(|t| !tops.contains(t)).collect();
    let found = scan::find_named(doc, page, &inside)?;
    let top_of = |target: u32| -> Option<u32> {
        if tops.contains(&target) {
            return Some(target);
        }
        let first = found.get(&target)?.path.first()?;
        top_ids.get(usize::try_from(*first).ok()?).copied()
    };
    Ok(pairs
        .into_iter()
        .filter_map(|(a, b)| match (top_of(a), top_of(b)) {
            (Some(a), Some(b)) if a != b => Some((a, b)),
            _ => None,
        })
        .collect())
}

/// The connectors among `tops`: one-dimensional, not a guide, with an end that a `Connect` row glues.
fn wires_among(doc: &Document, tops: &[(u32, ShapeRef)], ends: &HashMap<u32, [Option<u32>; 2]>) -> Vec<(u32, ShapeRef)> {
    let reader = Reader::new(doc);
    tops.iter()
        .filter(|(id, at)| {
            ends.contains_key(id)
                && doc.shape(at).is_some_and(|shape| shape.kind != ShapeType::Guide)
                && reader.is_one_d(&SheetRef::Shape((*at).clone()))
        })
        .cloned()
        .collect()
}

/// Every shape at the top of the page with its place, and the connectors among them (one-dimensional, not a guide, with an end that a `Connect` row glues): what Auto Space on a
/// selection reads to find the chains of the shapes selected. One pass over the page's top list (refused in words past [`MAX_PAGE_SHAPES`]); the connectors are at most the page's
/// glued ends, which [`check_glue_rows`] caps.
fn tops_and_wires(doc: &Document, page: u32, ends: &HashMap<u32, [Option<u32>; 2]>) -> Result<TopsAndWires, Problem> {
    let tops = top_of_page(doc, page)?;
    let wires = wires_among(doc, &tops, ends);
    Ok((tops, wires))
}

/// The chains of the shapes `named`: each shape of `named` that a pair of `pairs` joins, and every shape joined to it through the pairs, directly or through other shapes. Empty when no
/// shape of `named` is joined. Each pair is gone through once from each end, so the walk is bounded by twice the pairs.
fn chains(pairs: &[(u32, u32)], named: &HashSet<u32>) -> HashSet<u32> {
    let mut next: HashMap<u32, Vec<u32>> = HashMap::new();
    for &(a, b) in pairs {
        next.entry(a).or_default().push(b);
        next.entry(b).or_default().push(a);
    }
    let mut seen: HashSet<u32> = HashSet::new();
    let mut todo: Vec<u32> = named.iter().copied().filter(|id| next.contains_key(id)).collect();
    while let Some(id) = todo.pop() {
        if !seen.insert(id) {
            continue;
        }
        if let Some(others) = next.get(&id) {
            todo.extend(others.iter().copied().filter(|o| !seen.contains(o)));
        }
    }
    seen
}

/// The box that holds a shape's four corners on the page, as its lowest and its highest corner; `None` for a shape whose corners are not numbers.
fn box_of(reader: &Reader<'_>, at: &ShapeRef) -> Option<(P, P)> {
    let corners = reader.corners(at);
    if corners.is_empty() || corners.iter().any(|(x, y)| !(x.is_finite() && y.is_finite())) {
        return None;
    }
    let (mut lo, mut hi) = ((f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY));
    for (x, y) in corners {
        lo = (lo.0.min(x), lo.1.min(y));
        hi = (hi.0.max(x), hi.1.max(y));
    }
    Some((lo, hi))
}

/// The shape as the layout sees it: the box that holds its four corners.
fn piece_of(reader: &Reader<'_>, id: u32, at: ShapeRef) -> Option<Piece> {
    let (lo, hi) = box_of(reader, &at)?;
    Some(Piece { id, at, centre: ((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0), size: (hi.0 - lo.0, hi.1 - lo.1), with_graphic: None })
}

/// Joins to the box of each shape of `nodes` the box of its data graphic (the owner's ruling of 2026-11-29 on Q14), into [`Piece::with_graphic`]. A design graphic is a
/// group at the top of the page that says it is one (`data_graphic::is_graphic`), tied to the shape its `User.DiaCraftDataHost` names; a graphic of a shape inside
/// a group gives its box to that group. A data graphic of a definition is the members its shape holds, which give their boxes to the shape at the top of the page that
/// holds them. The graphic stays out of the scope and follows its shape by its own formulas: only the box measured grows. A graphic whose box is not a number, or that names no shape
/// of the scope, is left out. **What it costs**: one walk of the page.
fn join_graphics(doc: &Document, page: u32, nodes: &mut [Piece]) -> Result<(), Problem> {
    let Some(p) = doc.page(page) else { return Ok(()) };
    if nodes.is_empty() {
        return Ok(());
    }
    let reader = Reader::new(doc);
    let mut shown: Vec<(u32, (P, P))> = member_boxes(doc, page, &reader);
    for (i, shape) in p.shapes.iter().enumerate() {
        if !data_graphic::is_graphic(shape) {
            continue;
        }
        let Some(host) = data_graphic::host_of(shape) else { continue };
        let at = ShapeRef { owner: Owner::Page(page), path: vec![u32::try_from(i).unwrap_or(u32::MAX)] };
        if let Some(b) = box_of(&reader, &at) {
            shown.push((host, b));
        }
    }
    if shown.is_empty() {
        return Ok(());
    }
    let index: HashMap<u32, usize> = nodes.iter().enumerate().map(|(i, n)| (n.id, i)).collect();
    let top_ids: Vec<u32> = p.shapes.iter().map(|s| s.id).collect();
    let tops: HashSet<u32> = top_ids.iter().copied().collect();
    let inside: HashSet<u32> = shown.iter().map(|(host, _)| *host).filter(|host| !tops.contains(host)).collect();
    let found = scan::find_named(doc, page, &inside)?;
    let top_of = |host: u32| -> Option<u32> {
        if tops.contains(&host) {
            return Some(host);
        }
        let first = found.get(&host)?.path.first()?;
        top_ids.get(usize::try_from(*first).ok()?).copied()
    };
    for (host, (lo, hi)) in shown {
        let Some(piece) = top_of(host).and_then(|top| index.get(&top)).and_then(|i| nodes.get_mut(*i)) else { continue };
        let (x0, y0, x1, y1) = piece.extent();
        piece.with_graphic = Some((x0.min(lo.0), y0.min(lo.1), x1.max(hi.0), y1.max(hi.1)));
    }
    Ok(())
}

/// The box of each member of a data graphic of a definition on the page, with the `ID` of the shape at the top of the page that holds it. One walk of the page, no further than
/// [`MAX_SHAPES_PER_PAGE`] shapes.
fn member_boxes(doc: &Document, page: u32, reader: &Reader<'_>) -> Vec<(u32, (P, P))> {
    let Some(p) = doc.page(page) else { return Vec::new() };
    let mut found = Vec::new();
    // The shapes still to look at: each with the `ID` of its top shape, and its path.
    let mut stack: Vec<(u32, Vec<u32>, &Shape)> =
        p.shapes.iter().enumerate().map(|(i, s)| (s.id, vec![u32::try_from(i).unwrap_or(u32::MAX)], &**s)).collect();
    let mut visits = 0_usize;
    while let Some((top, path, shape)) = stack.pop() {
        visits += 1;
        if visits > MAX_SHAPES_PER_PAGE {
            break;
        }
        if data_graphic::is_member(doc, shape) {
            if let Some(b) = box_of(reader, &ShapeRef { owner: Owner::Page(page), path }) {
                found.push((top, b));
            }
            continue;
        }
        if path.len() < MAX_SHAPE_DEPTH {
            stack.extend(shape.children.iter().enumerate().map(|(i, c)| {
                let mut below = path.clone();
                below.push(u32::try_from(i).unwrap_or(u32::MAX));
                (top, below, &**c)
            }));
        }
    }
    found
}

/// The shapes that do not move along with another of them: each shape says which shapes go with it (`callouts::follow_of`: its callouts, and its members if it is a container, and its list's items tied
/// both ways), and what those name that is also a shape of the list is dropped from it. `followers` counts them. A walk of the page is not made.
fn without_followers(doc: &Document, page: u32, nodes: Vec<Piece>, followers: &mut usize) -> Result<Vec<Piece>, Problem> {
    let mut follow: HashSet<u32> = HashSet::new();
    for node in &nodes {
        if let Some(shape) = doc.shape(&node.at) {
            follow.extend(callouts::follow_of(doc, page, shape)?.into_iter().filter(|id| *id != node.id));
        }
    }
    if follow.is_empty() {
        return Ok(nodes);
    }
    let (kept, gone): (Vec<Piece>, Vec<Piece>) = nodes.into_iter().partition(|n| !follow.contains(&n.id));
    *followers = gone.len();
    Ok(kept)
}

/// The connectors of the scope, with the index of the shape each end is glued to (or of the group that holds it). On a page it is every connector of the top of the page; on
/// a selection, those with an end at a shape of the scope, which are found with one walk of the page.
fn wires_of(
    doc: &Document,
    page: u32,
    whole_page: bool,
    nodes: &[Piece],
    ends: &HashMap<u32, [Option<u32>; 2]>,
    on_top: Vec<(u32, ShapeRef)>,
) -> Result<Vec<Wire>, Problem> {
    let index: HashMap<u32, usize> = nodes.iter().enumerate().map(|(i, n)| (n.id, i)).collect();
    let inside = inside_groups(doc, page, nodes, ends, &index)?;
    let to_index = |target: u32| index.get(&target).or_else(|| inside.get(&target)).copied();
    let mut wires: Vec<Wire> = Vec::new();
    let mut seen: HashSet<u32> = HashSet::new();
    let mut take = |id: u32, wire_ends: [Option<u32>; 2]| {
        if seen.insert(id) {
            wires.push(Wire { id, ends: [wire_ends[0].and_then(to_index), wire_ends[1].and_then(to_index)], raw: wire_ends });
        }
    };
    if whole_page {
        for (id, _) in &on_top {
            take(*id, ends.get(id).copied().unwrap_or([None, None]));
        }
    } else {
        // A selection: every connector with an end at a shape of the scope, wherever it is in the page's list.
        let mut found: Vec<(u32, [Option<u32>; 2])> = ends.iter().map(|(id, e)| (*id, *e)).collect();
        found.sort_unstable_by_key(|(id, _)| *id);
        for (id, e) in found {
            if e.iter().flatten().any(|t| to_index(*t).is_some()) {
                take(id, e);
            }
        }
    }
    Ok(wires)
}

/// The shapes inside groups that connectors of `ends` are glued to, and the index (in `nodes`) of the group that holds each: found with one walk of the page, for the
/// targets that are not shapes of the scope themselves. A target inside a shape of the scope is carried by it.
fn inside_groups(
    doc: &Document,
    page: u32,
    nodes: &[Piece],
    ends: &HashMap<u32, [Option<u32>; 2]>,
    index: &HashMap<u32, usize>,
) -> Result<HashMap<u32, usize>, Problem> {
    let groups: HashMap<u32, usize> =
        nodes.iter().enumerate().filter(|(_, n)| doc.shape(&n.at).is_some_and(|s| !s.children.is_empty())).map(|(i, n)| (n.id, i)).collect();
    if groups.is_empty() {
        return Ok(HashMap::new());
    }
    let unknown: HashSet<u32> = ends.values().flatten().flatten().copied().filter(|t| !index.contains_key(t)).collect();
    if unknown.is_empty() {
        return Ok(HashMap::new());
    }
    let found = scan::scan(doc, page, &unknown)?.found;
    let top_ids: Vec<Option<u32>> = doc.page(page).map(|p| p.shapes.iter().map(|s| Some(s.id)).collect()).unwrap_or_default();
    let mut out = HashMap::new();
    for (target, at) in found {
        let Some(top) = at.path.first().and_then(|i| top_ids.get(usize::try_from(*i).ok()?)).copied().flatten() else { continue };
        if let Some(&node) = groups.get(&top) {
            out.insert(target, node);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn set(ids: &[u32]) -> HashSet<u32> {
        ids.iter().copied().collect()
    }

    #[test]
    fn the_chains_of_a_selection_are_every_shape_joined_to_it_directly_or_through_others() {
        // 1-2-3 and 4-5 are two chains, 6 is joined to nothing; 3 is joined to 1 too, so the walk meets a shape it has seen.
        let pairs = [(1, 2), (2, 3), (3, 1), (4, 5)];
        assert_eq!(chains(&pairs, &set(&[2])), set(&[1, 2, 3]));
        assert_eq!(chains(&pairs, &set(&[2, 5])), set(&[1, 2, 3, 4, 5]));
        assert_eq!(chains(&pairs, &set(&[5, 6])), set(&[4, 5]), "a loose shape selected is not part of a chain");
        assert!(chains(&pairs, &set(&[6, 7])).is_empty(), "no shape selected is joined");
        assert!(chains(&[], &set(&[1])).is_empty());
    }
}
