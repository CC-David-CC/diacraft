//! **A shape dropped or moved onto a connector splits it** (and its V4).
//!
//! * A 2-D shape C that lands on connector X, from A to B, splits it when the page, C and X each allow it: X keeps its begin and its glue there and ends at C,
//!   and a second connector Y begins at C and ends where X ended, glued there just as X was (to the same connection point, or to the whole of the same shape). No connector from A
//!   to B is left. Y is a copy of X (its master, its cells, its layers and its Shape Data) without X's own text, which stays on X. Each end at C is glued to C's connection
//!   point nearest the connector's other end (to the whole of C when it has none), as `connector.add` glues. The split moves and turns nothing else: C stays where it landed. It is
//!   in the caller's edit, so the drop or the move and the split are one undo step. The document is changed only when the whole split works.
//! * The three switches: the page's `PageShapeSplit`, C's `ShapeSplit` and X's
//!   `ShapeSplittable` each read 1. **What an unheld cell reads** (DiaCraft's provisional rule, the lead's call of 2026-11-30, pending the owner's choice): `PageShapeSplit` by D4
//!   (a page that holds none reads the root's, else 0); a `ShapeSplit` that no sheet on the way holds (the shape, its master, the root style) reads 1 for a 2-D shape; a
//!   `ShapeSplittable` held nowhere reads 1 for a connector (a 1-D shape whose `ObjType` holds the routable flag and not "neither", or that carries DiaCraft's route marker) and 0
//!   for any other 1-D shape. A cell held anywhere, 0 or 1, decides. A drawing from a file whose root holds 0 (every file of the census) splits only where its masters say 1.
//!   DiaCraft has no setting of the application's for splitting, so these three are all it reads. **What DiaCraft writes** (the owner's ruling of 2026-11-30, as the reference's
//!   masters hold them): every built-in 2-D master holds `ShapeSplit` 1 and every built-in connector master `ShapeSplittable` 1 (`stencil.rs`
//!   `master_shape`; a figure drawn along a line, `Fixed1D`, holds neither), and a connector DiaCraft makes with no master holds its own `ShapeSplittable` 1 (`connectors.rs`
//!   `connector_shape`), so a drawing DiaCraft saves splits wherever it is opened; an instance of a 1-D master holds none and reads its master's (`shapes.rs`). The rule for an unheld
//!   cell stays for the shapes of drawings another program wrote.
//! * Where it lands, ours: X's path on the page (every point its route draws, the vertices of a `PolylineTo` included, or the line from its begin to its end when the
//!   route is no path of lines) passes within half the shorter side of C's box of the middle of that box, both of X's ends are outside C's box and off its sides (an end on a side would leave a part with no length), and C is not held by X (X is not glued to C, C's ends are not glued to X, and no
//!   formula of C's sheet, of its sections and rows included, names X: a door that sits in a wall never splits it). C and X are shapes of the page, not members of a group; a one-dimensional C splits nothing. Of several
//!   such connectors the one whose path is nearest the middle is split, the topmost on a tie; one on a locked layer is passed over. **The search is bounded** (
//!   rule for a drop, the route budgets): it reads only the chunks of the page's list that the session's page index says may hold a 1-D shape, so a drop on a page
//!   of boxes reads none of them, and of the lines there it reads the routes of the nearest by their ends first, [`MAX_ROUTE_ROWS`] rows in all; a line past that is passed over.
//! * When, ours: a drop of one shape (`shape.drop`, from a built-in stencil or one opened from a file) and a move of one shape (`shape.move` with one id). A move
//!   of several shapes together splits nothing. The other hooks of a drop run first (`cmd/shape.rs` says the order): a valve that split a pipeline and a position
//!   that became another's report split nothing more.

use std::collections::HashSet;

use diacraft_doc::{CellAddr, Document, FormulaSlot, Owner, ShapeRef, SheetRef};
use diacraft_sort::SharedSort as _;

use super::connectors::{End, Which, connector_info, glue_end_as, reconnect_unsettled};
use super::obstacle::{flags_of, obj_kind};
use super::read::Reader;
use super::route::P;
use super::{Problem, require_shape};

/// What a split made: the connector cut at the shape and the one added past it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Split {
    pub cut: u32,
    pub added: u32,
}

/// The most shapes of a page the search for a connector looks at: a page is a person's, and the search never goes past it.
const MAX_LOOKED: usize = 20_000;

/// The page's switch: `PageShapeSplit` reads 1 (a page that holds none reads the root's, else 0).
fn page_allows(reader: &Reader<'_>, page: u32) -> bool {
    flags_of(reader.number(&SheetRef::Page(page), "PageShapeSplit")) != 0
}

/// A shape's switch `name`: what the cell reads where some sheet on the way holds it, else `unheld`.
fn reads_on(reader: &Reader<'_>, sheet: &SheetRef, name: &str, unheld: bool) -> bool {
    if reader.is_set(sheet, &CellAddr::direct(name)) { flags_of(reader.number(sheet, name)) != 0 } else { unheld }
}

/// Whether a 1-D shape is a connector: its `ObjType` holds the routable flag and not "neither", or it carries DiaCraft's route marker.
pub(super) fn is_connector(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    obj_kind(flags_of(reader.number(sheet, "ObjType"))).routable || reader.is_routed(sheet)
}

/// Whether the shape at `sheet` may cut a connector it lands on: 2-D, and `ShapeSplit` reads 1 (1 where nothing holds it).
fn splits(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    !reader.is_one_d(sheet) && reads_on(reader, sheet, "ShapeSplit", true)
}

/// Whether the shape at `sheet` may be cut: 1-D, and `ShapeSplittable` reads 1 (1 for a connector where nothing holds it).
fn splittable(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    reader.is_one_d(sheet) && reads_on(reader, sheet, "ShapeSplittable", is_connector(reader, sheet))
}

/// The distance from `p` to the segment `a`-`b`.
pub(crate) fn distance(p: P, a: P, b: P) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx * dx + dy * dy;
    let t = if length > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length).clamp(0.0, 1.0) } else { 0.0 };
    (p.0 - (a.0 + t * dx)).hypot(p.1 - (a.1 + t * dy))
}

/// Whether the 1-D shape `id` of page `page`, from `begin` to `end`, draws that straight line (a straight pipeline): every point its rows pass through lies on it,
/// and no arc bows off it, to within the height of a line jump ([`super::jumps::height`]). A shape with no `Geometry` of its own or its master's draws the line from its begin to its
/// end. A route that is no path of lines (a curve) is not straight, nor is one that is too long to read.
pub(crate) fn runs_straight(doc: &Document, page: u32, id: u32, begin: P, end: P) -> bool {
    let reader = Reader::new(doc);
    let Some(at) = super::page_index::find_shape(doc, page, id) else { return false };
    let sheet = SheetRef::Shape(at);
    let section = diacraft_doc::SectionKey::new("Geometry", Some(0));
    let rows = match reader.resolver().effective_rows_within(&sheet, &section, super::hand::MAX_ROWS) {
        None => return true,
        Some(Err(_)) => return false,
        Some(Ok(rows)) => rows,
    };
    let Ok(Some((points, bow))) = super::hand::drawn_path(&reader, &sheet, &rows, &reader.pose(&sheet)) else { return false };
    let reach = super::jumps::height(&reader, page) + ON_SIDE;
    bow <= reach && points.iter().all(|p| distance(*p, begin, end) <= reach)
}

/// How near a side of the shape's box an end of the connector may be and still count as on it: a millionth of a drawing unit, so that an end glued to the side of the next
/// shape, which a box filling the gap touches, is not taken for one outside.
const ON_SIDE: f64 = 1.0e-6;

/// Whether `p` is in the box of four corners (in order round it), its sides counted in, within [`ON_SIDE`]: an end there would leave a part of the split with no length. A box of no
/// area holds nothing.
fn within(corners: &[P; 4], p: P) -> bool {
    // The box's turn, from its area: the sign every side's cross product has for a point inside.
    let mut area = 0.0_f64;
    for k in 0..4 {
        let (Some(a), Some(b)) = (corners.get(k), corners.get((k + 1) % 4)) else { return false };
        area += a.0 * b.1 - b.0 * a.1;
    }
    if area == 0.0 || !area.is_finite() {
        return false;
    }
    let turn = area.signum();
    for k in 0..4 {
        let (Some(a), Some(b)) = (corners.get(k), corners.get((k + 1) % 4)) else { return false };
        let length = (b.0 - a.0).hypot(b.1 - a.1);
        if length == 0.0 || !length.is_finite() {
            return false;
        }
        // How far `p` is in from this side, along its normal.
        let depth = turn * ((b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)) / length;
        if depth.is_nan() || depth < -ON_SIDE {
            return false;
        }
    }
    true
}

/// The rows of routes the search for a connector under a shape reads at most, all connectors together: the nearest first, so a page of thousands of connectors, or of
/// routes of thousands of rows, costs no more than this; a connector whose route would pass it is passed over.
const MAX_ROUTE_ROWS: usize = 16_384;

/// A line of the page that may be split: how near the line between its ends passes the middle of the shape, its place in the page's list, its `ID`, its sheet and its ends.
struct Line {
    by_ends: f64,
    place: u32,
    id: u32,
    sheet: SheetRef,
    ends: (P, P),
}

/// The ends of 1-D shape `sheet`, its begin and its end, or `None` when a number is not finite.
fn ends_of(reader: &Reader<'_>, sheet: &SheetRef) -> Option<(P, P)> {
    let n = |name: &str| reader.number(sheet, name);
    let (begin, end) = ((n("BeginX"), n("BeginY")), (n("EndX"), n("EndY")));
    [begin.0, begin.1, end.0, end.1].iter().all(|v| v.is_finite()).then_some((begin, end))
}

/// The path the 1-D shape `sheet` of the page draws on the page: every point of its route where it is a path of lines (a shape of the page's own list, whose parent is the page; the
/// vertices of a `PolylineTo` included), else the line from its begin to its end. `Err` for a route of more rows than `rows_left`, or whose constructors are too long to read, and then
/// it is passed over. The count given is what the route costs of `rows_left`: its rows, or its points where they are more.
fn path_within(reader: &Reader<'_>, sheet: &SheetRef, ends: (P, P), rows_left: usize) -> Result<(Vec<P>, usize), usize> {
    let section = diacraft_doc::SectionKey::new("Geometry", Some(0));
    let (route, read) = match reader.resolver().effective_rows_within(sheet, &section, rows_left.min(super::hand::MAX_ROWS)) {
        Some(Err(rows)) => return Err(rows),
        Some(Ok(rows)) => {
            let read = rows.len();
            match super::hand::drawn_path(reader, sheet, &rows, &reader.pose(sheet)) {
                Ok(path) => (
                    path.map(|(points, _)| {
                        let cost = read.max(points.len());
                        (points, cost)
                    }),
                    read,
                ),
                Err(()) => return Err(read),
            }
        }
        None => (None, 0),
    };
    Ok(match route {
        Some((points, cost)) if points.len() >= 2 => (points, cost),
        _ => (vec![ends.0, ends.1], read),
    })
}

/// The shapes shape `id` (at `at`) is held by, which it never splits: those its own formulas name, in a cell of its own, of a section or of a row (a door that sits in a wall),
/// and those its ends are glued to.
fn held_by(doc: &Document, page: u32, id: u32, at: &ShapeRef) -> HashSet<u32> {
    let mut held: HashSet<u32> = doc
        .shape(at)
        .map(|shape| {
            let sheet = &shape.sheet;
            let of_sections = sheet.sections.iter().flat_map(|s| s.cells.values().chain(s.rows.iter().flat_map(|row| row.cells.values())));
            sheet
                .cells
                .values()
                .chain(of_sections)
                .filter_map(|cell| match &cell.formula {
                    FormulaSlot::Local(formula) => Some(super::sheet_refs(&formula.source)),
                    _ => None,
                })
                .flatten()
                .map(|(_, _, named)| named)
                .collect()
        })
        .unwrap_or_default();
    if let Some(p) = doc.page(page) {
        held.extend(p.connects.iter().filter(|c| c.to_sheet == id).map(|c| c.from_sheet));
        held.extend(p.connects.iter().filter(|c| c.from_sheet == id).map(|c| c.to_sheet));
    }
    held
}

/// The connector shape `id` of page `page` landed on and may split, or `None`. **What it reads** (the rule for a drop): only
/// the chunks of the page's list that may hold a 1-D shape (the session's page index keeps which), so a drop on a page of boxes reads none of them; of the lines there, the
/// ends of each, and the routes of the nearest by their ends within [`MAX_ROUTE_ROWS`] rows in all.
fn landed_on(doc: &Document, page: u32, id: u32) -> Result<Option<u32>, Problem> {
    let reader = Reader::new(doc);
    // Found through the session's page index: the shape just dropped is the last of the list, and a walk to it would read the whole page.
    let Some(at) = super::page_index::find_shape(doc, page, id) else { return Ok(None) };
    let sheet = SheetRef::Shape(at.clone());
    if at.path.len() != 1 || !page_allows(&reader, page) || !splits(&reader, &sheet) {
        return Ok(None);
    }
    let corners = reader.corners(&at);
    if !corners.iter().all(|p| p.0.is_finite() && p.1.is_finite()) {
        return Ok(None);
    }
    let middle = ((corners[0].0 + corners[2].0) / 2.0, (corners[0].1 + corners[2].1) / 2.0);
    let side = |a: P, b: P| (b.0 - a.0).hypot(b.1 - a.1);
    let reach = side(corners[0], corners[1]).min(side(corners[1], corners[2])) / 2.0;
    if !(reach.is_finite() && reach > 0.0) {
        return Ok(None);
    }
    let Some(list) = reader.resolver().shapes(Owner::Page(page)) else { return Ok(None) };
    let Some(chunks) = super::page_index::ask(|index| index.chunks_with_ends(doc, page)) else { return Ok(None) };
    if chunks.is_empty() {
        return Ok(None);
    }
    let held = held_by(doc, page, id, &at);
    // The lines that may be split, with their ends and how near the line between their ends passes the middle.
    let mut lines: Vec<Line> = Vec::new();
    'chunks: for chunk in chunks {
        let first = chunk.saturating_mul(diacraft_doc::CHUNK);
        for place in first..first.saturating_add(diacraft_doc::CHUNK) {
            if place >= MAX_LOOKED {
                break 'chunks;
            }
            let Some(shape) = list.get(place) else { break };
            if shape.id == id || held.contains(&shape.id) || shape.sheet.cell("BeginX").is_none() {
                continue;
            }
            let Ok(place) = u32::try_from(place) else { break 'chunks };
            let other = SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: vec![place] });
            if !splittable(&reader, &other) {
                continue;
            }
            let Some(ends) = ends_of(&reader, &other) else { continue };
            lines.push(Line { by_ends: distance(middle, ends.0, ends.1), place, id: shape.id, sheet: other, ends });
        }
    }
    lines.shared_sort_by(|a, b| a.by_ends.total_cmp(&b.by_ends));
    let mut found: Vec<(f64, u32, u32)> = Vec::new();
    let mut rows_left = MAX_ROUTE_ROWS;
    for line in &lines {
        let Ok((path, rows)) = path_within(&reader, &line.sheet, line.ends, rows_left) else { continue };
        rows_left = rows_left.saturating_sub(rows);
        if path.iter().any(|p| !(p.0.is_finite() && p.1.is_finite())) {
            continue;
        }
        let (Some(first), Some(last)) = (path.first(), path.last()) else { continue };
        if within(&corners, *first) || within(&corners, *last) {
            continue;
        }
        let near = path.windows(2).filter_map(|leg| Some(distance(middle, *leg.first()?, *leg.get(1)?))).fold(f64::INFINITY, f64::min);
        if near <= reach {
            found.push((near, line.place, line.id));
        }
    }
    // The nearest first, and of two as near the topmost (the later in the page's order).
    found.shared_sort_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
    for (_, _, other) in found {
        if super::layers::first_locked(doc, page, &[other])?.is_none() {
            return Ok(Some(other));
        }
    }
    Ok(None)
}

/// Shape `id` of page `page` has just been dropped or moved where it is: splits the connector it landed on, with new `ID`s above `above` and
/// every `ID` of the page. `Ok(None)` when there is nothing to split; the document is changed only when the whole split works.
pub(crate) fn on_arrive(doc: &mut Document, page: u32, id: u32, above: u32) -> Result<Option<Split>, Problem> {
    let Some(connector) = landed_on(doc, page, id)? else { return Ok(None) };
    let mut trial = doc.clone();
    let split = split(&mut trial, page, id, connector, above)?;
    *doc = trial;
    Ok(Some(split))
}

/// Splits connector `cut` at shape `at`.
fn split(doc: &mut Document, page: u32, at: u32, cut: u32, above: u32) -> Result<Split, Problem> {
    let before = doc.clone();
    let old_end = connector_info(doc, page, cut).end;
    let (end_at, own_text) = {
        let reader = Reader::new(doc);
        let shape = require_shape(doc, page, cut)?;
        let sheet = SheetRef::Shape(shape.clone());
        let held = doc.shape(&shape).is_some_and(|s| s.text.is_some());
        ((reader.number(&sheet, "EndX"), reader.number(&sheet, "EndY")), held)
    };
    // The second part: a copy of the connector where it is, its own text left on the first.
    let pasted = super::clipboard::duplicate_shapes(doc, page, &[cut], (0.0, 0.0), above)?;
    let added = *pasted.ids.first().ok_or_else(|| Problem::failed("the copy of the connector was not made"))?;
    if own_text {
        super::text_edit::set_text(doc, page, added, "")?;
    }
    // The second part ends where the first ended, glued there as it was; then each begins or ends at the shape.
    glue_end_as(doc, page, added, Which::End, old_end, end_at)?;
    let shape = End::Shape { id: at, point: None };
    reconnect_unsettled(doc, page, cut, Which::End, &shape)?;
    reconnect_unsettled(doc, page, added, Which::Begin, &shape)?;
    super::settle::settle(doc, &before, page, &[cut, added], &[])?;
    Ok(Split { cut, added })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn a_point_is_within_a_box_with_its_sides_and_a_box_of_no_area_holds_nothing() {
        let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
        assert!(within(&square, (1.0, 1.0)));
        assert!(!within(&square, (3.0, 1.0)));
        assert!(within(&square, (2.0, 1.0)), "on a side counts");
        assert!(within(&square, (2.0 + ON_SIDE / 2.0, 1.0)), "and a hair beyond it");
        assert!(!within(&square, (2.0 + 1.0e-3, 1.0)), "a thousandth beyond is outside");
        assert!(within(&square, (0.0, 0.0)), "a corner counts");
        // Round the other way, the same.
        let back = [(0.0, 2.0), (2.0, 2.0), (2.0, 0.0), (0.0, 0.0)];
        assert!(within(&back, (1.0, 1.0)));
        assert!(within(&back, (2.0, 1.0)));
        assert!(!within(&back, (3.0, 1.0)));
        let flat = [(0.0, 0.0), (2.0, 0.0), (2.0, 0.0), (0.0, 0.0)];
        assert!(!within(&flat, (1.0, 0.0)));
        assert!(!within(&square, (f64::NAN, 1.0)));
    }

    #[test]
    fn the_distance_to_a_segment_is_to_its_nearest_point_and_a_point_segment_is_a_point() {
        assert!((distance((1.0, 1.0), (0.0, 0.0), (2.0, 0.0)) - 1.0).abs() < 1e-12);
        assert!((distance((3.0, 0.0), (0.0, 0.0), (2.0, 0.0)) - 1.0).abs() < 1e-12);
        assert!((distance((0.0, 1.0), (0.0, 0.0), (0.0, 0.0)) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn a_route_read_with_no_path_charges_the_rows_it_read_for_the_chord_it_falls_back_to() {
        use diacraft_doc::RowKey;
        use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
        let shape = ShapeBuilder::new(1)
            .cell("BeginX", "0")
            .cell("BeginY", "0")
            .cell("EndX", "10")
            .cell("EndY", "0")
            .cell("Width", "10")
            .cell("Height", "0")
            .cell("PinX", "0")
            .cell("PinY", "0")
            .row_type("Geometry", Some(0), RowKey::Ix(1), "MoveTo")
            .row_cell("Geometry", Some(0), RowKey::Ix(1), "X", "0")
            .row_cell("Geometry", Some(0), RowKey::Ix(1), "Y", "0");
        let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
        let reader = Reader::new(&doc);
        let at = doc.find_shape(diacraft_doc::Owner::Page(1), 1).unwrap();
        let (points, cost) = path_within(&reader, &SheetRef::Shape(at), ((0.0, 0.0), (10.0, 0.0)), 16).unwrap();
        assert_eq!(points, vec![(0.0, 0.0), (10.0, 0.0)], "the chord");
        assert_eq!(cost, 1, "the one Geometry row the route read is charged, not 0");
    }
}
