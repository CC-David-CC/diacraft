//! **Raised bed gardens**: what the engine does with the plants and beds of a drawing beyond their
//! drawing and data. A shape is a part of the garden by the word its `User.DiaCraftPart` row holds (`plant`, `bed`, `planting-key`), whatever its master.
//!
//! The rules follow an edit ([`follow`], called by `Session::edit_if` on the copy of the drawing the edit made), so that their writes are in the edit's one undo step, and a drop, a move,
//! a paste, a duplicate and a Shape Data edit all go through them. They run on a page the edit changed a part of, or whose drawing scale it changed, and write only what differs:
//!
//! * `varieties`: the plants of a page of one name share their data and tint, and [`varieties_of`] lists them for the Planting Key.
//! * `blocks`: a repeated block keeps its plants, loses the one moved or renamed by hand, and is laid out again when the spacing changes unless it would leave its bed.
//! * `frames`: a plant or bed whose size came from another format as numbers follows its data again.
//! * `dates`: the expected dates stand under each plant that is at least 36 pt wide on paper.
//! * `repeat`: `garden.repeat`.
//!
//! [`key`] and [`art`] are the Planting Key's.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, Shape, ShapeList, ShapeRef, SheetRef, Value};
use diacraft_units::Unit;
use serde::Serialize;

use crate::draw::{Problem, Reader, require_shape_indexed, route_recalculated, shape_mut, units_per_inch};
use crate::schedule::parts::{Writes, prop, user};
use crate::session::Followed;

pub mod art;
mod blocks;
mod dates;
mod frames;
pub mod key;
mod parts;
mod repeat;
mod varieties;

pub(crate) use repeat::repeat;

/// The id of the built-in Raised Bed master.
pub const BED_MASTER: &str = "garden-planning.raised-bed";

/// Whether the shape `id` of `page` is a Raised Bed: `User.DiaCraftPart` says `bed`, on the shape or its master. No connector joins a bed, so it has no AutoConnect arrows
/// A page or shape that is not there is no bed.
pub fn is_bed(doc: &Document, page: u32, id: u32) -> bool {
    require_shape_indexed(doc, page, id).is_ok_and(|at| is_bed_at(&Reader::new(doc), &at))
}

/// [`is_bed`] for a shape a caller has found.
pub(crate) fn is_bed_at(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    parts::kind_of(reader, &SheetRef::Shape(at.clone())) == Some(parts::Kind::Bed)
}

/// A plant dropped on a page of metric units has its spacing in centimetres. The crop masters hold it in inches (`0`, `IN`: not set), so only a spacing never set takes the page's unit:
/// a stencil's own number keeps the unit it was written in. The drop's edit holds the write, and a page of US units keeps the master's.
pub(crate) fn spacing_in_page_units(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    if crate::stencil::Units::of_page(doc, page) != crate::stencil::Units::Metric {
        return Ok(());
    }
    let Ok(at) = require_shape_indexed(doc, page, id) else { return Ok(()) };
    let spacing = prop("Spacing");
    let unset = {
        let reader = Reader::new(doc);
        let sheet = SheetRef::Shape(at.clone());
        parts::kind_of(&reader, &sheet) == Some(parts::Kind::Plant)
            && parts::held(&reader, &sheet, &spacing)
                .is_some_and(|held| held.number() == Some(0.0) && held.unit.as_deref().is_some_and(|unit| unit.eq_ignore_ascii_case("IN")))
    };
    if !unset {
        return Ok(());
    }
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the new plant went away"))?;
    shape.counted_sheet().set_cell(&spacing, Cell::constant(Value::from_text("0")).with_unit("CM")).map_err(|e| Problem::failed(e.to_string()))?;
    Ok(())
}

/// The word the Shape Data row of a part holds, which a menu row is bound by.
pub const PLANT_PART: &str = "plant";
/// The word of the dialog the row `RepeatPlants` of a plant opens: the window's card of Repeat Plants, which sends `garden.repeat`.
pub const REPEAT_PLANTS_DIALOG: &str = "repeat_plants";

/// The most plants across or down that `garden.repeat` takes, and the most in all.
pub const MAX_REPEAT_SIDE: u32 = 50;
pub const MAX_REPEAT_PLANTS: u32 = 400;
/// The most varieties of a page the rules read and the Planting Key lists.
pub const MAX_VARIETIES: usize = 64;
/// The most blocks of plants on a page.
const MAX_BLOCKS: usize = 1_024;
/// The most cells the rules write in one edit.
const MAX_FOLLOW_WRITES: usize = 16_384;

/// What `garden.repeat` answers.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Repeated {
    pub page: u32,
    /// The number the block was given (`User.Block`).
    pub block: u32,
    /// The `ID`s of the copies, in the order of the block: row by row from the top, each row from the left.
    pub ids: Vec<u32>,
    pub rows: u32,
    pub columns: u32,
    /// The distance between the centres of two plants, in the drawing's inches.
    pub spacing: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// The plants of one page that share a name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Variety {
    /// The name as the first plant writes it, trimmed and cut to 120 characters; empty for a plant with no name, which is a variety of its own.
    pub name: String,
    /// The variety's colour (`User.Tint`) as red, green and blue.
    pub tint: [u8; 3],
    /// The spacing between centres in the drawing's inches; `None` when none is set (0) or what the row holds is not usable.
    pub spacing: Option<f64>,
    /// The unit the spacing is shown in (the unit of the row's value).
    pub spacing_unit: Option<Unit>,
    /// The sowing date; `None` when it was never set.
    pub sown: Option<jiff::civil::Date>,
    /// Germination from and to, in days after sowing; `None` unless both are whole numbers from 0 to 3,650 and from is not above to. `Some((0, 0))` is days that were never
    /// set (both rows hold 0 until a packet's values replace them).
    pub germination: Option<(u16, u16)>,
    /// The window, sowing date plus `from` to sowing date plus `to` days: `None` when the date or the days are missing or never set, or past what a date holds.
    pub window: Option<(jiff::civil::Date, jiff::civil::Date)>,
    /// The `ID` of the first plant of the variety in the page's order (what the Planting Key draws its picture from).
    pub first_plant: u32,
    /// How many plants of the page are of the variety.
    pub plants: u32,
}

/// The varieties of one page, in the page's order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Varieties {
    /// At most [`MAX_VARIETIES`].
    pub list: Vec<Variety>,
    /// How many varieties are past the list.
    pub more: usize,
    /// Whether a limit stopped the reading of the page.
    pub cut: bool,
}

/// The varieties of page `page` of `doc`, in the page's order; none for a page that is not there.
pub fn varieties_of(doc: &Document, page: u32) -> Varieties {
    varieties::list(&parts::read(doc, page))
}

/// Says `words` once in `notes`.
fn push_once(notes: &mut Vec<String>, words: &str) {
    if !notes.iter().any(|n| n == words) {
        notes.push(words.to_owned());
    }
}

/// The cells the rules write for a page, made in one batch with one recalculation, and held to what one edit may write.
struct Cells {
    writes: Writes,
    queued: usize,
    left: usize,
    cut: bool,
    /// Whether the rules wrote anything: they may then have put the drawing back as the edit found it, which is no step.
    wrote: bool,
}

impl Cells {
    fn new() -> Cells {
        Cells { writes: Writes::default(), queued: 0, left: MAX_FOLLOW_WRITES, cut: false, wrote: false }
    }

    /// Takes `n` of the edit's cells for writes made another way; `false`, and the rules stop there, when fewer are left.
    fn spend(&mut self, n: usize) -> bool {
        let Some(left) = self.left.checked_sub(n) else {
            self.cut = true;
            return false;
        };
        self.left = left;
        self.wrote |= n > 0;
        true
    }

    fn put(&mut self, id: u32, addr: CellAddr, cell: Cell) {
        if self.left == 0 {
            self.cut = true;
            return;
        }
        self.left -= 1;
        self.queued += 1;
        self.writes.put(id, addr, cell);
    }

    /// Makes the queued writes on `page`. Answers whether there was any.
    fn commit(&mut self, doc: &mut Document, page: u32) -> Result<bool, Problem> {
        if self.queued == 0 {
            return Ok(false);
        }
        self.queued = 0;
        self.wrote = true;
        std::mem::take(&mut self.writes).commit(doc, page)?;
        Ok(true)
    }
}

/// Follows an edit with the garden's rules: `after` is the copy of the drawing the edit made, `before` the drawing as the edit found it,
/// and `floor` gives, for a page, the `ID` a new shape of it must be above. The rules' words go into the command's answer under `follow_notes`. A page the edit did not touch is
/// passed over, and a drawing with nothing to write is left as it is, so that an edit that changed nothing is no step. An error refuses the edit. The Planting Key is built again
/// after the rules ([`key::follow`]).
pub(crate) fn follow(after: &mut Document, before: &Document, floor: &dyn Fn(u32) -> u32) -> Result<Followed, Problem> {
    let rules = rules(after, before)?;
    Ok(rules.and(key::follow(after, before, floor)?))
}

fn rules(after: &mut Document, before: &Document) -> Result<Followed, Problem> {
    let mut notes = Vec::new();
    let mut cells = Cells::new();
    let pages: Vec<u32> = after.pages.iter().map(|p| p.id).collect();
    for page in pages {
        if concerns(after, before, page) {
            follow_page(after, before, page, &mut cells, &mut notes)?;
        }
    }
    if cells.cut {
        push_once(&mut notes, "The rules stopped at 16,384 cells written in one edit.");
    }
    Ok(Followed { notes, put_back: cells.wrote, ..Followed::default() })
}

/// What the shape at the top-level place `at` of `page` is.
fn kind_at(reader: &Reader<'_>, page: u32, at: usize) -> Option<parts::Kind> {
    let index = u32::try_from(at).ok()?;
    parts::kind_of(reader, &SheetRef::Shape(ShapeRef::top(Owner::Page(page), index)))
}

/// The top-level shapes of `list` in the chunks that `other` does not share, each with its place in the list. An edit replaces only the chunks it writes, so this reads a bounded part
/// of a list however long it is: a chunk both share holds the very same shapes (counts what a drop reads).
fn replaced_in<'a>(list: &'a ShapeList, other: Option<&ShapeList>) -> Vec<(usize, &'a Arc<Shape>)> {
    let shared: HashSet<*const Vec<Arc<Shape>>> = other.map(|o| o.chunk_arcs().iter().map(Arc::as_ptr).collect()).unwrap_or_default();
    let mut at = 0_usize;
    let mut out = Vec::new();
    for chunk in list.chunk_arcs() {
        if !shared.contains(&Arc::as_ptr(chunk)) {
            out.extend(chunk.iter().enumerate().map(|(k, shape)| (at + k, shape)));
        }
        at += chunk.len();
    }
    out
}

/// Whether an edit changed on `page` something the rules read: a part that was added, changed or taken away, or the page's drawing scale. Only the shapes in the chunks the edit
/// replaced are looked at, and only those that changed are asked what they are, so a page with no part costs an edit of it almost nothing.
fn concerns(after: &Document, before: &Document, page: u32) -> bool {
    let Some(now) = after.page(page) else { return false };
    let was = before.page(page);
    // A drawing scale changes which plants have room for their dates, and writes no shape.
    if was.is_some() && (units_per_inch(before, page) - units_per_inch(after, page)).abs() > 1e-12 {
        return true;
    }
    if was.is_some_and(|w| w.shapes.is_same_list_as(&now.shapes)) {
        return false;
    }
    let fresh = replaced_in(&now.shapes, was.map(|w| &w.shapes));
    let old: HashMap<u32, (usize, &Arc<Shape>)> =
        was.map(|w| replaced_in(&w.shapes, Some(&now.shapes))).unwrap_or_default().into_iter().map(|(at, s)| (s.id, (at, s))).collect();
    let (reader, reader_before) = (Reader::new(after), Reader::new(before));
    for (at, shape) in &fresh {
        let held = old.get(&shape.id);
        if held.is_some_and(|(_, o)| Arc::ptr_eq(o, shape)) {
            continue;
        }
        if kind_at(&reader, page, *at).is_some() || held.is_some_and(|(o, _)| kind_at(&reader_before, page, *o).is_some()) {
            return true;
        }
    }
    let kept: HashSet<u32> = fresh.iter().map(|(_, s)| s.id).collect();
    old.iter().any(|(id, (at, _))| !kept.contains(id) && kind_at(&reader_before, page, *at).is_some())
}

/// Puts the plants of a block at their new places.
fn move_plants(doc: &mut Document, page: u32, moves: &[(u32, (f64, f64))], cells: &mut Cells) -> Result<(), Problem> {
    let was = doc.clone();
    for (id, (x, y)) in moves {
        let Ok(at) = crate::draw::require_shape(doc, page, *id) else { continue };
        let sheet = SheetRef::Shape(at);
        let unit = {
            let reader = Reader::new(doc);
            parts::held(&reader, &sheet, &CellAddr::direct("PinX")).and_then(|h| h.unit)
        };
        let unit = unit.as_deref().unwrap_or("IN");
        for (name, value) in [("PinX", *x), ("PinY", *y)] {
            // Every digit kept: a plant is where its block's spacing puts it.
            if let Some(value) = Value::from_number(value) {
                cells.put(*id, CellAddr::direct(name), Cell::constant(value).with_unit(unit));
            }
        }
    }
    cells.commit(doc, page)?;
    route_recalculated(doc, &was, page)
}

/// The parts of the page whose sizing data the edit changed: a plant's spacing, a bed's length or width.
fn resized(now: &parts::PageParts, was: &parts::PageParts) -> Vec<frames::Resized> {
    let mut out = Vec::new();
    let plants: HashMap<u32, &parts::Plant> = was.plants.iter().map(|p| (p.id, p)).collect();
    let beds: HashMap<u32, &parts::Bed> = was.beds.iter().map(|b| (b.id, b)).collect();
    for plant in &now.plants {
        let changed = match plants.get(&plant.id) {
            Some(old) => old.spacing != plant.spacing,
            // A new plant whose box is not its spacing's, as one that takes the variety's spacing and holds its size as numbers.
            None => plant.spacing_inches().is_some_and(|s| (plant.width - s).abs() > 1e-6),
        };
        if changed {
            out.push(frames::Resized::Plant { id: plant.id, index: plant.index, spacing: plant.spacing_inches() });
        }
    }
    let positive = |h: &Option<parts::Held>| h.as_ref().and_then(parts::Held::number).filter(|n| *n > 0.0);
    for bed in &now.beds {
        if beds.get(&bed.id).is_some_and(|old| old.length != bed.length || old.breadth != bed.breadth) {
            out.push(frames::Resized::Bed { id: bed.id, index: bed.index, length: positive(&bed.length), width: positive(&bed.breadth) });
        }
    }
    out
}

fn follow_page(after: &mut Document, before: &Document, page: u32, cells: &mut Cells, notes: &mut Vec<String>) -> Result<(), Problem> {
    let was = parts::read(before, page);
    let mut now = parts::read(after, page);
    if now.plants.is_empty() && now.beds.is_empty() {
        return Ok(());
    }
    if now.cut {
        push_once(notes, "Only the first 5,000 shapes of a page follow the garden rules.");
    }
    for (id, (block, row, column)) in blocks::membership(&now, &was, notes) {
        for (name, n) in [("Block", block), ("BlockRow", row), ("BlockColumn", column)] {
            cells.put(id, user(name), crate::schedule::parts::number(f64::from(n)));
        }
    }
    if varieties::share(&now, &was, cells) {
        push_once(notes, "Only the first 64 varieties of a page share spacing, sowing date, germination days and colour.");
    }
    if cells.commit(after, page)? {
        now = parts::read(after, page);
    }
    // The frames follow their data before the blocks are laid out, so that a block is held to the bed as the edit leaves it.
    let sized = resized(&now, &was);
    if !sized.is_empty() {
        frames::follow(after, page, &sized, cells)?;
        now = parts::read(after, page);
    }
    let moves = blocks::relayout(&now, &was, notes);
    if !moves.is_empty() {
        move_plants(after, page, &moves, cells)?;
        now = parts::read(after, page);
    }
    dates::write(after, page, &now, cells)?;
    cells.commit(after, page)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Cells, MAX_FOLLOW_WRITES};

    /// A security-scan finding: the dates' texts were written outside what one edit may write. Every write takes from the one count, and none is made past it.
    #[test]
    fn every_write_of_an_edit_takes_from_one_count_of_16384() {
        let mut cells = Cells::new();
        assert!(cells.spend(MAX_FOLLOW_WRITES - 1) && cells.spend(1));
        assert!(!cells.cut);
        assert!(!cells.spend(1), "nothing is left");
        assert!(cells.cut, "and the edit says it stopped");
    }
}
