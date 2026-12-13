//! The ends of a connector (S-R30 and S-R31): where each end is on the page, and
//! what it is glued to.
//!
//! An end is one of four things:
//!
//! * **Floating** (the style names no point for it): it lies where the line from the end shape's centre toward the next point of the route (the first waypoint for the source, the last for the
//!   target, else the other end) crosses the shape's outline ([`perimeter`](super::perimeter)); it is glued to **the whole shape** (`ToPart` 3, plain values), and the engine places it by its
//!   own rule when the shape moves.
//! * **Fixed** (`exitX` and `exitY`, or `entryX` and `entryY`): it lies at that point of the shape's box plus its `Dx` and `Dy` px, moved to the outline along the ray from the centre when
//!   `exitPerimeter` or `entryPerimeter` is on (the default); it is glued by **point glue** to the `Connection` row at that place (within 0.5 px, as the page sees the rows), or to a row the
//!   reader adds there ([`points`](super::points)). The shape's turn and mirror carry the point with the shape.
//! * **Constrained** (`portConstraint` on the shape, or the connector's `sourcePortConstraint` or `targetPortConstraint`; the words `north`, `south`, `east` and `west` are looked for anywhere
//!   in the value): a floating end that may use only some sides is glued by point glue to the side that is nearest the next point of the route, at the point of that side's middle on the
//!   outline, so that it stays on that side when the shape moves. A value with none of the words, or all four, is no constraint.
//! * **On another connector**: glued by point glue to a connection point added to that connector ([`onto`](super::onto)), placed before these.
//! * **Free**: it lies at its `sourcePoint` or `targetPoint`, with plain values and no glue. **So does an end that names no shape** (a cell that is no shape, one the page does not have, a
//!   connector it cannot be placed on, or nothing, with no point), at its point, or else at the first waypoint (for the source) or the last (for the target), or else at the other end's place,
//!   or else at the page's origin, and the end is counted in `drawio_end_unresolved`.
//!
//! **Work.** Each end is charged to [`Unit::ModelItems`] before it is placed: its steps and the pieces of the outline it walks. A shape's rows are looked up in a grid that is built once, when
//! a fixed end first names the shape.

use super::Builder;
use std::collections::hash_map::Entry;

use super::edges::Page;
use super::outlines::Family;
use super::perimeter::{self, Outline, Xf};
use super::points::{Grid, outward};
use super::route::Axis;
use super::shapes::{Turned, figure_of};
use super::stencil;
use super::walk::Walk;
use crate::cells::{Cell, CellId, Graph, Link, Role};
use crate::error::DrawioError;
use crate::geom::{Pt, clamp_px};
use crate::report::{Reading, Unit};
use crate::style::{Key, Style};

/// Which end of a connector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Which {
    Source,
    Target,
}

impl Which {
    pub(super) fn index(self) -> usize {
        match self {
            Which::Source => 0,
            Which::Target => 1,
        }
    }

    fn other(self) -> Which {
        match self {
            Which::Source => Which::Target,
            Which::Target => Which::Source,
        }
    }
}

/// What an end is attached to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Glue {
    /// Nothing: plain values.
    Free,
    /// The whole of the shape with this `ID`.
    Whole(u32),
    /// Row `IX` of the shape's `Connection` section: the shape's `ID` and the row.
    Point(u32, u32),
}

/// An end, placed.
#[derive(Clone, Copy, Debug)]
pub(super) struct End {
    /// Where it is on the page, in px.
    pub(super) at: Pt,
    pub(super) glue: Glue,
    /// The axis the route leaves along (a source) or arrives along (a target) when the end is fixed on a side: the axis of that side's normal.
    pub(super) axis: Option<Axis>,
    /// Whether the end has a place of the file's: false for an unresolved end that has no point, which has the place a guess gives it.
    pub(super) placed: bool,
}

/// The two ends of a connector, and which of them name no shape and hold no place of their own.
pub(super) struct Resolved {
    pub(super) ends: [End; 2],
    pub(super) unresolved: [bool; 2],
}

/// The place `exitX` and `exitY` (or `entryX` and `entryY`) name.
#[derive(Clone, Copy, Debug)]
struct Fixed {
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
    perimeter: bool,
}

/// A shape an end names: what its outline and its rows are measured with.
struct Tgt<'a> {
    index: usize,
    id: u32,
    cell: &'a Cell,
    style: &'a Style,
    family: Family,
    group: bool,
    xf: Xf,
    /// The cell's box as the file draws it, for a shape whose frame `direction` turns: `xf` is that frame, and the sides a `portConstraint` names are the box's.
    cell_xf: Option<Xf>,
}

/// What a connector's cells say about one end.
struct Spec<'a> {
    tgt: Option<Tgt<'a>>,
    fixed: Option<Fixed>,
    /// The sides the end may use, as bits of [`port_sides`]; 0 for any.
    sides: u8,
    /// The end's own point, on the page.
    point: Option<Pt>,
    unresolved: bool,
}

const NORTH: u8 = 1;
const SOUTH: u8 = 2;
const EAST: u8 = 4;
const WEST: u8 = 8;

/// The longest value of a port constraint that is looked at, in characters.
const MOST_CONSTRAINT_CHARS: usize = 256;

/// The sides a `portConstraint` value allows (S-R30): `north`, `south`, `east` and `west` are looked for anywhere in it (at most its first 256 characters), and 0 is returned when it holds
/// none of them or all four, which is no constraint.
pub(super) fn port_sides(text: &str) -> u8 {
    let cut = text.char_indices().nth(MOST_CONSTRAINT_CHARS).map_or(text.len(), |(i, _)| i);
    let seen = text.get(..cut).unwrap_or(text);
    let mut bits = 0u8;
    for (word, bit) in [("north", NORTH), ("south", SOUTH), ("east", EAST), ("west", WEST)] {
        if seen.contains(word) {
            bits |= bit;
        }
    }
    if bits == NORTH | SOUTH | EAST | WEST { 0 } else { bits }
}

/// The side middle of a box of `w` by `h`, in the box's own frame, for one of the bits of [`port_sides`].
fn side_middle(bit: u8, w: f64, h: f64) -> Pt {
    match bit {
        NORTH => Pt { x: w * 0.5, y: 0.0 },
        SOUTH => Pt { x: w * 0.5, y: h },
        EAST => Pt { x: w, y: h * 0.5 },
        _ => Pt { x: 0.0, y: h * 0.5 },
    }
}

impl Page {
    /// Whether the cell is a group: whether any child of it is a shape, a port or a connector, or a cell that is neither and holds one (such a cell hands its own to its parent). Each shape's
    /// children are looked at once, whatever number of connectors ask; the cells looked at are charged.
    pub(super) fn is_group(&mut self, reading: &mut Reading<'_>, graph: &Graph, cid: CellId) -> Result<bool, DrawioError> {
        if let Some(known) = self.groups.get(&cid.index()) {
            return Ok(*known);
        }
        let mut found = false;
        let mut stack = vec![cid];
        'scan: while let Some(top) = stack.pop() {
            for child in graph.children(top) {
                reading.charge(Unit::ModelCells, 1)?;
                match graph.cell(*child).map(|c| c.role) {
                    Some(Role::Shape | Role::Port | Role::Connector) => {
                        found = true;
                        break 'scan;
                    }
                    Some(Role::Neither) => stack.push(*child),
                    _ => {}
                }
            }
        }
        self.groups.insert(cid.index(), found);
        Ok(found)
    }
}

impl<'a> Tgt<'a> {
    /// The outline of the shape in its own box. A group's outline is built mirrored, a shape's mirror is in [`Xf`].
    fn outline(&self) -> Outline {
        let flip = if self.group { (self.style.flag(Key::FlipH), self.style.flag(Key::FlipV)) } else { (false, false) };
        perimeter::outline(self.family, self.style, self.xf.w, self.xf.h, flip)
    }
}

/// The side an end that is at `local` of the shape is on, as the axis of that side's normal on the page.
fn side_axis(tgt: &Tgt<'_>, local: Pt) -> Axis {
    let (dx, dy_up) = outward(local, tgt.xf.w, tgt.xf.h);
    let (px, py) = tgt.xf.dir_to_page(dx, -dy_up);
    if px.abs() >= py.abs() { Axis::Level } else { Axis::Upright }
}

/// What the ends of a connector are placed against: the page's cells and what the first pass made of them.
pub(super) struct Ctx<'a> {
    pub(super) graph: &'a Graph,
    pub(super) walk: &'a Walk,
}

/// The connector whose ends are placed.
pub(super) struct Conn<'a> {
    pub(super) cell: &'a Cell,
    /// Its style, resolved as a connector's.
    pub(super) style: &'a Style,
    /// Where the origin of its geometry is on the page.
    pub(super) frame: Pt,
    /// Its waypoints, on the page.
    pub(super) mids: &'a [Pt],
    /// Its route is a loop.
    pub(super) looped: bool,
}

impl Conn<'_> {
    /// The next point of the route for the end `w`: the first waypoint for the source and the last for the target.
    fn way_ref(&self, w: Which) -> Option<Pt> {
        match w {
            Which::Source => self.mids.first().copied(),
            Which::Target => self.mids.last().copied(),
        }
    }
}

/// The ends as they are placed, one step at a time: the end itself, and the place the other end aims at (a floating end's is its shape's centre until it has been placed).
#[derive(Default)]
struct Placing {
    ends: [Option<End>; 2],
    anchors: [Option<Pt>; 2],
}

impl Placing {
    fn set(&mut self, w: Which, end: Option<End>, anchor: Option<Pt>) {
        if let Some(slot) = self.ends.get_mut(w.index()) {
            *slot = end;
        }
        if let Some(slot) = self.anchors.get_mut(w.index()) {
            *slot = anchor;
        }
    }

    fn end(&self, w: Which) -> Option<End> {
        self.ends.get(w.index()).copied().flatten()
    }

    fn anchor(&self, w: Which) -> Option<Pt> {
        self.anchors.get(w.index()).copied().flatten()
    }

    /// Where the end `w` aims: the next point of the route, else where the other end is (or its shape's centre), else a point to the east of its own shape.
    fn toward(&self, conn: &Conn<'_>, w: Which, tgt: &Tgt<'_>) -> Pt {
        conn.way_ref(w).or(self.anchor(w.other())).unwrap_or(Pt { x: tgt.xf.centre.x + 1.0, y: tgt.xf.centre.y })
    }
}

const BOTH: [Which; 2] = [Which::Source, Which::Target];

impl Builder {
    /// The shape that cell `cid` is, for an end to name: `None` for a cell that is no shape (a layer, a connector, a label, a cell with neither flag, one left out).
    fn target<'a>(reading: &mut Reading<'_>, page: &mut Page, cx: &Ctx<'a>, cid: CellId) -> Result<Option<Tgt<'a>>, DrawioError> {
        let Some(cell) = cx.graph.cell(cid) else { return Ok(None) };
        if !matches!(cell.role, Role::Shape | Role::Port) {
            return Ok(None);
        }
        let i = cid.index();
        let (Some(place), Some(Some(style))) = (cx.walk.places.get(i), cx.walk.styles.get(i)) else { return Ok(None) };
        let group = page.is_group(reading, cx.graph, cid)?;
        let style: &Style = style;
        let flip = if group { (false, false) } else { (style.flag(Key::FlipH), style.flag(Key::FlipV)) };
        let box_xf = Xf { centre: place.rect.centre(), w: place.rect.width, h: place.rect.height, rotation: place.rotation, flip };
        // An annotation turned by `direction` has its points where draw.io turns them to: in the frame it is drawn in, turned, with the flips changed about.
        let turned = Turned::of(style, group);
        let xf = match turned {
            Some(turned) => {
                let (w, h) = turned.size((place.rect.width, place.rect.height));
                Xf { w, h, rotation: place.rotation + turned.degrees(), flip: turned.flips(flip), ..box_xf }
            }
            None => box_xf,
        };
        // A library shape drawn as a figure has the figure's outline; any other has the one its name says.
        let family = figure_of(style, group).map_or_else(|| Family::of(style.text(Key::Shape)), |(_, family)| family);
        Ok(Some(Tgt { index: i, id: place.id, cell, style, family, group, xf, cell_xf: turned.map(|_| box_xf) }))
    }

    /// What the connector's cells say about the end `which`.
    fn spec<'a>(reading: &mut Reading<'_>, page: &mut Page, cx: &Ctx<'a>, conn: &Conn<'_>, which: Which) -> Result<Spec<'a>, DrawioError> {
        let (cell, style) = (conn.cell, conn.style);
        let geometry = cell.geometry.as_deref();
        let (link, own_point, keys, constraint) = match which {
            Which::Source => (
                cell.source,
                geometry.and_then(|g| g.source_point),
                (Key::ExitX, Key::ExitY, Key::ExitDx, Key::ExitDy, Key::ExitPerimeter),
                Key::SourcePortConstraint,
            ),
            Which::Target => (
                cell.target,
                geometry.and_then(|g| g.target_point),
                (Key::EntryX, Key::EntryY, Key::EntryDx, Key::EntryDy, Key::EntryPerimeter),
                Key::TargetPortConstraint,
            ),
        };
        let point = own_point.map(|p| Pt { x: clamp_px(conn.frame.x + p.x), y: clamp_px(conn.frame.y + p.y) });
        let tgt = match link {
            Link::Cell(cid) => Self::target(reading, page, cx, cid)?,
            Link::None | Link::Missing => None,
        };
        let Some(tgt) = tgt else {
            // No shape: free at its point; an end that names a cell or a missing one is unresolved, and so is one that names nothing and has no point.
            let named = !matches!(link, Link::None);
            return Ok(Spec { tgt: None, fixed: None, sides: 0, point, unresolved: named || point.is_none() });
        };
        let (kx, ky, kdx, kdy, kper) = keys;
        let fixed = match (style.num(kx), style.num(ky)) {
            (Some(x), Some(y)) => {
                Some(Fixed { x, y, dx: style.num(kdx).unwrap_or(0.0), dy: style.num(kdy).unwrap_or(0.0), perimeter: style.flag(kper) })
            }
            _ => None,
        };
        let sides = tgt.style.text(Key::PortConstraint).or_else(|| style.text(constraint)).map_or(0, port_sides);
        Ok(Spec { tgt: Some(tgt), fixed, sides, point, unresolved: false })
    }

    /// Glues an end at `local` of `tgt` (px in its box, y down) to the row there, or to one the reader adds: the row's place is where the end is. A shape that holds as many rows as a
    /// section can has the end glued to the whole shape at the place, and says so.
    fn glue_at(&mut self, reading: &mut Reading<'_>, page: &mut Page, tgt: &Tgt<'_>, local: Pt) -> Result<End, DrawioError> {
        let at = tgt.xf.to_page(local);
        let axis = Some(side_axis(tgt, local));
        if let Entry::Vacant(slot) = page.grids.entry(tgt.index) {
            let base = stencil::base(self, reading, tgt.style, tgt.cell.connectable)?;
            let text_len = tgt.style.text(Key::Points).map_or(0, str::len);
            reading.charge(Unit::StyleBytes, u64::try_from(text_len).unwrap_or(u64::MAX))?;
            reading.charge(Unit::ModelItems, u64::try_from(base.count()).unwrap_or(u64::MAX).saturating_add(1))?;
            slot.insert(Grid::new(&base, &tgt.xf));
        }
        let Some(grid) = page.grids.get_mut(&tgt.index) else { return Ok(End { at, glue: Glue::Whole(tgt.id), axis, placed: true }) };
        if let Some((ix, row_at)) = grid.find(at, reading)? {
            return Ok(End { at: row_at, glue: Glue::Point(tgt.id, ix), axis, placed: true });
        }
        if grid.has_room() {
            let ix = grid.add(local, at);
            return Ok(End { at, glue: Glue::Point(tgt.id, ix), axis, placed: true });
        }
        let label = &self.label;
        reading.note_lazy(super::warn::TOO_MANY_CONNECTIONS, || crate::report::page_case(label, &tgt.cell.id));
        Ok(End { at, glue: Glue::Whole(tgt.id), axis, placed: true })
    }

    /// A fixed end: the box point with its offset, moved out to the outline when the perimeter is on, glued to its row.
    fn fixed_end(&mut self, reading: &mut Reading<'_>, page: &mut Page, tgt: &Tgt<'_>, fixed: &Fixed) -> Result<End, DrawioError> {
        let outline = tgt.outline();
        reading.charge(Unit::ModelItems, 8u64.saturating_add(u64::try_from(outline.size()).unwrap_or(u64::MAX)))?;
        let (w, h) = (tgt.xf.w, tgt.xf.h);
        let point = Pt { x: clamp_px(fixed.x * w + fixed.dx), y: clamp_px(fixed.y * h + fixed.dy) };
        let local = if fixed.perimeter { perimeter::crossing(&outline, w, h, point) } else { point };
        self.glue_at(reading, page, tgt, local)
    }

    /// A floating end: where the line from the shape's centre to `toward` (a place on the page) crosses its outline.
    fn floating_point(reading: &mut Reading<'_>, tgt: &Tgt<'_>, toward: Pt) -> Result<Pt, DrawioError> {
        let outline = tgt.outline();
        reading.charge(Unit::ModelItems, 8u64.saturating_add(u64::try_from(outline.size()).unwrap_or(u64::MAX)))?;
        let local = perimeter::crossing(&outline, tgt.xf.w, tgt.xf.h, tgt.xf.to_local(toward));
        Ok(tgt.xf.to_page(local))
    }

    /// An end that may use only the sides `sides` allows: glued to the nearest of them to `toward`, at the point of its middle on the outline.
    fn constrained_end(&mut self, reading: &mut Reading<'_>, page: &mut Page, tgt: &Tgt<'_>, sides: u8, toward: Pt) -> Result<End, DrawioError> {
        let outline = tgt.outline();
        reading.charge(Unit::ModelItems, 32u64.saturating_add(u64::try_from(outline.size()).unwrap_or(u64::MAX).saturating_mul(4)))?;
        let (w, h) = (tgt.xf.w, tgt.xf.h);
        let mut best: Option<(f64, Pt)> = None;
        for bit in [NORTH, SOUTH, EAST, WEST] {
            if sides & bit == 0 {
                continue;
            }
            // The middle of the side of the cell's box, as a place of the frame.
            let probe = match tgt.cell_xf {
                Some(cell) => tgt.xf.to_local(cell.to_page(side_middle(bit, cell.w, cell.h))),
                None => side_middle(bit, w, h),
            };
            let local = perimeter::crossing(&outline, w, h, probe);
            let at = tgt.xf.to_page(local);
            let d = (at.x - toward.x).hypot(at.y - toward.y);
            if best.is_none_or(|(least, _)| d < least) {
                best = Some((d, local));
            }
        }
        match best {
            Some((_, local)) => self.glue_at(reading, page, tgt, local),
            None => Ok(End { at: tgt.xf.centre, glue: Glue::Whole(tgt.id), axis: None, placed: true }),
        }
    }

    /// The first step: the ends that are fixed, and those that are free at a point of their own, which need nothing else to be placed.
    fn place_fixed(&mut self, reading: &mut Reading<'_>, page: &mut Page, pair: &[Spec<'_>; 2], st: &mut Placing) -> Result<(), DrawioError> {
        for w in BOTH {
            let Some(spec) = pair.get(w.index()).filter(|_| st.end(w).is_none()) else { continue };
            let placed = match (&spec.tgt, &spec.fixed, spec.point) {
                (Some(tgt), Some(fixed), _) => Some(self.fixed_end(reading, page, tgt, fixed)?),
                (None, _, Some(p)) => Some(End { at: p, glue: Glue::Free, axis: None, placed: true }),
                _ => None,
            };
            let anchor = placed.map(|e| e.at).or_else(|| spec.tgt.as_ref().map(|t| t.xf.centre));
            st.set(w, placed, anchor);
        }
        Ok(())
    }

    /// The second step: the floating ends that may use only some sides, each aiming at the next point of the route.
    fn place_constrained(
        &mut self,
        reading: &mut Reading<'_>,
        page: &mut Page,
        pair: &[Spec<'_>; 2],
        conn: &Conn<'_>,
        st: &mut Placing,
    ) -> Result<(), DrawioError> {
        for w in BOTH {
            let Some(spec) = pair.get(w.index()) else { continue };
            let Some(tgt) = spec.tgt.as_ref().filter(|_| spec.fixed.is_none() && spec.sides != 0 && !conn.looped) else { continue };
            let toward = st.toward(conn, w, tgt);
            let end = self.constrained_end(reading, page, tgt, spec.sides, toward)?;
            st.set(w, Some(end), Some(end.at));
        }
        Ok(())
    }

    /// The third step: the floating ends, which aim at what the ones before them found. A loop leaves the right side: the source by its upper quarter, the target by its lower.
    fn place_floating(reading: &mut Reading<'_>, pair: &[Spec<'_>; 2], conn: &Conn<'_>, st: &mut Placing) -> Result<(), DrawioError> {
        for w in BOTH {
            let Some(spec) = pair.get(w.index()) else { continue };
            let Some(tgt) = spec.tgt.as_ref().filter(|_| st.end(w).is_none()) else { continue };
            let at = if conn.looped {
                let (c, dy) = (tgt.xf.centre, tgt.xf.h * 0.25);
                Pt { x: clamp_px(c.x + tgt.xf.w * 0.5), y: clamp_px(if w == Which::Source { c.y - dy } else { c.y + dy }) }
            } else {
                Self::floating_point(reading, tgt, st.toward(conn, w, tgt))?
            };
            let anchor = st.anchor(w);
            st.set(w, Some(End { at, glue: Glue::Whole(tgt.id), axis: None, placed: true }), anchor);
        }
        Ok(())
    }

    /// Places the two ends of the connector `conn`: see the module's rules. `given` are the ends that were placed on another connector, which the others aim at.
    pub(super) fn resolve_ends(
        &mut self,
        reading: &mut Reading<'_>,
        page: &mut Page,
        cx: &Ctx<'_>,
        conn: &Conn<'_>,
        given: [Option<End>; 2],
    ) -> Result<Resolved, DrawioError> {
        let pair = [Self::spec(reading, page, cx, conn, Which::Source)?, Self::spec(reading, page, cx, conn, Which::Target)?];
        let mut unresolved = [pair.first().is_some_and(|s| s.unresolved), pair.get(1).is_some_and(|s| s.unresolved)];
        let mut st = Placing::default();
        for (w, end) in BOTH.into_iter().zip(given) {
            if let Some(end) = end {
                st.set(w, Some(end), Some(end.at));
                if let Some(slot) = unresolved.get_mut(w.index()) {
                    *slot = false;
                }
            }
        }
        self.place_fixed(reading, page, &pair, &mut st)?;
        self.place_constrained(reading, page, &pair, conn, &mut st)?;
        Self::place_floating(reading, &pair, conn, &mut st)?;
        // Last the ends with no place: the first waypoint or the last, else the other end's place, else the page's origin.
        for w in BOTH {
            if st.end(w).is_none() {
                let at = conn.way_ref(w).or(st.end(w.other()).map(|e| e.at)).unwrap_or_default();
                st.set(w, Some(End { at, glue: Glue::Free, axis: None, placed: false }), None);
            }
        }
        let [Some(first), Some(second)] = st.ends else { return Err(DrawioError::too_complex("A connector's ends could not be placed.")) };
        Ok(Resolved { ends: [first, second], unresolved })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_of_a_port_constraint_are_looked_for_anywhere_and_none_or_all_is_no_constraint() {
        assert_eq!(port_sides("eastwest"), EAST | WEST);
        assert_eq!(port_sides("north"), NORTH);
        assert_eq!(port_sides("northsouth"), NORTH | SOUTH);
        assert_eq!(port_sides("xxsouthxx"), SOUTH);
        assert_eq!(port_sides("northsoutheastwest"), 0, "all four allow every side");
        assert_eq!(port_sides("diagonal"), 0);
        assert_eq!(port_sides(""), 0);
        assert_eq!(port_sides("NORTH"), 0, "case counts");
        // Only the first characters are looked at.
        let far = format!("{}north", "x".repeat(MOST_CONSTRAINT_CHARS));
        assert_eq!(port_sides(&far), 0);
        assert_eq!(port_sides(&"\u{e9}".repeat(10_000)), 0, "a cut at a character boundary");
    }
}
